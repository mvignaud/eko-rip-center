//! Règles de dossiers surveillés (`/api/regles`) : un fichier déposé dans `entrees-auto/`
//! prend le réglage de la première règle dont le motif et le format conviennent.
//! Écran natif qui remplace celui de la fenêtre web « Administration… ».

use crate::fenetre::Fenetre;
use adw::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Regle {
    pub motif: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub petit_cote_mm: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grand_cote_mm: Option<[f64; 2]>,
    pub reglage: String,
}

const MAX_MM: f64 = 100_000.0;

fn bornes_ok(b: Option<[f64; 2]>) -> bool {
    b.is_none_or(|[min, max]| min >= 0.0 && max <= MAX_MM && min <= max)
}

impl Regle {
    /// Mêmes contrôles que le serveur (`regles_invalides`), pour prévenir avant l'envoi.
    pub fn valide(&self) -> bool {
        !self.motif.trim().is_empty() && !self.motif.contains('/') && bornes_ok(self.petit_cote_mm) && bornes_ok(self.grand_cote_mm) && !self.reglage.is_empty()
    }

    /// « BACHE_* — petit côté 500–1000 mm → Bâche ».
    pub fn resume(&self) -> String {
        let borne = |nom: &str, b: Option<[f64; 2]>| b.map(|[a, z]| format!("{nom} {a}–{z} mm"));
        let formats: Vec<String> = [borne("petit côté", self.petit_cote_mm), borne("grand côté", self.grand_cote_mm)].into_iter().flatten().collect();
        if formats.is_empty() { "tout format".into() } else { formats.join(", ") }
    }
}

/// Nombre saisi (virgule ou point) ; vide = pas de borne.
fn nombre(texte: &str) -> Result<Option<f64>, ()> {
    let t = texte.trim().replace(',', ".");
    if t.is_empty() { Ok(None) } else { t.parse::<f64>().ok().filter(|v| v.is_finite()).map(Some).ok_or(()) }
}

/// Deux champs (min, max) → bornes ; les deux vides = aucune borne, une seule vide = 0 ou 100 m.
fn bornes(min: &str, max: &str) -> Result<Option<[f64; 2]>, ()> {
    match (nombre(min)?, nombre(max)?) {
        (None, None) => Ok(None),
        (a, z) => Ok(Some([a.unwrap_or(0.0), z.unwrap_or(MAX_MM)])),
    }
}

fn texte_borne(b: Option<[f64; 2]>, i: usize) -> String {
    b.map(|b| b[i].to_string()).unwrap_or_default()
}

/// Déplace la règle `i` de `delta` rangs (l'ordre compte : la première qui convient gagne).
fn deplacer(regles: &mut [Regle], i: usize, delta: isize) -> Option<usize> {
    let j = i.checked_add_signed(delta).filter(|j| *j < regles.len())?;
    regles.swap(i, j);
    Some(j)
}

struct Etat {
    regles: RefCell<Vec<Regle>>,
    noms: Vec<String>,
    liste: gtk::ListBox,
    statut: gtk::Label,
}

impl Etat {
    fn afficher(self: &Rc<Self>) {
        while let Some(e) = self.liste.first_child() {
            self.liste.remove(&e);
        }
        let n = self.regles.borrow().len();
        for (i, r) in self.regles.borrow().iter().enumerate() {
            let ligne = adw::ActionRow::builder().title(gtk::glib::markup_escape_text(&r.motif)).subtitle(gtk::glib::markup_escape_text(&format!("{} → {}", r.resume(), r.reglage))).activatable(true).build();
            let bouton = |icone: &str, aide: &str, actif: bool| gtk::Button::builder().icon_name(icone).tooltip_text(aide).valign(gtk::Align::Center).sensitive(actif).css_classes(["flat"]).build();
            let (haut, bas, sup) = (bouton("go-up-symbolic", "Monter", i > 0), bouton("go-down-symbolic", "Descendre", i + 1 < n), bouton("user-trash-symbolic", "Supprimer", true));
            for (b, delta) in [(&haut, -1isize), (&bas, 1)] {
                let moi = self.clone();
                b.connect_clicked(move |_| {
                    if deplacer(&mut moi.regles.borrow_mut(), i, delta).is_some() {
                        moi.afficher();
                    }
                });
            }
            let moi = self.clone();
            sup.connect_clicked(move |_| {
                moi.regles.borrow_mut().remove(i);
                moi.afficher();
            });
            for b in [&haut, &bas, &sup] {
                ligne.add_suffix(b);
            }
            let moi = self.clone();
            ligne.connect_activated(move |l| moi.modifier(l.root().and_downcast::<gtk::Window>(), Some(i)));
            self.liste.append(&ligne);
        }
        if n == 0 {
            self.liste.append(&adw::ActionRow::builder().title("Aucune règle").subtitle("Un fichier déposé dans « entrees-auto/ » sans règle n'est pas traité.").sensitive(false).build());
        }
    }

