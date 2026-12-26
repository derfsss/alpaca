-- start() runs before the first page, check() when a form is left, and plan() when the changes are listed.
function check()
  if alpaca.value("town"):find("[<>]") then
    alpaca.stop("A town can't have < or > in its name.")
  end
end

function plan()
  if alpaca.value("start") == "yes" then
    alpaca.startup('Run >NIL: "' .. alpaca.drawer() .. '/Weather"')
    alpaca.say("It will start with your Amiga.")
  end
  if alpaca.value("units") == "Fahrenheit" then
    alpaca.write("extra/fahrenheit", "32 = freezing\n")
  end
end
