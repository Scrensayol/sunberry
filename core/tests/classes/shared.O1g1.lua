local v1 = 0
local class Pool
	public items
	private _field1
	function __init(self)
		self.items = {}
		self._field1 = {}
		v1 += 1
	end
	private function _make(kind)
		return {kind = kind}
	end
	function get(self, kind2)
		local v2 = table.remove(self._field1)
		if v2 then
			v2.kind = kind2
			return v2
		end
		if #self.items >= 3 then
			return nil
		end
		local v3 = Pool._make(kind2)
		self.items[#self.items + 1] = v3
		return v3
	end
	function put(self, p4)
		table.insert(self._field1, p4)
	end
end
local v5 = Pool()
local v6 = v5:get("a")
v5:get("b")
v5:get("c")
print(v5:get("d"), #v5.items)
v5:put(v6)
print(v5:get("e").kind, v1)
local class Empty
end
print(Empty ~= nil)
