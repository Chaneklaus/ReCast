--!strict
-- ReCast: the mod's own menu. The kit's page (ui_kit_page) keeps the rows, the highlight, the tabs
-- and the buttons; the drawing is the menu's own (the author's design, "The menu's look" near the end).
-- F3 (or LB + D-pad left) opens and closes it. Goes in VODKA's `scripts` folder, beside VISE's
-- `lib`. What is chosen is kept by VISE in `scripts/.data/recast.json`; the mod
-- (plugins/recast.asi) reads that file and does the rest. Nothing of the game is touched here.
--
-- Each lead has a tab (Jason, then Lucia): who is played as now (A there goes back to the lead as
-- the game has them), a search that narrows the list below it, the most asked-for ones, and
-- everyone the mod offers. The right side shows the highlighted one with its portrait (the game's
-- own picture for Lucia and Jason).
-- Options (trial 10) also has Reset Hair, Reset Make-up and Reset Outfit: an alert asks for whom,
-- the one in Lucia's place or the one in Jason's, and the press is counted for the mod to do once.
-- Under them (trial 11) are the mod's switches, On or Off on the right as the mod says they are, and last
-- (1.1.1) "Uninstall", to press before the mod is deleted.

local UI = require("ui_kit")

-- The kit writes with its own letters. Asking VISE 0.4.0 for the game's font (game_atlas) can
-- bring the game down: it leaves part of the texture's description unwritten (VISE #152, fixed
-- in 0.5.0).
require("ui_kit_draw").hooks.game_atlas = function()
    return nil, "building"
end

-- Every character the mod offers: its id (as the mod names it), the name shown, f / m / ? (a woman,
-- a man), and the lead ("lucia" / "jason") in whose place it was one of the first the mod knew well ("" for
-- the others).
-- BEGIN CHARACTERS (written by menu/gen-characters.py; do not edit by hand)
local CHARACTERS: { any } = {
    { id = "abe_gonzales", name = "Abe", kind = "m", lead = "" },
    { id = "abel", name = "Abel", kind = "m", lead = "" },
    { id = "alex", name = "Alex", kind = "m", lead = "" },
    { id = "ali", name = "Ali", kind = "f", lead = "" },
    { id = "alicia", name = "Alicia", kind = "f", lead = "" },
    { id = "alvan_west", name = "Alvan West", kind = "m", lead = "" },
    { id = "anchor_bartender", name = "Anchor Bartender", kind = "m", lead = "" },
    { id = "hotel_playboy", name = "Andre", kind = "m", lead = "" },
    { id = "andrea", name = "Andrea", kind = "f", lead = "lucia" },
    { id = "hollow_earther", name = "Andrew", kind = "m", lead = "" },
    { id = "andrew_node", name = "Andrew Node", kind = "m", lead = "" },
    { id = "andres_deleon", name = "Andrés", kind = "m", lead = "" },
    { id = "andy", name = "Andy", kind = "f", lead = "" },
    { id = "annabelle", name = "Annabelle", kind = "f", lead = "" },
    { id = "arnold_rubio", name = "Arnold Rubio", kind = "m", lead = "" },
    { id = "artim", name = "Artim", kind = "m", lead = "" },
    { id = "aussie", name = "Aussie", kind = "m", lead = "" },
    { id = "baeluxe", name = "Bae-Luxe", kind = "f", lead = "lucia" },
    { id = "bailey", name = "Bailey", kind = "f", lead = "" },
    { id = "bailey_moore", name = "Bailey Moore", kind = "f", lead = "" },
    { id = "bar_aviator1", name = "Bar Aviator1", kind = "m", lead = "" },
    { id = "bar_aviator2", name = "Bar Aviator2", kind = "m", lead = "" },
    { id = "bar_aviator4", name = "Bar Aviator4", kind = "m", lead = "" },
    { id = "bar_dancer", name = "Bar Dancer", kind = "m", lead = "" },
    { id = "beau_carson", name = "Beau", kind = "m", lead = "" },
    { id = "beefslap", name = "Beefslap", kind = "m", lead = "" },
    { id = "beelzebub", name = "Beelzebub", kind = "m", lead = "" },
    { id = "benicio_banda", name = "Benicio", kind = "m", lead = "" },
    { id = "bert", name = "Bert", kind = "m", lead = "" },
    { id = "bianca_celestino", name = "Bianca", kind = "f", lead = "" },
    { id = "big_mike", name = "Big Mike", kind = "m", lead = "" },
    { id = "billy", name = "Billy", kind = "m", lead = "" },
    { id = "bj", name = "BJ", kind = "m", lead = "" },
    { id = "bledar", name = "Bledar", kind = "m", lead = "" },
    { id = "bones", name = "Bones", kind = "m", lead = "" },
    { id = "boobie", name = "Boobie", kind = "m", lead = "jason" },
    { id = "boobie_driver", name = "Boobie Driver", kind = "m", lead = "" },
    { id = "bret_vogel", name = "Bret Vogel", kind = "m", lead = "" },
    { id = "brian_bradley", name = "Brian Bradley", kind = "m", lead = "" },
    { id = "brian", name = "Brian Heder", kind = "m", lead = "" },
    { id = "briana", name = "Briana", kind = "f", lead = "" },
    { id = "buck_wilder", name = "Buck Wilder", kind = "m", lead = "" },
    { id = "bud", name = "Bud", kind = "m", lead = "" },
    { id = "buddy_krever", name = "Buddy Krever", kind = "m", lead = "" },
    { id = "burim", name = "Burim", kind = "m", lead = "" },
    { id = "bush", name = "Bush", kind = "m", lead = "" },
    { id = "cal", name = "Cal", kind = "m", lead = "jason" },
    { id = "cal_brother_in_law", name = "Cal Brother In Law", kind = "m", lead = "" },
    { id = "cal_sister", name = "Cal Sister", kind = "f", lead = "" },
    { id = "cameron", name = "Cameron", kind = "m", lead = "" },
    { id = "camila_fuentes", name = "Camila Fuentes", kind = "f", lead = "" },
    { id = "carter_abbott", name = "Carter", kind = "m", lead = "" },
    { id = "cass", name = "Cass", kind = "m", lead = "" },
    { id = "castro", name = "Castro", kind = "m", lead = "" },
    { id = "catfish", name = "Catfish", kind = "m", lead = "" },
    { id = "cecilia_richardson", name = "Cecilia", kind = "f", lead = "" },
    { id = "hotel_widow", name = "Celine", kind = "f", lead = "" },
    { id = "cellerica_cassie", name = "Cellerica Cassie", kind = "f", lead = "" },
    { id = "cellerica_jenna", name = "Cellerica Jenna", kind = "f", lead = "" },
    { id = "cellerica_lauren", name = "Cellerica Lauren", kind = "f", lead = "" },
    { id = "cellerica_megan", name = "Cellerica Megan", kind = "f", lead = "" },
    { id = "cellerica_natalie", name = "Cellerica Natalie", kind = "f", lead = "" },
    { id = "cerise", name = "Cerise", kind = "f", lead = "" },
    { id = "chester", name = "Chester", kind = "m", lead = "" },
    { id = "chester_fuller", name = "Chester #2", kind = "m", lead = "" },
    { id = "chuck", name = "Chuck", kind = "m", lead = "" },
    { id = "club_vip_guest", name = "Club VIP Guest", kind = "m", lead = "" },
    { id = "construction_boss", name = "Construction Boss", kind = "m", lead = "" },
    { id = "cordite_brown", name = "Cordite Brown", kind = "m", lead = "" },
    { id = "courtney", name = "Courtney", kind = "f", lead = "" },
    { id = "courtney_maypole", name = "Courtney Maypole", kind = "f", lead = "" },
    { id = "cryptonut", name = "Cryptonut", kind = "m", lead = "" },
    { id = "cullen", name = "Cullen", kind = "m", lead = "" },
    { id = "cesar_navarro", name = "César", kind = "m", lead = "" },
    { id = "danny", name = "Danny", kind = "m", lead = "" },
    { id = "dante_fresh", name = "Dante Fresh", kind = "m", lead = "" },
    { id = "dardan", name = "Dardan", kind = "m", lead = "" },
    { id = "darianna", name = "Darianna", kind = "f", lead = "" },
    { id = "dave", name = "Dave", kind = "m", lead = "" },
    { id = "dealergoon_joe", name = "Dealergoon Joe", kind = "m", lead = "" },
    { id = "dealergoon_milton", name = "Dealergoon Milton", kind = "m", lead = "" },
    { id = "debora", name = "Debora", kind = "f", lead = "" },
    { id = "delights_bartender", name = "Delights Bartender", kind = "m", lead = "" },
    { id = "delights_bouncer", name = "Delights Bouncer", kind = "m", lead = "" },
    { id = "delights_dj", name = "Delights Club DJ", kind = "m", lead = "" },
    { id = "dirtycop_01", name = "Dirtycop #1", kind = "m", lead = "" },
    { id = "dirtycop_02", name = "Dirtycop #2", kind = "m", lead = "" },
    { id = "dj_pretzel", name = "DJ Pretzel", kind = "m", lead = "" },
    { id = "dj_sj_manager", name = "DJ Sj Manager", kind = "m", lead = "" },
    { id = "dj_tipdollaz", name = "DJ TipDollaz", kind = "m", lead = "" },
    { id = "chart_bestman", name = "Dobbs", kind = "m", lead = "" },
    { id = "dodo_steve", name = "Dodo Steve", kind = "m", lead = "" },
    { id = "donatello_assistant", name = "Donatello Assistant", kind = "m", lead = "" },
    { id = "donatello_lambrini", name = "Donatello Lambrini", kind = "m", lead = "" },
    { id = "donnie", name = "Donnie", kind = "m", lead = "" },
    { id = "dook", name = "Dook", kind = "m", lead = "" },
    { id = "dorean", name = "Dorean", kind = "f", lead = "" },
    { id = "douche", name = "Douche", kind = "m", lead = "" },
    { id = "doug", name = "Doug", kind = "m", lead = "" },
    { id = "dr_merle", name = "Dr Merle", kind = "m", lead = "" },
    { id = "dr_ray_dangelo", name = "Dr Ray Dangelo", kind = "m", lead = "" },
    { id = "dr_bill", name = "Dr. Bill", kind = "m", lead = "" },
    { id = "drequan", name = "Dre'Quan", kind = "m", lead = "jason" },
    { id = "dumpster", name = "Dumpster", kind = "m", lead = "" },
    { id = "dunk", name = "Dunk", kind = "m", lead = "" },
    { id = "dwnply", name = "DWNPLY", kind = "m", lead = "" },
    { id = "dylan_mac", name = "Dylan Mac", kind = "m", lead = "" },
    { id = "ej_billysgang", name = "Ej Billysgang", kind = "m", lead = "" },
    { id = "elonzo", name = "Elonzo", kind = "m", lead = "" },
    { id = "emelda", name = "Emelda", kind = "f", lead = "" },
    { id = "emilio_rayos", name = "Emilio", kind = "m", lead = "" },
    { id = "enrique_romero", name = "Enrique Romero", kind = "m", lead = "" },
    { id = "erin_henshaw", name = "Erin Henshaw", kind = "f", lead = "" },
    { id = "erjon", name = "Erjon", kind = "m", lead = "" },
    { id = "ernesto", name = "Ernesto", kind = "m", lead = "" },
    { id = "evelyn_andrews", name = "Evelyn", kind = "f", lead = "" },
    { id = "fabi", name = "Fabi", kind = "m", lead = "" },
    { id = "fabien_larouche", name = "Fabien Larouche", kind = "m", lead = "" },
    { id = "facetat", name = "Facetat", kind = "m", lead = "" },
    { id = "farmer_ronny", name = "Farmer Ronny", kind = "m", lead = "" },
    { id = "farmer_wendy", name = "Farmer Wendy", kind = "f", lead = "" },
    { id = "felipe", name = "Felipe", kind = "m", lead = "" },
    { id = "felixtheten", name = "Felixtheten", kind = "m", lead = "" },
    { id = "fire_marshal", name = "Fire Marshal", kind = "m", lead = "" },
    { id = "firewitch", name = "Firewitch", kind = "f", lead = "" },
    { id = "florencio", name = "Florencio", kind = "m", lead = "" },
    { id = "floyd_martin", name = "Floyd", kind = "m", lead = "" },
    { id = "francisco_delgado", name = "Francisco", kind = "m", lead = "" },
    { id = "frank", name = "Frank", kind = "m", lead = "" },
    { id = "frankie_delight", name = "Frankie Delight", kind = "m", lead = "" },
    { id = "freddie", name = "Freddie", kind = "m", lead = "" },
    { id = "gabriel", name = "Gabriel", kind = "m", lead = "" },
    { id = "gil_reynolds", name = "Gil Reynolds", kind = "m", lead = "" },
    { id = "giorgio_gallo", name = "Giorgio", kind = "m", lead = "" },
    { id = "gustavo_herrera", name = "Gustavo", kind = "m", lead = "" },
    { id = "benedict_halifax", name = "Halifax", kind = "m", lead = "" },
    { id = "hammerlady", name = "Hammerlady", kind = "f", lead = "" },
    { id = "hank", name = "Hank", kind = "m", lead = "" },
    { id = "hector_bookie", name = "Hector Bookie", kind = "m", lead = "" },
    { id = "herbert_watson", name = "Herbert Watson", kind = "m", lead = "" },
    { id = "hitman", name = "Hitman", kind = "m", lead = "" },
    { id = "homeowner", name = "Homeowner", kind = "m", lead = "" },
    { id = "hotel_bartender", name = "Hotel Bartender", kind = "m", lead = "" },
    { id = "hotelwoman", name = "Hotelwoman", kind = "f", lead = "" },
    { id = "iris", name = "Iris", kind = "f", lead = "" },
    { id = "isabella", name = "Isabella", kind = "f", lead = "" },
    { id = "jacki", name = "Jacki", kind = "f", lead = "" },
    { id = "jackson_strap", name = "Jackson Strap", kind = "m", lead = "" },
    { id = "jada_watts", name = "Jada Watts", kind = "f", lead = "" },
    { id = "jalen_wang", name = "Jalen", kind = "m", lead = "" },
    { id = "janet", name = "Janet", kind = "f", lead = "" },
    { id = "janice", name = "Janice", kind = "f", lead = "" },
    { id = "jasir", name = "Jasir", kind = "m", lead = "" },
    { id = "jaylah", name = "Jaylah", kind = "f", lead = "" },
    { id = "jeff", name = "Jeff", kind = "m", lead = "" },
    { id = "chart_bachelor", name = "Jeremy", kind = "m", lead = "" },
    { id = "jeremy", name = "Jeremy #2", kind = "m", lead = "" },
    { id = "jerry_turner", name = "Jerry Turner", kind = "m", lead = "" },
    { id = "jess", name = "Jess", kind = "f", lead = "" },
    { id = "jimmy_de_santa", name = "Jimmy De Santa", kind = "m", lead = "" },
    { id = "jimmy_speargunguy", name = "Jimmy Speargunguy", kind = "m", lead = "" },
    { id = "joe_lannuzzi", name = "Joe Lannuzzi", kind = "m", lead = "" },
    { id = "joey", name = "Joey", kind = "m", lead = "" },
    { id = "jordan", name = "Jordan", kind = "f", lead = "" },
    { id = "jose_bermudez", name = "Jose Bermudez", kind = "m", lead = "" },
    { id = "judd_beavan", name = "Judd", kind = "m", lead = "" },
    { id = "justin_tipman", name = "Justin Tipman", kind = "m", lead = "" },
    { id = "kai", name = "Kai", kind = "m", lead = "" },
    { id = "kamal", name = "Kamal", kind = "m", lead = "" },
    { id = "karim", name = "Karim", kind = "m", lead = "" },
    { id = "kat", name = "Kat", kind = "f", lead = "lucia" },
    { id = "kd", name = "Kd", kind = "m", lead = "" },
    { id = "kenny_brewster", name = "Kenny Brewster", kind = "m", lead = "" },
    { id = "kent_andrews", name = "Kent Andrews", kind = "m", lead = "" },
    { id = "kent_paul", name = "Kent Paul", kind = "m", lead = "" },
    { id = "kenton_rees", name = "Kenton", kind = "m", lead = "" },
    { id = "kevin_kueh", name = "Kevin Kueh", kind = "m", lead = "" },
    { id = "kordell_grant", name = "Kordell", kind = "m", lead = "" },
    { id = "chart_friend", name = "Kyle", kind = "m", lead = "" },
    { id = "kyle", name = "Kyle #2", kind = "m", lead = "" },
    { id = "lance_the_dancer", name = "Lance The Dancer", kind = "m", lead = "" },
    { id = "lavaughn", name = "Lavaughn", kind = "m", lead = "" },
    { id = "levi", name = "Levi", kind = "m", lead = "" },
    { id = "lexy_campbell", name = "Lexy", kind = "f", lead = "" },
    { id = "linda", name = "Linda", kind = "f", lead = "" },
    { id = "liquid_wilson", name = "Liquid Wilson", kind = "m", lead = "" },
    { id = "little_sal", name = "Little Sal", kind = "m", lead = "" },
    { id = "liz_jackson", name = "Liz Jackson", kind = "f", lead = "" },
    { id = "lorena_caminos", name = "Lorena", kind = "f", lead = "" },
    { id = "lori", name = "Lori", kind = "f", lead = "" },
    { id = "lucia_dad", name = "Lucia's Dad", kind = "m", lead = "" },
    { id = "lucky_the_dancer", name = "Lucky The Dancer", kind = "m", lead = "" },
    { id = "luis", name = "Luis", kind = "m", lead = "" },
    { id = "maleek_rivers", name = "Maleek Rivers", kind = "m", lead = "" },
    { id = "mam_matthews", name = "Mam", kind = "f", lead = "" },
    { id = "mandy", name = "Mandy", kind = "f", lead = "lucia" },
    { id = "mangrove_hunter", name = "Mangrove Hunter", kind = "m", lead = "" },
    { id = "manny_muscles", name = "Manny", kind = "m", lead = "" },
    { id = "manuel", name = "Manuel", kind = "m", lead = "" },
    { id = "marcel", name = "Marcel", kind = "m", lead = "" },
    { id = "marco", name = "Marco", kind = "m", lead = "" },
    { id = "mario_the_dancer", name = "Mario The Dancer", kind = "m", lead = "" },
    { id = "marissa_tercio", name = "Marissa Tercio", kind = "f", lead = "" },
    { id = "marta_ruiz", name = "Marta", kind = "f", lead = "" },
    { id = "marv_carpenter", name = "Marv", kind = "m", lead = "" },
    { id = "maryam_ansari", name = "Maryam Ansari", kind = "f", lead = "" },
    { id = "mattia", name = "Mattia", kind = "m", lead = "" },
    { id = "merman", name = "Merman", kind = "m", lead = "" },
    { id = "mia", name = "Mia", kind = "f", lead = "" },
    { id = "mike_jimenez", name = "Mike Jimenez", kind = "m", lead = "" },
    { id = "missy", name = "Missy", kind = "f", lead = "" },
    { id = "mommy", name = "Mommy", kind = "f", lead = "" },
    { id = "monalisa", name = "Monalisa", kind = "f", lead = "" },
    { id = "moses_watkins", name = "Moses Watkins", kind = "m", lead = "" },
    { id = "mendez", name = "Méndez", kind = "m", lead = "" },
    { id = "nancy_buchanan", name = "Nancy", kind = "f", lead = "" },
    { id = "nate_bozer", name = "Nate", kind = "m", lead = "" },
    { id = "nicole", name = "Nicole", kind = "f", lead = "lucia" },
    { id = "noah", name = "Noah", kind = "m", lead = "" },
    { id = "nolan_crockett", name = "Nolan Crockett", kind = "m", lead = "" },
    { id = "omar_dawoud", name = "Omar", kind = "m", lead = "" },
    { id = "out_of_towner", name = "Out Of Towner", kind = "f", lead = "" },
    { id = "papa_audacity", name = "Papa Audacity", kind = "m", lead = "" },
    { id = "parole_officer", name = "Parole Officer", kind = "m", lead = "" },
    { id = "party_exassist", name = "Party Exassist", kind = "f", lead = "" },
    { id = "percy", name = "Percy", kind = "m", lead = "" },
    { id = "pilot_pete", name = "Pete", kind = "m", lead = "" },
    { id = "pete_galecki", name = "Pete Galecki", kind = "m", lead = "" },
    { id = "petra", name = "Petra", kind = "f", lead = "lucia" },
    { id = "phil_cassidy", name = "Phil Cassidy", kind = "m", lead = "" },
    { id = "phil_jr", name = "Phil Jr", kind = "m", lead = "" },
    { id = "pisswasser_nein", name = "Pisswasser Nein", kind = "m", lead = "" },
    { id = "pooch", name = "Pooch", kind = "m", lead = "" },
    { id = "pool_shark", name = "Pool Shark", kind = "m", lead = "" },
    { id = "president_russo", name = "President Russo", kind = "m", lead = "" },
    { id = "pricilla_pace", name = "Pricilla", kind = "f", lead = "" },
    { id = "raina_koleva", name = "Raina", kind = "f", lead = "" },
    { id = "randy_kozlov", name = "Randy", kind = "m", lead = "" },
    { id = "raul", name = "Raul", kind = "m", lead = "jason" },
    { id = "raymond", name = "Raymond", kind = "m", lead = "" },
    { id = "rhonda", name = "Rhonda", kind = "f", lead = "" },
    { id = "ricky_miller", name = "Ricky", kind = "m", lead = "" },
    { id = "ricky_billysgang", name = "Ricky (Billy's Gang)", kind = "m", lead = "" },
    { id = "rita", name = "Rita", kind = "f", lead = "" },
    { id = "rob_car_salesman", name = "Rob Car Salesman", kind = "m", lead = "" },
    { id = "rocky_chavez", name = "Rocky", kind = "m", lead = "" },
    { id = "roman_olson", name = "Roman Olson", kind = "m", lead = "" },
    { id = "rosebud", name = "Rosebud", kind = "f", lead = "" },
    { id = "rosella_gallo", name = "Rosella Gallo", kind = "f", lead = "" },
    { id = "roxy", name = "Roxy", kind = "f", lead = "lucia" },
    { id = "royce", name = "Royce", kind = "m", lead = "" },
    { id = "roscoe", name = "Rudy", kind = "m", lead = "" },
    { id = "runthagauntlet", name = "RunThaGauntlet", kind = "m", lead = "" },
    { id = "sam_billysgang", name = "Sam (Billy's Gang)", kind = "f", lead = "" },
    { id = "sam_the_bookie", name = "Sam the Bookie", kind = "m", lead = "" },
    { id = "sandy", name = "Sandy", kind = "m", lead = "" },
    { id = "diego_lamora", name = "Santiago", kind = "m", lead = "" },
    { id = "santiago_lamora", name = "Santiago #2", kind = "m", lead = "" },
    { id = "santino", name = "Santino", kind = "m", lead = "" },
    { id = "savon", name = "Savon", kind = "m", lead = "" },
    { id = "scarlet_sun", name = "Scarlet Sun", kind = "f", lead = "" },
    { id = "selina", name = "Selina", kind = "f", lead = "lucia" },
    { id = "shane", name = "Shane", kind = "m", lead = "" },
    { id = "shanese", name = "Shanese", kind = "f", lead = "" },
    { id = "shirley_baker", name = "Shirley Baker", kind = "f", lead = "" },
    { id = "skinny", name = "Skinny", kind = "m", lead = "" },
    { id = "sparky", name = "Sparky", kind = "m", lead = "" },
    { id = "statewide_attorney", name = "Statewide Attorney", kind = "f", lead = "" },
    { id = "stefanie", name = "Stefanie", kind = "f", lead = "" },
    { id = "swamp_witch", name = "Swamp Witch", kind = "f", lead = "" },
    { id = "sweat_juicy", name = "Sweat Juicy", kind = "m", lead = "" },
    { id = "tal_bu", name = "Tal Bu", kind = "m", lead = "" },
    { id = "tal_dj_bd", name = "Tal DJ Bd", kind = "m", lead = "" },
    { id = "tal_dj_sj", name = "Tal DJ Sj", kind = "m", lead = "" },
    { id = "tal_kb", name = "Tal Kb", kind = "m", lead = "" },
    { id = "tal_sk", name = "Tal Sk", kind = "m", lead = "" },
    { id = "tal_sr", name = "Tal Sr", kind = "f", lead = "" },
    { id = "terro", name = "Terro", kind = "m", lead = "" },
    { id = "the_destroyer", name = "The Destroyer", kind = "m", lead = "" },
    { id = "the_hitman", name = "The Hitman", kind = "m", lead = "" },
    { id = "the_president", name = "The President", kind = "m", lead = "" },
    { id = "theimmigrator", name = "Theimmigrator", kind = "m", lead = "" },
    { id = "theo", name = "Theo", kind = "m", lead = "" },
    { id = "thiago", name = "Thiago", kind = "m", lead = "" },
    { id = "todd_bancroft", name = "Todd Bancroft", kind = "m", lead = "" },
    { id = "tub_drummer", name = "Tub Drummer", kind = "m", lead = "" },
    { id = "tyler", name = "Tyler", kind = "m", lead = "" },
    { id = "tyrone_havenall", name = "Tyrone Havenall", kind = "m", lead = "" },
    { id = "tyrone_russo", name = "Tyrone Russo", kind = "m", lead = "" },
    { id = "valentina", name = "Valentina", kind = "f", lead = "lucia" },
    { id = "vanessa", name = "Vanessa", kind = "f", lead = "" },
    { id = "vicki", name = "Vicki", kind = "f", lead = "lucia" },
    { id = "vinny_capsik", name = "Vinny", kind = "m", lead = "" },
    { id = "viper", name = "Viper", kind = "f", lead = "" },
    { id = "vypertec", name = "Vypertec", kind = "m", lead = "" },
    { id = "wade_howard", name = "Wade", kind = "m", lead = "" },
    { id = "watchdealer", name = "Watchdealer", kind = "m", lead = "" },
    { id = "wax", name = "Wax", kind = "m", lead = "" },
    { id = "wesley_simmons", name = "Wesley Simmons", kind = "m", lead = "" },
    { id = "wyman", name = "Wyman", kind = "m", lead = "" },
    { id = "y_valet_svr", name = "Y Valet Svr", kind = "m", lead = "" },
    { id = "yago_jimenez", name = "Yago", kind = "m", lead = "" },
    { id = "yasmani_cabrera", name = "Yasmani Cabrera", kind = "m", lead = "" },
    { id = "yolanda", name = "Yolanda", kind = "f", lead = "" },
    { id = "yvonne", name = "Yvonne", kind = "f", lead = "" },
    { id = "zach", name = "Zach", kind = "m", lead = "" },
    { id = "zaria_luckett", name = "Zaria", kind = "f", lead = "" },
    { id = "zeek", name = "Zeek", kind = "m", lead = "" },
}
-- END CHARACTERS

