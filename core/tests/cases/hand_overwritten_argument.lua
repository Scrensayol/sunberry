return function(abs)
	if type(abs) == "number" then
		local v1 = abs
		abs = math.abs
		abs = abs(v1)
	else
		abs = math.abs
		abs = abs(abs)
	end
	return abs
end
