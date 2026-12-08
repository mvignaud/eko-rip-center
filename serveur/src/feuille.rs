//! Imposition pour presses feuille à feuille (toner, jet d'encre à plat) : plusieurs pages
//! du travail sur une même feuille, recto et verso. Pendant de `imbrication` (rouleaux),
//! sans lien avec une machine : le résultat est un PDF dont chaque page est une face de
//! feuille, dans l'ordre recto, verso, recto, verso… ; le pilote de la presse décide du
//! recto verso à l'envoi.
//!
//! Les calculs (ordre des pages, retrait du dos, empilement) sont séparés du dessin : ils
//! rendent des `Face`, que `composer` met en PDF. Tout est en points ; les réglages venus
//! de l'écran sont en millimètres (`PT_PAR_MM`).

use crate::imbrication::{PT_PAR_MM, Taille, matrice_pose, page_en_formulaire};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};
use serde::Deserialize;

/// Écart toléré (points) sur les tailles : une MediaBox en flottant 32 bits arrondit de ~0,001 pt.
const TOLERANCE: f64 = 0.01;

/// Réglages communs à tous les modes.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Reglages {
    /// Feuille de la presse (largeur × hauteur, en points) dans le sens de sortie.
    pub feuille: TailleFeuille,
    /// Marge non imprimable tout autour, en points (la presse n'imprime pas au bord).
    #[serde(default = "marge_defaut")]
    pub marge: f64,
    /// Fond perdu déjà contenu dans chaque page source, en points : la coupe est à cette
    /// distance du bord de la page.
    #[serde(default)]
    pub fond_perdu: f64,
    /// Espace entre deux coupes voisines, en points.
    #[serde(default)]
    pub gouttiere: f64,
    /// Traits de coupe et de pli.
    #[serde(default = "vrai")]
    pub reperes: bool,
}

fn marge_defaut() -> f64 {
    5.0 * PT_PAR_MM
}

fn vrai() -> bool {
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct TailleFeuille {
    pub largeur: f64,
    pub hauteur: f64,
}

impl Reglages {
    #[cfg(test)]
    pub fn en_mm(largeur_mm: f64, hauteur_mm: f64) -> Reglages {
        Reglages { feuille: TailleFeuille { largeur: largeur_mm * PT_PAR_MM, hauteur: hauteur_mm * PT_PAR_MM }, marge: marge_defaut(), fond_perdu: 0.0, gouttiere: 0.0, reperes: true }
    }

    fn verifier(&self) -> Result<(), String> {
        let ok = |v: f64| v.is_finite() && v >= 0.0;
        if !(self.feuille.largeur > 0.0 && self.feuille.hauteur > 0.0 && ok(self.marge) && ok(self.fond_perdu) && ok(self.gouttiere)) {
            return Err("réglages de feuille invalides".into());
        }
        Ok(())
    }
}

/// Une page posée sur une face : page source (à partir de 0), coin bas gauche de sa
/// **coupe** sur la feuille, et angle (0, 90, 180, 270).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub angle: u16,
}

/// Une face de feuille.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Face {
    pub poses: Vec<Pose>,
    /// Traits de pli verticaux (abscisse en points), pour les livrets.
    pub plis: Vec<f64>,
}

/// Combien de pages de la taille `coupe` tiennent sur la feuille, et en combien de colonnes
/// et de rangées ; `tourne` : pages couchées. L'orientation qui en met le plus gagne.
pub fn capacite(coupe: Taille, r: &Reglages) -> Result<(usize, usize, bool), String> {
    r.verifier()?;
    let (zone_l, zone_h) = (r.feuille.largeur - 2.0 * r.marge, r.feuille.hauteur - 2.0 * r.marge);
    let compte = |l: f64, h: f64| {
        let n = |zone: f64, c: f64| if c <= 0.0 || zone + TOLERANCE < c { 0 } else { ((zone + r.gouttiere + TOLERANCE) / (c + r.gouttiere)).floor() as usize };
        (n(zone_l, l), n(zone_h, h))
    };
    let droit = compte(coupe.largeur, coupe.hauteur);
    let couche = compte(coupe.hauteur, coupe.largeur);
    let (c, t) = if couche.0 * couche.1 > droit.0 * droit.1 { (couche, true) } else { (droit, false) };
    if c.0 * c.1 == 0 {
        return Err(format!("la page ({:.0} × {:.0} mm) ne tient pas sur la feuille", coupe.largeur / PT_PAR_MM, coupe.hauteur / PT_PAR_MM));
    }
    Ok((c.0, c.1, t))
}

