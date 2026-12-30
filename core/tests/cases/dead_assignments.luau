-- assignments nothing reads afterwards, where the register was reused or released
function M.a(v, w)
	local x = v:Get(w)
	print(x)
	if not v.fine then
		x = 0
	end
	if w then
		w = nil
		x = print(1)
	end
end

local function one_line(v, w)
	local x = v:Get(w)
	print(x)
	if not v.fine then x = 0 end
end

-- a new local in a finished variable's register is not an assignment to that variable
local function keeps_new_local(v, c)
	local vector3 = v:Get(1)
	print(vector3)
	local x = nil
	if c then
		x = 1
	end
	print(x)
end

M.one_line = one_line
M.keeps_new_local = keeps_new_local
