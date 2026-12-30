local module = {}
function module.wait(seconds, callback)
	if seconds > 5 then
		return callback()
	end
	return seconds % 2
end
function module.shout(p1)
	p1 = p1 or "nothing"
	return p1:upper()
end
function module.either(p2)
	if p2 == 5 then
		return p2
	end
	return p2:upper()
end
function module.paint(instance)
	if game then
		return instance:FindFirstChild("Paint")
	end
	return instance:GetChildren()
end
function module.swap(p3, p4, p5)
	p3[p4] = p5
end
return module
