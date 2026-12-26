local count = 0
local LIMIT = 3
local class Pool
	public items
	private _free
	function __init(self)
		self.items = {}
		self._free = {}
		count += 1
	end
	private function _make(kind)
		return { kind = kind }
	end
	function get(self, kind)
		local found = table.remove(self._free)
		if found then
			found.kind = kind
			return found
		end
		if #self.items >= LIMIT then
			return nil
		end
		local item = Pool._make(kind)
		self.items[#self.items + 1] = item
		return item
	end
	function put(self, item)
		table.insert(self._free, item)
	end
end
local p = Pool()
local a = p:get("a")
p:get("b")
p:get("c")
print(p:get("d"), #p.items)
p:put(a)
print(p:get("e").kind, count)
do
	local class Empty
	end
	print(Empty ~= nil)
end
