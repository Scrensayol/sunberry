local function build(kind)
	local BASE = 10
	local class Outer
		private _v
		public tag
		function __init(self, v)
			self._v = v
			self.tag = kind
		end
		function inner(self)
			local class Inner
				private _w
				function __init(self, w)
					self._w = w
				end
				function sum(self, outer)
					return self._w + outer._v + BASE
				end
				private function _hidden(self)
					return self._w * 2
				end
				function twice(self)
					return self:_hidden()
				end
			end
			return Inner(self._v + 1)
		end
		function each(self, f)
			for i = 1, 2 do
				f(function()
					self._v += i
					return self._v
				end)
			end
		end
	end
	return Outer
end
local A, B = build("a"), build("b")
local a = A(5)
local inner = a:inner()
print(a.tag, B(1).tag, inner:sum(a), inner:twice(), A == B)
a:each(function(g) print(g()) end)
