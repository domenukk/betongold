export interface DilemmaChoiceCopy {
  readonly label: string;
  readonly hint: string;
}

export interface DilemmaCopy {
  readonly title: string;
  readonly body: string;
  readonly choices: readonly [DilemmaChoiceCopy, DilemmaChoiceCopy, DilemmaChoiceCopy];
}

// Choice indices 0, 1, 2 match `crates/bg_kernel/src/dilemmas/catalog_{a,b}/mod.rs` 1:1.
// Word budgets: body <= 16 words, choice label <= 4 words.
export const DILEMMAS_EN: Readonly<Record<string, DilemmaCopy>> = {
  roof_rave: {
    title: "48-Hour Roof Rave",
    body: "Three hundred turtlenecked ravers picked your attic lock. Bass shakes Rathaus, yet hype spikes.",
    choices: [
      { label: "Sell €25 wristbands", hint: "+Hype · noise fine risk" },
      { label: "Call the Ordnungsamt", hint: "−Unrest · −Creatives" },
      { label: "Sell oat water", hint: "−Unrest · +Hype" },
    ],
  },
  tech_unicorn: {
    title: "AI Toaster Startup",
    body: "BrotChain GmbH wants a glass slide in your courtyard. Their founder wears a €900 vest.",
    choices: [
      { label: "Lease the courtyard", hint: "+Cash · flop risk" },
      { label: "Demand advisory equity", hint: "+Offshore · +Scandal" },
      { label: "Decline politely", hint: "Free · +Tenants" },
    ],
  },
  mold_docu: {
    title: "TV Mold Documentary",
    body: "RBB filmed stairwell mold shaped like Brandenburg. Tonight’s episode: “Concrete and Spores.”",
    choices: [
      { label: "Paint over it", hint: "Cheap · viral leak risk" },
      { label: "Call it patina", hint: "+Cash · +Scandal" },
      { label: "Fix the masonry", hint: "−Unrest · +Senate" },
    ],
  },
  oma_erna_lease: {
    title: "Oma Erna’s 1904 Lease",
    body: "Oma Erna pays €2.10/m² and bakes plum cake for everyone. Your spreadsheet weeps.",
    choices: [
      { label: "Buy her out", hint: "Frees unit · +Unrest" },
      { label: "Honor her lease", hint: "+Tenants · keeps shield" },
      { label: "Film a TV ad", hint: "+Cash · backlash risk" },
    ],
  },
  offshore_audit: {
    title: "Postcard from Zug",
    body: "Auditors noticed your boiler invoice came from a Caribbean dock with zero boilers.",
    choices: [
      { label: "Lose the folder", hint: "Leak risk later" },
      { label: "Pay back taxes", hint: "−Scandal · clean slate" },
      { label: "Wire to Zürich", hint: "+Offshore stash" },
    ],
  },
  attic_bats: {
    title: "Endangered Penthouse Bats",
    body: "Six sleepy bats moved above your crane. Councilors are knitting tiny bat sweaters.",
    choices: [
      { label: "Build bat loft", hint: "Eco grant chance" },
      { label: "Blast 140-BPM techno", hint: "Cheap · +Scandal" },
      { label: "Bribe the biologist", hint: "Clears crane · +Scandal" },
    ],
  },
  fax_toner: {
    title: "Senate Fax-Toner Crisis",
    body: "Mitte’s permit office ran out of 1998 thermal paper. Every approval is frozen.",
    choices: [
      { label: "Donate paper pallet", hint: "+Senate approval" },
      { label: "Gift gold fax", hint: "++Senate · +Scandal" },
      { label: "Suggest using email", hint: "Free · −Senate" },
    ],
  },
  podcast_villain: {
    title: "Podcast True-Crime Villain",
    body: "“The Birch-Stool Baron” hit #1. Listeners are leaving one-star reviews on your mailbox.",
    choices: [
      { label: "Buy ad read", hint: "+Cash · +Scandal" },
      { label: "Go on smug", hint: "+Investors · book deal?" },
      { label: "Sponsor pocket park", hint: "−Referendum · +Tenants" },
    ],
  },
  spaeti_sunday: {
    title: "Sunday Späti Raid",
    body: "Inspectors caught your Späti selling sparkling water on Sunday — practically treason in Berlin.",
    choices: [
      { label: "Lobby for exemption", hint: "++Creatives · +Hype" },
      { label: "Call it museum", hint: "Cheap · +Creatives" },
      { label: "Lock up Sundays", hint: "+Senate · −Creatives" },
    ],
  },
  euro_cup_airbnb: {
    title: "Football Final Surge",
    body: "Forty thousand fans need beds. Someone offered €1,100 nightly for your bike cellar.",
    choices: [
      { label: "Surge-price every unit", hint: "++Cash · raid risk" },
      { label: "Rent flat roofs", hint: "+Cash · +Scandal" },
      { label: "Free courtyard match", hint: "−Unrest · +Tenants" },
    ],
  },
  sovereign_fund: {
    title: "Sovereign Wealth Pitch",
    body: "A tuxedoed delegation offers a briefcase of “patient capital” for your Spree skyline.",
    choices: [
      { label: "Take full wire", hint: "++Cash · headline risk" },
      { label: "Split with Graf", hint: "+Cash · +Offshore" },
      { label: "Refuse the deal", hint: "Free · −Scandal" },
    ],
  },
  influencer_noise: {
    title: "Rooftop Influencer Feud",
    body: "Wellness creators film 6 a.m. gong reels on your stairs while tenants haul groceries.",
    choices: [
      { label: "Charge filming fees", hint: "+Cash · +Unrest" },
      { label: "Ban ring lights", hint: "+Tenants · −Hype" },
      { label: "Demand a cameo", hint: "+Hype · +Scandal" },
    ],
  },
  elevator_trap: {
    title: "Stuck Elevator Pitch",
    body: "Two VCs and a retriever spent four hours trapped, pitching an elevator app.",
    choices: [
      { label: "Call express tech", hint: "++Tenants · −Unrest" },
      { label: "Bill stairs cardio", hint: "+Cash · +Unrest" },
      { label: "Add €1 coin-slot", hint: "+Cash · TÜV fine risk" },
    ],
  },
  broken_boiler: {
    title: "November Boiler Tantrum",
    body: "Your 1974 boiler died like a trombone. Radiators are now strictly decorative sculptures.",
    choices: [
      { label: "Replace the boiler", hint: "+Tenants · safe" },
      { label: "Hand out blankets", hint: "Cheap · freeze risk" },
      { label: "Blame climate vibes", hint: "Free · +Scandal" },
    ],
  },
  art_squat_grant: {
    title: "Avant-Garde Squatter Pitch",
    body: "Loft squatters want to exhibit 400 blinking CRT TVs. The Culture Senator is mesmerized.",
    choices: [
      { label: "Co-sign the grant", hint: "+Hype · +Creatives" },
      { label: "Skim paint budget", hint: "+Offshore · audit risk" },
      { label: "Evict and repaint", hint: "−Creatives · −Tenants" },
    ],
  },
  bike_lane_war: {
    title: "Bike-Lane Showdown",
    body: "City hall wants 18 SUV spots for a bike lane. Penthouse tenants are trembling.",
    choices: [
      { label: "Fund bike lane", hint: "−Referendum · +Tenants" },
      { label: "Lobby for SUVs", hint: "+Investors · +Unrest" },
      { label: "Paint zigzag lanes", hint: "Cheap · pure chaos" },
    ],
  },
  club_heritage: {
    title: "UNESCO Club Bid",
    body: "Bouncers with clipboards petitioned to protect Klangwerk-Club as intangible world heritage.",
    choices: [
      { label: "Protect the club", hint: "++Creatives · +Hype" },
      { label: "Build condos beside", hint: "++Cash · closure risk" },
      { label: "Sell VIP passes", hint: "+Cash · +Offshore" },
    ],
  },
  senate_gala: {
    title: "Rathaus Charity Gala",
    body: "Tickets to the “Affordable Tomorrow” lobster dinner are steep. Every Berlin baron watches.",
    choices: [
      { label: "Buy VIP table", hint: "++Senate approval" },
      { label: "Slip napkin envelope", hint: "+Offshore · leak risk" },
      { label: "Donate to shelter", hint: "++Tenants · −Unrest" },
    ],
  },
  berlin_marathon: {
    title: "Berlin Marathon Passes",
    body: "Forty-five thousand runners sprint past your Altbauten on live TV. Prime branding space.",
    choices: [
      { label: "Rent viewing balconies", hint: "+Cash · +Unrest" },
      { label: "Free water stand", hint: "−Referendum · +Tenants" },
      { label: "Sell detour tolls", hint: "+Cash · +Scandal" },
    ],
  },
  ghost_tenant: {
    title: "Floor-2 Phantom Lease",
    body: "Rent still arrives monthly from a tenant who moved to Lisbon in 2016.",
    choices: [
      { label: "Keep the transfers", hint: "+Offshore · lawsuit risk" },
      { label: "Report to court", hint: "−Scandal · clean" },
      { label: "Call them cousin", hint: "Cheap · +Scandal" },
    ],
  },
  balcony_collapse: {
    title: "Great Geranium Incident",
    body: "A rusted railing dropped onto an influencer’s scooter. Only the ring light perished.",
    choices: [
      { label: "Rebuild in steel", hint: "−Scandal · safe" },
      { label: "Claim French window", hint: "Cheap · fine risk" },
      { label: "Blame fat pigeons", hint: "+Scandal · cheap" },
    ],
  },
  rival_merger: {
    title: "Dinner with the Graf",
    body: "Graf von Quadratmeter slides a napkin across candlelight: “Let’s fix Berlin rents together.”",
    choices: [
      { label: "Join price cartel", hint: "++Cash · raid risk" },
      { label: "Outbid him publicly", hint: "Weakens ImmoRex AG" },
      { label: "Mock his monocle", hint: "+Hype · +PR" },
    ],
  },
  startup_cowork: {
    title: "Courtyard Co-Working Pitch",
    body: "Founders want your quiet bike shed for a 24/7 “synergy hub” with beanbags.",
    choices: [
      { label: "Sign ping-pong lease", hint: "+Cash · +Unrest" },
      { label: "Host Kiez hub", hint: "+Tenants · −Unrest" },
      { label: "Open kombucha kiosk", hint: "+Cash · +Hype" },
    ],
  },
  referendum_tv_debate: {
    title: "Prime-Time TV Debate",
    body: "Live on air! Bärbel Klinke waves your birch-stool lease at the whole nation.",
    choices: [
      { label: "Hire spin doctor", hint: "−−Referendum" },
      { label: "Quote Adam Smith", hint: "+Investors · +Unrest" },
      { label: "Free birch stools", hint: "−Referendum · absurd" },
    ],
  },
  ber_luggage_vault: {
    title: "BER Lost-Luggage Vault",
    body: "An airline offers €16k to stash 900 stray suitcases inside your Altbau cellar.",
    choices: [
      { label: "Lease cellar vault", hint: "+Cash · customs risk" },
      { label: "Call BER Lost & Found", hint: "+Senate · clean" },
      { label: "Courtyard auction", hint: "+Hype · +Unrest" },
    ],
  },
  balcony_vs_bass: {
    title: "Balcony vs. Bassline",
    body: "New Tech tenants demand you sue the 25-year-old cellar club across the street.",
    choices: [
      { label: "Back noise lawsuit", hint: "+Investors · −Creatives" },
      { label: "Sell €120 earplugs", hint: "+Cash · absurd" },
      { label: "Soundproof & VIP", hint: "++Creatives · +Hype" },
    ],
  },
  smart_heat_meter: {
    title: "AI Radiator Miracle",
    body: "A vendor pitches smart gauges showing 22°C while rooms stay a crisp 16°C.",
    choices: [
      { label: "Install everywhere", hint: "++Cash · fine risk" },
      { label: "Hallways only", hint: "+Cash · mild spin" },
      { label: "Keep analog gauges", hint: "+Tenants · −Vote" },
    ],
  },
  kotti_crime_shoot: {
    title: "Gritty Berlin Crime Shoot",
    body: "A streaming crew wants to spray fake graffiti across your freshly painted facade.",
    choices: [
      { label: "Charge patina fee", hint: "+Cash · +Hype" },
      { label: "Send to ImmoRex AG", hint: "Weakens rival · +PR" },
      { label: "Keep walls clean", hint: "+Senate · +Investors" },
    ],
  },
  rooftop_spargel_apiary: {
    title: "Courtyard Spargel & Bees",
    body: "Influencers pitch replacing trash bins with €19/kg urban asparagus and rooftop hives.",
    choices: [
      { label: "Claim bio-roof grant", hint: "+Cash · wasp risk" },
      { label: "Keep normal bins", hint: "+Tenants · calm" },
      { label: "Charge Bio-Hof fee", hint: "+Investors · +Unrest" },
    ],
  },
  ubahn_tunnel_crack: {
    title: "U-Bahn Tunnel Vibration",
    body: "New subway tunneling opened a hairline crack down your rear courtyard wing.",
    choices: [
      { label: "Bill Senate €20k", hint: "++Cash · audit risk" },
      { label: "Call it Art Alcove", hint: "+Cash · absurd" },
      { label: "Brutalist pop-up", hint: "+Creatives · +Hype" },
    ],
  },
};
