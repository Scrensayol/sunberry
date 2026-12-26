local function build(kind)
	local class Outer
		public tag
		private _field1
		function __init(self, v)
			self._field1 = v
			self.tag = kind
		end
		function inner(self)
			local class Inner
				private _field2
				function __init(self, w)
					self._field2 = w
				end
				function sum(self, outer)
					return self._field2 + outer._field1 + 10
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
		function each(self, f)
			for i = 1, 2 do
				local v1 = f
				v1(function()
					self._field1 += i
					return self._field1
				end)
			end
		end
	end
	return Outer
end
local A = build("a")
local B = build("b")
local a = A(5)
local inner = a:inner()
print(a.tag, B(1).tag, inner:sum(a), inner:twice(), A == B)
a:each(function(g)
	print(g())
end)
