local v1 = {}
local v2 = {}
function v2.fetch(url, p3, p4, p5)
	local v6 = function()
		p3()
		p4()
		p5()
	end
	local v7 = v6
	if url then
		local stop = v2.watch(url)
		v7 = function()
			stop()
			p3()
			p4()
			p5()
			v1[url] = nil
		end
		v1[url] = v7
	end
	return v7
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