/// Répétition (« step & repeat ») : la même page, ou une suite de pages, en grille centrée.
/// `pages` : pages source à placer ; `repetitions` : fois que chaque page est posée sur la
/// feuille. Sans `repetitions`, la feuille est remplie à la page unique.
pub fn repetition(coupe: Taille, r: &Reglages, pages: &[usize], repetitions: Option<usize>) -> Result<Vec<Face>, String> {
    let (colonnes, rangees, tourne) = capacite(coupe, r)?;
    let (pl, ph) = if tourne { (coupe.hauteur, coupe.largeur) } else { (coupe.largeur, coupe.hauteur) };
    let angle = if tourne { 90 } else { 0 };
    let places = colonnes * rangees;
    let par_page = repetitions.unwrap_or(if pages.len() == 1 { places } else { 1 });
    if par_page == 0 {
        return Err("répétitions nulles".into());
    }
    // Suite à placer : chaque page répétée, dans l'ordre.
    let suite: Vec<usize> = pages.iter().flat_map(|p| std::iter::repeat_n(*p, par_page)).collect();
    let (largeur, hauteur) = (colonnes as f64 * (pl + r.gouttiere) - r.gouttiere, rangees as f64 * (ph + r.gouttiere) - r.gouttiere);
    let (x0, y0) = ((r.feuille.largeur - largeur) / 2.0, (r.feuille.hauteur - hauteur) / 2.0);
    Ok(suite
        .chunks(places)
        .map(|morceau| Face {
            poses: morceau
                .iter()
                .enumerate()
                .map(|(k, p)| {
                    // Rangées du haut vers le bas, colonnes de gauche à droite.
                    let (c, l) = (k % colonnes, k / colonnes);
                    Pose { page: *p, x: x0 + c as f64 * (pl + r.gouttiere), y: y0 + (rangees - 1 - l) as f64 * (ph + r.gouttiere), angle }
                })
                .collect(),
            plis: vec![],
        })
        .collect())
}

/// « Couper et empiler » : `nb_pages` pages sur des feuilles à `places` poses ; une fois la
/// pile coupée et les piles superposées, les pages se suivent. La pose `k` de la feuille
/// `s` reçoit la page `k × feuilles + s`. Rend, par feuille, la page de chaque pose
/// (`None` : pose vide en fin de pile).
pub fn ordre_couper_empiler(nb_pages: usize, places: usize) -> Vec<Vec<Option<usize>>> {
    if nb_pages == 0 || places == 0 {
        return vec![];
    }
    let feuilles = nb_pages.div_ceil(places);
    (0..feuilles).map(|s| (0..places).map(|k| Some(k * feuilles + s).filter(|p| *p < nb_pages)).collect()).collect()
}

/// Faces d'un « couper et empiler » de pages d'un même format.
pub fn couper_empiler(coupe: Taille, r: &Reglages, nb_pages: usize) -> Result<Vec<Face>, String> {
    let (colonnes, rangees, tourne) = capacite(coupe, r)?;
    let modele = repetition(coupe, r, &[0], None)?.remove(0);
    debug_assert_eq!(modele.poses.len(), colonnes * rangees);
    let angle = if tourne { 90 } else { 0 };
    Ok(ordre_couper_empiler(nb_pages, colonnes * rangees)
        .into_iter()
        .map(|pages| Face { poses: modele.poses.iter().zip(pages).filter_map(|(p, page)| page.map(|page| Pose { page, angle, ..*p })).collect(), plis: vec![] })
        .collect())
}

/// Ordre des pages d'un livret piqué : par feuille pliée, `[recto gauche, recto droite,
/// verso gauche, verso droite]` ; `None` : page blanche (le total est complété à un
/// multiple de 4). Pages numérotées à partir de 0.
pub fn ordre_livret(nb_pages: usize) -> Vec<[Option<usize>; 4]> {
    let n = nb_pages.next_multiple_of(4);
    let page = |p: usize| Some(p).filter(|p| *p < nb_pages);
    (0..n / 4).map(|s| [page(n - 1 - 2 * s), page(2 * s), page(2 * s + 1), page(n - 2 - 2 * s)]).collect()
}

