-- types nobody wrote, from what's done with each parameter
local M = {}
function M.wait(seconds, done)
	if seconds > 5 then
		return done()
	end
	return seconds % 2
end
function M.shout(text)
	text = text or "nothing"
	return text:upper()
end
function M.either(value)
	if value == 5 then
		return value
	end
	return value:upper()
end
function M.paint(part)
	if game then
		return part:FindFirstChild("Paint")
	end
	return part:GetChildren()
end
function M.swap(object, key, value)
	object[key] = value
end
return M
