local count = 0
local class Pool
	public items
	private _field1
	function __init(self)
		self.items = {}
		self._field1 = {}
		count += 1
	end
	private function _make(kind)
		return {kind = kind}
	end
	function get(self, kind2)
		local found = table.remove(self._field1)
		if found then
			found.kind = kind2
			return found
		end
		if #self.items >= 3 then
			return nil
		end
		local item = Pool._make(kind2)
		self.items[#self.items + 1] = item
		return item
	end
	function put(self, item2)
		table.insert(self._field1, item2)
	end
end
local p = Pool()
local a = p:get("a")
p:get("b")
p:get("c")
print(p:get("d"), #p.items)
p:put(a)
print(p:get("e").kind, count)
local class Empty
end
print(Empty ~= nil)