-- The game's own pictures of a character, by id: { set = texture set key, texture, w, h }. Drawn
-- in the right side's box; nothing is added to the mod for them.
-- BEGIN PICTURES (written by menu/gen-characters.py; do not edit by hand)
local PICTURES: { [string]: any } = {
}
-- END PICTURES

-- Lucia's and Jason's own portraits: the character switch's pictures (a set of two, 172 x 172).
PICTURES.lucia = { set = "0x93AB527C65761533", texture = "switch_lucia", w = 172, h = 172 }
PICTURES.jason = { set = "0x93AB527C65761533", texture = "switch_jason", w = 172, h = 172 }

local Draw = require("ui_kit_draw")
for id, p in pairs(PICTURES) do
    Draw.GAME_PICTURES["recast_" .. id] = { set = p.set, texture = p.texture, w = p.w, h = p.h }
end

-- Each character's model, by id: the 64-bit key the game knows it by (from the mod's list,
-- src/everyone.rs). Only the model preview uses it.
-- BEGIN MODELS (written from src/everyone.rs; do not edit by hand)
local MODELS: { [string]: string } = {
    ["abe_gonzales"] = "0x7D5C1964D94F2D9D",
    ["abel"] = "0xF9B2513AFA3DB54C",
    ["alex"] = "0x82C9B1297F82B78F",
    ["ali"] = "0xE51C07D47574E857",
    ["alicia"] = "0x04531AD4B3DB3B07",
    ["alvan_west"] = "0xD37303220D88BA9F",
    ["anchor_bartender"] = "0xE7E014D482974E05",
    ["andrea"] = "0xE9648A99E2870F62",
    ["andres_deleon"] = "0x8A7A70E96C6F56A8",
    ["andrew_node"] = "0x479C8A2EACCFEA5B",
    ["andy"] = "0xF2E14BD4FCEBB54F",
    ["annabelle"] = "0x0870A89DFBAA8DE1",
    ["arnold_rubio"] = "0xFF74081FCEC5D72F",
    ["artim"] = "0x3E0FB17676E56192",
    ["aussie"] = "0x78B503738907CE36",
    ["baeluxe"] = "0x83B2F7D66155D398",
    ["bailey"] = "0x34E708A23009DDB6",
    ["bailey_moore"] = "0xDA23469A7CD6714B",
    ["bar_aviator1"] = "0xDCD799A2274214C5",
    ["bar_aviator2"] = "0x5C2B66C1BC284E40",
    ["bar_aviator4"] = "0xCDE8DE02C10F3125",
    ["bar_dancer"] = "0x7591E3692BC9A4F6",
    ["beau_carson"] = "0x4CBCEFED00B8E852",
    ["beefslap"] = "0xA1049361F5E5884C",
    ["beelzebub"] = "0x9CBA6E69C5500518",
    ["benedict_halifax"] = "0xEA6FAF33F6C82D0C",
    ["benicio_banda"] = "0x9A81FC5197334865",
    ["bert"] = "0x2B7C732FAAC1D224",
    ["bianca_celestino"] = "0xE80FCCC0D913FF5F",
    ["big_mike"] = "0x0FEB4E18559AAB0E",
    ["billy"] = "0xD6883F2119D3CF93",
    ["bj"] = "0xE6CBA91C740FAA34",
    ["bledar"] = "0x40BE76D2B3922BDB",
    ["bones"] = "0x80A5A1F395CFDB51",
    ["boobie"] = "0x1AC332332A7E7C3F",
    ["boobie_driver"] = "0xF7BA14742E80440A",
    ["bret_vogel"] = "0xDA412F9F920173BC",
    ["brian"] = "0xB6912A80ED6C91A8",
    ["brian_bradley"] = "0x9E6EA7CB5629A1D7",
    ["briana"] = "0x6A5A1E6A82D9B48C",
    ["buck_wilder"] = "0x665AA07977360262",
    ["bud"] = "0xA742D56542B22AEA",
    ["buddy_krever"] = "0xB2883D6FED9568B5",
    ["burim"] = "0x1F43AFCF42AF58B2",
    ["bush"] = "0x93953B7A07999C07",
    ["cal"] = "0x78B26FDE46360CD8",
    ["cal_brother_in_law"] = "0x9C18AC3738B41760",
    ["cal_sister"] = "0x6D38AC5FA336CDDA",
    ["cameron"] = "0x9848B1FDD0FE7391",
    ["camila_fuentes"] = "0xEBC26226A6AC6C9E",
    ["carter_abbott"] = "0xC1719ACF71254022",
    ["cass"] = "0x326C6B5FFBC242A2",
    ["castro"] = "0xAE4ACCBF83946854",
    ["catfish"] = "0x81D06B37B96821F6",
    ["cecilia_richardson"] = "0x2FE64DEA52DC13EB",
    ["cellerica_cassie"] = "0x5E8E3F07B8965F5A",
    ["cellerica_jenna"] = "0x7F842B0070D1575E",
    ["cellerica_lauren"] = "0x1A27D83833E23B98",
    ["cellerica_megan"] = "0x852E7064E03C2D7F",
    ["cellerica_natalie"] = "0xD0BD2689FB60CC6E",
    ["cerise"] = "0x7D475B7131A025B2",
    ["cesar_navarro"] = "0xE5871D63E02803C6",
    ["chart_bachelor"] = "0x01FF96CDDAA6B347",
    ["chart_bestman"] = "0x92279AD0CDCF18F0",
    ["chart_friend"] = "0xC943394E40491572",
    ["chester"] = "0x0273B6861BEE4F7B",
    ["chester_fuller"] = "0x979140B54D3C357B",
    ["chuck"] = "0xBE3DFBE5E49A3B8D",
    ["club_vip_guest"] = "0x4754418711B410C1",
    ["construction_boss"] = "0x2BEBCC7A03E6177A",
    ["cordite_brown"] = "0x11321B7796DED18D",
    ["courtney"] = "0x300908822906A50C",
    ["courtney_maypole"] = "0xE4E6C1229DE1FF1F",
    ["cryptonut"] = "0x0C11C6FBA9C2772E",
    ["cullen"] = "0xC2102A73EA3491B8",
    ["danny"] = "0x7FC4F554EAF56172",
    ["dante_fresh"] = "0xFF4643A0DDD8FA46",
    ["dardan"] = "0xF86525C8B70A3672",
    ["darianna"] = "0xDB5B5948A15DECEA",
    ["dave"] = "0xDA51D9D76A9C8CB1",
    ["dealergoon_joe"] = "0x16EF8D8FBB7F364E",
    ["dealergoon_milton"] = "0x9F1EA99D70037EDB",
    ["debora"] = "0xE0DC02F70672B1B0",
    ["delights_bartender"] = "0x1658EFE04FFBAD08",
    ["delights_bouncer"] = "0x96D92D9F2D39D637",
    ["delights_dj"] = "0x4A7DC1C221686FA7",
    ["diego_lamora"] = "0x1210D94BBFEF7B56",
    ["dirtycop_01"] = "0xDFD6736EAE43BE37",
    ["dirtycop_02"] = "0x1BEA588ACACF75AD",
    ["dj_pretzel"] = "0x23A7832683914DDC",
    ["dj_sj_manager"] = "0xA35FA194C4F0EB23",
    ["dj_tipdollaz"] = "0xBB8132D80F85861B",
    ["dodo_steve"] = "0x2B0C04BE04A78598",
    ["donatello_assistant"] = "0x1EA232F940B6CA08",
    ["donatello_lambrini"] = "0x9FC8A0398122A316",
    ["donnie"] = "0x83F67AB793458094",
    ["dook"] = "0xC2BDC94330BA6E27",
    ["dorean"] = "0x3294430CA07D09DF",
    ["douche"] = "0xAEC5DB22DADB208D",
    ["doug"] = "0xE9DE170957DE53D4",
    ["dr_bill"] = "0x89A8C70FDD1586B4",
    ["dr_merle"] = "0xED445A06288453DE",
    ["dr_ray_dangelo"] = "0x8D3C013202AE605D",
    ["drequan"] = "0x7BECE0542858499B",
    ["dumpster"] = "0x0F5D064738F8C03E",
    ["dunk"] = "0x9778D5251724F0BC",
    ["dwnply"] = "0xD2BE373AECA72031",
    ["dylan_mac"] = "0x07F303F56853E280",
    ["ej_billysgang"] = "0xD3263019B60A28D1",
    ["elonzo"] = "0x4FE4325A8E0EE0A4",
    ["emelda"] = "0x76EA8FAE9274D7CB",
    ["emilio_rayos"] = "0xD1BDD587D901B9C0",
    ["enrique_romero"] = "0x56788E205EFA6C5B",
    ["erin_henshaw"] = "0x84484AADB4CD7370",
    ["erjon"] = "0x8D5DAF70F32CAC46",
    ["ernesto"] = "0xA7832C67CBFB22DE",
    ["evelyn_andrews"] = "0x0F449C920C32C876",
    ["fabi"] = "0x8D6042705E8ADD98",
    ["fabien_larouche"] = "0x8AF7967D74B6EC24",
    ["facetat"] = "0x3A0C8CAA6D5F5243",
    ["farmer_ronny"] = "0xC0E7588F4EBEC5F4",
    ["farmer_wendy"] = "0x43192BCCFBD93D93",
    ["felipe"] = "0xB530F1D8BEA1BB96",
    ["felixtheten"] = "0x21E1B093672CB59C",
    ["fire_marshal"] = "0xBB49149E2D33CDE9",
    ["firewitch"] = "0xA1E0CA1796094E61",
    ["florencio"] = "0x74DC65CFC258BE43",
    ["floyd_martin"] = "0x0FD35875F1E1407E",
    ["francisco_delgado"] = "0xA09A5736ADFBF1CC",
    ["frank"] = "0xE4C1BF3F1BC25AB6",
    ["frankie_delight"] = "0x0A6895FE9887E668",
    ["freddie"] = "0x3C19DC56336CA738",
    ["gabriel"] = "0x078CC8019E6F59CC",
    ["gil_reynolds"] = "0xFA11175EA847539D",
    ["giorgio_gallo"] = "0xFC9A08357559795F",
    ["gustavo_herrera"] = "0x89A812A4B73AF802",
    ["hammerlady"] = "0x709EA845FC7B481C",
    ["hank"] = "0x9011E026190E714D",
    ["hector_bookie"] = "0x7993F6D07473025A",
    ["herbert_watson"] = "0xC5D1FA60FF5A277F",
    ["hitman"] = "0x1360AE277E105942",
    ["hollow_earther"] = "0x17660B207FCE35BA",
    ["homeowner"] = "0x5EBD679A8F559A8B",
    ["hotel_bartender"] = "0xEE5DD294D2928521",
    ["hotel_playboy"] = "0x741252EF75311613",
    ["hotel_widow"] = "0xD8731427EBEAE732",
    ["hotelwoman"] = "0xCA39E7145C2EC584",
    ["iris"] = "0x2B08683B167608FB",
    ["isabella"] = "0x5759723834DB9660",
    ["jacki"] = "0x40E0E49A387FCABB",
    ["jackson_strap"] = "0x2E4F667A9D1B7DFA",
    ["jada_watts"] = "0xFFC7A298FA5E0088",
    ["jalen_wang"] = "0xFCF77EDD716046EB",
    ["janet"] = "0x13D35083C674335A",
    ["janice"] = "0x925D0FE954ABF111",
    ["jasir"] = "0xC8AD120985B78ED9",
    ["jaylah"] = "0x4B7141805EFB05E7",
    ["jeff"] = "0x8D8EAD865B4F77AD",
    ["jeremy"] = "0x3540F0744E04D1E1",
    ["jerry_turner"] = "0x1B40CBE9B70A631B",
    ["jess"] = "0x522007F2E2D2E61D",
    ["jimmy_de_santa"] = "0x3C8873A0ACCDAB46",
    ["jimmy_speargunguy"] = "0x35876C80FDFD1D3B",
    ["joe_lannuzzi"] = "0x90C2E5675897EE6A",
    ["joey"] = "0xCEB6A4F38C4B2053",
    ["jordan"] = "0x3476B4C63CCBBCFD",
    ["jose_bermudez"] = "0x6A562FC9F3674628",
    ["judd_beavan"] = "0xF137511DFD7B98EB",
    ["justin_tipman"] = "0x34171362B670A572",
    ["kai"] = "0xD52B14AB471F5EB6",
    ["kamal"] = "0x7FCE5ACD0EA927B3",
    ["karim"] = "0xF04E30C86AED4EDB",
    ["kat"] = "0xC109B0FCFA934AE2",
    ["kd"] = "0x73DAF6954737F08F",
    ["kenny_brewster"] = "0x96D3EA1D9B866484",
    ["kent_andrews"] = "0xB42A05C22F1BC892",
    ["kent_paul"] = "0x7836E06DB44B1C9A",
    ["kenton_rees"] = "0xA27C3730945B0C1C",
    ["kevin_kueh"] = "0xC9AAE11315F59002",
    ["kordell_grant"] = "0x0E60896E7DE02D39",
    ["kyle"] = "0xF096E6B4AAD30EC3",
    ["lance_the_dancer"] = "0x97EB860B08D7BFB4",
    ["lavaughn"] = "0x5D695AD7FA3BD255",
    ["levi"] = "0xA7424D94DA17BA53",
    ["lexy_campbell"] = "0xEF81C48F4BD40ADD",
    ["linda"] = "0xDA3D607F0CD55424",
    ["liquid_wilson"] = "0xEFCFD42B948E15C3",
    ["little_sal"] = "0x78B204605BA13D15",
    ["liz_jackson"] = "0x4CB45E275795D02A",
    ["lorena_caminos"] = "0xFA190CF18324A6F2",
    ["lori"] = "0x02DF496E0482EB58",
    ["lucia_dad"] = "0x62C9FB89039F1429",
    ["lucky_the_dancer"] = "0x67BDB9CC6A2F38BD",
    ["luis"] = "0x014AEF1483635512",
    ["maleek_rivers"] = "0x1624E1A96E07BB8E",
    ["mam_matthews"] = "0xD7138B58D997BDB9",
    ["mandy"] = "0x95460BFDB3907738",
    ["mangrove_hunter"] = "0xCC12CB6F1BF64EE7",
    ["manny_muscles"] = "0xF1E441649D940C24",
    ["manuel"] = "0x6FBCD3781C5FD4D0",
    ["marcel"] = "0x9E284887CDD94A13",
    ["marco"] = "0x0A231E3CF60FEC44",
    ["mario_the_dancer"] = "0x319748DE90CE237C",
    ["marissa_tercio"] = "0x74501E287A8C33DA",
    ["marta_ruiz"] = "0x55D97BB83A6A9710",
    ["marv_carpenter"] = "0x514AC8CD0E5A255B",
    ["maryam_ansari"] = "0x16B8C33402F3DDC5",
    ["mattia"] = "0xE344F3E3EDE0DC42",
    ["mendez"] = "0x05E34E142A69AB81",
    ["merman"] = "0x3F6F7EC69874889A",
    ["mia"] = "0xAC322D97811B1901",
    ["mike_jimenez"] = "0x22EC86050BBF5E5D",
    ["missy"] = "0xED6158D43A843656",
    ["mommy"] = "0x3E7B2BD347F8EBC5",
    ["monalisa"] = "0x79E5A5477516F1E9",
    ["moses_watkins"] = "0x76C91BA0F5379A32",
    ["nancy_buchanan"] = "0x833A37C28AF1C140",
    ["nate_bozer"] = "0x51BB15FE764813B4",
    ["nicole"] = "0x2D01873C887F0976",
    ["noah"] = "0xDC81117A423193D2",
    ["nolan_crockett"] = "0x08E0A12EAD79FF7F",
    ["omar_dawoud"] = "0x81379303F4ECADD1",
    ["out_of_towner"] = "0x312801A48B34C518",
    ["papa_audacity"] = "0x8F452476FE52D30E",
    ["parole_officer"] = "0xCE2C08B13D84309F",
    ["party_exassist"] = "0x6E4EEF2F33F41EEB",
    ["percy"] = "0x643CBE8ADDDC9C02",
    ["pete_galecki"] = "0xB39A608110A56C9D",
    ["petra"] = "0x068490B0DFF2CD9C",
    ["phil_cassidy"] = "0xEB357E38621B8C2E",
    ["phil_jr"] = "0x862A1F6FA33996DF",
    ["pilot_pete"] = "0xB1F37F6DA0F3B21D",
    ["pisswasser_nein"] = "0x932F1943F1AF2247",
    ["pooch"] = "0xDC05A04BC981F1F5",
    ["pool_shark"] = "0x229FC8CADF672D36",
    ["president_russo"] = "0xEAC9AC776ADC479A",
    ["pricilla_pace"] = "0x60C2ED33168CA0AB",
    ["raina_koleva"] = "0x95FDE9269319160E",
    ["randy_kozlov"] = "0x021677E295606662",
    ["raul"] = "0x0520920FDF951443",
    ["raymond"] = "0x802A4242F58999E5",
    ["rhonda"] = "0x8E62D2355B0825DD",
    ["ricky_billysgang"] = "0xCCFFC6CA24EC3DE3",
    ["ricky_miller"] = "0x416789C687BFC390",
    ["rita"] = "0x86A6F8559532C11B",
    ["rob_car_salesman"] = "0xF21B7DB3C98F9A00",
    ["rocky_chavez"] = "0x8C3490CCB950FAAF",
    ["roman_olson"] = "0x5C5D85649D68D72E",
    ["roscoe"] = "0xFC8B0D7F53E843CD",
    ["rosebud"] = "0x0C84ABA1DA98953E",
    ["rosella_gallo"] = "0x8845AC59A56697FA",
    ["roxy"] = "0x607D06DA3E308A2C",
    ["royce"] = "0x0067870D24445E05",
    ["runthagauntlet"] = "0x584EAEA2D799D824",
    ["sam_billysgang"] = "0x5D040BC4A4CFCE56",
    ["sam_the_bookie"] = "0x6B9599B1BFD25C45",
    ["sandy"] = "0x3746F6D0A9F151E2",
    ["santiago_lamora"] = "0x426320035851F59A",
    ["santino"] = "0x8F229052DC6956C0",
    ["savon"] = "0x7EAC36DEBE2A9A58",
    ["scarlet_sun"] = "0x30F602CD4A502DB8",
    ["selina"] = "0x138D0FAD85DE3DE1",
    ["shane"] = "0xF80F6F17B225274A",
    ["shanese"] = "0xE4D48E328CA57B92",
    ["shirley_baker"] = "0xF46EB42F183DD48B",
    ["skinny"] = "0x62318D82E9889B89",
    ["sparky"] = "0xCCC9F72EB8F17FBE",
    ["statewide_attorney"] = "0x9D23A0D3048B6BDE",
    ["stefanie"] = "0x8B25FB11BCA90835",
    ["swamp_witch"] = "0x5CD55589D7427C79",
    ["sweat_juicy"] = "0x866AF8FDD10EB866",
    ["tal_bu"] = "0x4C705A0AB29A91FF",
    ["tal_dj_bd"] = "0x5780ABBEB2542BD8",
    ["tal_dj_sj"] = "0x6C0884DAF00C83F0",
    ["tal_kb"] = "0x4B5B3483DC519808",
    ["tal_sk"] = "0xB946CB1AE368E75F",
    ["tal_sr"] = "0xB4F612524ED9E2FB",
    ["terro"] = "0x4568010501D960A9",
    ["the_destroyer"] = "0x313134F362F52AFE",
    ["the_hitman"] = "0x47552309E06E00EB",
    ["the_president"] = "0x8A44009E1F112BE0",
    ["theimmigrator"] = "0x68EB4CBE3033B00F",
    ["theo"] = "0x693D0F612E97A026",
    ["thiago"] = "0xF912FE88A463C443",
    ["todd_bancroft"] = "0x44B2F41FDDB4734B",
    ["tub_drummer"] = "0x5D4CC92CFF530693",
    ["tyler"] = "0xE10558767EC539C2",
    ["tyrone_havenall"] = "0x5CFAFD8AF4307F63",
    ["tyrone_russo"] = "0x62052CE2A2E08B1C",
    ["valentina"] = "0x93C2CF3838498DD7",
    ["vanessa"] = "0xA1CB1F3B634536DA",
    ["vicki"] = "0x63073D1EE4A0783A",
    ["vinny_capsik"] = "0xD3993191EAB01790",
    ["viper"] = "0x18CFE8DEEB846F47",
    ["vypertec"] = "0xA3747638CB2DB98B",
    ["wade_howard"] = "0xFE7A811A27EA69A5",
    ["watchdealer"] = "0xE06F4C6C886BAA9C",
    ["wax"] = "0x91C022B6A00AAF95",
    ["wesley_simmons"] = "0xA4C56BEC88263A0F",
    ["wyman"] = "0x76596606902DA9B0",
    ["y_valet_svr"] = "0x45786D24EDAB10D3",
    ["yago_jimenez"] = "0x62F4988DC9E3215F",
    ["yasmani_cabrera"] = "0x473B27CB891444AC",
    ["yolanda"] = "0x10998CCAD8ECAA4C",
    ["yvonne"] = "0xC4EA666D0ED24750",
    ["zach"] = "0x045AC109D9567A91",
    ["zaria_luckett"] = "0x8382622E13384057",
    ["zeek"] = "0xE83F85303D56C1D2",
}
-- END MODELS

