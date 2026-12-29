import type { DilemmaCopy } from "./dilemma_data_en.js";

// Auswahl-Indizes 0, 1, 2 entsprechen `crates/bg_kernel/src/dilemmas/catalog_{a,b}/mod.rs` 1:1.
// Wortlimits: body <= 16 Wörter, label <= 4 Wörter.
export const DILEMMAS_DE: Readonly<Record<string, DilemmaCopy>> = {
  roof_rave: {
    title: "48-Stunden-Dach-Rave",
    body: "Dreihundert Raver knackten dein Dachschloss. Der Bass erschüttert das Rathaus, der Hype explodiert.",
    choices: [
      { label: "25-€-Bändchen verkaufen", hint: "+Hype · Bußgeldrisiko" },
      { label: "Ordnungsamt rufen", hint: "−Unruhe · −Kreative" },
      { label: "Haferwasser verkaufen", hint: "−Unruhe · +Hype" },
    ],
  },
  tech_unicorn: {
    title: "KI-Toaster-Startup",
    body: "BrotChain GmbH will eine Glasrutsche im Innenhof. Der Gründer trägt eine 900-€-Weste.",
    choices: [
      { label: "Hof vermieten", hint: "+Geld · Pleiterisiko" },
      { label: "Anteile fordern", hint: "+Offshore · +Skandal" },
      { label: "Höflich ablehnen", hint: "Gratis · +Mieter" },
    ],
  },
  mold_docu: {
    title: "TV-Doku über Schimmel",
    body: "Der RBB filmte Treppenhaus-Schimmel in Brandenburg-Form. Heute Abend läuft „Beton und Sporen“.",
    choices: [
      { label: "Schnell überstreichen", hint: "Günstig · Viral-Risiko" },
      { label: "Patina nennen", hint: "+Geld · +Skandal" },
      { label: "Fachgerecht sanieren", hint: "−Unruhe · +Senat" },
    ],
  },
  oma_erna_lease: {
    title: "Oma Ernas Vertrag",
    body: "Oma Erna zahlt 2,10 €/m² und backt Pflaumenkuchen. Deine Excel-Tabelle weint leise.",
    choices: [
      { label: "Sie auszahlen", hint: "Wohnung frei · +Unruhe" },
      { label: "Vertrag ehren", hint: "+Mieter · PR-Schild" },
      { label: "TV-Spot drehen", hint: "+Geld · Shitstorm-Risiko" },
    ],
  },
  offshore_audit: {
    title: "Postkarte aus Zug",
    body: "Prüfer entdeckten deine Heizungsrechnung von einem karibischen Steg ohne einzige Heizung.",
    choices: [
      { label: "Akte verlieren", hint: "Leak-Risiko später" },
      { label: "Steuern nachzahlen", hint: "−Skandal · sauber" },
      { label: "Nach Zürich senden", hint: "+Offshore-Konto" },
    ],
  },
  attic_bats: {
    title: "Fledermäuse im Dach",
    body: "Sechs schläfrige Fledermäuse wohnen über deinem Kran. Politiker stricken schon winzige Pullover.",
    choices: [
      { label: "Fledermaus-Loft bauen", hint: "Öko-Zuschuss möglich" },
      { label: "Techno aufdrehen", hint: "Günstig · +Skandal" },
      { label: "Biologen schmieren", hint: "Kran frei · +Skandal" },
    ],
  },
  fax_toner: {
    title: "Faxtoner-Notstand",
    body: "Dem Bauamt Mitte fehlt Thermopapier von 1998. Alle Anträge liegen komplett auf Eis.",
    choices: [
      { label: "Papier spenden", hint: "+Senatsgunst" },
      { label: "Gold-Fax schenken", hint: "++Senat · +Skandal" },
      { label: "E-Mail vorschlagen", hint: "Gratis · −Senat" },
    ],
  },
  podcast_villain: {
    title: "Podcast-Bösewicht",
    body: "„Der Birkenhocker-Baron“ ist Platz eins. Hörer bewerten deinen Briefkasten mit einem Stern.",
    choices: [
      { label: "Werbespot buchen", hint: "+Geld · +Skandal" },
      { label: "Süffisant auftreten", hint: "+Investoren · Buchdeal?" },
      { label: "Kiez-Park sponsern", hint: "−Volksentscheid · +Mieter" },
    ],
  },
  spaeti_sunday: {
    title: "Sonntags-Razzia",
    body: "Prüfer erwischten deinen Späti sonntags mit Sprudelwasser — in Berlin quasi Hochverrat.",
    choices: [
      { label: "Ausnahme erwirken", hint: "++Kreative · +Hype" },
      { label: "Brot-Museum nennen", hint: "Günstig · +Kreative" },
      { label: "Sonntags schließen", hint: "+Senat · −Kreative" },
    ],
  },
  euro_cup_airbnb: {
    title: "Finale: Betten-Boom",
    body: "Vierzigtausend Fans suchen Betten. Jemand bot 1.100 € für deinen Fahrradkeller.",
    choices: [
      { label: "Preise verdreifachen", hint: "++Geld · Razzia-Risiko" },
      { label: "Flachdächer vermieten", hint: "+Geld · +Skandal" },
      { label: "Gratis-Viewing", hint: "−Unruhe · +Mieter" },
    ],
  },
  sovereign_fund: {
    title: "Staatsfonds klopft an",
    body: "Eine Delegation im Smoking bietet „geduldiges Kapital“ für Anteile an deiner Spree-Skyline.",
    choices: [
      { label: "Volles Geld nehmen", hint: "++Geld · Schlagzeile?" },
      { label: "Mit Graf teilen", hint: "+Geld · +Offshore" },
      { label: "Deal ablehnen", hint: "Gratis · −Skandal" },
    ],
  },
  influencer_noise: {
    title: "Influencer-Ärger",
    body: "Wellness-Creator drehen um sechs Gong-Reels, während Mieter schwere Einkäufe hochschleppen.",
    choices: [
      { label: "Drehgebühren kassieren", hint: "+Geld · +Unruhe" },
      { label: "Ringlichter verbieten", hint: "+Mieter · −Hype" },
      { label: "Cameo fordern", hint: "+Hype · +Skandal" },
    ],
  },
  elevator_trap: {
    title: "Aufzug steckt fest",
    body: "Zwei Investoren und ein Retriever hingen vier Stunden fest und pitchten eine App.",
    choices: [
      { label: "Express-Techniker rufen", hint: "++Mieter · −Unruhe" },
      { label: "Treppe als Cardio", hint: "+Geld · +Unruhe" },
      { label: "Münzschlitz einbauen", hint: "+Geld · TÜV-Risiko" },
    ],
  },
  broken_boiler: {
    title: "Heizkessel-Streik",
    body: "Dein Kessel von 1974 starb wie eine Posaune. Heizkörper sind jetzt reine Deko.",
    choices: [
      { label: "Kessel ersetzen", hint: "+Mieter · sicher" },
      { label: "Decken verteilen", hint: "Günstig · Frostrisiko" },
      { label: "Klima beschuldigen", hint: "Gratis · +Skandal" },
    ],
  },
  art_squat_grant: {
    title: "Besetzer-Angebot",
    body: "Künstler wollen vierhundert blinkende Röhrenfernseher ausstellen. Die Kultursenatorin ist völlig verzückt.",
    choices: [
      { label: "Antrag mitzeichnen", hint: "+Hype · +Kreative" },
      { label: "Farbbudget abzweigen", hint: "+Offshore · Prüfrisiko" },
      { label: "Räumen und streichen", hint: "−Kreative · −Mieter" },
    ],
  },
  bike_lane_war: {
    title: "Radweg-Showdown",
    body: "Der Bezirk will achtzehn SUV-Plätze für einen Radweg. Deine Penthouse-Mieter zittern.",
    choices: [
      { label: "Radweg fördern", hint: "−Volksentscheid · +Mieter" },
      { label: "SUV-Lobby unterstützen", hint: "+Investoren · +Unruhe" },
      { label: "Zickzack malen", hint: "Günstig · pures Chaos" },
    ],
  },
  club_heritage: {
    title: "UNESCO-Antrag",
    body: "Türsteher mit Klemmbrettern beantragen Weltkulturerbe-Status für deinen Klangwerk-Club.",
    choices: [
      { label: "Club schützen", hint: "++Kreative · +Hype" },
      { label: "Luxus daneben bauen", hint: "++Geld · Schließrisiko" },
      { label: "VIP-Pässe verkaufen", hint: "+Geld · +Offshore" },
    ],
  },
  senate_gala: {
    title: "Rathaus-Gala",
    body: "Karten fürs Hummer-Dinner „Bezahlbares Morgen“ sind teuer. Jeder Berliner Baron schaut hin.",
    choices: [
      { label: "VIP-Tisch kaufen", hint: "++Senatsgunst" },
      { label: "Umschlag zustecken", hint: "+Offshore · Leak-Risiko" },
      { label: "An Heim spenden", hint: "++Mieter · −Unruhe" },
    ],
  },
  berlin_marathon: {
    title: "Berlin-Marathon",
    body: "Fünfundvierzigtausend Läufer sprinten live im TV an deinen Altbauten vorbei.",
    choices: [
      { label: "Balkone vermieten", hint: "+Geld · +Unruhe" },
      { label: "Gratis-Wasserstand", hint: "−Volksentscheid · +Mieter" },
      { label: "Umleitungs-Maut", hint: "+Geld · +Skandal" },
    ],
  },
  ghost_tenant: {
    title: "Phantom-Vertrag",
    body: "Seit 2016 zahlt ein Mieter weiter, der längst nach Lissabon ausgewandert ist.",
    choices: [
      { label: "Weiter kassieren", hint: "+Offshore · Klagerisiko" },
      { label: "Gericht melden", hint: "−Skandal · sauber" },
      { label: "Cousin anmelden", hint: "Günstig · +Skandal" },
    ],
  },
  balcony_collapse: {
    title: "Geranien-Vorfall",
    body: "Ein rostiges Geländer fiel auf einen Roller. Nur das Ringlicht wurde verletzt.",
    choices: [
      { label: "Stahl neu bauen", hint: "−Skandal · sicher" },
      { label: "Französisches Fenster", hint: "Günstig · Auflagen-Risiko" },
      { label: "Tauben beschuldigen", hint: "+Skandal · günstig" },
    ],
  },
  rival_merger: {
    title: "Dinner mit Graf",
    body: "Graf von Quadratmeter schiebt eine Serviette herüber: „Fixieren wir die Mieten zusammen.“",
    choices: [
      { label: "Kartell beitreten", hint: "++Geld · Razzia-Risiko" },
      { label: "Öffentlich überbieten", hint: "Schwächt ImmoRex AG" },
      { label: "Monokel verspotten", hint: "+Hype · +PR" },
    ],
  },
  startup_cowork: {
    title: "Co-Working-Pitch",
    body: "Gründer wollen deinen ruhigen Fahrradschuppen als 24/7-„Synergie-Hub“ mit Sitzsäcken.",
    choices: [
      { label: "Vertrag zeichnen", hint: "+Geld · +Unruhe" },
      { label: "Kiez-Treff öffnen", hint: "+Mieter · −Unruhe" },
      { label: "Kombucha-Kiosk", hint: "+Geld · +Hype" },
    ],
  },
  referendum_tv_debate: {
    title: "TV-Duell live",
    body: "Live im TV! Bärbel Klinke wedelt mit deinem Birkenhocker-Vertrag vor ganz Deutschland.",
    choices: [
      { label: "Spin-Doctor holen", hint: "−−Volksentscheid" },
      { label: "Adam Smith zitieren", hint: "+Investoren · +Unruhe" },
      { label: "Gratis-Hocker", hint: "−Volksentscheid · absurd" },
    ],
  },
  ber_luggage_vault: {
    title: "BER-Koffer-Tresor",
    body: "Eine Airline zahlt 16k €, um 900 verlorene Koffer in deinem Keller einzulagern.",
    choices: [
      { label: "Keller vermieten", hint: "+Geld · Zoll-Risiko" },
      { label: "Fundbüro rufen", hint: "+Senat · sauber" },
      { label: "Hof-Auktion", hint: "+Hype · +Unruhe" },
    ],
  },
  balcony_vs_bass: {
    title: "Balkon gegen Bassline",
    body: "Neue Tech-Mieter wollen den 25 Jahre alten Techno-Club gegenüber wegklagen.",
    choices: [
      { label: "Lärmklage stützen", hint: "+Investoren · −Kreative" },
      { label: "120-€-Ohrstöpsel", hint: "+Geld · absurd" },
      { label: "Schallschutz & VIP", hint: "++Kreative · +Hype" },
    ],
  },
  smart_heat_meter: {
    title: "KI-Heizungs-Wunder",
    body: "Ein Anbieter verkauft Zähler, die 22 °C anzeigen, obwohl es 16 °C kalt ist.",
    choices: [
      { label: "Überall einbauen", hint: "++Geld · Bußgeld-Risiko" },
      { label: "Nur im Treppenhaus", hint: "+Geld · dezenter Spin" },
      { label: "Analog bleiben", hint: "+Mieter · −Votum" },
    ],
  },
  kotti_crime_shoot: {
    title: "Kiez-Krimi-Dreh",
    body: "Eine Streaming-Crew will Fake-Graffiti auf deine frisch gestrichene Fassade sprühen.",
    choices: [
      { label: "Patina-Honorar", hint: "+Geld · +Hype" },
      { label: "Zu ImmoRex schicken", hint: "Schwächt Rivale · +PR" },
      { label: "Fassade sauber halten", hint: "+Senat · +Investoren" },
    ],
  },
  rooftop_spargel_apiary: {
    title: "Hof-Spargel & Bienen",
    body: "Influencer wollen Mülltonnen durch 19-€/kg-Dachspargel und Bienenstöcke ersetzen.",
    choices: [
      { label: "Öko-Zuschuss holen", hint: "+Geld · Wespen-Risiko" },
      { label: "Tonnen behalten", hint: "+Mieter · ruhig" },
      { label: "Bio-Hof-Umlage", hint: "+Investoren · +Unruhe" },
    ],
  },
  ubahn_tunnel_crack: {
    title: "U-Bahn-Tunnel-Riss",
    body: "Der neue U-Bahn-Vortrieb riss eine feine Spalte in deinen Hinterhof-Flügel.",
    choices: [
      { label: "Senat 20k € melden", hint: "++Geld · Prüf-Risiko" },
      { label: "Als Kunst-Nische", hint: "+Geld · absurd" },
      { label: "Brutalist-Galerie", hint: "+Kreative · +Hype" },
    ],
  },
};
