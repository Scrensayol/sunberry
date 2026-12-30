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
	function get(self, kind)
		local removeResult = table.remove(self._field1)
		if removeResult then
			removeResult.kind = kind
			return removeResult
		end
		if #self.items >= 3 then
			return nil
		end
		local pool = Pool._make(kind)
		self.items[#self.items + 1] = pool
		return pool
	end
	function put(self, p2)
		table.insert(self._field1, p2)
	end
end
local pool = Pool()
local v3 = pool:get("a")
pool:get("b")
pool:get("c")
print(pool:get("d"), #pool.items)
pool:put(v3)
print(pool:get("e").kind, v1)
local class Empty
end
print(Empty ~= nil)
