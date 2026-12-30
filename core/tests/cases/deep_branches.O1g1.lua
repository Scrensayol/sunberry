local i = tonumber("3")
local v1 = {}
if i + 0 > 0 then
	table.insert(v1, 0)
	if i + 1 > 1 then
		table.insert(v1, 1)
		if i + 2 > 2 then
			table.insert(v1, 2)
			if i + 3 > 3 then
				table.insert(v1, 3)
				if i + 4 > 4 then
					table.insert(v1, 4)
					if i + 5 > 0 then
						table.insert(v1, 5)
						if i + 6 > 1 then
							table.insert(v1, 6)
							if i + 7 > 2 then
								table.insert(v1, 7)
								if i + 8 > 3 then
									table.insert(v1, 8)
									if i + 9 > 4 then
										table.insert(v1, 9)
										if i + 10 > 0 then
											table.insert(v1, 10)
											if i + 11 > 1 then
												table.insert(v1, 11)
												if i + 12 > 2 then
													table.insert(v1, 12)
													if i + 13 > 3 then
														table.insert(v1, 13)
														if i + 14 > 4 then
															table.insert(v1, 14)
															if i + 15 > 0 then
																table.insert(v1, 15)
																if i + 16 > 1 then
																	table.insert(v1, 16)
																	if i + 17 > 2 then
																		table.insert(v1, 17)
																		if i + 18 > 3 then
																			table.insert(v1, 18)
																			if i + 19 > 4 then
																				table.insert(v1, 19)
																				if i + 20 > 0 then
																					table.insert(v1, 20)
																					if i + 21 > 1 then
																						table.insert(v1, 21)
																						if i + 22 > 2 then
																							table.insert(v1, 22)
																							if i + 23 > 3 then
																								table.insert(v1, 23)
																								if i + 24 > 4 then
																									table.insert(v1, 24)
																									if i + 25 > 0 then
																										table.insert(v1, 25)
																										if i + 26 > 1 then
																											table.insert(v1, 26)
																											if i + 27 > 2 then
																												table.insert(v1, 27)
																												if i + 28 > 3 then
																													table.insert(v1, 28)
																													if i + 29 > 4 then
																														table.insert(v1, 29)
																														if i + 30 > 0 then
																															table.insert(v1, 30)
																															if i + 31 > 1 then
																																table.insert(v1, 31)
																																if i + 32 > 2 then
																																	table.insert(v1, 32)
																																	if i + 33 > 3 then
																																		table.insert(v1, 33)
																																		if i + 34 > 4 then
																																			table.insert(v1, 34)
																																			if i + 35 > 0 then
																																				table.insert(v1, 35)
																																				if i + 36 > 1 then
																																					table.insert(v1, 36)
																																					if i + 37 > 2 then
																																						table.insert(v1, 37)
																																						if i + 38 > 3 then
																																							table.insert(v1, 38)
																																							if i + 39 > 4 then
																																								table.insert(v1, 39)
																																							else
																																								table.insert(v1, -39)
																																							end
																																						else
																																							table.insert(v1, -38)
																																						end
																																					else
																																						table.insert(v1, -37)
																																					end
																																				else
																																					table.insert(v1, -36)
																																				end
																																			else
																																				table.insert(v1, -35)
																																			end
																																		else
																																			table.insert(v1, -34)
																																		end
																																	else
																																		table.insert(v1, -33)
																																	end
																																else
																																	table.insert(v1, -32)
																																end
																															else
																																table.insert(v1, -31)
																															end
																														else
																															table.insert(v1, -30)
																														end
																													else
																														table.insert(v1, -29)
																													end
																												else
																													table.insert(v1, -28)
																												end
																											else
																												table.insert(v1, -27)
																											end
																										else
																											table.insert(v1, -26)
																										end
																									else
																										table.insert(v1, -25)
																									end
																								else
																									table.insert(v1, -24)
																								end
																							else
																								table.insert(v1, -23)
																							end
																						else
																							table.insert(v1, -22)
																						end
																					else
																						table.insert(v1, -21)
																					end
																				else
																					table.insert(v1, -20)
																				end
																			else
																				table.insert(v1, -19)
																			end
																		else
																			table.insert(v1, -18)
																		end
																	else
																		table.insert(v1, -17)
																	end
																else
																	table.insert(v1, -16)
																end
															else
																table.insert(v1, -15)
															end
														else
															table.insert(v1, -14)
														end
													else
														table.insert(v1, -13)
													end
												else
													table.insert(v1, -12)
												end
											else
												table.insert(v1, -11)
											end
										else
											table.insert(v1, -10)
										end
									else
										table.insert(v1, -9)
									end
								else
									table.insert(v1, -8)
								end
							else
								table.insert(v1, -7)
							end
						else
							table.insert(v1, -6)
						end
					else
						table.insert(v1, -5)
					end
				else
					table.insert(v1, -4)
				end
			else
				table.insert(v1, -3)
			end
		else
			table.insert(v1, -2)
		end
	else
		table.insert(v1, -1)
	end