/// Retrait du dos (« creep ») de la feuille pliée `s` sur `feuilles`, en points : la feuille
/// extérieure (0) ne bouge pas, chaque feuille intérieure rapproche son contenu du pli de
/// `epaisseur` de plus que la précédente, pour que la coupe de tranche ne rogne pas les
/// pages intérieures.
pub fn retrait_dos(s: usize, epaisseur: f64) -> f64 {
    s as f64 * epaisseur
}

/// Faces d'un livret piqué : une feuille pliée par recto verso, deux pages côte à côte,
/// pli au milieu de la feuille. `epaisseur` : retrait du dos par feuille, en points.
pub fn livret(coupe: Taille, r: &Reglages, nb_pages: usize, epaisseur: f64) -> Result<Vec<Face>, String> {
    r.verifier()?;
    if nb_pages == 0 {
        return Err("aucune page".into());
    }
    if !epaisseur.is_finite() || epaisseur < 0.0 {
        return Err("épaisseur de papier invalide".into());
    }
    let (zone_l, zone_h) = (r.feuille.largeur - 2.0 * r.marge, r.feuille.hauteur - 2.0 * r.marge);
    if 2.0 * coupe.largeur > zone_l + TOLERANCE || coupe.hauteur > zone_h + TOLERANCE {
        return Err(format!("deux pages de {:.0} × {:.0} mm ne tiennent pas sur la feuille", coupe.largeur / PT_PAR_MM, coupe.hauteur / PT_PAR_MM));
    }
    let milieu = r.feuille.largeur / 2.0;
    let y = (r.feuille.hauteur - coupe.hauteur) / 2.0;
    let ordre = ordre_livret(nb_pages);
    let mut faces = vec![];
    for (s, [rg, rd, vg, vd]) in ordre.into_iter().enumerate() {
        let retrait = retrait_dos(s, epaisseur);
        // Recto : la page gauche glisse vers le pli (à droite), la page droite vers la gauche.
        for (gauche, droite) in [(rg, rd), (vg, vd)] {
            let mut poses = vec![];
            if let Some(page) = gauche {
                poses.push(Pose { page, x: milieu - coupe.largeur + retrait, y, angle: 0 });
            }
            if let Some(page) = droite {
                poses.push(Pose { page, x: milieu - retrait, y, angle: 0 });
            }
            faces.push(Face { poses, plis: vec![milieu] });
        }
    }
    Ok(faces)
}

/// Cahiers (dos carré cousu ou collé) : le livret par paquets de `pages_par_cahier` pages
/// (multiple de 4), chaque cahier avec son propre retrait de dos ; le dernier est
/// complété par des pages blanches. Les pages se suivent d'un cahier à l'autre.
pub fn cahiers(coupe: Taille, r: &Reglages, nb_pages: usize, pages_par_cahier: usize, epaisseur: f64) -> Result<Vec<Face>, String> {
    if pages_par_cahier == 0 || !pages_par_cahier.is_multiple_of(4) {
        return Err("un cahier compte un multiple de 4 pages".into());
    }
    let mut faces = vec![];
    for debut in (0..nb_pages).step_by(pages_par_cahier) {
        let n = pages_par_cahier.min(nb_pages - debut);
        for mut f in livret(coupe, r, n, epaisseur)? {
            for p in &mut f.poses {
                p.page += debut;
            }
            faces.push(f);
        }
    }
    Ok(faces)
}

/// Traits de coupe (aux quatre coins de la coupe, hors fond perdu) et de pli.
fn reperes(face: &Face, coupes: &[(f64, f64, f64, f64)], r: &Reglages) -> String {
    let mut s = String::from("q 0 0 0 1 K 0.25 w\n");
    let (decalage, longueur) = (r.fond_perdu + 1.0 * PT_PAR_MM, 3.0 * PT_PAR_MM);
    for &(x, y, l, h) in coupes {
        for (cx, sx) in [(x, -1.0), (x + l, 1.0)] {
            for (cy, sy) in [(y, -1.0), (y + h, 1.0)] {
                // Les traits sortent de la coupe : on les garde dans la feuille.
                let (hx0, hx1) = (cx + sx * decalage, cx + sx * (decalage + longueur));
                let (vy0, vy1) = (cy + sy * decalage, cy + sy * (decalage + longueur));
                let dans = |v: f64, max: f64| (0.0..=max).contains(&v);
                if dans(hx0, r.feuille.largeur) && dans(hx1, r.feuille.largeur) {
                    s += &format!("{hx0:.3} {cy:.3} m {hx1:.3} {cy:.3} l S\n");
                }
                if dans(vy0, r.feuille.hauteur) && dans(vy1, r.feuille.hauteur) {
                    s += &format!("{cx:.3} {vy0:.3} m {cx:.3} {vy1:.3} l S\n");
                }
            }
        }
    }
    for x in &face.plis {
        let h = r.feuille.hauteur;
        s += &format!("{x:.3} 0 m {x:.3} {:.3} l S {x:.3} {:.3} m {x:.3} {h:.3} l S\n", 3.0 * PT_PAR_MM, h - 3.0 * PT_PAR_MM);
    }
    s + "Q\n"
}

