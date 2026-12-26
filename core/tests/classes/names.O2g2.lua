local count = 0
local class Node
	public value
	public next
	function new(value, next)
		count += 1
		return Node({value = value, next = next})
	end
	function chain(self, value2)
		return Node.new(value2, self)
	end
	function walk(self, f)
		local at = self
		while at do
			f(at.value)
			at = at.next
		end
	end
	function __concat(a, b)
		return (if type(a) == "string" then a else a.value) .. (if type(b) == "string" then b else b.value)
	end
end
local n = Node.new("a"):chain("b"):chain("c")
n:walk(print)
print(n .. "!", "?" .. n, count)
local function make(t)
	return Node(t)
end
print(make({value = 9}).value)
local class open
	public class
end
print(open({class = 3}).class)
local class Fixed
	public a
	public b
	function two()
		return 1, 2
	end
end
print(Fixed.two())
print(select("#", Fixed({a = {}, b = tostring}).b(3)))
