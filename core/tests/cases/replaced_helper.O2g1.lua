local v1 = {}
local v2 = {}
function v2.fetch(p3, p4, p5, p6)
	local v7 = function()
		p4()
		p5()
		p6()
	end
	local v8 = v7
	if p3 then
		local v9 = v2.watch(p3)
		v8 = function()
			v9()
			p4()
			p5()
			p6()
			v1[p3] = nil
		end
		v1[p3] = v8
	end
	return v8
end
function v2.watch(p10)
	return function()
		table.insert(v1, "stop " .. p10)
	end
end
local function say(p11)
	return function()
		table.insert(v1, p11)
	end
end
v2.fetch(nil, say("a"), say("b"), say("c"))()
v2.fetch("x", say("d"), say("e"), say("f"))()
print(table.concat(v1, ","), v1.x)
