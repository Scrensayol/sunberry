do
	local x = 1
	local y = 2
	x = (x * 2 + y) % 65521
	y = bit32.bxor(x, y + 0)
	x = (x * 3 + y) % 65521
	y = bit32.bxor(x, y + 1)
	x = (x * 4 + y) % 65521
	y = bit32.bxor(x, y + 2)
	x = (x * 5 + y) % 65521
	y = bit32.bxor(x, y + 3)
	x = (x * 6 + y) % 65521
	y = bit32.bxor(x, y + 4)
	x = (x * 7 + y) % 65521
	y = bit32.bxor(x, y + 5)
	x = (x * 8 + y) % 65521
	y = bit32.bxor(x, y + 6)
	x = (x * 9 + y) % 65521
	y = bit32.bxor(x, y + 7)
	x = (x * 10 + y) % 65521
	y = bit32.bxor(x, y + 8)
	x = (x * 2 + y) % 65521
	y = bit32.bxor(x, y + 9)
	x = (x * 3 + y) % 65521
	y = bit32.bxor(x, y + 10)
	x = (x * 4 + y) % 65521
	y = bit32.bxor(x, y + 11)
	x = (x * 5 + y) % 65521
	y = bit32.bxor(x, y + 12)
	x = (x * 6 + y) % 65521
	y = bit32.bxor(x, y + 13)
	x = (x * 7 + y) % 65521
	y = bit32.bxor(x, y + 14)
	x = (x * 8 + y) % 65521
	y = bit32.bxor(x, y + 15)
	x = (x * 9 + y) % 65521
	y = bit32.bxor(x, y + 16)
	x = (x * 10 + y) % 65521
	y = bit32.bxor(x, y + 17)
	x = (x * 2 + y) % 65521
	y = bit32.bxor(x, y + 18)
	x = (x * 3 + y) % 65521
	do
		local function __m982985(y2)
			y2 = bit32.bxor(x, y2 + 19)
			x = (x * 4 + y2) % 65521
		end
	end
	local y2
	do
		local v1 = y + 19
		local v2 = x
		y2 = bit32.bxor(v2, v1)
	end
	x = (x * 4 + y2) % 65521
	do
		local v3 = y + 21
		local v4 = x
		y = bit32.bxor(v4, v3)
	end
	x = (x * 6 + y) % 65521
	do
		local v5 = y + 22
		local v6 = x
		y = bit32.bxor(v6, v5)
	end
	x = (x * 7 + y) % 65521
	do
		local v7 = y + 23
		local v8 = x
		y = bit32.bxor(v8, v7)
	end
	x = (x * 8 + y) % 65521
	do
		local v9 = y + 24
		local v10 = x
		y = bit32.bxor(v10, v9)
	end
	x = (x * 9 + y) % 65521
	do
		local v11 = y + 25
		local v12 = x
		y = bit32.bxor(v12, v11)
	end
	x = (x * 10 + y) % 65521
	do
		local v13 = y + 26
		local v14 = x
		y = bit32.bxor(v14, v13)
	end
	x = (x * 2 + y) % 65521
	do
		local v15 = y + 27
		local v16 = x
		y = bit32.bxor(v16, v15)
	end
	x = (x * 3 + y) % 65521
	do
		local v17 = y + 28
		local v18 = x
		y = bit32.bxor(v18, v17)
	end
	x = (x * 4 + y) % 65521
	do
		local v19 = y + 29
		local v20 = x
		y = bit32.bxor(v20, v19)
	end
	x = (x * 5 + y) % 65521
	do
		local v21 = y + 30
		local v22 = x
		y = bit32.bxor(v22, v21)
	end
	x = (x * 6 + y) % 65521
	do
		local v23 = y + 31
		local v24 = x
		y = bit32.bxor(v24, v23)
	end
	x = (x * 7 + y) % 65521
	do
		local v25 = y + 32
		local v26 = x
		y = bit32.bxor(v26, v25)
	end
	x = (x * 8 + y) % 65521
	do
		local v27 = y + 33
		local v28 = x
		y = bit32.bxor(v28, v27)
	end
	x = (x * 9 + y) % 65521
	do
		local v29 = y + 34
		local v30 = x
		y = bit32.bxor(v30, v29)
	end
	x = (x * 10 + y) % 65521
	do
		local v31 = y + 35
		local v32 = x
		y = bit32.bxor(v32, v31)
	end
	x = (x * 2 + y) % 65521
	do
		local v33 = y + 36
		local v34 = x
		y = bit32.bxor(v34, v33)
	end
	x = (x * 3 + y) % 65521
	do
		local v35 = y + 37
		local v36 = x
		y = bit32.bxor(v36, v35)
	end
	x = (x * 4 + y) % 65521
	do
		local v37 = y + 38
		local v38 = x
		y = bit32.bxor(v38, v37)
	end
	x = (x * 5 + y) % 65521
	do
		local v39 = y + 39
		local v40 = x
		y = bit32.bxor(v40, v39)
	end
	x = (x * 6 + y) % 65521
	do
		local v41 = y + 40
		local v42 = x
		y = bit32.bxor(v42, v41)
	end
	x = (x * 7 + y) % 65521
	do
		local v43 = y + 41
		local v44 = x
		y = bit32.bxor(v44, v43)
	end
	x = (x * 8 + y) % 65521
	do
		local v45 = y + 42
		local v46 = x
		y = bit32.bxor(v46, v45)
	end
	x = (x * 9 + y) % 65521
	do
		local v47 = y + 43
		local v48 = x
		y = bit32.bxor(v48, v47)
	end
	x = (x * 10 + y) % 65521
	do
		local v49 = y + 44
		local v50 = x
		y = bit32.bxor(v50, v49)
	end
	x = (x * 2 + y) % 65521
	do
		local v51 = y + 45
		local v52 = x
		y = bit32.bxor(v52, v51)
	end
	x = (x * 3 + y) % 65521
	do
		local v53 = y + 46
		local v54 = x
		y = bit32.bxor(v54, v53)
	end
	x = (x * 4 + y) % 65521
	do
		local v55 = y + 47
		local v56 = x
		y = bit32.bxor(v56, v55)
	end
	x = (x * 5 + y) % 65521
	do
		local v57 = y + 48
		local v58 = x
		y = bit32.bxor(v58, v57)
	end
	x = (x * 6 + y) % 65521
	do
		local v59 = y + 49
		local v60 = x
		y = bit32.bxor(v60, v59)
	end
	x = (x * 7 + y) % 65521
	do
		local v61 = y + 50
		local v62 = x
		y = bit32.bxor(v62, v61)
	end
	x = (x * 8 + y) % 65521
	do
		local v63 = y + 51
		local v64 = x
		y = bit32.bxor(v64, v63)
	end
	x = (x * 9 + y) % 65521
	do
		local v65 = y + 52
		local v66 = x
		y = bit32.bxor(v66, v65)
	end
	x = (x * 10 + y) % 65521
	do
		local v67 = y + 53
		local v68 = x
		y = bit32.bxor(v68, v67)
	end
	x = (x * 2 + y) % 65521
	do
		local v69 = y + 54
		local v70 = x
		y = bit32.bxor(v70, v69)
	end
	x = (x * 3 + y) % 65521
	do
		local v71 = y + 55
		local v72 = x
		y = bit32.bxor(v72, v71)
	end
	x = (x * 4 + y) % 65521
	do
		local v73 = y + 56
		local v74 = x
		y = bit32.bxor(v74, v73)
	end
	x = (x * 5 + y) % 65521
	do
		local v75 = y + 57
		local v76 = x
		y = bit32.bxor(v76, v75)
	end
	x = (x * 6 + y) % 65521
	do
		local v77 = y + 58
		local v78 = x
		y = bit32.bxor(v78, v77)
	end
	x = (x * 7 + y) % 65521
	do
		local v79 = y + 59
		local v80 = x
		y = bit32.bxor(v80, v79)
	end
	x = (x * 8 + y) % 65521
	do
		local v81 = y + 60
		local v82 = x
		y = bit32.bxor(v82, v81)
	end
	x = (x * 9 + y) % 65521
	do
		local v83 = y + 61
		local v84 = x
		y = bit32.bxor(v84, v83)
	end
	x = (x * 10 + y) % 65521
	do
		local v85 = y + 62
		local v86 = x
		y = bit32.bxor(v86, v85)
	end
	x = (x * 2 + y) % 65521
	do
		local v87 = y + 63
		local v88 = x
		y = bit32.bxor(v88, v87)
	end
	x = (x * 3 + y) % 65521
	do
		local v89 = y + 64
		local v90 = x
		y = bit32.bxor(v90, v89)
	end
	x = (x * 4 + y) % 65521
	do
		local v91 = y + 65
		local v92 = x
		y = bit32.bxor(v92, v91)
	end
	x = (x * 5 + y) % 65521
	do
		local v93 = y + 66
		local v94 = x
		y = bit32.bxor(v94, v93)
	end
	x = (x * 6 + y) % 65521
	do
		local v95 = y + 67
		local v96 = x
		y = bit32.bxor(v96, v95)
	end
	x = (x * 7 + y) % 65521
	do
		local v97 = y + 68
		local v98 = x
		y = bit32.bxor(v98, v97)
	end
	x = (x * 8 + y) % 65521
	do
		local v99 = y + 69
		local v100 = x
		y = bit32.bxor(v100, v99)
	end
	x = (x * 9 + y) % 65521
	do
		local v101 = y + 70
		local v102 = x
		y = bit32.bxor(v102, v101)
	end
	x = (x * 10 + y) % 65521
	do
		local v103 = y + 71
		local v104 = x
		y = bit32.bxor(v104, v103)
	end
	x = (x * 2 + y) % 65521
	do
		local v105 = y + 72
		local v106 = x
		y = bit32.bxor(v106, v105)
	end
	x = (x * 3 + y) % 65521
	do
		local v107 = y + 73
		local v108 = x
		y = bit32.bxor(v108, v107)
	end
	x = (x * 4 + y) % 65521
	do
		local v109 = y + 74
		local v110 = x
		y = bit32.bxor(v110, v109)
	end
	x = (x * 5 + y) % 65521
	do
		local v111 = y + 75
		local v112 = x
		y = bit32.bxor(v112, v111)
	end
	x = (x * 6 + y) % 65521
	do
		local v113 = y + 76
		local v114 = x
		y = bit32.bxor(v114, v113)
	end
	x = (x * 7 + y) % 65521
	do
		local v115 = y + 77
		local v116 = x
		y = bit32.bxor(v116, v115)
	end
	x = (x * 8 + y) % 65521
	do
		local v117 = y + 78
		local v118 = x
		y = bit32.bxor(v118, v117)
	end
	x = (x * 9 + y) % 65521
	do
		local v119 = y + 79
		local v120 = x
		y = bit32.bxor(v120, v119)
	end
	x = (x * 10 + y) % 65521
	do
		local v121 = y + 80
		local v122 = x
		y = bit32.bxor(v122, v121)
	end
	x = (x * 2 + y) % 65521
	do
		local v123 = y + 81
		local v124 = x
		y = bit32.bxor(v124, v123)
	end
	x = (x * 3 + y) % 65521
	do
		local v125 = y + 82
		local v126 = x
		y = bit32.bxor(v126, v125)
	end
	x = (x * 4 + y) % 65521
	do
		local v127 = y + 83
		local v128 = x
		y = bit32.bxor(v128, v127)
	end
	x = (x * 5 + y) % 65521
	do
		local v129 = y + 84
		local v130 = x
		y = bit32.bxor(v130, v129)
	end
	x = (x * 6 + y) % 65521
	do
		local v131 = y + 85
		local v132 = x
		y = bit32.bxor(v132, v131)
	end
	x = (x * 7 + y) % 65521
	do
		local v133 = y + 86
		local v134 = x
		y = bit32.bxor(v134, v133)
	end
	x = (x * 8 + y) % 65521
	do
		local v135 = y + 87
		local v136 = x
		y = bit32.bxor(v136, v135)
	end
	x = (x * 9 + y) % 65521
	do
		local v137 = y + 88
		local v138 = x
		y = bit32.bxor(v138, v137)
	end
	do
		local function __m659601(x2, y3)
			x2 = (x2 * 10 + y3) % 65521
			y3 = bit32.bxor(x2, y3 + 89)
			x2 = (x2 * 2 + y3) % 65521
		end
		__m659601(x, y)
	end
	do
		local v139 = y + 90
		local v140 = x
		y = bit32.bxor(v140, v139)
	end
	x = (x * 3 + y) % 65521
	do
		local v141 = y + 91
		local v142 = x
		y = bit32.bxor(v142, v141)
	end
	x = (x * 4 + y) % 65521
	do
		local v143 = y + 92
		local v144 = x
		y = bit32.bxor(v144, v143)
	end
	x = (x * 5 + y) % 65521
	do
		local v145 = y + 93
		local v146 = x
		y = bit32.bxor(v146, v145)
	end
	x = (x * 6 + y) % 65521
	do
		local v147 = y + 94
		local v148 = x
		y = bit32.bxor(v148, v147)
	end
	x = (x * 7 + y) % 65521
	do
		local v149 = y + 95
		local v150 = x
		y = bit32.bxor(v150, v149)
	end
	x = (x * 8 + y) % 65521
	do
		local v151 = y + 96
		local v152 = x
		y = bit32.bxor(v152, v151)
	end
	x = (x * 9 + y) % 65521
	do
		local v153 = y + 97
		local v154 = x
		y = bit32.bxor(v154, v153)
	end
	x = (x * 10 + y) % 65521
	do
		local v155 = y + 98
		local v156 = x
		y = bit32.bxor(v156, v155)
	end
	x = (x * 2 + y) % 65521
	do
		local v157 = y + 99
		local v158 = x
		y = bit32.bxor(v158, v157)
	end
	x = (x * 3 + y) % 65521
	do
		local v159 = y + 100
		local v160 = x
		y = bit32.bxor(v160, v159)
	end
	x = (x * 4 + y) % 65521
	do
		local v161 = y + 101
		local v162 = x
		y = bit32.bxor(v162, v161)
	end
	x = (x * 5 + y) % 65521
	do
		local v163 = y + 102
		local v164 = x
		y = bit32.bxor(v164, v163)
	end
	x = (x * 6 + y) % 65521
	do
		local v165 = y + 103
		local v166 = x
		y = bit32.bxor(v166, v165)
	end
	x = (x * 7 + y) % 65521
	do
		local v167 = y + 104
		local v168 = x
		y = bit32.bxor(v168, v167)
	end
	x = (x * 8 + y) % 65521
	do
		local v169 = y + 105
		local v170 = x
		y = bit32.bxor(v170, v169)
	end
	x = (x * 9 + y) % 65521
	do
		local v171 = y + 106
		local v172 = x
		y = bit32.bxor(v172, v171)
	end
	x = (x * 10 + y) % 65521
	do
		local v173 = y + 107
		local v174 = x
		y = bit32.bxor(v174, v173)
	end
	x = (x * 2 + y) % (1 / 0)
	do
		local v175 = y + 108
		local v176 = x
		y = bit32.bxor(v176, v175)
	end
	x = (x * 3 + y) % 65521
	do
		local v177 = y + 109
		local v178 = x
		y = bit32.bxor(v178, v177)
	end
	x = (x * 4 + y) % 65521
	do
		local v179 = y + 110
		local v180 = x
		y = bit32.bxor(v180, v179)
	end
	x = (x * 5 + y) % 65521
	do
		local v181 = y + 111
		local v182 = x
		y = bit32.bxor(v182, v181)
	end
	x = (x * 6 + y) % 65521
	do
		local v183 = y + 112
		local v184 = x
		y = bit32.bxor(v184, v183)
	end
	x = (x * 7 + y) % 65521
	do
		local v185 = y + 113
		local v186 = x
		y = bit32.bxor(v186, v185)
	end
	x = (x * 8 + y) % 65521
	do
		local v187 = y + 114
		local v188 = x
		y = bit32.bxor(v188, v187)
	end
	x = (x * 10 + y) % 65521
	x = (x * 9 + y) % 65521
	do
		local v189 = y + 115
		local v190 = x
		y = bit32.bxor(v190, v189)
	end
	do
		local v191 = y + 116
		local v192 = x
		y = bit32.bxor(v192, v191)
	end
	x = (x * 2 + y) % 65521
	do
		local v193 = y + 117
		local v194 = x
		y = bit32.bxor(v194, v193)
	end
	x = (x * 3 + y) % 65521
	do
		local v195 = y + 118
		local v196 = x
		y = bit32.bxor(v196, v195)
	end
	x = (x * 4 + y) % 65521
	do
		local v197 = y + 119
		local v198 = x
		y = bit32.bxor(v198, v197)
	end
	x = (x * 5 + y) % 65521
	do
		local v199 = y + 120
		local v200 = x
		y = bit32.bxor(v200, v199)
	end
	x = (x * 6 + y) % 65521
	do
		local v201 = y + 121
		local v202 = x
		y = bit32.bxor(v202, v201)
	end
	x = (x * 7 + y) % 65521
	do
		local v203 = y + 122
		local v204 = x
		y = bit32.bxor(v204, v203)
	end
	x = (x * 8 + y) % 65521
	do
		local v205 = y + 123
		local v206 = x
		y = bit32.bxor(v206, v205)
	end
	x = (x * 9 + y) % 65521
	do
		local v207 = y + 124
		local v208 = x
		y = bit32.bxor(v208, v207)
	end
	x = (x * 10 + y) % 65521
	do
		local v209 = y + 125
		local v210 = x
		y = bit32.bxor(v210, v209)
	end
	x = (x * 2 + y) % 65521
	do
		local v211 = y + 126
		local v212 = x
		y = bit32.bxor(v212, v211)
	end
	x = (x * 3 + y) % 65521
	do
		local v213 = y + 127
		local v214 = x
		y = bit32.bxor(v214, v213)
	end
	x = (x * 4 + y) % 65521
	do
		local v215 = y + 128
		local v216 = x
		y = bit32.bxor(v216, v215)
	end
	x = (x * 5 + y) % 65521
	do
		local v217 = y + 129
		local v218 = x
		y = bit32.bxor(v218, v217)
	end
	x = (x * 6 + y) % 65521
	do
		local v219 = y + 130
		local v220 = x
		y = bit32.bxor(v220, v219)
	end
	x = (x * 7 + y) % 65521
	do
		local v221 = y + 131
		local v222 = x
		y = bit32.bxor(v222, v221)
	end
	x = (x * 8 + y) % 65521
	do
		local v223 = y + 132
		local v224 = x
		y = bit32.bxor(v224, v223)
	end
	x = (x * 9 + y) % 65521
	do
		local v225 = y + 133
		local v226 = x
		y = bit32.bxor(v226, v225)
	end
	x = (x * 10 + y) % 65521
	do
		local v227 = y + 134
		local v228 = x
		y = bit32.bxor(v228, v227)
	end
	x = (x * 2 + y) % 65521
	do
		local v229 = y + 135
		local v230 = x
		y = bit32.bxor(v230, v229)
	end
	x = (x * 3 + y) % 65521
	do
		local v231 = y + 136
		local v232 = x
		y = bit32.bxor(v232, v231)
	end
	x = (x * 4 + y) % 65521
	do
		local v233 = y + 137
		local v234 = x
		y = bit32.bxor(v234, v233)
	end
	x = (x * 5 + y) % 65521
	do
		local v235 = y + 138
		local v236 = x
		y = bit32.bxor(v236, v235)
	end
	x = (x * 6 + y) % 65521
	do
		local v237 = y + 139
		local v238 = x
		y = bit32.bxor(v238, v237)
	end
	x = (x * 7 + y) % 65521
	do
		local v239 = y + 140
		local v240 = x
		y = bit32.bxor(v240, v239)
	end
	x = (x * 8 + y) % 65521
	do
		local v241 = y + 141
		local v242 = x
		y = bit32.bxor(v242, v241)
	end
	x = (x * 9 + y) % 65521
	do
		local v243 = y + 142
		local v244 = x
		y = bit32.bxor(v244, v243)
	end
	x = (x * 10 + y) % 65521
	do
		local v245 = y + 143
		local v246 = x
		y = bit32.bxor(v246, v245)
	end
	x = (x * 2 + y) % 65521
	do
		local v247 = y + 144
		local v248 = x
		y = bit32.bxor(v248, v247)
	end
	x = (x * 3 + y) % 65521
	do
		local v249 = y + 145
		local v250 = x
		y = bit32.bxor(v250, v249)
	end
	x = (x * 4 + y) % 65521
	do
		local v251 = y + 146
		local v252 = x
		y = bit32.bxor(v252, v251)
	end
	x = (x * 5 + y) % 65521
	do
		local v253 = y + 147
		local v254 = x
		y = bit32.bxor(v254, v253)
	end
	x = (x * 6 + y) % 65521
	do
		local v255 = y + 148
		local v256 = x
		y = bit32.bxor(v256, v255)
	end
	x = (x * 7 + y) % 65521
	do
		local v257 = y + 149
		local v258 = x
		y = bit32.bxor(v258, v257)
	end
	print(x, y)
end
