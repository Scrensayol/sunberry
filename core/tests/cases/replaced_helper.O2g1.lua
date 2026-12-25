local v1 = {}
local v2 = {}
function v2.fetch(p3, p4, p5, p6)
	local v7 = function()
		p4()
		p5()
		p6()
	end
	if p3 then
		local v8 = v2.watch(p3)
		v7 = function()
			v8()
			p4()
			p5()
			p6()
			v1[p3] = nil
		end
		v1[p3] = v7
	end
	return v7
end
function v2.watch(p9)
	return function()
		table.insert(v1, "stop " .. p9)
	end
end
local function say(p10)
	return function()
		table.insert(v1, p10)
	end
end
v2.fetch(nil, say("a"), say("b"), (say("c")))()
v2.fetch("x", say("d"), say("e"), (say("f")))()
print(table.concat(v1, ","), v1.x)
