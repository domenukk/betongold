import type { PolicyCopy } from "./i18n.js";
import type { AdvisorId, CourtRound2Action, Difficulty, KiezId, KiezIdentity } from "./types.js";

export interface AdvisorCopy {
  readonly name: string;
  readonly role: string;
  readonly initials: string;
}

export interface SatireBundle {
  readonly advisors: Record<AdvisorId, AdvisorCopy>;
  readonly kieze: Record<KiezId, string>;
  readonly identities: Record<KiezIdentity, { readonly label: string; readonly note: string }>;
  readonly difficulties: Record<Difficulty, { readonly label: string; readonly hint: string }>;
  readonly tags: Readonly<Record<string, string>>;
  readonly extraSubsidies: Readonly<Record<string, PolicyCopy>>;
  readonly extraDecrees: Readonly<Record<string, PolicyCopy>>;
  readonly rebuttals: Readonly<Record<string, string>>;
  readonly courtRound2: Record<CourtRound2Action, { readonly title: string; readonly pitch: string }>;
  readonly banter: Readonly<Record<string, string>>;
  readonly delays: Readonly<Record<string, string>>;
  readonly demandTargets: Readonly<Record<string, string>>;
  readonly extraToasts: Readonly<Record<string, string>>;
  readonly extraHeadlines: Readonly<
    Record<string, { readonly head: string; readonly sub: string; readonly article: string }>
  >;
  readonly ui: {
    readonly difficulty: string;
    readonly options: string;
    readonly sandbox: string;
    readonly actLabel: (act: number) => string;
    readonly undo: string;
    readonly overlay: string;
    readonly sound: string;
    readonly muted: string;
    readonly menu: string;
    readonly resume: string;
    readonly time: string;
    readonly camera: string;
    readonly newGame: string;
    readonly startNewGame: string;
    readonly controlsLine: string;
    readonly housesCount: (n: number) => string;
    readonly unrestLabel: string;
    readonly yourPrefix: (name: string) => string;
    readonly neighborPrefix: (name: string) => string;
    readonly forSale: string;
    readonly civic: string;
    readonly buy: string;
    readonly sell: string;
    readonly raiseRentFirst: string;
    readonly twiceRent: string;
    readonly birchStool: string;
    readonly tourists: string;
    readonly cutHeat: string;
    readonly ultra: string;
    readonly ultraHint: string;
    readonly applicants: (n: number) => string;
    readonly omaErna: string;
    readonly rivalOwner: string;
    readonly rivalBuyout: string;
    readonly rivalSabotage: string;
    readonly tabGrants: string;
    readonly tabDecrees: string;
    readonly tabEmpire: string;
    readonly upkeepTitle: string;
    readonly upkeepLow: string;
    readonly upkeepMid: string;
    readonly upkeepHigh: string;
    readonly upkeepLowBadge: string;
    readonly upkeepMidBadge: string;
    readonly upkeepHighBadge: string;
    readonly offshoreTitle: string;
    readonly wireBtn: string;
    readonly offshoreCooldown: (m: number) => string;
    readonly offshoreAuditRisk: (pct: number) => string;
    readonly fleeBtn: string;
    readonly rivalHeader: string;
    readonly demandTitle: string;
    readonly demandReward: string;
    readonly sparkNet: string;
    readonly sparkRange: string;
    readonly dilemmaExpires: (m: number) => string;
    readonly round1: string;
    readonly round2: string;
    readonly rebuttalBy: string;
    readonly courtStakes: string;
    readonly mergeGoal: string;
    readonly monthUnlock: (m: number) => string;
    readonly senateUnlock: (pct: number) => string;
    readonly needsCreative: string;
    readonly stageUnlocked: (stage: number) => string;
    readonly goalText: (key: string, current: number, target: number, starterSelected: boolean) => string;
    readonly grade: string;
    readonly score: string;
    readonly statDilemmas: string;
    readonly statCourts: string;
    readonly statRaids: string;
    readonly statRivals: string;
    readonly statOffshore: string;
  };
}

