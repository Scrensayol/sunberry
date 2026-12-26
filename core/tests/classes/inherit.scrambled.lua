local open class Animal
	public name
	function __init(self, name)
		self.name = name
	end
	function speak(self)
		return self.name .. " makes a sound"
	end
	function kind()
		return "animal"
	end
end
local class Dog extends Animal
	public tricks
	function __init(self, name2)
		self.name = name2
		self.tricks = 0
	end
	function speak(p1)
		return p1.name .. " barks"
	end
	function learn(self)
		self.tricks += 1
		return self
	end
end
local v2 = {Animal("cat"), Dog("rex"):learn():learn()}
for _, v in v2 do
	print(v:speak(), v.name)
end
print(v2[2].tricks, Animal.kind())
