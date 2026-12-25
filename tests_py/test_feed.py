import random
import os, sys, unittest
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'apworld', 'south_park_sot'))
import feed

GRANTS = {"a": ("give", "A", 1), "b": ("give", "B", 1), "c": ("give", "C", 1), "probe": ("unlock", "t_p", 1), "fart": ("key", "v", 1),
          "cash": ("money", "cash", 5)}


class Feed(unittest.TestCase):
    def test_queue_only_grows_at_the_end(self):
        forced = [(1, "probe")]
        first = feed.item_lines(["a"], forced, GRANTS)
        later = feed.item_lines(["a", "b", "c"], forced, GRANTS)
        self.assertEqual(later[:len(first)], first)
        self.assertEqual(later, ["give A 1", "unlock t_p 1", "give B 1", "give C 1"])

    def test_keys_are_not_delivered_and_two_unlocks_keep_order(self):
        forced = [(0, "probe"), (2, "a")]
        self.assertEqual(feed.item_lines(["fart", "b"], forced, GRANTS), ["unlock t_p 1", "give B 1", "give A 1"])

    def test_files(self):
        self.assertEqual(feed.parse_forced("3|probe\nzle\nx|y\n"), [(3, "probe")])
        self.assertEqual(feed.panel_ini({"theme": 2, "sent": False, "lang": 1}), "lang=1\ntheme=2\nsent=0\n")

    def test_yaml_does_not_reset_choices_made_in_game(self):
        merged = feed.panel_ini({"theme": 1}, "theme=0\nskip_intro=1\n")
        self.assertEqual(feed.ini_values(merged), {"theme": "1", "skip_intro": "1"})

    def test_amounts(self):
        self.assertEqual(feed.item_lines(["cash"], [], GRANTS), ["money cash 5"])

    def test_random_gear_is_stable_and_right_category(self):
        pool = [("wpn_melee_axe", "weapon"), ("wpn_ranged_toy_bow", "bow"), ("costume_mage_torso_t01", "armor"),
                ("wpn_hammer", "weapon")]
        self.assertEqual(feed.choose("s", 1, "weapon", pool, {"wpn_hammer"}), "wpn_melee_axe")
        pick = lambda position, kind: feed.choose("seed", position, kind, pool)
        grants = {"w": ("random", "weapon", 1), "b": ("random", "bow", 1), "a": ("random", "armor", 1)}
        lines = feed.item_lines(["w", "b", "a"], [], grants, pick)
        self.assertEqual(lines, feed.item_lines(["w", "b", "a"], [], grants, pick))
        self.assertIn(lines[0].split()[1], ["wpn_melee_axe", "wpn_hammer"])
        self.assertEqual(lines[1:], ["give wpn_ranged_toy_bow 1", "give costume_mage_torso_t01 1"])

    def test_auto_equip_lists_newest_first_in_each_slot(self):
        slots = {"a": "head", "b": "head", "w": "melee"}
        lines = ["give a 1", "give w 1", "chest b 1", "money cash 5"]
        self.assertEqual(feed.equip_lines(lines, slots, {"b": 12}), ["b head 12", "a head 1", "w melee 1"])
        self.assertEqual(feed.equip_lines([], slots), [])

    def test_best_gear_goes_by_level(self):
        self.assertEqual(feed.best_lines({"a": "head", "b": "head", "w": "melee"}, {"b": 9, "a": 2}),
                         ["b head 9", "a head 2", "w melee 1"])

    def test_archipelago_icon_only_on_labels(self):
        import pathlib, runpy, struct
        icon = runpy.run_path(str(pathlib.Path(feed.__file__).with_name("icon.py")))
        picture = icon["tga"](64)
        self.assertEqual(len(picture), 18 + 64 * 64 * 4 + 26)
        self.assertEqual(picture[18:22], bytes(4))  # róg przezroczysty
        items, bases = bytearray(22376 + 88 * 2), bytearray(65816 + 88 * 795)
        struct.pack_into("<I", items, 44, 2)
        for i, (item, base) in enumerate(((11, 500), (12, 500))):
            struct.pack_into("<5I", items, 22376 + 88 * i, item, 0, 0, 0, base)
        struct.pack_into("<5I", bases, 65816, 500, 7, 1, 8, 111)
        struct.pack_into("<5I", bases, 65816 + 88, icon["ICON_BASE"], 0, 24, 0, 222)
        out_items, out_bases = icon["with_icon"](bytes(items), bytes(bases), [11])
        self.assertEqual(struct.unpack_from("<I", out_items, 22376 + 16)[0], icon["ICON_BASE"])
        self.assertEqual(struct.unpack_from("<I", out_items, 22376 + 88 + 16)[0], 500)
        self.assertEqual(struct.unpack_from("<5I", out_bases, 65816 + 88), (icon["ICON_BASE"], 7, 1, 8, 222))

    def test_goals(self):
        done = ["chest_t3_1", "friend_butters", "chinpokomon_shoe", "chinpokomon_monkay"]
        self.assertEqual([feed.goal_progress(g, done) for g in (1, 2, 3)], [1, 1, 2])

    def test_shop_prices_are_stable_and_in_range(self):
        prices = [feed.shop_price("seed", n, 20) for n in range(1, 41)]
        self.assertEqual(prices, [feed.shop_price("seed", n, 20) for n in range(1, 41)])
        self.assertTrue(all(1 <= p <= 20 for p in prices) and len(set(prices)) > 5)

    def test_only_own_consumables_can_be_bought_again(self):
        self.assertEqual(feed.restock("give", "item_health_potion_sm", True), "item_health_potion_sm")
        self.assertEqual(feed.restock("give", "item_health_potion_sm", False), "-")
        self.assertEqual(feed.restock("give", "wpn_melee_axe", True), "-")
        self.assertEqual(feed.restock("money", "cash", True), "-")

    def test_shops_keep_their_tier_without_duplicates(self):
        pool = [("tania", 200), ("srednia", 900), ("droga", 3500), ("za_darmo", 0)]
        chosen = feed.fill_shops(random.Random(1), pool, [234, 1000, 1000, 4000], 10)
        self.assertEqual(chosen[:2], ["tania", "srednia"])
        self.assertIsNone(chosen[2])
        self.assertEqual(chosen[3], "droga")

    def test_names_are_readable(self):
        self.assertEqual(feed.pretty("Hallownest_Seal"), "Hallownest Seal")
        self.assertEqual(feed.pretty("Losowa Bron"), "Losowa broń")
        self.assertEqual(feed.pretty("Losowa Bron", True), "Losowa Bron")

    def test_item_sets_become_several_lines(self):
        grants = {"Zestaw": ("set", ("a", "b"), 1)}
        self.assertEqual(feed.item_lines(["Zestaw"], [], grants), ["give a 1", "give b 1"])

    def test_key_items_never_sit_behind_their_own_doors(self):
        import importlib.util, pathlib
        spec = importlib.util.spec_from_file_location("keys", pathlib.Path(feed.__file__).with_name("keys.py"))
        keys = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(keys)
        garages = [level for level, doors in keys.DOORS.items() if any("garaż" in d for d in doors) and level != "10222"]
        for level in garages:
            self.assertNotIn(f"chest_t3_{level}_", keys.TOWN_LEVELS)

    def test_reads_running_mod_version(self):
        log = "--- sp_ap start --- wersja 1.0.0\nx\n--- sp_ap start --- wersja 1.12.0\nhook: 1"
        self.assertEqual(feed.dll_version(log), "1.12.0")
        self.assertEqual(feed.dll_version(""), "")

    def test_warns_only_about_doors_without_a_key(self):
        doors = {"10204": ("A", "B"), "10207": ("C",)}
        self.assertEqual(feed.door_warnings(["chest_t3_10204_00", "chest_t3_10204_01", "cpm_x"], doors, {"B", "C"}), [("10204", "B")])

    def test_region_is_celebrated_once(self):
        seen = set()
        self.assertEqual(feed.cleared_regions({"A": (2, 2), "B": (1, 2)}, seen), ["A"])
        self.assertEqual(feed.cleared_regions({"A": (2, 2), "B": (2, 2)}, seen), ["B"])

    def test_game_texts(self):
        import importlib.util, pathlib, struct
        spec = importlib.util.spec_from_file_location("texts", pathlib.Path(feed.__file__).with_name("texts.py"))
        texts = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(texts)
        records = b"\0" * 8 + struct.pack("<I", texts.lookup3("quest_o1")) + b"\0" * 40 + struct.pack("<2I", 7, 8)
        self.assertEqual(texts.objective(records, {7: "Idź", 8: "Idź do domu."}, "quest_o1"), ("Idź", "Idź do domu."))
        self.assertIsNone(texts.objective(records, {}, "quest_o1"))
        self.assertEqual(texts.effects([(1, "Krwawienie"), (2, "Boli co turę."), (3, "Sam")]), [("Krwawienie", "Boli co turę.")])

    def test_first_store_is_never_touched(self):
        import pathlib
        source = pathlib.Path(feed.__file__).with_name("quest.py").read_text(encoding="utf-8")
        self.assertIn('FIRST_STORE = "store_banff"', source)
        gear = [["store_cartman_clyde", 8, 1], ["store_bum", 1, 2], ["store_pta", 3, 4]]
        self.assertEqual(feed.safe_gear(gear, {("store_cartman_clyde", 8)}, [("store_pta", 3)]), [["store_bum", 1, 2]])

    def test_enemy_junk_disappears_but_money_stays(self):
        import importlib.util, pathlib, struct
        spec = importlib.util.spec_from_file_location("loot", pathlib.Path(feed.__file__).with_name("loot.py"))
        loot = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(loot)
        table = bytearray(173484 + 76)
        struct.pack_into("<I", table, 44, 1)
        struct.pack_into("<4I", table, 173484, 0, 0, 5, 32)
        table[173484 + 16:173484 + 21] = b"enc_x"
        struct.pack_into("<2I", table, 173484 + 68, 0, 2)
        struct.pack_into("<I", table, 22716 + 16, 111)
        struct.pack_into("<I", table, 22716 + 48 + 16, 222)
        out = loot.quiet_enemies(bytes(table), {111: 1, 222: 2})
        self.assertEqual(struct.unpack_from("<I", out, 22716 + 16)[0], loot.NOTHING)
        self.assertEqual(struct.unpack_from("<I", out, 22716 + 48 + 16)[0], 222)

    def test_chest_holds_exactly_the_labelled_item(self):
        import importlib.util, pathlib, struct
        spec = importlib.util.spec_from_file_location("loot", pathlib.Path(feed.__file__).with_name("loot.py"))
        loot = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(loot)
        table = bytearray(173484 + 76)
        struct.pack_into("<I", table, 44, 1)
        struct.pack_into("<4I", table, 173484, 0, 0, 7, 32)
        table[173484 + 16:173484 + 23] = b"chest_x"
        struct.pack_into("<2I", table, 173484 + 68, 0, 3)
        for i, item in enumerate((111, 222, 333)):
            struct.pack_into("<I", table, 22716 + 48 * i + 16, item)
        types = {111: 1, 222: 24, 333: 10}
        out = loot.labelled(bytes(table), types, {"chest_x": 999})
        self.assertEqual(struct.unpack_from("<I", out, 173484 + 72)[0], 2)
        self.assertEqual([struct.unpack_from("<I", out, 22716 + 48 * i + 16)[0] for i in range(2)], [999, 222])
        out = loot.labelled(bytes(table), types, {"chest_x": 999}, {("chest_x", 1)})
        self.assertEqual(struct.unpack_from("<I", out, 173484 + 72)[0], 1)
        out = loot.scrubbed(bytes(table), {111}, 999)
        self.assertEqual(struct.unpack_from("<I", out, 22716 + 16)[0], 999)

    def test_labels_name_what_you_get(self):
        self.assertEqual(feed.chest_label("Kris", "Twoje", True), "Kris")
        self.assertEqual(feed.chest_label("Mothwing Cloak", "Kumpel", False), "Dla Kumpel: Mothwing Cloak")
        wanted = [("a", "X", "K"), ("b", "Y", "K"), ("c", "X", "K"), ("d", "Z", "K")]
        got = feed.assign_labels(wanted, 3)
        self.assertEqual(got["a"], got["c"])
        self.assertEqual(got["d"][1], "Archipelago: K")

    def test_items_taken_from_chests_are_not_given_twice(self):
        grants = {"Miecz": ("give", "wpn_x", 1), "Kasa": ("money", "cash", 5)}
        lines = feed.item_lines(["Miecz", "Kasa", "Miecz"], [], grants, keys=["1:10", "1:11", "2:10"], inchest={"1:10", "1:11"})
        self.assertEqual(lines, ["chest wpn_x 1", "chest cash 5", "give wpn_x 1"])
        self.assertEqual(feed.equip_lines(["chest wpn_x 1"], {"wpn_x": "weapon"}), ["wpn_x weapon 1"])
        keys = {"Klucz": ("set", ("k",), 1)}
        self.assertEqual(feed.item_lines(["Klucz"], [], keys, keys=["1:9"], inchest={"1:9"}), ["chest k 1"])

    def test_chest_bonus_respects_the_limit_and_repeats(self):
        import pathlib
        import runpy
        bonuses = runpy.run_path(str(pathlib.Path(feed.__file__).with_name("loot.py")))["bonuses"]
        types = {1: 10, 2: 1, 3: 1, 4: 1, 5: 1}
        chests = [f"chest_{i}" for i in range(200)]
        for most in (0, 2, 4):
            got = bonuses(chests, list(types), types, "seed", most)
            self.assertEqual(got, bonuses(chests, list(types), types, "seed", most))
            self.assertEqual(max(len(v) for v in got.values()), most)
            self.assertTrue(all(len(set(v)) == len(v) for v in got.values()))

    def test_keeps_newest_backups(self):
        names = [f"20260101-0000{i:02} a.sav" for i in range(12)]
        self.assertEqual(feed.backups_to_remove(names[::-1]), names[:2])


if __name__ == "__main__":
    unittest.main()
