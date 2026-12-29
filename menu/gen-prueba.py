"""The menu of a test build (`--features trial`): recast.luau with three test rows in Options.
Use: python gen-prueba.py <out.luau>. The menu given out has none of this."""
import pathlib, sys

BLOCK = '''-- TEST BUILD ONLY (gen-prueba.py): the mod's test buttons (trial.rs).
local test: any = {}
-- "level 2", as the mod says it in its page; dirt from 0 to 5.
function test.now(kind: string, lead: any): string
    local ok, b = pcall((vise :: any).memory.read, 0x4D524C000068, 8)
    if not ok or b == nil or buffer.readu8(b, 0) ~= 1 then
        return "not known"
    end
    local i = if lead == LUCIA then 0 else 1
    if kind == "muscle" then
        local n = buffer.readu8(b, 1 + i)
        return if n == 0 then "the game's own" else "level " .. n
    end
    local n = buffer.readu8(b, 4 + i)
    return if n == 0 then "not known" else "level " .. (n - 1)
end
function test.press(kind: string, title: string)
    -- Muscle only shows on someone in a lead's place; dirt is the lead's own, whoever plays.
    local leads = if kind == "muscle" then reset_leads() else { LUCIA, JASON }
    if #leads == 0 then
        UI.notify("Nobody to test: Lucia and Jason are on Default.")
        return
    end
    local options, now = {}, {}
    for i, lead in ipairs(leads) do
        options[i] = in_place(lead)
        now[i] = lead.tab .. ": " .. test.now(kind, lead) .. "."
    end
    UI.choose(title, table.concat(now, " "), options, function(i: number?)
        local lead = if i ~= nil then leads[i] else nil
        if lead ~= nil then
            local key = "test_" .. lead.self_id .. "_" .. kind
            vise.storage.set(key, count(key) + 1)
            UI.notify(title .. ": " .. in_place(lead) .. ". Close the menu to see it.")
        end
    end, { back = "Cancel" })
end
function test.row(kind: string, title: string, desc: string): any
    return UI.action(title, function()
        test.press(kind, title)
    end, { id = "test_" .. kind, desc = desc })
end

'''
ROWS = '''            test.row("dirt", "Test Dirt", "One level of dirt more, up to 5."),
            test.row("wash", "Test Wash", "Takes all the dirt off, as a shower does."),
            test.row("muscle", "Test Muscle", "The next level of muscle, then the game's own again. Do not save with one on."),
'''
# In place of the row that does nothing: the game draws 360 sprites a frame, one a letter.
PREVIEW = '            -- The model preview brought', '            UI.info("Model Preview"'


def put(text, before, new):
    assert text.count(before) == 1, before
    return text.replace(before, new + before)


here = pathlib.Path(__file__).parent
s = (here / "recast.luau").read_bytes().decode("utf-8").replace("\r\n", "\n")
s = put(s, "pick = function(lead: any, id: string): boolean\n", BLOCK)
assert all(s.count(p) == 1 for p in PREVIEW)
start, end = s.index(PREVIEW[0]), s.index("\n", s.index(PREVIEW[1])) + 1
s = s[:start] + ROWS + s[end:]
pathlib.Path(sys.argv[1]).write_bytes(s.encode("utf-8"))
