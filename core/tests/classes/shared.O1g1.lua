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
		local item = Pool._make(kind)
		self.items[#self.items + 1] = item
		return item
	end
	function put(self, x)
		table.insert(self._field1, x)
	end
end
local poolResult = Pool()
local v2 = poolResult:get("a")
poolResult:get("b")
poolResult:get("c")
print(poolResult:get("d"), #poolResult.items)
poolResult:put(v2)
print(poolResult:get("e").kind, v1)
local class Empty
end
print(Empty ~= nil)