    /// Fenêtre d'une règle : `index` = modification, `None` = ajout.
    fn modifier(self: &Rc<Self>, parent: Option<gtk::Window>, index: Option<usize>) {
        let actuelle = index.map(|i| self.regles.borrow()[i].clone());
        let motif = adw::EntryRow::builder().title("Motif du nom (* = suite de caractères, ? = un caractère)").text(actuelle.as_ref().map(|r| r.motif.as_str()).unwrap_or("")).build();
        let champ = |titre: &str, v: String| adw::EntryRow::builder().title(titre).text(v).build();
        let (pmin, pmax) = (champ("Petit côté mini (mm)", texte_borne(actuelle.as_ref().and_then(|r| r.petit_cote_mm), 0)), champ("Petit côté maxi (mm)", texte_borne(actuelle.as_ref().and_then(|r| r.petit_cote_mm), 1)));
        let (gmin, gmax) = (champ("Grand côté mini (mm)", texte_borne(actuelle.as_ref().and_then(|r| r.grand_cote_mm), 0)), champ("Grand côté maxi (mm)", texte_borne(actuelle.as_ref().and_then(|r| r.grand_cote_mm), 1)));
        let noms: Vec<&str> = self.noms.iter().map(String::as_str).collect();
        let reglage = adw::ComboRow::builder().title("Réglage appliqué").model(&gtk::StringList::new(&noms)).build();
        if let Some(p) = actuelle.as_ref().and_then(|r| self.noms.iter().position(|n| *n == r.reglage)) {
            reglage.set_selected(p as u32);
        }
        let groupe = adw::PreferencesGroup::builder().description("Laisser les deux bornes vides pour accepter tout format ; une borne vide vaut 0 ou 100 m. Les bornes sont comprises.").build();
        for w in [motif.upcast_ref::<gtk::Widget>(), pmin.upcast_ref(), pmax.upcast_ref(), gmin.upcast_ref(), gmax.upcast_ref(), reglage.upcast_ref()] {
            groupe.add(w);
        }
        let erreur = gtk::Label::builder().xalign(0.0).wrap(true).css_classes(["error"]).visible(false).build();
        let boite = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).margin_top(12).margin_bottom(12).margin_start(12).margin_end(12).build();
        boite.append(&groupe);
        boite.append(&erreur);
        let (annuler, valider) = (gtk::Button::with_label("Annuler"), gtk::Button::builder().label("Valider").css_classes(["suggested-action"]).build());
        let entete = adw::HeaderBar::builder().show_end_title_buttons(false).show_start_title_buttons(false).build();
        entete.pack_start(&annuler);
        entete.pack_end(&valider);
        let barre = adw::ToolbarView::new();
        barre.add_top_bar(&entete);
        barre.set_content(Some(&boite));
        let mut f = adw::Window::builder().title(if index.is_some() { "Modifier la règle" } else { "Nouvelle règle" }).modal(true).default_width(480).content(&barre);
        if let Some(p) = &parent {
            f = f.transient_for(p);
        }
        let fenetre = f.build();
        let w = fenetre.clone();
        annuler.connect_clicked(move |_| w.close());
        let (moi, w) = (self.clone(), fenetre.clone());
        // Le message d'erreur disparaît dès qu'on corrige un champ.
        for champ in [&motif, &pmin, &pmax, &gmin, &gmax] {
            let e = erreur.clone();
            champ.connect_changed(move |_| e.set_visible(false));
        }
        valider.connect_clicked(move |_| {
            let petit = bornes(&pmin.text(), &pmax.text());
            let grand = bornes(&gmin.text(), &gmax.text());
            let (Ok(petit), Ok(grand)) = (petit, grand) else {
                erreur.set_label("Les bornes doivent être des nombres (en mm).");
                erreur.set_visible(true);
                return;
            };
            let r = Regle { motif: motif.text().trim().to_string(), petit_cote_mm: petit, grand_cote_mm: grand, reglage: moi.noms.get(reglage.selected() as usize).cloned().unwrap_or_default() };
            if !r.valide() {
                erreur.set_label("Règle invalide : motif non vide sans « / », bornes ordonnées (0 à 100 000 mm), réglage choisi.");
                erreur.set_visible(true);
                return;
            }
            match index {
                Some(i) => moi.regles.borrow_mut()[i] = r,
                None => moi.regles.borrow_mut().push(r),
            }
            moi.afficher();
            w.close();
        });
        fenetre.present();
    }
}

