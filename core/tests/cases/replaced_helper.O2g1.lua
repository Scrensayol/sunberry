local v1 = {}
local v2 = {}
function v2.fetch(p3, p4, p5, p6)
	local v7 = function()
		p4()
		p5()
		p6()
	end
	local value = v7
	if p3 then
		local stop = v2.watch(p3)
		value = function()
			stop()
			p4()
			p5()
			p6()
			v1[p3] = nil
		end
		v1[p3] = value
	end
	return value
end
function v2.watch(p8)
	return function()
		table.insert(v1, "stop " .. p8)
	end
end
local function say(text)
	return function()
		table.insert(v1, text)
	end
end
v2.fetch(nil, say("a"), say("b"), say("c"))()
v2.fetch("x", say("d"), say("e"), say("f"))()
print(table.concat(v1, ","), v1.x)
