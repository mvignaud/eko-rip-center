//! Fenêtre principale : navigation, connexion, rafraîchissement toutes les 3 s, commandes des
//! vues, notifications et glisser-déposer. Seule elle parle au serveur.

use crate::api::{Client, Erreur, Resultat, VERSION};
use crate::commande::Commande;
use crate::cloud::{self, Moi, Site};
use crate::notifications_cloud::{self, Cible, Curseur, NotificationCloud};
use crate::config;
use crate::connexion::{ICONE, PageCloud, PageIdentification, PageServeur};
use crate::decouverte::{self, Serveur};
use crate::envoi;
use crate::inspecteur::Inspecteur;
use crate::machines::Machines;
use crate::modele::{EtatSortie, Machine, Session, Sortie, StatutTravail, Systeme as EtatSysteme, Travail};
use crate::systeme::Systeme;
use crate::travaux::Travaux;
use adw::prelude::*;
use async_channel::{Receiver, Sender};
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Dernier état connu du serveur.
#[derive(Default)]
struct Donnees {
    travaux: Vec<Travail>,
    file: Vec<Sortie>,
    machines: Vec<Machine>,
}

/// Ce que l'on savait au tour précédent, pour détecter les fins de travail.
#[derive(Default)]
struct Suivi {
    travaux: HashMap<String, StatutTravail>,
    sorties: HashMap<String, EtatSortie>,
    amorce: bool,
}

/// Compte cloud connecté : jeton d'accès (il reste en mémoire et dans `cloud.json`, jamais
/// dans un message). La liste des sites est relue à chaque affichage.
struct EtatCloud {
    jeton: String,
}

/// Adresses de l'aide (menu principal, section Aide).
const URL_DOCUMENTATION: &str = "https://e-ko.rip/documentation/clients/#client-linux";
const URL_GUIDE: &str = "https://e-ko.rip/documentation/utilisation/";

const CLE_CURSEUR: &str = "notifications_cloud_dernier";
const CLE_REGLAGE: &str = "notifications_cloud";
const CLE_ANNONCE: &str = "notifications_cloud_annoncees";
/// Intervalle d'interrogation des notifications du cloud.
const PERIODE_NOTIFICATIONS: u32 = 60;
/// Relances immédiates au plus, par tour, quand la plate-forme a plus de 50 notifications.
const RELANCES_MAX: usize = 10;

fn notifications_cloud_actives() -> bool {
    config::lire(CLE_REGLAGE).as_deref() != Some("non")
}

type Instantane = (Vec<Travail>, Vec<Sortie>, Vec<Machine>, Option<EtatSysteme>);

pub struct Fenetre {
    app: adw::Application,
    fen: adw::ApplicationWindow,
    toasts: adw::ToastOverlay,
    pile: gtk::Stack,
    serveur: PageServeur,
    ident: PageIdentification,
    cloud: PageCloud,
    contenu: gtk::Stack,
    titre_pile: gtk::Stack,
    titre_page: adw::WindowTitle,
    recherche: gtk::SearchEntry,
    bascule_inspecteur: gtk::ToggleButton,
    separation_inspecteur: adw::OverlaySplitView,
    groupe_boutons: gtk::Box,
    bouton_imprimer: gtk::Button,
    bouton_epreuve: gtk::Button,
    bouton_suspendre: gtk::Button,
    contenu_suspendre: adw::ButtonContent,
    action_deconnecter: gio::SimpleAction,
    action_signaler: gio::SimpleAction,
    travaux: Rc<Travaux>,
    machines: Machines,
    systeme: Systeme,
    inspecteur: Rc<Inspecteur>,
    cmd: Sender<Commande>,
    client: RefCell<Option<Arc<Client>>>,
    /// Compte cloud connecté, s'il y en a un.
    etat_cloud: RefCell<Option<EtatCloud>>,
    /// Levé pour abandonner l'attente du navigateur.
    cloud_annule: RefCell<Arc<AtomicBool>>,
    /// Une connexion au cloud est en cours (anti double clic).
    cloud_occupe: Cell<bool>,
    /// Sites du compte cloud, tels qu'ils ont été listés la dernière fois.
    sites_cloud: RefCell<Vec<Site>>,
    /// Curseur des notifications du cloud (persisté dans la config).
    curseur_notifications: Cell<Curseur>,
    /// Une interrogation des notifications est en cours.
    notifications_en_vol: Cell<bool>,
    session: RefCell<Session>,
    donnees: RefCell<Donnees>,
    choisi: RefCell<Option<String>>,
    page: RefCell<String>,
    precedent: RefCell<String>,
    en_vol: Cell<bool>,
    /// Recherche des serveurs du réseau en cours.
    recherche_serveurs: Cell<bool>,
    hors_ligne: Cell<bool>,
    minuterie: RefCell<Option<glib::SourceId>>,
    suivi: RefCell<Suivi>,
    fichiers_en_attente: RefCell<Vec<PathBuf>>,
}

fn entree_barre(icone: &str, titre: &str, nom: &str) -> gtk::ListBoxRow {
    let boite = gtk::Box::builder().spacing(12).margin_top(8).margin_bottom(8).margin_start(6).margin_end(6).build();
    boite.append(&gtk::Image::from_icon_name(icone));
    boite.append(&gtk::Label::new(Some(titre)));
    let ligne = gtk::ListBoxRow::builder().child(&boite).build();
    ligne.set_widget_name(nom);
    ligne
}

fn titre_de_section(titre: &str) -> gtk::ListBoxRow {
    let l = gtk::Label::builder().label(titre).xalign(0.0).margin_top(14).margin_bottom(4).margin_start(6).css_classes(["caption-heading", "dim-label"]).build();
    gtk::ListBoxRow::builder().child(&l).selectable(false).activatable(false).build()
}

fn bouton_barre(icone: &str, titre: &str) -> gtk::Button {
    gtk::Button::builder().child(&adw::ButtonContent::builder().icon_name(icone).label(titre).build()).build()
}