/// Ouvre l'écran : charge règles et réglages, puis édition ; « Enregistrer » envoie la liste.
pub fn ouvrir(fen: &Rc<Fenetre>) {
    fen.lancer(|c| Ok((c.regles()?, c.reglages()?)), move |moi, (regles, reglages)| {
        let liste = gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).css_classes(["boxed-list"]).build();
        let statut = gtk::Label::builder().xalign(0.0).wrap(true).visible(false).build();
        let etat = Rc::new(Etat { regles: RefCell::new(regles), noms: reglages.into_iter().map(|r| r.nom).collect(), liste: liste.clone(), statut: statut.clone() });
        etat.afficher();
        let ajouter = gtk::Button::builder().label("Ajouter une règle").css_classes(["pill"]).halign(gtk::Align::Start).build();
        let e = etat.clone();
        let fenetre_parent = moi.fenetre_gtk();
        ajouter.connect_clicked(move |b| e.modifier(b.root().and_downcast::<gtk::Window>(), None));
        let aide = gtk::Label::builder()
            .label("L'ordre compte : la première règle dont le motif et le format conviennent s'applique. Les fichiers viennent du dossier « entrees-auto/ » du serveur.")
            .wrap(true)
            .xalign(0.0)
            .css_classes(["dim-label"])
            .build();
        let boite = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(12).margin_top(18).margin_bottom(18).margin_start(18).margin_end(18).build();
        for w in [aide.upcast_ref::<gtk::Widget>(), liste.upcast_ref(), ajouter.upcast_ref(), statut.upcast_ref()] {
            boite.append(w);
        }
        let enregistrer = gtk::Button::builder().label("Enregistrer").css_classes(["suggested-action"]).build();
        let entete = adw::HeaderBar::new();
        entete.pack_end(&enregistrer);
        let barre = adw::ToolbarView::new();
        barre.add_top_bar(&entete);
        barre.set_content(Some(&gtk::ScrolledWindow::builder().child(&adw::Clamp::builder().maximum_size(640).child(&boite).build()).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build()));
        let fenetre = adw::Window::builder().title("Règles de dossiers").default_width(640).default_height(560).transient_for(&fenetre_parent).content(&barre).build();
        let (e, w, m) = (etat.clone(), fenetre.clone(), moi.clone());
        enregistrer.connect_clicked(move |b| {
            let regles = e.regles.borrow().clone();
            b.set_sensitive(false);
            let (b, w, e) = (b.clone(), w.clone(), e.clone());
            m.lancer_res(move |c| c.enregistrer_regles(&regles), move |m, r| {
                b.set_sensitive(true);
                match r {
                    Ok(()) => {
                        w.close();
                        m.toast("Règles enregistrées.");
                    }
                    Err(er) if er.session_perdue() => {
                        w.close();
                        m.erreur(&er);
                    }
                    Err(er) => {
                        e.statut.set_label(&er.message());
                        e.statut.add_css_class("error");
                        e.statut.set_visible(true);
                    }
                }
            });
        });
        fenetre.present();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(motif: &str) -> Regle {
        Regle { motif: motif.into(), petit_cote_mm: None, grand_cote_mm: None, reglage: "Bâche".into() }
    }

    #[test]
    fn validation_comme_le_serveur() {
        assert!(r("BACHE_*").valide());
        assert!(!r("").valide());
        assert!(!r("a/b").valide());
        assert!(!Regle { petit_cote_mm: Some([10.0, 5.0]), ..r("x") }.valide(), "bornes inversées");
        assert!(!Regle { grand_cote_mm: Some([0.0, 100_001.0]), ..r("x") }.valide(), "au-delà de 100 000 mm");
        assert!(!Regle { reglage: String::new(), ..r("x") }.valide());
    }

    #[test]
    fn bornes_saisies() {
        assert_eq!(bornes("", ""), Ok(None));
        assert_eq!(bornes("500", "1 000".replace(' ', "").as_str()), Ok(Some([500.0, 1000.0])));
        assert_eq!(bornes("1,5", "2"), Ok(Some([1.5, 2.0])));
        assert_eq!(bornes("2000", ""), Ok(Some([2000.0, MAX_MM])), "maxi vide = 100 m");
        assert_eq!(bornes("", "500"), Ok(Some([0.0, 500.0])), "mini vide = 0");
        assert_eq!(bornes("a", "2"), Err(()));
    }

    #[test]
    fn ordre_des_regles() {
        let mut v = vec![r("a"), r("b"), r("c")];
        assert_eq!(deplacer(&mut v, 0, 1), Some(1));
        assert_eq!(v.iter().map(|x| x.motif.as_str()).collect::<Vec<_>>(), ["b", "a", "c"]);
        assert_eq!(deplacer(&mut v, 0, -1), None);
        assert_eq!(deplacer(&mut v, 2, 1), None);
    }

    #[test]
    fn resume_des_formats() {
        assert_eq!(r("x").resume(), "tout format");
        assert_eq!(Regle { petit_cote_mm: Some([500.0, 1000.0]), ..r("x") }.resume(), "petit côté 500–1000 mm");
    }

    #[test]
    fn json_du_serveur() {
        let v: Vec<Regle> = serde_json::from_str(r#"[{"motif":"BACHE_*","grand_cote_mm":[2000.0,100000.0],"reglage":"Bâche"}]"#).unwrap();
        assert_eq!(v[0].grand_cote_mm, Some([2000.0, 100000.0]));
        assert!(!serde_json::to_string(&v).unwrap().contains("petit_cote_mm"), "borne absente non envoyée");
    }
}
