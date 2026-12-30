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
			elseif v == nil then
				continue
			end
			self._field2 += 1
			self._field1[self._field2] = v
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
		local out = self._field2 + p1._field2
		if self:_full() then
			return out, "full"
		end
		return out, "room"
	end
	function raw(_, p3)
		return p3["_items"], p3["_other"]
	end
	function drain(self)
		while self._field2 > 0 do
			local action = table.remove(self._field1)
			self._field2 -= 1
			if action == "stop" then
				break
			end
			print(action)
		end
		repeat
			self._field2 = 0
			local v4 = self._field2 == 0
		until v4
	end
end
local box, remoteEvent = Box(3), Box(2)
print(box:add(1, 2))
print(remoteEvent:add("stop", "x", "y"))
print(box:merge(remoteEvent))
print(box:raw({_items = "plain", _other = 2}))
box:drain()
print(box:merge(remoteEvent))