/// Comment les fiches d'un publipostage se répartissent sur les feuilles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Remplissage {
    /// Une fiche par case, dans l'ordre (étiquettes, cartes de visite en planche).
    UneParCase,
    /// Chaque fiche sur sa propre feuille, répétée dans toutes les cases (n copies par fiche).
    UneParFeuille,
}

/// Quelles fiches imprimer : une plage (à partir de 1, comprise), ou un échantillon espacé
/// de `n` fiches pour une épreuve.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct Selection {
    #[serde(default)]
    pub de: Option<usize>,
    #[serde(default)]
    pub a: Option<usize>,
    #[serde(default)]
    pub echantillon: Option<usize>,
}

/// Fiches retenues (indices à partir de 0) parmi `total`.
pub fn fiches(total: usize, s: Selection) -> Result<Vec<usize>, String> {
    let (de, a) = (s.de.unwrap_or(1), s.a.unwrap_or(total));
    if de == 0 || de > a || a > total {
        return Err(format!("plage de fiches {de}–{a} hors des {total} fiches"));
    }
    let toutes: Vec<usize> = (de - 1..a).collect();
    match s.echantillon {
        None => Ok(toutes),
        Some(0) => Err("échantillon nul".into()),
        Some(n) if n >= toutes.len() => Ok(toutes),
        // Fiches régulièrement espacées, première et dernière comprises.
        Some(1) => Ok(vec![toutes[0]]),
        Some(n) => Ok((0..n).map(|k| toutes[k * (toutes.len() - 1) / (n - 1)]).collect()),
    }
}

/// Publipostage : le modèle (page 1 du PDF) imprimé une fois par fiche du CSV, ses champs
/// posés au bon endroit.
pub fn donnees_variables(modele: &[u8], coupe: Taille, r: &Reglages, d: &crate::cellules::DonneesVariables, selection: Selection, remplissage: Remplissage) -> Result<Vec<u8>, String> {
    let toutes = crate::cellules::textes(d)?;
    let retenues = fiches(toutes.len(), selection)?;
    let (colonnes, rangees, _) = capacite(coupe, r)?;
    let places = colonnes * rangees;
    let mut faces = vec![];
    let mut textes: Vec<Vec<Vec<crate::cellules::Texte>>> = vec![];
    let patron = repetition(coupe, r, &[0], None)?.remove(0);
    match remplissage {
        Remplissage::UneParCase => {
            for groupe in retenues.chunks(places) {
                faces.push(Face { poses: patron.poses[..groupe.len()].to_vec(), plis: vec![] });
                textes.push(groupe.iter().map(|i| toutes[*i].clone()).collect());
            }
        }
        Remplissage::UneParFeuille => {
            for i in &retenues {
                faces.push(patron.clone());
                textes.push(vec![toutes[*i].clone(); places]);
            }
        }
    }
    composer_avec_textes(modele, &faces, r, &textes)
}

/// Met les faces en PDF : une page par face. `source` : le PDF du travail ; chaque page
/// n'est copiée qu'une fois, quel que soit le nombre de poses.
pub fn composer(source: &[u8], faces: &[Face], r: &Reglages) -> Result<Vec<u8>, String> {
    composer_avec_textes(source, faces, r, &[])
}

