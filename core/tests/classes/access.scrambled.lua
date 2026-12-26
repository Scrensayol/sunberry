local class Box
	public limit
	private _field1
	private _field2
	function __init(self, limit)
		self._field1 = {}
		self._field2 = 0
		self.limit = limit
	end
	private function _full(self)
		return self._field2 >= self.limit
	end
	private function _log(...)
		print("log", ...)
	end
	function add(self, ...)
		for _, v in {...} do
			if self:_full() then
				Box._log("full at", v)
				return false, v
			end
			if v ~= nil then
				self._field2 += 1
				self._field1[self._field2] = v
			end
		end
		return true
	end
	function merge(self, p1)
		for i = 1, p1._field2 do
			local v2 = p1._field1[i]
			if not self:_full() then
				self:add(v2)
			end
		end
		local v3 = self._field2 + p1._field2
		if self:_full() then
			return v3, "full"
		end
		return v3, "room"
	end
	function raw(_, p4)
		return p4["_items"], p4["_other"]
	end
	function drain(self)
		while self._field2 > 0 do
			local v5 = table.remove(self._field1)
			self._field2 -= 1
			if v5 == "stop" then
				break
			end
			print(v5)
		end
		repeat
			self._field2 = 0
		until self._field2 == 0
	end
end
local v6 = Box(3)
local v7 = Box(2)
print(v6:add(1, 2))
print(v7:add("stop", "x", "y"))
print(v6:merge(v7))
print(v6:raw({_items = "plain", _other = 2}))
v6:drain()
print(v6:merge(v7))
