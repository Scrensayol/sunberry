local v1 = 0
local class Node
	public value
	public next
	function new(value, next)
		v1 += 1
		return Node({value = value, next = next})
	end
	function chain(p2, p3)
		return Node.new(p3, p2)
	end
	function walk(p4, callback)
		local next2 = p4
		while next2 do
			callback(next2.value)
			next2 = next2.next
		end
	end
	function __concat(self, p5)
		return (if type(self) == "string" then self else self.value) .. (if type(p5) == "string" then p5 else p5.value)
	end
end
local v6 = Node.new("a"):chain("b"):chain("c")
v6:walk(print)
print(v6 .. "!", "?" .. v6, v1)
local function make(p7)
	return Node(p7)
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
