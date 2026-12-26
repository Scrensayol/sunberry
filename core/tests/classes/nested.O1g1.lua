local function build(p1)
	local class Outer
		public tag
		private _field1
		function __init(self, _field1)
			self._field1 = _field1
			self.tag = p1
		end
		function inner(self)
			local class Inner
				private _field2
				function __init(self, _field2)
					self._field2 = _field2
				end
				function sum(self, p2)
					return self._field2 + p2._field1 + 10
				end
				private function _hidden(self)
					return self._field2 * 2
				end
				function twice(self)
					return self:_hidden()
				end
			end
			return Inner(self._field1 + 1)
		end
		function each(self, callback)
			for i = 1, 2 do
				callback(function()
					self._field1 += i
					return self._field1
				end)
			end
		end
	end
	return Outer
end
local v3 = build("a")
local v4 = build("b")
local v5 = v3(5)
local v6 = v5:inner()
print(v5.tag, v4(1).tag, v6:sum(v5), v6:twice(), v3 == v4)
v5:each(function(callback2)
	print(callback2())
end)
