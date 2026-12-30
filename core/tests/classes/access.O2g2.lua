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
	function merge(self, other)
		for i = 1, other._field2 do
			local item = other._field1[i]
			if not self:_full() then
				self:add(item)
			end
		end
		local result = self._field2 + other._field2
		if self:_full() then
			return result, "full"
		end
		return result, "room"
	end
	function raw(self, t)
		return t["_items"], t["_other"]
	end
	function drain(self)
		while self._field2 > 0 do
			local v = table.remove(self._field1)
			self._field2 -= 1
			if v == "stop" then
				break
			end
			print(v)
		end
		repeat
			self._field2 = 0
			local done = self._field2 == 0
		until done
	end
end
local a = Box(3)
local b = Box(2)
print(a:add(1, 2))
print(b:add("stop", "x", "y"))
print(a:merge(b))
print(a:raw({_items = "plain", _other = 2}))
a:drain()
print(a:merge(b))
