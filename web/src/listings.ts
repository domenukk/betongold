import type { BuildingSnapshot, Locale } from "./types.js";

function xorshift32(seed: number): () => number {
  let x = (seed ^ 0x9e3779b9) >>> 0;
  if (x === 0) x = 0x12345678;
  return () => {
    x ^= (x << 13) >>> 0;
    x ^= x >>> 17;
    x ^= (x << 5) >>> 0;
    return x >>> 0;
  };
}

function pick<T>(arr: readonly T[], rng: () => number): T {
  return arr[rng() % arr.length] ?? arr[0]!;
}

const EN_ADJ = [
  "Sun-kissed",
  "Charmingly raw",
  "Authentically drafty",
  "Curated micro-urban",
  "Industrial-chic",
  "Bare-brick minimalist",
  "Vibe-forward",
  "Brutalist-cozy",
  "Whisper-quiet (03:00–03:15)",
  "Boutique Hinterhof",
];

const EN_UNIT_ALTBAU = [
  "stairwell broom closet",
  "split-level loftette",
  "stucco-adjacent studio",
  "Mezzanine sleeping shelf",
  "historic coal-cellar suite",
  "corner alcove residence",
];

const EN_UNIT_PLATTE = [
  "modular concrete sanctuary",
  "retro-futurist slab pod",
  "panoramic elevator-adjacent flat",
  "high-density efficiency cube",
];

const EN_UNIT_LUX = [
  "penthouse glass atrium",
  "concierge sky-residence",
  "curated limestone sanctuary",
  "executive courtyard duplex",
];

const EN_QUIRK_NORMAL = [
  "Shared with 1978 boiler",
  "Shower inside kitchen sink",
  "Balcony fits one basil leaf",
  "Bring your own floorboards",
  "No Anmeldung on Tuesdays",
  "Vintage coal-stove patina",
  "Wi-Fi borrowed from Späti",
  "Staircase doubles as cardio gym",
];

const EN_QUIRK_FURNISHED = [
  "One birch stool included",
  "Designer folding chair included",
  "Milk crate + neon lamp included",
  "Turnkey: 1 mug & 1 cactus",
];

const EN_QUIRK_VACATION = [
  "Self-check-in lockbox symphony",
  "Rolling-suitcase acoustics",
  "5-star “Live like a local!” copy",
  "Strictly 48h weekend nomads",
];

const EN_QUIRK_COLD = [
  "Crisp 14 °C Nordic wellness climate",
  "Sweater-friendly thermal zone",
  "Bring two hot-water bottles",
];

const EN_QUIRK_LUX = [
  "Acoustic glass keeps Kiez out",
  "Heated bidet & oat-milk bar",
  "Brass doorbell, zero eye contact",
];

const DE_ADJ = [
  "Lichtdurchflutet*",
  "Charmant ungedämmt",
  "Authentisch zugig",
  "Kuratiert mikro-urban",
  "Industrial-Chic",
  "Rohbau-minimalistisch",
  "Vibe-orientiert",
  "Brutalistisch-kuschelig",
  "Flüsterleise (03:00–03:15)",
  "Boutique-Hinterhof",
];

const DE_UNIT_ALTBAU = [
  "Treppenhaus-Besenkammer",
  "Hochbett-Loftette",
  "Stuck-nahes Studio",
  "Hängeboden-Schlafregal",
  "historische Kohlenkeller-Suite",
  "Eck-Nischen-Residenz",
];

const DE_UNIT_PLATTE = [
  "modulares Beton-Refugium",
  "Retro-Platten-Pod",
  "aufzugsnahe Panorama-Wabe",
  "hocheffizienter Wohnwürfel",
];

const DE_UNIT_LUX = [
  "Penthouse-Glasatrium",
  "Concierge-Sky-Residenz",
  "kuratierte Kalkstein-Oase",
  "Executive-Innenhof-Duplex",
];

const DE_QUIRK_NORMAL = [
  "Geteilt mit Boiler von 1978",
  "Dusche direkt über der Spüle",
  "Balkon trägt ein Basilikumblatt",
  "Bitte eigene Dielen mitbringen",
  "Keine Anmeldung dienstags",
  "Schimmel als „Wabi-Sabi“",
  "WLAN vom Späti nebenan",
  "Kein Aufzug: Gratis-Cardio",
];

const DE_QUIRK_FURNISHED = [
  "Inkl. einem Birkenhocker",
  "Inkl. Designer-Klappstuhl",
  "Bierkiste & Kaktus inklusive",
  "Bezugsfertig: 1 Tasse, 1 Matte",
];

const DE_QUIRK_VACATION = [
  "Schlüsseltresor-Symphonie",
  "Rollkoffer-Akustik inklusive",
  "„Live like a local!“-Text",
  "Nur 48h-Wochenend-Nomaden",
];

const DE_QUIRK_COLD = [
  "Frische 14 °C Nordic-Wellness",
  "Pulloverfreundliche Klimazone",
  "Zwei Wärmflaschen empfohlen",
];

const DE_QUIRK_LUX = [
  "Schallschutz hält den Kiez fern",
  "Beheiztes Bidet & Haferbar",
  "Messingklingel, kein Blickkontakt",
];

export function generateListing(b: BuildingSnapshot, locale: Locale): string {
  const isDe = locale === "de";
  if (b.has_oma_erna) {
    return isDe
      ? "Oma Ernas geschützter Mietvertrag von 1904 · 2,10 €/m² · Kiez-Heiligtum"
      : "Oma Erna’s protected 1904 lease · €2.10/m² · Beloved Kiez icon";
  }
  const rng = xorshift32((b.listing_seed ^ (b.id * 2654435761)) >>> 0);
  const adj = pick(isDe ? DE_ADJ : EN_ADJ, rng);
  const isLux =
    b.luxury || b.kind === "superblock_2x1" || b.kind === "superblock_2x2" || b.kind === "mega_tower";
  const unit = isLux
    ? pick(isDe ? DE_UNIT_LUX : EN_UNIT_LUX, rng)
    : b.kind === "plattenbau"
      ? pick(isDe ? DE_UNIT_PLATTE : EN_UNIT_PLATTE, rng)
      : b.kind === "neubau"
        ? isDe
          ? "lichtdurchfluteter Neubau-Kubus"
          : "minimalist concrete Neubau cube"
        : pick(isDe ? DE_UNIT_ALTBAU : EN_UNIT_ALTBAU, rng);

  let quirk: string;
  if (b.vacation_rental) {
    quirk = pick(isDe ? DE_QUIRK_VACATION : EN_QUIRK_VACATION, rng);
  } else if (b.heat_throttled) {
    quirk = pick(isDe ? DE_QUIRK_COLD : EN_QUIRK_COLD, rng);
  } else if (b.furnished) {
    quirk = pick(isDe ? DE_QUIRK_FURNISHED : EN_QUIRK_FURNISHED, rng);
  } else if (isLux) {
    quirk = pick(isDe ? DE_QUIRK_LUX : EN_QUIRK_LUX, rng);
  } else {
    quirk = pick(isDe ? DE_QUIRK_NORMAL : EN_QUIRK_NORMAL, rng);
  }

  return `${adj} ${unit} · ${quirk}`;
}