// Strict word budgets: banter <= 12 words, subsidy/decree flavor <= 8 words.
export const SATIRE_EN: SatireBundle = {
  advisors: {
    hebel: { name: "Dr. Falk von Hebel", role: "Yield Strategist", initials: "FH" },
    baerbel: { name: "Bärbel Klinke", role: "Tenant Union", initials: "BK" },
    faxmann: { name: "Senator Faxmann", role: "Permits & Fax", initials: "HF" },
    matti: { name: "DJ Matti", role: "Creative Scene", initials: "DM" },
    streng: { name: "Judge Dr. Streng", role: "District Court", initials: "IS" },
    quadratmeter: { name: "Graf Quadratmeter", role: "ImmoRex AG", initials: "GQ" },
  },
  kieze: {
    ufer_west: "Ufer-West",
    kreuz_kern: "Kreuz-Kern",
    ost_platte: "Ost-Platte",
    industrie_spitze: "Industrie-Spitze",
    spree_sued: "Spree-Süd",
    sued_kiez: "Süd-Kiez",
  },
  identities: {
    working_class: { label: "Working Class", note: "Steady rents" },
    bohemian: { label: "Bohemian", note: "+25% hype" },
    gentrifying: { label: "Gentrifying", note: "+20% rent ceiling" },
    yuppie_fortress: { label: "Yuppie Fortress", note: "+18% luxury rent" },
    rebel_zone: { label: "Rebel Zone", note: "+40% unrest" },
    luxury_enclave: { label: "Luxury Enclave", note: "+22% super-block rent" },
  },
  difficulties: {
    relaxed: { label: "Relaxed", hint: "Softer unrest, extra cash" },
    standard: { label: "Standard", hint: "Classic Berlin balance" },
    berlin_hell: { label: "Berlin Hell", hint: "Fierce protests, tight cash" },
  },
  tags: {
    greedy: "Greedy",
    bribe: "Backroom",
    pr: "PR Spin",
    absurd: "Absurd",
    fair: "Fair",
    offshore: "Offshore",
    shady: "Shady",
    risky: "Risky",
    bold: "Bold",
    civic: "Civic",
    hype: "Hype",
    cheap: "Frugal",
  },
  extraSubsidies: {
    biodiversitaet_fledermaus: {
      name: "Fledermaus-Artenschutz",
      flavor: "Nail one bat-box upstairs; invoice Brussels proudly.",
      effect: "Low scandal · +Eco PR",
    },
    fernwaerme_mogelpackung: {
      name: "Fernwärme-Mogelpackung",
      flavor: "Paint the rusty coal pipe bright emerald.",
      effect: "Big payout · +Scandal",
    },
  },
  extraDecrees: {
    propaganda_litfass: {
      name: "Litfaß-Wohlfühlkampagne",
      flavor: "Smiling stock-photo tenants praising higher rents.",
      effect: "Slows unrest",
    },
    mietspiegel_frisieren: {
      name: "Mietspiegel-Kosmetik",
      flavor: "Sneak Monaco penthouses into Kreuzberg’s rent index.",
      effect: "+Rent ceiling · +Scandal",
    },
    polizei_sondergala: {
      name: "Präsidiums-Sondergala",
      flavor: "Open bar keeps police dispatches lightning-fast.",
      effect: "Stronger crackdown",
    },
    denkmalschutz_ex: {
      name: "Denkmalschutz-Befreiung",
      flavor: "Reclassify historic stucco as optional legacy debris.",
      effect: "Cheaper merges · −Creatives",
    },
  },
  rebuttals: {
    rebuttal_cousin_dog:
      "“Objection! That ‘cousin from Munich’ is a 14-year-old dachshund named Baron von Wuff!”",
    rebuttal_fax_expired:
      "“This ‘emergency inspection’ was faxed in 2011 by your own brother-in-law!”",
    rebuttal_receipt_found:
      "“Your receipt says ‘1x yacht cushion, thank you for swift eviction’!”",
  },
  courtRound2: {
    appeal_bribe: {
      title: "Symposium Grant",
      pitch: "Slide a thick envelope labeled ‘jurisprudence’ across the bench.",
    },
    appeal_loophole: {
      title: "Cite Subclause ∞",
      pitch: "Stall the judge with a 600-page thermal-fax addendum.",
    },
    settle: {
      title: "Pay Moving Stipend",
      pitch: "Clean eviction with zero scandal. Hurts the wallet.",
    },
  },
  banter: {
    welcome: "Walls don’t pay dividends — bold rents do.",
    start: "Walls don’t pay dividends — bold rents do.",
    stage_2: "Nice raise! Buy a neighbor or build.",
    stage_3: "Three houses! Merge two into one block.",
    stage_4: "Senate noticed! Open it for free cash.",
    stage_5: "ImmoRex AG crossed the Spree. Watch for protests now!",
    stage_6: "Final stretch! Build the tower or wire cash to Zürich.",
    rival_enter: "Bon appetit! ImmoRex AG just claimed the south bank.",
    merge: "Magnificent! Two modest houses fused into gleaming profit.",
    rent_hike: "Bold hike! Tenants are refreshing listings in tears.",
    ultra_rent: "Ultra rent active! Berlin is officially Monaco-on-Spree.",
    rent_ultra: "Ultra rent active! Berlin is officially Monaco-on-Spree.",
    rent_lower: "Lowering rent?! Someone swapped my espresso for decaf.",
    furnished: "One €12 birch stool equals turnkey luxury. Bravo.",
    vacation_on: "Rolling suitcases at 3 a.m. — sweet tourism percussion!",
    vacation_rental: "Rolling suitcases at 3 a.m. — sweet tourism percussion!",
    heat_throttled: "Brisk 14 °C builds character and halves boiler bills.",
    heat_throttle: "Brisk 14 °C builds character and halves boiler bills.",
    pipe_burst: "Ceiling’s leaking! Cut heat again and buy gondolas.",
    subsidy: "Taxpayer funds wired cleanly. Bless thermal-paper democracy!",
    market_phase: "Market cycle just shifted — watch those Spree-Bank rates!",
    margin_call: "Margin call! Spree-Bank slapped 1.8× penalty APR on our over-leveraged debt!",
    referendum_called: "Ballot boxes are out! Keep unrest under 50% on Vote Day.",
    referendum_survived: "Volksentscheid defeated! Champagne and +€40k investor rally.",
    auction_started: "A heritage Altbau goes under the gavel — outbid me if you dare!",
    decree: "Stamped and filed in triplicate. Totally normal governance.",
    court_win: "Justice prevails for whoever brought the thickest binder!",
    court_loss: "Tenants popped Späti prosecco outside court. Unacceptable.",
    raid: "Inspector raid! Quick, call those tourists your cousins!",
    rival_bought: "ImmoRex AG loses! The Graf shattered his monocle.",
    rival_buyout: "ImmoRex AG loses! The Graf shattered his monocle.",
    rival_sabotaged: "A sand-lizard tip?! Dreadfully unsporting — faxing lawyers!",
    rival_sabotage: "One sand-lizard tip froze ImmoRex’s crane solid.",
    rival_built: "Ha! ImmoRex AG snapped up prime Spree frontage!",
    rival_sniped: "Oh, did you want that lot next door? ImmoRex AG just closed on it!",
    rival_merged: "ImmoRex AG fused two tenements into a chrome super-block!",
    rival_lobby: "My champagne gala at Rotes Rathaus just cooled Senator Faxmann on you!",
    rival_upgraded: "Topped my Altbau with brass. Keep up, darling.",
    rival_expand: "Ha! ImmoRex AG snapped up prime Spree frontage!",
    protest: "Hand over the keys! Berlin isn’t your spreadsheet!",
    disaster: "Splendid timing! Handle the crisis before cameras arrive.",
    offshore_skim: "Silky transfer to Zürich. Your parachute grows thicker.",
    offshore_audit: "Finanzamt intercepted your Zürich wire! €45,000 fine.",
    offshore_audit_caught: "Finanzamt intercepted your Zürich wire! €45,000 fine.",
    grundsteuer: "Quarterly property tax landed! The Senate sends thanks.",
    rival_taunt: "Did your tenants just walk to my rooftop bar?",
    rival_poach: "The Graf launched a flashy billboard blitz nearby!",
    undo: "Rewound! Even the Bauamt never noticed.",
    oma_erna: "Touch Oma Erna’s cake and the whole district marches.",
    dilemma: "Fresh mess on your desk — choose before evening news.",
    displacement: "Careful: you’re pricing out the DJs who built hype!",
    demand_complete: "Faction demand met — enjoy the wire transfer!",
    demand_failed: "Deadline missed. Berlin voters have long memories.",
    subsidy_audit: "Auditors checked our styrofoam receipts! Half the grant vanished.",
    lobby_tenants: "Free filter coffee bought us quiet hallways — for three months.",
    gentrify_flip: "The corner Späti just flipped into a €7.50 oat-milk matcha bar. RIP €1.50 pilsner.",
    reserve_annexed: "You rezoned 56 protected landmark lots?! Lay streets fast before the referendum explodes!",
    east_bridge_built: "Spree-Brücke Ost is open! East-bank traffic and property values are surging.",
    city_charter: "Stadtentwicklungs-Charta passed! Municipal parks are yours to rezone — shape Berlin!",
    borough_expanded: "Welcome to your next Berlin borough! Fresh streets, fresh tenants, familiar war chest.",
    boardroom_pivot: "New annual business model ratified! Investors are applauding furiously.",
    cash_front_raid: "Steuerfahndung raided your 'cash-only' Späti register! €12,000 fine.",
    lobby_senate: "A tasteful party donation just unstuck your fax folder!",
    lobby_investors: "Champagne pitch landed! Investors love our ‘scarcity narrative.’",
    lobby_creatives: "Secret loft rave packed! Everybody forgot who raised their rent.",
  },
  delays: {
    delay_airbnb_fine: "Football-final surge caught! Rental fine deducted.",
    delay_audit_leak: "That “lost” Zug fax hit the front page!",
    delay_bat_grant: "Your Bat Loft won an EU ecology prize!",
    delay_bauamt_order: "Bauamt rejected your “French window” — rebuild ordered!",
    delay_book_deal: "Your smug podcast landed a bestseller deal!",
    delay_cartel_raid: "Antitrust police raided your cartel! Fine deducted.",
    delay_club_closed: "New condo neighbors shut down Klangwerk-Club!",
    delay_docu_viral: "“Concrete & Spores” hit four million views!",
    delay_erna_backlash: "Your Oma Erna ad triggered massive outrage!",
    delay_fund_headline: "Tabloids traced the sovereign wire to you!",
    delay_gala_photo: "A waiter photographed that envelope under your napkin!",
    delay_grant_clawback: "Auditors clawed back the missing paint budget!",
    delay_heir_lawsuit: "The phantom tenant’s heirs arrived with lawyers!",
    delay_noise_fine: "The Ordnungsamt finally mailed the rave fine.",
    delay_pipe_freeze: "Branded blankets couldn’t stop frozen winter pipes!",
    delay_tuev_fine: "TÜV confiscated your €1 elevator coin-slot!",
    delay_unicorn_bankrupt: "BrotChain went bankrupt! Keep the glass slide.",
    delay_ber_customs: "Airport customs raided your suitcase cellar! Fine issued.",
    delay_bass_protest: "Ravers threw a 3-day street protest outside your lobby!",
    delay_meter_fine: "Consumer watchdogs exposed your 16°C AI radiator meters!",
    delay_wasp_panic: "Artisanal courtyard bees chased a tenant inspector down the street!",
    delay_tunnel_audit: "BVG engineers proved that crack predates the Berlin Wall!",
  },
  demandTargets: {
    heating_90: "Keep upkeep at 90%+",
    add_creative: "Build 1 Späti, Matcha, or Club",
    add_superblock: "Merge 1 super-block",
    scandal_under_30: "Keep Scandal below 30%",
    demand_tenants_heating: "Keep upkeep at 90%+",
    demand_creatives_venue: "Build 1 Späti, Matcha, or Club",
    demand_investors_superblock: "Merge 1 super-block",
    demand_senate_low_scandal: "Keep Scandal below 30%",
  },
  extraToasts: {
    undo_done: "Undone.",
    stage_unlock: "Stage unlocked!",
    neutral_bought: "House bought!",
    building_sold: "House sold!",
    offshore_skimmed: "Wired to Zürich.",
    offshore_caught: "Audit hit! €45,000 fine.",
    grundsteuer_paid: "Property tax paid.",
    rival_takeover: "ImmoRex AG took over Berlin!",
    rival_bought: "Rival block bought!",
    rival_sabotaged: "Rival sabotaged!",
    rival_merged: "ImmoRex AG merged a 2×1 super-block!",
    rival_lobby: "ImmoRex AG lobbied the Senate (−3%)!",
    vacation_on: "Switched to tourists.",
    vacation_off: "Back to long-term lease.",
    heat_throttled: "Heat cut (−50%).",
    heat_restored: "Heat restored.",
    raid_hit: "Tourist raid! Fine paid.",
    vacation_raid: "Tourist raid! Fine paid.",
    dilemma_resolved: "Decision logged.",
    delayed_boomerang: "An old scheme boomeranged!",
    demand_complete: "Demand completed!",
    demand_completed: "Demand completed!",
    demand_failed: "Demand expired.",
    bankruptcy_warning: "Low cash — bankruptcy looms!",
    margin_call: "Margin call! 1.8× penalty APR.",
    banter_margin_call: "Margin call! 1.8× penalty APR.",
    disaster_started: "New crisis started!",
    oma_erna_protected: "Oma Erna’s lease is protected.",
    act_2: "Act II: Pressure rises!",
    act_3: "Act III: Final showdown!",
    subsidy_audit_hit: "Grant audit clawback!",
    borough_expanded: "Expanded to next Berlin borough!",
    boardroom_pivot_locked: "Boardroom strategy locked!",
    cash_front_on: "Cash-only front active — funneling to Zürich!",
    cash_front_off: "Card reader plugged back in.",
    cash_front_raid: "Tax raid on cash-only shop! €12,000 fine.",
  },
  extraHeadlines: {
    victory_offshore: {
      head: "LANDLORD VANISHES TO ZÜRICH WITH €250K+!",
      sub: "Leaving behind 14 birch stools and one unpaid fax bill.",
      article:
        "Witnesses saw the CEO board a private seaplane wearing cashmere sunglasses. Senator Faxmann promised a 12-year inquiry once toner arrives.",
    },
    victory_saint: {
      head: "MIRACLE: AN HONEST BERLIN LANDLORD?!",
      sub: "Three years of fair rents and warm radiators stun economists.",
      article:
        "Berliners wept as radiators clicked on without a court order. Oma Erna baked a 4-meter plum cake while the Graf fainted.",
    },
    defeat_bankrupt_coop: {
      head: "BANKRUPT SAINT OF THE KIEZ!",
      sub: "Oma Erna baked you a cake while the bailiff took your last birch stool.",
      article:
        "Berlin’s kindest co-op kept rents fair and radiators humming until Spree-Bank auctioned the office kettle. Tenants held a warm vigil at the Späti.",
    },
  },
  ui: {
    difficulty: "Difficulty",
    options: "Options",
    sandbox: "Sandbox (All Unlocked)",
    actLabel: (a) => (a === 1 ? "Act I" : a === 2 ? "Act II" : "Act III"),
    undo: "Undo",
    overlay: "Overlay",
    sound: "Sound",
    muted: "Muted",
    menu: "Menu",
    resume: "Resume",
    time: "Time",
    camera: "Camera",
    newGame: "New Game",
    startNewGame: "Start New Game",
    controlsLine: "Drag: Pan · Right-drag: Rotate · Scroll: Zoom · Click: Select · Esc: Cancel",
    housesCount: (n) => (n === 1 ? "1 House" : `${n} Houses`),
    unrestLabel: "Unrest",
    yourPrefix: (name) => `Your ${name}`,
    neighborPrefix: (name) => `Neighbor ${name}`,
    forSale: "For Sale",
    civic: "Civic",
    buy: "Buy",
    sell: "Sell",
    raiseRentFirst: "Raise your house's rent first.",
    twiceRent: "+55% rent · −25% upkeep",
    birchStool: "Furnish (+15% rent · cap-free · +4 unrest)",
    tourists: "Airbnb (+55% rent · raid risk)",
    cutHeat: "Cut Heat (−50% upkeep · +16 unrest · pipe risk)",
    ultra: "Ultra",
    ultraHint: "Needs Indexmiete decree",
    applicants: (n) => `${n} applicants`,
    omaErna: "Oma Erna · 1904",
    rivalOwner: "ImmoRex AG",
    rivalBuyout: "Buy Out",
    rivalSabotage: "Sabotage",
    tabGrants: "Grants",
    tabDecrees: "Decrees",
    tabEmpire: "Cabinet",
    upkeepTitle: "Upkeep",
    upkeepLow: "Cheap",
    upkeepMid: "Normal",
    upkeepHigh: "Plush",
    upkeepLowBadge: "Pipes may burst",
    upkeepMidBadge: "Balanced city upkeep",
    upkeepHighBadge: "Calm tenants, pricey",
    offshoreTitle: "Zürich Vault",
    wireBtn: "Wire €25k",
    offshoreCooldown: (m) => `Wait ${m} mo`,
    offshoreAuditRisk: (pct) => `Audit Risk ${pct}%`,
    fleeBtn: "Flee!",
    rivalHeader: "ImmoRex AG",
    demandTitle: "Demand",
    demandReward: "Reward",
    sparkNet: "Net / mo",
    sparkRange: "12 mo",
    dilemmaExpires: (m) => `${m} mo left`,
    round1: "Round 1",
    round2: "Round 2 · Rebuttal",
    rebuttalBy: "Bärbel Klinke",
    courtStakes: "Squatter eviction · Win: reclaim & rent · Lose: pay fine & retry.",
    mergeGoal: "Click 2 adjacent houses",
    monthUnlock: (m) => `Month ${m}`,
    senateUnlock: (pct) => `Senate ${pct}%`,
    needsCreative: "Needs Späti",
    stageUnlocked: (s) => `Stage ${s} unlocked!`,
    goalText: (key, current, target, starterSelected) => {
      switch (key) {
        case "goal_raise_rent":
          return starterSelected ? "Raise your rent" : "Click your gold house";
        case "goal_own_three":
          return `Own ${target} houses (${current}/${target})`;
        case "goal_merge_block":
          return "Merge 2 houses";
        case "goal_claim_grant":
          return "Claim a Senate grant";
        case "goal_reach_300k":
          return `Reach €${Math.round(target / 1000)}k`;
        case "goal_win_berlin":
          return "Reach €550k & €30/m²";
        default:
          return "Grow your empire";
      }
    },
    grade: "Grade",
    score: "Score",
    statDilemmas: "Dilemmas",
    statCourts: "Courts W/L",
    statRaids: "Raids",
    statRivals: "Buyouts",
    statOffshore: "Offshore",
  },
};
