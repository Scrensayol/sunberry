local class Box
	private _items
	private _count
	public limit
	function __init(self, limit)
		self._items = {}
		self._count = 0
		self.limit = limit
	end
	private function _full(self)
		return self._count >= self.limit
	end
	private function _log(...)
		print("log", ...)
	end
	function add(self, ...)
		for _, v in { ... } do
			if self:_full() then
				Box._log("full at", v)
				return false, v
			elseif v == nil then
				continue
			end
			self._count += 1
			self._items[self._count] = v
		end
		return true
	end
	function merge(self, other)
		for i = 1, other._count do
			local item = other._items[i]
			if not self:_full() then
				self:add(item)
			end
		end
		return self._count + other._count, if self:_full() then "full" else "room"
	end
	function raw(self, t)
		return t["_items"], t["_other"]
	end
	function drain(self)
		while self._count > 0 do
			local v = table.remove(self._items)
			self._count -= 1
			if v == "stop" then
				break
			end
			print(v)
		end
		repeat
			self._count = 0
			local done = self._count == 0
		until done
	end
end
local a, b = Box(3), Box(2)
print(a:add(1, 2))
print(b:add("stop", "x", "y"))
print(a:merge(b))
print(a:raw({ _items = "plain", _other = 2 }))
a:drain()
print(a:merge(b))
