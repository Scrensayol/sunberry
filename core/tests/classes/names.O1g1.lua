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
		local next = p4
		while next do
			callback(next.value)
			next = next.next
		end
	end
	function __concat(self, other)
		return (if type(self) == "string" then self else self.value) .. (if type(other) == "string" then other else other.value)
	end
end
local chain = Node.new("a"):chain("b"):chain("c")
chain:walk(print)
print(chain .. "!", "?" .. chain, v1)
local function make(p5)
	return Node(p5)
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
