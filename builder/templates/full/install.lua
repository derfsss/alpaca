-- check() runs when a form is left, plan() when the changes are listed. All functions are in docs/SCRIPTS.md.
function check()
  if #alpaca.value("name") > 30 then
    alpaca.stop("This name is too long.")
  end
end

function plan()
  if alpaca.value("start") == "yes" then
    alpaca.startup('Echo "@NAME@ is ready."')
  end
end