impl Fenetre {
    pub fn new(app: &adw::Application) -> Rc<Self> {
        let (cmd, reception) = async_channel::unbounded::<Commande>();

        let travaux = Travaux::new(cmd.clone());
        let machines = Machines::new(cmd.clone());
        let systeme = Systeme::new();
        let inspecteur = Inspecteur::new(cmd.clone());

        // Barre latérale : Production, Atelier, Serveur.
        let liste = gtk::ListBox::builder().css_classes(["navigation-sidebar"]).build();
        let ligne_travaux = entree_barre("view-list-symbolic", "Travaux", "travaux");
        liste.append(&titre_de_section("Production"));
        liste.append(&ligne_travaux);
        liste.append(&titre_de_section("Atelier"));
        liste.append(&entree_barre("printer-symbolic", "Machines", "machines"));
        liste.append(&titre_de_section("Serveur"));
        liste.append(&entree_barre("computer-symbolic", "Système", "systeme"));
        let entete_barre = adw::HeaderBar::builder().title_widget(&adw::WindowTitle::new("E-KO RIP Center", "")).show_end_title_buttons(false).build();
        let vue_barre = adw::ToolbarView::new();
        vue_barre.add_top_bar(&entete_barre);
        vue_barre.set_content(Some(&gtk::ScrolledWindow::builder().child(&liste).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build()));

        // Centre : barre d'outils unifiée et pages.
        let contenu = gtk::Stack::builder().transition_type(gtk::StackTransitionType::Crossfade).build();
        contenu.add_named(&gtk::ScrolledWindow::builder().child(&travaux.vue).build(), Some("travaux"));
        contenu.add_named(&machines.racine, Some("machines"));
        contenu.add_named(&systeme.racine, Some("systeme"));

        let bouton_envoyer = bouton_barre("list-add-symbolic", "Envoyer");
        bouton_envoyer.set_tooltip_text(Some("Envoyer des fichiers au RIP (Ctrl+O)"));
        bouton_envoyer.set_action_name(Some("win.envoyer"));
        let bouton_imprimer = bouton_barre("printer-symbolic", "Imprimer");
        let contenu_suspendre = adw::ButtonContent::builder().icon_name("media-playback-pause-symbolic").label("Suspendre").build();
        let bouton_suspendre = gtk::Button::builder().child(&contenu_suspendre).build();
        let bouton_epreuve = bouton_barre("image-x-generic-symbolic", "Épreuve");
        bouton_epreuve.set_tooltip_text(Some("Enregistrer l'épreuve TIFF de la page affichée"));
        let groupe_boutons = gtk::Box::builder().spacing(6).build();
        for b in [&bouton_imprimer, &bouton_suspendre, &bouton_epreuve] {
            groupe_boutons.append(b);
        }

        let recherche = gtk::SearchEntry::builder().placeholder_text("Rechercher un travail…").width_chars(28).build();
        let titre_page = adw::WindowTitle::new("", "");
        let titre_pile = gtk::Stack::new();
        titre_pile.add_named(&recherche, Some("recherche"));
        titre_pile.add_named(&titre_page, Some("titre"));

        let menu = gio::Menu::new();
        menu.append(Some("Règles de dossiers…"), Some("win.regles"));
        menu.append(Some("Administration…"), Some("win.administration"));
        menu.append(Some("Signaler un problème…"), Some("win.signaler"));
        menu.append(Some("Changer de serveur…"), Some("win.changer-serveur"));
        menu.append(Some("Notifications du cloud"), Some("win.notifications-cloud"));
        menu.append(Some("Se déconnecter"), Some("win.deconnecter"));
        let menu_aide = gio::Menu::new();
        menu_aide.append(Some("Documentation"), Some("win.documentation"));
        menu_aide.append(Some("Guide d'utilisation"), Some("win.guide"));
        let menu_bas = gio::Menu::new();
        menu_bas.append(Some("À propos d'E-KO RIP Center"), Some("win.apropos"));
        menu_bas.append(Some("Quitter"), Some("app.quitter"));
        menu.append_section(Some("Aide"), &menu_aide);
        menu.append_section(None, &menu_bas);
        let bouton_menu = gtk::MenuButton::builder().icon_name("open-menu-symbolic").menu_model(&menu).primary(true).tooltip_text("Menu principal").build();
        let bascule_inspecteur = gtk::ToggleButton::builder().icon_name("sidebar-show-right-symbolic").active(true).tooltip_text("Afficher l'inspecteur").build();

        let entete = adw::HeaderBar::builder().title_widget(&titre_pile).build();
        entete.pack_start(&bouton_envoyer);
        entete.pack_start(&groupe_boutons);
        entete.pack_end(&bouton_menu);
        entete.pack_end(&bascule_inspecteur);
        let vue_centre = adw::ToolbarView::new();
        vue_centre.add_top_bar(&entete);
        vue_centre.set_content(Some(&contenu));

        // Trois volets : barre latérale / contenu / inspecteur.
        let separation_inspecteur = adw::OverlaySplitView::builder().sidebar_position(gtk::PackType::End).min_sidebar_width(320.0).max_sidebar_width(420.0).sidebar_width_fraction(0.3).content(&vue_centre).sidebar(&inspecteur.racine).build();
        let separation = adw::OverlaySplitView::builder().min_sidebar_width(210.0).max_sidebar_width(210.0).sidebar(&vue_barre).content(&separation_inspecteur).build();

        let serveur = PageServeur::new();
        let ident = PageIdentification::new();
        let cloud = PageCloud::new();
        let pile = gtk::Stack::new();
        pile.add_named(&serveur.racine, Some("serveur"));
        pile.add_named(&ident.racine, Some("identification"));
        pile.add_named(&cloud.racine, Some("cloud"));
        pile.add_named(&separation, Some("principal"));
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&pile));
        let fen = adw::ApplicationWindow::builder().application(app).title("E-KO RIP Center").icon_name(ICONE).default_width(1360).default_height(820).content(&toasts).build();

        let action_deconnecter = gio::SimpleAction::new("deconnecter", None);
        let action_signaler = gio::SimpleAction::new("signaler", None);
        let moi = Rc::new(Fenetre {
            app: app.clone(),
            fen,
            toasts,
            pile,
            serveur,
            ident,
            cloud,
            contenu,
            titre_pile,
            titre_page,
            recherche,
            bascule_inspecteur,
            separation_inspecteur,
            groupe_boutons,
            bouton_imprimer,
            bouton_epreuve,
            bouton_suspendre,
            contenu_suspendre,
            action_deconnecter,
            action_signaler,
            travaux,
            machines,
            systeme,
            inspecteur,
            cmd,
            client: RefCell::new(None),
            etat_cloud: RefCell::new(None),
            cloud_annule: RefCell::new(Arc::new(AtomicBool::new(false))),
            cloud_occupe: Cell::new(false),
            sites_cloud: RefCell::new(vec![]),
            curseur_notifications: Cell::new(Curseur::depuis(config::lire(CLE_CURSEUR).as_deref())),
            notifications_en_vol: Cell::new(false),
            session: RefCell::new(Session::default()),
            donnees: RefCell::new(Donnees::default()),
            choisi: RefCell::new(None),
            page: RefCell::new("travaux".into()),
            precedent: RefCell::new("serveur".into()),
            en_vol: Cell::new(false),
            recherche_serveurs: Cell::new(false),
            hors_ligne: Cell::new(false),
            minuterie: RefCell::new(None),
            suivi: RefCell::new(Suivi::default()),
            fichiers_en_attente: RefCell::new(vec![]),
        });
        moi.cabler(&liste, &ligne_travaux, reception);
        moi
    }

    fn cabler(self: &Rc<Self>, liste: &gtk::ListBox, ligne_travaux: &gtk::ListBoxRow, reception: Receiver<Commande>) {
        // Commandes des vues.
        let faible = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            while let Ok(c) = reception.recv().await {
                match faible.upgrade() {
                    Some(f) => f.traiter(c),
                    None => break,
                }
            }
        });

        // Navigation.
        let f = Rc::downgrade(self);
        liste.connect_row_selected(move |_, ligne| {
            if let (Some(f), Some(l)) = (f.upgrade(), ligne) {
                f.aller_a(&l.widget_name());
            }
        });
        liste.select_row(Some(ligne_travaux));

        // Barre d'outils.
        for (bouton, c) in [(&self.bouton_imprimer, 0), (&self.bouton_suspendre, 1), (&self.bouton_epreuve, 2)] {
            let cmd = self.cmd.clone();
            bouton.connect_clicked(move |_| {
                let _ = cmd.try_send(match c {
                    0 => Commande::ImprimerSelection,
                    1 => Commande::SuspendreSelection,
                    _ => Commande::EpreuveSelection,
                });
            });
        }
        let f = Rc::downgrade(self);
        self.recherche.connect_search_changed(move |_| {
            if let Some(f) = f.upgrade() {
                f.afficher_travaux();
            }
        });
        let sep = self.separation_inspecteur.clone();
        self.bascule_inspecteur.connect_toggled(move |b| sep.set_show_sidebar(b.is_active()));

        // Pages de connexion.
        let f = Rc::downgrade(self);
        let se_connecter = move || {
            if let Some(f) = f.upgrade() {
                f.valider_serveur();
            }
        };
        let aller = se_connecter.clone();
        self.serveur.bouton.connect_clicked(move |_| aller());
        self.serveur.adresse.connect_entry_activated(move |_| se_connecter());
        let f = Rc::downgrade(self);
        self.serveur.rechercher.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                f.rechercher_serveurs();
            }
        });
        let f = Rc::downgrade(self);
        self.serveur.annuler.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                let p = f.precedent.borrow().clone();
                // L'écran du cloud n'est pas un retour possible : on revient au site ouvert.
                f.pile.set_visible_child_name(if p == "cloud" { "principal" } else { &p });
            }
        });
        let f = Rc::downgrade(self);
        self.serveur.cloud.connect_activated(move |_| {
            if let Some(f) = f.upgrade() {
                f.choisir_cloud();
            }
        });
        let f = Rc::downgrade(self);
        self.cloud.annuler.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                f.cloud_annule.borrow().store(true, Ordering::Relaxed);
                f.cloud_occupe.set(false);
                f.montrer_serveur(None);
            }
        });
        let f = Rc::downgrade(self);
        self.cloud.deconnecter.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                f.deconnexion_cloud();
            }
        });
        let f = Rc::downgrade(self);
        self.cloud.changer.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                f.montrer_serveur(None);
            }
        });
        let f = Rc::downgrade(self);
        let ouvrir_session = move || {
            if let Some(f) = f.upgrade() {
                f.valider_identification();
            }
        };
        let aller = ouvrir_session.clone();
        self.ident.bouton.connect_clicked(move |_| aller());
        let aller = ouvrir_session.clone();
        self.ident.mot_de_passe.connect_entry_activated(move |_| aller());
        let nom_suivant = self.ident.mot_de_passe.clone();
        self.ident.nom.connect_entry_activated(move |_| {
            nom_suivant.grab_focus();
        });
        let f = Rc::downgrade(self);
        self.ident.changer.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                f.montrer_serveur(None);
            }
        });

        // Actions de la fenêtre.
        let ajouter = |nom: &str, f: fn(&Rc<Fenetre>)| {
            let a = gio::SimpleAction::new(nom, None);
            let faible = Rc::downgrade(self);
            a.connect_activate(move |_, _| {
                if let Some(m) = faible.upgrade() {
                    f(&m);
                }
            });
            self.fen.add_action(&a);
        };
        ajouter("changer-serveur", |f| f.montrer_serveur(None));
        ajouter("envoyer", |f| f.choisir_fichiers());
        ajouter("rechercher", |f| {
            f.recherche.grab_focus();
        });
        ajouter("apropos", |f| f.a_propos());
        ajouter("documentation", |f| f.ouvrir_adresse(URL_DOCUMENTATION));
        ajouter("guide", |f| f.ouvrir_adresse(URL_GUIDE));
        ajouter("administration", |f| f.administration());
        ajouter("regles", crate::regles::ouvrir);
        // « Notifications du cloud » : case à cocher du menu, activée par défaut.
        let bascule = gio::SimpleAction::new_stateful("notifications-cloud", None, &notifications_cloud_actives().to_variant());
        let faible = Rc::downgrade(self);
        bascule.connect_activate(move |a, _| {
            let actif = !a.state().and_then(|v| v.get::<bool>()).unwrap_or(true);
            a.set_state(&actif.to_variant());
            config::ecrire(CLE_REGLAGE, if actif { "oui" } else { "non" });
            if let Some(m) = faible.upgrade() {
                // Réactivées, elles repartent de « maintenant » : pas de rattrapage.
                m.reinitialiser_notifications_cloud();
                if actif {
                    m.interroger_notifications();
                }
            }
        });
        self.fen.add_action(&bascule);
        // « Se déconnecter » garde son action en champ : elle s'active selon la session.
        let faible = Rc::downgrade(self);
        self.action_deconnecter.connect_activate(move |_, _| {
            if let Some(m) = faible.upgrade() {
                m.deconnecter();
            }
        });
        self.fen.add_action(&self.action_deconnecter);
        self.action_deconnecter.set_enabled(false);
        // « Signaler un problème… » : seulement connecté au serveur.
        let faible = Rc::downgrade(self);
        self.action_signaler.connect_activate(move |_, _| {
            if let Some(m) = faible.upgrade() {
                m.signaler();
            }
        });
        self.fen.add_action(&self.action_signaler);
        self.action_signaler.set_enabled(false);

        // Glisser-déposer de fichiers sur la fenêtre.
        let cible = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        let f = Rc::downgrade(self);
        cible.connect_drop(move |_, valeur, _, _| {
            let Some(f) = f.upgrade() else { return false };
            let Ok(liste) = valeur.get::<gdk::FileList>() else { return false };
            let chemins: Vec<PathBuf> = liste.files().iter().filter_map(|x| x.path()).collect();
            if chemins.is_empty() {
                return false;
            }
            let _ = f.cmd.try_send(Commande::Envoyer(chemins));
            true
        });
        self.toasts.add_controller(cible);

        self.fen.connect_close_request(|_| glib::Propagation::Proceed);
    }

    pub fn presenter(&self) {
        self.fen.present();
    }

    /// Premier affichage : serveur retenu, sinon saisie de l'adresse.
    pub fn demarrer(self: &Rc<Self>) {
        self.demarrer_notifications_cloud();
        if config::lire("mode").as_deref() == Some("cloud")
            && let Some(jeton) = cloud::jeton_retenu(&cloud::plateforme())
        {
            self.charger_sites(jeton, true);
            return;
        }
        match config::lire("serveur").and_then(|a| config::normaliser_adresse(&a)) {
            Some(adresse) => {
                self.serveur.adresse.set_text(&adresse);
                self.connecter_a(&adresse);
            }
            None => self.montrer_serveur(None),
        }
    }

    /// Fichiers venus du système (ouverture avec l'application, ligne de commande).
    pub fn ouvrir_fichiers(self: &Rc<Self>, chemins: Vec<PathBuf>) {
        let _ = self.cmd.try_send(Commande::Envoyer(chemins));
    }

    // --- Outils ---

    pub(crate) fn fenetre_gtk(&self) -> adw::ApplicationWindow {
        self.fen.clone()
    }

    pub(crate) fn toast(&self, message: &str) {
        self.toasts.add_toast(adw::Toast::builder().title(glib::markup_escape_text(message)).timeout(5).build());
    }

    pub(crate) fn erreur(self: &Rc<Self>, e: &Erreur) {
        if e.session_perdue() {
            self.arreter_minuterie();
            if self.client.borrow().as_ref().is_some_and(|c| c.est_cloud()) {
                self.cloud_expire();
            } else if self.client.borrow().is_some() {
                self.montrer_identification(Some("Session expirée : se reconnecter."));
            }
        } else {
            self.toast(&e.message());
        }
    }

    /// Lance `travail` dans un fil à part et rend le résultat au fil GTK.
    pub(crate) fn lancer_res<T: Send + 'static>(self: &Rc<Self>, travail: impl FnOnce(Arc<Client>) -> Resultat<T> + Send + 'static, suite: impl FnOnce(&Rc<Self>, Resultat<T>) + 'static) {
        let Some(client) = self.client.borrow().clone() else { return };
        let moi = self.clone();
        glib::spawn_future_local(async move {
            let r = gio::spawn_blocking(move || travail(client)).await.unwrap_or_else(|_| Err(Erreur::locale("erreur_interne", None)));
            suite(&moi, r);
        });
    }

    /// Comme `lancer_res`, avec les erreurs affichées en toast (ou retour à la connexion).
    pub(crate) fn lancer<T: Send + 'static>(self: &Rc<Self>, travail: impl FnOnce(Arc<Client>) -> Resultat<T> + Send + 'static, suite: impl FnOnce(&Rc<Self>, T) + 'static) {
        self.lancer_res(travail, move |moi, r| match r {
            Ok(v) => suite(moi, v),
            Err(e) => moi.erreur(&e),
        });
    }

    // --- Connexion ---

    fn montrer_serveur(self: &Rc<Self>, message: Option<&str>) {
        let courant = self.pile.visible_child_name().map(|n| n.to_string()).unwrap_or_default();
        if courant != "serveur" {
            *self.precedent.borrow_mut() = courant;
        }
        self.serveur.annuler.set_visible(self.client.borrow().is_some());
        self.pile.set_visible_child_name("serveur");
        self.serveur.adresse.grab_focus();
        if let Some(m) = message {
            self.toast(m);
        }
        self.rechercher_serveurs();
    }

    /// Cherche les serveurs annoncés sur le réseau local (~3 s, hors du fil GTK) et les propose.
    fn rechercher_serveurs(self: &Rc<Self>) {
        if self.recherche_serveurs.replace(true) {
            return;
        }
        self.afficher_trouves(&[], true);
        glib::spawn_future_local({
            let moi = self.clone();
            async move {
                let trouves = gio::spawn_blocking(decouverte::chercher).await.unwrap_or_default();
                moi.recherche_serveurs.set(false);
                moi.afficher_trouves(&trouves, false);
            }
        });
    }

    fn afficher_trouves(self: &Rc<Self>, serveurs: &[Serveur], en_cours: bool) {
        let faible = Rc::downgrade(self);
        self.serveur.maj_trouves(serveurs, en_cours, move |adresse| {
            if let Some(f) = faible.upgrade() {
                f.serveur.adresse.set_text(&adresse);
                f.connecter_a(&adresse);
            }
        });
    }

    fn montrer_identification(&self, message: Option<&str>) {
        self.arreter_minuterie();
        self.action_deconnecter.set_enabled(false);
        self.action_signaler.set_enabled(false);
        let base = self.client.borrow().as_ref().map(|c| c.base().to_string()).unwrap_or_default();
        self.ident.serveur.set_text(&base);
        self.ident.mot_de_passe.set_text("");
        self.ident.bouton.set_sensitive(true);
        self.pile.set_visible_child_name("identification");
        self.ident.nom.grab_focus();
        if let Some(m) = message {
            self.toast(m);
        }
    }

    fn valider_serveur(self: &Rc<Self>) {
        let saisie = self.serveur.adresse.text().to_string();
        match config::normaliser_adresse(&saisie) {
            Some(a) => self.connecter_a(&a),
            None => self.toast("Adresse invalide : hôte:8640, par exemple 192.168.10.109:8640."),
        }
    }

    fn connecter_a(self: &Rc<Self>, adresse: &str) {
        let client = Arc::new(Client::new(adresse));
        self.serveur.bouton.set_sensitive(false);
        self.serveur.bouton.set_label("Connexion…");
        let (adresse, c) = (adresse.to_string(), client.clone());
        glib::spawn_future_local({
            let moi = self.clone();
            async move {
                let r = gio::spawn_blocking(move || c.session()).await.unwrap_or_else(|_| Err(Erreur::locale("erreur_interne", None)));
                moi.serveur.bouton.set_sensitive(true);
                moi.serveur.bouton.set_label("Se connecter");
                match r {
                    Ok(session) => {
                        config::ecrire("serveur", &adresse);
                        config::ecrire("mode", "local");
                        moi.serveur.adresse.set_text(&adresse);
                        moi.installer_client(client, session);
                    }
                    Err(e) => moi.montrer_serveur(Some(&format!("Connexion impossible à {adresse} : {}", e.message()))),
                }
            }
        });
    }

    /// Le serveur répond : il devient le serveur de travail (écran principal, ou identification).
    fn installer_client(self: &Rc<Self>, client: Arc<Client>, session: Session) {
        self.arreter_minuterie();
        let cloud = client.est_cloud();
        *self.client.borrow_mut() = Some(client);
        *self.donnees.borrow_mut() = Donnees::default();
        *self.suivi.borrow_mut() = Suivi::default();
        *self.choisi.borrow_mut() = None;
        self.travaux.maj(&[], None);
        // Par le cloud, le compte de la plate-forme tient lieu de connexion.
        let libre = cloud || session.acces_libre || session.utilisateur.is_some();
        *self.session.borrow_mut() = session;
        if libre {
            self.entrer();
        } else {
            self.montrer_identification(None);
        }
    }

    // --- Cloud ---

    /// Clic sur « Se connecter au cloud » : sites du compte déjà connecté, sinon navigateur.
    fn choisir_cloud(self: &Rc<Self>) {
        if self.cloud_occupe.get() {
            return;
        }
        match cloud::jeton_retenu(&cloud::plateforme()) {
            Some(jeton) => self.charger_sites(jeton, false),
            None => self.autoriser_cloud(),
        }
    }

    /// Ouvre le navigateur sur la plate-forme et attend son retour (fil à part).
    fn autoriser_cloud(self: &Rc<Self>) {
        let plateforme = cloud::plateforme();
        let preparation = match cloud::preparer(&plateforme, glib::host_name().as_str()) {
            Ok(p) => p,
            Err(e) => {
                self.toast(&e.message());
                return;
            }
        };
        self.cloud_occupe.set(true);
        let annule = Arc::new(AtomicBool::new(false));
        *self.cloud_annule.borrow_mut() = annule.clone();
        self.cloud.montrer_attente("Autorisez l'accès dans votre navigateur, puis revenez ici.", true);
        self.pile.set_visible_child_name("cloud");
        let url = preparation.url.clone();
        let moi = self.clone();
        gtk::UriLauncher::new(&url).launch(Some(&self.fen), gio::Cancellable::NONE, move |r| {
            if r.is_err() {
                moi.cloud.montrer_lien(&url);
            }
        });
        glib::spawn_future_local({
            let moi = self.clone();
            async move {
                let a = annule.clone();
                let r = gio::spawn_blocking(move || cloud::terminer(&plateforme, preparation, &a)).await.unwrap_or_else(|_| Err(Erreur::locale("erreur_interne", None)));
                if annule.load(Ordering::Relaxed) {
                    return;
                }
                moi.cloud_occupe.set(false);
                match r {
                    Ok((jeton, m)) => {
                        if cloud::retenir_jeton(&cloud::plateforme(), &jeton).is_err() {
                            moi.toast("Connexion non mémorisée : le jeton n'a pas pu être enregistré.");
                        }
                        // Un autre compte a pu se connecter : le curseur repart de zéro.
                        moi.reinitialiser_notifications_cloud();
                        moi.afficher_sites(jeton, m);
                        moi.annoncer_notifications_cloud();
                        moi.interroger_notifications();
                    }
                    Err(e) => moi.montrer_serveur(Some(&e.message())),
                }
            }
        });
    }

    /// Lit le compte et ses sites avec le jeton retenu. `reouvrir` : rouvrir directement le
    /// dernier site s'il est en ligne (lancement de l'application).
    fn charger_sites(self: &Rc<Self>, jeton: String, reouvrir: bool) {
        self.cloud_occupe.set(true);
        self.cloud.montrer_attente("Chargement de vos sites…", false);
        self.pile.set_visible_child_name("cloud");
        glib::spawn_future_local({
            let moi = self.clone();
            async move {
                let (plateforme, j) = (cloud::plateforme(), jeton.clone());
                let r = gio::spawn_blocking(move || cloud::moi(&plateforme, &j)).await.unwrap_or_else(|_| Err(Erreur::locale("erreur_interne", None)));
                moi.cloud_occupe.set(false);
                match r {
                    Ok(m) => {
                        let dernier = config::lire("site_cloud").filter(|_| reouvrir).and_then(|id| m.sites.iter().find(|s| s.id == id && s.en_ligne).cloned());
                        moi.afficher_sites(jeton, m);
                        if let Some(site) = dernier {
                            moi.ouvrir_site(site);
                        }
                    }
                    Err(e) if e.session_perdue() => moi.cloud_expire(),
                    Err(e) => moi.montrer_serveur(Some(&e.message())),
                }
            }
        });
    }

    fn afficher_sites(self: &Rc<Self>, jeton: String, m: Moi) {
        let faible = Rc::downgrade(self);
        self.cloud.montrer_sites(&m.compte, &m.sites, move |site| {
            if let Some(f) = faible.upgrade() {
                f.ouvrir_site(site);
            }
        });
        *self.sites_cloud.borrow_mut() = m.sites;
        *self.etat_cloud.borrow_mut() = Some(EtatCloud { jeton });
        self.pile.set_visible_child_name("cloud");
    }

    /// Le jeton est révoqué ou expiré : on l'oublie et on revient au choix du serveur.
    /// Jeton du cloud refusé. Un serveur RIP local ouvert reste ouvert : seul le jeton est oublié.
    fn cloud_expire(self: &Rc<Self>) {
        let local = self.client.borrow().as_ref().is_some_and(|c| !c.est_cloud());
        if local {
            self.oublier_cloud();
            return;
        }
        self.arreter_minuterie();
        self.oublier_cloud();
        self.montrer_serveur(Some("Connexion au cloud expirée : se reconnecter."));
    }

    /// Efface le jeton, le dernier site et le serveur cloud ouvert (un serveur local reste ouvert).
    fn oublier_cloud(&self) {
        cloud::oublier_jeton();
        config::supprimer("site_cloud");
        self.reinitialiser_notifications_cloud();
        self.sites_cloud.borrow_mut().clear();
        *self.etat_cloud.borrow_mut() = None;
        if self.client.borrow().as_ref().is_none_or(|c| c.est_cloud()) {
            config::supprimer("mode");
            self.action_deconnecter.set_enabled(false);
            self.action_signaler.set_enabled(false);
        }
        if self.client.borrow().as_ref().is_some_and(|c| c.est_cloud()) {
            *self.client.borrow_mut() = None;
            *self.session.borrow_mut() = Session::default();
            *self.donnees.borrow_mut() = Donnees::default();
            self.travaux.maj(&[], None);
        }
    }

    /// Ouvre un site du compte : son adresse propre, avec le jeton sur chaque requête.
    fn ouvrir_site(self: &Rc<Self>, site: Site) {
        let Some(jeton) = self.etat_cloud.borrow().as_ref().map(|e| e.jeton.clone()) else { return };
        let Some(adresse) = config::normaliser_adresse(&site.adresse) else {
            self.toast("Adresse du site invalide.");
            return;
        };
        if self.cloud_occupe.replace(true) {
            return;
        }
        let client = Arc::new(Client::cloud(&adresse, &jeton));
        self.cloud.montrer_attente(&format!("Ouverture de {}…", site.nom), false);
        self.pile.set_visible_child_name("cloud");
        glib::spawn_future_local({
            let moi = self.clone();
            async move {
                let c = client.clone();
                let r = gio::spawn_blocking(move || c.session()).await.unwrap_or_else(|_| Err(Erreur::locale("erreur_interne", None)));
                moi.cloud_occupe.set(false);
                match r {
                    Ok(session) => {
                        config::ecrire("mode", "cloud");
                        config::ecrire("site_cloud", &site.id);
                        moi.installer_client(client, session);
                    }
                    Err(e) if e.session_perdue() => moi.cloud_expire(),
                    Err(e) => {
                        // Retour à la liste des sites, relue (un site a pu passer hors ligne ou
                        // revenir), avec la raison.
                        let jeton = moi.etat_cloud.borrow().as_ref().map(|e| e.jeton.clone());
                        if let Some(jeton) = jeton {
                            moi.charger_sites(jeton, false);
                        }
                        moi.toast(&format!("Ouverture de {} impossible : {}", site.nom, e.message()));
                    }
                }
            }
        });
    }

    /// « Se déconnecter du cloud » : le jeton est oublié tout de suite, puis révoqué en arrière-plan.
    fn deconnexion_cloud(self: &Rc<Self>) {
        self.arreter_minuterie();
        self.cloud_annule.borrow().store(true, Ordering::Relaxed);
        self.cloud_occupe.set(false);
        let jeton = self.etat_cloud.borrow().as_ref().map(|e| e.jeton.clone()).or_else(|| cloud::jeton_retenu(&cloud::plateforme()));
        self.oublier_cloud();
        if let Some(jeton) = jeton {
            let plateforme = cloud::plateforme();
            glib::spawn_future_local(async move {
                let _ = gio::spawn_blocking(move || cloud::deconnecter(&plateforme, &jeton)).await;
            });
        }
        self.montrer_serveur(Some("Déconnecté du cloud."));
    }

    fn valider_identification(self: &Rc<Self>) {
        let (nom, mdp) = (self.ident.nom.text().to_string(), self.ident.mot_de_passe.text().to_string());
        if nom.trim().is_empty() {
            self.toast("Saisir le nom d'utilisateur.");
            return;
        }
        self.ident.bouton.set_sensitive(false);
        self.lancer_res(
            move |c| {
                c.connecter(nom.trim(), &mdp)?;
                c.session()
            },
            |moi, r| {
                moi.ident.bouton.set_sensitive(true);
                match r {
                    Ok(s) => {
                        *moi.session.borrow_mut() = s;
                        moi.entrer();
                    }
                    Err(e) => moi.toast(&e.message()),
                }
            },
        );
    }

    fn deconnecter(self: &Rc<Self>) {
        if self.client.borrow().as_ref().is_some_and(|c| c.est_cloud()) {
            self.deconnexion_cloud();
            return;
        }
        self.arreter_minuterie();
        self.lancer_res(|c| c.deconnecter(), |moi, _| {
            *moi.session.borrow_mut() = Session::default();
            moi.montrer_identification(None);
        });
    }

    fn arreter_minuterie(&self) {
        if let Some(id) = self.minuterie.borrow_mut().take() {
            id.remove();
        }
    }

    /// Connecté : écran principal et rafraîchissement toutes les 3 secondes.
    fn entrer(self: &Rc<Self>) {
        let cloud = self.client.borrow().as_ref().is_some_and(|c| c.est_cloud());
        self.action_deconnecter.set_enabled(cloud || self.session.borrow().utilisateur.is_some());
        self.action_signaler.set_enabled(true);
        self.pile.set_visible_child_name("principal");
        self.hors_ligne.set(false);
        self.en_vol.set(false);
        self.rafraichir();
        self.arreter_minuterie();
        let f = Rc::downgrade(self);
        let id = glib::timeout_add_seconds_local(3, move || match f.upgrade() {
            Some(f) => {
                f.rafraichir();
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
        *self.minuterie.borrow_mut() = Some(id);
        let en_attente = std::mem::take(&mut *self.fichiers_en_attente.borrow_mut());
        if !en_attente.is_empty() {
            let _ = self.cmd.try_send(Commande::Envoyer(en_attente));
        }
    }

    // --- Navigation ---

    fn aller_a(self: &Rc<Self>, nom: &str) {
        *self.page.borrow_mut() = nom.to_string();
        self.contenu.set_visible_child_name(nom);
        let travaux = nom == "travaux";
        self.groupe_boutons.set_visible(travaux);
        self.bascule_inspecteur.set_visible(travaux);
        self.separation_inspecteur.set_show_sidebar(travaux && self.bascule_inspecteur.is_active());
        self.titre_pile.set_visible_child_name(if travaux { "recherche" } else { "titre" });
        self.titre_page.set_title(match nom {
            "machines" => "Machines",
            _ => "Système",
        });
        if self.client.borrow().is_some() {
            self.rafraichir();
        }
    }

    // --- Rafraîchissement ---

    fn rafraichir(self: &Rc<Self>) {
        if self.en_vol.get() || self.client.borrow().is_none() {
            return;
        }
        self.en_vol.set(true);
        let avec_systeme = *self.page.borrow() == "systeme";
        self.lancer_res(
            move |c| -> Resultat<Instantane> {
                let (t, f, m) = (c.travaux()?, c.file()?, c.machines()?);
                let s = if avec_systeme { Some(c.systeme()?) } else { None };
                Ok((t, f, m, s))
            },
            |moi, r| {
                moi.en_vol.set(false);
                match r {
                    Ok(inst) => {
                        moi.hors_ligne.set(false);
                        moi.appliquer(inst);
                    }
                    Err(e) if e.session_perdue() => moi.erreur(&e),
                    Err(e) => {
                        if !moi.hors_ligne.replace(true) {
                            moi.toast(&e.message());
                        }
                    }
                }
            },
        );
    }

    fn appliquer(self: &Rc<Self>, (travaux, file, machines, systeme): Instantane) {
        self.notifier(&travaux, &file);
        *self.donnees.borrow_mut() = Donnees { travaux, file, machines };
        self.afficher_travaux();
        let d = self.donnees.borrow();
        self.machines.maj(&d.machines, &d.file);
        if let Some(s) = systeme {
            self.systeme.maj(&s);
        }
        drop(d);
        self.maj_inspecteur();
    }

    /// Tableau, filtré par la recherche (nom ou dossier).
    fn afficher_travaux(&self) {
        let q = self.recherche.text().to_lowercase();
        let d = self.donnees.borrow();
        let filtres: Vec<Travail> = d.travaux.iter().filter(|t| q.is_empty() || t.nom.to_lowercase().contains(&q) || t.dossier().to_lowercase().contains(&q)).cloned().collect();
        self.travaux.maj(&filtres, self.choisi.borrow().as_deref());
    }

    fn maj_inspecteur(&self) {
        let d = self.donnees.borrow();
        let choisi = self.choisi.borrow().clone();
        let travail = choisi.as_deref().and_then(|id| d.travaux.iter().find(|t| t.id == id));
        self.inspecteur.maj(travail, &d.file, &d.machines);

        // Suspendre / Reprendre selon les sorties du travail.
        let sorties: Vec<&Sortie> = choisi.as_deref().map(|id| d.file.iter().filter(|s| s.travail == id).collect()).unwrap_or_default();
        let a_suspendre = sorties.iter().any(|s| matches!(s.etat, EtatSortie::EnAttente | EtatSortie::EnCours));
        let a_reprendre = sorties.iter().any(|s| s.etat == EtatSortie::Suspendue);
        if !a_suspendre && a_reprendre {
            self.contenu_suspendre.set_label("Reprendre");
            self.contenu_suspendre.set_icon_name("media-playback-start-symbolic");
        } else {
            self.contenu_suspendre.set_label("Suspendre");
            self.contenu_suspendre.set_icon_name("media-playback-pause-symbolic");
        }
        self.bouton_suspendre.set_sensitive(a_suspendre || a_reprendre);
        self.bouton_imprimer.set_sensitive(travail.is_some_and(|t| t.statut == StatutTravail::Termine));
        self.bouton_epreuve.set_sensitive(travail.is_some_and(|t| t.statut == StatutTravail::Termine));
    }

    // --- Notifications ---

    fn notifier(&self, travaux: &[Travail], file: &[Sortie]) {
        let mut suivi = self.suivi.borrow_mut();
        if suivi.amorce {
            for t in travaux {
                let Some(avant) = suivi.travaux.get(&t.id) else { continue };
                if !matches!(avant, StatutTravail::EnAttente | StatutTravail::EnCours) {
                    continue;
                }
                match t.statut {
                    StatutTravail::Termine => self.notification(&format!("travail-{}", t.id), "Travail terminé", &t.nom),
                    StatutTravail::Echec => {
                        let motif = t.code_erreur.as_deref().map(|c| crate::libelles::libelle(c).unwrap_or(c).to_string()).unwrap_or_default();
                        self.notification(&format!("travail-{}", t.id), "Échec d'un travail", &format!("{} {motif}", t.nom));
                    }
                    _ => {}
                }
            }
            for s in file {
                let Some(avant) = suivi.sorties.get(&s.id) else { continue };
                if !avant.active() {
                    continue;
                }
                let machine = self.donnees.borrow().machines.iter().find(|m| m.id == s.machine).map_or_else(|| s.machine.clone(), |m| m.nom.clone());
                let corps = format!("{} · page {} · {machine}", s.nom, s.page);
                let decoupe = s.operation.as_deref() == Some("decoupe");
                match s.etat {
                    EtatSortie::Terminee => self.notification(&format!("sortie-{}", s.id), if decoupe { "Découpe terminée" } else { "Impression terminée" }, &corps),
                    EtatSortie::Echec => self.notification(&format!("sortie-{}", s.id), if decoupe { "Échec de la découpe" } else { "Échec de l'impression" }, &corps),
                    _ => {}
                }
            }
        }
        suivi.travaux = travaux.iter().map(|t| (t.id.clone(), t.statut)).collect();
        suivi.sorties = file.iter().map(|s| (s.id.clone(), s.etat)).collect();
        suivi.amorce = true;
    }

    fn notification(&self, id: &str, titre: &str, corps: &str) {
        let n = gio::Notification::new(titre);
        n.set_body(Some(corps.trim()));
        n.set_default_action("app.montrer");
        self.app.send_notification(Some(id), &n);
    }

    // --- Notifications du cloud ---

    /// Interrogation toutes les 60 s tant qu'un jeton est retenu, quel que soit le serveur ouvert.
    fn demarrer_notifications_cloud(self: &Rc<Self>) {
        let f = Rc::downgrade(self);
        glib::timeout_add_seconds_local(PERIODE_NOTIFICATIONS, move || match f.upgrade() {
            Some(f) => {
                f.interroger_notifications();
                glib::ControlFlow::Continue
            }
            None => glib::ControlFlow::Break,
        });
        self.interroger_notifications();
    }

    /// Oublie le curseur (déconnexion, autre compte, réglage rallumé).
    fn reinitialiser_notifications_cloud(&self) {
        config::supprimer(CLE_CURSEUR);
        self.curseur_notifications.set(Curseur::default());
    }

    /// Première connexion au cloud : le toast annonce les notifications (une seule fois).
    fn annoncer_notifications_cloud(&self) {
        if config::lire(CLE_ANNONCE).is_some() {
            return;
        }
        config::ecrire(CLE_ANNONCE, "oui");
        if notifications_cloud_actives() {
            self.toast("Les notifications du cloud sont activées (site hors ligne, nouvelle app). Réglage : menu principal > Notifications du cloud.");
        }
    }

    /// Un tour : interroge la plate-forme (fil à part), affiche les nouveautés. Erreur réseau :
    /// silence, au tour suivant. 401 : comme une connexion expirée.
    fn interroger_notifications(self: &Rc<Self>) {
        if !notifications_cloud_actives() || self.notifications_en_vol.get() {
            return;
        }
        let plateforme = cloud::plateforme();
        let Some(jeton) = cloud::jeton_retenu(&plateforme) else { return };
        self.notifications_en_vol.set(true);
        let moi = self.clone();
        glib::spawn_future_local(async move {
            for _ in 0..RELANCES_MAX {
                let mut curseur = moi.curseur_notifications.get();
                let (p, j, apres) = (plateforme.clone(), jeton.clone(), curseur.apres());
                let r = gio::spawn_blocking(move || cloud::notifications(&p, &j, apres)).await.unwrap_or_else(|_| Err(Erreur::locale("erreur_interne", None)));
                // Déconnecté (ou autre compte) pendant l'appel : la réponse ne compte plus.
                if cloud::jeton_retenu(&plateforme).as_deref() != Some(jeton.as_str()) {
                    break;
                }
                match r {
                    Ok(rep) => {
                        let suite = curseur.absorber(rep);
                        moi.curseur_notifications.set(curseur);
                        if let Some(v) = curseur.a_retenir() {
                            config::ecrire(CLE_CURSEUR, &v);
                        }
                        for n in &suite.a_afficher {
                            moi.notification_cloud(n);
                        }
                        if !suite.relancer {
                            break;
                        }
                    }
                    Err(e) if e.session_perdue() => {
                        moi.notifications_en_vol.set(false);
                        moi.cloud_expire();
                        return;
                    }
                    Err(_) => break,
                }
            }
            moi.notifications_en_vol.set(false);
        });
    }

    fn notification_cloud(&self, n: &NotificationCloud) {
        let notif = gio::Notification::new(&n.titre);
        notif.set_body(Some(n.corps.trim()));
        let parametre = notifications_cloud::encoder_cible(n.site.as_deref(), &n.lien);
        notif.set_default_action_and_target_value("app.ouvrir-notification-cloud", Some(&parametre.to_variant()));
        self.app.send_notification(Some(&format!("cloud-{}", n.id)), &notif);
    }

    /// Clic sur une notification du cloud : le site s'il est dans le compte, sinon le lien.
    pub fn ouvrir_notification_cloud(self: &Rc<Self>, parametre: &str) {
        self.fen.present();
        let (site, lien) = notifications_cloud::decoder_cible(parametre);
        // Sites pas encore listés (app sur un serveur local) : on les lit d'abord.
        if self.sites_cloud.borrow().is_empty()
            && site.is_some()
            && let Some(jeton) = cloud::jeton_retenu(&cloud::plateforme())
        {
            let moi = self.clone();
            glib::spawn_future_local(async move {
                let (plateforme, j) = (cloud::plateforme(), jeton.clone());
                match gio::spawn_blocking(move || cloud::moi(&plateforme, &j)).await.unwrap_or_else(|_| Err(Erreur::locale("erreur_interne", None))) {
                    Ok(m) => {
                        *moi.sites_cloud.borrow_mut() = m.sites.clone();
                        if moi.etat_cloud.borrow().is_none() {
                            *moi.etat_cloud.borrow_mut() = Some(EtatCloud { jeton });
                        }
                        moi.suivre_cible(site.as_deref(), &lien);
                    }
                    Err(e) if e.session_perdue() => moi.cloud_expire(),
                    Err(_) => moi.suivre_cible(None, &lien),
                }
            });
            return;
        }
        self.suivre_cible(site.as_deref(), &lien);
    }

    fn suivre_cible(self: &Rc<Self>, site: Option<&str>, lien: &str) {
        let sites = self.sites_cloud.borrow().clone();
        match notifications_cloud::cible(site, lien, &sites) {
            Some(Cible::Site(id)) if self.etat_cloud.borrow().is_some() => {
                if let Some(s) = sites.into_iter().find(|s| s.id == id) {
                    self.ouvrir_site(s);
                }
            }
            Some(Cible::Site(_)) | None => {
                if !lien.trim().is_empty() {
                    gtk::UriLauncher::new(lien.trim()).launch(Some(&self.fen), gio::Cancellable::NONE, |_| {});
                }
            }
            Some(Cible::Lien(url)) => gtk::UriLauncher::new(&url).launch(Some(&self.fen), gio::Cancellable::NONE, |_| {}),
        }
    }

    // --- Commandes ---

    fn traiter(self: &Rc<Self>, c: Commande) {
        match c {
            Commande::Rafraichir => self.rafraichir(),
            Commande::Choisir(id) => {
                *self.choisi.borrow_mut() = id;
                self.maj_inspecteur();
            }
            Commande::Apercu { travail, page } => {
                let id = travail.clone();
                self.lancer_res(move |c| c.apercu(&travail, page), move |moi, r| match r {
                    Err(e) if e.session_perdue() => moi.erreur(&e),
                    r => moi.inspecteur.apercu_recu(&id, page, r.map_err(|e| e.message())),
                });
            }
            Commande::ImprimerSelection => {
                let (Some((t, page)), Some(machine)) = (self.inspecteur.courant(), self.inspecteur.machine_choisie()) else { return };
                let _ = self.cmd.try_send(Commande::Imprimer { travail: t.id, page, machine });
            }
            Commande::Imprimer { travail, page, machine } => {
                self.lancer(move |c| c.imprimer(&travail, page, &machine), |moi, ()| {
                    moi.toast("Ajouté à la file d'attente.");
                    moi.en_vol.set(false);
                    moi.rafraichir();
                });
            }
            Commande::EpreuveSelection => {
                if let Some((t, page)) = self.inspecteur.courant() {
                    let _ = self.cmd.try_send(Commande::Epreuve { travail: t.id, page });
                }
            }
            Commande::Epreuve { travail, page } => self.epreuve(travail, page),
            Commande::SuspendreSelection => {
                let Some(id) = self.choisi.borrow().clone() else { return };
                let d = self.donnees.borrow();
                let mine: Vec<&Sortie> = d.file.iter().filter(|s| s.travail == id).collect();
                let (action, etats): (&'static str, &[EtatSortie]) = if mine.iter().any(|s| matches!(s.etat, EtatSortie::EnAttente | EtatSortie::EnCours)) { ("suspendre", &[EtatSortie::EnAttente, EtatSortie::EnCours]) } else { ("reprendre", &[EtatSortie::Suspendue]) };
                let ids: Vec<String> = mine.iter().filter(|s| etats.contains(&s.etat)).map(|s| s.id.clone()).collect();
                drop(d);
                self.lancer(
                    move |c| {
                        for i in &ids {
                            c.agir_sur_sortie(i, action)?;
                        }
                        Ok(())
                    },
                    |moi, ()| {
                        moi.en_vol.set(false);
                        moi.rafraichir();
                    },
                );
            }
            Commande::Relancer(id) => {
                self.lancer(move |c| c.relancer(&id), |moi, ()| {
                    moi.toast("Rendu relancé.");
                    moi.en_vol.set(false);
                    moi.rafraichir();
                });
            }
            Commande::Supprimer(id) => self.confirmer_suppression(id),
            Commande::Sortie { id, action } => {
                self.lancer(move |c| c.agir_sur_sortie(&id, action), |moi, ()| {
                    moi.en_vol.set(false);
                    moi.rafraichir();
                });
            }
            Commande::Envoyer(chemins) => {
                let client = self.client.borrow().clone();
                match client {
                    Some(c) if self.pile.visible_child_name().as_deref() == Some("principal") => envoi::ouvrir(&self.fen, c, chemins, self.cmd.clone()),
                    _ => self.fichiers_en_attente.borrow_mut().extend(chemins),
                }
            }
            Commande::Erreur(e) => self.erreur(&e),
            Commande::Message(m) => self.toast(&m),
        }
    }

    fn choisir_fichiers(self: &Rc<Self>) {
        let filtre = gtk::FileFilter::new();
        filtre.set_name(Some("PDF, SVG, TIFF, PNG, JPEG"));
        for e in envoi::EXTENSIONS {
            filtre.add_suffix(e);
        }
        let tous = gtk::FileFilter::new();
        tous.set_name(Some("Tous les fichiers"));
        tous.add_pattern("*");
        let filtres = gio::ListStore::new::<gtk::FileFilter>();
        filtres.append(&filtre);
        filtres.append(&tous);
        let dialogue = gtk::FileDialog::builder().title("Envoyer au RIP").filters(&filtres).default_filter(&filtre).build();
        let cmd = self.cmd.clone();
        dialogue.open_multiple(Some(&self.fen), gio::Cancellable::NONE, move |r| {
            if let Ok(liste) = r {
                let chemins: Vec<PathBuf> = (0..liste.n_items()).filter_map(|i| liste.item(i).and_downcast::<gio::File>()).filter_map(|f| f.path()).collect();
                if !chemins.is_empty() {
                    let _ = cmd.try_send(Commande::Envoyer(chemins));
                }
            }
        });
    }

    fn epreuve(self: &Rc<Self>, travail: String, page: usize) {
        let nom = self.donnees.borrow().travaux.iter().find(|t| t.id == travail).map(|t| t.nom.clone()).unwrap_or_else(|| "epreuve".into());
        let base = std::path::Path::new(&nom).file_stem().map_or_else(|| "epreuve".to_string(), |s| s.to_string_lossy().into_owned());
        let dialogue = gtk::FileDialog::builder().title("Enregistrer l'épreuve TIFF").initial_name(format!("{base}-p{page}.tif")).build();
        let moi = self.clone();
        dialogue.save(Some(&self.fen), gio::Cancellable::NONE, move |r| {
            let Some(chemin) = r.ok().and_then(|f| f.path()) else { return };
            moi.toast("Préparation de l'épreuve… (elle peut prendre un moment)");
            let affiche = chemin.display().to_string();
            moi.lancer(move |c| c.epreuve(&travail, page, &chemin), move |moi, ()| moi.toast(&format!("Épreuve enregistrée : {affiche}")));
        });
    }

    fn confirmer_suppression(self: &Rc<Self>, id: String) {
        let nom = self.donnees.borrow().travaux.iter().find(|t| t.id == id).map(|t| t.nom.clone()).unwrap_or_default();
        let dialogue = adw::MessageDialog::builder().transient_for(&self.fen).heading("Supprimer ce travail ?").body(format!("« {nom} » sera supprimé du serveur avec ses rendus. Cette action est définitive.")).build();
        dialogue.add_responses(&[("annuler", "Annuler"), ("supprimer", "Supprimer")]);
        dialogue.set_response_appearance("supprimer", adw::ResponseAppearance::Destructive);
        dialogue.set_default_response(Some("annuler"));
        dialogue.set_close_response("annuler");
        let moi = self.clone();
        dialogue.connect_response(None, move |_, reponse| {
            if reponse != "supprimer" {
                return;
            }
            let id = id.clone();
            moi.lancer(move |c| c.supprimer(&id), |moi, ()| {
                moi.toast("Travail supprimé.");
                *moi.choisi.borrow_mut() = None;
                moi.en_vol.set(false);
                moi.rafraichir();
            });
        });
        dialogue.present();
    }

    /// Écrans d'administration (supports, règles, tarifs, pont ERP, sauvegarde…) pas encore
    /// natifs : l'écran complet du serveur dans une fenêtre à part, avec la signature du
    /// client. Passerelle temporaire, à retirer quand ces écrans seront natifs.
    fn administration(&self) {
        use webkit::prelude::*;
        let Some(client) = self.client.borrow().clone() else { return };
        if client.est_cloud() {
            self.toast("Indisponible à distance pour l'instant.");
            return;
        }
        let vue = webkit::WebView::new();
        if let Some(r) = WebViewExt::settings(&vue) {
            r.set_user_agent(Some(&format!("Mozilla/5.0 EKO-RIP-Client/{VERSION} (Linux)")));
        }
        vue.load_uri(&format!("{}/", client.base()));
        // Liens « Aide » (nouvel onglet) de l'écran du serveur : dans le navigateur par défaut.
        vue.connect_create(|vue, action| {
            let uri = action.clone().request().and_then(|r| r.uri()).map(|u| u.to_string()).unwrap_or_default();
            if uri.starts_with("https://") {
                let parent = vue.root().and_downcast::<gtk::Window>();
                gtk::UriLauncher::new(&uri).launch(parent.as_ref(), gio::Cancellable::NONE, |_| {});
            }
            None
        });
        let f = adw::Window::builder().title("Administration — E-KO RIP Center").default_width(1200).default_height(820).transient_for(&self.fen).build();
        let barre = adw::ToolbarView::new();
        barre.add_top_bar(&adw::HeaderBar::new());
        barre.set_content(Some(&vue));
        f.set_content(Some(&barre));
        f.present();
    }

    /// Fenêtre « Signaler un problème… » : le rapport part au serveur, qui y joint son journal.
    fn signaler(self: &Rc<Self>) {
        use crate::rapport;
        let titre = adw::EntryRow::builder().title("Titre").build();
        let email = adw::EntryRow::builder().title("E-mail (facultatif, pour être recontacté)").input_purpose(gtk::InputPurpose::Email).build();
        let journal = adw::SwitchRow::builder().title("Joindre le journal du serveur").subtitle("Noms de fichiers masqués").active(true).build();
        let saisie = gtk::Frame::new(None);
        let description = gtk::TextView::builder().wrap_mode(gtk::WrapMode::WordChar).top_margin(8).bottom_margin(8).left_margin(8).right_margin(8).accessible_role(gtk::AccessibleRole::TextBox).build();
        let defilement = gtk::ScrolledWindow::builder().child(&description).min_content_height(160).vexpand(true).build();
        saisie.set_child(Some(&defilement));
        let etiquette = gtk::Label::builder().label("Description").xalign(0.0).css_classes(["heading"]).build();
        let note = gtk::Label::builder()
            .label("Le titre et la description seront publiés sur GitHub (dépôt public) : n'y mettez pas d'information confidentielle. Le journal et l'e-mail restent privés.")
            .wrap(true)
            .xalign(0.0)
            .css_classes(["caption", "dim-label"])
            .build();
        let groupe = adw::PreferencesGroup::new();
        groupe.add(&titre);
        groupe.add(&email);
        groupe.add(&journal);
        let etat = gtk::Label::builder().xalign(0.0).wrap(true).css_classes(["error"]).visible(false).build();
        let boite = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(8).margin_top(12).margin_bottom(12).margin_start(12).margin_end(12).build();
        for w in [groupe.upcast_ref::<gtk::Widget>(), etiquette.upcast_ref(), saisie.upcast_ref(), note.upcast_ref(), etat.upcast_ref()] {
            boite.append(w);
        }
        let annuler = gtk::Button::with_label("Annuler");
        let envoyer = gtk::Button::builder().label("Envoyer").css_classes(["suggested-action"]).build();
        let entete = adw::HeaderBar::builder().show_end_title_buttons(false).show_start_title_buttons(false).build();
        entete.pack_start(&annuler);
        entete.pack_end(&envoyer);
        let barre = adw::ToolbarView::new();
        barre.add_top_bar(&entete);
        barre.set_content(Some(&boite));
        let fenetre = adw::Window::builder().title("Signaler un problème").modal(true).transient_for(&self.fen).default_width(520).content(&barre).build();
        let f = fenetre.clone();
        annuler.connect_clicked(move |_| f.close());
        let moi = self.clone();
        let f = fenetre.clone();
        envoyer.connect_clicked(move |b| {
            let tampon = description.buffer();
            let texte = tampon.text(&tampon.start_iter(), &tampon.end_iter(), false).to_string();
            if titre.text().trim().is_empty() || texte.trim().is_empty() {
                etat.set_label("Le titre et la description sont obligatoires.");
                etat.set_visible(true);
                return;
            }
            let corps = rapport::corps(&titre.text(), &texte, &email.text(), journal.is_active(), VERSION, &crate::telemetrie::os());
            etat.set_visible(false);
            b.set_sensitive(false);
            let (b, f, etat) = (b.clone(), f.clone(), etat.clone());
            moi.lancer_res(move |c| c.rapporter(corps), move |moi, r| match r {
                Ok(reference) => {
                    f.close();
                    moi.toast(&format!("Merci, rapport envoyé (référence {reference})."));
                }
                Err(e) if e.session_perdue() => {
                    f.close();
                    moi.erreur(&e);
                }
                Err(e) => {
                    b.set_sensitive(true);
                    etat.set_label(&rapport::message_erreur(&e));
                    etat.set_visible(true);
                }
            });
        });
        fenetre.present();
    }

    fn ouvrir_adresse(&self, url: &str) {
        gtk::UriLauncher::new(url).launch(Some(&self.fen), gio::Cancellable::NONE, |_| {});
    }

    fn a_propos(&self) {
        let a = adw::AboutWindow::builder().transient_for(&self.fen).application_name("E-KO RIP Center").application_icon(ICONE).version(VERSION).developer_name("E-KO").comments("Client Linux du RIP d'impression grand format.").build();
        a.present();
    }
}
