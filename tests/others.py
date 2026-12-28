"""A package that changes files of others. Usage: others.py <folder> <alpaca.exe> <test runtime>. Then run others.txt with the folder in Test:o."""
import os, shutil, subprocess, sys
d, alpaca, runtime = map(os.path.abspath, sys.argv[1:])
shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
def put(n, b): open(os.path.join(d, n), 'wb').write(b)
put('prog', b'program\n'); put('doc', b'our text\n')
for n in ('older', 'always', 'never', 'forced'): put(n, f'$VER: {n} 2.0 (1.1.2026)\0'.encode())
for n in ('id', 'idnew'): put(n + '.library', f'ELF {n}.library 2.5 (1.1.2026)\0'.encode())   # no $VER, only what exec reads
put('new.lua', b"""function start()
  local cards, name, cpu = alpaca.cards(), alpaca.machine()
  if cpu == 22 then alpaca.stop("not on this processor") end
  local good = false
  for _, c in ipairs(cards) do good = good or c == "1002:67ef" end
  alpaca.lock("card", good)
  alpaca.describe("card", "Cards: " .. table.concat(cards, " "))
  if not alpaca.contains("LIBS:alpacatest/list", "driver") then alpaca.skip("off") alpaca.set("off", "no") end
end
function plan()
  local list = alpaca.read("LIBS:alpacatest/list")
  if list then
    if alpaca.value("off") == "yes" then list = list:gsub("driver", ";driver") end
    alpaca.edit("LIBS:alpacatest/list", list)
  end
  alpaca.variable("alpacaothers", "ours")
  if alpaca.exists("LIBS:alpacatest/orig") then alpaca.replace("ENVARC:alpacaothers") end
  if alpaca.size("LIBS:alpacatest/forced") == 6 then alpaca.replace("LIBS:alpacatest/forced") end
  for _, n in ipairs(alpaca.list("LIBS:alpacatest")) do if n:find("^gone") then alpaca.remove("LIBS:alpacatest/" .. n) end end
  if alpaca.exists("LIBS:alpacatest/orig") then alpaca.copy("LIBS:alpacatest/orig", "LIBS:alpacatest/wrong") alpaca.copy("LIBS:alpacatest/orig", "LIBS:alpacatest/nokeep") alpaca.no_backup("LIBS:alpacatest/nokeep") end
end
""")
put('twice.lua', b'function plan() alpaca.remove("LIBS:alpacatest/always") end\n')
def make(name, script, top):
    p = os.path.join(d, name + '.toml')
    open(p, 'w', newline='\n').write(f'''[package]
id = "org.alpaca.others"
name = "Others"
version = "1.1"
drawer = "alpacaothers"
date = 2026-01-01
{top}
[scripts]
file = "{script}"
[[page]]
type = "form"
[[page.field]]
id = "off"
label = "Turn the other driver off"
type = "check"
default = "yes"
[[component]]
id = "main"
name = "Main"
required = true
files = [ {{ from = "doc", replace = "always" }}, {{ from = "older", to = "LIBS:alpacatest" }}, {{ from = "forced", to = "LIBS:alpacatest" }},
  {{ from = "always", to = "LIBS:alpacatest", replace = "always" }}, {{ from = "never", to = "LIBS:alpacatest", replace = "never" }}, {{ from = "*.library", to = "LIBS:alpacatest" }} ]
[[component]]
id = "card"
name = "For the card"
files = [ {{ from = "prog", to = "LIBS:alpacatest/card" }} ]
''')
    subprocess.run([alpaca, 'build', p, '-o', os.path.join(d, name), '--runtime', runtime], check=True)
system = 'backups = true\nplace = "SYS:Documentation"\nuninstall = false'
make('keep', 'new.lua', system)
make('plain', 'new.lua', 'place = "SYS:Documentation"')
make('twice', 'twice.lua', system)