else
	table.insert(v1, -0)
end
print(#v1, v1[1], v1[#v1])
local v2 = 0
if (i + 0) % 2 == 0 then
	v2 += 0
elseif i > 0 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 1) % 3 == 0 then
	v2 += 1
elseif i > 1 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 2) % 4 == 0 then
	v2 += 2
elseif i > 2 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 3) % 5 == 0 then
	v2 += 3
elseif i > 3 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 4) % 6 == 0 then
	v2 += 4
elseif i > 4 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 5) % 7 == 0 then
	v2 += 5
elseif i > 5 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 6) % 8 == 0 then
	v2 += 6
elseif i > 6 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 7) % 2 == 0 then
	v2 += 7
elseif i > 7 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 8) % 3 == 0 then
	v2 += 8
elseif i > 8 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 9) % 4 == 0 then
	v2 += 9
elseif i > 9 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 10) % 5 == 0 then
	v2 += 10
elseif i > 10 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 11) % 6 == 0 then
	v2 += 11
elseif i > 11 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 12) % 7 == 0 then
	v2 += 12
elseif i > 12 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 13) % 8 == 0 then
	v2 += 13
elseif i > 0 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 14) % 2 == 0 then
	v2 += 14
elseif i > 1 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 15) % 3 == 0 then
	v2 += 15
elseif i > 2 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 16) % 4 == 0 then
	v2 += 16
elseif i > 3 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 17) % 5 == 0 then
	v2 += 17
elseif i > 4 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 18) % 6 == 0 then
	v2 += 18
elseif i > 5 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 19) % 7 == 0 then
	v2 += 19
elseif i > 6 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 20) % 8 == 0 then
	v2 += 20
elseif i > 7 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 21) % 2 == 0 then
	v2 += 21
elseif i > 8 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 22) % 3 == 0 then
	v2 += 22
elseif i > 9 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 23) % 4 == 0 then
	v2 += 23
elseif i > 10 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 24) % 5 == 0 then
	v2 += 24
elseif i > 11 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 25) % 6 == 0 then
	v2 += 25
elseif i > 12 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 26) % 7 == 0 then
	v2 += 26
elseif i > 0 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 27) % 8 == 0 then
	v2 += 27
elseif i > 1 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 28) % 2 == 0 then
	v2 += 28
elseif i > 2 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 29) % 3 == 0 then
	v2 += 29
elseif i > 3 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 30) % 4 == 0 then
	v2 += 30
elseif i > 4 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 31) % 5 == 0 then
	v2 += 31
elseif i > 5 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 32) % 6 == 0 then
	v2 += 32
elseif i > 6 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 33) % 7 == 0 then
	v2 += 33
elseif i > 7 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 34) % 8 == 0 then
	v2 += 34
elseif i > 8 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 35) % 2 == 0 then
	v2 += 35
elseif i > 9 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 36) % 3 == 0 then
	v2 += 36
elseif i > 10 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 37) % 4 == 0 then
	v2 += 37
elseif i > 11 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 38) % 5 == 0 then
	v2 += 38
elseif i > 12 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 39) % 6 == 0 then
	v2 += 39
elseif i > 0 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 40) % 7 == 0 then
	v2 += 40
elseif i > 1 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 41) % 8 == 0 then
	v2 += 41
elseif i > 2 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 42) % 2 == 0 then
	v2 += 42
elseif i > 3 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 43) % 3 == 0 then
	v2 += 43
elseif i > 4 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 44) % 4 == 0 then
	v2 += 44
elseif i > 5 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 45) % 5 == 0 then
	v2 += 45
elseif i > 6 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 46) % 6 == 0 then
	v2 += 46
elseif i > 7 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 47) % 7 == 0 then
	v2 += 47
elseif i > 8 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 48) % 8 == 0 then
	v2 += 48
elseif i > 9 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 49) % 2 == 0 then
	v2 += 49
elseif i > 10 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 50) % 3 == 0 then
	v2 += 50
elseif i > 11 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 51) % 4 == 0 then
	v2 += 51
elseif i > 12 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 52) % 5 == 0 then
	v2 += 52
elseif i > 0 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 53) % 6 == 0 then
	v2 += 53
elseif i > 1 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 54) % 7 == 0 then
	v2 += 54
elseif i > 2 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 55) % 8 == 0 then
	v2 += 55
elseif i > 3 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 56) % 2 == 0 then
	v2 += 56
elseif i > 4 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 57) % 3 == 0 then
	v2 += 57
elseif i > 5 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 58) % 4 == 0 then
	v2 += 58
elseif i > 6 then
	v2 -= 1
else
	v2 *= 2
end
if (i + 59) % 5 == 0 then
	v2 += 59
elseif i > 7 then
	v2 -= 1
else
	v2 *= 2
end
print(v2)
local v3 = 0
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
if i == 0 then
	v3 += 1
end
if i == 1 then
	v3 += 1
end
if i == 2 then
	v3 += 1
end
if i == 3 then
	v3 += 1
end
print(v3)