/// Comme `composer`, avec les textes variables de chaque pose : `textes[face][pose]`.
pub fn composer_avec_textes(source: &[u8], faces: &[Face], r: &Reglages, textes: &[Vec<Vec<crate::cellules::Texte>>]) -> Result<Vec<u8>, String> {
    r.verifier()?;
    let mut cible = Document::with_version("1.6");
    // Formulaire de chaque page source utilisée.
    let mut formulaires: std::collections::BTreeMap<usize, (ObjectId, Taille, [f64; 2])> = Default::default();
    for p in faces.iter().flat_map(|f| &f.poses) {
        if let std::collections::btree_map::Entry::Vacant(e) = formulaires.entry(p.page) {
            e.insert(page_en_formulaire(&mut cible, source, p.page + 1).map_err(|e| format!("page {} : {e}", p.page + 1))?);
        }
    }
    let pages = cible.new_object_id();
    let police = cible.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" });
    let mut kids: Vec<Object> = vec![];
    for (fi, face) in faces.iter().enumerate() {
        let mut xobjets = Dictionary::new();
        let mut contenu = String::new();
        let mut coupes = vec![];
        for (k, p) in face.poses.iter().enumerate() {
            let (id, taille, ll) = formulaires[&p.page];
            let (l, h) = (taille.largeur - 2.0 * r.fond_perdu, taille.hauteur - 2.0 * r.fond_perdu);
            let (cl, ch) = if p.angle % 180 == 90 { (h, l) } else { (l, h) };
            // La pose donne la coupe ; la page entière dépasse du fond perdu de chaque côté.
            let m = matrice_pose(taille, ll, p.angle, p.x - r.fond_perdu, p.y - r.fond_perdu);
            xobjets.set(format!("P{}", p.page), id);
            // Rognage à la coupe élargie de ce que la gouttière laisse (jamais sur la case voisine).
            let debord = r.fond_perdu.min(r.gouttiere / 2.0);
            contenu += &format!("q {:.3} {:.3} {:.3} {:.3} re W n {} {} {} {} {:.4} {:.4} cm /P{} Do", p.x - debord, p.y - debord, cl + 2.0 * debord, ch + 2.0 * debord, m[0], m[1], m[2], m[3], m[4], m[5], p.page);
            // Textes variables : dans le repère de la page source, donc tournés avec elle.
            for t in textes.get(fi).and_then(|f| f.get(k)).into_iter().flatten().filter(|t| !t.contenu.is_empty()) {
                contenu += &format!(" BT /Fv {:.2} Tf 0 g {:.4} {:.4} Td <{}> Tj ET", t.taille, ll[0] + t.x, ll[1] + t.y, crate::cellules::hex_winansi(&t.contenu));
            }
            contenu += " Q\n";
            coupes.push((p.x, p.y, cl, ch));
        }
        if r.reperes {
            contenu += &reperes(face, &coupes, r);
        }
        let flux = cible.add_object(Stream::new(dictionary! {}, contenu.into_bytes()));
        let page = cible.add_object(dictionary! {
            "Type" => "Page", "Parent" => pages,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(r.feuille.largeur as f32), Object::Real(r.feuille.hauteur as f32)],
            "Contents" => flux, "Resources" => dictionary! { "XObject" => xobjets, "Font" => dictionary! { "Fv" => police } },
        });
        kids.push(page.into());
    }
    if kids.is_empty() {
        return Err("aucune face à composer".into());
    }
    let n = kids.len() as i64;
    cible.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => n }));
    let catalogue = cible.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
    cible.trailer.set("Root", catalogue);
    cible.prune_objects();
    let mut sortie = vec![];
    cible.save_to(&mut sortie).map_err(|e| e.to_string())?;
    Ok(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A4: (f64, f64) = (210.0, 297.0);
    const A3: (f64, f64) = (297.0, 420.0);
    /// A3 en paysage : la feuille d'un livret A4.
    const A3P: (f64, f64) = (420.0, 297.0);

    fn mm(v: f64) -> f64 {
        v * PT_PAR_MM
    }

    fn coupe(l: f64, h: f64) -> Taille {
        Taille { largeur: mm(l), hauteur: mm(h) }
    }

    /// PDF de `n` pages de `l` × `h` mm.
    fn pdf(n: usize, l: f64, h: f64) -> Vec<u8> {
        let mut d = Document::with_version("1.5");
        let pages = d.new_object_id();
        let kids: Vec<Object> = (0..n)
            .map(|k| {
                let c = d.add_object(Stream::new(dictionary! {}, format!("0 g {k} {k} 10 10 re f").into_bytes()));
                d.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "MediaBox" => vec![0.into(), 0.into(), Object::Real(mm(l) as f32), Object::Real(mm(h) as f32)], "Contents" => c, "Resources" => dictionary! {} }).into()
            })
            .collect();
        d.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => n as i64 }));
        let cat = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        d.trailer.set("Root", cat);
        let mut v = vec![];
        d.save_to(&mut v).unwrap();
        v
    }

    #[test]
    fn livret_de_8_pages_dans_l_ordre_classique() {
        assert_eq!(ordre_livret(8), vec![[Some(7), Some(0), Some(1), Some(6)], [Some(5), Some(2), Some(3), Some(4)]]);
    }

    #[test]
    fn livret_complete_a_un_multiple_de_4_avec_des_pages_blanches() {
        // 6 pages → 8 : les pages 6 et 7 n'existent pas.
        assert_eq!(ordre_livret(6), vec![[None, Some(0), Some(1), None], [Some(5), Some(2), Some(3), Some(4)]]);
    }

    #[test]
    fn capacite_choisit_le_sens_qui_en_met_le_plus() {
        let r = Reglages { marge: 0.0, ..Reglages::en_mm(A3.0, A3.1) };
        // 4 A5 (148 × 210) droits dans A3 (297 × 420) : 2 × 2.
        assert_eq!(capacite(coupe(148.0, 210.0), &r).unwrap(), (2, 2, false));
        // A6 couchés (148 × 105) : 2 colonnes × 4 rangées droits ; couchés (105 × 148) : 2 × 2 → droit gagne.
        assert_eq!(capacite(coupe(148.0, 105.0), &r).unwrap(), (2, 4, false));
        // Page plus grande que la feuille : refus.
        assert!(capacite(coupe(300.0, 430.0), &r).is_err());
    }

    #[test]
    fn la_gouttiere_reduit_la_capacite() {
        let sans = Reglages { marge: 0.0, ..Reglages::en_mm(A3.0, A3.1) };
        let avec = Reglages { gouttiere: mm(5.0), ..sans };
        assert_eq!(capacite(coupe(148.0, 210.0), &sans).unwrap().0, 2);
        // 2 × 148 + 5 = 301 > 297 : une seule colonne droite, mais couchées 210 × 148 : 1 × 2 (210 + 5 + 210 > 297) → 1 colonne.
        let (c, r_, _) = capacite(coupe(148.0, 210.0), &avec).unwrap();
        assert_eq!((c, r_), (1, 2));
    }

    #[test]
    fn repetition_centre_et_remplit_la_feuille() {
        let r = Reglages { marge: 0.0, ..Reglages::en_mm(A3.0, A3.1) };
        let faces = repetition(coupe(148.0, 210.0), &r, &[0], None).unwrap();
        assert_eq!(faces.len(), 1);
        assert_eq!(faces[0].poses.len(), 4);
        let xs: Vec<f64> = faces[0].poses.iter().map(|p| (p.x / PT_PAR_MM).round()).collect();
        assert_eq!(xs[1] - xs[0], 148.0);
        assert_eq!(xs[0], xs[2]);
        // Centré : 296 mm de pages sur 297 mm de feuille.
        assert!((faces[0].poses[0].x / PT_PAR_MM - 0.5).abs() < 1e-6);
        // Rangée du haut d'abord : y de la première pose > y de la troisième.
        assert!(faces[0].poses[0].y > faces[0].poses[2].y);
    }

    #[test]
    fn repetition_de_plusieurs_pages_une_fois_chacune() {
        let r = Reglages { marge: 0.0, ..Reglages::en_mm(A3.0, A3.1) };
        // 6 pages, 1 pose chacune, 4 poses par feuille → 2 feuilles (4 + 2).
        let faces = repetition(coupe(148.0, 210.0), &r, &[0, 1, 2, 3, 4, 5], None).unwrap();
        assert_eq!(faces.iter().map(|f| f.poses.len()).collect::<Vec<_>>(), vec![4, 2]);
    }

    #[test]
    fn couper_empiler_range_les_piles_dans_l_ordre() {
        // 10 pages, 4 poses : 3 feuilles ; pose k de la feuille s = page k × 3 + s.
        let o = ordre_couper_empiler(10, 4);
        assert_eq!(o.len(), 3);
        assert_eq!(o[0], vec![Some(0), Some(3), Some(6), Some(9)]);
        assert_eq!(o[1], vec![Some(1), Some(4), Some(7), None]);
        assert_eq!(o[2], vec![Some(2), Some(5), Some(8), None]);
        // Chaque page apparaît une seule fois.
        let mut toutes: Vec<usize> = o.into_iter().flatten().flatten().collect();
        toutes.sort_unstable();
        assert_eq!(toutes, (0..10).collect::<Vec<_>>());
    }

    #[test]
    fn le_retrait_du_dos_pousse_les_pages_interieures_vers_le_pli() {
        let r = Reglages { marge: 0.0, ..Reglages::en_mm(A3P.0, A3P.1) };
        let faces = livret(coupe(A4.0, A4.1), &r, 8, mm(0.2)).unwrap();
        assert_eq!(faces.len(), 4);
        let milieu = r.feuille.largeur / 2.0;
        // Feuille extérieure : pages collées au pli, sans retrait.
        assert!((faces[0].poses[0].x - (milieu - mm(A4.0))).abs() < 1e-6);
        assert!((faces[0].poses[1].x - milieu).abs() < 1e-6);
        // Feuille intérieure : page gauche plus à droite, page droite plus à gauche de 0,2 mm.
        assert!((faces[2].poses[0].x - (milieu - mm(A4.0) + mm(0.2))).abs() < 1e-6);
        assert!((faces[2].poses[1].x - (milieu - mm(0.2))).abs() < 1e-6);
        assert_eq!(faces[0].plis, vec![milieu]);
        // Pages : recto (7, 0), verso (1, 6).
        assert_eq!((faces[0].poses[0].page, faces[0].poses[1].page), (7, 0));
        assert_eq!((faces[1].poses[0].page, faces[1].poses[1].page), (1, 6));
    }

    #[test]
    fn livret_refuse_une_page_trop_large() {
        let r = Reglages::en_mm(A3.0, A3.1);
        assert!(livret(coupe(A3.0, A3.1), &r, 8, 0.0).is_err());
        assert!(livret(coupe(A4.0, A4.1), &r, 0, 0.0).is_err());
        assert!(livret(coupe(A4.0, A4.1), &r, 8, -1.0).is_err());
    }

    #[test]
    fn cahiers_se_suivent_et_gardent_les_numeros_de_page() {
        let r = Reglages { marge: 0.0, ..Reglages::en_mm(A3P.0, A3P.1) };
        // 20 pages en cahiers de 8 : 8 + 8 + 4 → 2 + 2 + 1 feuilles pliées = 10 faces.
        let faces = cahiers(coupe(A4.0, A4.1), &r, 20, 8, 0.0).unwrap();
        assert_eq!(faces.len(), 10);
        let max = faces.iter().flat_map(|f| &f.poses).map(|p| p.page).max().unwrap();
        assert_eq!(max, 19);
        // Second cahier : première face = pages 8 + 7, 8 + 0.
        assert_eq!((faces[4].poses[0].page, faces[4].poses[1].page), (15, 8));
        assert!(cahiers(coupe(A4.0, A4.1), &r, 20, 6, 0.0).is_err());
    }

    #[test]
    fn composer_ne_copie_chaque_page_qu_une_fois_et_fait_une_page_par_face() {
        let r = Reglages { marge: 0.0, ..Reglages::en_mm(A3P.0, A3P.1) };
        let source = pdf(8, A4.0, A4.1);
        let faces = livret(coupe(A4.0, A4.1), &r, 8, 0.0).unwrap();
        let sortie = composer(&source, &faces, &r).unwrap();
        let doc = Document::load_mem(&sortie).unwrap();
        assert_eq!(doc.get_pages().len(), 4);
        // Les pages font la taille de la feuille.
        let id = doc.get_pages()[&1];
        let boite = doc.get_dictionary(id).unwrap().get(b"MediaBox").unwrap().as_array().unwrap().iter().map(|v| v.as_float().unwrap() as f64).collect::<Vec<_>>();
        assert!((boite[2] - mm(A3P.0)).abs() < 0.1 && (boite[3] - mm(A3P.1)).abs() < 0.1);
        let texte = String::from_utf8_lossy(&doc.get_page_content(id)).to_string();
        assert!(texte.contains("/P7 Do") && texte.contains("/P0 Do"), "{texte}");
        assert!(texte.contains(" l S"), "traits de coupe ou de pli");
    }

    #[test]
    fn composer_refuse_une_page_absente() {
        let r = Reglages::en_mm(A3.0, A3.1);
        let faces = vec![Face { poses: vec![Pose { page: 9, x: 0.0, y: 0.0, angle: 0 }], plis: vec![] }];
        assert!(composer(&pdf(2, A4.0, A4.1), &faces, &r).unwrap_err().contains("page 10"));
        assert!(composer(&pdf(2, A4.0, A4.1), &[], &r).is_err());
    }

    #[test]
    fn fond_perdu_decale_la_page_et_rogne_a_la_coupe() {
        let r = Reglages { marge: 0.0, fond_perdu: mm(3.0), reperes: false, ..Reglages::en_mm(A3.0, A3.1) };
        // Page source A5 + 3 mm de fond perdu de chaque côté.
        let source = pdf(1, 148.0 + 6.0, 210.0 + 6.0);
        let faces = repetition(coupe(148.0, 210.0), &r, &[0], Some(1)).unwrap();
        let doc = Document::load_mem(&composer(&source, &faces, &r).unwrap()).unwrap();
        let id = doc.get_pages()[&1];
        let texte = String::from_utf8_lossy(&doc.get_page_content(id)).to_string();
        // Gouttière nulle : aucun débord, rognage exactement à la coupe.
        assert!(texte.contains(" re W n "), "{texte}");
    }

    #[test]
    fn fiches_plage_et_echantillon() {
        assert_eq!(fiches(10, Selection::default()).unwrap(), (0..10).collect::<Vec<_>>());
        assert_eq!(fiches(10, Selection { de: Some(3), a: Some(5), echantillon: None }).unwrap(), vec![2, 3, 4]);
        // Échantillon de 3 sur 10 : première, milieu, dernière.
        assert_eq!(fiches(10, Selection { echantillon: Some(3), ..Default::default() }).unwrap(), vec![0, 4, 9]);
        assert_eq!(fiches(10, Selection { echantillon: Some(1), ..Default::default() }).unwrap(), vec![0]);
        assert_eq!(fiches(3, Selection { echantillon: Some(9), ..Default::default() }).unwrap(), vec![0, 1, 2]);
        assert!(fiches(10, Selection { de: Some(0), ..Default::default() }).is_err());
        assert!(fiches(10, Selection { de: Some(5), a: Some(2), echantillon: None }).is_err());
        assert!(fiches(10, Selection { a: Some(11), ..Default::default() }).is_err());
        assert!(fiches(10, Selection { echantillon: Some(0), ..Default::default() }).is_err());
    }

    fn publipostage() -> crate::cellules::DonneesVariables {
        crate::cellules::DonneesVariables { csv: "nom;ville\nDurand;Auch\nMartin;Condom\nBernard;Eauze\n".into(), champs: vec![crate::cellules::Champ { colonne: "nom".into(), x_mm: 10.0, y_mm: 20.0, taille_pt: 12.0 }] }
    }

    #[test]
    fn publipostage_une_fiche_par_case() {
        let r = Reglages { marge: 0.0, reperes: false, ..Reglages::en_mm(A3.0, A3.1) };
        // A5 : 4 cases par A3 ; 3 fiches → une seule feuille, 3 textes.
        let sortie = donnees_variables(&pdf(1, 148.0, 210.0), coupe(148.0, 210.0), &r, &publipostage(), Selection::default(), Remplissage::UneParCase).unwrap();
        let doc = Document::load_mem(&sortie).unwrap();
        assert_eq!(doc.get_pages().len(), 1);
        let t = String::from_utf8_lossy(&doc.get_page_content(doc.get_pages()[&1])).to_string();
        assert_eq!(t.matches(" Tj ET").count(), 3, "{t}");
        assert!(t.contains(&crate::cellules::hex_winansi("Durand")) && t.contains(&crate::cellules::hex_winansi("Bernard")));
    }

    #[test]
    fn publipostage_une_fiche_par_feuille_repetee_dans_les_cases() {
        let r = Reglages { marge: 0.0, reperes: false, ..Reglages::en_mm(A3.0, A3.1) };
        let sortie = donnees_variables(&pdf(1, 148.0, 210.0), coupe(148.0, 210.0), &r, &publipostage(), Selection { a: Some(2), ..Default::default() }, Remplissage::UneParFeuille).unwrap();
        let doc = Document::load_mem(&sortie).unwrap();
        assert_eq!(doc.get_pages().len(), 2);
        let t = String::from_utf8_lossy(&doc.get_page_content(doc.get_pages()[&2])).to_string();
        assert_eq!(t.matches(&crate::cellules::hex_winansi("Martin")).count(), 4, "4 cases, même fiche");
        assert!(donnees_variables(&pdf(1, 148.0, 210.0), coupe(148.0, 210.0), &r, &publipostage(), Selection { a: Some(9), ..Default::default() }, Remplissage::UneParCase).is_err());
    }
}