-- Jason's tab first, then Lucia's. `key` is the name the mod reads in the menu's file.
local JASON = { key = "jason", tab = "Jason", self_id = "jason", self_name = "Jason", kind = "m",
    popular = { "brian", "raul", "cal", "boobie", "donnie" } }
local LUCIA = { key = "partner", tab = "Lucia", self_id = "lucia", self_name = "Lucia", kind = "f",
    popular = { "mandy", "vicki", "mia", "valentina", "andrea", "nicole", "petra", "kat", "roxy", "baeluxe", "selina" } }
local LEADS: { any } = { JASON, LUCIA }

-- Played as Jason only while Lucia is someone else too (Jason's place is her partner).
local NOT_WITH_LUCIA: { [string]: boolean } = { lucia_dad = true }

local BY_ID: { [string]: any } = {}
for _, c in ipairs(CHARACTERS) do
    BY_ID[c.id] = c
end

-- Favourites (2026-12-18): any character, marked with Y (F on the keyboard) on its row;
-- shown in "Favorites" at the top of the tab whose kind they are. No favourite: no section.
local favorites: { string } = {}
do
    local v = vise.storage.get("favorites")
    if type(v) == "string" then
        for id in string.gmatch(v, "[^,]+") do
            if BY_ID[id] ~= nil then
                table.insert(favorites, id)
            end
        end
    end
end
local function toggle_favorite(id: string): boolean
    local at = table.find(favorites, id)
    if at ~= nil then
        table.remove(favorites, at)
    else
        table.insert(favorites, id)
    end
    vise.storage.set("favorites", table.concat(favorites, ","))
    return at == nil
end

-- Jason's tab offers men only and Lucia's women only (2026-12-18).
local function sex_of(c: any): string
    return if c.kind == "f" then "f" else "m"
end

local function count(key: string): number
    local v = vise.storage.get(key)
    return if type(v) == "number" then v else 0
end

-- What the mod says in its page of memory (tile.rs): "MNDY"; at +12, 1 once a picture can be given back
-- without closing the game; at +16 its switches (4: said, then a bit for each); at +32 and +64 who is chosen
-- for Lucia and for Jason, at +96 the count (`seq`) that is from, at +100 1 once it is said; at +128 and +160 who
-- each of them is in this session.
local mod_said: any = { safe = false, who = {}, seq = 0 }
function mod_said.read(): any
    local ok, b = pcall((vise :: any).memory.read, 0x4D524C000000, 192)
    if not ok or b == nil or buffer.readu32(b, 0) ~= 0x59444E4D then
        return nil
    end
    return b
end
-- The game stops at some pictures of VISE's when they are given back, until the mod takes that stop off.
-- Without its word (no mod, or another build of the game) no portrait is loaded, and none is given back.
function mod_said.can_free(): boolean
    if not mod_said.safe then
        local b = mod_said.read()
        mod_said.safe = b ~= nil and buffer.readu32(b, 12) == 1
    end
    return mod_said.safe
end
-- Who the mod has for each lead, read each time the menu opens. It holds when the menu never chose (its own
-- storage is new and the settings file is not, as after Mandy's ReLove), or when the mod has taken the last
-- choice (so the file was changed since by hand, if it differs).
function mod_said.look()
    mod_said.who = {}
    local b = mod_said.read()
    if b == nil or buffer.readu32(b, 100) ~= 1 then
        return
    end
    mod_said.seq = buffer.readu32(b, 96)
    for i, lead in ipairs({ LUCIA, JASON }) do
        local id = string.match(buffer.readstring(b, 32 * i, 32), "^[%w_]+")
        if id ~= nil and (id == lead.self_id or BY_ID[id] ~= nil)
            and (vise.storage.get(lead.key) == nil or mod_said.seq == count("seq")) then
            mod_said.who[lead] = id
        end
    end
end

-- The id chosen for a lead: the lead's own when nothing (or no longer offered) is chosen.
local function chosen(lead: any): string
    if mod_said.who[lead] ~= nil then
        return mod_said.who[lead]
    end
    local v = vise.storage.get(lead.key)
    if type(v) == "string" and (v == lead.self_id or BY_ID[v] ~= nil) then
        return v
    end
    return lead.self_id
end

local function name_of(lead: any, id: string): string
    local c = BY_ID[id]
    return if id == lead.self_id or c == nil then lead.self_name else c.name
end

local function picture(id: string): string?
    return if PICTURES[id] ~= nil then "recast_" .. id else nil
end

-- The right side of a character's row. Shared by all of the same sort (the kit takes the row's
-- name for the title), so that 308 rows cost 308 small tables and no text each.
local DETAILS: { [any]: { [string]: any } } = { [JASON] = {}, [LUCIA] = {} }
local function detail_of(lead: any, c: any): any
    local same = c.kind == lead.kind
    local sort = if same then "s" else "o"
    local d = DETAILS[lead][sort]
    if d == nil then
        -- As the mod does it: the lead's clothes are made for the lead's body, so only one of the
        -- lead's kind wears them; anyone else keeps their own.
        local text = if same
            then "Wears " .. lead.self_name .. "'s clothes in each scene."
            else "Keeps their own clothes."
        text ..= " Name, phone picture and map letter change too."
        d = { body = text .. " Save your game and load it again to see a change." }
        DETAILS[lead][sort] = d
    end
    return d
end

local page: any = nil
local lists: { [any]: any } = {}
local filters: { [any]: string } = { [JASON] = "", [LUCIA] = "" }
local when_opened: { [any]: string } = {}
-- Each tab's long list is made a few rows a frame (VISE stops a script that works too long at
-- once): { lead, q, now, at, out } while it is being made.
local making: { [any]: any } = {}
local everyone: { [any]: { any } } = { [JASON] = {}, [LUCIA] = {} }
local done_q: { [any]: string? } = {}
local STEP = 40

