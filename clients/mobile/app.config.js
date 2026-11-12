const fs = require('fs');
const path = require('path');

// Fichier Firebase de l'app Android, hors du dépôt public (le dépôt est public) :
// variable EAS de type fichier GOOGLE_SERVICES_JSON au build, ou clients/mobile/google-services.json en local.
module.exports = ({ config }) => {
  const local = path.join(__dirname, 'google-services.json');
  const googleServicesFile =
    process.env.GOOGLE_SERVICES_JSON ?? (fs.existsSync(local) ? './google-services.json' : undefined);
  return googleServicesFile
    ? { ...config, android: { ...config.android, googleServicesFile } }
    : config;
};
