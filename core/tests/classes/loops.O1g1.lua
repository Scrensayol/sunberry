local v1 = {}
for i = 1, 3 do
	local class Item
		public n
		function __init(self, p2)
			self.n = p2 * i
		end
		function get(self)
			return self.n, i
		end
	end
	v1[i] = Item
end
for _, v in v1 do
	print(v(2):get())
end
if #v1 > 2 then
	class Picked
		public x
	end
else
	class Picked
		public y
	end
end
print(Picked({x = 4}).x)
