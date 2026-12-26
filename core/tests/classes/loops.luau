local made = {}
for i = 1, 3 do
	local class Item
		public n
		function __init(self, n)
			self.n = n * i
		end
		function get(self)
			return self.n, i
		end
	end
	made[i] = Item
end
for i, cls in made do
	print(cls(2):get())
end
if #made > 2 then
	class Picked
		public x
	end
else
	class Picked
		public y
	end
end
print(Picked { x = 4 }.x)
