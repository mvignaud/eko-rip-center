#!/usr/bin/env node
// Examen Google Play : met en production le build Android posé en brouillon (ou en test) sur une piste.
// Lancé par le workflow « Examen Google Play ». Sans --appliquer : essai, rien ne change.
//   node scripts/examen-google.mjs [--appliquer] --build 3 [--piste production]
// Modèle : le script « examen » de Michel IA. Clé : PLAY_SERVICE_ACCOUNT_JSON (jamais affichée).
import crypto from 'node:crypto';

const PACKAGE = 'fr.eko.rip.mobile';
const args = process.argv.slice(2);
const APPLIQUER = args.includes('--appliquer');
const valeur = (n) => (args.includes(n) ? args[args.indexOf(n) + 1] : undefined);
const build = valeur('--build');
const cible = valeur('--piste') ?? 'production';
const dire = (...m) => console.log(...m);
if (!build) { dire('Il faut --build <versionCode> (voir « État Expo »).'); process.exit(1); }

async function http(url, { method = 'GET', token, body, form } = {}) {
  const res = await fetch(url, {
    method,
    headers: {
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
      ...(body ? { 'Content-Type': 'application/json' } : {}),
      ...(form ? { 'Content-Type': 'application/x-www-form-urlencoded' } : {}),
    },
    body: body ? JSON.stringify(body) : form ? new URLSearchParams(form) : undefined,
  });
  const text = await res.text();
  let data = null;
  try { data = text ? JSON.parse(text) : null; } catch { /* page non JSON */ }
  if (!res.ok) {
    const e = new Error(`${res.status} ${data?.error?.message ?? data?.error_description ?? text.slice(0, 200)}`);
    e.status = res.status;
    throw e;
  }
  return data;
}

async function jeton() {
  const raw = process.env.PLAY_SERVICE_ACCOUNT_JSON;
  if (!raw) return null;
  const sa = JSON.parse(raw);
  const b = (o) => Buffer.from(JSON.stringify(o)).toString('base64url');
  const now = Math.floor(Date.now() / 1000);
  const corps = `${b({ alg: 'RS256', typ: 'JWT' })}.${b({ iss: sa.client_email, scope: 'https://www.googleapis.com/auth/androidpublisher', aud: sa.token_uri ?? 'https://oauth2.googleapis.com/token', iat: now, exp: now + 3600 })}`;
  const signature = crypto.sign('RSA-SHA256', Buffer.from(corps), sa.private_key).toString('base64url');
  const r = await http(sa.token_uri ?? 'https://oauth2.googleapis.com/token', {
    method: 'POST',
    form: { grant_type: 'urn:ietf:params:oauth:grant-type:jwt-bearer', assertion: `${corps}.${signature}` },
  });
  return r.access_token;
}

const token = await jeton();
if (!token) { dire('Clé PLAY_SERVICE_ACCOUNT_JSON absente.'); process.exit(1); }
dire(APPLIQUER ? 'Mode : on applique.' : 'Mode : essai (rien ne change). Ajouter --appliquer pour de vrai.');
const base = `https://androidpublisher.googleapis.com/androidpublisher/v3/applications/${PACKAGE}/edits`;
const api = (p, o) => http(`${base}${p}`, { token, ...o });
const e = `/${(await api('', { method: 'POST', body: {} })).id}`;
let code = 0;
try {
  const actuelle = await api(`${e}/tracks/${cible}`).catch((err) => (err.status === 404 ? { track: cible, releases: [] } : Promise.reject(err)));
  if (actuelle.releases?.some((r) => r.status === 'completed' && r.versionCodes?.includes(String(build)))) {
    dire(`- build ${build} déjà en ${cible}`);
  } else {
    let source = null;
    for (const piste of [cible, 'internal', 'alpha', 'beta']) {
      const t = piste === cible ? actuelle : await api(`${e}/tracks/${piste}`).catch(() => null);
      const r = t?.releases?.find((x) => x.versionCodes?.includes(String(build)));
      if (r) { source = { piste, r }; break; }
    }
    if (!source) { dire(`✗ build ${build} absent des pistes Google`); code = 1; }
    else {
      dire(`- build ${build} trouvé en ${source.piste} (statut ${source.r.status}, notes : ${source.r.releaseNotes?.length ?? 0} langue(s))`);
      if (!APPLIQUER) dire(`  (essai) ${cible} : build ${build}, déploiement complet`);
      else {
        const release = (status) => ({ name: source.r.name, versionCodes: source.r.versionCodes, releaseNotes: source.r.releaseNotes, status });
        const poser = (status) => api(`${e}/tracks/${cible}`, { method: 'PUT', body: { track: cible, releases: [release(status)] } });
        const valider = (suffixe = '') => http(`${base}${e}:commit${suffixe}`, { method: 'POST', token });
        try {
          await poser('completed');
          try { await valider(); dire(`✓ ${cible} : build ${build} envoyé (examen Google)`); }
          catch (err) {
            if (/changesNotSentForReview/.test(err.message)) { await valider('?changesNotSentForReview=true'); dire('⚠ enregistré mais à envoyer en examen dans la Play Console (Vue d’ensemble des publications)'); code = 2; }
            else if (/draft app/i.test(err.message)) { await poser('draft'); await valider(); dire('⚠ appli encore en brouillon : version posée en brouillon, à lancer dans la Play Console'); code = 2; }
            else throw err;
          }
        } catch (err) { dire(`✗ ${err.message}`); code = 1; }
      }
    }
  }
} finally {
  await api(e, { method: 'DELETE' }).catch(() => {});
}
process.exit(code);