local pick: (any, string) -> boolean
local reset_texts: () -> ()

local function chose(_screen: any, row: any)
    pick(row.lead, row.cid)
end

-- A character's row, made as the kit keeps its rows (no copy of it is made).
local function character_row(lead: any, c: any, where: string, now: string): any
    return { kind = "action", label = c.name, on_select = chose, lead = lead, cid = c.id,
        id = lead.key .. ":" .. where .. ":" .. c.id, badge = if now == c.id then "Now" else nil, detail = detail_of(lead, c) }
end

-- The rows over the long list: who is chosen with "Default" on its right, the search, and the
-- most asked-for ones (or the way back from a search).
local search_board: any = nil -- the open keyboard of the search
local function top_rows(lead: any, now: string): { any }
    local default = now == lead.self_id
    local name = name_of(lead, now)
    local d: { [string]: any } = {
        title = name,
        body = (if default
            then "You play as " .. lead.self_name .. ", as the game has " .. (if lead == JASON then "him" else "her") .. "."
            else "You play as " .. name .. " in " .. lead.self_name .. "'s place. Press {A} to go back to Default (" .. lead.self_name .. ").")
            .. " A change shows once you save your game and load it again.",
    }
    local pic = picture(now)
    if pic ~= nil then
        d.box = { image = pic, text = name }
    end
    local q = filters[lead]
    local rows: { any } = {
        { kind = "action", label = name, id = lead.key .. ":now", pic = now, badge = "Default", detail = d, on_select = function()
            if chosen(lead) == lead.self_id then
                UI.notify(lead.tab .. " is already Default.")
            else
                pick(lead, lead.self_id)
            end
        end },
        { kind = "action", label = "Search", id = lead.key .. ":search", badge = if q ~= "" then "\"" .. q .. "\"" else nil,
            detail = { body = "Type a name, or a part of it: the list below keeps only the names that hold it. Done with nothing typed shows everyone again." },
            on_select = function()
                search_board = UI.keyboard({
                    title = "Search " .. lead.tab,
                    value = filters[lead],
                    max = 24,
                    on_done = function(text: string)
                        filters[lead] = (string.gsub(text or "", "^%s*(.-)%s*$", "%1"))
                    end,
                })
                search_board:open()
            end },
    }
    if q ~= "" then
        table.insert(rows, { kind = "action", label = "Clear Search", id = lead.key .. ":clear",
            detail = { body = "Shows everyone again." }, on_select = function()
                filters[lead] = ""
            end })
    else
        -- count: the number the menu's look shows on the group's right
        local head: { [string]: any } = { kind = "header", label = "Favorites" }
        local fav: { any } = {}
        for _, id in ipairs(favorites) do
            local c = BY_ID[id]
            if c ~= nil and sex_of(c) == lead.kind then
                table.insert(fav, character_row(lead, c, "favorite", now))
            end
        end
        if #fav > 0 then
            head.count = tostring(#fav)
            table.insert(rows, head)
            for _, r in ipairs(fav) do
                table.insert(rows, r)
            end
        end
    end
    return rows
end

-- Puts a tab's rows in its list, the highlight kept on the same row where it can be.
local function show(lead: any)
    local list = lists[lead]
    if list == nil then
        return
    end
    local now = chosen(lead)
    local rows = top_rows(lead, now)
    local m = making[lead]
    local found = everyone[lead]
    if m ~= nil then
        table.insert(rows, { kind = "header", label = "Characters", count = "Loading" })
    else
        table.insert(rows, { kind = "header", label = if filters[lead] == "" then "Characters" else "Results",
            count = tostring(#found) })
        if #found == 0 then
            table.insert(rows, { kind = "info", label = "No characters found", text = "Try another name." })
        end
        for _, r in ipairs(found) do
            r.badge = if r.cid == now then "Now" else nil
            table.insert(rows, r)
        end
    end
    local keep = list.rows[list.selected]
    local keep_id = keep and keep.id
    list.rows = rows
    list.selected = 1
    if keep_id ~= nil then
        for i, r in ipairs(rows) do
            if r.id == keep_id then
                list.selected = i
                break
            end
        end
    end
    list:_fix_selection(1)
end

-- Starts making a tab's long list again (when its search changes).
local function remake(lead: any)
    making[lead] = { q = string.lower(filters[lead]), now = chosen(lead), at = 1, out = {} }
    done_q[lead] = filters[lead]
    show(lead)
end

-- A few rows a frame, for each tab whose list is being made.
local function make_some()
    for _, lead in ipairs(LEADS) do
        if done_q[lead] ~= filters[lead] then
            remake(lead)
        end
        local m = making[lead]
        if m ~= nil then
            local last = math.min(m.at + STEP - 1, #CHARACTERS)
            for i = m.at, last do
                local c = CHARACTERS[i]
                if sex_of(c) ~= lead.kind then
                    -- Jason: men only; Lucia: women only
                elseif m.q == "" or string.find(string.lower(c.name), m.q, 1, true) or string.find(c.id, m.q, 1, true) then
                    table.insert(m.out, character_row(lead, c, "all", m.now))
                end
            end
            m.at = last + 1
            if m.at > #CHARACTERS then
                everyone[lead] = m.out
                making[lead] = nil
                show(lead)
            end
        end
    end
end

-- Reset Hair, Reset Make-up and Reset Outfit (trial 10), on the Options tab: for the one who plays
-- in Lucia's place or the one in Jason's, chosen in an alert. Each press is one more in the menu's
-- own storage ("reset_lucia_hair", "reset_jason_outfit", ...); the mod reads it every second and
-- does each press once, for that lead only.
local RESETS: { [string]: any } = {
    hair = { title = "Reset Hair", what = "hair",
        body = "Puts back their own hairstyle, hair colour, brows and beard. A new one goes on as usual." },
    makeup = { title = "Reset Make-up", what = "make-up",
        body = "Puts back their own make-up. A new one goes on as usual." },
    outfit = { title = "Reset Outfit", what = "outfit",
        body = "Puts back their own outfit; hair and make-up stay. New clothes go on as usual." },
}
local RESET_KINDS = { "hair", "makeup", "outfit" }

-- Who a lead is in this session: a new choice waits for the next load, and a reset is for who is there now.
-- The one chosen while the mod does not say.
function mod_said.playing(lead: any): string
    local b = mod_said.read()
    if b ~= nil and buffer.readu32(b, 100) == 1 then
        local id = string.match(buffer.readstring(b, if lead == LUCIA then 128 else 160, 32), "^[%w_]+")
        if id ~= nil and (id == lead.self_id or BY_ID[id] ~= nil) then
            return id
        end
    end
    return chosen(lead)
end

-- The leads who play as someone else, Lucia first.
local function reset_leads(): { any }
    local out = {}
    for _, lead in ipairs({ LUCIA, JASON }) do
        if mod_said.playing(lead) ~= lead.self_id then
            table.insert(out, lead)
        end
    end
    return out
end

-- "Mandy (Lucia)": who plays in a lead's place.
local function in_place(lead: any): string
    return name_of(lead, mod_said.playing(lead)) .. " (" .. lead.tab .. ")"
end

-- Who a reset can be for now, under each reset's text on the right.
local function reset_who(): string
    local leads = reset_leads()
    if #leads == 0 then
        return "Nobody to reset: Lucia and Jason are on Default."
    elseif #leads == 1 then
        return "For " .. in_place(leads[1]) .. "."
    end
    return "For " .. in_place(leads[1]) .. " or " .. in_place(leads[2]) .. "."
end

reset_texts = function()
    local tab = if page ~= nil then page.tabs[3] else nil
    local list = if tab ~= nil then tab.list else nil
    if list == nil then
        return
    end
    local who = reset_who()
    for _, kind in ipairs(RESET_KINDS) do
        local r = list:get("reset_" .. kind)
        if r ~= nil then
            r.desc = RESETS[kind].body .. " " .. who
        end
    end
end

local function reset(kind: string)
    local R = RESETS[kind]
    local leads = reset_leads()
    if #leads == 0 then
        UI.notify("Nobody to reset: Lucia and Jason are on Default.")
        return
    end
    local options: { string } = {}
    for i, lead in ipairs(leads) do
        options[i] = in_place(lead)
    end
    local body = "Who gets their own " .. R.what .. " back?"
    if #leads == 1 then
        local other = if leads[1] == LUCIA then JASON else LUCIA
        body ..= " " .. other.tab .. " is on Default: there is nothing to reset there."
    end
    UI.choose(R.title, body, options, function(i: number?)
        local lead = if i ~= nil then leads[i] else nil
        if lead == nil then
            return
        end
        local key = "reset_" .. lead.self_id .. "_" .. kind
        vise.storage.set(key, count(key) + 1)
        UI.notify(R.title .. ": " .. in_place(lead) .. ". It shows in a moment.")
    end, { back = "Cancel" })
end

-- The switches (trial 11). A press keeps what it is turned to ("sw_names") and then one more in its count
-- ("sw_names_n"); the mod reads both every second and writes its settings file. `left`: frames in which
-- what was just pressed is shown, until the mod says the same.
local SWITCHES: { any } = {
    { key = "fitness", bit = 8, label = "Training Shows",
        desc = "On: Lucia's and Jason's exercise shows on whoever plays them. Off: their body stays as it is." },
    { key = "anim_own", bit = 16, label = "Own Animations",
        desc = "On: characters with animations of their own stand, walk and run with them. Off: they move as Lucia and Jason." },
    { key = "map_letter", bit = 2, label = "Map Letter",
        desc = "On: the map shows the letter of the character you play as in place of Lucia's L or Jason's J. Off: L and J stay." },
    { key = "names", bit = 1, label = "Swap Names",
        desc = "On: the game's texts use the name of the character you play as. Off: they say Lucia and Jason." },
}

local function turn(s: any)
    if s.on == nil then
        UI.notify("The mod is not running: nothing to switch.")
        return
    end
    s.on = not s.on
    s.left = 150
    vise.storage.set("sw_" .. s.key, s.on)
    -- The mod does it when the count changes, so it goes last.
    vise.storage.set("sw_" .. s.key .. "_n", count("sw_" .. s.key .. "_n") + 1)
end

-- "Uninstall" (1.1.1), a switch as those above for the mod itself, from the next load: off (32, the mod says so), the
-- same row turns it on again. What comes after the load is told by the mod (`mod_said.tell`).
local MOD: any = { key = "mod", bit = 32 }
function MOD.row(): (string, string)
    if MOD.on == false then
        return "Turn the Mod On Again", "Your characters take Lucia's and Jason's place again from the next load."
    end
    return "Uninstall", "Press this before you delete the mod: it gives Lucia and Jason their own body back."
end
function MOD.press()
    turn(MOD)
    if MOD.on ~= nil then
        UI.alert({
            title = if MOD.on then "Mod On" else "Uninstall",
            body = "Save your game, then load that save.",
            hints = { { "A", "OK" } },
        })
    end
end

-- What the player is told on the way (removal.rs), in the game's own hint box: how many were told, for how many
-- seconds, and the words. With the menu closed, and tried once a second until the game takes it.
mod_said.told, mod_said.wait, mod_said.hint = 0, 0, 0
function mod_said.tell(dt: number)
    local ok, b = pcall((vise :: any).memory.read, 0x4D524C000C00, 128)
    if not ok or b == nil then
        return
    end
    local now = buffer.readu32(b, 0)
    if now == mod_said.told then
        return
    end
    mod_said.wait -= dt
    if mod_said.wait > 0 then
        return
    end
    mod_said.wait = 1
    local native = (vise :: any).native
    if type(native) ~= "table" or not native.available() then
        return
    end
    local function text(words: string): buffer
        local t = buffer.create(#words + 1)
        buffer.writestring(t, 0, words)
        return t
    end
    if mod_said.hint ~= 0 then
        pcall(native.call, "HUD::_CLEAR_MESSAGE_REQUEST", "i32,i32->", 7, mod_said.hint)
        mod_said.hint = 0
    end
    local words = string.match(buffer.readstring(b, 8, 120), "^[^%z]*") or ""
    local shown, id = pcall(native.call, "VISE::_SHOW_HINT", "buf,buf,f32,u32,u32,u32,u32->i32", text("ReCast"), text(words),
        buffer.readu32(b, 4), 0, 0, 0, 0)
    if shown and type(id) == "number" and id ~= 0 then
        mod_said.hint = id
        mod_said.told = now
    end
end

-- Once a frame while Options is shown: each switch as the mod says it is (nothing if it does not say).
local function read_switches()
    local list = if page ~= nil and page.tab == 3 then page.tabs[3].list else nil
    if list == nil then
        return
    end
    local b = mod_said.read()
    local said = if b ~= nil then buffer.readu32(b, 16) else 0
    local function read(s: any)
        local on: boolean? = nil
        if bit32.btest(said, 4) then
            on = bit32.btest(said, s.bit) ~= (s == MOD)
        end
        if on == nil or on == s.on or (s.left or 0) <= 0 then
            s.on, s.left = on, 0
        else
            s.left -= 1
        end
    end
    read(MOD)
    local last = list:get("sw_" .. MOD.key)
    if last ~= nil then
        last.label, last.desc = MOD.row()
    end
    for _, s in ipairs(SWITCHES) do
        read(s)
        local r = list:get("sw_" .. s.key)
        if r ~= nil then
            r.state = if s.on == nil then nil elseif s.on then "On" else "Off"
        end
    end
end

local function switch_row(s: any): any
    return UI.action(s.label, function()
        turn(s)
    end, { id = "sw_" .. s.key, desc = s.desc })
end

pick = function(lead: any, id: string): boolean
    local other = if lead == JASON then LUCIA else JASON
    local c = BY_ID[id]
    if id ~= lead.self_id and c ~= nil and sex_of(c) ~= lead.kind then
        UI.notify(if lead == JASON then "Jason's place is for men only." else "Lucia's place is for women only.")
        return false
    end
    -- One character cannot take both places (the mod would keep it for Lucia only).
    if id ~= lead.self_id and chosen(other) == id then
        UI.notify(name_of(lead, id) .. " is already chosen for " .. other.tab .. ".")
        return false
    end
    -- Jason's place is Lucia's partner: her father plays it only while Lucia is someone else too
    -- (the mod keeps to this as well).
    local his = if lead == JASON then id else chosen(JASON)
    local hers = if lead == LUCIA then id else chosen(LUCIA)
    if NOT_WITH_LUCIA[his] and hers == LUCIA.self_id then
        UI.notify(if lead == JASON
            then name_of(JASON, id) .. " can be Jason only if Lucia is someone else. Choose for Lucia first."
            else "Jason is " .. name_of(JASON, his) .. ": choose someone else for Jason first.")
        return false
    end
    -- Both leads are kept: the mod takes the two together.
    vise.storage.set(other.key, chosen(other))
    vise.storage.set(lead.key, id)
    mod_said.who = {}
    -- The mod takes the choice when `seq` changes, so it goes last; never a count it has taken before.
    vise.storage.set("seq", math.max(count("seq"), mod_said.seq) + 1)
    show(lead)
    reset_texts()
    UI.notify(lead.tab .. ": " .. name_of(lead, id) .. ". Save your game and load it again.")
    return true
end

page = UI.page({
    title = "ReCast",
    on_open = function()
        mod_said.look()
        for _, lead in ipairs(LEADS) do
            when_opened[lead] = chosen(lead)
            show(lead)
        end
        reset_texts()
    end,
    -- Said once, when the menu is closed, and not at every pick.
    on_close = function()
        local changed = false
        for _, lead in ipairs(LEADS) do
            changed = changed or chosen(lead) ~= when_opened[lead]
        end
        if changed and MOD.on ~= false then
            UI.alert({
                title = "Save and Reload",
                body = "You will play as " .. name_of(JASON, chosen(JASON)) .. " and " .. name_of(LUCIA, chosen(LUCIA))
                    .. " after you save your game and load it again.",
                hints = { { "A", "OK" } },
            })
        end
    end,
    -- Each tab's rows are put in when the menu opens, a few at a time.
    tabs = {
        { name = JASON.tab, rows = {} },
        { name = LUCIA.tab, rows = {} },
        { name = "Options", rows = {
            UI.action("Reload Partner", function()
                vise.storage.set("redress", count("redress") + 1)
                UI.notify("Reloading partner.")
            end, { id = "redress", desc = "Puts on again the clothes your partner is wearing now, for when something does not look right." }),
            UI.action("Reset Hair", function()
                reset("hair")
            end, { id = "reset_hair", desc = RESETS.hair.body }),
            UI.action("Reset Make-up", function()
                reset("makeup")
            end, { id = "reset_makeup", desc = RESETS.makeup.body }),
            UI.action("Reset Outfit", function()
                reset("outfit")
            end, { id = "reset_outfit", desc = RESETS.outfit.body }),
            switch_row(SWITCHES[1]),
            switch_row(SWITCHES[2]),
            switch_row(SWITCHES[3]),
            switch_row(SWITCHES[4]),
            -- The model preview brought the game down on its first model (2026-12-17, trial 8): off,
            -- and not offered, until it is made another way.
            UI.info("Model Preview", "Off for now", { desc = "Showing the character's model brought the game down; it stays off until it is made another way." }),
            UI.action((MOD.row()), MOD.press, { id = "sw_" .. MOD.key, desc = select(2, MOD.row()) }),
        } },
    },
})
lists[JASON] = page.tabs[1].list
lists[LUCIA] = page.tabs[2].list

-- The kit finds the first row shown by walking down from where the view was, adding up the rows'
-- heights at each step: with a long list and the highlight far below the view (a jump from the
-- top to the bottom), that is tens of thousands of steps in one frame, and VISE stops the script.
-- The view is kept near the highlight here, so the kit's walk stays short.
local IN_VIEW = 12
local function keep_in_view()
    for _, lead in ipairs(LEADS) do
        local list = lists[lead]
        if list ~= nil then
            local first = list.first or 1
            if list.selected - first > IN_VIEW then
                list.first = list.selected - IN_VIEW
            elseif first > list.selected then
                list.first = list.selected
            end
        end
    end
end

-- The model preview ---------------------------------------------------------------------------------
-- The game has no pictures of these characters that the kit can draw, so the highlighted one is shown
-- as the game's own model: one ped, high over the player, frozen, seen by a script camera through a
-- window left open in the page's backdrop on the right, under the row's words.
-- Kept light: the ped is made only once the highlight has stayed on a row PREVIEW_WAIT seconds, and
-- only one model is ever asked for; leaving the row or the menu deletes the ped and lets the model go;
-- a model not in after PREVIEW_GIVE_UP seconds is left. A few native calls a frame at most.
-- Who is chosen now (or was when the menu opened) is not made: the mod dresses a ped of that model as
-- the lead it plays ("swap places", "body: theirs"), and would take ours for the story's.
-- A native call that fails turns the preview off until the game restarts, with a line in vise.log.
local PREVIEW_WAIT = 0.6
local PREVIEW_GIVE_UP = 3
local PREVIEW_HIGH = 350 -- metres over the player: open sky behind it, nobody near
local PREVIEW_FOV = 30 -- the camera's field of view, degrees (the game's is the height's)
local PREVIEW_TALL = 2.3 -- metres the window's height takes in (a ped is about 1.8)
local PREVIEW_MIDDLE = -0.1 -- the body's middle under the ped's position, metres
local CAM_HASH = vise.joaat("DEFAULT_SCRIPTED_CAMERA")
local Parts = UI.parts
local Look = UI.look

local pv: any = {
    broken = false, -- a native call failed: off until the game restarts
    clock = 0, -- seconds of ticks while the menu is open
    id = nil, -- the character it is for (the highlighted row's)
    since = 0, -- when the highlight came to it
    phase = "none", -- "wait", "load", "shown", "gone" (not to be had), "in_play"
    key = nil, -- the model asked for, until let go
    asked_at = 0,
    ped = nil, -- the ped's 16-byte handle
    cam = nil, -- the camera (made once a menu opening, destroyed when it closes)
    rendering = false, -- the game shows our camera
    shown = 0, -- ticks since the ped was made
    said = 0, -- lines written about models not had, at most a few
    told = false, -- the first model shown was written
}

local function preview_wanted(): boolean
    return false
end

local function preview_fail(what: string, err: any)
    if not pv.broken then
        pv.broken = true
        vise.log("recast: model preview off until the game restarts: " .. what .. " failed: " .. tostring(err))
    end
end

local function say_once(text: string)
    if pv.said < 5 then
        pv.said += 1
        vise.log("recast: model preview: " .. text)
    end
end

-- A native call; a failure turns the preview off.
local function call(name: string, sig: string, ...: any): (boolean, any, any, any)
    local ok, a, b, c = pcall(vise.native.call, name, sig, ...)
    if not ok then
        preview_fail(name, a)
    end
    return ok, a, b, c
end

-- The window in the page's backdrop: the detail's column, from under its words to over the hints.
local function window_rect(): (number, number, number, number)
    local G = Look.page
    local x = G.list_x + G.list_w + G.detail_gap
    local top, bottom = Look.u(470), Look.u(960)
    return x, top, Draw.width() - G.body_right - x, bottom - top
end

local function stop_camera()
    if pv.rendering then
        pv.rendering = false
        call("CAMERA::RENDER_SCRIPT_CAMS", "b,b,i32,b,b,i32->", false, false, 0, true, false, 0)
    end
end

local function drop_camera()
    stop_camera()
    if pv.cam ~= nil then
        local cam = pv.cam
        pv.cam = nil
        call("CAMERA::SET_CAM_ACTIVE", "i32,b->", cam, false)
        call("CAMERA::DESTROY_CAM", "i32,b->", cam, false)
    end
end

local function let_model_go()
    if pv.key ~= nil then
        local key = pv.key
        pv.key = nil
        call("STREAMING::SET_MODEL_AS_NO_LONGER_NEEDED", "u64->", key)
    end
end

-- The ped, the camera's view of it and the model: gone. The character it was for is kept.
local function drop_things()
    stop_camera()
    if pv.ped ~= nil then
        local ped = pv.ped
        pv.ped = nil
        -- DELETE_PED takes the handle's place (VISE hands the game a 16-byte aligned copy).
        local b = buffer.create(16)
        buffer.writestring(b, 0, ped)
        call("PED::DELETE_PED", "buf->", b)
        local ok, still = pcall(vise.native.call, "ENTITY::DOES_ENTITY_EXIST", "h->b", ped)
        if ok and still == true then
            pcall(vise.native.call, "ENTITY::SET_ENTITY_VISIBLE", "h,b->", ped, false)
            preview_fail("PED::DELETE_PED", "the ped is still there (hidden)")
        end
    end
    let_model_go()
    pv.shown = 0
end

local function preview_clear()
    drop_things()
    pv.id = nil
    pv.phase = "none"
end

-- The camera: d metres south of the ped, looking north, moved so that the ped stands in the window.
local function aim_camera(x: number, y: number, z: number): boolean
    local W, H = Draw.width(), Draw.height()
    local wx, wy, ww, wh = window_rect()
    local t = math.tan(math.rad(PREVIEW_FOV) / 2)
    local d = PREVIEW_TALL / (2 * t * wh / H)
    local across = (wx + ww / 2 - W / 2) / (W / 2) * d * t * W / H
    local up = (H / 2 - (wy + wh / 2)) / (H / 2) * d * t
    local cx, cy, cz = x - across, y - d, z + PREVIEW_MIDDLE - up
    if pv.cam == nil then
        local ok, cam = call("CAMERA::CREATE_CAMERA_WITH_PARAMS", "u32,v3,v3,f32,b,i32->i32", CAM_HASH,
            cx, cy, cz, 0.0, 0.0, 0.0, PREVIEW_FOV, true, 2)
        if not ok then
            return false
        end
        if type(cam) ~= "number" or cam == 0 then
            preview_fail("CAMERA::CREATE_CAMERA_WITH_PARAMS", "no camera made")
            return false
        end
        pv.cam = cam
    else
        call("CAMERA::SET_CAM_COORD", "i32,v3,b->", pv.cam, cx, cy, cz, false)
        call("CAMERA::SET_CAM_ROT", "i32,v3,i32,b->", pv.cam, 0.0, 0.0, 0.0, 2, false)
        call("CAMERA::SET_CAM_FOV", "i32,f32->", pv.cam, PREVIEW_FOV)
    end
    call("CAMERA::SET_CAM_ACTIVE", "i32,b->", pv.cam, true)
    if not pv.broken and not pv.rendering then
        pv.rendering = call("CAMERA::RENDER_SCRIPT_CAMS", "b,b,i32,b,b,i32->", true, false, 0, true, false, 0)
    end
    return not pv.broken
end

-- The ped, once its model is in: PREVIEW_HIGH metres over the player, facing the camera (south).
local function make_ped(): boolean
    -- Not while the game is changing who is played: its camera is busy then.
    local ok_sw, switching = pcall(vise.native.call, "STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS", "->b")
    if ok_sw and switching == true then
        say_once(tostring(pv.id) .. ": not made during a character switch")
        return false
    end
    local ok_me, me = call("PLAYER::PLAYER_PED_ID", "->h")
    if not ok_me or not vise.native.handle_valid(me) then
        return false
    end
    local ok_at, px, py, pz = call("ENTITY::GET_ENTITY_COORDS", "h,b->v3", me, true)
    if not ok_at or type(px) ~= "number" or type(py) ~= "number" or type(pz) ~= "number" then
        return false
    end
    local x, y, z = px, py, pz + PREVIEW_HIGH
    -- As VISE's own VISE::_CREATE_PED makes a ped with this native (vise_core.dll), which gives no handle.
    local ok, ped = call("PED::_CREATE_PED_OUTFIT", "u64,v3,f32,i32,i32,i32,i32,i32,i32,i32,i32,i32->h",
        pv.key, x, y, z, math.pi, 0, 0, 0, 0, 0, 1, 0, 0, 0)
    if not ok then
        return false
    end
    if not vise.native.handle_valid(ped) then
        say_once(tostring(pv.id) .. ": no ped made")
        return false
    end
    pv.ped = ped
    -- The ped keeps its own hold on the model.
    let_model_go()
    call("ENTITY::FREEZE_ENTITY_POSITION", "h,b->", ped, true)
    call("ENTITY::SET_ENTITY_COLLISION", "h,b,b->", ped, false, false)
    call("ENTITY::SET_ENTITY_INVINCIBLE", "h,b->", ped, true)
    call("PED::SET_PED_CAN_RAGDOLL", "h,b->", ped, false)
    call("PED::SET_BLOCKING_OF_NON_TEMPORARY_EVENTS", "h,b->", ped, true)
    -- Headings are in radians in this game: pi faces south.
    call("ENTITY::SET_ENTITY_HEADING", "h,f32->", ped, math.pi)
    if pv.broken then
        return false
    end
    return aim_camera(x, y, z)
end

local function in_play(id: string): boolean
    for _, lead in ipairs(LEADS) do
        if chosen(lead) == id or when_opened[lead] == id then
            return true
        end
    end
    return false
end

-- The id of the highlighted character's row on the shown tab, if it has a model.
local function highlighted(): string?
    local list = page:list()
    local r = if list ~= nil then list.rows[list.selected] else nil
    if r == nil or r.cid == nil or MODELS[r.cid] == nil then
        return nil
    end
    return r.cid
end

-- One step a tick, while the menu is open.
local function preview_tick(dt: number)
    pv.clock += dt
    local want = if pv.broken or not preview_wanted() then nil else highlighted()
    if want ~= pv.id then
        preview_clear()
        if want ~= nil then
            pv.id = want
            pv.since = pv.clock
            pv.phase = if in_play(want) then "in_play" else "wait"
        end
        return
    end
    if want == nil then
        return
    end
    if pv.phase ~= "in_play" and in_play(want) then
        -- Picked while shown.
        drop_things()
        pv.phase = "in_play"
    elseif pv.phase == "wait" then
        if pv.clock - pv.since >= PREVIEW_WAIT then
            pv.key = MODELS[want]
            pv.asked_at = pv.clock
            pv.phase = "load"
            call("STREAMING::REQUEST_MODEL", "u64->", pv.key)
        end
    elseif pv.phase == "load" then
        local ok, loaded = call("STREAMING::HAS_MODEL_LOADED", "u64->b", pv.key)
        if ok and loaded == true then
            if make_ped() then
                pv.phase = "shown"
                if not pv.told then
                    pv.told = true
                    vise.log("recast: model preview: first model shown (" .. want .. ")")
                end
            else
                drop_things()
                pv.phase = "gone"
            end
        elseif not ok or pv.clock - pv.asked_at > PREVIEW_GIVE_UP then
            if ok then
                say_once(want .. ": model not in after " .. PREVIEW_GIVE_UP .. " s, left")
            end
            drop_things()
            pv.phase = "gone"
        end
    elseif pv.phase == "shown" then
        pv.shown += 1
    end
end

-- The window is open once the ped has had two frames to be drawn in.
local function window_open(): boolean
    return pv.phase == "shown" and pv.rendering and pv.shown >= 2 and not pv.broken
end

local PREVIEW_WORDS: { [string]: string } = {
    wait = "Model: a moment...",
    load = "Model: loading...",
    gone = "No model to show.",
    in_play = "No model shown for who is chosen now.",
}

-- Portraits: one JPG a character (400 x 600, as big as the box shows at 1440p; the game makes no texture of a palette PNG), the game's own model by day, taken with the
-- capture tool of ours), in scripts/recast-retratos. Only the highlighted one is loaded, once
-- (Draw.picture keeps it); one with no file is left out quietly after the first try.
local portrait_failed = false
local PORTRAIT_DIR = "recast-retratos/"
local PORTRAIT_GAP = 40 -- under the detail text, in the kit's units
-- The game has few picture slots (about 15 for every script together; past them picture_load
-- says out_of_memory), so at most PORTRAIT_KEEP portraits are held: the oldest is given back
-- (picture_release) before another is loaded, and all of them when the script stops.
local PORTRAIT_KEEP = 3
local PORTRAIT_REST = 6 -- frames the highlight stays on a row before its portrait is loaded
local SESSION = tostring(math.random(100000, 999999)) -- names of a reloaded script do not clash
local held: { { id: string, pic: any, seen: number } } = {}
-- Given back only RELEASE_WAIT ticks after it was last drawn: the game may still be drawing a
-- picture a few frames after the script stops asking for it, and freeing it then crashed the game.
local RELEASE_WAIT = 90
local pending: { { id: string, pic: any, seen: number, ours: boolean? } } = {}
local tick_no = 0
local no_file: { [string]: boolean } = {}
local rest_id: string? = nil
local rest_frames = 0

local function free_now(h: any)
    if not mod_said.can_free() then
        return -- kept: giving it back could close the game
    end
    local g = (vise :: any).gameui
    if type(g) == "table" and type(g.picture_release) == "function" then
        pcall(g.picture_release, h.pic.key)
        vise.log("recast: portrait " .. tostring(h.id) .. " released")
    end
end

local function release_portrait(h: any)
    table.insert(pending, h) -- freed later by flush_releases
end

local function release_portraits()
    for _, h in ipairs(held) do
        release_portrait(h)
    end
    table.clear(held)
end

-- Once a tick: frees the pictures not drawn for this many ticks (0: all of them), the mod's own by `ours_wait`.
local function flush_releases(wait: number, ours_wait: number)
    local i = 1
    while i <= #pending do
        local h = pending[i]
        if tick_no - h.seen >= (if h.ours then ours_wait else wait) then
            free_now(h)
            table.remove(pending, i)
        else
            i += 1
        end
    end
end

local mem_wait = 0 -- frames before trying again after out_of_memory
-- While the game loads a save, every picture is given back first and none is loaded: a load with
-- portraits of the menu still in the game's picture store closed the game. The portraits in that very tick
-- (three loads without a crash so, 2026-12-18); the mod's own, which the map and not the menu draws,
-- LOADING_WAIT ticks later.
local LOADING_WAIT = 4
local game_loading = false
local LOAD_NATIVES = { "SCRIPT::_SAVEGAME_IS_LOAD_PENDING", "DLC::GET_IS_LOADING_SCREEN_ACTIVE" }
local load_failed: { [string]: boolean } = {}
local function save_loading(): boolean
    local n = (vise :: any).native
    if type(n) ~= "table" or not n.available() then
        return false
    end
    for _, name in ipairs(LOAD_NATIVES) do
        local ok, v = pcall(n.call, name, "->b")
        if ok and v == true then
            return true
        elseif not ok and not load_failed[name] then
            load_failed[name] = true
            vise.log("recast: " .. name .. " failed: " .. tostring(v))
        end
    end
    return false
end
-- The mod's own pictures in the game (ours.rs): the letters on the map in the forms the game has none of and the phone
-- photos of those it has no picture of. The mod says in its page of memory which it needs for who plays the two
-- leads now, eight at most and the letters first; each is loaded once, with the menu open or not, and stays till
-- another is asked for. As the portraits, they are given back when a save loads (and loaded again after it) and when
-- the script stops.
-- VISE has 16 places for the pictures of every script: the mod's and the menu's take PICTURES_MOST at most, also
-- those still to be freed, and the menu's leave room for the mod's. It has 64 since its 0.9.5, which is told by what else
-- came in it (save_reset): only then are those after the eighth loaded, the letters of both leads together and their faces.
local MANY = type((vise :: any).gameui) == "table" and type((vise :: any).gameui.save_reset) == "function"
local PICTURES_MOST = if MANY then 28 else 14
local ours: any = { change = -1, wanted = {}, order = {}, held = {}, failed = {}, wait = 0 }
-- The menu's picture of the buttons counts too (set below, with it).
function ours.menu_has(): number
    return 0
end
-- How many are in the game now, and with `coming`, those the mod still waits for too.
function ours.places(coming: boolean): number
    local n = #held + #pending + ours.menu_has()
    for _ in pairs(ours.held) do
        n += 1
    end
    for _, name in ipairs(ours.order) do
        if coming and ours.held[name] == nil and not ours.failed[name] then
            n += 1
        end
    end
    return n
end
function ours.read()
    local ok, b = pcall((vise :: any).memory.read, 0x4D524C001000, 3856)
    if not ok or b == nil then
        return
    end
    local change = buffer.readu32(b, 0)
    if change == ours.change then
        return
    end
    ours.change = change
    table.clear(ours.wanted)
    table.clear(ours.order)
    local function text(at: number, most: number): string
        return string.match(buffer.readstring(b, at, most), "^[^%z]*") or ""
    end
    for i = 1, math.min(buffer.readu32(b, 4), if MANY then 16 else 8) do
        local at = 16 + (i - 1) * 240
        local shown_for = {}
        for j = 1, math.min(buffer.readu32(b, at), 3) do
            -- As text: a number of a script does not hold 64 bits.
            local low, high = buffer.readu32(b, at + j * 8), buffer.readu32(b, at + j * 8 + 4)
            table.insert(shown_for, string.format("0x%08X%08X", high, low))
        end
        local name = text(at + 136, 104)
        -- Not a file: where the mod drew it in its page, and how wide it is.
        local drawn, side = buffer.readu32(b, at + 4), buffer.readu32(b, at + 32)
        ours.wanted[name] = { name = name, file = PORTRAIT_DIR .. text(at + 32, 104), drawn = drawn, side = side, shown_for = shown_for }
        table.insert(ours.order, name)
    end
end
-- One held: the game's own pictures are its own again, and it is given back later.
function ours.let_go(name: string)
    local h = ours.held[name]
    ours.held[name] = nil
    local g = (vise :: any).gameui
    for _, key in ipairs(h.shown_for) do
        -- VISE 0.4.0 has no way back and needs none: with the picture gone it leaves the game's.
        pcall(g.picture_bind, key, nil)
    end
    release_portrait({ id = name, pic = h.pic, seen = tick_no, ours = true })
end
function ours.all_go()
    local names = {}
    for name in pairs(ours.held) do
        table.insert(names, name)
    end
    for _, name in ipairs(names) do
        ours.let_go(name)
    end
end
-- Once a tick: at most one is loaded, and none while a save loads or one of the same name is still to be freed.
function ours.tick()
    local g = (vise :: any).gameui
    if game_loading or not mod_said.can_free() or type(g) ~= "table" or type(g.picture_load) ~= "function" then
        return
    end
    ours.read()
    for name in pairs(ours.held) do
        if ours.wanted[name] == nil then
            ours.let_go(name)
            return
        end
    end
    if ours.wait > 0 then
        ours.wait -= 1
        return
    end
    if ours.places(false) >= PICTURES_MOST then
        return -- until some are freed
    end
    for _, name in ipairs(ours.order) do
        local w = ours.wanted[name]
        if ours.held[name] == nil and not ours.failed[name] then
            for _, h in ipairs(pending) do
                if h.id == name then
                    return
                end
            end
            local ok, key, why
            if w.drawn == 0 then
                ok, key, why = pcall(g.picture_load, w.file, name)
            else
                -- 4096 at a time, the most a read gives.
                local size = w.side * w.side * 4
                local pixels = buffer.create(size)
                for part = 0, size - 1, 4096 do
                    ok, key = pcall((vise :: any).memory.read, 0x4D524C000000 + w.drawn + part, 4096)
                    if not ok or key == nil then
                        ok, key, why = true, false, "not read"
                        break
                    end
                    buffer.copy(pixels, part, key)
                end
                if key then
                    ok, key, why = pcall(g.picture_rgba, name, w.side, w.side, pixels)
                end
            end
            if ok and type(key) == "string" then
                ours.held[name] = { pic = { key = key, name = name }, shown_for = {} }
                for _, own in ipairs(w.shown_for) do
                    local bound, yes, reason = pcall(g.picture_bind, own, key)
                    if bound and yes then
                        table.insert(ours.held[name].shown_for, own)
                    else
                        vise.log("recast: " .. name .. " not shown for " .. own .. ": " .. tostring(if bound then reason else yes))
                    end
                end
                vise.log("recast: " .. name .. " loaded")
            else
                local reason = tostring(if ok then why else key)
                if reason == "out_of_memory" then
                    ours.wait = 60 -- no place free: other scripts have them; again in about two seconds
                else
                    ours.failed[name] = true
                end
                vise.log("recast: " .. name .. " not loaded: " .. reason)
            end
            return
        end
    end
end

-- The buttons, as the game shows them: all in one picture (recast-retratos/buttons.png, 512 x 256): the game's own icons
-- of the Xbox controller, the magnifier of its phone and, as this version of the game has none, keys drawn in the same
-- style. The kit has the game's icons only through game_atlas, which is off here; without the picture it draws its
-- own. Held as a portrait is: from when the menu opens till it shuts, a save loads or the script stops.
local art: any = {
    pic = nil, seen = 0, wait = 0, failed = false,
    unit = 56, -- how high a round button is in the picture
    at = {
        btn_a = { 2, 2, 56, 56 },
        btn_b = { 62, 2, 56, 56 },
        btn_x = { 122, 2, 56, 56 },
        btn_y = { 182, 2, 56, 56 },
        btn_dpad = { 242, 2, 57, 57 },
        btn_dpad_ud = { 303, 2, 56, 57 },
        btn_dpad_lr = { 363, 2, 57, 57 },
        btn_lb = { 424, 2, 56, 34 },
        btn_rb = { 2, 63, 56, 34 },
        btn_lt = { 62, 63, 54, 57 },
        btn_rt = { 120, 63, 54, 56 },
        btn_ls = { 178, 63, 56, 56 },
        btn_rs = { 238, 63, 56, 56 },
        btn_menu = { 298, 63, 56, 56 },
        btn_view = { 358, 63, 56, 56 },
        ["↑"] = { 418, 63, 56, 56 },
        ["↓"] = { 2, 124, 56, 56 },
        Q = { 62, 124, 56, 56 },
        E = { 122, 124, 56, 56 },
        F = { 182, 124, 56, 56 },
        Enter = { 242, 124, 112, 56 },
        Backspace = { 2, 185, 193, 56 },
        search = { 199, 185, 64, 64 },
    },
}
function art.let_go()
    if art.pic ~= nil then
        release_portrait({ id = "buttons", pic = art.pic, seen = art.seen })
        art.pic = nil
    end
end
-- Once a tick with the menu open, before it is drawn.
function art.tick()
    if art.pic ~= nil or art.failed or game_loading or not mod_said.can_free() then
        return
    end
    for i, h in ipairs(pending) do
        if h.id == "buttons" then -- not freed yet: taken back
            table.remove(pending, i)
            art.pic, art.seen = h.pic, tick_no
            return
        end
    end
    if art.wait > 0 then
        art.wait -= 1
        return
    end
    local g = (vise :: any).gameui
    if type(g) ~= "table" or type(g.picture_load) ~= "function" or ours.places(true) >= PICTURES_MOST then
        return
    end
    local name = "recast_buttons_" .. SESSION
    local ok, key, why = pcall(g.picture_load, PORTRAIT_DIR .. "buttons.png", name)
    if ok and type(key) == "string" then
        art.pic, art.seen = { key = key, name = name }, tick_no
        vise.log("recast: buttons loaded")
        return
    end
    local reason = tostring(if ok then why else key)
    if reason == "out_of_memory" then
        art.wait = 30 -- the slots are full: try again in about a second
    else
        art.failed = true
    end
    vise.log("recast: buttons not loaded: " .. reason)
end
-- How wide and high one is where a round button is `h` high (nil: not in the picture, or it is not loaded).
function art.size(name: string, h: number): (number?, number?)
    local r = art.at[name]
    if art.pic == nil or r == nil then
        return nil, nil
    end
    return r[3] * h / art.unit, r[4] * h / art.unit
end
function art.draw(name: string, x: number, y: number, w: number, h: number, c: { number }?)
    local r = art.at[name]
    art.seen = tick_no
    Draw.image(art.pic, x, y, w, h, c, { r[1] / 512, r[2] / 256, (r[1] + r[3]) / 512, (r[2] + r[4]) / 256 })
end
function ours.menu_has(): number
    return if art.pic ~= nil then 1 else 0
end
-- The kit's own screens (the keyboard of the search, the questions) ask for their buttons here too.
pcall(function()
    local kit_icon, kit_size = Draw.icon, Draw.button_size
    Draw.icon = function(name: string, x: number, y: number, w: number, h: number, c: any, part: any): boolean
        if part == nil and art.size(name, h) ~= nil then
            art.draw(name, x, y, w, h, c)
            return true
        end
        return kit_icon(name, x, y, w, h, c, part)
    end
    Draw.button_size = function(name: string, h: number): (number, number)
        local w, high = art.size(name, h)
        if w ~= nil and high ~= nil then
            return w, high
        end
        return kit_size(name, h)
    end
end)

local mem_logged = {}
local function portrait(id: string): any
    for i, h in ipairs(held) do
        if h.id == id then
            if i < #held then
                table.remove(held, i)
                table.insert(held, h)
            end
            h.seen = tick_no
            return h.pic
        end
    end
    for i, h in ipairs(pending) do
        if h.id == id then -- not freed yet: taken back
            table.remove(pending, i)
            while #held >= PORTRAIT_KEEP do
                release_portrait(table.remove(held, 1))
            end
            h.seen = tick_no
            table.insert(held, h)
            return h.pic
        end
    end
    if no_file[id] or rest_frames < PORTRAIT_REST or game_loading or not mod_said.can_free() then
        return nil
    end
    if mem_wait > 0 then
        mem_wait -= 1
        return nil
    end
    local g = (vise :: any).gameui
    if type(g) ~= "table" or type(g.picture_load) ~= "function" then
        return nil
    end
    while #held >= PORTRAIT_KEEP do
        release_portrait(table.remove(held, 1))
    end
    if ours.places(true) >= PICTURES_MOST then
        return nil -- until some are freed
    end
    local name = "recast_portrait_" .. id .. "_" .. SESSION
    local ok, key, why = pcall(g.picture_load, PORTRAIT_DIR .. id .. ".jpg", name)
    if not ok or type(key) ~= "string" then
        local reason = tostring(if ok then why else key)
        if reason == "out_of_memory" then
            mem_wait = 30 -- the slots are full (other scripts too): try again in about a second
            if mem_logged[id] then
                return nil
            end
            mem_logged[id] = true
        else
            no_file[id] = true -- no such file (or not a picture): tried once a session
        end
        vise.log("recast: portrait " .. id .. " not loaded: " .. reason)
        return nil
    end
    local pic = { key = key, name = name }
    table.insert(held, { id = id, pic = pic, seen = tick_no })
    return pic
end

local function portrait_of_row(): string?
    local list = page:list()
    local r = if list ~= nil then list.rows[list.selected] else nil
    if r == nil then
        return nil
    end
    local id = r.cid or r.pic
    if id == nil then
        return nil
    end
    return id
end

-- The rest count before a portrait is loaded: the highlight has to stay PORTRAIT_REST frames on one.
-- Called once a frame while a portrait is wanted (nil: none wanted now). Returns it once loaded.
local function rested_portrait(id: string?): any
    if id ~= rest_id then
        rest_id, rest_frames = id, 0
    else
        rest_frames += 1
    end
    if id == nil then
        return nil
    end
    return portrait(id)
end

-- The kit's look, if the menu's own ever fails: the portrait under the kit's detail words.
local function draw_kit_portrait()
    local pic = rested_portrait(portrait_of_row())
    if pic == nil then
        return
    end
    local x, y, _, h = window_rect()
    y += Look.u(PORTRAIT_GAP)
    h -= Look.u(PORTRAIT_GAP)
    local w = h * 2 / 3
    Draw.image(pic, x, y, w, h)
    Draw.frame(x, y, w, h, Look.u(1), Look.colors.tab_edge)
end

-- The menu's look ------------------------------------------------------------------------------------
-- The author's design (recast-demo): a dark purple page; the "//RECAST" bar with the tabs on top; on the
-- left who is played as, the search box and the groups of names; on the right the highlighted one
-- (name, portrait, what A does); the buttons along the foot. The kit still moves the highlight,
-- changes tab and reads the buttons: only the drawing is the menu's own. Sizes in the kit's UI units
-- (1080 high), from the design's 1265 x 776. Every piece is one of the game's sprites, about 360 a
-- frame for every script together: only the rows in view are drawn, and the words on the right last
-- (what goes past the limit is left out).
local Input = UI.input

-- The kit reads each button from the keyboard, from the pad and from the game's controls. While the game goes on behind
-- the menu (slow_game), the runner's mapper turns keys into pad buttons there: Q was "tab left" for the kit and RB,
-- "tab right", for the game, and nothing moved; E was a tab and the D-pad too; W, A, S and D were the stick. So while a
-- key is down, and a moment after, only the menu's own keys act; what else came with a key counts once it is let go.
local keys: any = { all = { 0x08, 0x09, 0x0D, 0x10, 0x11, 0x12, 0x14, 0x20, 0x25, 0x26, 0x27, 0x28 }, last = -math.huge, from_key = {},
    own = { up = 0x26, down = 0x28, left = 0x25, right = 0x27, accept = 0x0D, back = 0x08, alt = 0x20, extra = 0x46,
        tab_left = 0x51, tab_right = 0x45 } }
for code = 0x30, 0x5A do
    if code <= 0x39 or code >= 0x41 then -- the digits and the letters
        table.insert(keys.all, code)
    end
end
function keys.is_down(code: number): boolean
    local ok, down = pcall((vise :: any).input.is_down, code)
    return ok and down == true
end
local kit_poll = Input.poll
Input.poll = function(dt: number)
    local state = Input.state
    kit_poll(dt)
    for _, code in ipairs(keys.all) do
        if keys.is_down(code) then
            keys.last = Draw.state.time
            break
        end
    end
    local by_key = Draw.state.time - keys.last < 0.15
    for action, own in pairs(keys.own) do
        if state.held[action] == nil then
            keys.from_key[action] = nil -- let go
        elseif keys.is_down(own) then
            keys.from_key[action] = nil
        elseif keys.from_key[action] or (by_key and state.pressed[action]) then
            keys.from_key[action] = true
            state.held[action], state.next_repeat[action], state.pressed[action] = nil, nil, nil
        end
    end
    if by_key then
        state.device = "keyboard"
    end
end

local function rgba(r: number, g: number, b: number, a: number?): { number }
    return { r, g, b, a or 1 }
end

local PAL = {
    base = rgba(72, 40, 78), -- the page's gradient, light end (#48284e)
    shade = rgba(38, 25, 53), -- and dark end (#261935)
    shade_top = rgba(38, 25, 53, 0.45),
    glow = rgba(129, 70, 110, 0.9), -- the pink light at the top right (#81466e)
    pink = rgba(255, 159, 198), -- #ff9fc6
    pink_line = rgba(255, 159, 198, 0.35),
    tab_glow = rgba(255, 176, 212, 0.1),
    white = rgba(255, 255, 255),
    tab_off = rgba(226, 204, 223),
    line = rgba(255, 255, 255, 0.15),
    bar = rgba(27, 11, 36, 0.23),
    foot = rgba(26, 16, 41, 0.4),
    foot_text = rgba(236, 222, 237),
    card = rgba(255, 247, 252),
    ink = rgba(49, 31, 56),
    field = rgba(24, 14, 38, 0.31),
    field_on = rgba(255, 255, 255, 0.07),
    field_edge = rgba(255, 255, 255, 0.26),
    field_text = rgba(229, 211, 231),
    placeholder = rgba(223, 207, 225),
    note = rgba(239, 222, 236),
    action_ink = rgba(41, 24, 49),
    action_key = rgba(41, 24, 49, 0.16),
    frame_edge = rgba(255, 255, 255, 0.27),
    frame_top = rgba(104, 53, 95),
    frame_bottom = rgba(43, 29, 61),
    initials = rgba(255, 255, 255, 0.39),
    dim = rgba(255, 255, 255, 0.6),
    key = rgba(255, 255, 255, 0.16),
    thumb = rgba(255, 255, 255, 0.22),
}

local SZ = {
    head_h = 100, foot_h = 62, edge = 0.035, -- the bar's and the foot's sides: a share of the width
    title_cap = 32, tab_cap = 19, tab_pad = 40, underline = 5.5,
    label_cap = 14.5, label_track = 2.4, -- "PLAYING AS", "POPULAR"
    row_cap = 16, tag_cap = 13.5, card_h = 70, field_h = 64, row_h = 62, group_h = 52, bar_w = 7,
    name_cap = 44, status_cap = 14, rule_solid = 75, rule_thick = 5.5,
    body_cap = 15, body_pitch = 27, note_cap = 12.5, note_pitch = 22, button_h = 50, wrap = 600,
    under_portrait = 186, -- kept under the portrait for the words and the button
    foot_cap = 12.5, key_h = 30, key_cap = 11, pad_button = 30,
}

-- Text placed by the top of its capitals. Returns its width and height.
local function write(text: string, x: number, y: number, cap: number, face: string, color: { number },
    align: string?, tracking: number?, max_width: number?): (number, number)
    return Draw.text(text, x, y, { size = Draw.cap_size(cap, face), face = face, color = color, align = align,
        capline = true, tracking = tracking, max_width = max_width })
end

local function width_of(text: string, cap: number, face: string, tracking: number?): number
    return Draw.measure(text, Draw.cap_size(cap, face), face, tracking)
end

-- Capitals for names: the kit's letters have no accented capitals, so those lose the accent.
local PLAIN_CAPS: { [string]: string } = {
    ["\195\160"] = "A", ["\195\164"] = "A", ["\195\167"] = "C", ["\195\168"] = "E",
    ["\195\169"] = "E", ["\195\177"] = "N", ["\195\182"] = "O", ["\195\188"] = "U",
}
local function caps(text: string): string
    return (string.gsub(string.upper(text), "\195[\128-\191]", function(s: string): string
        return PLAIN_CAPS[s] or s
    end))
end

-- "Ricky (Billy's Gang)" -> "RB": shown where a character has no portrait.
local function initials(name: string): string
    local out = ""
    for word in string.gmatch(name, "%S+") do
        local c = string.match(word, "%w")
        if c ~= nil then
            out ..= string.upper(c)
            if #out >= 2 then
                break
            end
        end
    end
    return out
end

local function on_pad(): boolean
    return Input.device() == "pad"
end

local function keycap_w(word: string): number
    local w = art.size(word, SZ.key_h)
    if w ~= nil then
        return w
    end
    return math.max(SZ.key_h, width_of(word, SZ.key_cap, "bold") + 14)
end

-- A key: its picture, or its name in a light box. Returns its width.
local function keycap(word: string, x: number, mid: number, box: { number }?, ink: { number }?): number
    local w = keycap_w(word)
    if art.size(word, SZ.key_h) ~= nil then
        art.draw(word, x, mid - SZ.key_h / 2, w, SZ.key_h)
        return w
    end
    Draw.rect(x, mid - SZ.key_h / 2, w, SZ.key_h, box or PAL.key)
    write(word, x + w / 2, mid - SZ.key_cap / 2, SZ.key_cap, "bold", ink or PAL.white, "center")
    return w
end

-- A controller button where a round one is `size` high. Returns its width.
local function pad_button(name: string, x: number, mid: number, size: number): number
    local w, h = Draw.button_size(name, size)
    Draw.icon(name, x, mid - h / 2, w, h)
    return w
end

local function design_backdrop(W: number, H: number)
    Draw.rect(0, 0, W, H, PAL.base)
    -- the 120 degree gradient: dark on the left, a little darker at the top
    Draw.shape("fade_right", 0, 0, W, H, PAL.shade)
    Draw.shape("fade_down", 0, 0, W, H, PAL.shade_top)
    -- the pink light, centred at 80 % across on the top edge
    Draw.shape("soft", 0, -H, W * 1.6, H * 2, PAL.glow)
end

-- The bar on top: "//RECAST" and the tabs, the shown one white over a pink line.
local function design_header(W: number, tabs: { any }, current: number)
    local hh = SZ.head_h
    Draw.rect(0, 0, W, hh, PAL.bar)
    Draw.rect(0, hh - 1.3, W, 1.3, PAL.line)
    local x = W * SZ.edge
    local top = (hh - SZ.title_cap) / 2
    x += write("//", x, top, SZ.title_cap, "heavy", PAL.pink, nil, -4) + 5
    x += write("RECAST", x, top, SZ.title_cap, "heavy", PAL.white, nil, -0.5) + W * 0.045
    for i, t in ipairs(tabs) do
        local word = caps(tostring(t.name))
        local w = width_of(word, SZ.tab_cap, "heavy", 0.7) + SZ.tab_pad * 2
        local on = i == current
        if on then
            -- a faint pink rising to the line (fade_down turned over)
            Draw.shape("fade_down", x, 0, w, hh, PAL.tab_glow, 180)
            Draw.rect(x, hh - SZ.underline, w, SZ.underline, PAL.pink)
        end
        write(word, x + SZ.tab_pad, (hh - SZ.tab_cap) / 2, SZ.tab_cap, "heavy", if on then PAL.white else PAL.tab_off,
            nil, 0.7)
        x += w
    end
end

-- A row of the list: a name over a thin line, or (highlighted) the white card with the pink bar and
-- a chevron. tag: "ACTIVE" / "DEFAULT" with a tick; value: words on the right (an info row).
local function design_row(label: string, x: number, y: number, w: number, h: number, on: boolean, tag: string?,
    value: string?)
    local mid = y + h / 2
    local color = PAL.white
    local tx = x + 17
    if on then
        Draw.rect(x, y, w, h - 1, PAL.card)
        Draw.rect(x, y, SZ.bar_w, h - 1, PAL.pink)
        color = PAL.ink
        tx = x + 23
    else
        Draw.rect(x, y + h - 1.3, w, 1.3, PAL.line)
    end
    local right = x + w - 17
    if on then
        local cs = 22
        Draw.shape("chevron_right", right - cs, mid - cs / 2, cs, cs, PAL.ink)
        right -= cs + 12
    end
    if tag ~= nil then
        local tc = if on then PAL.ink else PAL.pink
        local tw = write(tag, right, mid - SZ.tag_cap / 2, SZ.tag_cap, "heavy", tc, "right", 1)
        local cs = SZ.tag_cap * 1.4
        Draw.shape("check", right - tw - 5 - cs, mid - cs / 2, cs, cs, tc)
        right -= tw + 5 + cs + 16
    elseif value ~= nil then
        local vw = write(value, right, mid - SZ.row_cap * 0.45, SZ.row_cap * 0.9, "plain",
            if on then PAL.ink else PAL.dim, "right")
        right -= vw + 16
    end
    write(label, tx, mid - SZ.row_cap / 2, SZ.row_cap, "bold", color, nil, nil, math.max(20, right - tx))
end

-- A group's name in pink capitals, its count on the right, at the foot of its block.
local function design_group(label: string, count: string?, x: number, y: number, w: number, h: number)
    local top = y + h - 12 - SZ.label_cap
    write(caps(label), x, top, SZ.label_cap, "heavy", PAL.pink, nil, SZ.label_track)
    if count ~= nil then
        write(caps(count), x + w, top, SZ.label_cap, "heavy", PAL.pink, "right", SZ.label_track)
    end
end

-- The search box: what is searched for (or "Search characters"), pink edged while highlighted, with
-- the button that opens the keyboard.
local function design_search(q: string, x: number, y: number, w: number, h: number, on: boolean)
    Draw.rect(x, y, w, h, if on then PAL.field_on else PAL.field)
    Draw.frame(x, y, w, h, if on then 2 else 1.3, if on then PAL.pink else PAL.field_edge)
    local mid = y + h / 2
    if art.size("search", 1) ~= nil then
        local s = 26
        art.draw("search", x + 17, mid - s / 2, s, s, if on then PAL.white else PAL.field_text)
    else
        local r = 9
        local cx, cy = x + 28, mid - 2
        Draw.shape("ring", cx - r, cy - r, r * 2, r * 2, PAL.field_text)
        Draw.line(cx + r * 0.7, cy + r * 0.7, cx + r * 1.45, cy + r * 1.45, 2.6, PAL.field_text)
    end
    local right = x + w - 16
    if on then
        if on_pad() then
            right -= pad_button("btn_a", right - SZ.pad_button, mid, SZ.pad_button) + 12
        else
            local word = Input.name("accept")
            right -= keycap(word, right - keycap_w(word), mid) + 12
        end
    end
    local tx = x + 52
    write(if q ~= "" then q else "Search characters", tx, mid - SZ.row_cap / 2, SZ.row_cap, "plain",
        if q ~= "" then PAL.white else PAL.placeholder, nil, nil, math.max(20, right - tx))
end

-- The rule under a name: a short thick pink piece over a thin pink line.
local function design_rule(x1: number, x2: number, y: number)
    Draw.rect(x1, y - 0.7, x2 - x1, 1.4, PAL.pink_line)
    Draw.rect(x1, y - SZ.rule_thick / 2, SZ.rule_solid, SZ.rule_thick, PAL.pink)
end

-- A name in big capitals on the left, a pink status on the right and the rule under them. Returns
-- the rule's y.
local function design_title(title: string, status: string, x1: number, x2: number, top: number): number
    local sw = 0
    if status ~= "" then
        sw = write(status, x2, top + (SZ.name_cap - SZ.status_cap) / 2, SZ.status_cap, "heavy", PAL.pink, "right", 1.4)
    end
    write(caps(title), x1, top, SZ.name_cap, "heavy", PAL.white, nil, 0.6, math.max(40, x2 - x1 - sw - 24))
    local ry = top + SZ.name_cap + 24
    design_rule(x1, x2, ry)
    return ry
end

-- Words right-aligned at `right`, wrapped, lines `pitch` apart. Returns the height they take.
local function paragraph(text: string, right: number, cap_top: number, cap: number, pitch: number,
    color: { number }): number
    local size = Draw.cap_size(cap, "plain")
    local gap = pitch - Draw.line_height(size, "plain")
    local _, h = Draw.text(text, right, cap_top, { size = size, face = "plain", color = color, align = "right",
        capline = true, wrap = SZ.wrap, line_gap = gap })
    return math.max(1, math.floor((h + gap) / pitch + 0.5)) * pitch
end

-- The portrait's box (2:3): the JPG (Lucia and Jason too); with no file, the game's own square
-- picture for Lucia and Jason, or the initials.
local function design_portrait(lead: any, id: string, name: string, x: number, y: number, w: number, h: number)
    Draw.rect(x, y, w, h, PAL.frame_bottom)
    Draw.shape("fade_down", x, y, w, h, PAL.frame_top)
    local missing = false
    local pic = rested_portrait(id) -- Lucia and Jason have theirs too (lucia.jpg, jason.jpg)
    if pic ~= nil then
        Draw.image(pic, x, y, w, h)
    elseif no_file[id] == true or not mod_said.can_free() then
        local game_pic = "recast_" .. id -- none of ours: the game's own square picture of a lead
        if id == lead.self_id and Draw.has_icon(game_pic) then
            local s = w * 0.9
            Draw.icon(game_pic, x + (w - s) / 2, y + (h - s) / 2, s, s)
        else
            missing = true
        end
    end
    if missing then
        local cap = w * 0.26
        local mid = y + h / 2
        write(initials(name), x + w / 2, mid - cap * 0.75, cap, "heavy", PAL.initials, "center")
        write("Portrait unavailable", x + w / 2, mid + cap * 0.25 + 14, SZ.note_cap, "plain", PAL.note, "center")
    end
    Draw.frame(x, y, w, h, 1.3, PAL.frame_edge)
end

-- A button at the right edge with the key that does it: pink (A picks), or a pink outline (A goes
-- back to the lead).
local function design_button(word: string, right: number, y: number, filled: boolean)
    local h = SZ.button_h
    local mid = y + h / 2
    local pad = on_pad()
    local key = Input.name("accept")
    local icon_w = if pad then SZ.pad_button else keycap_w(key)
    local w = 18 + icon_w + 10 + width_of(word, SZ.body_cap, "bold") + 20
    local x = right - w
    if filled then
        Draw.rect(x, y, w, h, PAL.pink)
    else
        Draw.frame(x, y, w, h, 1.5, PAL.pink)
    end
    if pad then
        pad_button("btn_a", x + 18, mid, SZ.pad_button)
    elseif filled then
        keycap(key, x + 18, mid, PAL.action_key, PAL.action_ink)
    else
        keycap(key, x + 18, mid)
    end
    write(word, x + 18 + icon_w + 10, mid - SZ.body_cap / 2, SZ.body_cap, "bold",
        if filled then PAL.action_ink else PAL.white)
end

-- The right side on a lead's tab: the highlighted character (or, on the search rows, who is played
-- as), its portrait, what is played and what A does.
local function design_character(lead: any, r: any, sel: number, x1: number, x2: number, top: number, bottom: number)
    local now = chosen(lead)
    local id: string = if r ~= nil and type(r.cid) == "string" then r.cid
        elseif r ~= nil and type(r.pic) == "string" then r.pic
        else now
    local on = id == now
    local original = id == lead.self_id
    local name = name_of(lead, id)
    local ry = design_title(name, (if on then "ACTIVE" else "PREVIEW") .. " / " .. caps(lead.tab), x1, x2, top)
    local py = ry + 22
    local ph = math.clamp(bottom - SZ.under_portrait - py, 300, 640)
    local pw = ph * 2 / 3
    design_portrait(lead, id, name, (x1 + x2) / 2 - pw / 2, py, pw, ph)
    local y = py + ph + 22
    local desc = if original then "You're playing as the original " .. lead.self_name .. "."
        elseif on then "You're playing as " .. name .. " in " .. lead.self_name .. "'s place."
        else "Play as " .. name .. " in " .. lead.self_name .. "'s place."
    y += paragraph(desc, x2, y, SZ.body_cap, SZ.body_pitch, PAL.white)
    if not original then
        y += paragraph("Save and reload your game for changes to take effect.", x2, y, SZ.note_cap, SZ.note_pitch,
            PAL.note)
    end
    -- what A does here: only on a character's row and on who is played as (not on the search)
    if r == nil or (r.cid == nil and sel ~= 1) then
        return
    end
    y += 10
    local other = if lead == JASON then LUCIA else JASON
    if not on and chosen(other) == id then
        write("Chosen for " .. other.tab .. ".", x2, y + 4, SZ.note_cap, "plain", PAL.dim, "right")
    elseif not on then
        design_button("Play as " .. name, x2, y, true)
    elseif not original then
        design_button("Back to " .. lead.self_name, x2, y, false)
    end
end

-- The right side on Options: the row's name and what it does.
local function design_option(r: any, x1: number, x2: number, top: number)
    if r == nil or r.kind == "header" then
        return
    end
    local ry = design_title(tostring(r.label or ""), "", x1, x2, top)
    local body = r.desc or (if type(r.detail) == "table" then r.detail.body else nil)
    if body ~= nil then
        local size = Draw.cap_size(SZ.body_cap, "plain")
        Draw.text(tostring(body), x1, ry + 30, { size = size, face = "plain", color = PAL.white, capline = true,
            wrap = x2 - x1, line_gap = SZ.body_pitch - Draw.line_height(size, "plain") })
    end
end

-- The foot: the buttons, as keys on the keyboard or the pad's own.
local page_on_top = false

local function design_foot(W: number, H: number)
    local top = H - SZ.foot_h
    Draw.rect(0, top, W, SZ.foot_h, PAL.foot)
    local mid = top + SZ.foot_h / 2
    local x = W * SZ.edge
    local pad = on_pad()
    local function word(text: string)
        x += 9
        x += write(text, x, mid - SZ.foot_cap / 2, SZ.foot_cap, "plain", PAL.foot_text) + 32
    end
    if pad then
        x += pad_button("btn_dpad_ud", x, mid, SZ.pad_button)
    else
        x += keycap("↑", x, mid) + 4
        x += keycap("↓", x, mid)
    end
    word("Browse")
    x += if pad then pad_button("btn_a", x, mid, SZ.pad_button) else keycap(Input.name("accept"), x, mid)
    word("Confirm")
    x += (if pad then pad_button("btn_lb", x, mid, SZ.pad_button) else keycap(Input.name("tab_left"), x, mid)) + 4
    x += if pad then pad_button("btn_rb", x, mid, SZ.pad_button) else keycap(Input.name("tab_right"), x, mid)
    word("Tabs")
    x += if pad then pad_button("btn_y", x, mid, SZ.pad_button) else keycap(Input.name("extra"), x, mid)
    word("Favorite")
    x += if pad then pad_button("btn_b", x, mid, SZ.pad_button) else keycap(Input.name("back"), x, mid)
    word("Back")
end

local function row_height(r: any): number
    return if r.kind == "header" then SZ.group_h else SZ.row_h
end

-- Which lead a tab is for (nil: Options).
local function lead_of(tab: number): any
    return if tab == 1 then JASON elseif tab == 2 then LUCIA else nil
end

-- The whole page, in the order the sprites matter most (the words on the right last).
local function draw_design(self: any, on_top: boolean?)
    local W, H = Draw.width(), Draw.height()
    design_backdrop(W, H)
    design_header(W, self.tabs, self.tab)
    local list = self:list()
    if list == nil then
        return
    end
    local lead = lead_of(self.tab)
    local rows: { any } = list.rows
    local n = #rows
    local sel: number = list.selected
    local edge = W * 0.033
    local x, w = edge, (W - edge * 2) * 0.48
    local foot_top = H - SZ.foot_h
    local top = SZ.head_h + 46
    write(if lead ~= nil then "PLAYING AS" else "OPTIONS", x, top, SZ.label_cap, "heavy", PAL.pink, nil,
        SZ.label_track)
    local y = top + SZ.label_cap + 16
    local first_row = 1
    if lead ~= nil then
        -- who is played as and the search stay at the top; the rest scrolls under them
        first_row = 3
        if rows[1] ~= nil then
            design_row(tostring(rows[1].label or ""), x, y, w, SZ.card_h, sel == 1,
                if chosen(lead) == lead.self_id then "DEFAULT" else "ACTIVE")
        end
        y += SZ.card_h + 26
        if rows[2] ~= nil then
            design_search(filters[lead], x, y, w, SZ.field_h, sel == 2)
        end
        y += SZ.field_h + 10
    end
    -- Another screen (the keyboard) is over the page: it covers the rest and needs the sprites, and
    -- no picture may be drawn over it.
    if not on_top then
        return
    end

    -- The rows in view: from list.first (moved so the highlight shows, with its group's name over it).
    -- Each step here is a row in view, never every row of the long list.
    local y0, y1 = y, foot_top - 14
    local room = y1 - y0
    local first = math.clamp(list.first or first_row, first_row, math.max(first_row, n))
    if sel >= first_row and sel <= n then
        if sel < first then
            first = sel
        else
            local used, f = row_height(rows[sel]), sel
            while f > first do
                local add = row_height(rows[f - 1])
                if used + add > room then
                    break
                end
                used += add
                f -= 1
            end
            first = f
        end
        if first == sel and sel > first_row and rows[sel - 1].kind == "header" then
            first = sel - 1
        end
    end
    -- no room left empty under the last row while rows above it are out of view
    local used, k = 0, first
    while k <= n and used <= room do
        used += row_height(rows[k])
        k += 1
    end
    if k > n and used <= room then
        while first > first_row and used + row_height(rows[first - 1]) <= room do
            first -= 1
            used += row_height(rows[first])
        end
    end
    list.first = first
    local yy, last = y0, first - 1
    for i = first, n do
        local r = rows[i]
        local h = row_height(r)
        if yy + h > y1 + 0.5 then
            break
        end
        if r.kind == "header" then
            design_group(tostring(r.label or ""), r.count, x, yy, w, h)
        elseif r.kind == "info" then
            design_row(tostring(r.label or ""), x, yy, w, h, false, nil, if r.text ~= nil then tostring(r.text) else nil)
        else
            design_row(tostring(r.label or ""), x, yy, w, h, i == sel, if r.badge == "Now" then "ACTIVE" else nil, r.state)
        end
        yy += h
        last = i
    end
    local total, shown = n - first_row + 1, last - first + 1
    if shown > 0 and total > shown then
        local th = math.max(30, room * shown / total)
        local at = y0 + (room - th) * math.min(1, (first - first_row) / math.max(1, total - shown))
        Draw.rect(x + w + 12, at, 4, th, PAL.thumb)
    end

    -- Before the words on the right: past the most pieces a frame has, those lose their end and not the buttons.
    design_foot(W, H)

    -- The right side, past a thin upright line.
    local sx = x + w + W * 0.047
    Draw.rect(sx, SZ.head_h + 40, 1.3, foot_top - SZ.head_h - 80, PAL.line)
    local x1, x2 = sx + 36, W - W * 0.04
    if lead ~= nil then
        design_character(lead, rows[sel], sel, x1, x2, top + 4, foot_top)
    else
        design_option(rows[sel], x1, x2, top + 4)
    end
end

-- Right before the page is drawn: a press moves the highlight and the page is drawn in the same tick.
-- The menu's look draws it; if that ever fails, the kit's page from then on (with a line in vise.log).
local draw_page = page.draw
local look_failed = false
page.draw = function(self: any, on_top: boolean?)
    page_on_top = on_top == true
    keep_in_view()
    if not look_failed then
        local ok, err = pcall(draw_design, self, on_top)
        if ok then
            return
        end
        look_failed = true
        vise.log("recast: the menu's look failed, the kit's from now on: " .. tostring(err))
        Draw.clip(nil)
        Draw.fade_x(nil)
    end
    draw_page(self, on_top)
    if on_top then
        local ok, err = pcall(draw_kit_portrait)
        if not ok and not portrait_failed then
            portrait_failed = true
            vise.log("recast: portrait not drawn: " .. tostring(err))
        end
    end
end

-- Nothing is left behind if the script is stopped or reloaded with the menu open.
if vise.on_unload ~= nil then
    pcall(vise.on_unload, function()
        release_portraits()
        art.let_go()
        ours.all_go()
        flush_releases(0, 0) -- no tick comes after this
        preview_clear()
        drop_camera()
    end)
end

-- The game all but stands still while the menu is open: a hundredth of its speed, and its own again on closing and
-- whenever the script stops. Never the game's own pause (MISC::SET_GAME_PAUSED): paused, the game counts no frames,
-- and VISE 0.6 and later (and ViceHook, which runs these scripts too) run a script once for each frame counted. The
-- menu was then never drawn, nor could it take the pause off: the game stayed frozen (2026-12-24). Slowed, it counts
-- them all. Never 0 either: the game locks its time scale at it. (vise.version() is no help: it says 0.2.0 in all.)
local slowed_by_menu = false
local slow_failed = false
local function slow_game(on: boolean)
    if slowed_by_menu == on then
        return
    end
    local n = (vise :: any).native
    if type(n) ~= "table" or not n.available() then
        return
    end
    local ok, err = pcall(n.call, "MISC::SET_TIME_SCALE", "f32->", if on then 0.01 else 1.0)
    if ok then
        slowed_by_menu = on
        vise.log(if on then "recast: menu open, the game slowed" else "recast: menu closed, the game at its speed again")
    elseif not slow_failed then
        slow_failed = true
        vise.log("recast: the game could not be slowed: " .. tostring(err))
    end
end
if vise.on_unload ~= nil then
    pcall(vise.on_unload, function()
        slow_game(false)
    end)
end

UI.open_with(page, { key = "F3", pad = { "LB", "DPAD_LEFT" } })
vise.on_tick(function(dt: number?)
    if UI.is_open(page) then
        read_switches()
    end
    if UI.is_open(page) then
        art.tick()
    end
    UI.tick(dt)
    slow_game(UI.is_open(page))
    -- F3 with the search open closed the page only: the keyboard stayed over the game.
    if search_board ~= nil and not UI.is_open(page) then
        if UI.is_open(search_board) then
            search_board:close()
        end
        search_board = nil
    end
    if not UI.is_open(page) then
        mod_said.tell(dt or (1 / 30))
    end
    if UI.is_open(page) and page_on_top and Input.pressed("extra") then
        Input.consume("extra")
        local list = page:list()
        local r = if list ~= nil then list.rows[list.selected] else nil
        if r ~= nil and r.cid ~= nil and BY_ID[r.cid] ~= nil then
            local added = toggle_favorite(r.cid)
            UI.notify(if added then r.label .. " added to Favorites." else r.label .. " removed from Favorites.")
            for _, lead in ipairs(LEADS) do
                show(lead)
            end
        end
    end
    tick_no += 1
    if not UI.is_open(page) and #held > 0 then
        release_portraits() -- the slots back while the menu is shut (freed RELEASE_WAIT ticks later)
        rest_id, rest_frames = nil, 0
    end
    if not UI.is_open(page) then
        art.let_go()
    end
    local ours_wait = if game_loading then LOADING_WAIT else RELEASE_WAIT
    flush_releases(RELEASE_WAIT, ours_wait)
    local now_loading = save_loading()
    if now_loading and not game_loading then
        release_portraits()
        art.let_go()
        flush_releases(0, ours_wait)
        ours.all_go()
        rest_id, rest_frames = nil, 0
        vise.log("recast: a save is loading: every picture is given back")
    end
    game_loading = now_loading
    ours.tick()
    if UI.is_open(page) then
        make_some()
        preview_tick(math.clamp(dt or (1 / 30), 0, 0.25))
    elseif pv.id ~= nil or pv.cam ~= nil or pv.ped ~= nil then
        preview_clear()
        drop_camera()
    end
end)
