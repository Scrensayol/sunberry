local function build(tag)
	local class Outer
		public tag
		private _field1
		function __init(self, _field1)
			self._field1 = _field1
			self.tag = tag
		end
		function inner(self)
			local class Inner
				private _field2
				function __init(self, _field2)
					self._field2 = _field2
				end
				function sum(self, p1)
					return self._field2 + p1._field1 + 10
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
local buildResult, buildResult2 = build("a"), build("b")
local v2 = buildResult(5)
local inner = v2:inner()
print(v2.tag, buildResult2(1).tag, inner:sum(v2), inner:twice(), buildResult == buildResult2)
v2:each(function(callback)
	print(callback())
end)
