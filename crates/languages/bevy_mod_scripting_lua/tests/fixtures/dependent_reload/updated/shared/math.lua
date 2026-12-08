-- Simulates a changed module version after a file-watch event.
return {
    double = function(value) return value * 3 end,
    triple = function(value) return value * 4 end,
}
