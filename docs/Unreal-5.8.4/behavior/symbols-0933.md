# Записи 932001–933000

[По модулям](README.md) · [Предыдущий том](symbols-0932.md) · [Следующий том](symbols-0934.md)

<a id="sym-932001"></a>

## NvWaveMatch

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1032 · function

```
uint NvWaveMatch(float4 value)
```

AST · строки 1032–1040

```
1034 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1035 Записывает в g_NvidiaExt[index].src0u значение asuint(value)
1036 Записывает в g_NvidiaExt[index].src1u.x значение 4
1037 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_MATCH_ANY
1039 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932002"></a>

## NvFootprintFine

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1052 · function

```
uint4 NvFootprintFine(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprint с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1055

```
1054 Возвращает __NvFootprint(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, offset)
```

<a id="sym-932003"></a>

## NvFootprintCoarse

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1057 · function

```
uint4 NvFootprintCoarse(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprint с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1060

```
1059 Возвращает __NvFootprint(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, offset)
```

<a id="sym-932004"></a>

## NvFootprintFineBias

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1064 · function

```
uint4 NvFootprintFineBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float bias,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintBias с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, bias, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1064–1067

```
1066 Возвращает __NvFootprintBias(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, bias, offset)
```

<a id="sym-932005"></a>

## NvFootprintCoarseBias

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1069 · function

```
uint4 NvFootprintCoarseBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float bias,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintBias с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, bias, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1069–1072

```
1071 Возвращает __NvFootprintBias(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, bias, offset)
```

<a id="sym-932006"></a>

## NvFootprintFineLevel

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1076 · function

```
uint4 NvFootprintFineLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float lodLevel,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintLevel с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, lodLevel, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1076–1079

```
1078 Возвращает __NvFootprintLevel(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, lodLevel, offset)
```

<a id="sym-932007"></a>

## NvFootprintCoarseLevel

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1081 · function

```
uint4 NvFootprintCoarseLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float lodLevel,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintLevel с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, lodLevel, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1084

```
1083 Возвращает __NvFootprintLevel(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, lodLevel, offset)
```

<a id="sym-932008"></a>

## NvFootprintFineGrad

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1088 · function

```
uint4 NvFootprintFineGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float3 ddx,float3 ddy,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintGrad с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, ddx, ddy, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает __NvFootprintGrad(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, ddx, ddy, offset)
```

<a id="sym-932009"></a>

## NvFootprintCoarseGrad

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1093 · function

```
uint4 NvFootprintCoarseGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float3 ddx,float3 ddy,int3 offset=int3 (0,0,0))
```

Возвращает результат __NvFootprintGrad с аргументами texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, ddx, ddy, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает __NvFootprintGrad(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, ddx, ddy, offset)
```

<a id="sym-932010"></a>

## NvFootprintExtractLOD

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1098 · function

```
uint NvFootprintExtractLOD(uint4 blob)
```

AST · строки 1098–1101

```
1100 Возвращает ((blob.w & 0xF000) >> 12)
```

<a id="sym-932011"></a>

## NvFootprintExtractReturnGran

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1103 · function

```
uint NvFootprintExtractReturnGran(uint4 blob)
```

AST · строки 1103–1106

```
1105 Возвращает ((blob.z & 0xF000000) >> 24)
```

<a id="sym-932012"></a>

## NvFootprintExtractAnchorTileLoc2D

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1108 · function

```
uint2 NvFootprintExtractAnchorTileLoc2D(uint4 blob)
```

AST · строки 1108–1114

```
1110 Объявляет — uint2 loc;
1111 Записывает в loc.x значение (blob.w & 0xFFF)
1112 Записывает в loc.y значение (blob.z & 0xFFF)
1113 Возвращает loc
```

<a id="sym-932013"></a>

## NvFootprintExtractAnchorTileLoc3D

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1116 · function

```
uint3 NvFootprintExtractAnchorTileLoc3D(uint4 blob)
```

AST · строки 1116–1123

```
1118 Объявляет — uint3 loc;
1119 Записывает в loc.x значение (blob.w & 0xFFF)
1120 Записывает в loc.y значение ((blob.w & 0xFFF0000) >> 16)
1121 Записывает в loc.z значение (blob.z & 0x1FFF)
1122 Возвращает loc
```

<a id="sym-932014"></a>

## NvFootprintExtractOffset2D

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1125 · function

```
uint2 NvFootprintExtractOffset2D(uint4 blob)
```

AST · строки 1125–1131

```
1127 Объявляет — uint2 loc;
1128 Записывает в loc.x значение ((blob.z & 0x070000) >> 16)
1129 Записывает в loc.y значение ((blob.z & 0x380000) >> 19)
1130 Возвращает loc
```

<a id="sym-932015"></a>

## NvFootprintExtractOffset3D

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1133 · function

```
uint3 NvFootprintExtractOffset3D(uint4 blob)
```

AST · строки 1133–1140

```
1135 Объявляет — uint3 loc;
1136 Записывает в loc.x значение ((blob.z & 0x030000) >> 16)
1137 Записывает в loc.y значение ((blob.z & 0x0C0000) >> 18)
1138 Записывает в loc.z значение ((blob.z & 0x300000) >> 20)
1139 Возвращает loc
```

<a id="sym-932016"></a>

## NvFootprintExtractBitmask

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1142 · function

```
uint2 NvFootprintExtractBitmask(uint4 blob)
```

AST · строки 1142–1145

```
1144 Возвращает blob.xy
```

<a id="sym-932017"></a>

## NvFootprintFine

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1150 · function

```
uint4 NvFootprintFine(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1150–1155

```
1152 Объявляет — uint4 res = __NvFootprint(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, offset);
1153 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1154 Возвращает res
```

<a id="sym-932018"></a>

## NvFootprintCoarse

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1157 · function

```
uint4 NvFootprintCoarse(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1157–1162

```
1159 Объявляет — uint4 res = __NvFootprint(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, offset);
1160 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1161 Возвращает res
```

<a id="sym-932019"></a>

## NvFootprintFineBias

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1166 · function

```
uint4 NvFootprintFineBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float bias,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1166–1171

```
1168 Объявляет — uint4 res = __NvFootprintBias(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, bias, offset);
1169 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1170 Возвращает res
```

<a id="sym-932020"></a>

## NvFootprintCoarseBias

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1173 · function

```
uint4 NvFootprintCoarseBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float bias,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1173–1178

```
1175 Объявляет — uint4 res = __NvFootprintBias(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, bias, offset);
1176 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1177 Возвращает res
```

<a id="sym-932021"></a>

## NvFootprintFineLevel

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1182 · function

```
uint4 NvFootprintFineLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float lodLevel,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1182–1187

```
1184 Объявляет — uint4 res = __NvFootprintLevel(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, lodLevel, offset);
1185 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1186 Возвращает res
```

<a id="sym-932022"></a>

## NvFootprintCoarseLevel

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1189 · function

```
uint4 NvFootprintCoarseLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float lodLevel,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1189–1194

```
1191 Объявляет — uint4 res = __NvFootprintLevel(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, lodLevel, offset);
1192 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1193 Возвращает res
```

<a id="sym-932023"></a>

## NvFootprintFineGrad

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1198 · function

```
uint4 NvFootprintFineGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float3 ddx,float3 ddy,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1198–1203

```
1200 Объявляет — uint4 res = __NvFootprintGrad(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_FINE, gran, ddx, ddy, offset);
1201 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1202 Возвращает res
```

<a id="sym-932024"></a>

## NvFootprintCoarseGrad

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1205 · function

```
uint4 NvFootprintCoarseGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint gran,float3 ddx,float3 ddy,out uint isSingleLod,int3 offset=int3 (0,0,0))
```

AST · строки 1205–1210

```
1207 Объявляет — uint4 res = __NvFootprintGrad(texSpace, texIndex, smpSpace, smpIndex, texType, location, NV_EXTN_FOOTPRINT_MODE_COARSE, gran, ddx, ddy, offset);
1208 Записывает в isSingleLod значение __NvGetSpecial(NV_SPECIALOP_FOOTPRINT_SINGLELOD_PRED)
1209 Возвращает res
```

<a id="sym-932025"></a>

## NvActiveThreads

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1213 · function

```
uint NvActiveThreads()
```

Возвращает результат NvBallot с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1216

```
1215 Возвращает NvBallot(1)
```

<a id="sym-932026"></a>

## NvWaveMultiPrefixInclusiveAdd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1237 · function

```
uint NvWaveMultiPrefixInclusiveAdd(uint val,uint mask)
```

AST · строки 1237–1258

```
1239 Объявляет — uint temp;
1240 Объявляет — uint a = NvActiveThreads();
1241 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1242 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1243 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1245   Записывает в temp значение NvShfl(val, nextLane)
1246   Объявляет — uint laneValid;
1250   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1251   Если (laneValid)
1253     Записывает в val значение val + temp
1254     Записывает в nextLane значение newLane
1257 Возвращает val
```

<a id="sym-932027"></a>

## NvWaveMultiPrefixExclusiveAdd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1260 · function

```
uint NvWaveMultiPrefixExclusiveAdd(uint val,uint mask)
```

AST · строки 1260–1269

```
1262 Объявляет — uint temp;
1263 Объявляет — uint a = NvActiveThreads();
1264 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1265 Объявляет — uint lane = firstbithigh(remainingThreads);
1266 Записывает в temp значение NvShfl(val, lane)
1267 Записывает в val значение remainingThreads != 0 ? temp : 0
1268 Возвращает NvWaveMultiPrefixInclusiveAdd(val, mask)
```

<a id="sym-932028"></a>

## NvWaveMultiPrefixInclusiveAdd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1271 · function

```
uint2 NvWaveMultiPrefixInclusiveAdd(uint2 val,uint mask)
```

AST · строки 1271–1289

```
1273 Объявляет — uint2 temp;
1274 Объявляет — uint a = NvActiveThreads();
1275 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1276 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1277 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1279   Записывает в temp значение NvShfl(val, nextLane)
1280   Объявляет — uint laneValid;
1281   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1282   Если (laneValid)
1284     Записывает в val значение val + temp
1285     Записывает в nextLane значение newLane
1288 Возвращает val
```

<a id="sym-932029"></a>

## NvWaveMultiPrefixExclusiveAdd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1291 · function

```
uint2 NvWaveMultiPrefixExclusiveAdd(uint2 val,uint mask)
```

AST · строки 1291–1300

```
1293 Объявляет — uint2 temp;
1294 Объявляет — uint a = NvActiveThreads();
1295 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1296 Объявляет — uint lane = firstbithigh(remainingThreads);
1297 Записывает в temp значение NvShfl(val, lane)
1298 Записывает в val значение remainingThreads != 0 ? temp : uint2(0, 0)
1299 Возвращает NvWaveMultiPrefixInclusiveAdd(val, mask)
```

<a id="sym-932030"></a>

## NvWaveMultiPrefixInclusiveAdd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1302 · function

```
uint4 NvWaveMultiPrefixInclusiveAdd(uint4 val,uint mask)
```

AST · строки 1302–1320

```
1304 Объявляет — uint4 temp;
1305 Объявляет — uint a = NvActiveThreads();
1306 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1307 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1308 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1310   Записывает в temp значение NvShfl(val, nextLane)
1311   Объявляет — uint laneValid;
1312   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1313   Если (laneValid)
1315     Записывает в val значение val + temp
1316     Записывает в nextLane значение newLane
1319 Возвращает val
```

<a id="sym-932031"></a>

## NvWaveMultiPrefixExclusiveAdd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1322 · function

```
uint4 NvWaveMultiPrefixExclusiveAdd(uint4 val,uint mask)
```

AST · строки 1322–1331

```
1324 Объявляет — uint4 temp;
1325 Объявляет — uint a = NvActiveThreads();
1326 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1327 Объявляет — uint lane = firstbithigh(remainingThreads);
1328 Записывает в temp значение NvShfl(val, lane)
1329 Записывает в val значение remainingThreads != 0 ? temp : uint4(0, 0, 0, 0)
1330 Возвращает NvWaveMultiPrefixInclusiveAdd(val, mask)
```

<a id="sym-932032"></a>

## NvWaveMultiPrefixInclusiveAnd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1334 · function

```
uint NvWaveMultiPrefixInclusiveAnd(uint val,uint mask)
```

AST · строки 1334–1352

```
1336 Объявляет — uint temp;
1337 Объявляет — uint a = NvActiveThreads();
1338 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1339 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1340 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1342   Записывает в temp значение NvShfl(val, nextLane)
1343   Объявляет — uint laneValid;
1344   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1345   Если (laneValid)
1347     Записывает в val значение val & temp
1348     Записывает в nextLane значение newLane
1351 Возвращает val
```

<a id="sym-932033"></a>

## NvWaveMultiPrefixExclusiveAnd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1354 · function

```
uint NvWaveMultiPrefixExclusiveAnd(uint val,uint mask)
```

AST · строки 1354–1363

```
1356 Объявляет — uint temp;
1357 Объявляет — uint a = NvActiveThreads();
1358 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1359 Объявляет — uint lane = firstbithigh(remainingThreads);
1360 Записывает в temp значение NvShfl(val, lane)
1361 Записывает в val значение remainingThreads != 0 ? temp : ~0
1362 Возвращает NvWaveMultiPrefixInclusiveAnd(val, mask)
```

<a id="sym-932034"></a>

## NvWaveMultiPrefixInclusiveAnd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1365 · function

```
uint2 NvWaveMultiPrefixInclusiveAnd(uint2 val,uint mask)
```

AST · строки 1365–1383

```
1367 Объявляет — uint2 temp;
1368 Объявляет — uint a = NvActiveThreads();
1369 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1370 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1371 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1373   Записывает в temp значение NvShfl(val, nextLane)
1374   Объявляет — uint laneValid;
1375   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1376   Если (laneValid)
1378     Записывает в val значение val & temp
1379     Записывает в nextLane значение newLane
1382 Возвращает val
```

<a id="sym-932035"></a>

## NvWaveMultiPrefixExclusiveAnd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1385 · function

```
uint2 NvWaveMultiPrefixExclusiveAnd(uint2 val,uint mask)
```

AST · строки 1385–1394

```
1387 Объявляет — uint2 temp;
1388 Объявляет — uint a = NvActiveThreads();
1389 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1390 Объявляет — uint lane = firstbithigh(remainingThreads);
1391 Записывает в temp значение NvShfl(val, lane)
1392 Записывает в val значение remainingThreads != 0 ? temp : uint2(~0, ~0)
1393 Возвращает NvWaveMultiPrefixInclusiveAnd(val, mask)
```

<a id="sym-932036"></a>

## NvWaveMultiPrefixInclusiveAnd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1397 · function

```
uint4 NvWaveMultiPrefixInclusiveAnd(uint4 val,uint mask)
```

AST · строки 1397–1415

```
1399 Объявляет — uint4 temp;
1400 Объявляет — uint a = NvActiveThreads();
1401 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1402 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1403 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1405   Записывает в temp значение NvShfl(val, nextLane)
1406   Объявляет — uint laneValid;
1407   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1408   Если (laneValid)
1410     Записывает в val значение val & temp
1411     Записывает в nextLane значение newLane
1414 Возвращает val
```

<a id="sym-932037"></a>

## NvWaveMultiPrefixExclusiveAnd

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1417 · function

```
uint4 NvWaveMultiPrefixExclusiveAnd(uint4 val,uint mask)
```

AST · строки 1417–1426

```
1419 Объявляет — uint4 temp;
1420 Объявляет — uint a = NvActiveThreads();
1421 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1422 Объявляет — uint lane = firstbithigh(remainingThreads);
1423 Записывает в temp значение NvShfl(val, lane)
1424 Записывает в val значение remainingThreads != 0 ? temp : uint4(~0, ~0, ~0, ~0)
1425 Возвращает NvWaveMultiPrefixInclusiveAnd(val, mask)
```

<a id="sym-932038"></a>

## NvWaveMultiPrefixInclusiveOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1430 · function

```
uint NvWaveMultiPrefixInclusiveOr(uint val,uint mask)
```

AST · строки 1430–1448

```
1432 Объявляет — uint temp;
1433 Объявляет — uint a = NvActiveThreads();
1434 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1435 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1436 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1438   Записывает в temp значение NvShfl(val, nextLane)
1439   Объявляет — uint laneValid;
1440   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1441   Если (laneValid)
1443     Записывает в val значение val | temp
1444     Записывает в nextLane значение newLane
1447 Возвращает val
```

<a id="sym-932039"></a>

## NvWaveMultiPrefixExclusiveOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1450 · function

```
uint NvWaveMultiPrefixExclusiveOr(uint val,uint mask)
```

AST · строки 1450–1459

```
1452 Объявляет — uint temp;
1453 Объявляет — uint a = NvActiveThreads();
1454 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1455 Объявляет — uint lane = firstbithigh(remainingThreads);
1456 Записывает в temp значение NvShfl(val, lane)
1457 Записывает в val значение remainingThreads != 0 ? temp : 0
1458 Возвращает NvWaveMultiPrefixInclusiveOr(val, mask)
```

<a id="sym-932040"></a>

## NvWaveMultiPrefixInclusiveOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1461 · function

```
uint2 NvWaveMultiPrefixInclusiveOr(uint2 val,uint mask)
```

AST · строки 1461–1479

```
1463 Объявляет — uint2 temp;
1464 Объявляет — uint a = NvActiveThreads();
1465 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1466 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1467 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1469   Записывает в temp значение NvShfl(val, nextLane)
1470   Объявляет — uint laneValid;
1471   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1472   Если (laneValid)
1474     Записывает в val значение val | temp
1475     Записывает в nextLane значение newLane
1478 Возвращает val
```

<a id="sym-932041"></a>

## NvWaveMultiPrefixExclusiveOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1481 · function

```
uint2 NvWaveMultiPrefixExclusiveOr(uint2 val,uint mask)
```

AST · строки 1481–1490

```
1483 Объявляет — uint2 temp;
1484 Объявляет — uint a = NvActiveThreads();
1485 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1486 Объявляет — uint lane = firstbithigh(remainingThreads);
1487 Записывает в temp значение NvShfl(val, lane)
1488 Записывает в val значение remainingThreads != 0 ? temp : uint2(0, 0)
1489 Возвращает NvWaveMultiPrefixInclusiveOr(val, mask)
```

<a id="sym-932042"></a>

## NvWaveMultiPrefixInclusiveOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1493 · function

```
uint4 NvWaveMultiPrefixInclusiveOr(uint4 val,uint mask)
```

AST · строки 1493–1511

```
1495 Объявляет — uint4 temp;
1496 Объявляет — uint a = NvActiveThreads();
1497 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1498 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1499 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1501   Записывает в temp значение NvShfl(val, nextLane)
1502   Объявляет — uint laneValid;
1503   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1504   Если (laneValid)
1506     Записывает в val значение val | temp
1507     Записывает в nextLane значение newLane
1510 Возвращает val
```

<a id="sym-932043"></a>

## NvWaveMultiPrefixExclusiveOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1513 · function

```
uint4 NvWaveMultiPrefixExclusiveOr(uint4 val,uint mask)
```

AST · строки 1513–1522

```
1515 Объявляет — uint4 temp;
1516 Объявляет — uint a = NvActiveThreads();
1517 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1518 Объявляет — uint lane = firstbithigh(remainingThreads);
1519 Записывает в temp значение NvShfl(val, lane)
1520 Записывает в val значение remainingThreads != 0 ? temp : uint4(0, 0, 0, 0)
1521 Возвращает NvWaveMultiPrefixInclusiveOr(val, mask)
```

<a id="sym-932044"></a>

## NvWaveMultiPrefixInclusiveXOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1526 · function

```
uint NvWaveMultiPrefixInclusiveXOr(uint val,uint mask)
```

AST · строки 1526–1544

```
1528 Объявляет — uint temp;
1529 Объявляет — uint a = NvActiveThreads();
1530 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1531 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1532 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1534   Записывает в temp значение NvShfl(val, nextLane)
1535   Объявляет — uint laneValid;
1536   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1537   Если (laneValid)
1539     Записывает в val значение val ^ temp
1540     Записывает в nextLane значение newLane
1543 Возвращает val
```

<a id="sym-932045"></a>

## NvWaveMultiPrefixExclusiveXOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1546 · function

```
uint NvWaveMultiPrefixExclusiveXOr(uint val,uint mask)
```

AST · строки 1546–1555

```
1548 Объявляет — uint temp;
1549 Объявляет — uint a = NvActiveThreads();
1550 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1551 Объявляет — uint lane = firstbithigh(remainingThreads);
1552 Записывает в temp значение NvShfl(val, lane)
1553 Записывает в val значение remainingThreads != 0 ? temp : 0
1554 Возвращает NvWaveMultiPrefixInclusiveXOr(val, mask)
```

<a id="sym-932046"></a>

## NvWaveMultiPrefixInclusiveXOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1557 · function

```
uint2 NvWaveMultiPrefixInclusiveXOr(uint2 val,uint mask)
```

AST · строки 1557–1575

```
1559 Объявляет — uint2 temp;
1560 Объявляет — uint a = NvActiveThreads();
1561 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1562 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1563 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1565   Записывает в temp значение NvShfl(val, nextLane)
1566   Объявляет — uint laneValid;
1567   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1568   Если (laneValid)
1570     Записывает в val значение val ^ temp
1571     Записывает в nextLane значение newLane
1574 Возвращает val
```

<a id="sym-932047"></a>

## NvWaveMultiPrefixExclusiveXOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1577 · function

```
uint2 NvWaveMultiPrefixExclusiveXOr(uint2 val,uint mask)
```

AST · строки 1577–1586

```
1579 Объявляет — uint2 temp;
1580 Объявляет — uint a = NvActiveThreads();
1581 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1582 Объявляет — uint lane = firstbithigh(remainingThreads);
1583 Записывает в temp значение NvShfl(val, lane)
1584 Записывает в val значение remainingThreads != 0 ? temp : uint2(0, 0)
1585 Возвращает NvWaveMultiPrefixInclusiveXOr(val, mask)
```

<a id="sym-932048"></a>

## NvWaveMultiPrefixInclusiveXOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1589 · function

```
uint4 NvWaveMultiPrefixInclusiveXOr(uint4 val,uint mask)
```

AST · строки 1589–1607

```
1591 Объявляет — uint4 temp;
1592 Объявляет — uint a = NvActiveThreads();
1593 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1594 Объявляет — uint nextLane = firstbithigh(remainingThreads);
1595 Цикл — for (uint i = 0; i < NV_WARP_SIZE_LOG2; i++)
1597   Записывает в temp значение NvShfl(val, nextLane)
1598   Объявляет — uint laneValid;
1599   Объявляет — uint newLane = asuint(__NvShflGeneric(nextLane, nextLane, 30, laneValid));
1600   Если (laneValid)
1602     Записывает в val значение val ^ temp
1603     Записывает в nextLane значение newLane
1606 Возвращает val
```

<a id="sym-932049"></a>

## NvWaveMultiPrefixExclusiveXOr

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1609 · function

```
uint4 NvWaveMultiPrefixExclusiveXOr(uint4 val,uint mask)
```

AST · строки 1609–1618

```
1611 Объявляет — uint4 temp;
1612 Объявляет — uint a = NvActiveThreads();
1613 Объявляет — uint remainingThreads = a & __NvGetSpecial(NV_SPECIALOP_THREADLTMASK) & mask;
1614 Объявляет — uint lane = firstbithigh(remainingThreads);
1615 Записывает в temp значение NvShfl(val, lane)
1616 Записывает в val значение remainingThreads != 0 ? temp : uint4(0, 0, 0, 0)
1617 Возвращает NvWaveMultiPrefixInclusiveXOr(val, mask)
```

<a id="sym-932050"></a>

## NvRtTriangleObjectPositions

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1625 · function

```
float3x3 NvRtTriangleObjectPositions()
```

AST · строки 1625–1641

```
1627 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1628 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_TRIANGLE_OBJECT_POSITIONS
1630 Объявляет — float3x3 ret;
1631 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1632 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1633 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1634 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1635 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1636 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1637 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1638 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1639 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1640 Возвращает ret
```

<a id="sym-932051"></a>

## NvRtMicroTriangleObjectPositions

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1643 · function

```
float3x3 NvRtMicroTriangleObjectPositions()
```

AST · строки 1643–1659

```
1645 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1646 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_MICRO_TRIANGLE_OBJECT_POSITIONS
1648 Объявляет — float3x3 ret;
1649 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1650 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1651 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1652 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1653 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1654 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1655 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1656 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1657 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1658 Возвращает ret
```

<a id="sym-932052"></a>

## NvRtMicroTriangleBarycentrics

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1661 · function

```
float3x2 NvRtMicroTriangleBarycentrics()
```

AST · строки 1661–1674

```
1663 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1664 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_MICRO_TRIANGLE_BARYCENTRICS
1666 Объявляет — float3x2 ret;
1667 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1668 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1669 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1670 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1671 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1672 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1673 Возвращает ret
```

<a id="sym-932053"></a>

## NvRtIsMicroTriangleHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1676 · function

```
bool NvRtIsMicroTriangleHit()
```

AST · строки 1676–1682

```
1678 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1679 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_IS_MICRO_TRIANGLE_HIT
1680 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1681 Возвращает ret != 0
```

<a id="sym-932054"></a>

## NvRtIsBackFacing

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1684 · function

```
bool NvRtIsBackFacing()
```

AST · строки 1684–1690

```
1686 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1687 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_IS_BACK_FACING
1688 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1689 Возвращает ret != 0
```

<a id="sym-932055"></a>

## NvRtMicroVertexObjectPosition

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1694 · function

```
float3 NvRtMicroVertexObjectPosition(RaytracingAccelerationStructure AccelerationStructure,uint InstanceIndex,uint GeometryIndex,uint PrimitiveIndex,uint2 UV)
```

AST · строки 1694–1713

```
1696 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1697 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_MICRO_VERTEX_OBJECT_POSITION
1698 Записывает в g_NvidiaExt[index].src0u.x значение InstanceIndex
1699 Записывает в g_NvidiaExt[index].src0u.y значение GeometryIndex
1700 Записывает в g_NvidiaExt[index].src0u.z значение PrimitiveIndex
1701 Записывает в g_NvidiaExt[index].src0u.w значение UV.x
1702 Записывает в g_NvidiaExt[index].src1u.x значение UV.y
1703 Объявляет — uint handle = g_NvidiaExt.IncrementCounter();
1704 Объявляет — float3 ret;
1705 Записывает в ret.x значение asfloat(g_NvidiaExt.IncrementCounter())
1706 Записывает в ret.y значение asfloat(g_NvidiaExt.IncrementCounter())
1707 Записывает в ret.z значение asfloat(g_NvidiaExt.IncrementCounter())
1709 Объявляет — RayQuery<0> rq;
1710 Вызывает rq.TraceRayInline(AccelerationStructure, 0, handle, (RayDesc)0)
1712 Возвращает ret
```

<a id="sym-932056"></a>

## NvRtMicroVertexBarycentrics

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1715 · function

```
float2 NvRtMicroVertexBarycentrics(RaytracingAccelerationStructure AccelerationStructure,uint InstanceIndex,uint GeometryIndex,uint PrimitiveIndex,uint2 UV)
```

AST · строки 1715–1733

```
1717 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1718 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_MICRO_VERTEX_BARYCENTRICS
1719 Записывает в g_NvidiaExt[index].src0u.x значение InstanceIndex
1720 Записывает в g_NvidiaExt[index].src0u.y значение GeometryIndex
1721 Записывает в g_NvidiaExt[index].src0u.z значение PrimitiveIndex
1722 Записывает в g_NvidiaExt[index].src0u.w значение UV.x
1723 Записывает в g_NvidiaExt[index].src1u.x значение UV.y
1724 Объявляет — uint handle = g_NvidiaExt.IncrementCounter();
1725 Объявляет — float2 ret;
1726 Записывает в ret.x значение asfloat(g_NvidiaExt.IncrementCounter())
1727 Записывает в ret.y значение asfloat(g_NvidiaExt.IncrementCounter())
1729 Объявляет — RayQuery<0> rq;
1730 Вызывает rq.TraceRayInline(AccelerationStructure, 0, handle, (RayDesc)0)
1732 Возвращает ret
```

<a id="sym-932057"></a>

## NvRtGetClusterID

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1743 · function

```
uint NvRtGetClusterID()
```

AST · строки 1743–1748

```
1745 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1746 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_GET_CLUSTER_ID
1747 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932058"></a>

## NvRtSphereObjectPositionAndRadius

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1770 · function

```
float4 NvRtSphereObjectPositionAndRadius()
```

AST · строки 1770–1781

```
1772 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1773 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_SPHERE_OBJECT_POSITION_AND_RADIUS
1775 Объявляет — float4 ret;
1776 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
1777 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
1778 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
1779 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
1780 Возвращает ret
```

<a id="sym-932059"></a>

## NvRtLssObjectPositionsAndRadii

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1783 · function

```
float2x4 NvRtLssObjectPositionsAndRadii()
```

AST · строки 1783–1798

```
1785 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1786 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_LSS_OBJECT_POSITIONS_AND_RADII
1788 Объявляет — float2x4 ret;
1789 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1790 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1791 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1792 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
1793 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
1794 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
1795 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
1796 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
1797 Возвращает ret
```

<a id="sym-932060"></a>

## NvRtIsSphereHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1800 · function

```
bool NvRtIsSphereHit()
```

AST · строки 1800–1806

```
1802 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1803 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_IS_SPHERE_HIT
1804 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1805 Возвращает ret != 0
```

<a id="sym-932061"></a>

## NvRtIsLssHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1808 · function

```
bool NvRtIsLssHit()
```

AST · строки 1808–1814

```
1810 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1811 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_IS_LSS_HIT
1812 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1813 Возвращает ret != 0
```

<a id="sym-932062"></a>

## NvHitObject::IsMiss

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1857 · function

```
bool NvHitObject::IsMiss()
```

AST · строки 1857–1864

```
1859 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1860 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_MISS
1861 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1862 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1863 Возвращает ret != 0
```

<a id="sym-932063"></a>

## NvHitObject::IsHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1866 · function

```
bool NvHitObject::IsHit()
```

AST · строки 1866–1873

```
1868 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1869 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_HIT
1870 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1871 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1872 Возвращает ret != 0
```

<a id="sym-932064"></a>

## NvHitObject::IsNop

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1875 · function

```
bool NvHitObject::IsNop()
```

AST · строки 1875–1882

```
1877 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1878 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_NOP
1879 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1880 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
1881 Возвращает ret != 0
```

<a id="sym-932065"></a>

## NvHitObject::GetInstanceID

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1884 · function

```
uint NvHitObject::GetInstanceID()
```

AST · строки 1884–1890

```
1886 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1887 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_INSTANCE_ID
1888 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1889 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932066"></a>

## NvHitObject::GetInstanceIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1892 · function

```
uint NvHitObject::GetInstanceIndex()
```

AST · строки 1892–1898

```
1894 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1895 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_INSTANCE_INDEX
1896 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1897 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932067"></a>

## NvHitObject::GetPrimitiveIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1900 · function

```
uint NvHitObject::GetPrimitiveIndex()
```

AST · строки 1900–1906

```
1902 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1903 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_PRIMITIVE_INDEX
1904 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1905 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932068"></a>

## NvHitObject::GetGeometryIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1908 · function

```
uint NvHitObject::GetGeometryIndex()
```

AST · строки 1908–1914

```
1910 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1911 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_GEOMETRY_INDEX
1912 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1913 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932069"></a>

## NvHitObject::GetHitKind

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1916 · function

```
uint NvHitObject::GetHitKind()
```

AST · строки 1916–1922

```
1918 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1919 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_HIT_KIND
1920 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1921 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932070"></a>

## NvHitObject::GetRayDesc

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1924 · function

```
RayDesc NvHitObject::GetRayDesc()
```

AST · строки 1924–1950

```
1926 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1927 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_RAY_DESC
1928 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1930 Объявляет — uint tmin = g_NvidiaExt.IncrementCounter();
1931 Объявляет — uint tmax = g_NvidiaExt.IncrementCounter();
1932 Объявляет — uint rayOrgX = g_NvidiaExt.IncrementCounter();
1933 Объявляет — uint rayOrgY = g_NvidiaExt.IncrementCounter();
1934 Объявляет — uint rayOrgZ = g_NvidiaExt.IncrementCounter();
1935 Объявляет — uint rayDirX = g_NvidiaExt.IncrementCounter();
1936 Объявляет — uint rayDirY = g_NvidiaExt.IncrementCounter();
1937 Объявляет — uint rayDirZ = g_NvidiaExt.IncrementCounter();
1939 Объявляет — RayDesc ray;
1940 Записывает в ray.TMin значение asfloat(tmin)
1941 Записывает в ray.TMax значение asfloat(tmax)
1942 Записывает в ray.Origin.x значение asfloat(rayOrgX)
1943 Записывает в ray.Origin.y значение asfloat(rayOrgY)
1944 Записывает в ray.Origin.z значение asfloat(rayOrgZ)
1945 Записывает в ray.Direction.x значение asfloat(rayDirX)
1946 Записывает в ray.Direction.y значение asfloat(rayDirY)
1947 Записывает в ray.Direction.z значение asfloat(rayDirZ)
1949 Возвращает ray
```

<a id="sym-932071"></a>

## NvHitObject::GetAttributes

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1953 · function

```
T NvHitObject::GetAttributes()
```

AST · строки 1953–1963

```
1955 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1956 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_ATTRIBUTES
1957 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1958 Объявляет — uint callHandle = g_NvidiaExt.IncrementCounter();
1960 Объявляет — T attrs;
1961 Вызывает CallShader(callHandle, attrs)
1962 Возвращает attrs
```

<a id="sym-932072"></a>

## NvHitObject::GetShaderTableIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1965 · function

```
uint NvHitObject::GetShaderTableIndex()
```

AST · строки 1965–1971

```
1967 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1968 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_SHADER_TABLE_INDEX
1969 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1970 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932073"></a>

## NvHitObject::LoadLocalRootTableConstant

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1973 · function

```
uint NvHitObject::LoadLocalRootTableConstant(uint RootConstantOffsetInBytes)
```

AST · строки 1973–1980

```
1975 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1976 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_LOAD_LOCAL_ROOT_TABLE_CONSTANT
1977 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1978 Записывает в g_NvidiaExt[index].src0u.y значение RootConstantOffsetInBytes
1979 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932074"></a>

## NvHitObject::GetSphereObjectPositionAndRadius

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1982 · function

```
float4 NvHitObject::GetSphereObjectPositionAndRadius()
```

AST · строки 1982–1994

```
1984 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1985 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_SPHERE_OBJECT_POSITION_AND_RADIUS
1986 Записывает в g_NvidiaExt[index].src0u.x значение _handle
1988 Объявляет — float4 ret;
1989 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
1990 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
1991 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
1992 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
1993 Возвращает ret
```

<a id="sym-932075"></a>

## NvHitObject::GetLssObjectPositionsAndRadii

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 1996 · function

```
float2x4 NvHitObject::GetLssObjectPositionsAndRadii()
```

AST · строки 1996–2012

```
1998 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
1999 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_LSS_OBJECT_POSITIONS_AND_RADII
2000 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2002 Объявляет — float2x4 ret;
2003 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2004 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2005 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2006 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
2007 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2008 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2009 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2010 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
2011 Возвращает ret
```

<a id="sym-932076"></a>

## NvHitObject::IsSphereHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2014 · function

```
bool NvHitObject::IsSphereHit()
```

AST · строки 2014–2021

```
2016 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2017 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_SPHERE_HIT
2018 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2019 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2020 Возвращает ret != 0
```

<a id="sym-932077"></a>

## NvHitObject::IsLssHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2023 · function

```
bool NvHitObject::IsLssHit()
```

AST · строки 2023–2030

```
2025 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2026 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_LSS_HIT
2027 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2028 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2029 Возвращает ret != 0
```

<a id="sym-932078"></a>

## NvHitObject::GetClusterID

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2032 · function

```
uint NvHitObject::GetClusterID()
```

AST · строки 2032–2038

```
2034 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2035 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_CLUSTER_ID
2036 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2037 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932079"></a>

## NvHitObject::GetTriangleObjectPositions

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2040 · function

```
float3x3 NvHitObject::GetTriangleObjectPositions()
```

AST · строки 2040–2057

```
2042 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2043 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_TRIANGLE_OBJECT_POSITIONS
2044 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2046 Объявляет — float3x3 ret;
2047 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2048 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2049 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2050 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2051 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2052 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2053 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2054 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2055 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2056 Возвращает ret
```

<a id="sym-932080"></a>

## NvTraceRayHitObject

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2061 · function

```
NvHitObject NvTraceRayHitObject(RaytracingAccelerationStructure AccelerationStructure,uint RayFlags,uint InstanceInclusionMask,uint RayContributionToHitGroupIndex,uint MultiplierForGeometryContributionToHitGroupIndex,uint MissShaderIndex,RayDesc Ray,inout T Payload)
```

AST · строки 2061–2083

```
2071 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2072 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_TRACE_RAY
2073 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 2
2074 Записывает в g_NvidiaExt[index].src0u.x значение MissShaderIndex
2075 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2076 Объявляет — uint traceHandle = g_NvidiaExt.IncrementCounter();
2078 Вызывает TraceRay(AccelerationStructure, RayFlags, InstanceInclusionMask, RayContributionToHitGroupIndex, MultiplierForGeometryContributionToHitGroupIndex, traceHandle, Ray, Payload)
2080 Объявляет — NvHitObject hitObj;
2081 Записывает в hitObj._handle значение hitHandle
2082 Возвращает hitObj
```

<a id="sym-932081"></a>

## NvMakeHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2086 · function

```
NvHitObject NvMakeHit(RaytracingAccelerationStructure AccelerationStructure,uint InstanceIndex,uint GeometryIndex,uint PrimitiveIndex,uint HitKind,uint RayContributionToHitGroupIndex,uint MultiplierForGeometryContributionToHitGroupIndex,RayDesc Ray,T Attributes)
```

AST · строки 2086–2121

```
2097 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2098 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_HIT
2099 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 2
2100 Записывает в g_NvidiaExt[index].src0u.x значение InstanceIndex
2101 Записывает в g_NvidiaExt[index].src0u.y значение GeometryIndex
2102 Записывает в g_NvidiaExt[index].src0u.z значение PrimitiveIndex
2103 Записывает в g_NvidiaExt[index].src0u.w значение HitKind
2104 Записывает в g_NvidiaExt[index].src1u.x значение RayContributionToHitGroupIndex
2105 Записывает в g_NvidiaExt[index].src1u.y значение MultiplierForGeometryContributionToHitGroupIndex
2106 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2107 Объявляет — uint traceHandle = g_NvidiaExt.IncrementCounter();
2109 Операция — struct AttrWrapper { T Attrs; }
2110 Объявляет — AttrWrapper wrapper;
2111 Записывает в wrapper.Attrs значение Attributes
2112 Вызывает CallShader(traceHandle, wrapper)
2114 Операция — struct DummyPayload { int a; }
2115 Объявляет — DummyPayload payload;
2116 Вызывает TraceRay(AccelerationStructure, 0, 0, 0, 0, traceHandle, Ray, payload)
2118 Объявляет — NvHitObject hitObj;
2119 Записывает в hitObj._handle значение hitHandle
2120 Возвращает hitObj
```

<a id="sym-932082"></a>

## NvMakeHitWithRecordIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2124 · function

```
NvHitObject NvMakeHitWithRecordIndex(uint HitGroupRecordIndex,RaytracingAccelerationStructure AccelerationStructure,uint InstanceIndex,uint GeometryIndex,uint PrimitiveIndex,uint HitKind,RayDesc Ray,T Attributes)
```

AST · строки 2124–2157

```
2134 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2135 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_HIT_WITH_RECORD_INDEX
2136 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 2
2137 Записывает в g_NvidiaExt[index].src0u.x значение InstanceIndex
2138 Записывает в g_NvidiaExt[index].src0u.y значение GeometryIndex
2139 Записывает в g_NvidiaExt[index].src0u.z значение PrimitiveIndex
2140 Записывает в g_NvidiaExt[index].src0u.w значение HitKind
2141 Записывает в g_NvidiaExt[index].src1u.x значение HitGroupRecordIndex
2142 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2143 Объявляет — uint traceHandle = g_NvidiaExt.IncrementCounter();
2145 Операция — struct AttrWrapper { T Attrs; }
2146 Объявляет — AttrWrapper wrapper;
2147 Записывает в wrapper.Attrs значение Attributes
2148 Вызывает CallShader(traceHandle, wrapper)
2150 Операция — struct DummyPayload { int a; }
2151 Объявляет — DummyPayload payload;
2152 Вызывает TraceRay(AccelerationStructure, 0, 0, 0, 0, traceHandle, Ray, payload)
2154 Объявляет — NvHitObject hitObj;
2155 Записывает в hitObj._handle значение hitHandle
2156 Возвращает hitObj
```

<a id="sym-932083"></a>

## NvMakeMiss

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2159 · function

```
NvHitObject NvMakeMiss(uint MissShaderIndex,RayDesc Ray)
```

AST · строки 2159–2179

```
2163 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2164 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_MISS
2165 Записывает в g_NvidiaExt[index].src0u.x значение MissShaderIndex
2166 Записывает в g_NvidiaExt[index].src0u.y значение asuint(Ray.TMin)
2167 Записывает в g_NvidiaExt[index].src0u.z значение asuint(Ray.TMax)
2168 Записывает в g_NvidiaExt[index].src1u.x значение asuint(Ray.Origin.x)
2169 Записывает в g_NvidiaExt[index].src1u.y значение asuint(Ray.Origin.y)
2170 Записывает в g_NvidiaExt[index].src1u.z значение asuint(Ray.Origin.z)
2171 Записывает в g_NvidiaExt[index].src2u.x значение asuint(Ray.Direction.x)
2172 Записывает в g_NvidiaExt[index].src2u.y значение asuint(Ray.Direction.y)
2173 Записывает в g_NvidiaExt[index].src2u.z значение asuint(Ray.Direction.z)
2174 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2176 Объявляет — NvHitObject hitObj;
2177 Записывает в hitObj._handle значение hitHandle
2178 Возвращает hitObj
```

<a id="sym-932084"></a>

## NvMakeNop

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2181 · function

```
NvHitObject NvMakeNop()
```

AST · строки 2181–2190

```
2183 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2184 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_NOP
2185 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2187 Объявляет — NvHitObject hitObj;
2188 Записывает в hitObj._handle значение hitHandle
2189 Возвращает hitObj
```

<a id="sym-932085"></a>

## NvReorderThread

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2192 · function

```
void NvReorderThread(uint CoherenceHint,uint NumCoherenceHintBits)
```

AST · строки 2192–2201

```
2194 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2195 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD
2196 Записывает в g_NvidiaExt[index].src0u.x значение 0
2197 Записывает в g_NvidiaExt[index].src0u.y значение 0
2198 Записывает в g_NvidiaExt[index].src0u.z значение CoherenceHint
2199 Записывает в g_NvidiaExt[index].src0u.w значение NumCoherenceHintBits
2200 Вызывает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932086"></a>

## NvReorderThread

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2203 · function

```
void NvReorderThread(NvHitObject HitObj,uint CoherenceHint,uint NumCoherenceHintBits)
```

AST · строки 2203–2212

```
2205 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2206 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD
2207 Записывает в g_NvidiaExt[index].src0u.x значение 1
2208 Записывает в g_NvidiaExt[index].src0u.y значение HitObj._handle
2209 Записывает в g_NvidiaExt[index].src0u.z значение CoherenceHint
2210 Записывает в g_NvidiaExt[index].src0u.w значение NumCoherenceHintBits
2211 Вызывает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932087"></a>

## NvReorderThread

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2214 · function

```
void NvReorderThread(NvHitObject HitObj)
```

Передаёт управление NvReorderThread с аргументами HitObj, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 2214–2217

```
2216 Вызывает NvReorderThread(HitObj, 0, 0)
```

<a id="sym-932088"></a>

## NvInvokeHitObject

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2220 · function

```
void NvInvokeHitObject(RaytracingAccelerationStructure AccelerationStructure,NvHitObject HitObj,inout T Payload)
```

AST · строки 2220–2231

```
2225 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2226 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_INVOKE
2227 Записывает в g_NvidiaExt[index].src0u.x значение HitObj._handle
2228 Объявляет — uint handle = g_NvidiaExt.IncrementCounter();
2230 Вызывает TraceRay(AccelerationStructure, 0, 0, 0, 0, handle, (RayDesc)0, Payload)
```

<a id="sym-932089"></a>

## NvHitObject::IsMiss

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2240 · function

```
bool NvHitObject::IsMiss()
```

AST · строки 2240–2247

```
2242 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2243 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_MISS
2244 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2245 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2246 Возвращает ret != 0
```

<a id="sym-932090"></a>

## NvHitObject::IsHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2249 · function

```
bool NvHitObject::IsHit()
```

AST · строки 2249–2256

```
2251 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2252 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_HIT
2253 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2254 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2255 Возвращает ret != 0
```

<a id="sym-932091"></a>

## NvHitObject::IsNop

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2258 · function

```
bool NvHitObject::IsNop()
```

AST · строки 2258–2265

```
2260 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2261 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_NOP
2262 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2263 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2264 Возвращает ret != 0
```

<a id="sym-932092"></a>

## NvHitObject::GetInstanceID

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2267 · function

```
uint NvHitObject::GetInstanceID()
```

AST · строки 2267–2273

```
2269 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2270 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_INSTANCE_ID
2271 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2272 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932093"></a>

## NvHitObject::GetInstanceIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2275 · function

```
uint NvHitObject::GetInstanceIndex()
```

AST · строки 2275–2281

```
2277 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2278 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_INSTANCE_INDEX
2279 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2280 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932094"></a>

## NvHitObject::GetPrimitiveIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2283 · function

```
uint NvHitObject::GetPrimitiveIndex()
```

AST · строки 2283–2289

```
2285 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2286 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_PRIMITIVE_INDEX
2287 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2288 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932095"></a>

## NvHitObject::GetGeometryIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2291 · function

```
uint NvHitObject::GetGeometryIndex()
```

AST · строки 2291–2297

```
2293 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2294 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_GEOMETRY_INDEX
2295 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2296 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932096"></a>

## NvHitObject::GetHitKind

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2299 · function

```
uint NvHitObject::GetHitKind()
```

AST · строки 2299–2305

```
2301 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2302 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_HIT_KIND
2303 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2304 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932097"></a>

## NvHitObject::GetRayDesc

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2307 · function

```
RayDesc NvHitObject::GetRayDesc()
```

AST · строки 2307–2333

```
2309 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2310 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_RAY_DESC
2311 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2313 Объявляет — uint tmin = g_NvidiaExt.IncrementCounter();
2314 Объявляет — uint tmax = g_NvidiaExt.IncrementCounter();
2315 Объявляет — uint rayOrgX = g_NvidiaExt.IncrementCounter();
2316 Объявляет — uint rayOrgY = g_NvidiaExt.IncrementCounter();
2317 Объявляет — uint rayOrgZ = g_NvidiaExt.IncrementCounter();
2318 Объявляет — uint rayDirX = g_NvidiaExt.IncrementCounter();
2319 Объявляет — uint rayDirY = g_NvidiaExt.IncrementCounter();
2320 Объявляет — uint rayDirZ = g_NvidiaExt.IncrementCounter();
2322 Объявляет — RayDesc ray;
2323 Записывает в ray.TMin значение asfloat(tmin)
2324 Записывает в ray.TMax значение asfloat(tmax)
2325 Записывает в ray.Origin.x значение asfloat(rayOrgX)
2326 Записывает в ray.Origin.y значение asfloat(rayOrgY)
2327 Записывает в ray.Origin.z значение asfloat(rayOrgZ)
2328 Записывает в ray.Direction.x значение asfloat(rayDirX)
2329 Записывает в ray.Direction.y значение asfloat(rayDirY)
2330 Записывает в ray.Direction.z значение asfloat(rayDirZ)
2332 Возвращает ray
```

<a id="sym-932098"></a>

## NvHitObject::GetShaderTableIndex

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2335 · function

```
uint NvHitObject::GetShaderTableIndex()
```

AST · строки 2335–2341

```
2337 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2338 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_SHADER_TABLE_INDEX
2339 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2340 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932099"></a>

## NvHitObject::LoadLocalRootTableConstant

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2343 · function

```
uint NvHitObject::LoadLocalRootTableConstant(uint RootConstantOffsetInBytes)
```

AST · строки 2343–2350

```
2345 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2346 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_LOAD_LOCAL_ROOT_TABLE_CONSTANT
2347 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2348 Записывает в g_NvidiaExt[index].src0u.y значение RootConstantOffsetInBytes
2349 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932100"></a>

## NvHitObject::GetSphereObjectPositionAndRadius

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2352 · function

```
float4 NvHitObject::GetSphereObjectPositionAndRadius()
```

AST · строки 2352–2364

```
2354 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2355 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_SPHERE_OBJECT_POSITION_AND_RADIUS
2356 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2358 Объявляет — float4 ret;
2359 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
2360 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
2361 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
2362 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
2363 Возвращает ret
```

<a id="sym-932101"></a>

## NvHitObject::GetLssObjectPositionsAndRadii

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2366 · function

```
float2x4 NvHitObject::GetLssObjectPositionsAndRadii()
```

AST · строки 2366–2382

```
2368 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2369 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_LSS_OBJECT_POSITIONS_AND_RADII
2370 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2372 Объявляет — float2x4 ret;
2373 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2374 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2375 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2376 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
2377 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2378 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2379 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2380 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
2381 Возвращает ret
```

<a id="sym-932102"></a>

## NvHitObject::IsSphereHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2384 · function

```
bool NvHitObject::IsSphereHit()
```

AST · строки 2384–2391

```
2386 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2387 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_SPHERE_HIT
2388 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2389 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2390 Возвращает ret != 0
```

<a id="sym-932103"></a>

## NvHitObject::IsLssHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2393 · function

```
bool NvHitObject::IsLssHit()
```

AST · строки 2393–2400

```
2395 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2396 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_IS_LSS_HIT
2397 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2398 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
2399 Возвращает ret != 0
```

<a id="sym-932104"></a>

## NvHitObject::GetClusterID

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2402 · function

```
uint NvHitObject::GetClusterID()
```

AST · строки 2402–2408

```
2404 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2405 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_CLUSTER_ID
2406 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2407 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932105"></a>

## NvHitObject::GetTriangleObjectPositions

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2410 · function

```
float3x3 NvHitObject::GetTriangleObjectPositions()
```

AST · строки 2410–2427

```
2412 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2413 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_GET_TRIANGLE_OBJECT_POSITIONS
2414 Записывает в g_NvidiaExt[index].src0u.x значение _handle
2416 Объявляет — float3x3 ret;
2417 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2418 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2419 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2420 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2421 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2422 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2423 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
2424 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
2425 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
2426 Возвращает ret
```

<a id="sym-932106"></a>

## NvMakeMiss

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2500 · function

```
NvHitObject NvMakeMiss(uint MissShaderIndex,RayDesc Ray)
```

AST · строки 2500–2520

```
2504 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2505 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_MISS
2506 Записывает в g_NvidiaExt[index].src0u.x значение MissShaderIndex
2507 Записывает в g_NvidiaExt[index].src0u.y значение asuint(Ray.TMin)
2508 Записывает в g_NvidiaExt[index].src0u.z значение asuint(Ray.TMax)
2509 Записывает в g_NvidiaExt[index].src1u.x значение asuint(Ray.Origin.x)
2510 Записывает в g_NvidiaExt[index].src1u.y значение asuint(Ray.Origin.y)
2511 Записывает в g_NvidiaExt[index].src1u.z значение asuint(Ray.Origin.z)
2512 Записывает в g_NvidiaExt[index].src2u.x значение asuint(Ray.Direction.x)
2513 Записывает в g_NvidiaExt[index].src2u.y значение asuint(Ray.Direction.y)
2514 Записывает в g_NvidiaExt[index].src2u.z значение asuint(Ray.Direction.z)
2515 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2517 Объявляет — NvHitObject hitObj;
2518 Записывает в hitObj._handle значение hitHandle
2519 Возвращает hitObj
```

<a id="sym-932107"></a>

## NvMakeNop

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2522 · function

```
NvHitObject NvMakeNop()
```

AST · строки 2522–2531

```
2524 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2525 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_MAKE_NOP
2526 Объявляет — uint hitHandle = g_NvidiaExt.IncrementCounter();
2528 Объявляет — NvHitObject hitObj;
2529 Записывает в hitObj._handle значение hitHandle
2530 Возвращает hitObj
```

<a id="sym-932108"></a>

## NvReorderThread

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2542 · function

```
void NvReorderThread(uint CoherenceHint,uint NumCoherenceHintBits)
```

AST · строки 2542–2551

```
2544 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2545 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD
2546 Записывает в g_NvidiaExt[index].src0u.x значение 0
2547 Записывает в g_NvidiaExt[index].src0u.y значение 0
2548 Записывает в g_NvidiaExt[index].src0u.z значение CoherenceHint
2549 Записывает в g_NvidiaExt[index].src0u.w значение NumCoherenceHintBits
2550 Вызывает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932109"></a>

## NvReorderThread

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2553 · function

```
void NvReorderThread(NvHitObject HitObj,uint CoherenceHint,uint NumCoherenceHintBits)
```

AST · строки 2553–2562

```
2555 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
2556 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_HIT_OBJECT_REORDER_THREAD
2557 Записывает в g_NvidiaExt[index].src0u.x значение 1
2558 Записывает в g_NvidiaExt[index].src0u.y значение HitObj._handle
2559 Записывает в g_NvidiaExt[index].src0u.z значение CoherenceHint
2560 Записывает в g_NvidiaExt[index].src0u.w значение NumCoherenceHintBits
2561 Вызывает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932110"></a>

## NvReorderThread

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtns.h, строка 2564 · function

```
void NvReorderThread(NvHitObject HitObj)
```

Передаёт управление NvReorderThread с аргументами HitObj, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 2564–2567

```
2566 Вызывает NvReorderThread(HitObj, 0, 0)
```

<a id="sym-932111"></a>

## __NvGetShflMaskFromWidth

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 80 · function

```
int __NvGetShflMaskFromWidth(uint width)
```

AST · строки 80–83

```
82 Возвращает ((NV_WARP_SIZE - width) << 8) | 0x1F
```

<a id="sym-932112"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 87 · function

```
void __NvReferenceUAVForOp(RWByteAddressBuffer uav)
```

AST · строки 87–92

```
89 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
90 Записывает в g_NvidiaExt[index].markUavRef значение 1
91 Вызывает uav.Store(index, 0)
```

<a id="sym-932113"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 94 · function

```
void __NvReferenceUAVForOp(RWTexture1D<float2> uav)
```

AST · строки 94–99

```
96 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
97 Записывает в g_NvidiaExt[index].markUavRef значение 1
98 Записывает в uav[index] значение float2(0,0)
```

<a id="sym-932114"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 101 · function

```
void __NvReferenceUAVForOp(RWTexture2D<float2> uav)
```

AST · строки 101–106

```
103 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
104 Записывает в g_NvidiaExt[index].markUavRef значение 1
105 Записывает в uav[uint2(index,index)] значение float2(0,0)
```

<a id="sym-932115"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 108 · function

```
void __NvReferenceUAVForOp(RWTexture3D<float2> uav)
```

AST · строки 108–113

```
110 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
111 Записывает в g_NvidiaExt[index].markUavRef значение 1
112 Записывает в uav[uint3(index,index,index)] значение float2(0,0)
```

<a id="sym-932116"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 115 · function

```
void __NvReferenceUAVForOp(RWTexture1D<float4> uav)
```

AST · строки 115–120

```
117 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
118 Записывает в g_NvidiaExt[index].markUavRef значение 1
119 Записывает в uav[index] значение float4(0,0,0,0)
```

<a id="sym-932117"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 122 · function

```
void __NvReferenceUAVForOp(RWTexture2D<float4> uav)
```

AST · строки 122–127

```
124 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
125 Записывает в g_NvidiaExt[index].markUavRef значение 1
126 Записывает в uav[uint2(index,index)] значение float4(0,0,0,0)
```

<a id="sym-932118"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 129 · function

```
void __NvReferenceUAVForOp(RWTexture3D<float4> uav)
```

AST · строки 129–134

```
131 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
132 Записывает в g_NvidiaExt[index].markUavRef значение 1
133 Записывает в uav[uint3(index,index,index)] значение float4(0,0,0,0)
```

<a id="sym-932119"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 136 · function

```
void __NvReferenceUAVForOp(RWTexture1D<float> uav)
```

AST · строки 136–141

```
138 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
139 Записывает в g_NvidiaExt[index].markUavRef значение 1
140 Записывает в uav[index] значение 0.0f
```

<a id="sym-932120"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 143 · function

```
void __NvReferenceUAVForOp(RWTexture2D<float> uav)
```

AST · строки 143–148

```
145 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
146 Записывает в g_NvidiaExt[index].markUavRef значение 1
147 Записывает в uav[uint2(index,index)] значение 0.0f
```

<a id="sym-932121"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 150 · function

```
void __NvReferenceUAVForOp(RWTexture3D<float> uav)
```

AST · строки 150–155

```
152 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
153 Записывает в g_NvidiaExt[index].markUavRef значение 1
154 Записывает в uav[uint3(index,index,index)] значение 0.0f
```

<a id="sym-932122"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 158 · function

```
void __NvReferenceUAVForOp(RWTexture1D<uint2> uav)
```

AST · строки 158–163

```
160 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
161 Записывает в g_NvidiaExt[index].markUavRef значение 1
162 Записывает в uav[index] значение uint2(0,0)
```

<a id="sym-932123"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 165 · function

```
void __NvReferenceUAVForOp(RWTexture2D<uint2> uav)
```

AST · строки 165–170

```
167 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
168 Записывает в g_NvidiaExt[index].markUavRef значение 1
169 Записывает в uav[uint2(index,index)] значение uint2(0,0)
```

<a id="sym-932124"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 172 · function

```
void __NvReferenceUAVForOp(RWTexture3D<uint2> uav)
```

AST · строки 172–177

```
174 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
175 Записывает в g_NvidiaExt[index].markUavRef значение 1
176 Записывает в uav[uint3(index,index,index)] значение uint2(0,0)
```

<a id="sym-932125"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 179 · function

```
void __NvReferenceUAVForOp(RWTexture1D<uint4> uav)
```

AST · строки 179–184

```
181 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
182 Записывает в g_NvidiaExt[index].markUavRef значение 1
183 Записывает в uav[index] значение uint4(0,0,0,0)
```

<a id="sym-932126"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 186 · function

```
void __NvReferenceUAVForOp(RWTexture2D<uint4> uav)
```

AST · строки 186–191

```
188 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
189 Записывает в g_NvidiaExt[index].markUavRef значение 1
190 Записывает в uav[uint2(index,index)] значение uint4(0,0,0,0)
```

<a id="sym-932127"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 193 · function

```
void __NvReferenceUAVForOp(RWTexture3D<uint4> uav)
```

AST · строки 193–198

```
195 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
196 Записывает в g_NvidiaExt[index].markUavRef значение 1
197 Записывает в uav[uint3(index,index,index)] значение uint4(0,0,0,0)
```

<a id="sym-932128"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 200 · function

```
void __NvReferenceUAVForOp(RWTexture1D<uint> uav)
```

AST · строки 200–205

```
202 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
203 Записывает в g_NvidiaExt[index].markUavRef значение 1
204 Записывает в uav[index] значение 0
```

<a id="sym-932129"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 207 · function

```
void __NvReferenceUAVForOp(RWTexture2D<uint> uav)
```

AST · строки 207–212

```
209 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
210 Записывает в g_NvidiaExt[index].markUavRef значение 1
211 Записывает в uav[uint2(index,index)] значение 0
```

<a id="sym-932130"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 214 · function

```
void __NvReferenceUAVForOp(RWTexture3D<uint> uav)
```

AST · строки 214–219

```
216 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
217 Записывает в g_NvidiaExt[index].markUavRef значение 1
218 Записывает в uav[uint3(index,index,index)] значение 0
```

<a id="sym-932131"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 221 · function

```
void __NvReferenceUAVForOp(RWTexture1D<int2> uav)
```

AST · строки 221–226

```
223 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
224 Записывает в g_NvidiaExt[index].markUavRef значение 1
225 Записывает в uav[index] значение int2(0,0)
```

<a id="sym-932132"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 228 · function

```
void __NvReferenceUAVForOp(RWTexture2D<int2> uav)
```

AST · строки 228–233

```
230 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
231 Записывает в g_NvidiaExt[index].markUavRef значение 1
232 Записывает в uav[uint2(index,index)] значение int2(0,0)
```

<a id="sym-932133"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 235 · function

```
void __NvReferenceUAVForOp(RWTexture3D<int2> uav)
```

AST · строки 235–240

```
237 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
238 Записывает в g_NvidiaExt[index].markUavRef значение 1
239 Записывает в uav[uint3(index,index,index)] значение int2(0,0)
```

<a id="sym-932134"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 242 · function

```
void __NvReferenceUAVForOp(RWTexture1D<int4> uav)
```

AST · строки 242–247

```
244 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
245 Записывает в g_NvidiaExt[index].markUavRef значение 1
246 Записывает в uav[index] значение int4(0,0,0,0)
```

<a id="sym-932135"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 249 · function

```
void __NvReferenceUAVForOp(RWTexture2D<int4> uav)
```

AST · строки 249–254

```
251 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
252 Записывает в g_NvidiaExt[index].markUavRef значение 1
253 Записывает в uav[uint2(index,index)] значение int4(0,0,0,0)
```

<a id="sym-932136"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 256 · function

```
void __NvReferenceUAVForOp(RWTexture3D<int4> uav)
```

AST · строки 256–261

```
258 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
259 Записывает в g_NvidiaExt[index].markUavRef значение 1
260 Записывает в uav[uint3(index,index,index)] значение int4(0,0,0,0)
```

<a id="sym-932137"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 263 · function

```
void __NvReferenceUAVForOp(RWTexture1D<int> uav)
```

AST · строки 263–268

```
265 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
266 Записывает в g_NvidiaExt[index].markUavRef значение 1
267 Записывает в uav[index] значение 0
```

<a id="sym-932138"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 270 · function

```
void __NvReferenceUAVForOp(RWTexture2D<int> uav)
```

AST · строки 270–275

```
272 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
273 Записывает в g_NvidiaExt[index].markUavRef значение 1
274 Записывает в uav[uint2(index,index)] значение 0
```

<a id="sym-932139"></a>

## __NvReferenceUAVForOp

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 277 · function

```
void __NvReferenceUAVForOp(RWTexture3D<int> uav)
```

AST · строки 277–282

```
279 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
280 Записывает в g_NvidiaExt[index].markUavRef значение 1
281 Записывает в uav[uint3(index,index,index)] значение 0
```

<a id="sym-932140"></a>

## __NvAtomicOpFP16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 304 · function

```
uint __NvAtomicOpFP16x2(RWByteAddressBuffer uav,uint byteAddress,uint fp16x2Val,uint atomicOpType)
```

AST · строки 304–314

```
306 Вызывает __NvReferenceUAVForOp(uav)
307 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
308 Записывает в g_NvidiaExt[index].src0u.x значение byteAddress
309 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val
310 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
311 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
313 Возвращает g_NvidiaExt[index].dst0u.x
```

<a id="sym-932141"></a>

## __NvAtomicOpFP16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 325 · function

```
uint __NvAtomicOpFP16x2(RWTexture1D<float2> uav,uint address,uint fp16x2Val,uint atomicOpType)
```

AST · строки 325–335

```
327 Вызывает __NvReferenceUAVForOp(uav)
328 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
329 Записывает в g_NvidiaExt[index].src0u.x значение address
330 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val
331 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
332 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
334 Возвращает g_NvidiaExt[index].dst0u.x
```

<a id="sym-932142"></a>

## __NvAtomicOpFP16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 337 · function

```
uint __NvAtomicOpFP16x2(RWTexture2D<float2> uav,uint2 address,uint fp16x2Val,uint atomicOpType)
```

AST · строки 337–347

```
339 Вызывает __NvReferenceUAVForOp(uav)
340 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
341 Записывает в g_NvidiaExt[index].src0u.xy значение address
342 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val
343 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
344 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
346 Возвращает g_NvidiaExt[index].dst0u.x
```

<a id="sym-932143"></a>

## __NvAtomicOpFP16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 349 · function

```
uint __NvAtomicOpFP16x2(RWTexture3D<float2> uav,uint3 address,uint fp16x2Val,uint atomicOpType)
```

AST · строки 349–359

```
351 Вызывает __NvReferenceUAVForOp(uav)
352 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
353 Записывает в g_NvidiaExt[index].src0u.xyz значение address
354 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val
355 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
356 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
358 Возвращает g_NvidiaExt[index].dst0u.x
```

<a id="sym-932144"></a>

## __NvAtomicOpFP16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 371 · function

```
uint2 __NvAtomicOpFP16x2(RWTexture1D<float4> uav,uint address,uint2 fp16x2Val,uint atomicOpType)
```

AST · строки 371–395

```
373 Вызывает __NvReferenceUAVForOp(uav)
376 Объявляет — uint2 retVal;
379 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
380 Записывает в g_NvidiaExt[index].src0u.x значение address * 2
381 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.x
382 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
383 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
384 Записывает в retVal.x значение g_NvidiaExt[index].dst0u.x
387 Записывает в index значение g_NvidiaExt.IncrementCounter()
388 Записывает в g_NvidiaExt[index].src0u.x значение address * 2 + 1
389 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.y
390 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
391 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
392 Записывает в retVal.y значение g_NvidiaExt[index].dst0u.x
394 Возвращает retVal
```

<a id="sym-932145"></a>

## __NvAtomicOpFP16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 397 · function

```
uint2 __NvAtomicOpFP16x2(RWTexture2D<float4> uav,uint2 address,uint2 fp16x2Val,uint atomicOpType)
```

AST · строки 397–423

```
399 Вызывает __NvReferenceUAVForOp(uav)
402 Объявляет — uint2 retVal;
405 Объявляет — uint2 addressTemp = uint2(address.x * 2, address.y);
406 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
407 Записывает в g_NvidiaExt[index].src0u.xy значение addressTemp
408 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.x
409 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
410 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
411 Записывает в retVal.x значение g_NvidiaExt[index].dst0u.x
414 Операция — addressTemp.x++
415 Записывает в index значение g_NvidiaExt.IncrementCounter()
416 Записывает в g_NvidiaExt[index].src0u.xy значение addressTemp
417 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.y
418 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
419 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
420 Записывает в retVal.y значение g_NvidiaExt[index].dst0u.x
422 Возвращает retVal
```

<a id="sym-932146"></a>

## __NvAtomicOpFP16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 425 · function

```
uint2 __NvAtomicOpFP16x2(RWTexture3D<float4> uav,uint3 address,uint2 fp16x2Val,uint atomicOpType)
```

AST · строки 425–451

```
427 Вызывает __NvReferenceUAVForOp(uav)
430 Объявляет — uint2 retVal;
433 Объявляет — uint3 addressTemp = uint3(address.x * 2, address.y, address.z);
434 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
435 Записывает в g_NvidiaExt[index].src0u.xyz значение addressTemp
436 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.x
437 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
438 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
439 Записывает в retVal.x значение g_NvidiaExt[index].dst0u.x
442 Операция — addressTemp.x++
443 Записывает в index значение g_NvidiaExt.IncrementCounter()
444 Записывает в g_NvidiaExt[index].src0u.xyz значение addressTemp
445 Записывает в g_NvidiaExt[index].src1u.x значение fp16x2Val.y
446 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
447 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP16_ATOMIC
448 Записывает в retVal.y значение g_NvidiaExt[index].dst0u.x
450 Возвращает retVal
```

<a id="sym-932147"></a>

## __fp32x2Tofp16x2

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 453 · function

```
uint __fp32x2Tofp16x2(float2 val)
```

AST · строки 453–456

```
455 Возвращает (f32tof16(val.y)<<16) | f32tof16(val.x)
```

<a id="sym-932148"></a>

## __fp32x4Tofp16x4

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 458 · function

```
uint2 __fp32x4Tofp16x4(float4 val)
```

AST · строки 458–461

```
460 Возвращает uint2( (f32tof16(val.y)<<16) | f32tof16(val.x), (f32tof16(val.w)<<16) | f32tof16(val.z) )
```

<a id="sym-932149"></a>

## __NvAtomicAddFP32

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 469 · function

```
float __NvAtomicAddFP32(RWByteAddressBuffer uav,uint byteAddress,float val)
```

AST · строки 469–479

```
471 Вызывает __NvReferenceUAVForOp(uav)
472 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
473 Записывает в g_NvidiaExt[index].src0u.x значение byteAddress
474 Записывает в g_NvidiaExt[index].src1u.x значение asuint(val)
475 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_ADD
476 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP32_ATOMIC
478 Возвращает asfloat(g_NvidiaExt[index].dst0u.x)
```

<a id="sym-932150"></a>

## __NvAtomicAddFP32

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 481 · function

```
float __NvAtomicAddFP32(RWTexture1D<float> uav,uint address,float val)
```

AST · строки 481–491

```
483 Вызывает __NvReferenceUAVForOp(uav)
484 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
485 Записывает в g_NvidiaExt[index].src0u.x значение address
486 Записывает в g_NvidiaExt[index].src1u.x значение asuint(val)
487 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_ADD
488 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP32_ATOMIC
490 Возвращает asfloat(g_NvidiaExt[index].dst0u.x)
```

<a id="sym-932151"></a>

## __NvAtomicAddFP32

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 493 · function

```
float __NvAtomicAddFP32(RWTexture2D<float> uav,uint2 address,float val)
```

AST · строки 493–503

```
495 Вызывает __NvReferenceUAVForOp(uav)
496 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
497 Записывает в g_NvidiaExt[index].src0u.xy значение address
498 Записывает в g_NvidiaExt[index].src1u.x значение asuint(val)
499 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_ADD
500 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP32_ATOMIC
502 Возвращает asfloat(g_NvidiaExt[index].dst0u.x)
```

<a id="sym-932152"></a>

## __NvAtomicAddFP32

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 505 · function

```
float __NvAtomicAddFP32(RWTexture3D<float> uav,uint3 address,float val)
```

AST · строки 505–515

```
507 Вызывает __NvReferenceUAVForOp(uav)
508 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
509 Записывает в g_NvidiaExt[index].src0u.xyz значение address
510 Записывает в g_NvidiaExt[index].src1u.x значение asuint(val)
511 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_ADD
512 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FP32_ATOMIC
514 Возвращает asfloat(g_NvidiaExt[index].dst0u.x)
```

<a id="sym-932153"></a>

## __NvAtomicCompareExchangeUINT64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 525 · function

```
uint2 __NvAtomicCompareExchangeUINT64(RWByteAddressBuffer uav,uint byteAddress,uint2 compareValue,uint2 value)
```

AST · строки 525–537

```
527 Вызывает __NvReferenceUAVForOp(uav)
529 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
530 Записывает в g_NvidiaExt[index].src0u.x значение byteAddress
531 Записывает в g_NvidiaExt[index].src1u.xy значение compareValue
532 Записывает в g_NvidiaExt[index].src1u.zw значение value
533 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_CAS
534 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
536 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-932154"></a>

## __NvAtomicOpUINT64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 539 · function

```
uint2 __NvAtomicOpUINT64(RWByteAddressBuffer uav,uint byteAddress,uint2 value,uint atomicOpType)
```

AST · строки 539–550

```
541 Вызывает __NvReferenceUAVForOp(uav)
543 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
544 Записывает в g_NvidiaExt[index].src0u.x значение byteAddress
545 Записывает в g_NvidiaExt[index].src1u.xy значение value
546 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
547 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
549 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-932155"></a>

## __NvAtomicCompareExchangeUINT64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 552 · function

```
uint2 __NvAtomicCompareExchangeUINT64(RWTexture1D<uint2> uav,uint address,uint2 compareValue,uint2 value)
```

AST · строки 552–564

```
554 Вызывает __NvReferenceUAVForOp(uav)
556 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
557 Записывает в g_NvidiaExt[index].src0u.x значение address
558 Записывает в g_NvidiaExt[index].src1u.xy значение compareValue
559 Записывает в g_NvidiaExt[index].src1u.zw значение value
560 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_CAS
561 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
563 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-932156"></a>

## __NvAtomicOpUINT64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 566 · function

```
uint2 __NvAtomicOpUINT64(RWTexture1D<uint2> uav,uint address,uint2 value,uint atomicOpType)
```

AST · строки 566–577

```
568 Вызывает __NvReferenceUAVForOp(uav)
570 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
571 Записывает в g_NvidiaExt[index].src0u.x значение address
572 Записывает в g_NvidiaExt[index].src1u.xy значение value
573 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
574 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
576 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-932157"></a>

## __NvAtomicCompareExchangeUINT64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 579 · function

```
uint2 __NvAtomicCompareExchangeUINT64(RWTexture2D<uint2> uav,uint2 address,uint2 compareValue,uint2 value)
```

AST · строки 579–591

```
581 Вызывает __NvReferenceUAVForOp(uav)
583 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
584 Записывает в g_NvidiaExt[index].src0u.xy значение address
585 Записывает в g_NvidiaExt[index].src1u.xy значение compareValue
586 Записывает в g_NvidiaExt[index].src1u.zw значение value
587 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_CAS
588 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
590 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-932158"></a>

## __NvAtomicOpUINT64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 593 · function

```
uint2 __NvAtomicOpUINT64(RWTexture2D<uint2> uav,uint2 address,uint2 value,uint atomicOpType)
```

AST · строки 593–604

```
595 Вызывает __NvReferenceUAVForOp(uav)
597 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
598 Записывает в g_NvidiaExt[index].src0u.xy значение address
599 Записывает в g_NvidiaExt[index].src1u.xy значение value
600 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
601 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
603 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-932159"></a>

## __NvAtomicCompareExchangeUINT64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 606 · function

```
uint2 __NvAtomicCompareExchangeUINT64(RWTexture3D<uint2> uav,uint3 address,uint2 compareValue,uint2 value)
```

AST · строки 606–618

```
608 Вызывает __NvReferenceUAVForOp(uav)
610 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
611 Записывает в g_NvidiaExt[index].src0u.xyz значение address
612 Записывает в g_NvidiaExt[index].src1u.xy значение compareValue
613 Записывает в g_NvidiaExt[index].src1u.zw значение value
614 Записывает в g_NvidiaExt[index].src2u.x значение NV_EXTN_ATOM_CAS
615 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
617 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-932160"></a>

## __NvAtomicOpUINT64

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 620 · function

```
uint2 __NvAtomicOpUINT64(RWTexture3D<uint2> uav,uint3 address,uint2 value,uint atomicOpType)
```

AST · строки 620–631

```
622 Вызывает __NvReferenceUAVForOp(uav)
624 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
625 Записывает в g_NvidiaExt[index].src0u.xyz значение address
626 Записывает в g_NvidiaExt[index].src1u.xy значение value
627 Записывает в g_NvidiaExt[index].src2u.x значение atomicOpType
628 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_UINT64_ATOMIC
630 Возвращает g_NvidiaExt[index].dst0u.xy
```

<a id="sym-932161"></a>

## __NvFootprint

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 634 · function

```
uint4 __NvFootprint(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint footprintmode,uint gran,int3 offset=int3 (0,0,0))
```

AST · строки 634–657

```
636 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
637 Записывает в g_NvidiaExt[index].src0u.x значение texIndex
638 Записывает в g_NvidiaExt[index].src0u.y значение smpIndex
639 Записывает в g_NvidiaExt[index].src1u.xyz значение asuint(location)
640 Записывает в g_NvidiaExt[index].src1u.w значение gran
641 Записывает в g_NvidiaExt[index].src3u.x значение texSpace
642 Записывает в g_NvidiaExt[index].src3u.y значение smpSpace
643 Записывает в g_NvidiaExt[index].src3u.z значение texType
644 Записывает в g_NvidiaExt[index].src3u.w значение footprintmode
645 Записывает в g_NvidiaExt[index].src4u.xyz значение asuint(offset)
647 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FOOTPRINT
648 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 4
651 Объявляет — uint4 op;
652 Записывает в op.x значение g_NvidiaExt.IncrementCounter()
653 Записывает в op.y значение g_NvidiaExt.IncrementCounter()
654 Записывает в op.z значение g_NvidiaExt.IncrementCounter()
655 Записывает в op.w значение g_NvidiaExt.IncrementCounter()
656 Возвращает op
```

<a id="sym-932162"></a>

## __NvFootprintBias

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 659 · function

```
uint4 __NvFootprintBias(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint footprintmode,uint gran,float bias,int3 offset=int3 (0,0,0))
```

AST · строки 659–683

```
661 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
662 Записывает в g_NvidiaExt[index].src0u.x значение texIndex
663 Записывает в g_NvidiaExt[index].src0u.y значение smpIndex
664 Записывает в g_NvidiaExt[index].src1u.xyz значение asuint(location)
665 Записывает в g_NvidiaExt[index].src1u.w значение gran
666 Записывает в g_NvidiaExt[index].src2u.x значение asuint(bias)
667 Записывает в g_NvidiaExt[index].src3u.x значение texSpace
668 Записывает в g_NvidiaExt[index].src3u.y значение smpSpace
669 Записывает в g_NvidiaExt[index].src3u.z значение texType
670 Записывает в g_NvidiaExt[index].src3u.w значение footprintmode
671 Записывает в g_NvidiaExt[index].src4u.xyz значение asuint(offset)
673 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FOOTPRINT_BIAS
674 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 4
677 Объявляет — uint4 op;
678 Записывает в op.x значение g_NvidiaExt.IncrementCounter()
679 Записывает в op.y значение g_NvidiaExt.IncrementCounter()
680 Записывает в op.z значение g_NvidiaExt.IncrementCounter()
681 Записывает в op.w значение g_NvidiaExt.IncrementCounter()
682 Возвращает op
```

<a id="sym-932163"></a>

## __NvFootprintLevel

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 685 · function

```
uint4 __NvFootprintLevel(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint footprintmode,uint gran,float lodLevel,int3 offset=int3 (0,0,0))
```

AST · строки 685–709

```
687 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
688 Записывает в g_NvidiaExt[index].src0u.x значение texIndex
689 Записывает в g_NvidiaExt[index].src0u.y значение smpIndex
690 Записывает в g_NvidiaExt[index].src1u.xyz значение asuint(location)
691 Записывает в g_NvidiaExt[index].src1u.w значение gran
692 Записывает в g_NvidiaExt[index].src2u.x значение asuint(lodLevel)
693 Записывает в g_NvidiaExt[index].src3u.x значение texSpace
694 Записывает в g_NvidiaExt[index].src3u.y значение smpSpace
695 Записывает в g_NvidiaExt[index].src3u.z значение texType
696 Записывает в g_NvidiaExt[index].src3u.w значение footprintmode
697 Записывает в g_NvidiaExt[index].src4u.xyz значение asuint(offset)
699 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FOOTPRINT_LEVEL
700 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 4
703 Объявляет — uint4 op;
704 Записывает в op.x значение g_NvidiaExt.IncrementCounter()
705 Записывает в op.y значение g_NvidiaExt.IncrementCounter()
706 Записывает в op.z значение g_NvidiaExt.IncrementCounter()
707 Записывает в op.w значение g_NvidiaExt.IncrementCounter()
708 Возвращает op
```

<a id="sym-932164"></a>

## __NvFootprintGrad

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 711 · function

```
uint4 __NvFootprintGrad(uint texSpace,uint texIndex,uint smpSpace,uint smpIndex,uint texType,float3 location,uint footprintmode,uint gran,float3 ddx,float3 ddy,int3 offset=int3 (0,0,0))
```

AST · строки 711–735

```
713 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
714 Записывает в g_NvidiaExt[index].src0u.x значение texIndex
715 Записывает в g_NvidiaExt[index].src0u.y значение smpIndex
716 Записывает в g_NvidiaExt[index].src1u.xyz значение asuint(location)
717 Записывает в g_NvidiaExt[index].src1u.w значение gran
718 Записывает в g_NvidiaExt[index].src2u.xyz значение asuint(ddx)
719 Записывает в g_NvidiaExt[index].src5u.xyz значение asuint(ddy)
720 Записывает в g_NvidiaExt[index].src3u.x значение texSpace
721 Записывает в g_NvidiaExt[index].src3u.y значение smpSpace
722 Записывает в g_NvidiaExt[index].src3u.z значение texType
723 Записывает в g_NvidiaExt[index].src3u.w значение footprintmode
724 Записывает в g_NvidiaExt[index].src4u.xyz значение asuint(offset)
725 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_FOOTPRINT_GRAD
726 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 4
729 Объявляет — uint4 op;
730 Записывает в op.x значение g_NvidiaExt.IncrementCounter()
731 Записывает в op.y значение g_NvidiaExt.IncrementCounter()
732 Записывает в op.z значение g_NvidiaExt.IncrementCounter()
733 Записывает в op.w значение g_NvidiaExt.IncrementCounter()
734 Возвращает op
```

<a id="sym-932165"></a>

## __NvGetSpecial

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 738 · function

```
uint __NvGetSpecial(uint subOpCode)
```

AST · строки 738–744

```
740 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
741 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_GET_SPECIAL
742 Записывает в g_NvidiaExt[index].src0u.x значение subOpCode
743 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932166"></a>

## __NvShflGeneric

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 747 · function

```
int __NvShflGeneric(int val,uint srcLane,uint maskClampVal,out uint laneValid)
```

AST · строки 747–758

```
749 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
750 Записывает в g_NvidiaExt[index].src0u.x значение val
751 Записывает в g_NvidiaExt[index].src0u.y значение srcLane
752 Записывает в g_NvidiaExt[index].src0u.z значение maskClampVal
753 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_SHFL_GENERIC
754 Записывает в g_NvidiaExt[index].numOutputsForIncCounter значение 2
756 Записывает в laneValid значение asuint(g_NvidiaExt.IncrementCounter())
757 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932167"></a>

## __NvRtGetCandidateClusterID

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 766 · function

```
uint __NvRtGetCandidateClusterID(uint rqFlags)
```

AST · строки 766–772

```
768 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
769 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_GET_CANDIDATE_CLUSTER_ID
770 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
771 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932168"></a>

## __NvRtGetCommittedClusterID

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 774 · function

```
uint __NvRtGetCommittedClusterID(uint rqFlags)
```

AST · строки 774–780

```
776 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
777 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_GET_COMMITTED_CLUSTER_ID
778 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
779 Возвращает g_NvidiaExt.IncrementCounter()
```

<a id="sym-932169"></a>

## __NvRtCandidateTriangleObjectPositions

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 782 · function

```
float3x3 __NvRtCandidateTriangleObjectPositions(uint rqFlags)
```

AST · строки 782–799

```
784 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
785 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_TRIANGLE_OBJECT_POSITIONS
786 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
788 Объявляет — float3x3 ret;
789 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
790 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
791 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
792 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
793 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
794 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
795 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
796 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
797 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
798 Возвращает ret
```

<a id="sym-932170"></a>

## __NvRtCommittedTriangleObjectPositions

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 801 · function

```
float3x3 __NvRtCommittedTriangleObjectPositions(uint rqFlags)
```

AST · строки 801–818

```
803 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
804 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_TRIANGLE_OBJECT_POSITIONS
805 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
807 Объявляет — float3x3 ret;
808 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
809 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
810 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
811 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
812 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
813 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
814 Записывает в ret[2][0] значение asfloat(g_NvidiaExt.IncrementCounter())
815 Записывает в ret[2][1] значение asfloat(g_NvidiaExt.IncrementCounter())
816 Записывает в ret[2][2] значение asfloat(g_NvidiaExt.IncrementCounter())
817 Возвращает ret
```

<a id="sym-932171"></a>

## __NvRtCandidateIsNonOpaqueSphere

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 820 · function

```
bool __NvRtCandidateIsNonOpaqueSphere(uint rqFlags)
```

AST · строки 820–827

```
822 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
823 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_IS_NONOPAQUE_SPHERE
824 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
825 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
826 Возвращает ret != 0
```

<a id="sym-932172"></a>

## __NvRtCandidateIsNonOpaqueLss

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 829 · function

```
bool __NvRtCandidateIsNonOpaqueLss(uint rqFlags)
```

AST · строки 829–836

```
831 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
832 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_IS_NONOPAQUE_LSS
833 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
834 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
835 Возвращает ret != 0
```

<a id="sym-932173"></a>

## __NvRtCandidateLssHitParameter

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 838 · function

```
float __NvRtCandidateLssHitParameter(uint rqFlags)
```

AST · строки 838–845

```
840 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
841 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_LSS_HIT_PARAMETER
842 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
843 Объявляет — float ret = asfloat(g_NvidiaExt.IncrementCounter());
844 Возвращает ret
```

<a id="sym-932174"></a>

## __NvRtCandidateSphereObjectPositionAndRadius

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 847 · function

```
float4 __NvRtCandidateSphereObjectPositionAndRadius(uint rqFlags)
```

AST · строки 847–859

```
849 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
850 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_SPHERE_OBJECT_POSITION_AND_RADIUS
851 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
853 Объявляет — float4 ret;
854 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
855 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
856 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
857 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
858 Возвращает ret
```

<a id="sym-932175"></a>

## __NvRtCandidateLssObjectPositionsAndRadii

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 861 · function

```
float2x4 __NvRtCandidateLssObjectPositionsAndRadii(uint rqFlags)
```

AST · строки 861–877

```
863 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
864 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_LSS_OBJECT_POSITIONS_AND_RADII
865 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
867 Объявляет — float2x4 ret;
868 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
869 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
870 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
871 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
872 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
873 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
874 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
875 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
876 Возвращает ret
```

<a id="sym-932176"></a>

## __NvRtCandidateBuiltinPrimitiveRayT

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 879 · function

```
float __NvRtCandidateBuiltinPrimitiveRayT(uint rqFlags)
```

AST · строки 879–886

```
881 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
882 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_CANDIDATE_BUILTIN_PRIMITIVE_RAY_T
883 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
884 Объявляет — float ret = asfloat(g_NvidiaExt.IncrementCounter());
885 Возвращает ret
```

<a id="sym-932177"></a>

## __NvRtCommittedIsSphere

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 888 · function

```
bool __NvRtCommittedIsSphere(uint rqFlags)
```

AST · строки 888–895

```
890 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
891 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_IS_SPHERE
892 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
893 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
894 Возвращает ret != 0
```

<a id="sym-932178"></a>

## __NvRtCommittedIsLss

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 897 · function

```
bool __NvRtCommittedIsLss(uint rqFlags)
```

AST · строки 897–904

```
899 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
900 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_IS_LSS
901 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
902 Объявляет — uint ret = g_NvidiaExt.IncrementCounter();
903 Возвращает ret != 0
```

<a id="sym-932179"></a>

## __NvRtCommittedLssHitParameter

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 906 · function

```
float __NvRtCommittedLssHitParameter(uint rqFlags)
```

AST · строки 906–913

```
908 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
909 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_LSS_HIT_PARAMETER
910 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
911 Объявляет — float ret = asfloat(g_NvidiaExt.IncrementCounter());
912 Возвращает ret
```

<a id="sym-932180"></a>

## __NvRtCommittedSphereObjectPositionAndRadius

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 915 · function

```
float4 __NvRtCommittedSphereObjectPositionAndRadius(uint rqFlags)
```

AST · строки 915–927

```
917 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
918 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_SPHERE_OBJECT_POSITION_AND_RADIUS
919 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
921 Объявляет — float4 ret;
922 Записывает в ret[0] значение asfloat(g_NvidiaExt.IncrementCounter())
923 Записывает в ret[1] значение asfloat(g_NvidiaExt.IncrementCounter())
924 Записывает в ret[2] значение asfloat(g_NvidiaExt.IncrementCounter())
925 Записывает в ret[3] значение asfloat(g_NvidiaExt.IncrementCounter())
926 Возвращает ret
```

<a id="sym-932181"></a>

## __NvRtCommittedLssObjectPositionsAndRadii

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 929 · function

```
float2x4 __NvRtCommittedLssObjectPositionsAndRadii(uint rqFlags)
```

AST · строки 929–945

```
931 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
932 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMITTED_LSS_OBJECT_POSITIONS_AND_RADII
933 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
935 Объявляет — float2x4 ret;
936 Записывает в ret[0][0] значение asfloat(g_NvidiaExt.IncrementCounter())
937 Записывает в ret[0][1] значение asfloat(g_NvidiaExt.IncrementCounter())
938 Записывает в ret[0][2] значение asfloat(g_NvidiaExt.IncrementCounter())
939 Записывает в ret[0][3] значение asfloat(g_NvidiaExt.IncrementCounter())
940 Записывает в ret[1][0] значение asfloat(g_NvidiaExt.IncrementCounter())
941 Записывает в ret[1][1] значение asfloat(g_NvidiaExt.IncrementCounter())
942 Записывает в ret[1][2] значение asfloat(g_NvidiaExt.IncrementCounter())
943 Записывает в ret[1][3] значение asfloat(g_NvidiaExt.IncrementCounter())
944 Возвращает ret
```

<a id="sym-932182"></a>

## __NvRtCommitNonOpaqueBuiltinPrimitiveHit

Shaders/Shared/ThirdParty/NVIDIA/nvHLSLExtnsInternal.h, строка 947 · function

```
void __NvRtCommitNonOpaqueBuiltinPrimitiveHit(uint rqFlags)
```

AST · строки 947–953

```
949 Объявляет — uint index = g_NvidiaExt.IncrementCounter();
950 Записывает в g_NvidiaExt[index].opcode значение NV_EXTN_OP_RT_COMMIT_NONOPAQUE_BUILTIN_PRIMITIVE_HIT
951 Записывает в g_NvidiaExt[index].src0u.x значение rqFlags
952 Объявляет — uint handle = g_NvidiaExt.IncrementCounter();
```

<a id="sym-932183"></a>

## RayTriangleIntersectionMollerTrumbore

Shaders/Shared/ThirdParty/RayTriangleIntersection.h, строка 5 · function

```
bool RayTriangleIntersectionMollerTrumbore(float3 RayOrigin,float3 RayDirection,float3 Vertex0,float3 Vertex1,float3 Vertex2,out float IntersectionT,out float2 Barycentrics)
```

AST · строки 5–36

```
7 Объявляет — const float Epsilon = 1e-9;
9 Объявляет — const float3 E1 = Vertex1 - Vertex0;
10 Объявляет — const float3 E2 = Vertex2 - Vertex0;
11 Объявляет — const float3 P = cross(RayDirection, E2);
12 Объявляет — const float Det = dot(E1, P);
13 Ветка препроцессора — #if BACKFACE_CULLING
14   Если (Det < Epsilon)
14     Возвращает false
15   Ветка препроцессора — #else
16     Если (Det > -Epsilon && Det < Epsilon)
16       Возвращает false
18 Объявляет — const float InvDet = rcp(Det);
20 Объявляет — const float3 T = RayOrigin - Vertex0;
21 Объявляет — float U = dot(T, P) * InvDet;
22 Если (U < 0 || U > 1)
22   Возвращает false
24 Объявляет — float3 Q = cross(T, E1);
25 Объявляет — float V = dot(RayDirection, Q) * InvDet;
26 Если (V < 0 || U + V > 1)
26   Возвращает false
28 Объявляет — const float t = dot(E2, Q) * InvDet;
29 Если (t <= 0)
29   Возвращает false
32 Записывает в Barycentrics значение float2(1 - U - V, U)
33 Записывает в IntersectionT значение t
35 Возвращает true
```

<a id="sym-932184"></a>

## MaxDimension

Shaders/Shared/ThirdParty/RayTriangleIntersection.h, строка 39 · function

```
uint MaxDimension(float3 V)
```

AST · строки 39–42

```
41 Возвращает V.y > V.x ? (V.z > V.y ? 2 : 1) : (V.z > V.x ? 2 : 0)
```

<a id="sym-932185"></a>

## RayTriangleIntersectionWatertight

Shaders/Shared/ThirdParty/RayTriangleIntersection.h, строка 44 · function

```
bool RayTriangleIntersectionWatertight(float3 RayOrigin,float3 RayDirection,float3 Vertex0,float3 Vertex1,float3 Vertex2,out float IntersectionT,out float2 Barycentrics)
```

AST · строки 44–100

```
46 Объявляет — int kz = MaxDimension(abs(RayDirection));
47 Объявляет — int kx = kz + 1;
47 Если (kx == 3)
47   Записывает в kx значение 0
48 Объявляет — int ky = kx + 1;
48 Если (ky == 3)
48   Записывает в ky значение 0
50 Если (RayDirection[kz] < 0.0f)
52   Объявляет — int temp = kx;
53   Записывает в kx значение ky
54   Записывает в ky значение temp
57 Объявляет — const float3 ShearConstant = float3(RayDirection[kx], RayDirection[ky], 1.0f) * rcp(RayDirection[kz]);
59 Объявляет — const float3 A = Vertex0 - RayOrigin;
60 Объявляет — const float3 B = Vertex1 - RayOrigin;
61 Объявляет — const float3 C = Vertex2 - RayOrigin;
63 Объявляет — const float Ax = A[kx] - ShearConstant.x * A[kz];
64 Объявляет — const float Ay = A[ky] - ShearConstant.y * A[kz];
65 Объявляет — const float Bx = B[kx] - ShearConstant.x * B[kz];
66 Объявляет — const float By = B[ky] - ShearConstant.y * B[kz];
67 Объявляет — const float Cx = C[kx] - ShearConstant.x * C[kz];
68 Объявляет — const float Cy = C[ky] - ShearConstant.y * C[kz];
70 Объявляет — float3 UVW;
71 Записывает в UVW.x значение Cx * By - Cy * Bx
72 Записывает в UVW.y значение Ax * Cy - Ay * Cx
73 Записывает в UVW.z значение Bx * Ay - By * Ax
75 Если (any(UVW == 0.0f))
80 Ветка препроцессора — #if BACKFACE_CULLING
81   Если (any(UVW < 0.0f))
81     Возвращает false
82   Ветка препроцессора — #else
83     Если (any(UVW < 0.0f) && any(UVW > 0.0f))
83       Возвращает false
86 Объявляет — const float Det = dot(UVW, 1.0f);
87 Если (Det == 0.0f)
87   Возвращает false
89 Объявляет — const float3 ScaledZ = ShearConstant.z * float3(A[kz], B[kz], C[kz]);
90 Объявляет — const float T = dot(UVW, ScaledZ);
92 Если (Det < 0 && T >= 0)
92   Возвращает false
93 Если (Det > 0 && T <= 0)
93   Возвращает false
95 Объявляет — const float InvDet = rcp(Det);
96 Записывает в Barycentrics значение UVW.xy * InvDet
97 Записывает в IntersectionT значение T * InvDet
99 Возвращает true
```

<a id="sym-932186"></a>

## UE::HLSL::GetMipLevelLocal

Shaders/Shared/VirtualShadowMapDefinitions.h, строка 178 · function

```
uint UE::HLSL::GetMipLevelLocal(float Footprint,uint MipMode,float ShadowMapResolutionLodBias,float GlobalResolutionLodBias,float ExtraBias=0.0f)
```

AST · строки 178–196

```
180 Объявляет — float MipLevelFloat = log2(Footprint) + ShadowMapResolutionLodBias + GlobalResolutionLodBias + ExtraBias;
181 Объявляет — uint MipLevel = uint(max(floor(MipLevelFloat), 0.0f));
182 Записывает в MipLevel значение min(MipLevel, (VSM_MAX_MIP_LEVELS - 1U))
184 Если (MipMode == 1)
187   Обновляет MipLevel операцией &= с ~(1U)
189 Иначе
189   Если (MipMode == 2)
192     Обновляет MipLevel операцией |= с 1U
195 Возвращает MipLevel
```

<a id="sym-932187"></a>

## LinearTo709Branchless

Shaders/StandaloneRenderer/D3D/GammaCorrectionCommon.hlsl, строка 4 · function

```
half3 LinearTo709Branchless(half3 lin)
```

AST · строки 4–7

```
6 Возвращает min(lin * 4.5, pow(max(lin, 0.018), 0.45) * 1.099 - 0.099)
```

<a id="sym-932188"></a>

## LinearToSrgbBranchless

Shaders/StandaloneRenderer/D3D/GammaCorrectionCommon.hlsl, строка 9 · function

```
half3 LinearToSrgbBranchless(half3 lin)
```

AST · строки 9–14

```
11 Возвращает min(lin * 12.92, pow(max(lin, 0.00313067), 1.0/2.4) * 1.055 - 0.055)
```

<a id="sym-932189"></a>

## LinearToSrgbBranchingChannel

Shaders/StandaloneRenderer/D3D/GammaCorrectionCommon.hlsl, строка 16 · function

```
half LinearToSrgbBranchingChannel(half lin)
```

AST · строки 16–20

```
18 Если (lin < 0.00313067)
18   Возвращает lin * 12.92
19 Возвращает pow(lin, (1.0/2.4)) * 1.055 - 0.055
```

<a id="sym-932190"></a>

## LinearToSrgbBranching

Shaders/StandaloneRenderer/D3D/GammaCorrectionCommon.hlsl, строка 22 · function

```
half3 LinearToSrgbBranching(half3 lin)
```

AST · строки 22–28

```
24 Возвращает half3( LinearToSrgbBranchingChannel(lin.r), LinearToSrgbBranchingChannel(lin.g), LinearToSrgbBranchingChannel(lin.b))
```

<a id="sym-932191"></a>

## sRGBToLinear

Shaders/StandaloneRenderer/D3D/GammaCorrectionCommon.hlsl, строка 30 · function

```
half3 sRGBToLinear(half3 Color)
```

AST · строки 30–33

```
32 Возвращает Color > 0.04045 ? pow( Color * (1.0 / 1.055) + 0.0521327, 2.4 ) : Color * (1.0 / 12.92)
```

<a id="sym-932192"></a>

## ApplyGammaCorrection

Shaders/StandaloneRenderer/D3D/GammaCorrectionCommon.hlsl, строка 38 · function

```
half3 ApplyGammaCorrection(float3 LinearColor,float GammaCurveRatio)
```

AST · строки 38–56

```
41 Объявляет — float3 CorrectedColor = pow(LinearColor, GammaCurveRatio);
43 Ветка препроцессора — #if MAC
45   Записывает в CorrectedColor значение pow(CorrectedColor, 1.0/2.2)
46   Ветка препроцессора — #else
47     Ветка препроцессора — #if USE_709
49       Записывает в CorrectedColor значение LinearTo709Branchless(CorrectedColor)
50       Ветка препроцессора — #else
51         Записывает в CorrectedColor значение LinearToSrgbBranching(CorrectedColor)
55 Возвращает CorrectedColor
```

<a id="sym-932193"></a>

## Hue

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 43 · function

```
float3 Hue(float H)
```

AST · строки 43–49

```
45 Объявляет — float R = abs(H * 6 - 3) - 1;
46 Объявляет — float G = 2 - abs(H * 6 - 2);
47 Объявляет — float B = 2 - abs(H * 6 - 4);
48 Возвращает saturate( float3(R,G,B) )
```

<a id="sym-932194"></a>

## GammaCorrect

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 51 · function

```
float3 GammaCorrect(float3 InColor)
```

AST · строки 51–61

```
53 Объявляет — float3 CorrectedColor = InColor;
55 Если ( GammaValues.y != 1.0f )
57   Записывает в CorrectedColor значение ApplyGammaCorrection(CorrectedColor, GammaValues.x)
60 Возвращает CorrectedColor
```

<a id="sym-932195"></a>

## GetGrayscaleFontElementColor

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 63 · function

```
float4 GetGrayscaleFontElementColor(VertexOut InVertex)
```

AST · строки 63–70

```
65 Объявляет — float4 OutColor = InVertex.Color;
67 Обновляет OutColor.a операцией *= с ElementTexture.Sample(ElementTextureSampler, InVertex.TextureCoordinates.xy).a
69 Возвращает OutColor
```

<a id="sym-932196"></a>

## GetColorFontElementColor

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 72 · function

```
float4 GetColorFontElementColor(VertexOut InVertex)
```

AST · строки 72–79

```
74 Объявляет — float4 OutColor = InVertex.Color;
76 Обновляет OutColor операцией *= с ElementTexture.Sample(ElementTextureSampler, InVertex.TextureCoordinates.xy)
78 Возвращает OutColor
```

<a id="sym-932197"></a>

## GetColor

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 81 · function

```
float4 GetColor(VertexOut InVertex,float2 UV)
```

AST · строки 81–93

```
83 Объявляет — float4 FinalColor;
85 Объявляет — float4 BaseColor = ElementTexture.Sample(ElementTextureSampler, UV );
86 Если ( IgnoreTextureAlpha != 0 )
88   Записывает в BaseColor.a значение 1.0f
91 Записывает в FinalColor значение BaseColor*InVertex.Color
92 Возвращает FinalColor
```

<a id="sym-932198"></a>

## GetDefaultElementColor

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 95 · function

```
float4 GetDefaultElementColor(VertexOut InVertex)
```

Возвращает результат GetColor с аргументами  InVertex, InVertex.TextureCoordinates.xy*InVertex.TextureCoordinates.zw . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает GetColor( InVertex, InVertex.TextureCoordinates.xy*InVertex.TextureCoordinates.zw )
```

<a id="sym-932199"></a>

## GetBorderElementColor

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 100 · function

```
float4 GetBorderElementColor(VertexOut InVertex)
```

AST · строки 100–131

```
102 Объявляет — float2 NewUV;
103 Если ( InVertex.TextureCoordinates.z == 0.0f && InVertex.TextureCoordinates.w == 0.0f )
105   Записывает в NewUV значение InVertex.TextureCoordinates.xy
107 Иначе
109   Объявляет — float2 MinUV;
110   Объявляет — float2 MaxUV;
112   Если ( InVertex.TextureCoordinates.z > 0 )
114     Записывает в MinUV значение float2(ShaderParams.x,0)
115     Записывает в MaxUV значение float2(ShaderParams.y,1)
116     Записывает в InVertex.TextureCoordinates.w значение 1.0f
118   Иначе
120     Записывает в MinUV значение float2(0,ShaderParams.z)
121     Записывает в MaxUV значение float2(1,ShaderParams.w)
122     Записывает в InVertex.TextureCoordinates.z значение 1.0f
125   Записывает в NewUV значение InVertex.TextureCoordinates.xy*InVertex.TextureCoordinates.zw
126   Записывает в NewUV значение frac(NewUV)
127   Записывает в NewUV значение lerp(MinUV,MaxUV,NewUV)
130 Возвращает GetColor( InVertex, NewUV )
```

<a id="sym-932200"></a>

## GetRoundedBoxDistance

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 133 · function

```
float GetRoundedBoxDistance(float2 pos,float2 center,float radius,float inset)
```

AST · строки 133–146

```
136 Записывает в pos значение abs(pos - center)
139 Записывает в pos значение pos - (center - float2(radius + inset, radius + inset))
145 Возвращает lerp( length(pos) - radius, max(pos.x - radius, pos.y - radius), float(pos.x <= 0 || pos.y <=0) )
```

<a id="sym-932201"></a>

## GetRoundedBoxElementColor

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 148 · function

```
float4 GetRoundedBoxElementColor(VertexOut InVertex)
```

AST · строки 148–185

```
150 Объявляет — const float2 size = ShaderParams.zw;
151 Объявляет — float2 pos = size * InVertex.TextureCoordinates.xy;
152 Объявляет — float2 center = size / 2.0;
155 Объявляет — float4 cornerRadii = ShaderParams2;
158 Объявляет — float2 quadrant = step(InVertex.TextureCoordinates.xy, float2(.5,.5));
160 Объявляет — float left = lerp(cornerRadii.y, cornerRadii.x, quadrant.x);
161 Объявляет — float right = lerp(cornerRadii.z, cornerRadii.w, quadrant.x);
162 Объявляет — float radius = lerp(right, left, quadrant.y);
164 Объявляет — float thickness = ShaderParams.y;
167 Объявляет — float dext = GetRoundedBoxDistance(pos, center, radius, 0.0);
168 Объявляет — float din = GetRoundedBoxDistance(pos, center, max(radius - thickness, 0), thickness);
171 Объявляет — float spread = 0.5;
172 Объявляет — float bi = smoothstep(spread, -spread, dext);
173 Объявляет — float fi = smoothstep(spread, -spread, din);
176 Объявляет — float4 fill = GetColor(InVertex, InVertex.TextureCoordinates.xy * InVertex.TextureCoordinates.zw);
177 Объявляет — float4 border = InVertex.SecondaryColor;
178 Объявляет — float4 OutColor = lerp(border, fill, float(thickness > radius));
179 Записывает в OutColor.a значение 0.0
182 Записывает в OutColor значение lerp(OutColor, border, bi)
183 Записывает в OutColor значение lerp(OutColor, fill, fi)
184 Возвращает OutColor
```

<a id="sym-932202"></a>

## ModulateDashedLine

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 198 · function

```
float ModulateDashedLine(float Distance,float DashLength)
```

AST · строки 198–213

```
201 Обновляет DashLength операцией += с 1.f
203 Объявляет — const float HalfDash = 0.5f*DashLength;
204 Объявляет — const float Period = 2.0f*DashLength;
207 Объявляет — const float Interp = Distance - HalfDash + 0.5f;
208 Объявляет — const float Mod = Interp - Period*floor(Interp/Period);
211 Объявляет — const float TriWave = 2.0f * abs(Mod - DashLength) - DashLength;
212 Возвращает clamp(TriWave, -1.0f, 1.0f)*0.5f + 0.5f
```

<a id="sym-932203"></a>

## GetLineSegmentElementColor

Shaders/StandaloneRenderer/D3D/SlateElementPixelShader.hlsl, строка 225 · function

```
float4 GetLineSegmentElementColor(VertexOut InVertex)
```

AST · строки 225–241

```
227 Объявляет — const float2 Gradient = InVertex.TextureCoordinates;
228 Объявляет — const float2 DashParams = InVertex.TextureCoordinates.zw;
231 Объявляет — const float2 OutsideFilterUV = float2(1.0f, 1.0f);
232 Объявляет — const float2 InsideFilterUV = float2(ShaderParams.x, 0.0f);
233 Объявляет — const float2 LineCoverage = smoothstep(OutsideFilterUV, InsideFilterUV, abs(Gradient));
235 Объявляет — const float DashLength = DashParams.y;
236 Объявляет — const float DashAlpha = ModulateDashedLine(DashParams.x, DashParams.y);
238 Объявляет — float4 Color = InVertex.Color;
239 Обновляет Color.a операцией *= с LineCoverage.x * LineCoverage.y * DashAlpha
240 Возвращает Color
```

<a id="sym-932204"></a>

## UTestBTDecorator_Blackboard::OnBecomeRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blackboard.h, строка 27 · prototype

```
void UTestBTDecorator_Blackboard::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932313)

<a id="sym-932205"></a>

## UTestBTDecorator_Blackboard::OnCeaseRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blackboard.h, строка 28 · prototype

```
void UTestBTDecorator_Blackboard::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932314)

<a id="sym-932206"></a>

## UTestBTDecorator_Blackboard::CalculateRawConditionValue

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blackboard.h, строка 29 · prototype

```
bool UTestBTDecorator_Blackboard::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932315)

<a id="sym-932207"></a>

## UTestBTDecorator_Blackboard::LogExecution

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blackboard.h, строка 32 · prototype

```
void UTestBTDecorator_Blackboard::LogExecution(int32 LogNumber) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932316)

<a id="sym-932208"></a>

## UTestBTDecorator_Blueprint::OnBecomeRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blueprint.h, строка 40 · prototype

```
void UTestBTDecorator_Blueprint::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932318)

<a id="sym-932209"></a>

## UTestBTDecorator_Blueprint::OnCeaseRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blueprint.h, строка 41 · prototype

```
void UTestBTDecorator_Blueprint::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932319)

<a id="sym-932210"></a>

## UTestBTDecorator_Blueprint::CalculateRawConditionValue

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blueprint.h, строка 42 · prototype

```
bool UTestBTDecorator_Blueprint::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932320)

<a id="sym-932211"></a>

## UTestBTDecorator_Blueprint::PostLoad

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blueprint.h, строка 43 · prototype

```
void UTestBTDecorator_Blueprint::PostLoad()
```

[Разбор связанной реализации](symbols-0933.md#sym-932321)

<a id="sym-932212"></a>

## UTestBTDecorator_Blueprint::PostInitProperties

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blueprint.h, строка 44 · prototype

```
void UTestBTDecorator_Blueprint::PostInitProperties()
```

[Разбор связанной реализации](symbols-0933.md#sym-932322)

<a id="sym-932213"></a>

## UTestBTDecorator_Blueprint::LogExecution

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_Blueprint.h, строка 47 · prototype

```
void UTestBTDecorator_Blueprint::LogExecution(int32 LogNumber) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932323)

<a id="sym-932214"></a>

## UTestBTDecorator_CantExecute::CalculateRawConditionValue

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_CantExecute.h, строка 15 · prototype

```
bool UTestBTDecorator_CantExecute::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932325)

<a id="sym-932215"></a>

## UTestBTDecorator_DelayedAbort::OnBecomeRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_DelayedAbort.h, строка 26 · prototype

```
void UTestBTDecorator_DelayedAbort::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932327)

<a id="sym-932216"></a>

## UTestBTDecorator_DelayedAbort::TickNode

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_DelayedAbort.h, строка 27 · prototype

```
void UTestBTDecorator_DelayedAbort::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0933.md#sym-932328)

<a id="sym-932217"></a>

## UTestBTDecorator_DelayedAbort::GetInstanceMemorySize

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_DelayedAbort.h, строка 28 · prototype

```
uint16 UTestBTDecorator_DelayedAbort::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932329)

<a id="sym-932218"></a>

## UTestBTDecorator_DelayedAbort::InitializeMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_DelayedAbort.h, строка 29 · prototype

```
void UTestBTDecorator_DelayedAbort::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932330)

<a id="sym-932219"></a>

## UTestBTDecorator_DelayedAbort::CleanupMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_DelayedAbort.h, строка 30 · prototype

```
void UTestBTDecorator_DelayedAbort::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932331)

<a id="sym-932220"></a>

## UTestBTDecorator_LoopUntil::UTestBTDecorator_LoopUntil

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_LoopUntil.h, строка 17 · prototype

```
UTestBTDecorator_LoopUntil::UTestBTDecorator_LoopUntil(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0933.md#sym-932332)

<a id="sym-932221"></a>

## UTestBTDecorator_LoopUntil::SetRequiredResult

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_LoopUntil.h, строка 18 · prototype

```
void UTestBTDecorator_LoopUntil::SetRequiredResult(const EBTNodeResult::Type InRequiredResult)
```

[Разбор связанной реализации](symbols-0933.md#sym-932333)

<a id="sym-932222"></a>

## UTestBTDecorator_NodeMemoryValidator::OnBecomeRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 20 · prototype

```
void UTestBTDecorator_NodeMemoryValidator::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932335)

<a id="sym-932223"></a>

## UTestBTDecorator_NodeMemoryValidator::OnCeaseRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 21 · prototype

```
void UTestBTDecorator_NodeMemoryValidator::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932336)

<a id="sym-932224"></a>

## UTestBTDecorator_NodeMemoryValidator::TickNode

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 22 · prototype

```
void UTestBTDecorator_NodeMemoryValidator::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0933.md#sym-932337)

<a id="sym-932225"></a>

## UTestBTDecorator_NodeMemoryValidator::OnNodeActivation

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 23 · prototype

```
void UTestBTDecorator_NodeMemoryValidator::OnNodeActivation(FBehaviorTreeSearchData & SearchData)
```

[Разбор связанной реализации](symbols-0933.md#sym-932338)

<a id="sym-932226"></a>

## UTestBTDecorator_NodeMemoryValidator::OnNodeDeactivation

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 24 · prototype

```
void UTestBTDecorator_NodeMemoryValidator::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-0933.md#sym-932339)

<a id="sym-932227"></a>

## UTestBTDecorator_NodeMemoryValidator::OnNodeProcessed

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 25 · prototype

```
void UTestBTDecorator_NodeMemoryValidator::OnNodeProcessed(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult)
```

[Разбор связанной реализации](symbols-0933.md#sym-932340)

<a id="sym-932228"></a>

## UTestBTDecorator_NodeMemoryValidator::CalculateRawConditionValue

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 26 · prototype

```
bool UTestBTDecorator_NodeMemoryValidator::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932341)

<a id="sym-932229"></a>

## UTestBTDecorator_NodeMemoryValidator::InitializeMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 28 · prototype

```
void UTestBTDecorator_NodeMemoryValidator::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932343)

<a id="sym-932230"></a>

## UTestBTDecorator_NodeMemoryValidator::CleanupMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 29 · prototype

```
void UTestBTDecorator_NodeMemoryValidator::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932344)

<a id="sym-932231"></a>

## UTestBTDecorator_NodeMemoryValidator::GetInstanceMemorySize

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 30 · prototype

```
uint16 UTestBTDecorator_NodeMemoryValidator::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932342)

<a id="sym-932232"></a>

## UTestBTDecorator_NodeMemoryValidator::GetCheckedNodeMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 35 · function

```
T * UTestBTDecorator_NodeMemoryValidator::GetCheckedNodeMemory(FBehaviorTreeSearchData & SearchData) const
```

AST · строки 35–39

```
37 Вызывает checkf(SearchData.OwnerComp.FindInstanceContainingNode(this) == SearchData.OwnerComp.GetActiveInstanceIdx(), TEXT("Accessing memory from the wrong instance"))
38 Возвращает GetNodeMemory<T>(SearchData)
```

<a id="sym-932233"></a>

## UTestBTDecorator_NodeMemoryValidator::GetCheckedNodeMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTDecorator_NodeMemoryValidator.h, строка 42 · function

```
const T * UTestBTDecorator_NodeMemoryValidator::GetCheckedNodeMemory(const FBehaviorTreeSearchData & SearchData) const
```

AST · строки 42–46

```
44 Вызывает checkf(SearchData.OwnerComp.FindInstanceContainingNode(this) == SearchData.OwnerComp.GetActiveInstanceIdx(), TEXT("Accessing memory from the wrong instance"))
45 Возвращает GetNodeMemory<T>(SearchData)
```

<a id="sym-932234"></a>

## UTestBTService_BTStopAction::OnBecomeRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTService_BTStopAction.h, строка 30 · prototype

```
void UTestBTService_BTStopAction::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932346)

<a id="sym-932235"></a>

## UTestBTService_BTStopAction::OnCeaseRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTService_BTStopAction.h, строка 31 · prototype

```
void UTestBTService_BTStopAction::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932347)

<a id="sym-932236"></a>

## UTestBTService_BTStopAction::TickNode

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTService_BTStopAction.h, строка 32 · prototype

```
void UTestBTService_BTStopAction::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0933.md#sym-932348)

<a id="sym-932237"></a>

## UTestBTService_Log::OnBecomeRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTService_Log.h, строка 41 · prototype

```
void UTestBTService_Log::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932350)

<a id="sym-932238"></a>

## UTestBTService_Log::OnCeaseRelevant

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTService_Log.h, строка 42 · prototype

```
void UTestBTService_Log::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932351)

<a id="sym-932239"></a>

## UTestBTService_Log::TickNode

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTService_Log.h, строка 43 · prototype

```
void UTestBTService_Log::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0933.md#sym-932352)

<a id="sym-932240"></a>

## UTestBTService_Log::SetFlagOnTick

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTService_Log.h, строка 45 · prototype

```
void UTestBTService_Log::SetFlagOnTick(FName InKeyNameTick,bool bInCallTickOnSearchStart=false)
```

[Разбор связанной реализации](symbols-0933.md#sym-932353)

<a id="sym-932241"></a>

## DoBTStopAction

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTStopAction.h, строка 19 · prototype

```
void DoBTStopAction(UBehaviorTreeComponent & OwnerComp,const EBTTestStopAction StopAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-932242"></a>

## UTestBTTask_BTStopAction::UTestBTTask_BTStopAction

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_BTStopAction.h, строка 23 · prototype

```
UTestBTTask_BTStopAction::UTestBTTask_BTStopAction(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0933.md#sym-932354)

<a id="sym-932243"></a>

## UTestBTTask_BTStopAction::ExecuteTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_BTStopAction.h, строка 25 · prototype

```
EBTNodeResult::Type UTestBTTask_BTStopAction::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932355)

<a id="sym-932244"></a>

## UTestBTTask_BTStopAction::AbortTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_BTStopAction.h, строка 26 · prototype

```
EBTNodeResult::Type UTestBTTask_BTStopAction::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932356)

<a id="sym-932245"></a>

## UTestBTTask_BTStopAction::TickTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_BTStopAction.h, строка 28 · prototype

```
void UTestBTTask_BTStopAction::TickTask(class UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0933.md#sym-932357)

<a id="sym-932246"></a>

## UTestBTTask_BTStopAction::OnTaskFinished

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_BTStopAction.h, строка 29 · prototype

```
void UTestBTTask_BTStopAction::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-0933.md#sym-932358)

<a id="sym-932247"></a>

## UTestBTTask_LatentWithFlags::UTestBTTask_LatentWithFlags

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 31 · prototype

```
UTestBTTask_LatentWithFlags::UTestBTTask_LatentWithFlags()
```

[Разбор связанной реализации](symbols-0933.md#sym-932360)

<a id="sym-932248"></a>

## UTestBTTask_LatentWithFlags::ExecuteTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 72 · prototype

```
EBTNodeResult::Type UTestBTTask_LatentWithFlags::ExecuteTask(class UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932361)

<a id="sym-932249"></a>

## UTestBTTask_LatentWithFlags::AbortTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 73 · prototype

```
EBTNodeResult::Type UTestBTTask_LatentWithFlags::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932362)

<a id="sym-932250"></a>

## UTestBTTask_LatentWithFlags::GetInstanceMemorySize

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 74 · prototype

```
uint16 UTestBTTask_LatentWithFlags::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932365)

<a id="sym-932251"></a>

## UTestBTTask_LatentWithFlags::InitializeMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 75 · prototype

```
void UTestBTTask_LatentWithFlags::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932366)

<a id="sym-932252"></a>

## UTestBTTask_LatentWithFlags::CleanupMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 76 · prototype

```
void UTestBTTask_LatentWithFlags::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932367)

<a id="sym-932253"></a>

## UTestBTTask_LatentWithFlags::LogExecution

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 77 · prototype

```
void UTestBTTask_LatentWithFlags::LogExecution(class UBehaviorTreeComponent & OwnerComp,int32 LogNumber)
```

[Разбор связанной реализации](symbols-0933.md#sym-932368)

<a id="sym-932254"></a>

## UTestBTTask_LatentWithFlags::TickTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 79 · prototype

```
void UTestBTTask_LatentWithFlags::TickTask(class UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0933.md#sym-932363)

<a id="sym-932255"></a>

## UTestBTTask_LatentWithFlags::ChangeFlag

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_LatentWithFlags.h, строка 81 · prototype

```
void UTestBTTask_LatentWithFlags::ChangeFlag(UBehaviorTreeComponent & OwnerComp,FName FlagToChange) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932364)

<a id="sym-932256"></a>

## UTestBTTask_Log::ExecuteTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_Log.h, строка 34 · prototype

```
EBTNodeResult::Type UTestBTTask_Log::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932370)

<a id="sym-932257"></a>

## UTestBTTask_Log::GetInstanceMemorySize

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_Log.h, строка 35 · prototype

```
uint16 UTestBTTask_Log::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932372)

<a id="sym-932258"></a>

## UTestBTTask_Log::InitializeMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_Log.h, строка 36 · prototype

```
void UTestBTTask_Log::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932373)

<a id="sym-932259"></a>

## UTestBTTask_Log::CleanupMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_Log.h, строка 37 · prototype

```
void UTestBTTask_Log::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932374)

<a id="sym-932260"></a>

## UTestBTTask_Log::LogExecution

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_Log.h, строка 39 · prototype

```
void UTestBTTask_Log::LogExecution(UBehaviorTreeComponent & OwnerComp,int32 LogNumber)
```

[Разбор связанной реализации](symbols-0933.md#sym-932375)

<a id="sym-932261"></a>

## UTestBTTask_Log::TickTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_Log.h, строка 42 · prototype

```
void UTestBTTask_Log::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0933.md#sym-932371)

<a id="sym-932262"></a>

## UTestBTTask_RunBehavior::SetSubtreeAsset

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_RunBehavior.h, строка 18 · function

```
void UTestBTTask_RunBehavior::SetSubtreeAsset(UBehaviorTree * Asset)
```

Выполняет присваивание BehaviorAsset из Asset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в BehaviorAsset значение Asset
```

<a id="sym-932263"></a>

## UTestBTTask_SetFlag::ExecuteTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetFlag.h, строка 29 · prototype

```
EBTNodeResult::Type UTestBTTask_SetFlag::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932378)

<a id="sym-932264"></a>

## UTestBTTask_SetFlag::AbortTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetFlag.h, строка 30 · prototype

```
EBTNodeResult::Type UTestBTTask_SetFlag::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932379)

<a id="sym-932265"></a>

## UTestBTTask_SetValue::ExecuteTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValue.h, строка 29 · prototype

```
EBTNodeResult::Type UTestBTTask_SetValue::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932381)

<a id="sym-932266"></a>

## UTestBTTask_SetValue::AbortTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValue.h, строка 30 · prototype

```
EBTNodeResult::Type UTestBTTask_SetValue::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932382)

<a id="sym-932267"></a>

## UTestBTTask_SetValuesWithLogs::UTestBTTask_SetValuesWithLogs

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValuesWithLogs.h, строка 20 · prototype

```
UTestBTTask_SetValuesWithLogs::UTestBTTask_SetValuesWithLogs(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0933.md#sym-932383)

<a id="sym-932268"></a>

## UTestBTTask_SetValuesWithLogs::TickTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValuesWithLogs.h, строка 71 · prototype

```
void UTestBTTask_SetValuesWithLogs::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0933.md#sym-932385)

<a id="sym-932269"></a>

## UTestBTTask_SetValuesWithLogs::LogExecution

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValuesWithLogs.h, строка 72 · prototype

```
void UTestBTTask_SetValuesWithLogs::LogExecution(UBehaviorTreeComponent & OwnerComp,int32 LogNumber)
```

[Разбор связанной реализации](symbols-0933.md#sym-932390)

<a id="sym-932270"></a>

## UTestBTTask_SetValuesWithLogs::ExecuteTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValuesWithLogs.h, строка 73 · prototype

```
EBTNodeResult::Type UTestBTTask_SetValuesWithLogs::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932384)

<a id="sym-932271"></a>

## UTestBTTask_SetValuesWithLogs::AbortTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValuesWithLogs.h, строка 74 · prototype

```
EBTNodeResult::Type UTestBTTask_SetValuesWithLogs::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932389)

<a id="sym-932272"></a>

## UTestBTTask_SetValuesWithLogs::GetInstanceMemorySize

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValuesWithLogs.h, строка 75 · prototype

```
uint16 UTestBTTask_SetValuesWithLogs::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932386)

<a id="sym-932273"></a>

## UTestBTTask_SetValuesWithLogs::InitializeMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValuesWithLogs.h, строка 76 · prototype

```
void UTestBTTask_SetValuesWithLogs::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932387)

<a id="sym-932274"></a>

## UTestBTTask_SetValuesWithLogs::CleanupMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_SetValuesWithLogs.h, строка 77 · prototype

```
void UTestBTTask_SetValuesWithLogs::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932388)

<a id="sym-932275"></a>

## UTestBTTask_TimerBasedLatent::UTestBTTask_TimerBasedLatent

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_TimerBasedLatent.h, строка 20 · prototype

```
UTestBTTask_TimerBasedLatent::UTestBTTask_TimerBasedLatent()
```

[Разбор связанной реализации](symbols-0933.md#sym-932391)

<a id="sym-932276"></a>

## UTestBTTask_TimerBasedLatent::ExecuteTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_TimerBasedLatent.h, строка 46 · prototype

```
EBTNodeResult::Type UTestBTTask_TimerBasedLatent::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932392)

<a id="sym-932277"></a>

## UTestBTTask_TimerBasedLatent::AbortTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_TimerBasedLatent.h, строка 47 · prototype

```
EBTNodeResult::Type UTestBTTask_TimerBasedLatent::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932394)

<a id="sym-932278"></a>

## UTestBTTask_TimerBasedLatent::GetInstanceMemorySize

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_TimerBasedLatent.h, строка 48 · prototype

```
uint16 UTestBTTask_TimerBasedLatent::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932396)

<a id="sym-932279"></a>

## UTestBTTask_TimerBasedLatent::InitializeMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_TimerBasedLatent.h, строка 49 · prototype

```
void UTestBTTask_TimerBasedLatent::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932397)

<a id="sym-932280"></a>

## UTestBTTask_TimerBasedLatent::CleanupMemory

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_TimerBasedLatent.h, строка 50 · prototype

```
void UTestBTTask_TimerBasedLatent::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932398)

<a id="sym-932281"></a>

## UTestBTTask_TimerBasedLatent::LogExecution

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_TimerBasedLatent.h, строка 51 · prototype

```
void UTestBTTask_TimerBasedLatent::LogExecution(UBehaviorTreeComponent & OwnerComp,int32 LogNumber) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932399)

<a id="sym-932282"></a>

## UTestBTTask_ToggleFlag::UTestBTTask_ToggleFlag

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_ToggleFlag.h, строка 13 · prototype

```
UTestBTTask_ToggleFlag::UTestBTTask_ToggleFlag(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0933.md#sym-932400)

<a id="sym-932283"></a>

## UTestBTTask_ToggleFlag::ExecuteTask

Source/Developer/AITestSuite/Classes/BehaviorTree/TestBTTask_ToggleFlag.h, строка 15 · prototype

```
EBTNodeResult::Type UTestBTTask_ToggleFlag::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0933.md#sym-932401)

<a id="sym-932284"></a>

## FTestTickHelper::FTestTickHelper

Source/Developer/AITestSuite/Classes/MockAI.h, строка 22 · function

```
FTestTickHelper::FTestTickHelper()
```

AST · строки 22–22

```
22 Инициализирует — : Owner(nullptr)
22 Пустое тело функции.
```

<a id="sym-932285"></a>

## FTestTickHelper::Tick

Source/Developer/AITestSuite/Classes/MockAI.h, строка 23 · prototype

```
void FTestTickHelper::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0933.md#sym-932402)

<a id="sym-932286"></a>

## FTestTickHelper::IsTickable

Source/Developer/AITestSuite/Classes/MockAI.h, строка 24 · function

```
bool FTestTickHelper::IsTickable() const
```

Возвращает результат Owner.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает Owner.IsValid()
```

<a id="sym-932287"></a>

## FTestTickHelper::IsTickableInEditor

Source/Developer/AITestSuite/Classes/MockAI.h, строка 25 · function

```
bool FTestTickHelper::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-932288"></a>

## FTestTickHelper::GetStatId

Source/Developer/AITestSuite/Classes/MockAI.h, строка 26 · prototype

```
TStatId FTestTickHelper::GetStatId() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932403)

<a id="sym-932289"></a>

## UMockAI::UseBrainComponent

Source/Developer/AITestSuite/Classes/MockAI.h, строка 51 · function

```
void UMockAI::UseBrainComponent()
```

AST · строки 51–54

```
53 Записывает в BrainComp значение NewObject<TBrainClass>(Actor)
```

<a id="sym-932290"></a>

## UMockAI::UseBlackboardComponent

Source/Developer/AITestSuite/Classes/MockAI.h, строка 56 · prototype

```
void UMockAI::UseBlackboardComponent()
```

[Разбор связанной реализации](symbols-0933.md#sym-932407)

<a id="sym-932291"></a>

## UMockAI::UsePerceptionComponent

Source/Developer/AITestSuite/Classes/MockAI.h, строка 57 · prototype

```
void UMockAI::UsePerceptionComponent()
```

[Разбор связанной реализации](symbols-0933.md#sym-932408)

<a id="sym-932292"></a>

## UMockAI::SetEnableTicking

Source/Developer/AITestSuite/Classes/MockAI.h, строка 59 · prototype

```
void UMockAI::SetEnableTicking(bool bShouldTick)
```

[Разбор связанной реализации](symbols-0933.md#sym-932406)

<a id="sym-932293"></a>

## UMockAI::TickMe

Source/Developer/AITestSuite/Classes/MockAI.h, строка 61 · prototype

```
void UMockAI::TickMe(float DeltaTime)
```

[Разбор связанной реализации](symbols-0933.md#sym-932409)

<a id="sym-932294"></a>

## UMockAI_BT::IsRunning

Source/Developer/AITestSuite/Classes/MockAI_BT.h, строка 24 · prototype

```
bool UMockAI_BT::IsRunning() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932411)

<a id="sym-932295"></a>

## UMockAI_BT::RunBT

Source/Developer/AITestSuite/Classes/MockAI_BT.h, строка 25 · prototype

```
void UMockAI_BT::RunBT(UBehaviorTree & BTAsset,EBTExecutionMode::Type RunType=EBTExecutionMode::SingleRun)
```

[Разбор связанной реализации](symbols-0933.md#sym-932412)

<a id="sym-932296"></a>

## UMockTask_Log::UMockTask_Log

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 38 · prototype

```
UMockTask_Log::UMockTask_Log(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0933.md#sym-932413)

<a id="sym-932297"></a>

## UMockTask_Log::CreateTask

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 40 · prototype

```
UMockTask_Log * UMockTask_Log::CreateTask(IGameplayTaskOwnerInterface & TaskOwner,FTestLogger<int32> & InLogger,const FGameplayResourceSet & Resources=FGameplayResourceSet (),uint8 Priority=FGameplayTasks::DefaultPriority)
```

[Разбор связанной реализации](symbols-0933.md#sym-932414)

<a id="sym-932298"></a>

## UMockTask_Log::Activate

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 43 · prototype

```
void UMockTask_Log::Activate()
```

[Разбор связанной реализации](symbols-0933.md#sym-932415)

<a id="sym-932299"></a>

## UMockTask_Log::OnDestroy

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 44 · prototype

```
void UMockTask_Log::OnDestroy(bool bOwnerFinished)
```

[Разбор связанной реализации](symbols-0933.md#sym-932416)

<a id="sym-932300"></a>

## UMockTask_Log::TickTask

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 47 · prototype

```
void UMockTask_Log::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0933.md#sym-932417)

<a id="sym-932301"></a>

## UMockTask_Log::ExternalConfirm

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 48 · prototype

```
void UMockTask_Log::ExternalConfirm(bool bEndTask)
```

[Разбор связанной реализации](symbols-0933.md#sym-932418)

<a id="sym-932302"></a>

## UMockTask_Log::ExternalCancel

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 49 · prototype

```
void UMockTask_Log::ExternalCancel()
```

[Разбор связанной реализации](symbols-0933.md#sym-932419)

<a id="sym-932303"></a>

## UMockTask_Log::EnableTick

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 52 · function

```
void UMockTask_Log::EnableTick()
```

Выполняет присваивание bTickingTask из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в bTickingTask значение true
```

<a id="sym-932304"></a>

## UMockTask_Log::SetInstaEnd

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 54 · function

```
void UMockTask_Log::SetInstaEnd(bool bNewValue)
```

Выполняет присваивание bShoudEndAsPartOfActivation из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в bShoudEndAsPartOfActivation значение bNewValue
```

<a id="sym-932305"></a>

## UMockGameplayTasksComponent::GetTaskPriorityQueueSize

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 66 · function

```
int32 UMockGameplayTasksComponent::GetTaskPriorityQueueSize() const
```

Возвращает результат TaskPriorityQueue.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает TaskPriorityQueue.Num()
```

<a id="sym-932306"></a>

## UMockGameplayTaskOwner::GetGameplayTasksComponent

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 78 · function

```
UGameplayTasksComponent * UMockGameplayTaskOwner::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

AST · строки 78–78

```
78 Возвращает GTComponent
```

<a id="sym-932307"></a>

## UMockGameplayTaskOwner::GetGameplayTaskOwner

Source/Developer/AITestSuite/Classes/MockGameplayTasks.h, строка 79 · function

```
AActor * UMockGameplayTaskOwner::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-932308"></a>

## FAITestSuite::StartupModule

Source/Developer/AITestSuite/Private/AITestSuite.cpp, строка 9 · prototype

```
void FAITestSuite::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-932309"></a>

## FAITestSuite::ShutdownModule

Source/Developer/AITestSuite/Private/AITestSuite.cpp, строка 10 · prototype

```
void FAITestSuite::ShutdownModule()
```

[Разбор связанной реализации](symbols-0933.md#sym-932311)

<a id="sym-932310"></a>

## IMPLEMENT_MODULE

Source/Developer/AITestSuite/Private/AITestSuite.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FAITestSuite,AITestSuite)
```

Границы Ctags · строки 13–20

```
18 Пустое тело функции.
```

<a id="sym-932311"></a>

## FAITestSuite::ShutdownModule

Source/Developer/AITestSuite/Private/AITestSuite.cpp, строка 23 · function

```
void FAITestSuite::ShutdownModule()
```

AST · строки 23–27

```
24 Пустое тело функции.
```

<a id="sym-932312"></a>

## UTestBTDecorator_Blackboard::UTestBTDecorator_Blackboard

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blackboard.cpp, строка 8 · function

```
UTestBTDecorator_Blackboard::UTestBTDecorator_Blackboard(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–13

```
8 Инициализирует — : Super(ObjectInitializer) , LogIndexBecomeRelevant(-1) , LogIndexCeaseRelevant(-1) , LogIndexCalculate(-1)
12 Пустое тело функции.
```

<a id="sym-932313"></a>

## UTestBTDecorator_Blackboard::OnBecomeRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blackboard.cpp, строка 15 · function

```
void UTestBTDecorator_Blackboard::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 15–19

```
17 Вызывает LogExecution(LogIndexBecomeRelevant)
18 Вызывает Super::OnBecomeRelevant(OwnerComp, NodeMemory)
```

<a id="sym-932314"></a>

## UTestBTDecorator_Blackboard::OnCeaseRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blackboard.cpp, строка 21 · function

```
void UTestBTDecorator_Blackboard::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 21–25

```
23 Вызывает LogExecution(LogIndexCeaseRelevant)
24 Вызывает Super::OnCeaseRelevant(OwnerComp, NodeMemory)
```

<a id="sym-932315"></a>

## UTestBTDecorator_Blackboard::CalculateRawConditionValue

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blackboard.cpp, строка 27 · function

```
bool UTestBTDecorator_Blackboard::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 27–31

```
29 Вызывает LogExecution(LogIndexCalculate)
30 Возвращает Super::CalculateRawConditionValue(OwnerComp, NodeMemory)
```

<a id="sym-932316"></a>

## UTestBTDecorator_Blackboard::LogExecution

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blackboard.cpp, строка 33 · function

```
void UTestBTDecorator_Blackboard::LogExecution(int32 LogNumber) const
```

AST · строки 33–39

```
35 Если (LogNumber >= 0)
37   Вызывает UMockAI_BT::ExecutionLog.Add(LogNumber)
```

<a id="sym-932317"></a>

## UTestBTDecorator_Blueprint::UTestBTDecorator_Blueprint

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blueprint.cpp, строка 8 · function

```
UTestBTDecorator_Blueprint::UTestBTDecorator_Blueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–13

```
8 Инициализирует — : Super(ObjectInitializer) , LogIndexBecomeRelevant(INDEX_NONE) , LogIndexCeaseRelevant(INDEX_NONE) , LogIndexCalculate(INDEX_NONE)
12 Пустое тело функции.
```

<a id="sym-932318"></a>

## UTestBTDecorator_Blueprint::OnBecomeRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blueprint.cpp, строка 15 · function

```
void UTestBTDecorator_Blueprint::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 15–19

```
17 Вызывает LogExecution(LogIndexBecomeRelevant)
18 Вызывает Super::OnBecomeRelevant(OwnerComp, NodeMemory)
```

<a id="sym-932319"></a>

## UTestBTDecorator_Blueprint::OnCeaseRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blueprint.cpp, строка 21 · function

```
void UTestBTDecorator_Blueprint::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 21–25

```
23 Вызывает LogExecution(LogIndexCeaseRelevant)
24 Вызывает Super::OnCeaseRelevant(OwnerComp, NodeMemory)
```

<a id="sym-932320"></a>

## UTestBTDecorator_Blueprint::CalculateRawConditionValue

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blueprint.cpp, строка 27 · function

```
bool UTestBTDecorator_Blueprint::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 27–31

```
29 Вызывает LogExecution(LogIndexCalculate)
30 Возвращает BPConditionType == EBPConditionType::TrueCondition ? true : false
```

<a id="sym-932321"></a>

## UTestBTDecorator_Blueprint::PostLoad

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blueprint.cpp, строка 33 · function

```
void UTestBTDecorator_Blueprint::PostLoad()
```

AST · строки 33–53

```
36 Вызывает UBTDecorator::PostLoad()
39 Записывает в PerformConditionCheckImplementations значение BPConditionType == EBPConditionType::NoCondition ? 0 : 1
41 Если (!ObservingKeyName.IsNone())
43   Вызывает ObservedKeyNames.Reset()
44   Вызывает ObservedKeyNames.Add(ObservingKeyName)
45   Записывает в bIsObservingBB значение true
48 Если (PerformConditionCheckImplementations || bIsObservingBB)
50   Записывает в bNotifyBecomeRelevant значение true
51   Записывает в bNotifyCeaseRelevant значение true
```

<a id="sym-932322"></a>

## UTestBTDecorator_Blueprint::PostInitProperties

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blueprint.cpp, строка 55 · function

```
void UTestBTDecorator_Blueprint::PostInitProperties()
```

Передаёт управление UBTDecorator::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–59

```
58 Вызывает UBTDecorator::PostInitProperties()
```

<a id="sym-932323"></a>

## UTestBTDecorator_Blueprint::LogExecution

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_Blueprint.cpp, строка 61 · function

```
void UTestBTDecorator_Blueprint::LogExecution(int32 LogNumber) const
```

AST · строки 61–67

```
63 Если (LogNumber != INDEX_NONE)
65   Вызывает UMockAI_BT::ExecutionLog.Add(LogNumber)
```

<a id="sym-932324"></a>

## UTestBTDecorator_CantExecute::UTestBTDecorator_CantExecute

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_CantExecute.cpp, строка 7 · function

```
UTestBTDecorator_CantExecute::UTestBTDecorator_CantExecute(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–14

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение TEXT("Can't Exexcute")
11 Записывает в bAllowAbortNone значение false
12 Записывает в bAllowAbortLowerPri значение false
13 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-932325"></a>

## UTestBTDecorator_CantExecute::CalculateRawConditionValue

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_CantExecute.cpp, строка 16 · function

```
bool UTestBTDecorator_CantExecute::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-932326"></a>

## UTestBTDecorator_DelayedAbort::UTestBTDecorator_DelayedAbort

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_DelayedAbort.cpp, строка 8 · function

```
UTestBTDecorator_DelayedAbort::UTestBTDecorator_DelayedAbort(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–20

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в NodeName значение "Delayed Abort"
11 Записывает в DelayTicks значение 5
12 Записывает в bOnlyOnce значение true
14 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
16 Записывает в bAllowAbortNone значение false
17 Записывает в bAllowAbortLowerPri значение false
18 Записывает в bAllowAbortChildNodes значение true
19 Записывает в FlowAbortMode значение EBTFlowAbortMode::Self
```

<a id="sym-932327"></a>

## UTestBTDecorator_DelayedAbort::OnBecomeRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_DelayedAbort.cpp, строка 22 · function

```
void UTestBTDecorator_DelayedAbort::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 22–26

```
24 Объявляет — FBTDelayedAbortMemory* MyMemory = (FBTDelayedAbortMemory*)NodeMemory;
25 Записывает в MyMemory->EndFrameIdx значение FAITestHelpers::FramesCounter() + DelayTicks
```

<a id="sym-932328"></a>

## UTestBTDecorator_DelayedAbort::TickNode

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_DelayedAbort.cpp, строка 28 · function

```
void UTestBTDecorator_DelayedAbort::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 28–37

```
30 Объявляет — FBTDelayedAbortMemory* MyMemory = (FBTDelayedAbortMemory*)NodeMemory;
32 Если (FAITestHelpers::FramesCounter() >= MyMemory->EndFrameIdx)
34   Вызывает OwnerComp.RequestExecution(this)
35   Записывает в MyMemory->EndFrameIdx значение bOnlyOnce ? MAX_uint64 : 0
```

<a id="sym-932329"></a>

## UTestBTDecorator_DelayedAbort::GetInstanceMemorySize

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_DelayedAbort.cpp, строка 39 · function

```
uint16 UTestBTDecorator_DelayedAbort::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTDelayedAbortMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает sizeof(FBTDelayedAbortMemory)
```

<a id="sym-932330"></a>

## UTestBTDecorator_DelayedAbort::InitializeMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_DelayedAbort.cpp, строка 44 · function

```
void UTestBTDecorator_DelayedAbort::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 44–47

```
46 Вызывает InitializeNodeMemory<FBTDelayedAbortMemory>(NodeMemory, InitType)
```

<a id="sym-932331"></a>

## UTestBTDecorator_DelayedAbort::CleanupMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_DelayedAbort.cpp, строка 49 · function

```
void UTestBTDecorator_DelayedAbort::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 49–52

```
51 Вызывает CleanupNodeMemory<FBTDelayedAbortMemory>(NodeMemory, CleanupType)
```

<a id="sym-932332"></a>

## UTestBTDecorator_LoopUntil::UTestBTDecorator_LoopUntil

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_LoopUntil.cpp, строка 7 · function

```
UTestBTDecorator_LoopUntil::UTestBTDecorator_LoopUntil(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–15

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в NodeName значение TEXT("Test Loop Until")
12 Записывает в bAllowAbortNone значение false
13 Записывает в bAllowAbortLowerPri значение false
14 Записывает в bAllowAbortChildNodes значение false
```

<a id="sym-932333"></a>

## UTestBTDecorator_LoopUntil::SetRequiredResult

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_LoopUntil.cpp, строка 17 · function

```
void UTestBTDecorator_LoopUntil::SetRequiredResult(const EBTNodeResult::Type InRequiredResult)
```

Выполняет присваивание RequiredResult из InRequiredResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в RequiredResult значение InRequiredResult
```

<a id="sym-932334"></a>

## UTestBTDecorator_NodeMemoryValidator::UTestBTDecorator_NodeMemoryValidator

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 7 · function

```
UTestBTDecorator_NodeMemoryValidator::UTestBTDecorator_NodeMemoryValidator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–16

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение TEXT("NodeMemoryValidator")
11 Записывает в bAllowAbortNone значение false
12 Записывает в bAllowAbortLowerPri значение false
13 Записывает в bAllowAbortChildNodes значение false
15 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
```

<a id="sym-932335"></a>

## UTestBTDecorator_NodeMemoryValidator::OnBecomeRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 18 · function

```
void UTestBTDecorator_NodeMemoryValidator::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 18–22

```
20 Объявляет — const FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(NodeMemory);
21 Вызывает check(DecoratorMemory->Dummy == FBTNodeMemoryValidatorDecoratorMemory::TestValue)
```

<a id="sym-932336"></a>

## UTestBTDecorator_NodeMemoryValidator::OnCeaseRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 24 · function

```
void UTestBTDecorator_NodeMemoryValidator::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 24–28

```
26 Объявляет — const FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(NodeMemory);
27 Вызывает check(DecoratorMemory->Dummy == FBTNodeMemoryValidatorDecoratorMemory::TestValue)
```

<a id="sym-932337"></a>

## UTestBTDecorator_NodeMemoryValidator::TickNode

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 30 · function

```
void UTestBTDecorator_NodeMemoryValidator::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 30–34

```
32 Объявляет — const FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(NodeMemory);
33 Вызывает check(DecoratorMemory->Dummy == FBTNodeMemoryValidatorDecoratorMemory::TestValue)
```

<a id="sym-932338"></a>

## UTestBTDecorator_NodeMemoryValidator::OnNodeActivation

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 36 · function

```
void UTestBTDecorator_NodeMemoryValidator::OnNodeActivation(FBehaviorTreeSearchData & SearchData)
```

AST · строки 36–40

```
38 Объявляет — const FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = GetCheckedNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(SearchData);
39 Вызывает check(DecoratorMemory->Dummy == FBTNodeMemoryValidatorDecoratorMemory::TestValue)
```

<a id="sym-932339"></a>

## UTestBTDecorator_NodeMemoryValidator::OnNodeDeactivation

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 42 · function

```
void UTestBTDecorator_NodeMemoryValidator::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

AST · строки 42–46

```
44 Объявляет — const FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = GetCheckedNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(SearchData);
45 Вызывает check(DecoratorMemory->Dummy == FBTNodeMemoryValidatorDecoratorMemory::TestValue)
```

<a id="sym-932340"></a>

## UTestBTDecorator_NodeMemoryValidator::OnNodeProcessed

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 48 · function

```
void UTestBTDecorator_NodeMemoryValidator::OnNodeProcessed(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult)
```

AST · строки 48–52

```
50 Объявляет — const FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = GetCheckedNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(SearchData);
51 Вызывает check(DecoratorMemory->Dummy == FBTNodeMemoryValidatorDecoratorMemory::TestValue)
```

<a id="sym-932341"></a>

## UTestBTDecorator_NodeMemoryValidator::CalculateRawConditionValue

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 54 · function

```
bool UTestBTDecorator_NodeMemoryValidator::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 54–59

```
56 Объявляет — const FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(NodeMemory);
57 Вызывает check(DecoratorMemory->Dummy == FBTNodeMemoryValidatorDecoratorMemory::TestValue)
58 Возвращает Super::CalculateRawConditionValue(OwnerComp, NodeMemory)
```

<a id="sym-932342"></a>

## UTestBTDecorator_NodeMemoryValidator::GetInstanceMemorySize

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 61 · function

```
uint16 UTestBTDecorator_NodeMemoryValidator::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTNodeMemoryValidatorDecoratorMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает sizeof(FBTNodeMemoryValidatorDecoratorMemory)
```

<a id="sym-932343"></a>

## UTestBTDecorator_NodeMemoryValidator::InitializeMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 66 · function

```
void UTestBTDecorator_NodeMemoryValidator::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 66–73

```
68 Объявляет — FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = InitializeNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(NodeMemory, InitType);
69 Если (InitType == EBTMemoryInit::Initialize)
71   Записывает в DecoratorMemory->Dummy значение FBTNodeMemoryValidatorDecoratorMemory::TestValue
```

<a id="sym-932344"></a>

## UTestBTDecorator_NodeMemoryValidator::CleanupMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTDecorator_NodeMemoryValidator.cpp, строка 75 · function

```
void UTestBTDecorator_NodeMemoryValidator::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 75–80

```
77 Объявляет — const FBTNodeMemoryValidatorDecoratorMemory* DecoratorMemory = CastInstanceNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(NodeMemory);
78 Вызывает check(DecoratorMemory->Dummy == FBTNodeMemoryValidatorDecoratorMemory::TestValue)
79 Вызывает CleanupNodeMemory<FBTNodeMemoryValidatorDecoratorMemory>(NodeMemory, CleanupType)
```

<a id="sym-932345"></a>

## UTestBTService_BTStopAction::UTestBTService_BTStopAction

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_BTStopAction.cpp, строка 8 · function

```
UTestBTService_BTStopAction::UTestBTService_BTStopAction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–20

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в NodeName значение "StopTreeService"
12 Вызывает INIT_SERVICE_NODE_NOTIFY_FLAGS()
14 Записывает в LogIndex значение INDEX_NONE
15 Записывает в StopTiming значение EBTTestServiceStopTiming::DuringTick
18 Записывает в Interval значение 0.0f
19 Записывает в RandomDeviation значение 0.0f
```

<a id="sym-932346"></a>

## UTestBTService_BTStopAction::OnBecomeRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_BTStopAction.cpp, строка 22 · function

```
void UTestBTService_BTStopAction::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 22–31

```
24 Вызывает Super::OnBecomeRelevant(OwnerComp, NodeMemory)
26 Если (StopTiming == EBTTestServiceStopTiming::DuringBecomeRelevant)
28   Вызывает UMockAI_BT::ExecutionLog.Add(LogIndex)
29   Вызывает DoBTStopAction(OwnerComp, StopAction)
```

<a id="sym-932347"></a>

## UTestBTService_BTStopAction::OnCeaseRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_BTStopAction.cpp, строка 33 · function

```
void UTestBTService_BTStopAction::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 33–43

```
35 Вызывает Super::OnCeaseRelevant(OwnerComp, NodeMemory)
37 Если (StopTiming == EBTTestServiceStopTiming::DuringCeaseRelevant)
39   Вызывает UMockAI_BT::ExecutionLog.Add(LogIndex)
40   Вызывает OwnerComp.StopTree()
41   Вызывает DoBTStopAction(OwnerComp, StopAction)
```

<a id="sym-932348"></a>

## UTestBTService_BTStopAction::TickNode

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_BTStopAction.cpp, строка 45 · function

```
void UTestBTService_BTStopAction::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 45–55

```
47 Вызывает Super::TickNode(OwnerComp, NodeMemory, DeltaSeconds)
49 Если (StopTiming == EBTTestServiceStopTiming::DuringTick)
51   Вызывает UMockAI_BT::ExecutionLog.Add(LogIndex)
52   Вызывает OwnerComp.StopTree()
53   Вызывает DoBTStopAction(OwnerComp, StopAction)
```

<a id="sym-932349"></a>

## UTestBTService_Log::UTestBTService_Log

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_Log.cpp, строка 9 · function

```
UTestBTService_Log::UTestBTService_Log(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–26

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "LogService"
13 Вызывает INIT_SERVICE_NODE_NOTIFY_FLAGS()
15 Записывает в LogActivation значение INDEX_NONE
16 Записывает в LogDeactivation значение INDEX_NONE
17 Записывает в KeyNameTick значение NAME_None
18 Записывает в LogTick значение INDEX_NONE
19 Записывает в KeyNameBecomeRelevant значение NAME_None
20 Записывает в KeyNameCeaseRelevant значение NAME_None
21 Записывает в bToggleValue значение false
24 Записывает в Interval значение 0.0f
25 Записывает в RandomDeviation значение 0.0f
```

<a id="sym-932350"></a>

## UTestBTService_Log::OnBecomeRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_Log.cpp, строка 28 · function

```
void UTestBTService_Log::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 28–41

```
30 Вызывает Super::OnBecomeRelevant(OwnerComp, NodeMemory)
32 Если (KeyNameBecomeRelevant != NAME_None)
34   Вызывает OwnerComp.GetBlackboardComponent()->SetValueAsBool(KeyNameBecomeRelevant, bToggleValue ? !OwnerComp.GetBlackboardComponent()->GetValueAsBool(KeyNameBecomeRelevant) : true)
37 Если (LogActivation >= 0)
39   Вызывает UMockAI_BT::ExecutionLog.Add(LogActivation)
```

<a id="sym-932351"></a>

## UTestBTService_Log::OnCeaseRelevant

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_Log.cpp, строка 43 · function

```
void UTestBTService_Log::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 43–56

```
45 Вызывает Super::OnCeaseRelevant(OwnerComp, NodeMemory)
47 Если (KeyNameCeaseRelevant != NAME_None)
49   Вызывает OwnerComp.GetBlackboardComponent()->SetValueAsBool(KeyNameCeaseRelevant, bToggleValue ? !OwnerComp.GetBlackboardComponent()->GetValueAsBool(KeyNameCeaseRelevant) : true)
52 Если (LogDeactivation >= 0)
54   Вызывает UMockAI_BT::ExecutionLog.Add(LogDeactivation)
```

<a id="sym-932352"></a>

## UTestBTService_Log::TickNode

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_Log.cpp, строка 58 · function

```
void UTestBTService_Log::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 58–72

```
60 Вызывает Super::TickNode(OwnerComp, NodeMemory, DeltaSeconds)
62 Если (KeyNameTick != NAME_None && NumTicks >= TicksDelaySetKeyNameTick)
64   Вызывает OwnerComp.GetBlackboardComponent()->SetValueAsBool(KeyNameTick, bToggleValue ? !OwnerComp.GetBlackboardComponent()->GetValueAsBool(KeyNameTick) : true)
67 Если (LogTick >= 0)
69   Вызывает UMockAI_BT::ExecutionLog.Add(LogTick)
71 Операция — ++NumTicks
```

<a id="sym-932353"></a>

## UTestBTService_Log::SetFlagOnTick

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTService_Log.cpp, строка 74 · function

```
void UTestBTService_Log::SetFlagOnTick(FName InKeyNameTick,bool bInCallTickOnSearchStart)
```

AST · строки 74–78

```
76 Записывает в KeyNameTick значение InKeyNameTick
77 Записывает в bCallTickOnSearchStart значение bInCallTickOnSearchStart
```

<a id="sym-932354"></a>

## UTestBTTask_BTStopAction::UTestBTTask_BTStopAction

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_BTStopAction.cpp, строка 9 · function

```
UTestBTTask_BTStopAction::UTestBTTask_BTStopAction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в StopTiming значение EBTTestTaskStopTiming::DuringExecute
12 Записывает в LogResult значение EBTNodeResult::Succeeded
13 Записывает в LogIndex значение INDEX_NONE
14 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-932355"></a>

## UTestBTTask_BTStopAction::ExecuteTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_BTStopAction.cpp, строка 17 · function

```
EBTNodeResult::Type UTestBTTask_BTStopAction::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 17–27

```
19 Если (StopTiming == EBTTestTaskStopTiming::DuringExecute)
21   Вызывает UMockAI_BT::ExecutionLog.Add(LogIndex)
22   Вызывает DoBTStopAction(OwnerComp, StopAction)
23   Возвращает LogResult
26 Возвращает EBTNodeResult::InProgress
```

<a id="sym-932356"></a>

## UTestBTTask_BTStopAction::AbortTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_BTStopAction.cpp, строка 29 · function

```
EBTNodeResult::Type UTestBTTask_BTStopAction::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 29–37

```
31 Если (StopTiming == EBTTestTaskStopTiming::DuringAbort)
33   Вызывает UMockAI_BT::ExecutionLog.Add(LogIndex)
34   Вызывает DoBTStopAction(OwnerComp, StopAction)
36 Возвращает EBTNodeResult::Aborted
```

<a id="sym-932357"></a>

## UTestBTTask_BTStopAction::TickTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_BTStopAction.cpp, строка 39 · function

```
void UTestBTTask_BTStopAction::TickTask(class UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 39–47

```
41 Если (StopTiming == EBTTestTaskStopTiming::DuringTick)
43   Вызывает UMockAI_BT::ExecutionLog.Add(LogIndex)
44   Вызывает DoBTStopAction(OwnerComp, StopAction)
45   Вызывает FinishLatentTask(OwnerComp, LogResult)
```

<a id="sym-932358"></a>

## UTestBTTask_BTStopAction::OnTaskFinished

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_BTStopAction.cpp, строка 49 · function

```
void UTestBTTask_BTStopAction::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

AST · строки 49–56

```
51 Если (StopTiming == EBTTestTaskStopTiming::DuringFinish)
53   Вызывает UMockAI_BT::ExecutionLog.Add(LogIndex)
54   Вызывает DoBTStopAction(OwnerComp, StopAction)
```

<a id="sym-932359"></a>

## DoBTStopAction

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_BTStopAction.cpp, строка 59 · function

```
void DoBTStopAction(UBehaviorTreeComponent & OwnerComp,const EBTTestStopAction StopAction)
```

AST · строки 59–83

```
61 Выбор ветви — switch (StopAction)
63   Ветка EBTTestStopAction::StopTree
64     Вызывает OwnerComp.StopTree()
65     Выходит из ближайшего цикла или switch — break;
66   Ветка EBTTestStopAction::UnInitialize
67     Вызывает OwnerComp.UninitializeComponent()
68     Выходит из ближайшего цикла или switch — break;
69   Ветка EBTTestStopAction::Cleanup
70     Вызывает OwnerComp.Cleanup()
71     Выходит из ближайшего цикла или switch — break;
72   Ветка EBTTestStopAction::Restart_ForceReevaluateRootNode
73     Вызывает OwnerComp.RestartTree(EBTRestartMode::ForceReevaluateRootNode)
74     Выходит из ближайшего цикла или switch — break;
75   Ветка EBTTestStopAction::Restart_Complete
76     Вызывает OwnerComp.RestartTree(EBTRestartMode::CompleteRestart)
77     Выходит из ближайшего цикла или switch — break;
78   Ветка EBTTestStopAction::StartTree
79     Объявляет — UBehaviorTree* NewBTAsset = NewObject<UBehaviorTree>(GetTransientPackage(), NAME_None, RF_NoFlags, OwnerComp.GetRootTree());
80     Вызывает OwnerComp.StartTree(*NewBTAsset)
81     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-932360"></a>

## UTestBTTask_LatentWithFlags::UTestBTTask_LatentWithFlags

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 9 · function

```
UTestBTTask_LatentWithFlags::UTestBTTask_LatentWithFlags()
```

Передаёт управление INIT_TASK_NODE_NOTIFY_FLAGS без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-932361"></a>

## UTestBTTask_LatentWithFlags::ExecuteTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 14 · function

```
EBTNodeResult::Type UTestBTTask_LatentWithFlags::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 14–33

```
16 Объявляет — FBTLatentTaskMemory* MyMemory = CastInstanceNodeMemory<FBTLatentTaskMemory>(NodeMemory);
17 Записывает в MyMemory->FlagFrameIdx значение ExecuteHalfTicks + FAITestHelpers::FramesCounter()
18 Записывает в MyMemory->EndFrameIdx значение MyMemory->FlagFrameIdx + ExecuteHalfTicks
19 Записывает в MyMemory->bFlagSet значение false
20 Записывает в MyMemory->bIsAborting значение false
22 Вызывает LogExecution(OwnerComp, LogIndexExecuteStart)
23 Если (ExecuteHalfTicks == 0)
25   Вызывает ChangeFlag(OwnerComp, KeyNameExecute)
26   Записывает в MyMemory->bFlagSet значение true
28   Вызывает LogExecution(OwnerComp, LogIndexExecuteFinish)
29   Возвращает LogResult
32 Возвращает EBTNodeResult::InProgress
```

<a id="sym-932362"></a>

## UTestBTTask_LatentWithFlags::AbortTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 35 · function

```
EBTNodeResult::Type UTestBTTask_LatentWithFlags::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 35–54

```
37 Объявляет — FBTLatentTaskMemory* MyMemory = CastInstanceNodeMemory<FBTLatentTaskMemory>(NodeMemory);
38 Записывает в MyMemory->FlagFrameIdx значение AbortHalfTicks + FAITestHelpers::FramesCounter()
39 Записывает в MyMemory->EndFrameIdx значение MyMemory->FlagFrameIdx + AbortHalfTicks
40 Записывает в MyMemory->bFlagSet значение false
41 Записывает в MyMemory->bIsAborting значение true
43 Вызывает LogExecution(OwnerComp, LogIndexAbortStart)
44 Если (AbortHalfTicks == 0)
46   Вызывает ChangeFlag(OwnerComp, KeyNameAbort)
47   Записывает в MyMemory->bFlagSet значение true
49   Вызывает LogExecution(OwnerComp, LogIndexAbortFinish)
50   Возвращает EBTNodeResult::Aborted
53 Возвращает EBTNodeResult::InProgress
```

<a id="sym-932363"></a>

## UTestBTTask_LatentWithFlags::TickTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 56 · function

```
void UTestBTTask_LatentWithFlags::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 56–81

```
58 Объявляет — FBTLatentTaskMemory* MyMemory = CastInstanceNodeMemory<FBTLatentTaskMemory>(NodeMemory);
60 Вызывает LogExecution(OwnerComp, MyMemory->bIsAborting ? LogIndexAborting : LogIndexExecuting)
62 Если (!MyMemory->bFlagSet && FAITestHelpers::FramesCounter() >= MyMemory->FlagFrameIdx)
64   Записывает в MyMemory->bFlagSet значение true
65   Вызывает ChangeFlag(OwnerComp, MyMemory->bIsAborting ? KeyNameAbort : KeyNameExecute)
68 Если (FAITestHelpers::FramesCounter() >= MyMemory->EndFrameIdx)
70   Если (MyMemory->bIsAborting)
72     Вызывает LogExecution(OwnerComp, LogIndexAbortFinish)
73     Вызывает FinishLatentAbort(OwnerComp)
75   Иначе
77     Вызывает LogExecution(OwnerComp, LogIndexExecuteFinish)
78     Вызывает FinishLatentTask(OwnerComp, LogResult)
```

<a id="sym-932364"></a>

## UTestBTTask_LatentWithFlags::ChangeFlag

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 83 · function

```
void UTestBTTask_LatentWithFlags::ChangeFlag(UBehaviorTreeComponent & OwnerComp,FName FlagToChange) const
```

AST · строки 83–94

```
85 Выбор ветви — switch(ChangeFlagBehavior)
87   Ветка EBTTestChangeFlagBehavior::Set
88     Вызывает OwnerComp.GetBlackboardComponent()->SetValueAsBool(FlagToChange, true)
89     Выходит из ближайшего цикла или switch — break;
90   Ветка EBTTestChangeFlagBehavior::Toggle
91     Вызывает OwnerComp.GetBlackboardComponent()->SetValueAsBool(FlagToChange, !OwnerComp.GetBlackboardComponent()->GetValueAsBool(FlagToChange))
92     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-932365"></a>

## UTestBTTask_LatentWithFlags::GetInstanceMemorySize

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 96 · function

```
uint16 UTestBTTask_LatentWithFlags::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTLatentTaskMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает sizeof(FBTLatentTaskMemory)
```

<a id="sym-932366"></a>

## UTestBTTask_LatentWithFlags::InitializeMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 101 · function

```
void UTestBTTask_LatentWithFlags::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 101–104

```
103 Вызывает InitializeNodeMemory<FBTLatentTaskMemory>(NodeMemory, InitType)
```

<a id="sym-932367"></a>

## UTestBTTask_LatentWithFlags::CleanupMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 106 · function

```
void UTestBTTask_LatentWithFlags::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 106–109

```
108 Вызывает CleanupNodeMemory<FBTLatentTaskMemory>(NodeMemory, CleanupType)
```

<a id="sym-932368"></a>

## UTestBTTask_LatentWithFlags::LogExecution

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_LatentWithFlags.cpp, строка 111 · function

```
void UTestBTTask_LatentWithFlags::LogExecution(UBehaviorTreeComponent & OwnerComp,int32 LogNumber)
```

AST · строки 111–117

```
113 Если (LogNumber >= 0)
115   Вызывает UMockAI_BT::ExecutionLog.Add(LogNumber)
```

<a id="sym-932369"></a>

## UTestBTTask_Log::UTestBTTask_Log

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_Log.cpp, строка 8 · function

```
UTestBTTask_Log::UTestBTTask_Log(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–18

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в NodeName значение "Log"
11 Записывает в ExecutionTicks значение 0
12 Записывает в LogIndex значение 0
13 Записывает в LogFinished значение -1
14 Записывает в LogResult значение EBTNodeResult::Succeeded
15 Записывает в LogTickIndex значение -1
17 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-932370"></a>

## UTestBTTask_Log::ExecuteTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_Log.cpp, строка 20 · function

```
EBTNodeResult::Type UTestBTTask_Log::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 20–32

```
22 Объявляет — FBTLogTaskMemory* MyMemory = CastInstanceNodeMemory<FBTLogTaskMemory>(NodeMemory);
23 Записывает в MyMemory->EndFrameIdx значение ExecutionTicks + FAITestHelpers::FramesCounter()
25 Вызывает LogExecution(OwnerComp, LogIndex)
26 Если (ExecutionTicks == 0)
28   Возвращает LogResult
31 Возвращает EBTNodeResult::InProgress
```

<a id="sym-932371"></a>

## UTestBTTask_Log::TickTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_Log.cpp, строка 34 · function

```
void UTestBTTask_Log::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 34–48

```
36 Объявляет — FBTLogTaskMemory* MyMemory = CastInstanceNodeMemory<FBTLogTaskMemory>(NodeMemory);
38 Если (LogTickIndex != -1)
40   Вызывает LogExecution(OwnerComp, LogTickIndex)
43 Если (FAITestHelpers::FramesCounter() >= MyMemory->EndFrameIdx)
45   Вызывает LogExecution(OwnerComp, LogFinished)
46   Вызывает FinishLatentTask(OwnerComp, LogResult)
```

<a id="sym-932372"></a>

## UTestBTTask_Log::GetInstanceMemorySize

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_Log.cpp, строка 50 · function

```
uint16 UTestBTTask_Log::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTLogTaskMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает sizeof(FBTLogTaskMemory)
```

<a id="sym-932373"></a>

## UTestBTTask_Log::InitializeMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_Log.cpp, строка 55 · function

```
void UTestBTTask_Log::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 55–58

```
57 Вызывает InitializeNodeMemory<FBTLogTaskMemory>(NodeMemory, InitType)
```

<a id="sym-932374"></a>

## UTestBTTask_Log::CleanupMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_Log.cpp, строка 60 · function

```
void UTestBTTask_Log::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 60–63

```
62 Вызывает CleanupNodeMemory<FBTLogTaskMemory>(NodeMemory, CleanupType)
```

<a id="sym-932375"></a>

## UTestBTTask_Log::LogExecution

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_Log.cpp, строка 65 · function

```
void UTestBTTask_Log::LogExecution(UBehaviorTreeComponent & OwnerComp,int32 LogNumber)
```

AST · строки 65–71

```
67 Если (LogNumber >= 0)
69   Вызывает UMockAI_BT::ExecutionLog.Add(LogNumber)
```

<a id="sym-932376"></a>

## UTestBTTask_RunBehavior::UTestBTTask_RunBehavior

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_RunBehavior.cpp, строка 7 · function

```
UTestBTTask_RunBehavior::UTestBTTask_RunBehavior(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в NodeName значение TEXT("Test Run Behavior")
```

<a id="sym-932377"></a>

## UTestBTTask_SetFlag::UTestBTTask_SetFlag

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetFlag.cpp, строка 9 · function

```
UTestBTTask_SetFlag::UTestBTTask_SetFlag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–17

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "Log"
12 Записывает в TaskResult значение EBTNodeResult::Succeeded
13 Записывает в KeyName значение TEXT("Bool1")
14 Записывает в bValue значение true
15 Записывает в OnAbortKeyName значение FName()
16 Записывает в bOnAbortValue значение true
```

<a id="sym-932378"></a>

## UTestBTTask_SetFlag::ExecuteTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetFlag.cpp, строка 19 · function

```
EBTNodeResult::Type UTestBTTask_SetFlag::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 19–23

```
21 Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Bool>(KeyName, bValue)
22 Возвращает TaskResult
```

<a id="sym-932379"></a>

## UTestBTTask_SetFlag::AbortTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetFlag.cpp, строка 25 · function

```
EBTNodeResult::Type UTestBTTask_SetFlag::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 25–32

```
27 Если (OnAbortKeyName.IsValid())
29   Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Bool>(OnAbortKeyName, bOnAbortValue)
31 Возвращает EBTNodeResult::Aborted
```

<a id="sym-932380"></a>

## UTestBTTask_SetValue::UTestBTTask_SetValue

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValue.cpp, строка 9 · function

```
UTestBTTask_SetValue::UTestBTTask_SetValue(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–17

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "SetValue"
12 Записывает в TaskResult значение EBTNodeResult::Succeeded
13 Записывает в KeyName значение TEXT("Int")
14 Записывает в Value значение 1
15 Записывает в OnAbortKeyName значение FName()
16 Записывает в OnAbortValue значение 1
```

<a id="sym-932381"></a>

## UTestBTTask_SetValue::ExecuteTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValue.cpp, строка 19 · function

```
EBTNodeResult::Type UTestBTTask_SetValue::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 19–23

```
21 Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Int>(KeyName, Value)
22 Возвращает TaskResult
```

<a id="sym-932382"></a>

## UTestBTTask_SetValue::AbortTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValue.cpp, строка 25 · function

```
EBTNodeResult::Type UTestBTTask_SetValue::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 25–32

```
27 Если (OnAbortKeyName.IsValid())
29   Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Int>(OnAbortKeyName, OnAbortValue)
31 Возвращает EBTNodeResult::Aborted
```

<a id="sym-932383"></a>

## UTestBTTask_SetValuesWithLogs::UTestBTTask_SetValuesWithLogs

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValuesWithLogs.cpp, строка 11 · function

```
UTestBTTask_SetValuesWithLogs::UTestBTTask_SetValuesWithLogs(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–30

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в NodeName значение "SetValues"
14 Записывает в ExecutionTicks1 значение 0
15 Записывает в ExecutionTicks2 значение 0
16 Записывает в LogIndex значение 0
17 Записывает в LogFinished значение -1
18 Записывает в LogTickIndex значение -1
19 Записывает в TaskResult значение EBTNodeResult::Succeeded
20 Записывает в KeyName1 значение TEXT("Int")
21 Записывает в Value1 значение 1
22 Записывает в KeyName2 значение TEXT("Int2")
23 Записывает в Value2 значение 1
24 Записывает в OnAbortKeyName значение FName()
25 Записывает в OnAbortValue значение 1
27 Записывает в bIgnoreRestartSelf значение true
29 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-932384"></a>

## UTestBTTask_SetValuesWithLogs::ExecuteTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValuesWithLogs.cpp, строка 32 · function

```
EBTNodeResult::Type UTestBTTask_SetValuesWithLogs::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 32–52

```
34 Объявляет — FBTSetValueTaskMemory* MyMemory = CastInstanceNodeMemory<FBTSetValueTaskMemory>(NodeMemory);
35 Записывает в MyMemory->EndFrameIdx значение ExecutionTicks1 + FAITestHelpers::FramesCounter()
36 Записывает в MyMemory->EndFrameIdx2 значение MyMemory->EndFrameIdx + ExecutionTicks2
38 Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Int>(KeyName1, Value1)
39 Вызывает LogExecution(OwnerComp, LogIndex)
41 Если (ExecutionTicks1 == 0)
43   Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Int>(KeyName2, Value2)
45   Если (ExecutionTicks2 == 0)
47     Возвращает TaskResult
51 Возвращает EBTNodeResult::InProgress
```

<a id="sym-932385"></a>

## UTestBTTask_SetValuesWithLogs::TickTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValuesWithLogs.cpp, строка 53 · function

```
void UTestBTTask_SetValuesWithLogs::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 53–70

```
55 Объявляет — FBTSetValueTaskMemory* MyMemory = CastInstanceNodeMemory<FBTSetValueTaskMemory>(NodeMemory);
57 Вызывает LogExecution(OwnerComp, LogTickIndex)
59 Если (FAITestHelpers::FramesCounter() >= MyMemory->EndFrameIdx)
61   Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Int>(KeyName2, Value2)
62   Записывает в MyMemory->EndFrameIdx значение TNumericLimits<uint64>::Max()
65 Если (FAITestHelpers::FramesCounter() >= MyMemory->EndFrameIdx2)
67   Вызывает LogExecution(OwnerComp, LogFinished)
68   Вызывает FinishLatentTask(OwnerComp, TaskResult)
```

<a id="sym-932386"></a>

## UTestBTTask_SetValuesWithLogs::GetInstanceMemorySize

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValuesWithLogs.cpp, строка 72 · function

```
uint16 UTestBTTask_SetValuesWithLogs::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTSetValueTaskMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает sizeof(FBTSetValueTaskMemory)
```

<a id="sym-932387"></a>

## UTestBTTask_SetValuesWithLogs::InitializeMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValuesWithLogs.cpp, строка 77 · function

```
void UTestBTTask_SetValuesWithLogs::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 77–80

```
79 Вызывает InitializeNodeMemory<FBTSetValueTaskMemory>(NodeMemory, InitType)
```

<a id="sym-932388"></a>

## UTestBTTask_SetValuesWithLogs::CleanupMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValuesWithLogs.cpp, строка 82 · function

```
void UTestBTTask_SetValuesWithLogs::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 82–85

```
84 Вызывает CleanupNodeMemory<FBTSetValueTaskMemory>(NodeMemory, CleanupType)
```

<a id="sym-932389"></a>

## UTestBTTask_SetValuesWithLogs::AbortTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValuesWithLogs.cpp, строка 87 · function

```
EBTNodeResult::Type UTestBTTask_SetValuesWithLogs::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 87–94

```
89 Если (OnAbortKeyName.IsValid())
91   Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Int>(OnAbortKeyName, OnAbortValue)
93 Возвращает EBTNodeResult::Aborted
```

<a id="sym-932390"></a>

## UTestBTTask_SetValuesWithLogs::LogExecution

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_SetValuesWithLogs.cpp, строка 96 · function

```
void UTestBTTask_SetValuesWithLogs::LogExecution(UBehaviorTreeComponent & OwnerComp,int32 LogNumber)
```

AST · строки 96–102

```
98 Если (LogNumber >= 0)
100   Вызывает UMockAI_BT::ExecutionLog.Add(LogNumber)
```

<a id="sym-932391"></a>

## UTestBTTask_TimerBasedLatent::UTestBTTask_TimerBasedLatent

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 10 · function

```
UTestBTTask_TimerBasedLatent::UTestBTTask_TimerBasedLatent()
```

Передаёт управление INIT_TASK_NODE_NOTIFY_FLAGS без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-932392"></a>

## UTestBTTask_TimerBasedLatent::ExecuteTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 15 · function

```
EBTNodeResult::Type UTestBTTask_TimerBasedLatent::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 15–42

```
17 Объявляет — FBTTimerBasedLatentTaskMemory* TaskMemory = CastInstanceNodeMemory<FBTTimerBasedLatentTaskMemory>(NodeMemory);
18 Записывает в TaskMemory->bIsAborting значение false
20 Вызывает LogExecution(OwnerComp, LogIndexExecuteStart)
21 Если (NumTicksExecuting == 0)
23   Вызывает LogExecution(OwnerComp, LogIndexExecuteFinish)
24   Возвращает LogResult
27 Если (const UWorld* World = OwnerComp.GetWorld())
29   Объявляет — const float DeltaTime = NumTicksExecuting * FAITestHelpers::TickInterval;
30   Вызывает World->GetTimerManager().SetTimer(TaskMemory->TimerHandle, FTimerDelegate::CreateWeakLambda(this, [&OwnerComp, TaskMemory, this]() { TaskMemory->TimerHandle.Invalidate(); ensure(!TaskMemory->bIsAborting); LogExecution(OwnerComp, LogIndexExecuteFinish); FinishLatentTask(OwnerComp, LogResult); }), DeltaTime, false)
41 Возвращает EBTNodeResult::InProgress
```

<a id="sym-932393"></a>

## UTestBTTask_TimerBasedLatent::ExecuteTask::__anon2b25d0370102

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 32 · function

```
UTestBTTask_TimerBasedLatent::ExecuteTask::__anon2b25d0370102()
```

Лямбда AST · строки 32–38

```
31 Захват лямбды — [&OwnerComp, TaskMemory, this]
33 Вызывает TaskMemory->TimerHandle.Invalidate()
35 Вызывает ensure(!TaskMemory->bIsAborting)
36 Вызывает LogExecution(OwnerComp, LogIndexExecuteFinish)
37 Вызывает FinishLatentTask(OwnerComp, LogResult)
```

<a id="sym-932394"></a>

## UTestBTTask_TimerBasedLatent::AbortTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 44 · function

```
EBTNodeResult::Type UTestBTTask_TimerBasedLatent::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 44–71

```
46 Объявляет — FBTTimerBasedLatentTaskMemory* TaskMemory = CastInstanceNodeMemory<FBTTimerBasedLatentTaskMemory>(NodeMemory);
47 Записывает в TaskMemory->bIsAborting значение true
49 Вызывает LogExecution(OwnerComp, LogIndexAbortStart)
50 Если (NumTicksAborting == 0)
52   Вызывает LogExecution(OwnerComp, LogIndexAbortFinish)
53   Возвращает EBTNodeResult::Aborted
56 Если (const UWorld* World = OwnerComp.GetWorld())
58   Объявляет — const float DeltaTime = NumTicksAborting * FAITestHelpers::TickInterval;
59   Вызывает World->GetTimerManager().SetTimer(TaskMemory->TimerHandle, FTimerDelegate::CreateWeakLambda(this, [&OwnerComp, TaskMemory, this]() { TaskMemory->TimerHandle.Invalidate(); ensure(TaskMemory->bIsAborting); LogExecution(OwnerComp, LogIndexAbortFinish); FinishLatentAbort(OwnerComp); }), DeltaTime, false)
70 Возвращает EBTNodeResult::InProgress
```

<a id="sym-932395"></a>

## UTestBTTask_TimerBasedLatent::AbortTask::__anon2b25d0370202

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 61 · function

```
UTestBTTask_TimerBasedLatent::AbortTask::__anon2b25d0370202()
```

Лямбда AST · строки 61–67

```
60 Захват лямбды — [&OwnerComp, TaskMemory, this]
62 Вызывает TaskMemory->TimerHandle.Invalidate()
64 Вызывает ensure(TaskMemory->bIsAborting)
65 Вызывает LogExecution(OwnerComp, LogIndexAbortFinish)
66 Вызывает FinishLatentAbort(OwnerComp)
```

<a id="sym-932396"></a>

## UTestBTTask_TimerBasedLatent::GetInstanceMemorySize

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 73 · function

```
uint16 UTestBTTask_TimerBasedLatent::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTTimerBasedLatentTaskMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает sizeof(FBTTimerBasedLatentTaskMemory)
```

<a id="sym-932397"></a>

## UTestBTTask_TimerBasedLatent::InitializeMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 78 · function

```
void UTestBTTask_TimerBasedLatent::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,const EBTMemoryInit::Type InitType) const
```

AST · строки 78–81

```
80 Вызывает InitializeNodeMemory<FBTTimerBasedLatentTaskMemory>(NodeMemory, InitType)
```

<a id="sym-932398"></a>

## UTestBTTask_TimerBasedLatent::CleanupMemory

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 83 · function

```
void UTestBTTask_TimerBasedLatent::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,const EBTMemoryClear::Type CleanupType) const
```

AST · строки 83–95

```
85 Объявляет — const FBTTimerBasedLatentTaskMemory* TaskMemory = CastInstanceNodeMemory<FBTTimerBasedLatentTaskMemory>(NodeMemory);
86 Если (TaskMemory->TimerHandle.IsValid())
88   Если (const UWorld* World = OwnerComp.GetWorld())
90     Вызывает World->GetTimerManager().ClearTimer(CastInstanceNodeMemory<FBTTimerBasedLatentTaskMemory>(NodeMemory)->TimerHandle)
94 Вызывает CleanupNodeMemory<FBTTimerBasedLatentTaskMemory>(NodeMemory, CleanupType)
```

<a id="sym-932399"></a>

## UTestBTTask_TimerBasedLatent::LogExecution

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_TimerBasedLatent.cpp, строка 97 · function

```
void UTestBTTask_TimerBasedLatent::LogExecution(UBehaviorTreeComponent &,const int32 LogNumber) const
```

AST · строки 97–103

```
99 Если (LogNumber >= 0)
101   Вызывает UMockAI_BT::ExecutionLog.Add(LogNumber)
```

<a id="sym-932400"></a>

## UTestBTTask_ToggleFlag::UTestBTTask_ToggleFlag

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_ToggleFlag.cpp, строка 9 · function

```
UTestBTTask_ToggleFlag::UTestBTTask_ToggleFlag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в NodeName значение "Log"
12 Записывает в TaskResult значение EBTNodeResult::Succeeded
13 Записывает в KeyName значение TEXT("Bool1")
14 Записывает в NumToggles значение 1
```

<a id="sym-932401"></a>

## UTestBTTask_ToggleFlag::ExecuteTask

Source/Developer/AITestSuite/Private/BehaviorTree/TestBTTask_ToggleFlag.cpp, строка 17 · function

```
EBTNodeResult::Type UTestBTTask_ToggleFlag::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 17–24

```
19 Цикл — for (int i = 0; i < NumToggles; i++)
21   Вызывает OwnerComp.GetBlackboardComponent()->SetValue<UBlackboardKeyType_Bool>(KeyName, !OwnerComp.GetBlackboardComponent()->GetValue<UBlackboardKeyType_Bool>(KeyName))
23 Возвращает TaskResult
```

<a id="sym-932402"></a>

## FTestTickHelper::Tick

Source/Developer/AITestSuite/Private/MockAI/MockAI.cpp, строка 13 · function

```
void FTestTickHelper::Tick(float DeltaTime)
```

AST · строки 13–19

```
15 Если (Owner.IsValid())
17   Вызывает Owner->TickMe(DeltaTime)
```

<a id="sym-932403"></a>

## FTestTickHelper::GetStatId

Source/Developer/AITestSuite/Private/MockAI/MockAI.cpp, строка 21 · function

```
TStatId FTestTickHelper::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTestTickHelper, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTestTickHelper, STATGROUP_Tickables)
```

<a id="sym-932404"></a>

## UMockAI::UMockAI

Source/Developer/AITestSuite/Private/MockAI/MockAI.cpp, строка 29 · function

```
UMockAI::UMockAI(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–44

```
30 Инициализирует — : Super(ObjectInitializer)
32 Если (!HasAnyFlags(RF_ClassDefaultObject))
34   Объявляет — UWorld* World = FAITestHelpers::GetWorld();
35   Если (ensureMsgf(World != nullptr, TEXT("A world is required to spawn the associated test actor")))
37     Объявляет — FActorSpawnParameters SpawnParameters;
38     Записывает в SpawnParameters.Name значение TEXT("MockAIActor")
39     Записывает в SpawnParameters.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
40     Записывает в SpawnParameters.ObjectFlags значение RF_Transient
41     Записывает в Actor значение World->SpawnActor<AActor>(SpawnParameters)
```

<a id="sym-932405"></a>

## UMockAI::~UMockAI

Source/Developer/AITestSuite/Private/MockAI/MockAI.cpp, строка 46 · function

```
UMockAI::~UMockAI()
```

AST · строки 46–54

```
48 Вызывает TickHelper.Owner.Reset()
50 Если (Actor != nullptr)
52   Вызывает Actor->Destroy()
```

<a id="sym-932406"></a>

## UMockAI::SetEnableTicking

Source/Developer/AITestSuite/Private/MockAI/MockAI.cpp, строка 56 · function

```
void UMockAI::SetEnableTicking(bool bShouldTick)
```

AST · строки 56–66

```
58 Если (bShouldTick)
60   Записывает в TickHelper.Owner значение this
62 Иначе
64   Записывает в TickHelper.Owner значение nullptr
```

<a id="sym-932407"></a>

## UMockAI::UseBlackboardComponent

Source/Developer/AITestSuite/Private/MockAI/MockAI.cpp, строка 68 · function

```
void UMockAI::UseBlackboardComponent()
```

AST · строки 68–71

```
70 Записывает в BBComp значение NewObject<UBlackboardComponent>(Actor)
```

<a id="sym-932408"></a>

## UMockAI::UsePerceptionComponent

Source/Developer/AITestSuite/Private/MockAI/MockAI.cpp, строка 73 · function

```
void UMockAI::UsePerceptionComponent()
```

AST · строки 73–76

```
75 Записывает в PerceptionComp значение NewObject<UAIPerceptionComponent>(Actor)
```

<a id="sym-932409"></a>

## UMockAI::TickMe

Source/Developer/AITestSuite/Private/MockAI/MockAI.cpp, строка 78 · function

```
void UMockAI::TickMe(float DeltaTime)
```

AST · строки 78–94

```
80 Если (BBComp)
82   Вызывает BBComp->TickComponent(DeltaTime, ELevelTick::LEVELTICK_All, nullptr)
85 Если (PerceptionComp)
87   Вызывает PerceptionComp->TickComponent(DeltaTime, ELevelTick::LEVELTICK_All, nullptr)
90 Если (BrainComp)
92   Вызывает BrainComp->TickComponent(DeltaTime, ELevelTick::LEVELTICK_All, nullptr)
```

<a id="sym-932410"></a>

## UMockAI_BT::UMockAI_BT

Source/Developer/AITestSuite/Private/MockAI/MockAI_BT.cpp, строка 15 · function

```
UMockAI_BT::UMockAI_BT(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–37

```
16 Инициализирует — : Super(ObjectInitializer)
18 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
20   Вызывает UseBlackboardComponent()
21   Вызывает UseBrainComponent<UBehaviorTreeComponent>()
23   Записывает в BTComp значение Cast<UBehaviorTreeComponent>(BrainComp)
26   Записывает в BTComp->PrimaryComponentTick.bCanEverTick значение false
27   Вызывает BTComp->RegisterComponent()
32   Если (!BTComp->HasBeenInitialized() && BTComp->bWantsInitializeComponent)
34     Вызывает BTComp->InitializeComponent()
```

<a id="sym-932411"></a>

## UMockAI_BT::IsRunning

Source/Developer/AITestSuite/Private/MockAI/MockAI_BT.cpp, строка 39 · function

```
bool UMockAI_BT::IsRunning() const
```

AST · строки 39–42

```
41 Возвращает BTComp && BTComp->IsRunning() && BTComp->GetRootTree()
```

<a id="sym-932412"></a>

## UMockAI_BT::RunBT

Source/Developer/AITestSuite/Private/MockAI/MockAI_BT.cpp, строка 44 · function

```
void UMockAI_BT::RunBT(UBehaviorTree & BTAsset,EBTExecutionMode::Type RunType)
```

AST · строки 44–59

```
46 Если (BTAsset.BlackboardAsset)
48   Вызывает BBComp->InitializeBlackboard(*BTAsset.BlackboardAsset)
50 Вызывает BBComp->CacheBrainComponent(*BTComp)
51 Вызывает BTComp->CacheBlackboardComponent(BBComp)
53 Объявляет — UWorld* World = FAITestHelpers::GetWorld();
55 Вызывает BBComp->RegisterComponentWithWorld(World)
56 Вызывает BTComp->RegisterComponentWithWorld(World)
58 Вызывает BTComp->StartTree(BTAsset, RunType)
```

<a id="sym-932413"></a>

## UMockTask_Log::UMockTask_Log

Source/Developer/AITestSuite/Private/MockAI/MockGameplayTasks.cpp, строка 11 · function

```
UMockTask_Log::UMockTask_Log(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer) , Logger(nullptr) , bShoudEndAsPartOfActivation(false)
15 Пустое тело функции.
```

<a id="sym-932414"></a>

## UMockTask_Log::CreateTask

Source/Developer/AITestSuite/Private/MockAI/MockGameplayTasks.cpp, строка 19 · function

```
UMockTask_Log * UMockTask_Log::CreateTask(IGameplayTaskOwnerInterface & TaskOwner,FTestLogger<int32> & InLogger,const FGameplayResourceSet & Resources,uint8 Priority)
```

AST · строки 19–30

```
21 Объявляет — UMockTask_Log* Task = NewTask<UMockTask_Log>(TaskOwner);
22 Если (Task)
24   Записывает в Task->Logger значение &InLogger
25   Записывает в Task->RequiredResources значение Resources
26   Записывает в Task->ClaimedResources значение Resources
27   Записывает в Task->Priority значение Priority
29 Возвращает Task
```

<a id="sym-932415"></a>

## UMockTask_Log::Activate

Source/Developer/AITestSuite/Private/MockAI/MockGameplayTasks.cpp, строка 32 · function

```
void UMockTask_Log::Activate()
```

AST · строки 32–43

```
34 Если (Logger)
36   Вызывает Logger->Log(ETestTaskMessage::Activate)
38 Вызывает Super::Activate()
39 Если (bShoudEndAsPartOfActivation)
41   Вызывает EndTask()
```

<a id="sym-932416"></a>

## UMockTask_Log::OnDestroy

Source/Developer/AITestSuite/Private/MockAI/MockGameplayTasks.cpp, строка 45 · function

```
void UMockTask_Log::OnDestroy(bool bInOwnerFinished)
```

AST · строки 45–52

```
47 Если (Logger)
49   Вызывает Logger->Log(ETestTaskMessage::Ended)
51 Вызывает Super::OnDestroy(bInOwnerFinished)
```

<a id="sym-932417"></a>

## UMockTask_Log::TickTask

Source/Developer/AITestSuite/Private/MockAI/MockGameplayTasks.cpp, строка 54 · function

```
void UMockTask_Log::TickTask(float DeltaTime)
```

AST · строки 54–61

```
56 Если (Logger)
58   Вызывает Logger->Log(ETestTaskMessage::Tick)
60 Вызывает Super::TickTask(DeltaTime)
```

<a id="sym-932418"></a>

## UMockTask_Log::ExternalConfirm

Source/Developer/AITestSuite/Private/MockAI/MockGameplayTasks.cpp, строка 63 · function

```
void UMockTask_Log::ExternalConfirm(bool bEndTask)
```

AST · строки 63–70

```
65 Если (Logger)
67   Вызывает Logger->Log(ETestTaskMessage::ExternalConfirm)
69 Вызывает Super::ExternalConfirm(bEndTask)
```

<a id="sym-932419"></a>

## UMockTask_Log::ExternalCancel

Source/Developer/AITestSuite/Private/MockAI/MockGameplayTasks.cpp, строка 72 · function

```
void UMockTask_Log::ExternalCancel()
```

AST · строки 72–79

```
74 Если (Logger)
76   Вызывает Logger->Log(ETestTaskMessage::ExternalCancel)
78 Вызывает Super::ExternalCancel()
```

<a id="sym-932420"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogAITestSuite)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-932421"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogBehaviorTreeTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-932422"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogTestableEnsures)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-932423"></a>

## UE::AITestSuite::ConditionallyBreakOnTestFail

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 20 · function

```
void UE::AITestSuite::ConditionallyBreakOnTestFail()
```

AST · строки 20–26

```
22 Если (bBreakOnTestFail)
24   Вызывает UE_DEBUG_BREAK()
```

<a id="sym-932424"></a>

## FAITestHelpers::UpdateFrameCounter

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 38 · function

```
void FAITestHelpers::UpdateFrameCounter()
```

AST · строки 38–46

```
40 Объявляет — static uint64 PreviousFramesCounter = GFrameCounter;
41 Если (PreviousFramesCounter != GFrameCounter)
43   Операция — ++UpdatesCounter
44   Записывает в PreviousFramesCounter значение GFrameCounter
```

<a id="sym-932425"></a>

## FAITestHelpers::FramesCounter

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 48 · function

```
uint64 FAITestHelpers::FramesCounter()
```

AST · строки 48–51

```
50 Возвращает UpdatesCounter
```

<a id="sym-932426"></a>

## FAITestCommand_WaitSeconds::Update

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 54 · function

```
bool FAITestCommand_WaitSeconds::Update()
```

AST · строки 54–62

```
56 Объявляет — const double NewTime = FPlatformTime::Seconds();
57 Если (NewTime - StartTime >= Duration)
59   Возвращает true
61 Возвращает false
```

<a id="sym-932427"></a>

## FAITestCommand_WaitOneTick::Update

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 64 · function

```
bool FAITestCommand_WaitOneTick::Update()
```

AST · строки 64–72

```
66 Если (bAlreadyRun == false)
68   Записывает в bAlreadyRun значение true
69   Возвращает true
71 Возвращает false
```

<a id="sym-932428"></a>

## FAITestCommand_SetUpTest::Update

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 74 · function

```
bool FAITestCommand_SetUpTest::Update()
```

AST · строки 74–77

```
76 Возвращает AITest && AITest->SetUp()
```

<a id="sym-932429"></a>

## FAITestCommand_PerformTest::Update

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 79 · function

```
bool FAITestCommand_PerformTest::Update()
```

AST · строки 79–82

```
81 Возвращает AITest == nullptr || AITest->Update()
```

<a id="sym-932430"></a>

## FAITestCommand_VerifyTestResults::Update

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 84 · function

```
bool FAITestCommand_VerifyTestResults::Update()
```

AST · строки 84–92

```
86 Если (AITest)
88   Вызывает AITest->VerifyLatentResults()
91 Возвращает true
```

<a id="sym-932431"></a>

## FAITestCommand_TearDownTest::Update

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 94 · function

```
bool FAITestCommand_TearDownTest::Update()
```

AST · строки 94–103

```
96 Если (AITest)
98   Вызывает AITest->TearDown()
99   Операция — delete AITest
100   Записывает в AITest значение nullptr
102 Возвращает true
```

<a id="sym-932432"></a>

## FAITestHelpers::GetWorld

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 107 · function

```
UWorld * FAITestHelpers::GetWorld()
```

AST · строки 107–116

```
109 Ветка препроцессора — #if WITH_EDITOR
110   Если (GIsEditor)
112     Возвращает GWorld
115 Возвращает GEngine->GetWorldContexts()[0].World()
```

<a id="sym-932433"></a>

## FAITestBase::~FAITestBase

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 122 · function

```
FAITestBase::~FAITestBase()
```

Передаёт управление check с аргументами bTearedDown && "Super implementation of TearDown not called!". Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает check(bTearedDown && "Super implementation of TearDown not called!")
```

<a id="sym-932434"></a>

## FAITestBase::AddAutoDestroyObject

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 127 · function

```
void FAITestBase::AddAutoDestroyObject(UObject & ObjectRef)
```

AST · строки 127–131

```
129 Вызывает ObjectRef.AddToRoot()
130 Вызывает SpawnedObjects.Add(&ObjectRef)
```

<a id="sym-932435"></a>

## FAITestBase::GetWorld

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 133 · function

```
UWorld & FAITestBase::GetWorld() const
```

Границы Ctags · строки 133–138

```
135 Объявляет — UWorld* World = FAITestHelpers::GetWorld();
136 Вызывает check(World)
137 Возвращает *World
```

<a id="sym-932436"></a>

## FAITestBase::TearDown

Source/Developer/AITestSuite/Private/Tests/AITestsCommon.cpp, строка 140 · function

```
void FAITestBase::TearDown()
```

AST · строки 140–149

```
142 Записывает в bTearedDown значение true
143 Перебор — for (auto AutoDestroyedObject : SpawnedObjects)
145   Вызывает AutoDestroyedObject->RemoveFromRoot()
146   Вызывает AutoDestroyedObject->MarkAsGarbage()
148 Вызывает SpawnedObjects.Reset()
```

<a id="sym-932437"></a>

## FAITest_SimpleBT::FAITest_SimpleBT

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 28 · function

```
FAITest_SimpleBT::FAITest_SimpleBT()
```

AST · строки 28–37

```
30 Записывает в bUseSystemTicking значение false
32 Записывает в BTAsset значение &FBTBuilder::CreateBehaviorTree()
33 Если (BTAsset)
35   Вызывает AddAutoDestroyObject(*BTAsset)
```

<a id="sym-932438"></a>

## FAITest_SimpleBT::SetUp

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 39 · function

```
bool FAITest_SimpleBT::SetUp()
```

AST · строки 39–54

```
41 Вызывает FAITestBase::SetUp()
43 Записывает в AIBTUser значение NewAutoDestroyObject<UMockAI_BT>()
45 Вызывает UMockAI_BT::ExecutionLog.Reset()
47 Если (AIBTUser && BTAsset)
49   Вызывает AIBTUser->RunBT(*BTAsset, EBTExecutionMode::SingleRun)
50   Вызывает AIBTUser->SetEnableTicking(bUseSystemTicking)
51   Возвращает true
53 Возвращает false
```

<a id="sym-932439"></a>

## FAITest_SimpleBT::Update

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 56 · function

```
bool FAITest_SimpleBT::Update()
```

AST · строки 56–83

```
58 Вызывает FAITestHelpers::UpdateFrameCounter()
60 Если (AIBTUser != nullptr)
64   Объявляет — FTimerManager& TimerManager = GetWorld().GetTimerManager();
65   Если (!TimerManager.HasBeenTickedThisFrame())
67     Вызывает TimerManager.Tick(FAITestHelpers::TickInterval)
70   Если (bUseSystemTicking == false)
72     Вызывает AIBTUser->TickMe(FAITestHelpers::TickInterval)
75   Если (AIBTUser->IsRunning())
77     Возвращает false
81 Вызывает VerifyResults()
82 Возвращает true
```

<a id="sym-932440"></a>

## FAITest_SimpleBT::VerifyResults

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 85 · function

```
bool FAITest_SimpleBT::VerifyResults()
```

AST · строки 85–114

```
87 Объявляет — const bool bMatch = (ExpectedResult == UMockAI_BT::ExecutionLog);
89 Если (!bMatch)
91   Объявляет — FString DescriptionResult;
92   Цикл — for (int32 Idx = 0; Idx < UMockAI_BT::ExecutionLog.Num(); Idx++)
94     Обновляет DescriptionResult операцией += с TTypeToString<int32>::ToString(UMockAI_BT::ExecutionLog[Idx])
95     Если (Idx < (UMockAI_BT::ExecutionLog.Num() - 1))
97       Обновляет DescriptionResult операцией += с TEXT(", ")
101   Объявляет — FString DescriptionExpected;
102   Цикл — for (int32 Idx = 0; Idx < ExpectedResult.Num(); Idx++)
104     Обновляет DescriptionExpected операцией += с TTypeToString<int32>::ToString(ExpectedResult[Idx])
105     Если (Idx < (ExpectedResult.Num() - 1))
107       Обновляет DescriptionExpected операцией += с TEXT(", ")
111   Вызывает UE_LOGF(LogBehaviorTreeTest, Error, "Test scenario failed to produce expected results!\nExecution log: %ls\nExpected values: %ls", *DescriptionResult, *DescriptionExpected)
113 Возвращает bMatch
```

<a id="sym-932441"></a>

## FAITest_BTBasicSelector::FAITest_BTBasicSelector

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 122 · function

```
FAITest_BTBasicSelector::FAITest_BTBasicSelector()
```

AST · строки 122–140

```
124 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
126 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Failed)
128 Вызывает FBTBuilder::AddTask(CompNode, 1, EBTNodeResult::Succeeded)
130 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(CompNode)
133 Вызывает FBTBuilder::AddTask(CompNode, 2, EBTNodeResult::Succeeded, 2)
135 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Failed)
138 Вызывает ExpectedResult.Add(0)
139 Вызывает ExpectedResult.Add(2)
```

<a id="sym-932442"></a>

## FAITest_BTSearchSequenceForceSuccessTask::FAITest_BTSearchSequenceForceSuccessTask

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 146 · function

```
FAITest_BTSearchSequenceForceSuccessTask::FAITest_BTSearchSequenceForceSuccessTask()
```

AST · строки 146–174

```
148 Операция — enum { Task1Execute = 1, Task2Execute, Task3Execute, Task4Execute, }
156 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
158 Вызывает FBTBuilder::AddTask(CompNode, Task1Execute, EBTNodeResult::Succeeded)
161 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
163 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(CompNode)
164 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(CompNode)
167 Вызывает FBTBuilder::AddTask(CompNode, Task3Execute, EBTNodeResult::Failed)
169 Вызывает FBTBuilder::AddTask(CompNode, Task4Execute, EBTNodeResult::Succeeded)
172 Вызывает ExpectedResult.Add(Task1Execute)
173 Вызывает ExpectedResult.Add(Task3Execute)
```

<a id="sym-932443"></a>

## FAITest_BTDeepSearchSequenceForceSuccessSelf::FAITest_BTDeepSearchSequenceForceSuccessSelf

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 180 · function

```
FAITest_BTDeepSearchSequenceForceSuccessSelf::FAITest_BTDeepSearchSequenceForceSuccessSelf()
```

AST · строки 180–206

```
182 Операция — enum { Task1Execute = 1, Task2Execute, }
188 Объявляет — UBTCompositeNode& Selector = FBTBuilder::AddSelector(*BTAsset);
190 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSequence(Selector);
192 Объявляет — UBTCompositeNode& InnerSequence = FBTBuilder::AddSequence(MainSequence);
195 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(MainSequence)
196 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(MainSequence)
198 Вызывает FBTBuilder::AddTask(InnerSequence, Task1Execute, EBTNodeResult::Succeeded)
201 Вызывает FBTBuilder::AddTask(MainSequence, Task2Execute, EBTNodeResult::Succeeded)
205 Вызывает ExpectedResult.Add(Task2Execute)
```

<a id="sym-932444"></a>

## FAITest_BTSearchParentNotAffectedByForceSuccessChild::FAITest_BTSearchParentNotAffectedByForceSuccessChild

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 212 · function

```
FAITest_BTSearchParentNotAffectedByForceSuccessChild::FAITest_BTSearchParentNotAffectedByForceSuccessChild()
```

AST · строки 212–247

```
214 Операция — enum { Task1Execute = 1, Task2Execute, Task3Execute, Task4Execute, }
222 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSelector(*BTAsset);
224 Объявляет — UBTCompositeNode& MiddleSequence = FBTBuilder::AddSequence(MainSequence);
226 Объявляет — UBTCompositeNode& InnerSequence = FBTBuilder::AddSequence(MiddleSequence);
228 Вызывает FBTBuilder::AddTask(InnerSequence, Task1Execute, EBTNodeResult::Succeeded)
230 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(InnerSequence)
231 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(InnerSequence)
234 Вызывает FBTBuilder::AddTask(MiddleSequence, Task2Execute, EBTNodeResult::Succeeded)
236 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(MiddleSequence)
240 Вызывает FBTBuilder::AddTask(MiddleSequence, Task3Execute, EBTNodeResult::Succeeded)
243 Вызывает FBTBuilder::AddTask(MainSequence, Task4Execute, EBTNodeResult::Succeeded)
246 Вызывает ExpectedResult.Add(Task4Execute)
```

<a id="sym-932445"></a>

## FAITest_BTDecoratorBlueprint::FAITest_BTDecoratorBlueprint

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 253 · function

```
FAITest_BTDecoratorBlueprint::FAITest_BTDecoratorBlueprint()
```

AST · строки 253–289

```
255 Операция — enum { DecoratorBlueprintCalculate = 1, DecoratorBlueprintBecomeRelevant, DecoratorBlueprintCeaseRelevant, Task1Execute, Task2Execute, Task3Execute, }
265 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
267 Объявляет — UBTCompositeNode& CompNode1 = FBTBuilder::AddSequence(CompNode);
268 Вызывает FBTBuilder::WithDecoratorBlueprint(CompNode, EBTFlowAbortMode::Both, EBPConditionType::TrueCondition, DecoratorBlueprintBecomeRelevant, DecoratorBlueprintCeaseRelevant, DecoratorBlueprintCalculate)
271 Вызывает FBTBuilder::AddTask(CompNode1, Task1Execute, EBTNodeResult::Succeeded)
274 Вызывает FBTBuilder::AddTask(CompNode1, Task2Execute, EBTNodeResult::Succeeded, /*ExecutionTicks*/1)
277 Вызывает FBTBuilder::AddTask(CompNode, Task3Execute, EBTNodeResult::Failed)
280 Вызывает ExpectedResult.Add(DecoratorBlueprintCalculate/*1*/)
281 Вызывает ExpectedResult.Add(DecoratorBlueprintBecomeRelevant/*2*/)
282 Вызывает ExpectedResult.Add(DecoratorBlueprintCalculate/*1*/)
283 Вызывает ExpectedResult.Add(Task1Execute/*4*/)
284 Вызывает ExpectedResult.Add(DecoratorBlueprintCalculate/*1*/)
285 Вызывает ExpectedResult.Add(Task2Execute/*5*/)
286 Вызывает ExpectedResult.Add(DecoratorBlueprintCalculate/*1*/)
287 Вызывает ExpectedResult.Add(DecoratorBlueprintCalculate/*1*/)
288 Вызывает ExpectedResult.Add(DecoratorBlueprintCeaseRelevant/*3*/)
```

<a id="sym-932446"></a>

## FAITest_BTDecoratorBlueprintNoConditionImpl::FAITest_BTDecoratorBlueprintNoConditionImpl

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 295 · function

```
FAITest_BTDecoratorBlueprintNoConditionImpl::FAITest_BTDecoratorBlueprintNoConditionImpl()
```

AST · строки 295–325

```
297 Операция — enum { DecoratorBlueprintCalculate = 1, DecoratorBlueprintBecomeRelevant, DecoratorBlueprintCeaseRelevant, Task1Execute, Task2Execute, Task3Execute, }
307 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
310 Вызывает FBTBuilder::AddTask(CompNode, Task1Execute, EBTNodeResult::Succeeded)
311 Вызывает FBTBuilder::WithDecoratorBlueprint(CompNode, EBTFlowAbortMode::LowerPriority, EBPConditionType::NoCondition, DecoratorBlueprintBecomeRelevant, DecoratorBlueprintCeaseRelevant, DecoratorBlueprintCalculate, TEXT("Bool1"))
314 Вызывает FBTBuilder::AddTaskFlagChange(CompNode, true, EBTNodeResult::Succeeded, TEXT("Bool1"))
315 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
318 Вызывает FBTBuilder::AddTask(CompNode, Task3Execute, EBTNodeResult::Succeeded, /*ExecutionTicks*/1)
321 Вызывает ExpectedResult.Add(DecoratorBlueprintCalculate/*1*/)
322 Вызывает ExpectedResult.Add(DecoratorBlueprintBecomeRelevant/*2*/)
323 Вызывает ExpectedResult.Add(Task3Execute/*6*/)
324 Вызывает ExpectedResult.Add(DecoratorBlueprintCeaseRelevant/*3*/)
```

<a id="sym-932447"></a>

## FAITest_BTDecoratorForceSuccessTaskFailed::FAITest_BTDecoratorForceSuccessTaskFailed

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 331 · function

```
FAITest_BTDecoratorForceSuccessTaskFailed::FAITest_BTDecoratorForceSuccessTaskFailed()
```

AST · строки 331–360

```
333 Операция — enum { Task1Execute = 1, Task2Execute, Task3Execute, Task4Execute, }
341 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSequence(*BTAsset);
343 Вызывает FBTBuilder::AddTask(MainSequence, Task1Execute, EBTNodeResult::Succeeded)
345 Объявляет — UBTCompositeNode& InnerSequence = FBTBuilder::AddSequence(MainSequence);
347 Вызывает FBTBuilder::AddTask(InnerSequence, Task2Execute, EBTNodeResult::Failed)
348 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(InnerSequence)
350 Вызывает FBTBuilder::AddTask(InnerSequence, Task3Execute, EBTNodeResult::Succeeded)
353 Вызывает FBTBuilder::AddTask(MainSequence, Task4Execute, EBTNodeResult::Succeeded)
356 Вызывает ExpectedResult.Add(Task1Execute)
357 Вызывает ExpectedResult.Add(Task2Execute)
358 Вызывает ExpectedResult.Add(Task3Execute)
359 Вызывает ExpectedResult.Add(Task4Execute)
```

<a id="sym-932448"></a>

## FAITest_BTDecoratorForceSuccessTaskFailedParentComposite::FAITest_BTDecoratorForceSuccessTaskFailedParentComposite

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 366 · function

```
FAITest_BTDecoratorForceSuccessTaskFailedParentComposite::FAITest_BTDecoratorForceSuccessTaskFailedParentComposite()
```

AST · строки 366–397

```
368 Операция — enum { Task1Execute = 1, Task2Execute, Task3Execute, Task4Execute, }
376 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSequence(*BTAsset);
378 Вызывает FBTBuilder::AddTask(MainSequence, Task1Execute, EBTNodeResult::Succeeded)
380 Объявляет — UBTCompositeNode& InnerSequence = FBTBuilder::AddSequence(MainSequence);
382 Вызывает FBTBuilder::WithDecoratorBlackboard(MainSequence, EArithmeticKeyOperation::NotEqual, /*IntValue*/1, EBTFlowAbortMode::Self, EBTBlackboardRestart::ResultChange)
384 Вызывает FBTBuilder::AddTaskValuesChangedWithLogs(InnerSequence, Task2Execute, EBTNodeResult::Succeeded, /*IntValue1*/1, /*IntValue2*/INDEX_NONE)
386 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(InnerSequence)
389 Вызывает FBTBuilder::AddTask(InnerSequence, Task3Execute, EBTNodeResult::Succeeded)
392 Вызывает FBTBuilder::AddTask(MainSequence, Task4Execute, EBTNodeResult::Succeeded)
395 Вызывает ExpectedResult.Add(Task1Execute)
396 Вызывает ExpectedResult.Add(Task2Execute)
```

<a id="sym-932449"></a>

## FAITest_BTDecoratorForceSuccessCompositeFailed::FAITest_BTDecoratorForceSuccessCompositeFailed

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 403 · function

```
FAITest_BTDecoratorForceSuccessCompositeFailed::FAITest_BTDecoratorForceSuccessCompositeFailed()
```

AST · строки 403–433

```
405 Операция — enum { Task1Execute=1, Task2Execute, Task3Execute, Task4Execute, }
413 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSequence(*BTAsset);
415 Вызывает FBTBuilder::AddTask(MainSequence, Task1Execute, EBTNodeResult::Succeeded)
417 Объявляет — UBTCompositeNode& InnerSequence = FBTBuilder::AddSequence(MainSequence);
419 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(MainSequence)
420 Вызывает FBTBuilder::WithDecoratorBlackboard(MainSequence, EArithmeticKeyOperation::NotEqual, /*IntValue*/1, EBTFlowAbortMode::Self, EBTBlackboardRestart::ResultChange)
422 Вызывает FBTBuilder::AddTaskValuesChangedWithLogs(InnerSequence, Task2Execute, EBTNodeResult::Succeeded, /*IntValue1*/1, /*IntValue2*/INDEX_NONE)
424 Вызывает FBTBuilder::AddTask(InnerSequence, Task3Execute, EBTNodeResult::Succeeded)
427 Вызывает FBTBuilder::AddTask(MainSequence, Task4Execute, EBTNodeResult::Succeeded)
430 Вызывает ExpectedResult.Add(Task1Execute)
431 Вызывает ExpectedResult.Add(Task2Execute)
432 Вызывает ExpectedResult.Add(Task4Execute)
```

<a id="sym-932450"></a>

## FAITest_BTDecoratorForceSuccessCompositeFailedFromLastChild::FAITest_BTDecoratorForceSuccessCompositeFailedFromLastChild

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 439 · function

```
FAITest_BTDecoratorForceSuccessCompositeFailedFromLastChild::FAITest_BTDecoratorForceSuccessCompositeFailedFromLastChild()
```

AST · строки 439–470

```
441 Операция — enum { Task1Execute=1, Task2Execute, Task3Execute, Task4Execute, }
449 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSequence(*BTAsset);
451 Вызывает FBTBuilder::AddTask(MainSequence, Task1Execute, EBTNodeResult::Succeeded)
453 Объявляет — UBTCompositeNode& InnerSequence = FBTBuilder::AddSequence(MainSequence);
455 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(MainSequence)
456 Вызывает FBTBuilder::WithDecoratorBlackboard(MainSequence, EArithmeticKeyOperation::NotEqual, /*IntValue*/1, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange)
458 Вызывает FBTBuilder::AddTask(InnerSequence, Task2Execute, EBTNodeResult::Succeeded)
460 Вызывает FBTBuilder::AddTaskValuesChangedWithLogs(InnerSequence, Task3Execute, EBTNodeResult::Succeeded, /*IntValue1*/1, /*IntValue2*/INDEX_NONE)
463 Вызывает FBTBuilder::AddTask(MainSequence, Task4Execute, EBTNodeResult::Succeeded)
466 Вызывает ExpectedResult.Add(Task1Execute)
467 Вызывает ExpectedResult.Add(Task2Execute)
468 Вызывает ExpectedResult.Add(Task3Execute)
469 Вызывает ExpectedResult.Add(Task4Execute)
```

<a id="sym-932451"></a>

## FAITest_BTDecoratorForceSuccessCompositeFailedChild::FAITest_BTDecoratorForceSuccessCompositeFailedChild

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 476 · function

```
FAITest_BTDecoratorForceSuccessCompositeFailedChild::FAITest_BTDecoratorForceSuccessCompositeFailedChild()
```

AST · строки 476–505

```
478 Операция — enum { Task1Execute = 1, Task2Execute, Task3Execute, Task4Execute, }
486 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSequence(*BTAsset);
488 Вызывает FBTBuilder::AddTask(MainSequence, Task1Execute, EBTNodeResult::Succeeded)
490 Объявляет — UBTCompositeNode& InnerSequence = FBTBuilder::AddSequence(MainSequence);
492 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(MainSequence)
494 Вызывает FBTBuilder::AddTask(InnerSequence, Task2Execute, EBTNodeResult::Failed)
496 Вызывает FBTBuilder::AddTask(InnerSequence, Task3Execute, EBTNodeResult::Succeeded)
499 Вызывает FBTBuilder::AddTask(MainSequence, Task4Execute, EBTNodeResult::Succeeded)
502 Вызывает ExpectedResult.Add(Task1Execute)
503 Вызывает ExpectedResult.Add(Task2Execute)
504 Вызывает ExpectedResult.Add(Task4Execute)
```

<a id="sym-932452"></a>

## FAITest_BTDecoratorForceSuccessCompositeFailedChildFromSubTree::FAITest_BTDecoratorForceSuccessCompositeFailedChildFromSubTree

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 511 · function

```
FAITest_BTDecoratorForceSuccessCompositeFailedChildFromSubTree::FAITest_BTDecoratorForceSuccessCompositeFailedChildFromSubTree()
```

AST · строки 511–549

```
513 Операция — enum { ChildTask1Execute = 1, ChildTask2Execute, Task1Execute, Task2Execute, }
522 Объявляет — UBehaviorTree* ChildAsset1 = &FBTBuilder::CreateBehaviorTree(*BTAsset);
523 Если (ChildAsset1)
525   Вызывает AddAutoDestroyObject(*ChildAsset1)
526   Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*ChildAsset1);
528   Вызывает FBTBuilder::AddTask(CompNode, ChildTask1Execute, EBTNodeResult::Succeeded)
529   Вызывает FBTBuilder::AddTaskFlagChange(CompNode, true, EBTNodeResult::InProgress, TEXT("Bool1"))
530   Вызывает FBTBuilder::AddTask(CompNode, ChildTask2Execute, EBTNodeResult::Succeeded)
535 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSequence(*BTAsset);
537 Вызывает FBTBuilder::AddTask(MainSequence, Task1Execute, EBTNodeResult::Succeeded)
538 Вызывает FBTBuilder::AddTaskSubtree(MainSequence, ChildAsset1)
540 Вызывает FBTBuilder::WithDecoratorBlackboard(MainSequence, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
541 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(MainSequence)
543 Вызывает FBTBuilder::AddTask(MainSequence, Task2Execute, EBTNodeResult::Succeeded)
546 Вызывает ExpectedResult.Add(Task1Execute)
547 Вызывает ExpectedResult.Add(ChildTask1Execute)
548 Вызывает ExpectedResult.Add(Task2Execute)
```

<a id="sym-932453"></a>

## FAITest_BTDecoratorForceSuccessTaskFailedSibling::FAITest_BTDecoratorForceSuccessTaskFailedSibling

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 555 · function

```
FAITest_BTDecoratorForceSuccessTaskFailedSibling::FAITest_BTDecoratorForceSuccessTaskFailedSibling()
```

AST · строки 555–585

```
557 Операция — enum { Task1Execute = 1, Task2Execute, Task3Execute, Task4Execute, }
565 Объявляет — UBTCompositeNode& MainSequence = FBTBuilder::AddSequence(*BTAsset);
567 Вызывает FBTBuilder::AddTask(MainSequence, Task1Execute, EBTNodeResult::Succeeded)
569 Объявляет — UBTCompositeNode& InnerSequence = FBTBuilder::AddSequence(MainSequence);
571 Вызывает FBTBuilder::AddTask(InnerSequence, Task2Execute, EBTNodeResult::Succeeded)
573 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(InnerSequence)
576 Вызывает FBTBuilder::AddTask(InnerSequence, Task3Execute, EBTNodeResult::Failed)
579 Вызывает FBTBuilder::AddTask(MainSequence, Task4Execute, EBTNodeResult::Succeeded)
582 Вызывает ExpectedResult.Add(Task1Execute)
583 Вызывает ExpectedResult.Add(Task2Execute)
584 Вызывает ExpectedResult.Add(Task3Execute)
```

<a id="sym-932454"></a>

## FAITest_BTBasicParallelWait::FAITest_BTBasicParallelWait

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 591 · function

```
FAITest_BTBasicParallelWait::FAITest_BTBasicParallelWait()
```

AST · строки 591–619

```
593 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
595 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddParallel(CompNode, EBTParallelMode::WaitForBackground);
597 Вызывает FBTBuilder::AddTaskLogFinish(CompNode2, 0, 10, EBTNodeResult::Succeeded, 6)
599 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode2);
601 Вызывает FBTBuilder::AddTaskLogFinish(CompNode3, 1, 11, EBTNodeResult::Succeeded, 3)
602 Вызывает FBTBuilder::AddTaskLogFinish(CompNode3, 2, 12, EBTNodeResult::Succeeded, 3)
603 Вызывает FBTBuilder::AddTaskLogFinish(CompNode3, 3, 13, EBTNodeResult::Succeeded, 3)
607 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
610 Вызывает ExpectedResult.Add(0)
611 Вызывает ExpectedResult.Add(1)
612 Вызывает ExpectedResult.Add(11)
613 Вызывает ExpectedResult.Add(2)
614 Вызывает ExpectedResult.Add(10)
615 Вызывает ExpectedResult.Add(12)
616 Вызывает ExpectedResult.Add(3)
617 Вызывает ExpectedResult.Add(13)
618 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932455"></a>

## FAITest_BTBasicParallelAbort::FAITest_BTBasicParallelAbort

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 625 · function

```
FAITest_BTBasicParallelAbort::FAITest_BTBasicParallelAbort()
```

AST · строки 625–650

```
627 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
629 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddParallel(CompNode, EBTParallelMode::AbortBackground);
631 Вызывает FBTBuilder::AddTaskLogFinish(CompNode2, 0, 10, EBTNodeResult::Succeeded, 6)
633 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode2);
635 Вызывает FBTBuilder::AddTaskLogFinish(CompNode3, 1, 11, EBTNodeResult::Succeeded, 4)
636 Вызывает FBTBuilder::AddTaskLogFinish(CompNode3, 2, 12, EBTNodeResult::Succeeded, 4)
637 Вызывает FBTBuilder::AddTaskLogFinish(CompNode3, 3, 13, EBTNodeResult::Succeeded, 4)
641 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
644 Вызывает ExpectedResult.Add(0)
645 Вызывает ExpectedResult.Add(1)
646 Вызывает ExpectedResult.Add(11)
647 Вызывает ExpectedResult.Add(2)
648 Вызывает ExpectedResult.Add(10)
649 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932456"></a>

## FAITest_BTCompositeDecorator::FAITest_BTCompositeDecorator

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 656 · function

```
FAITest_BTCompositeDecorator::FAITest_BTCompositeDecorator()
```

AST · строки 656–685

```
658 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
660 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
662 Вызывает FBTBuilder::AddTask(CompNode, 1, EBTNodeResult::Succeeded)
664 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::None, TEXT("Bool1"))
665 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::None, TEXT("Bool2"))
666 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::None, TEXT("Bool3"))
667 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::None, TEXT("Bool4"))
669 Объявляет — TArray<FBTDecoratorLogic>& CompositeOps = CompNode.Children.Last().DecoratorOps;
670 Вызывает CompositeOps.Add(FBTDecoratorLogic(EBTDecoratorLogic::Or, 3))
671 Вызывает CompositeOps.Add(FBTDecoratorLogic(EBTDecoratorLogic::Test, 0))
672 Вызывает CompositeOps.Add(FBTDecoratorLogic(EBTDecoratorLogic::Not, 1))
673 Вызывает CompositeOps.Add(FBTDecoratorLogic(EBTDecoratorLogic::And, 2))
674 Вызывает CompositeOps.Add(FBTDecoratorLogic(EBTDecoratorLogic::Test, 1))
675 Вызывает CompositeOps.Add(FBTDecoratorLogic(EBTDecoratorLogic::Test, 2))
676 Вызывает CompositeOps.Add(FBTDecoratorLogic(EBTDecoratorLogic::Test, 3))
679 Вызывает FBTBuilder::AddTask(CompNode, 2, EBTNodeResult::Succeeded)
682 Вызывает ExpectedResult.Add(0)
683 Вызывает ExpectedResult.Add(1)
684 Вызывает ExpectedResult.Add(2)
```

<a id="sym-932457"></a>

## FAITest_BTCompositeChildrenDecoratorsNotUnregistered::FAITest_BTCompositeChildrenDecoratorsNotUnregistered

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 721 · function

```
FAITest_BTCompositeChildrenDecoratorsNotUnregistered::FAITest_BTCompositeChildrenDecoratorsNotUnregistered()
```

AST · строки 721–769

```
723 Объявляет — UBTCompositeNode& CompNode0 = FBTBuilder::AddSequence(*BTAsset);
725 Вызывает FBTBuilder::AddTaskValueChange(CompNode0, 1, EBTNodeResult::Succeeded, TEXT("Int"))
727 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(CompNode0);
729 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
731 Вызывает FBTBuilder::AddTask(CompNode2, 0, EBTNodeResult::Succeeded)
733 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EArithmeticKeyOperation::Equal, 11, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange, TEXT("Int"), 110 /*LogIndexBecomeRelevant*/, 119 /*LogIndexCeaseRelevant*/)
737 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
739 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EArithmeticKeyOperation::Equal, 12, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange, TEXT("Int"), 120 /*LogIndexBecomeRelevant*/, 129 /*LogIndexCeaseRelevant*/)
743 Вызывает FBTBuilder::AddTaskValueChange(CompNode2, 0, EBTNodeResult::Succeeded, TEXT("Int"))
745 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EArithmeticKeyOperation::Equal, 1, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange, TEXT("Int"), 130 /*LogIndexBecomeRelevant*/, 139 /*LogIndexCeaseRelevant*/)
750 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Succeeded)
752 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EArithmeticKeyOperation::Equal, 2, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange, TEXT("Int"), 200 /*LogIndexBecomeRelevant*/, 299 /*LogIndexCeaseRelevant*/)
756 Вызывает FBTBuilder::AddTaskValueChange(CompNode, 2, EBTNodeResult::Succeeded, TEXT("Int"))
760 Вызывает ExpectedResult.Add(110)
761 Вызывает ExpectedResult.Add(120)
762 Вызывает ExpectedResult.Add(130)
763 Вызывает ExpectedResult.Add(200)
764 Вызывает ExpectedResult.Add(3)
765 Вызывает ExpectedResult.Add(119)
766 Вызывает ExpectedResult.Add(129)
767 Вызывает ExpectedResult.Add(139)
768 Вызывает ExpectedResult.Add(299)
```

<a id="sym-932458"></a>

## FAITest_BTCompositeFailedDecoratorUnregistersChildren::FAITest_BTCompositeFailedDecoratorUnregistersChildren

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 808 · function

```
FAITest_BTCompositeFailedDecoratorUnregistersChildren::FAITest_BTCompositeFailedDecoratorUnregistersChildren()
```

AST · строки 808–854

```
810 Объявляет — UBTCompositeNode& CompNode0 = FBTBuilder::AddSequence(*BTAsset);
812 Вызывает FBTBuilder::AddTaskValueChange(CompNode0, 1, EBTNodeResult::Succeeded, TEXT("Int"))
814 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(CompNode0);
816 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
818 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EArithmeticKeyOperation::Equal, 1, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange, TEXT("Int"), 100 /*LogIndexBecomeRelevant*/, 199 /*LogIndexCeaseRelevant*/)
821 Вызывает FBTBuilder::AddTask(CompNode2, 0, EBTNodeResult::Succeeded)
823 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EArithmeticKeyOperation::Equal, 11, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange, TEXT("Int"), 110 /*LogIndexBecomeRelevant*/, 119 /*LogIndexCeaseRelevant*/)
827 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
829 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EArithmeticKeyOperation::Equal, 12, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange, TEXT("Int"), 120 /*LogIndexBecomeRelevant*/, 129 /*LogIndexCeaseRelevant*/)
833 Вызывает FBTBuilder::AddTaskValueChange(CompNode2, 0, EBTNodeResult::Succeeded, TEXT("Int"))
836 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Succeeded)
838 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EArithmeticKeyOperation::Equal, 2, EBTFlowAbortMode::Both, EBTBlackboardRestart::ResultChange, TEXT("Int"), 200 /*LogIndexBecomeRelevant*/, 299 /*LogIndexCeaseRelevant*/)
841 Вызывает FBTBuilder::AddTaskValueChange(CompNode, 2, EBTNodeResult::Succeeded, TEXT("Int"))
845 Вызывает ExpectedResult.Add(100)
846 Вызывает ExpectedResult.Add(110)
847 Вызывает ExpectedResult.Add(120)
848 Вызывает ExpectedResult.Add(119)
849 Вызывает ExpectedResult.Add(129)
850 Вызывает ExpectedResult.Add(200)
851 Вызывает ExpectedResult.Add(3)
852 Вызывает ExpectedResult.Add(199)
853 Вызывает ExpectedResult.Add(299)
```

<a id="sym-932459"></a>

## FAITest_BTTimeLimitDecorator::FAITest_BTTimeLimitDecorator

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 860 · function

```
FAITest_BTTimeLimitDecorator::FAITest_BTTimeLimitDecorator()
```

AST · строки 860–884

```
862 Операция — enum { Task1Execute = 1, Task1Tick, Task2Execute, }
869 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
871 Вызывает FBTBuilder::AddTask(CompNode, Task1Execute, EBTNodeResult::Succeeded, /*ExecutionTicks*/ 5, Task1Tick)
873 Объявляет — constexpr float NumTicks = 2.5f;
874 Записывает в FBTBuilder::WithDecorator<UBTDecorator_TimeLimit>(CompNode).TimeLimit значение NumTicks * FAITestHelpers::TickInterval
877 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
880 Вызывает ExpectedResult.Add(Task1Execute)
881 Вызывает ExpectedResult.Add(Task1Tick)
882 Вызывает ExpectedResult.Add(Task1Tick)
883 Вызывает ExpectedResult.Add(Task2Execute)
```

<a id="sym-932460"></a>

## FAITest_BTTimeLimitInCompositeDecorator::FAITest_BTTimeLimitInCompositeDecorator

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 890 · function

```
FAITest_BTTimeLimitInCompositeDecorator::FAITest_BTTimeLimitInCompositeDecorator()
```

AST · строки 890–917

```
892 Операция — enum { Task1Execute = 1, Task1Tick, Task2Execute, }
899 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
901 Вызывает FBTBuilder::AddTask(CompNode, Task1Execute, EBTNodeResult::Succeeded, /*ExecutionTicks*/ 5, Task1Tick)
903 Объявляет — constexpr float NumTicks = 2.5f;
904 Записывает в FBTBuilder::WithDecorator<UBTDecorator_TimeLimit>(CompNode).TimeLimit значение NumTicks * FAITestHelpers::TickInterval
906 Объявляет — TArray<FBTDecoratorLogic>& CompositeOps = CompNode.Children.Last().DecoratorOps;
907 Вызывает CompositeOps.Add(FBTDecoratorLogic(EBTDecoratorLogic::Test, 0))
910 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
913 Вызывает ExpectedResult.Add(Task1Execute)
914 Вызывает ExpectedResult.Add(Task1Tick)
915 Вызывает ExpectedResult.Add(Task1Tick)
916 Вызывает ExpectedResult.Add(Task2Execute)
```

<a id="sym-932461"></a>

## FAITest_BTAbortingDuringServiceTick::FAITest_BTAbortingDuringServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 924 · function

```
FAITest_BTAbortingDuringServiceTick::FAITest_BTAbortingDuringServiceTick()
```

AST · строки 924–945

```
926 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
928 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
930 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
931 Вызывает FBTBuilder::WithServiceLog(CompNode2, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, TEXT("Bool1"))
933 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded, 10/*ExecutionTicks*/, 222/*LogTickIndex*/)
935 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
938 Вызывает ExpectedResult.Add(1)
939 Вызывает ExpectedResult.Add(3)
940 Вызывает ExpectedResult.Add(4)
941 Вызывает ExpectedResult.Add(222)
942 Вызывает ExpectedResult.Add(3)
943 Вызывает ExpectedResult.Add(2)
944 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932462"></a>

## FAITest_BTRestartingTheAbortedBranch::FAITest_BTRestartingTheAbortedBranch

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 951 · function

```
FAITest_BTRestartingTheAbortedBranch::FAITest_BTRestartingTheAbortedBranch()
```

AST · строки 951–978

```
953 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
955 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
957 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
958 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
960 Вызывает FBTBuilder::AddTaskToggleFlag(CompNode3, EBTNodeResult::InProgress, TEXT("Bool1"), 2/*NumOfToggles*/)
961 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
962 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1 /*ActivationIndex*/, 2 /*DeactivationIndex*/, 3 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool2") /*CeaseRelevantBoolKeyName*/)
964 Вызывает FBTBuilder::AddTask(CompNode3, 5, EBTNodeResult::Succeeded)
967 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
969 Вызывает ExpectedResult.Add(1)
970 Вызывает ExpectedResult.Add(3)
971 Вызывает ExpectedResult.Add(3)
972 Вызывает ExpectedResult.Add(2)
973 Вызывает ExpectedResult.Add(1)
974 Вызывает ExpectedResult.Add(3)
975 Вызывает ExpectedResult.Add(3)
976 Вызывает ExpectedResult.Add(2)
977 Вызывает ExpectedResult.Add(5)
```

<a id="sym-932463"></a>

## FAITest_BTAbortingTheRestarted::FAITest_BTAbortingTheRestarted

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 984 · function

```
FAITest_BTAbortingTheRestarted::FAITest_BTAbortingTheRestarted()
```

AST · строки 984–1006

```
986 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
988 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
990 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
991 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
993 Вызывает FBTBuilder::AddTaskToggleFlag(CompNode3, EBTNodeResult::InProgress, TEXT("Bool1"), 3/*NumOfToggles*/)
994 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
995 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1 /*ActivationIndex*/, 2 /*DeactivationIndex*/, 3 /*TickIndex*/)
996 Вызывает FBTBuilder::AddTask(CompNode3, 5, EBTNodeResult::Succeeded)
999 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1001 Вызывает ExpectedResult.Add(1)
1002 Вызывает ExpectedResult.Add(3)
1003 Вызывает ExpectedResult.Add(3)
1004 Вызывает ExpectedResult.Add(2)
1005 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932464"></a>

## FAITest_BTRestartingTheReaborted::FAITest_BTRestartingTheReaborted

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1012 · function

```
FAITest_BTRestartingTheReaborted::FAITest_BTRestartingTheReaborted()
```

AST · строки 1012–1039

```
1014 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1016 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1018 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
1019 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
1021 Вызывает FBTBuilder::AddTaskToggleFlag(CompNode3, EBTNodeResult::InProgress, TEXT("Bool1"), 4/*NumOfToggles*/)
1022 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
1023 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1 /*ActivationIndex*/, 2 /*DeactivationIndex*/, 3 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool2") /*CeaseRelevantBoolKeyName*/)
1025 Вызывает FBTBuilder::AddTask(CompNode3, 5, EBTNodeResult::Succeeded)
1028 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1030 Вызывает ExpectedResult.Add(1)
1031 Вызывает ExpectedResult.Add(3)
1032 Вызывает ExpectedResult.Add(3)
1033 Вызывает ExpectedResult.Add(2)
1034 Вызывает ExpectedResult.Add(1)
1035 Вызывает ExpectedResult.Add(3)
1036 Вызывает ExpectedResult.Add(3)
1037 Вызывает ExpectedResult.Add(2)
1038 Вызывает ExpectedResult.Add(5)
```

<a id="sym-932465"></a>

## FAITest_BTRestartingTheAbortedBranchDuringServiceTick::FAITest_BTRestartingTheAbortedBranchDuringServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1045 · function

```
FAITest_BTRestartingTheAbortedBranchDuringServiceTick::FAITest_BTRestartingTheAbortedBranchDuringServiceTick()
```

AST · строки 1045–1079

```
1047 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1049 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1051 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
1052 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
1054 Вызывает FBTBuilder::AddTask(CompNode3, 4, EBTNodeResult::Succeeded)
1055 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
1056 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, -1 /*ActivationIndex*/, -1 /*DeactivationIndex*/, -1 /*TickIndex*/, TEXT("Bool1") /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, NAME_None /*CeaseRelevantBoolKeyName*/, true /*bToggleValues*/)
1058 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, -1 /*ActivationIndex*/, -1 /*DeactivationIndex*/, -1 /*TickIndex*/, TEXT("Bool1") /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, NAME_None /*CeaseRelevantBoolKeyName*/, true /*bToggleValues*/)
1061 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1 /*ActivationIndex*/, 2 /*DeactivationIndex*/, 3 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool2") /*CeaseRelevantBoolKeyName*/)
1063 Вызывает FBTBuilder::AddTask(CompNode3, 5, EBTNodeResult::Succeeded)
1066 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1068 Вызывает ExpectedResult.Add(1)
1069 Вызывает ExpectedResult.Add(3)
1070 Вызывает ExpectedResult.Add(4)
1071 Вызывает ExpectedResult.Add(3)
1072 Вызывает ExpectedResult.Add(2)
1073 Вызывает ExpectedResult.Add(1)
1074 Вызывает ExpectedResult.Add(3)
1075 Вызывает ExpectedResult.Add(4)
1076 Вызывает ExpectedResult.Add(3)
1077 Вызывает ExpectedResult.Add(2)
1078 Вызывает ExpectedResult.Add(5)
```

<a id="sym-932466"></a>

## FAITest_BTRestartTheAbortedBranchDuringServiceCeaseRelevant::FAITest_BTRestartTheAbortedBranchDuringServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1085 · function

```
FAITest_BTRestartTheAbortedBranchDuringServiceCeaseRelevant::FAITest_BTRestartTheAbortedBranchDuringServiceCeaseRelevant()
```

AST · строки 1085–1112

```
1087 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1089 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1091 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
1092 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
1094 Вызывает FBTBuilder::AddTaskToggleFlag(CompNode3, EBTNodeResult::InProgress, TEXT("Bool1"), 1/*NumOfToggles*/)
1095 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
1096 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, -1 /*ActivationIndex*/, -1 /*DeactivationIndex*/, -1 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool1") /*CeaseRelevantBoolKeyName*/, true /*bToggleValues*/)
1099 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1 /*ActivationIndex*/, 2 /*DeactivationIndex*/, 3 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool2") /*CeaseRelevantBoolKeyName*/)
1101 Вызывает FBTBuilder::AddTask(CompNode3, 5, EBTNodeResult::Succeeded)
1104 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1106 Вызывает ExpectedResult.Add(1)
1107 Вызывает ExpectedResult.Add(3)
1108 Вызывает ExpectedResult.Add(3)
1109 Вызывает ExpectedResult.Add(2)
1110 Вызывает ExpectedResult.Add(6)
1111 Вызывает ExpectedResult.Add(5)
```

<a id="sym-932467"></a>

## FAITest_BTRestartTheReabortedBranchDuringServiceCeaseRelevant::FAITest_BTRestartTheReabortedBranchDuringServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1118 · function

```
FAITest_BTRestartTheReabortedBranchDuringServiceCeaseRelevant::FAITest_BTRestartTheReabortedBranchDuringServiceCeaseRelevant()
```

AST · строки 1118–1149

```
1120 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1122 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1124 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
1125 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
1127 Вызывает FBTBuilder::AddTaskToggleFlag(CompNode3, EBTNodeResult::InProgress, TEXT("Bool1"), 1/*NumOfToggles*/)
1128 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
1129 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, -1 /*ActivationIndex*/, -1 /*DeactivationIndex*/, -1 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool1") /*CeaseRelevantBoolKeyName*/, true /*bToggleValues*/)
1131 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, -1 /*ActivationIndex*/, -1 /*DeactivationIndex*/, -1 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool1") /*CeaseRelevantBoolKeyName*/, true /*bToggleValues*/)
1133 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, -1 /*ActivationIndex*/, -1 /*DeactivationIndex*/, -1 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool1") /*CeaseRelevantBoolKeyName*/, true /*bToggleValues*/)
1136 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1 /*ActivationIndex*/, 2 /*DeactivationIndex*/, 3 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool2") /*CeaseRelevantBoolKeyName*/)
1138 Вызывает FBTBuilder::AddTask(CompNode3, 5, EBTNodeResult::Succeeded)
1141 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1143 Вызывает ExpectedResult.Add(1)
1144 Вызывает ExpectedResult.Add(3)
1145 Вызывает ExpectedResult.Add(3)
1146 Вызывает ExpectedResult.Add(2)
1147 Вызывает ExpectedResult.Add(6)
1148 Вызывает ExpectedResult.Add(5)
```

<a id="sym-932468"></a>

## FAITest_BTStartBranchDuringServiceCeaseRelevant::FAITest_BTStartBranchDuringServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1155 · function

```
FAITest_BTStartBranchDuringServiceCeaseRelevant::FAITest_BTStartBranchDuringServiceCeaseRelevant()
```

AST · строки 1155–1179

```
1157 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1159 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1161 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
1162 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
1164 Вызывает FBTBuilder::AddTask(CompNode3, 5, EBTNodeResult::Succeeded)
1165 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool2"))
1167 Вызывает FBTBuilder::AddTaskToggleFlag(CompNode3, EBTNodeResult::InProgress, TEXT("Bool1"), 1/*NumOfToggles*/)
1168 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1 /*ActivationIndex*/, 2 /*DeactivationIndex*/, 3 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool2") /*CeaseRelevantBoolKeyName*/)
1172 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1174 Вызывает ExpectedResult.Add(1)
1175 Вызывает ExpectedResult.Add(3)
1176 Вызывает ExpectedResult.Add(3)
1177 Вызывает ExpectedResult.Add(2)
1178 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932469"></a>

## FAITest_BTStartBranchDuringServiceCeaseRelevant2::FAITest_BTStartBranchDuringServiceCeaseRelevant2

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1185 · function

```
FAITest_BTStartBranchDuringServiceCeaseRelevant2::FAITest_BTStartBranchDuringServiceCeaseRelevant2()
```

AST · строки 1185–1212

```
1187 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1189 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1191 Вызывает FBTBuilder::AddTask(CompNode2, 6/*LogIndex*/, EBTNodeResult::Succeeded, 2/* ExecutionTicks*/)
1192 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool1"))
1194 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
1196 Вызывает FBTBuilder::AddTask(CompNode3, 5/*LogIndex*/, EBTNodeResult::Succeeded)
1197 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool2"))
1199 Вызывает FBTBuilder::AddTaskToggleFlag(CompNode3, EBTNodeResult::InProgress, TEXT("Bool1"), 1/*NumOfToggles*/)
1200 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1 /*ActivationIndex*/, 2 /*DeactivationIndex*/, 3 /*TickIndex*/, NAME_None /*TickBoolKeyName*/, false /*bCallTickOnSearchStart*/, NAME_None /*BecomeRelevantBoolKeyeyName*/, TEXT("Bool2") /*CeaseRelevantBoolKeyName*/)
1204 Вызывает FBTBuilder::AddTask(CompNode, 7/*LogIndex*/, EBTNodeResult::Succeeded)
1207 Вызывает ExpectedResult.Add(1)
1208 Вызывает ExpectedResult.Add(3)
1209 Вызывает ExpectedResult.Add(3)
1210 Вызывает ExpectedResult.Add(2)
1211 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932470"></a>

## FAITest_BTAbortingDuringServiceBecomeRelevant::FAITest_BTAbortingDuringServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1218 · function

```
FAITest_BTAbortingDuringServiceBecomeRelevant::FAITest_BTAbortingDuringServiceBecomeRelevant()
```

AST · строки 1218–1238

```
1220 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1222 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1224 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
1225 Вызывает FBTBuilder::WithServiceLog(CompNode2, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, TEXT("Bool1"))
1227 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1229 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1232 Вызывает ExpectedResult.Add(1)
1233 Вызывает ExpectedResult.Add(3)
1234 Вызывает ExpectedResult.Add(4)
1235 Вызывает ExpectedResult.Add(3)
1236 Вызывает ExpectedResult.Add(2)
1237 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932471"></a>

## FAITest_BTAbortingDuringServiceBecomeRelevantTaskTicking::FAITest_BTAbortingDuringServiceBecomeRelevantTaskTicking

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1244 · function

```
FAITest_BTAbortingDuringServiceBecomeRelevantTaskTicking::FAITest_BTAbortingDuringServiceBecomeRelevantTaskTicking()
```

AST · строки 1244–1265

```
1246 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1248 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1250 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
1251 Вызывает FBTBuilder::WithServiceLog(CompNode2, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, TEXT("Bool1"))
1253 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded, 10/*ExecutionTicks*/, 222/*LogTickIndex*/)
1255 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1258 Вызывает ExpectedResult.Add(1)
1259 Вызывает ExpectedResult.Add(3)
1260 Вызывает ExpectedResult.Add(4)
1261 Вызывает ExpectedResult.Add(222)
1262 Вызывает ExpectedResult.Add(3)
1263 Вызывает ExpectedResult.Add(2)
1264 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932472"></a>

## FAITest_BTAbortingDuringServiceCeaseRelevant::FAITest_BTAbortingDuringServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1271 · function

```
FAITest_BTAbortingDuringServiceCeaseRelevant::FAITest_BTAbortingDuringServiceCeaseRelevant()
```

AST · строки 1271–1295

```
1273 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
1275 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1277 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
1279 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
1280 Вызывает FBTBuilder::WithServiceLog(CompNode3, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, NAME_None, TEXT("Bool1"))
1282 Вызывает FBTBuilder::AddTask(CompNode3, 4, EBTNodeResult::Succeeded)
1284 Вызывает FBTBuilder::AddTask(CompNode2, 6, EBTNodeResult::Succeeded)
1286 Вызывает FBTBuilder::AddTask(CompNode, 7, EBTNodeResult::Succeeded)
1289 Вызывает ExpectedResult.Add(1)
1290 Вызывает ExpectedResult.Add(3)
1291 Вызывает ExpectedResult.Add(4)
1292 Вызывает ExpectedResult.Add(3)
1293 Вызывает ExpectedResult.Add(2)
1294 Вызывает ExpectedResult.Add(7)
```

<a id="sym-932473"></a>

## FAITest_BTAbortingDuringTaskServiceTick::FAITest_BTAbortingDuringTaskServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1301 · function

```
FAITest_BTAbortingDuringTaskServiceTick::FAITest_BTAbortingDuringTaskServiceTick()
```

AST · строки 1301–1319

```
1303 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1305 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded, 10/*ExecutionTicks*/, 222/*LogTickIndex*/)
1306 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
1307 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, TEXT("Bool1"))
1309 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1312 Вызывает ExpectedResult.Add(1)
1313 Вызывает ExpectedResult.Add(3)
1314 Вызывает ExpectedResult.Add(4)
1315 Вызывает ExpectedResult.Add(222)
1316 Вызывает ExpectedResult.Add(3)
1317 Вызывает ExpectedResult.Add(2)
1318 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932474"></a>

## FAITest_BTAbortingDuringTaskServiceBecomeRelevant::FAITest_BTAbortingDuringTaskServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1325 · function

```
FAITest_BTAbortingDuringTaskServiceBecomeRelevant::FAITest_BTAbortingDuringTaskServiceBecomeRelevant()
```

AST · строки 1325–1342

```
1327 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1329 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
1330 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
1331 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, TEXT("Bool1"))
1333 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1336 Вызывает ExpectedResult.Add(1)
1337 Вызывает ExpectedResult.Add(3)
1338 Вызывает ExpectedResult.Add(4)
1339 Вызывает ExpectedResult.Add(3)
1340 Вызывает ExpectedResult.Add(2)
1341 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932475"></a>

## FAITest_BTAbortingDuringTaskServiceBecomeRelevantTaskTicking::FAITest_BTAbortingDuringTaskServiceBecomeRelevantTaskTicking

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1348 · function

```
FAITest_BTAbortingDuringTaskServiceBecomeRelevantTaskTicking::FAITest_BTAbortingDuringTaskServiceBecomeRelevantTaskTicking()
```

AST · строки 1348–1366

```
1350 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1352 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded, 10/*ExecutionTicks*/, 222/*LogTickIndex*/)
1353 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
1354 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, TEXT("Bool1"))
1356 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1359 Вызывает ExpectedResult.Add(1)
1360 Вызывает ExpectedResult.Add(3)
1361 Вызывает ExpectedResult.Add(4)
1362 Вызывает ExpectedResult.Add(222)
1363 Вызывает ExpectedResult.Add(3)
1364 Вызывает ExpectedResult.Add(2)
1365 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932476"></a>

## FAITest_BTAbortingDuringTaskServiceCeaseRelevant::FAITest_BTAbortingDuringTaskServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1372 · function

```
FAITest_BTAbortingDuringTaskServiceCeaseRelevant::FAITest_BTAbortingDuringTaskServiceCeaseRelevant()
```

AST · строки 1372–1393

```
1374 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
1376 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1378 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1379 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
1380 Вызывает FBTBuilder::WithTaskServiceLog(CompNode2, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, NAME_None, TEXT("Bool1"))
1382 Вызывает FBTBuilder::AddTask(CompNode2, 6, EBTNodeResult::Succeeded)
1384 Вызывает FBTBuilder::AddTask(CompNode, 7, EBTNodeResult::Succeeded)
1387 Вызывает ExpectedResult.Add(1)
1388 Вызывает ExpectedResult.Add(3)
1389 Вызывает ExpectedResult.Add(4)
1390 Вызывает ExpectedResult.Add(3)
1391 Вызывает ExpectedResult.Add(2)
1392 Вызывает ExpectedResult.Add(7)
```

<a id="sym-932477"></a>

## FAITest_BTSwitchingHigherPrioDuringServiceTick::FAITest_BTSwitchingHigherPrioDuringServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1399 · function

```
FAITest_BTSwitchingHigherPrioDuringServiceTick::FAITest_BTSwitchingHigherPrioDuringServiceTick()
```

AST · строки 1399–1423

```
1401 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1403 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1405 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
1407 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1409 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode);
1411 Вызывает FBTBuilder::WithServiceLog(CompNode3, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, TEXT("Bool1"))
1413 Вызывает FBTBuilder::AddTask(CompNode3, 6, EBTNodeResult::Succeeded)
1417 Вызывает ExpectedResult.Add(1)
1418 Вызывает ExpectedResult.Add(3)
1419 Вызывает ExpectedResult.Add(6)
1420 Вызывает ExpectedResult.Add(3)
1421 Вызывает ExpectedResult.Add(2)
1422 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932478"></a>

## FAITest_BTRequestExecutionOnLatentAbortFinished::FAITest_BTRequestExecutionOnLatentAbortFinished

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1429 · function

```
FAITest_BTRequestExecutionOnLatentAbortFinished::FAITest_BTRequestExecutionOnLatentAbortFinished()
```

AST · строки 1429–1450

```
1431 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
1433 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 3 1 /* ExecHalfNumTicks */, FName() /* ExecKeyName */, 100 /* ExecLogStart */, 199 /* ExecLogFinish */, 1 /* AbortHalfNumTicks */, FName() /* AbortKeyName */, 200 /* AbortLogStart */, 299 /* AbortLogFinish */)
1437 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(CompNode)
1438 Вызывает FBTBuilder::WithDecoratorDelayedAbort(CompNode, 1, false /* bOnlyOnce */)
1441 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
1442 Вызывает FBTBuilder::AddTask(CompNode, 5, EBTNodeResult::Succeeded)
1445 Вызывает ExpectedResult.Add(100)
1446 Вызывает ExpectedResult.Add(200)
1447 Вызывает ExpectedResult.Add(299)
1448 Вызывает ExpectedResult.Add(4)
1449 Вызывает ExpectedResult.Add(5)
```

<a id="sym-932479"></a>

## FAITest_BTRequestExecutionOnTimerBasedLatentAbortFinished::FAITest_BTRequestExecutionOnTimerBasedLatentAbortFinished

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1456 · function

```
FAITest_BTRequestExecutionOnTimerBasedLatentAbortFinished::FAITest_BTRequestExecutionOnTimerBasedLatentAbortFinished()
```

AST · строки 1456–1497

```
1458 Операция — enum { FirstTaskStartExecute = 1, FirstTaskStartAbort, FirstTaskFinishAbort, FirstTaskFinished, SecondTaskExecute }
1467 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1469 Объявляет — UBTCompositeNode& SelectorNode = FBTBuilder::AddSelector(CompNode);
1471 Объявляет — constexpr float NumTicksBeforeAbortingTask = 3;
1475 Объявляет — constexpr float NumTicksBeforeAbortingSelector = NumTicksBeforeAbortingTask + 10;
1476 Записывает в FBTBuilder::WithDecorator<UBTDecorator_TimeLimit>(CompNode).TimeLimit значение NumTicksBeforeAbortingSelector * FAITestHelpers::TickInterval
1478 Объявляет — UTestBTTask_TimerBasedLatent& Task = FBTBuilder::AddTask<UTestBTTask_TimerBasedLatent>(SelectorNode);
1479 Записывает в Task.LogIndexExecuteStart значение FirstTaskStartExecute
1480 Записывает в Task.LogIndexAbortStart значение FirstTaskStartAbort
1481 Записывает в Task.LogIndexAbortFinish значение FirstTaskFinishAbort
1482 Записывает в Task.NumTicksAborting значение 2
1484 Записывает в Task.NumTicksExecuting значение 2 * NumTicksBeforeAbortingTask
1486 Записывает в FBTBuilder::WithDecorator<UBTDecorator_TimeLimit>(SelectorNode).TimeLimit значение NumTicksBeforeAbortingTask * FAITestHelpers::TickInterval
1489 Вызывает FBTBuilder::AddTask(SelectorNode, SecondTaskExecute, EBTNodeResult::Succeeded)
1493 Вызывает ExpectedResult.Add(FirstTaskStartExecute)
1494 Вызывает ExpectedResult.Add(FirstTaskStartAbort)
1495 Вызывает ExpectedResult.Add(FirstTaskFinishAbort)
1496 Вызывает ExpectedResult.Add(SecondTaskExecute)
```

<a id="sym-932480"></a>

## FAITest_BTSwitchingHigherPrioDuringServiceBecomeRelevant::FAITest_BTSwitchingHigherPrioDuringServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1503 · function

```
FAITest_BTSwitchingHigherPrioDuringServiceBecomeRelevant::FAITest_BTSwitchingHigherPrioDuringServiceBecomeRelevant()
```

AST · строки 1503–1527

```
1505 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1507 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1509 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
1511 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1513 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode);
1515 Вызывает FBTBuilder::WithServiceLog(CompNode3, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, TEXT("Bool1"))
1517 Вызывает FBTBuilder::AddTask(CompNode3, 6, EBTNodeResult::Succeeded)
1521 Вызывает ExpectedResult.Add(1)
1522 Вызывает ExpectedResult.Add(3)
1523 Вызывает ExpectedResult.Add(6)
1524 Вызывает ExpectedResult.Add(3)
1525 Вызывает ExpectedResult.Add(2)
1526 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932481"></a>

## FAITest_BTSwitchingHigherPrioDuringServiceBecomeRelevantWithTickingTask::FAITest_BTSwitchingHigherPrioDuringServiceBecomeRelevantWithTickingTask

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1533 · function

```
FAITest_BTSwitchingHigherPrioDuringServiceBecomeRelevantWithTickingTask::FAITest_BTSwitchingHigherPrioDuringServiceBecomeRelevantWithTickingTask()
```

AST · строки 1533–1558

```
1535 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1537 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1539 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
1541 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1543 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode);
1545 Вызывает FBTBuilder::WithServiceLog(CompNode3, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, TEXT("Bool1"))
1547 Вызывает FBTBuilder::AddTask(CompNode3, 6, EBTNodeResult::Succeeded, 10/*ExecutionTicks*/, 222/*LogTickIndex*/)
1551 Вызывает ExpectedResult.Add(1)
1552 Вызывает ExpectedResult.Add(3)
1553 Вызывает ExpectedResult.Add(6)
1554 Вызывает ExpectedResult.Add(222)
1555 Вызывает ExpectedResult.Add(3)
1556 Вызывает ExpectedResult.Add(2)
1557 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932482"></a>

## FAITest_BTSwitchingHigherPrioDuringServiceCeaseRelevant::FAITest_BTSwitchingHigherPrioDuringServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1564 · function

```
FAITest_BTSwitchingHigherPrioDuringServiceCeaseRelevant::FAITest_BTSwitchingHigherPrioDuringServiceCeaseRelevant()
```

AST · строки 1564–1593

```
1566 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1568 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1570 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
1572 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1574 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode);
1576 Объявляет — UBTCompositeNode& CompNode4 = FBTBuilder::AddSelector(CompNode3);
1578 Вызывает FBTBuilder::WithServiceLog(CompNode4, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, NAME_None, TEXT("Bool1"))
1580 Вызывает FBTBuilder::AddTask(CompNode4, 6, EBTNodeResult::Succeeded)
1582 Вызывает FBTBuilder::AddTask(CompNode3, 7, EBTNodeResult::Succeeded)
1586 Вызывает ExpectedResult.Add(1)
1587 Вызывает ExpectedResult.Add(3)
1588 Вызывает ExpectedResult.Add(6)
1589 Вызывает ExpectedResult.Add(3)
1590 Вызывает ExpectedResult.Add(2)
1591 Вызывает ExpectedResult.Add(7)
1592 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932483"></a>

## FAITest_BTSwitchingHigherPrioDuringTaskServiceTick::FAITest_BTSwitchingHigherPrioDuringTaskServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1599 · function

```
FAITest_BTSwitchingHigherPrioDuringTaskServiceTick::FAITest_BTSwitchingHigherPrioDuringTaskServiceTick()
```

AST · строки 1599–1619

```
1601 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1603 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1605 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
1607 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1609 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1610 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, TEXT("Bool1"))
1613 Вызывает ExpectedResult.Add(1)
1614 Вызывает ExpectedResult.Add(3)
1615 Вызывает ExpectedResult.Add(6)
1616 Вызывает ExpectedResult.Add(3)
1617 Вызывает ExpectedResult.Add(2)
1618 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932484"></a>

## FAITest_BTSwitchingHigherPrioDuringTaskServiceBecomeRelevant::FAITest_BTSwitchingHigherPrioDuringTaskServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1625 · function

```
FAITest_BTSwitchingHigherPrioDuringTaskServiceBecomeRelevant::FAITest_BTSwitchingHigherPrioDuringTaskServiceBecomeRelevant()
```

AST · строки 1625–1645

```
1627 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1629 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1631 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
1633 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1635 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
1636 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, TEXT("Bool1"))
1639 Вызывает ExpectedResult.Add(1)
1640 Вызывает ExpectedResult.Add(3)
1641 Вызывает ExpectedResult.Add(6)
1642 Вызывает ExpectedResult.Add(3)
1643 Вызывает ExpectedResult.Add(2)
1644 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932485"></a>

## FAITest_BTSwitchingHigherPrioDuringTaskServiceBecomeRelevantWithTickingTask::FAITest_BTSwitchingHigherPrioDuringTaskServiceBecomeRelevantWithTickingTask

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1651 · function

```
FAITest_BTSwitchingHigherPrioDuringTaskServiceBecomeRelevantWithTickingTask::FAITest_BTSwitchingHigherPrioDuringTaskServiceBecomeRelevantWithTickingTask()
```

AST · строки 1651–1672

```
1653 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1655 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1657 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
1659 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1661 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded, 10/*ExecutionTicks*/, 222/*LogTickIndex*/)
1662 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, TEXT("Bool1"))
1665 Вызывает ExpectedResult.Add(1)
1666 Вызывает ExpectedResult.Add(3)
1667 Вызывает ExpectedResult.Add(6)
1668 Вызывает ExpectedResult.Add(222)
1669 Вызывает ExpectedResult.Add(3)
1670 Вызывает ExpectedResult.Add(2)
1671 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932486"></a>

## FAITest_BTSwitchingHigherPrioDuringTaskServiceCeaseRelevant::FAITest_BTSwitchingHigherPrioDuringTaskServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1678 · function

```
FAITest_BTSwitchingHigherPrioDuringTaskServiceCeaseRelevant::FAITest_BTSwitchingHigherPrioDuringTaskServiceCeaseRelevant()
```

AST · строки 1678–1703

```
1680 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1682 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1684 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
1686 Вызывает FBTBuilder::AddTask(CompNode2, 4, EBTNodeResult::Succeeded)
1688 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode);
1690 Вызывает FBTBuilder::AddTask(CompNode3, 6, EBTNodeResult::Succeeded)
1691 Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 3/*TickIndex*/, NAME_None, false, NAME_None, TEXT("Bool1"))
1692 Вызывает FBTBuilder::AddTask(CompNode3, 7, EBTNodeResult::Succeeded)
1696 Вызывает ExpectedResult.Add(1)
1697 Вызывает ExpectedResult.Add(3)
1698 Вызывает ExpectedResult.Add(6)
1699 Вызывает ExpectedResult.Add(3)
1700 Вызывает ExpectedResult.Add(2)
1701 Вызывает ExpectedResult.Add(7)
1702 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932487"></a>

## FAITest_BTAbortSelfFail::FAITest_BTAbortSelfFail

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1709 · function

```
FAITest_BTAbortSelfFail::FAITest_BTAbortSelfFail()
```

AST · строки 1709–1729

```
1711 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
1713 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
1715 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1717 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self)
1719 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
1720 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, true, EBTNodeResult::Succeeded)
1721 Вызывает FBTBuilder::AddTask(CompNode2, 2, EBTNodeResult::Succeeded)
1724 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Succeeded)
1727 Вызывает ExpectedResult.Add(0)
1728 Вызывает ExpectedResult.Add(1)
```

<a id="sym-932488"></a>

## FAITest_BTAbortSelfSuccess::FAITest_BTAbortSelfSuccess

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1735 · function

```
FAITest_BTAbortSelfSuccess::FAITest_BTAbortSelfSuccess()
```

AST · строки 1735–1757

```
1737 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
1739 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
1741 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1743 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self)
1744 Вызывает FBTBuilder::WithDecorator<UBTDecorator_ForceSuccess>(CompNode)
1746 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
1747 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, true, EBTNodeResult::Succeeded)
1748 Вызывает FBTBuilder::AddTask(CompNode2, 2, EBTNodeResult::Succeeded)
1751 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Succeeded)
1754 Вызывает ExpectedResult.Add(0)
1755 Вызывает ExpectedResult.Add(1)
1756 Вызывает ExpectedResult.Add(3)
```

<a id="sym-932489"></a>

## FAITest_BTAbortLowerPri::FAITest_BTAbortLowerPri

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1763 · function

```
FAITest_BTAbortLowerPri::FAITest_BTAbortLowerPri()
```

AST · строки 1763–1784

```
1765 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1767 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
1769 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1772 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1774 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
1775 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, true, EBTNodeResult::Succeeded)
1776 Вызывает FBTBuilder::AddTask(CompNode2, 2, EBTNodeResult::Failed)
1779 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Succeeded)
1782 Вызывает ExpectedResult.Add(1)
1783 Вызывает ExpectedResult.Add(0)
```

<a id="sym-932490"></a>

## FAITest_BTAbortMerge1::FAITest_BTAbortMerge1

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1790 · function

```
FAITest_BTAbortMerge1::FAITest_BTAbortMerge1()
```

AST · строки 1790–1813

```
1792 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1794 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
1796 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1797 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(CompNode)
1800 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
1802 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self)
1804 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
1805 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, true, EBTNodeResult::Succeeded)
1808 Вызывает FBTBuilder::AddTask(CompNode, 2, EBTNodeResult::Succeeded)
1811 Вызывает ExpectedResult.Add(1)
1812 Вызывает ExpectedResult.Add(2)
```

<a id="sym-932491"></a>

## FAITest_BTAbortMerge2::FAITest_BTAbortMerge2

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1819 · function

```
FAITest_BTAbortMerge2::FAITest_BTAbortMerge2()
```

AST · строки 1819–1843

```
1821 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1823 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Failed)
1825 Вызывает FBTBuilder::AddTask(CompNode, 1, EBTNodeResult::Succeeded)
1827 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1828 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(CompNode)
1831 Вызывает FBTBuilder::AddTask(CompNode, 2, EBTNodeResult::Succeeded)
1833 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1836 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Failed)
1837 Вызывает FBTBuilder::AddTaskFlagChange(CompNode, true, EBTNodeResult::Failed)
1840 Вызывает ExpectedResult.Add(0)
1841 Вызывает ExpectedResult.Add(3)
1842 Вызывает ExpectedResult.Add(2)
```

<a id="sym-932492"></a>

## FAITest_BTAbortMerge3::FAITest_BTAbortMerge3

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1849 · function

```
FAITest_BTAbortMerge3::FAITest_BTAbortMerge3()
```

AST · строки 1849–1881

```
1851 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1853 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
1855 Вызывает FBTBuilder::AddTask(CompNode2, 0, EBTNodeResult::Succeeded)
1857 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(CompNode2)
1860 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
1862 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1863 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(CompNode2)
1867 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode);
1869 Вызывает FBTBuilder::AddTask(CompNode3, 2, EBTNodeResult::Succeeded)
1871 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1874 Вызывает FBTBuilder::AddTaskFlagChange(CompNode3, true, EBTNodeResult::Failed)
1877 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Failed)
1880 Вызывает ExpectedResult.Add(2)
```

<a id="sym-932493"></a>

## FAITest_BTAbortParallelInternal::FAITest_BTAbortParallelInternal

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1887 · function

```
FAITest_BTAbortParallelInternal::FAITest_BTAbortParallelInternal()
```

AST · строки 1887–1921

```
1889 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
1891 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddParallel(CompNode, EBTParallelMode::WaitForBackground);
1893 Вызывает FBTBuilder::AddTask(CompNode2, 0, EBTNodeResult::Succeeded, 5)
1895 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode2);
1897 Вызывает FBTBuilder::AddTask(CompNode3, 1, EBTNodeResult::Succeeded, 1)
1899 Объявляет — UBTCompositeNode& CompNode4 = FBTBuilder::AddSelector(CompNode3);
1901 Вызывает FBTBuilder::AddTask(CompNode4, 2, EBTNodeResult::Succeeded, 3)
1903 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode4, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1906 Вызывает FBTBuilder::AddTask(CompNode4, 3, EBTNodeResult::Succeeded, 1)
1909 Вызывает FBTBuilder::AddTaskFlagChange(CompNode3, true, EBTNodeResult::Succeeded)
1913 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
1916 Вызывает ExpectedResult.Add(0)
1917 Вызывает ExpectedResult.Add(1)
1918 Вызывает ExpectedResult.Add(3)
1919 Вызывает ExpectedResult.Add(2)
1920 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932494"></a>

## FAITest_BTAbortParallelOut::FAITest_BTAbortParallelOut

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1927 · function

```
FAITest_BTAbortParallelOut::FAITest_BTAbortParallelOut()
```

AST · строки 1927–1954

```
1929 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1931 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
1933 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1936 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddParallel(CompNode, EBTParallelMode::WaitForBackground);
1938 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Failed, 5)
1940 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode2);
1942 Вызывает FBTBuilder::AddTask(CompNode3, 2, EBTNodeResult::Succeeded, 1)
1943 Вызывает FBTBuilder::AddTaskFlagChange(CompNode3, true, EBTNodeResult::Succeeded)
1944 Вызывает FBTBuilder::AddTask(CompNode3, 3, EBTNodeResult::Succeeded, 1)
1948 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
1951 Вызывает ExpectedResult.Add(1)
1952 Вызывает ExpectedResult.Add(2)
1953 Вызывает ExpectedResult.Add(0)
```

<a id="sym-932495"></a>

## FAITest_BTAbortParallelOutAndBack::FAITest_BTAbortParallelOutAndBack

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1960 · function

```
FAITest_BTAbortParallelOutAndBack::FAITest_BTAbortParallelOutAndBack()
```

AST · строки 1960–1989

```
1962 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1964 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
1966 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
1967 Вызывает FBTBuilder::WithDecorator<UTestBTDecorator_CantExecute>(CompNode)
1970 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddParallel(CompNode, EBTParallelMode::WaitForBackground);
1972 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Failed, 5)
1974 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode2);
1976 Вызывает FBTBuilder::AddTask(CompNode3, 2, EBTNodeResult::Succeeded, 2)
1977 Вызывает FBTBuilder::AddTaskFlagChange(CompNode3, true, EBTNodeResult::Succeeded)
1978 Вызывает FBTBuilder::AddTask(CompNode3, 3, EBTNodeResult::Succeeded, 3)
1982 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
1985 Вызывает ExpectedResult.Add(1)
1986 Вызывает ExpectedResult.Add(2)
1987 Вызывает ExpectedResult.Add(3)
1988 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932496"></a>

## FAITest_BTAbortMultipleDelayed::FAITest_BTAbortMultipleDelayed

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 1995 · function

```
FAITest_BTAbortMultipleDelayed::FAITest_BTAbortMultipleDelayed()
```

AST · строки 1995–2015

```
1997 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
1999 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Failed)
2001 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
2003 Вызывает FBTBuilder::WithDecoratorDelayedAbort(CompNode, 2, false)
2005 Вызывает FBTBuilder::AddTaskLogFinish(CompNode2, 1, 11, EBTNodeResult::Succeeded, 4)
2006 Вызывает FBTBuilder::AddTaskLogFinish(CompNode2, 2, 12, EBTNodeResult::Succeeded, 4)
2009 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Failed)
2012 Вызывает ExpectedResult.Add(0)
2013 Вызывает ExpectedResult.Add(1)
2014 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932497"></a>

## FAITest_BTAbortToInactiveParallel::FAITest_BTAbortToInactiveParallel

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2021 · function

```
FAITest_BTAbortToInactiveParallel::FAITest_BTAbortToInactiveParallel()
```

AST · строки 2021–2054

```
2023 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2025 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddParallel(CompNode, EBTParallelMode::WaitForBackground);
2027 Вызывает FBTBuilder::WithDecoratorDelayedAbort(CompNode, 5)
2029 Вызывает FBTBuilder::AddTaskLogFinish(CompNode2, 1, 11, EBTNodeResult::Succeeded, 10)
2031 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(CompNode2);
2033 Вызывает FBTBuilder::AddTask(CompNode3, 2, EBTNodeResult::Succeeded)
2035 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode3, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
2038 Вызывает FBTBuilder::AddTaskLogFinish(CompNode3, 3, 13, EBTNodeResult::Succeeded, 8)
2042 Объявляет — UBTCompositeNode& CompNode4 = FBTBuilder::AddSequence(CompNode);
2044 Вызывает FBTBuilder::AddTask(CompNode4, 4, EBTNodeResult::Succeeded)
2045 Вызывает FBTBuilder::AddTaskFlagChange(CompNode4, true, EBTNodeResult::Succeeded)
2046 Вызывает FBTBuilder::AddTask(CompNode4, 5, EBTNodeResult::Succeeded)
2050 Вызывает ExpectedResult.Add(1)
2051 Вызывает ExpectedResult.Add(3)
2052 Вызывает ExpectedResult.Add(4)
2053 Вызывает ExpectedResult.Add(5)
```

<a id="sym-932498"></a>

## FAITest_BTAbortDuringLatentAbort::FAITest_BTAbortDuringLatentAbort

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2060 · function

```
FAITest_BTAbortDuringLatentAbort::FAITest_BTAbortDuringLatentAbort()
```

AST · строки 2060–2095

```
2062 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2064 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
2066 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
2068 Вызывает FBTBuilder::AddTask(Comp1Node, 1, EBTNodeResult::Succeeded)
2070 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::Set, EBTFlowAbortMode::None, TEXT("Bool3"))
2074 Объявляет — UBTCompositeNode& Comp2Node = FBTBuilder::AddSelector(CompNode);
2076 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
2078 Вызывает FBTBuilder::AddTaskLatentFlags(Comp2Node, EBTNodeResult::Succeeded, 1, TEXT("Bool2"), 2, 3, 1, TEXT("Bool1"), 4, 5)
2082 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp2Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool2"))
2085 Вызывает FBTBuilder::AddTask(Comp2Node, 6, EBTNodeResult::Succeeded)
2088 Вызывает FBTBuilder::AddTask(CompNode, 7, EBTNodeResult::Succeeded)
2091 Вызывает ExpectedResult.Add(2)
2092 Вызывает ExpectedResult.Add(4)
2093 Вызывает ExpectedResult.Add(5)
2094 Вызывает ExpectedResult.Add(7)
```

<a id="sym-932499"></a>

## FAITest_BTAbortDuringLatentAbort2::FAITest_BTAbortDuringLatentAbort2

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2101 · function

```
FAITest_BTAbortDuringLatentAbort2::FAITest_BTAbortDuringLatentAbort2()
```

AST · строки 2101–2128

```
2103 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2105 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
2107 Вызывает FBTBuilder::AddTaskLatentFlags(Comp1Node, EBTNodeResult::Succeeded, 1, TEXT("Bool1"), 0, 1, 1, TEXT("Bool2"), 2, 3)
2111 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
2112 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
2115 Вызывает FBTBuilder::AddTask(Comp1Node, 4, EBTNodeResult::Succeeded)
2117 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool3"))
2121 Вызывает FBTBuilder::AddTask(CompNode, 5, EBTNodeResult::Succeeded)
2124 Вызывает ExpectedResult.Add(0)
2125 Вызывает ExpectedResult.Add(2)
2126 Вызывает ExpectedResult.Add(3)
2127 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932500"></a>

## FAITest_BTAbortDuringLatentAbort3::FAITest_BTAbortDuringLatentAbort3

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2134 · function

```
FAITest_BTAbortDuringLatentAbort3::FAITest_BTAbortDuringLatentAbort3()
```

AST · строки 2134–2157

```
2136 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2138 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
2140 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool1"))
2143 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 4 1, TEXT("Bool1"), 0, 1, 1, TEXT("Bool2"), 2, 3)
2147 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
2150 Вызывает FBTBuilder::AddTask(CompNode, 5, EBTNodeResult::Succeeded)
2153 Вызывает ExpectedResult.Add(0)
2154 Вызывает ExpectedResult.Add(2)
2155 Вызывает ExpectedResult.Add(3)
2156 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932501"></a>

## FAITest_BTAbortDuringLatentAbort4::FAITest_BTAbortDuringLatentAbort4

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2163 · function

```
FAITest_BTAbortDuringLatentAbort4::FAITest_BTAbortDuringLatentAbort4()
```

AST · строки 2163–2198

```
2165 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2167 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
2169 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool2"))
2170 Вызывает FBTBuilder::AddTask(Comp1Node, 8, EBTNodeResult::Succeeded)
2172 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool3"))
2176 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 6 1, TEXT("Bool1"), 0, 1, 1, TEXT("Bool2"), 2, 3)
2180 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
2183 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 8 1, TEXT("Bool3"), 4, 5, 0, NAME_None, 6, 7)
2187 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool4"))
2191 Вызывает ExpectedResult.Add(0)
2192 Вызывает ExpectedResult.Add(2)
2193 Вызывает ExpectedResult.Add(3)
2194 Вызывает ExpectedResult.Add(4)
2195 Вызывает ExpectedResult.Add(6)
2196 Вызывает ExpectedResult.Add(7)
2197 Вызывает ExpectedResult.Add(8)
```

<a id="sym-932502"></a>

## FAITest_BTResumingDuringLatentAbort::FAITest_BTResumingDuringLatentAbort

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2204 · function

```
FAITest_BTResumingDuringLatentAbort::FAITest_BTResumingDuringLatentAbort()
```

AST · строки 2204–2241

```
2206 Операция — enum { LatentTaskStart = 0, LatentTaskFinish, LatentTaskAbortStart, LatentTaskAbortFinish, Task1Log, Task2Log, }
2217 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2219 Вызывает FBTBuilder::AddTask(CompNode, Task1Log, EBTNodeResult::Succeeded)
2221 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool1"))
2224 Вызывает FBTBuilder::AddTask(CompNode, Task2Log, EBTNodeResult::Succeeded)
2226 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::None, TEXT("Bool2"))
2229 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 5 /*ExecuteHalfTicks*/2, TEXT("Bool1"), LatentTaskStart, LatentTaskFinish, /*AbortHalfTicks*/3, TEXT("Bool1"), LatentTaskAbortStart, LatentTaskAbortFinish, EBTTestChangeFlagBehavior::Toggle)
2233 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, /*ActivationIndex*/-1, /*DeactivationIndex*/-1, /*TickIndex*/-1, /*TickBoolKeyName*/TEXT("Bool2"))
2237 Вызывает ExpectedResult.Add(LatentTaskStart/*0*/)
2238 Вызывает ExpectedResult.Add(LatentTaskAbortStart/*2*/)
2239 Вызывает ExpectedResult.Add(LatentTaskAbortFinish/*3*/)
2240 Вызывает ExpectedResult.Add(Task2Log/*5*/)
```

<a id="sym-932503"></a>

## FAITest_BTAbortDuringInstantAbort::FAITest_BTAbortDuringInstantAbort

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2247 · function

```
FAITest_BTAbortDuringInstantAbort::FAITest_BTAbortDuringInstantAbort()
```

AST · строки 2247–2282

```
2249 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2251 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
2253 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
2255 Вызывает FBTBuilder::AddTask(Comp1Node, 1, EBTNodeResult::Succeeded)
2257 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::Set, EBTFlowAbortMode::None, TEXT("Bool3"))
2261 Объявляет — UBTCompositeNode& Comp2Node = FBTBuilder::AddSelector(CompNode);
2263 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
2265 Вызывает FBTBuilder::AddTaskLatentFlags(Comp2Node, EBTNodeResult::Succeeded, 1, TEXT("Bool2"), 2, 3, 0, TEXT("Bool1"), 4, 5)
2269 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp2Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool2"))
2272 Вызывает FBTBuilder::AddTask(Comp2Node, 6, EBTNodeResult::Succeeded)
2275 Вызывает FBTBuilder::AddTask(CompNode, 7, EBTNodeResult::Succeeded)
2278 Вызывает ExpectedResult.Add(2)
2279 Вызывает ExpectedResult.Add(4)
2280 Вызывает ExpectedResult.Add(5)
2281 Вызывает ExpectedResult.Add(7)
```

<a id="sym-932504"></a>

## FAITest_BTAbortDuringInstantAbort2::FAITest_BTAbortDuringInstantAbort2

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2288 · function

```
FAITest_BTAbortDuringInstantAbort2::FAITest_BTAbortDuringInstantAbort2()
```

AST · строки 2288–2315

```
2290 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2292 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
2294 Вызывает FBTBuilder::AddTaskLatentFlags(Comp1Node, EBTNodeResult::Succeeded, 1, TEXT("Bool1"), 0, 1, 0, TEXT("Bool2"), 2, 3)
2298 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
2299 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
2302 Вызывает FBTBuilder::AddTask(Comp1Node, 4, EBTNodeResult::Succeeded)
2304 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool3"))
2308 Вызывает FBTBuilder::AddTask(CompNode, 5, EBTNodeResult::Succeeded)
2311 Вызывает ExpectedResult.Add(0)
2312 Вызывает ExpectedResult.Add(2)
2313 Вызывает ExpectedResult.Add(3)
2314 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932505"></a>

## FAITest_BTAbortDuringInstantAbort3::FAITest_BTAbortDuringInstantAbort3

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2321 · function

```
FAITest_BTAbortDuringInstantAbort3::FAITest_BTAbortDuringInstantAbort3()
```

AST · строки 2321–2344

```
2323 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2325 Вызывает FBTBuilder::AddTask(CompNode, 4, EBTNodeResult::Succeeded)
2327 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool1"))
2330 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 4 1, TEXT("Bool1"), 0, 1, 0, TEXT("Bool2"), 2, 3)
2334 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool2"))
2337 Вызывает FBTBuilder::AddTask(CompNode, 5, EBTNodeResult::Succeeded)
2340 Вызывает ExpectedResult.Add(0)
2341 Вызывает ExpectedResult.Add(2)
2342 Вызывает ExpectedResult.Add(3)
2343 Вызывает ExpectedResult.Add(4)
```

<a id="sym-932506"></a>

## FAITest_BTAbortDuringInstantAbort4::FAITest_BTAbortDuringInstantAbort4

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2350 · function

```
FAITest_BTAbortDuringInstantAbort4::FAITest_BTAbortDuringInstantAbort4()
```

AST · строки 2350–2385

```
2352 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2354 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
2356 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool2"))
2357 Вызывает FBTBuilder::AddTask(Comp1Node, 8, EBTNodeResult::Succeeded)
2359 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool3"))
2363 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 6 1, TEXT("Bool1"), 0, 1, 0, TEXT("Bool2"), 2, 3)
2367 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
2370 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 8 1, TEXT("Bool3"), 4, 5, 0, NAME_None, 6, 7)
2374 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool4"))
2378 Вызывает ExpectedResult.Add(0)
2379 Вызывает ExpectedResult.Add(2)
2380 Вызывает ExpectedResult.Add(3)
2381 Вызывает ExpectedResult.Add(4)
2382 Вызывает ExpectedResult.Add(6)
2383 Вызывает ExpectedResult.Add(7)
2384 Вызывает ExpectedResult.Add(8)
```

<a id="sym-932507"></a>

## FAITest_BTAbortOnValueChangePass::FAITest_BTAbortOnValueChangePass

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2391 · function

```
FAITest_BTAbortOnValueChangePass::FAITest_BTAbortOnValueChangePass()
```

AST · строки 2391–2413

```
2393 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2395 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Failed)
2397 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
2399 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EArithmeticKeyOperation::NotEqual, 10, EBTFlowAbortMode::Self, EBTBlackboardRestart::ValueChange, TEXT("Int"))
2401 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
2402 Вызывает FBTBuilder::AddTaskValueChange(CompNode2, 1, EBTNodeResult::Succeeded, TEXT("Int"))
2403 Вызывает FBTBuilder::AddTask(CompNode2, 2, EBTNodeResult::Succeeded)
2406 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Failed)
2409 Вызывает ExpectedResult.Add(0)
2410 Вызывает ExpectedResult.Add(1)
2411 Вызывает ExpectedResult.Add(1)
2412 Вызывает ExpectedResult.Add(2)
```

<a id="sym-932508"></a>

## FAITest_BTAbortOnValueChangeFail::FAITest_BTAbortOnValueChangeFail

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2419 · function

```
FAITest_BTAbortOnValueChangeFail::FAITest_BTAbortOnValueChangeFail()
```

AST · строки 2419–2440

```
2421 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2423 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Failed)
2425 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
2427 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EArithmeticKeyOperation::NotEqual, 10, EBTFlowAbortMode::Self, EBTBlackboardRestart::ValueChange, TEXT("Int"))
2429 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
2430 Вызывает FBTBuilder::AddTaskValueChange(CompNode2, 10, EBTNodeResult::Succeeded, TEXT("Int"))
2431 Вызывает FBTBuilder::AddTask(CompNode2, 2, EBTNodeResult::Succeeded)
2434 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Failed)
2437 Вызывает ExpectedResult.Add(0)
2438 Вызывает ExpectedResult.Add(1)
2439 Вызывает ExpectedResult.Add(3)
```

<a id="sym-932509"></a>

## FAITest_BTAbortOnValueChangeFailOther::FAITest_BTAbortOnValueChangeFailOther

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2446 · function

```
FAITest_BTAbortOnValueChangeFailOther::FAITest_BTAbortOnValueChangeFailOther()
```

AST · строки 2446–2469

```
2448 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2450 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Failed)
2452 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
2454 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EArithmeticKeyOperation::NotEqual, 10, EBTFlowAbortMode::Self, EBTBlackboardRestart::ValueChange, TEXT("Int"))
2455 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::None, TEXT("Bool1"))
2457 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Succeeded)
2458 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, true, EBTNodeResult::Succeeded, TEXT("Bool1"))
2459 Вызывает FBTBuilder::AddTaskValueChange(CompNode2, 1, EBTNodeResult::Succeeded, TEXT("Int"))
2460 Вызывает FBTBuilder::AddTask(CompNode2, 2, EBTNodeResult::Succeeded)
2463 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Failed)
2466 Вызывает ExpectedResult.Add(0)
2467 Вызывает ExpectedResult.Add(1)
2468 Вызывает ExpectedResult.Add(3)
```

<a id="sym-932510"></a>

## FAITest_BTLowPriObserverInLoop::FAITest_BTLowPriObserverInLoop

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2475 · function

```
FAITest_BTLowPriObserverInLoop::FAITest_BTLowPriObserverInLoop()
```

AST · строки 2475–2509

```
2477 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2479 Вызывает FBTBuilder::AddTask(CompNode, 1, EBTNodeResult::Failed)
2481 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
2483 Вызывает FBTBuilder::WithDecoratorLoop(CompNode)
2485 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode2, EBTNodeResult::Succeeded, 1, TEXT("Bool2"), 2, 3)
2487 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EBasicKeyOperation::Set, EBTFlowAbortMode::None, TEXT("Bool1"))
2490 Объявляет — UBTCompositeNode& CompNode4 = FBTBuilder::AddSequence(CompNode2);
2492 Вызывает FBTBuilder::AddTask(CompNode4, 4, EBTNodeResult::Succeeded)
2493 Вызывает FBTBuilder::AddTaskFlagChange(CompNode4, true, EBTNodeResult::Failed, TEXT("Bool1"))
2496 Вызывает FBTBuilder::AddTask(CompNode2, 5, EBTNodeResult::Succeeded)
2498 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool2"))
2502 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
2505 Вызывает ExpectedResult.Add(1)
2506 Вызывает ExpectedResult.Add(4)
2507 Вызывает ExpectedResult.Add(2)
2508 Вызывает ExpectedResult.Add(3)
```

<a id="sym-932511"></a>

## FAITest_BTLoopUntilSuccess::FAITest_BTLoopUntilSuccess

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2515 · function

```
FAITest_BTLoopUntilSuccess::FAITest_BTLoopUntilSuccess()
```

AST · строки 2515–2544

```
2517 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2520 Вызывает FBTBuilder::AddTaskFlagChange(CompNode, false, EBTNodeResult::Failed)
2522 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
2525 Вызывает FBTBuilder::WithDecoratorLoopUntil(CompNode, EBTNodeResult::Succeeded)
2528 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Failed)
2531 Вызывает FBTBuilder::AddTask(CompNode2, 2, EBTNodeResult::Succeeded)
2533 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EBasicKeyOperation::Set, EBTFlowAbortMode::None, TEXT("Bool1"))
2537 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, true, EBTNodeResult::Failed)
2541 Вызывает ExpectedResult.Add(1)
2542 Вызывает ExpectedResult.Add(1)
2543 Вызывает ExpectedResult.Add(2)
```

<a id="sym-932512"></a>

## FAITest_BTSubtreeSimple::FAITest_BTSubtreeSimple

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2550 · function

```
FAITest_BTSubtreeSimple::FAITest_BTSubtreeSimple()
```

AST · строки 2550–2598

```
2552 Объявляет — UBehaviorTree* ChildAsset1 = &FBTBuilder::CreateBehaviorTree(*BTAsset);
2553 Если (ChildAsset1)
2555   Вызывает AddAutoDestroyObject(*ChildAsset1)
2556   Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*ChildAsset1);
2558   Вызывает FBTBuilder::AddTask(CompNode, 10, EBTNodeResult::Succeeded)
2559   Вызывает FBTBuilder::AddTask(CompNode, 11, EBTNodeResult::Succeeded)
2563 Объявляет — UBehaviorTree* ChildAsset2 = &FBTBuilder::CreateBehaviorTree(*BTAsset);
2564 Если (ChildAsset2)
2566   Вызывает AddAutoDestroyObject(*ChildAsset2)
2567   Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*ChildAsset2);
2569   Вызывает FBTBuilder::AddTask(CompNode, 20, EBTNodeResult::Failed)
2570   Вызывает FBTBuilder::AddTask(CompNode, 21, EBTNodeResult::Succeeded)
2574 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2576 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
2578 Вызывает FBTBuilder::AddTask(CompNode2, 0, EBTNodeResult::Failed)
2579 Вызывает FBTBuilder::AddTaskSubtree(CompNode2, ChildAsset2)
2580 Вызывает FBTBuilder::AddTask(CompNode2, 1, EBTNodeResult::Failed)
2583 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode);
2585 Вызывает FBTBuilder::AddTask(CompNode3, 2, EBTNodeResult::Succeeded)
2586 Вызывает FBTBuilder::AddTaskSubtree(CompNode3, ChildAsset1)
2587 Вызывает FBTBuilder::AddTask(CompNode3, 3, EBTNodeResult::Succeeded)
2591 Вызывает ExpectedResult.Add(0)
2592 Вызывает ExpectedResult.Add(20)
2593 Вызывает ExpectedResult.Add(1)
2594 Вызывает ExpectedResult.Add(2)
2595 Вызывает ExpectedResult.Add(10)
2596 Вызывает ExpectedResult.Add(11)
2597 Вызывает ExpectedResult.Add(3)
```

<a id="sym-932513"></a>

## FAITest_BTSubtreeRequestInDeactivatedBranch::FAITest_BTSubtreeRequestInDeactivatedBranch

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2604 · function

```
FAITest_BTSubtreeRequestInDeactivatedBranch::FAITest_BTSubtreeRequestInDeactivatedBranch()
```

AST · строки 2604–2633

```
2606 Объявляет — UBehaviorTree* ChildAsset1 = &FBTBuilder::CreateBehaviorTree(*BTAsset);
2607 Если (ChildAsset1)
2609   Вызывает AddAutoDestroyObject(*ChildAsset1)
2610   Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*ChildAsset1);
2612   Вызывает FBTBuilder::AddTask(CompNode, 10, EBTNodeResult::Succeeded)
2614   Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool2"))
2616   Вызывает FBTBuilder::AddTaskFlagChange(CompNode, true, EBTNodeResult::InProgress, TEXT("Bool1"), TEXT("Bool2"), true)
2620 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2622 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
2624 Вызывает FBTBuilder::AddTask(CompNode2, 0, EBTNodeResult::Succeeded)
2626 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode2, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
2628 Вызывает FBTBuilder::AddTaskSubtree(CompNode2, ChildAsset1)
2632 Вызывает ExpectedResult.Add(0)
```

<a id="sym-932514"></a>

## FAITest_BTSubtreeAbortOut::FAITest_BTSubtreeAbortOut

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2639 · function

```
FAITest_BTSubtreeAbortOut::FAITest_BTSubtreeAbortOut()
```

AST · строки 2639–2665

```
2641 Объявляет — UBehaviorTree* ChildAsset = &FBTBuilder::CreateBehaviorTree(*BTAsset);
2642 Если (ChildAsset)
2644   Вызывает AddAutoDestroyObject(*ChildAsset)
2645   Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*ChildAsset);
2647   Вызывает FBTBuilder::AddTask(CompNode, 10, EBTNodeResult::Succeeded)
2648   Вызывает FBTBuilder::AddTaskFlagChange(CompNode, true, EBTNodeResult::Succeeded)
2649   Вызывает FBTBuilder::AddTask(CompNode, 11, EBTNodeResult::Succeeded)
2653 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2655 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
2657 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority)
2660 Вызывает FBTBuilder::AddTaskSubtree(CompNode, ChildAsset)
2663 Вызывает ExpectedResult.Add(10)
2664 Вызывает ExpectedResult.Add(0)
```

<a id="sym-932515"></a>

## FAITest_BTSubtreeAbortOutToLowerPrio::FAITest_BTSubtreeAbortOutToLowerPrio

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2672 · function

```
FAITest_BTSubtreeAbortOutToLowerPrio::FAITest_BTSubtreeAbortOutToLowerPrio()
```

AST · строки 2672–2722

```
2674 Объявляет — UBehaviorTree* ChildAsset = &FBTBuilder::CreateBehaviorTree(*BTAsset);
2675 Если (ChildAsset)
2677   Вызывает AddAutoDestroyObject(*ChildAsset)
2678   Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*ChildAsset);
2680   Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
2682   Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool2"), 3/*LogIndexBecomeRelevant*/, 4/*LogIndexCeaseRelevant*/)
2683   Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, true, EBTNodeResult::Succeeded, TEXT("Bool3"))
2686   Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSequence(CompNode);
2688   Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool3"), 5/*LogIndexBecomeRelevant*/, 6/*LogIndexCeaseRelevant*/)
2689   Вызывает FBTBuilder::AddTask(CompNode3, 12, EBTNodeResult::Succeeded, 10/*ExecutionTicks*/)
2690   Вызывает FBTBuilder::WithTaskServiceLog(CompNode3, 13/*ActivationIndex*/, 14/*DeactivationIndex*/, 15/*TickIndex*/, TEXT("Bool1"))
2695 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2697 Вызывает FBTBuilder::AddTaskFlagChange(CompNode, true, EBTNodeResult::Failed, TEXT("Bool3"))
2698 Вызывает FBTBuilder::AddTaskSubtree(CompNode, ChildAsset)
2700 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"), 1/*LogIndexBecomeRelevant*/, 2/*LogIndexCeaseRelevant*/)
2703 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
2705 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, false, EBTNodeResult::Succeeded, TEXT("Bool3"))
2706 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, true, EBTNodeResult::Succeeded, TEXT("Bool2"))
2707 Вызывает FBTBuilder::AddTaskFlagChange(CompNode2, false, EBTNodeResult::Succeeded, TEXT("Bool1"))
2711 Вызывает ExpectedResult.Add(1)
2712 Вызывает ExpectedResult.Add(3)
2713 Вызывает ExpectedResult.Add(13)
2714 Вызывает ExpectedResult.Add(15)
2715 Вызывает ExpectedResult.Add(12)
2716 Вызывает ExpectedResult.Add(15)
2717 Вызывает ExpectedResult.Add(14)
2718 Вызывает ExpectedResult.Add(4)
2719 Вызывает ExpectedResult.Add(3)
2720 Вызывает ExpectedResult.Add(4)
2721 Вызывает ExpectedResult.Add(2)
```

<a id="sym-932516"></a>

## FAITest_BTSubtreeAbortOutToLowerPrio2::FAITest_BTSubtreeAbortOutToLowerPrio2

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2729 · function

```
FAITest_BTSubtreeAbortOutToLowerPrio2::FAITest_BTSubtreeAbortOutToLowerPrio2()
```

AST · строки 2729–2773

```
2731 Операция — enum { SubtreeTaskExecute = 1, SubtreeTaskTick, BBDecoratorBecomeRelevant, BBDecoratorCeaseRelevant, MainTaskExecute, MainTaskTick }
2742 Объявляет — UBehaviorTree* ChildAsset = &FBTBuilder::CreateBehaviorTree(*BTAsset);
2743 Если (ChildAsset)
2745   Вызывает AddAutoDestroyObject(*ChildAsset)
2746   Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*ChildAsset);
2749   Вызывает FBTBuilder::AddTask(CompNode, SubtreeTaskExecute, EBTNodeResult::Failed, 1, SubtreeTaskTick)
2753 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2756 Вызывает FBTBuilder::AddTaskSubtree(CompNode, ChildAsset)
2759 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"), BBDecoratorBecomeRelevant, BBDecoratorCeaseRelevant)
2762 Вызывает FBTBuilder::AddTask(CompNode, MainTaskExecute, EBTNodeResult::Succeeded, 1, MainTaskTick)
2765 Вызывает ExpectedResult.Add(SubtreeTaskExecute/*1*/)
2766 Вызывает ExpectedResult.Add(SubtreeTaskTick/*2*/)
2767 Вызывает ExpectedResult.Add(SubtreeTaskTick/*2*/)
2768 Вызывает ExpectedResult.Add(BBDecoratorBecomeRelevant/*3*/)
2769 Вызывает ExpectedResult.Add(MainTaskExecute/*5*/)
2770 Вызывает ExpectedResult.Add(MainTaskTick/*6*/)
2771 Вызывает ExpectedResult.Add(MainTaskTick/*6*/)
2772 Вызывает ExpectedResult.Add(BBDecoratorCeaseRelevant/*4*/)
```

<a id="sym-932517"></a>

## FAITest_BTServiceInstantTask::FAITest_BTServiceInstantTask

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2779 · function

```
FAITest_BTServiceInstantTask::FAITest_BTServiceInstantTask()
```

AST · строки 2779–2797

```
2781 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
2783 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
2785 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 4/*TickIndex*/)
2788 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Succeeded)
2791 Вызывает ExpectedResult.Add(1)
2792 Вызывает ExpectedResult.Add(4)
2793 Вызывает ExpectedResult.Add(0)
2794 Вызывает ExpectedResult.Add(4)
2795 Вызывает ExpectedResult.Add(2)
2796 Вызывает ExpectedResult.Add(3)
```

<a id="sym-932518"></a>

## FAITest_BTServiceLatentTask::FAITest_BTServiceLatentTask

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2803 · function

```
FAITest_BTServiceLatentTask::FAITest_BTServiceLatentTask()
```

AST · строки 2803–2823

```
2805 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSequence(*BTAsset);
2807 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded, 2)
2809 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 1/*ActivationIndex*/, 2/*DeactivationIndex*/, 4/*TickIndex*/)
2812 Вызывает FBTBuilder::AddTask(CompNode, 3, EBTNodeResult::Succeeded)
2815 Вызывает ExpectedResult.Add(1)
2816 Вызывает ExpectedResult.Add(4)
2817 Вызывает ExpectedResult.Add(0)
2818 Вызывает ExpectedResult.Add(4)
2819 Вызывает ExpectedResult.Add(4)
2820 Вызывает ExpectedResult.Add(4)
2821 Вызывает ExpectedResult.Add(2)
2822 Вызывает ExpectedResult.Add(3)
```

<a id="sym-932519"></a>

## FAITest_BTServiceAbortingTask::FAITest_BTServiceAbortingTask

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2829 · function

```
FAITest_BTServiceAbortingTask::FAITest_BTServiceAbortingTask()
```

AST · строки 2829–2855

```
2831 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2833 Вызывает FBTBuilder::AddTask(CompNode, 0, EBTNodeResult::Succeeded)
2835 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::LowerPriority, TEXT("Bool1"))
2838 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, 1, TEXT("Bool1"), 1, 2, 0, NAME_None, 3, 4)
2840 Вызывает FBTBuilder::WithTaskServiceLog(CompNode, 5/*ActivationIndex*/, 6/*DeactivationIndex*/, 8/*TickIndex*/)
2843 Вызывает FBTBuilder::AddTask(CompNode, 7, EBTNodeResult::Succeeded)
2846 Вызывает ExpectedResult.Add(5)
2847 Вызывает ExpectedResult.Add(8)
2848 Вызывает ExpectedResult.Add(1)
2849 Вызывает ExpectedResult.Add(8)
2850 Вызывает ExpectedResult.Add(8)
2851 Вызывает ExpectedResult.Add(3)
2852 Вызывает ExpectedResult.Add(4)
2853 Вызывает ExpectedResult.Add(6)
2854 Вызывает ExpectedResult.Add(0)
```

<a id="sym-932520"></a>

## FAITest_BTPostponeDuringSearch::FAITest_BTPostponeDuringSearch

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2861 · function

```
FAITest_BTPostponeDuringSearch::FAITest_BTPostponeDuringSearch()
```

AST · строки 2861–2891

```
2863 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2865 Вызывает FBTBuilder::AddTask(CompNode, 6, EBTNodeResult::Succeeded)
2867 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool2"))
2870 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 4 1, TEXT("Bool1"), 0, 1, 0, NAME_None, 2, 3)
2874 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
2877 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
2879 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool3"))
2880 Вызывает FBTBuilder::WithServiceLog(Comp1Node, INDEX_NONE, INDEX_NONE, 4, TEXT("Bool2"), true)
2881 Вызывает FBTBuilder::AddTask(Comp1Node, 5, EBTNodeResult::Succeeded)
2884 Вызывает FBTBuilder::AddTask(CompNode, 7, EBTNodeResult::Succeeded)
2887 Вызывает ExpectedResult.Add(0)
2888 Вызывает ExpectedResult.Add(4)
2889 Вызывает ExpectedResult.Add(1)
2890 Вызывает ExpectedResult.Add(6)
```

<a id="sym-932521"></a>

## FAITest_BTPostponeDuringSearch2::FAITest_BTPostponeDuringSearch2

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2897 · function

```
FAITest_BTPostponeDuringSearch2::FAITest_BTPostponeDuringSearch2()
```

AST · строки 2897–2935

```
2899 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(*BTAsset);
2901 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
2903 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool2"))
2904 Вызывает FBTBuilder::AddTask(Comp1Node, 9, EBTNodeResult::Succeeded)
2906 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::Set, EBTFlowAbortMode::Both, TEXT("Bool3"))
2910 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 6 1, TEXT("Bool1"), 0, 1, 0, NAME_None, 2, 3)
2914 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Self, TEXT("Bool1"))
2917 Объявляет — UBTCompositeNode& Comp2Node = FBTBuilder::AddSelector(CompNode);
2919 Вызывает FBTBuilder::WithServiceLog(Comp2Node, INDEX_NONE, INDEX_NONE, 4, TEXT("Bool2"), true)
2920 Вызывает FBTBuilder::AddTaskLatentFlags(CompNode, EBTNodeResult::Succeeded, // 9 1, TEXT("Bool3"), 5, 6, 0, NAME_None, 7, 8)
2927 Вызывает ExpectedResult.Add(0)
2928 Вызывает ExpectedResult.Add(4)
2929 Вызывает ExpectedResult.Add(1)
2930 Вызывает ExpectedResult.Add(4)
2931 Вызывает ExpectedResult.Add(5)
2932 Вызывает ExpectedResult.Add(7)
2933 Вызывает ExpectedResult.Add(8)
2934 Вызывает ExpectedResult.Add(9)
```

<a id="sym-932522"></a>

## FAITest_BTTestTickAuxNodesDeactivateNodes::FAITest_BTTestTickAuxNodesDeactivateNodes

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 2975 · function

```
FAITest_BTTestTickAuxNodesDeactivateNodes::FAITest_BTTestTickAuxNodesDeactivateNodes()
```

AST · строки 2975–3015

```
2977 Операция — enum { MainTaskExecute = 1, StartAbortMainTask, SecondaryTask, IncorrectTaskExecute, }
2985 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
2986 Вызывает FBTBuilder::WithServiceLog(/*ParentNode*/ RootNode, /*ActivationIndex*/ INDEX_NONE, /*DeactivationIndex*/ INDEX_NONE, /*TickIndex*/ INDEX_NONE, /*TickBoolKeyName*/ TEXT("Bool1"), /*bCallTickOnSearchStart*/ false, /*BecomeRelevantBoolKeyName*/ NAME_None, /*BecomeRelevantBoolKeyName*/ NAME_None, /*bToggleValue*/ false, /*TicksDelaySetKeyNameTick*/ 4)
2987 Вызывает FBTBuilder::WithServiceLog(/*ParentNode*/ RootNode, /*ActivationIndex*/ INDEX_NONE, /*DeactivationIndex*/ INDEX_NONE, /*TickIndex*/ INDEX_NONE, /*TickBoolKeyName*/ TEXT("Bool3"), /*bCallTickOnSearchStart*/ false, /*BecomeRelevantBoolKeyName*/ NAME_None, /*BecomeRelevantBoolKeyName*/ NAME_None, /*bToggleValue*/ false, /*TicksDelaySetKeyNameTick*/ 2)
2990 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
2991 Вызывает FBTBuilder::WithDecoratorBlackboard(/*ParentNode*/ RootNode, /*Condition*/ EBasicKeyOperation::NotSet, /*Observer*/ EBTFlowAbortMode::LowerPriority, /*BoolKeyName*/ TEXT("Bool1"))
2993 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSelector(CompNode);
2994 Вызывает FBTBuilder::WithDecoratorBlackboard(/*ParentNode*/ RootNode, /*Condition*/ EBasicKeyOperation::Set, /*Observer*/ EBTFlowAbortMode::LowerPriority, /*BoolKeyName*/ TEXT("Bool2"))
2996 Вызывает FBTBuilder::AddTaskLogFinish(/*ParentNode*/ CompNode2, /*LogIndex*/ IncorrectTaskExecute, /*FinishIndex*/ INDEX_NONE, EBTNodeResult::Succeeded, /*ExecutionTick*/ 0)
3002 Объявляет — UBTCompositeNode& CompNode3 = FBTBuilder::AddSelector(RootNode);
3003 Вызывает FBTBuilder::WithDecoratorBlackboard(/*ParentNode*/ RootNode, /*Condition*/ EBasicKeyOperation::Set, /*Observer*/ EBTFlowAbortMode::LowerPriority, /*BoolKeyName*/ TEXT("Bool3"))
3005 Вызывает FBTBuilder::AddTaskLogFinish(/*ParentNode*/ CompNode3, /*LogIndex*/ SecondaryTask, /*FinishIndex*/ INDEX_NONE, EBTNodeResult::Succeeded, /*ExecutionTick*/ 4)
3009 Вызывает FBTBuilder::AddTaskLatentFlags(RootNode, EBTNodeResult::Succeeded, 3, FName(), MainTaskExecute, INDEX_NONE, 3, NAME_None, 2, INDEX_NONE)
3012 Вызывает ExpectedResult.Add(MainTaskExecute)
3013 Вызывает ExpectedResult.Add(StartAbortMainTask)
3014 Вызывает ExpectedResult.Add(SecondaryTask)
```

<a id="sym-932523"></a>

## FAITest_BTTestAbortNestedSimpleParallel::FAITest_BTTestAbortNestedSimpleParallel

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3021 · function

```
FAITest_BTTestAbortNestedSimpleParallel::FAITest_BTTestAbortNestedSimpleParallel()
```

AST · строки 3021–3068

```
3023 Операция — enum { ChildFirstTaskExecute = 1, ChildSecondTaskExecute, ChildThirdTaskExecute }
3030 Объявляет — UBehaviorTree* ChildBTAsset = &FBTBuilder::CreateBehaviorTree();
3031 Вызывает AddAutoDestroyObject(*ChildBTAsset)
3035 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSequence(*ChildBTAsset);
3037 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddParallel(RootNode, EBTParallelMode::AbortBackground);
3039 Вызывает FBTBuilder::AddTaskLogFinish(/*ParentNode*/ CompNode, /*LogIndex*/ ChildFirstTaskExecute, /*FinishIndex*/ INDEX_NONE, EBTNodeResult::Succeeded, /*ExecutionTick*/ 500)
3040 Вызывает FBTBuilder::WithDecorator<UBTDecorator_Cooldown>(CompNode)
3042 Объявляет — UBTCompositeNode& CompNode2 = FBTBuilder::AddSequence(CompNode);
3044 Вызывает FBTBuilder::AddTaskLogFinish(/*ParentNode*/ CompNode2, /*LogIndex*/ ChildSecondTaskExecute, /*FinishIndex*/ INDEX_NONE, EBTNodeResult::Succeeded, /*ExecutionTick*/ 5)
3045 Вызывает FBTBuilder::WithDecorator<UBTDecorator_Cooldown>(CompNode2)
3047 Вызывает FBTBuilder::AddTaskLogFinish(/*ParentNode*/ CompNode2, /*LogIndex*/ ChildThirdTaskExecute, /*FinishIndex*/ INDEX_NONE, EBTNodeResult::Succeeded, /*ExecutionTick*/ 5)
3055 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSequence(*BTAsset);
3057 Объявляет — constexpr float NumTicks = 4.f;
3058 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3059 Записывает в FBTBuilder::WithDecorator<UBTDecorator_TimeLimit>(RootNode).TimeLimit значение NumTicks * FAITestHelpers::TickInterval
3061 Вызывает FBTBuilder::AddTask<UTestBTTask_RunBehavior>(CompNode).SetSubtreeAsset(ChildBTAsset)
3066 Вызывает ExpectedResult.Add(ChildFirstTaskExecute)
3067 Вызывает ExpectedResult.Add(ChildSecondTaskExecute)
```

<a id="sym-932524"></a>

## FAITest_BTStopDuringTaskExecute::FAITest_BTStopDuringTaskExecute

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3077 · function

```
FAITest_BTStopDuringTaskExecute::FAITest_BTStopDuringTaskExecute()
```

AST · строки 3077–3104

```
3079 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, UninitTaskExecute, }
3087 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3088 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3091 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3093 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3096 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskExecute, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringExecute, EBTTestStopAction::StopTree)
3100 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3101 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3102 Вызывает ExpectedResult.Add(UninitTaskExecute/*4*/)
3103 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932525"></a>

## FAITest_BTStopDuringTaskTick::FAITest_BTStopDuringTaskTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3110 · function

```
FAITest_BTStopDuringTaskTick::FAITest_BTStopDuringTaskTick()
```

AST · строки 3110–3137

```
3112 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, UninitTaskTick, }
3120 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3121 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3124 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3126 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3129 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskTick, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringTick, EBTTestStopAction::StopTree)
3133 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3134 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3135 Вызывает ExpectedResult.Add(UninitTaskTick/*4*/)
3136 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932526"></a>

## FAITest_BTStopDuringTaskAbort::FAITest_BTStopDuringTaskAbort

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3143 · function

```
FAITest_BTStopDuringTaskAbort::FAITest_BTStopDuringTaskAbort()
```

AST · строки 3143–3186

```
3145 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskAborting, TaskExecute, }
3157 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3158 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3161 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3163 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3166 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3169 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskAborting, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringAbort, EBTTestStopAction::StopTree)
3170 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3173 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3177 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3178 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3179 Вызывает ExpectedResult.Add(ServiceTick/*5*/)
3180 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3181 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3182 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3183 Вызывает ExpectedResult.Add(UninitTaskAborting/*7*/)
3184 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3185 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932527"></a>

## FAITest_BTStopDuringTaskFinished::FAITest_BTStopDuringTaskFinished

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3192 · function

```
FAITest_BTStopDuringTaskFinished::FAITest_BTStopDuringTaskFinished()
```

AST · строки 3192–3235

```
3194 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskFinished, TaskExecute, }
3206 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3207 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3210 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3212 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3215 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3218 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskFinished, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringFinish, EBTTestStopAction::StopTree)
3219 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3222 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3226 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3227 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3228 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3229 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3230 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3231 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3232 Вызывает ExpectedResult.Add(UninitTaskFinished/*7*/)
3233 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3234 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932528"></a>

## FAITest_BTStopDuringServiceTick::FAITest_BTStopDuringServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3241 · function

```
FAITest_BTStopDuringServiceTick::FAITest_BTStopDuringServiceTick()
```

AST · строки 3241–3286

```
3243 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceTick, TaskExecute, Task2Execute, }
3256 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3257 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3260 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3262 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3265 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3267 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceTick, EBTTestServiceStopTiming::DuringTick, EBTTestStopAction::StopTree)
3270 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3271 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3274 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
3278 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3279 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3280 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3281 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3282 Вызывает ExpectedResult.Add(UninitServiceTick/*7*/)
3283 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3284 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3285 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932529"></a>

## FAITest_BTStopDuringServiceBecomeRelevant::FAITest_BTStopDuringServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3292 · function

```
FAITest_BTStopDuringServiceBecomeRelevant::FAITest_BTStopDuringServiceBecomeRelevant()
```

AST · строки 3292–3337

```
3294 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceBecomeRelevant, TaskExecute, Task2Execute, }
3307 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3308 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3311 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3313 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3316 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3318 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceBecomeRelevant, EBTTestServiceStopTiming::DuringBecomeRelevant, EBTTestStopAction::StopTree)
3321 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3322 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3325 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
3329 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3330 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3331 Вызывает ExpectedResult.Add(UninitServiceBecomeRelevant/*7*/)
3332 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3333 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3334 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3335 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3336 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932530"></a>

## FAITest_BTStopDuringServiceCeaseRelevant::FAITest_BTStopDuringServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3343 · function

```
FAITest_BTStopDuringServiceCeaseRelevant::FAITest_BTStopDuringServiceCeaseRelevant()
```

AST · строки 3343–3390

```
3345 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceCeaseRelevant, TaskExecute, Task2Execute, }
3358 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3359 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3362 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3364 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3367 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3369 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceCeaseRelevant, EBTTestServiceStopTiming::DuringCeaseRelevant, EBTTestStopAction::StopTree)
3372 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3373 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3376 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
3379 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3380 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3381 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3382 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3383 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3384 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3385 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3386 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
3387 Вызывает ExpectedResult.Add(UninitServiceCeaseRelevant/*7*/)
3388 Вызывает ExpectedResult.Add(Task2Execute/*9*/)
3389 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932531"></a>

## FAITest_BTStopDuringTaskServiceTick::FAITest_BTStopDuringTaskServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3396 · function

```
FAITest_BTStopDuringTaskServiceTick::FAITest_BTStopDuringTaskServiceTick()
```

AST · строки 3396–3436

```
3398 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceTick, TaskExecute, Task2Execute, }
3411 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3412 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3414 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3416 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3418 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3420 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3421 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3422 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceTick, EBTTestServiceStopTiming::DuringTick, EBTTestStopAction::StopTree)
3424 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
3428 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3429 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3430 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3431 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3432 Вызывает ExpectedResult.Add(UninitTaskServiceTick/*7*/)
3433 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3434 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3435 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932532"></a>

## FAITest_BTStopDuringTaskServiceBecomeRelevant::FAITest_BTStopDuringTaskServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3442 · function

```
FAITest_BTStopDuringTaskServiceBecomeRelevant::FAITest_BTStopDuringTaskServiceBecomeRelevant()
```

AST · строки 3442–3482

```
3444 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceBecomeRelevant, TaskExecute, Task2Execute, }
3457 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3458 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3460 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3462 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3464 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3466 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3467 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3468 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceBecomeRelevant, EBTTestServiceStopTiming::DuringBecomeRelevant, EBTTestStopAction::StopTree)
3470 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
3474 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3475 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3476 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3477 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3478 Вызывает ExpectedResult.Add(UninitTaskServiceBecomeRelevant/*7*/)
3479 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3480 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3481 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932533"></a>

## FAITest_BTStopDuringTaskServiceCeaseRelevant::FAITest_BTStopDuringTaskServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3488 · function

```
FAITest_BTStopDuringTaskServiceCeaseRelevant::FAITest_BTStopDuringTaskServiceCeaseRelevant()
```

AST · строки 3488–3531

```
3490 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceCeaseRelevant, TaskExecute, Task2Execute, }
3503 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3504 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3506 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3508 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3510 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3512 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3513 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3514 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceCeaseRelevant, EBTTestServiceStopTiming::DuringCeaseRelevant, EBTTestStopAction::StopTree)
3516 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
3520 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3521 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3522 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3523 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3524 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3525 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3526 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3527 Вызывает ExpectedResult.Add(UninitTaskServiceCeaseRelevant/*7*/)
3528 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
3529 Вызывает ExpectedResult.Add(Task2Execute/*9*/)
3530 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932534"></a>

## FAITest_BTUninitializeDuringTaskExecute::FAITest_BTUninitializeDuringTaskExecute

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3540 · function

```
FAITest_BTUninitializeDuringTaskExecute::FAITest_BTUninitializeDuringTaskExecute()
```

AST · строки 3540–3567

```
3542 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, UninitTaskExecute, }
3550 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3551 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3554 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3556 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3559 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskExecute, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringExecute, EBTTestStopAction::UnInitialize)
3563 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3564 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3565 Вызывает ExpectedResult.Add(UninitTaskExecute/*4*/)
3566 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932535"></a>

## FAITest_BTUninitializeDuringTaskTick::FAITest_BTUninitializeDuringTaskTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3573 · function

```
FAITest_BTUninitializeDuringTaskTick::FAITest_BTUninitializeDuringTaskTick()
```

AST · строки 3573–3600

```
3575 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, UninitTaskTick, }
3583 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3584 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3587 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3589 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3592 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskTick, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringTick, EBTTestStopAction::UnInitialize)
3596 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3597 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3598 Вызывает ExpectedResult.Add(UninitTaskTick/*4*/)
3599 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932536"></a>

## FAITest_BTUninitializeDuringTaskAbort::FAITest_BTUninitializeDuringTaskAbort

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3606 · function

```
FAITest_BTUninitializeDuringTaskAbort::FAITest_BTUninitializeDuringTaskAbort()
```

AST · строки 3606–3649

```
3608 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskAborting, TaskExecute, }
3620 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3621 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3624 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3626 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3629 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3632 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskAborting, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringAbort, EBTTestStopAction::UnInitialize)
3633 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3636 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3640 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3641 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3642 Вызывает ExpectedResult.Add(ServiceTick/*5*/)
3643 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3644 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3645 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3646 Вызывает ExpectedResult.Add(UninitTaskAborting/*7*/)
3647 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3648 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932537"></a>

## FAITest_BTUninitializeDuringTaskFinished::FAITest_BTUninitializeDuringTaskFinished

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3655 · function

```
FAITest_BTUninitializeDuringTaskFinished::FAITest_BTUninitializeDuringTaskFinished()
```

AST · строки 3655–3698

```
3657 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskFinished, TaskExecute, }
3669 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3670 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3673 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3675 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3678 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3681 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskFinished, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringFinish, EBTTestStopAction::UnInitialize)
3682 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3685 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3689 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3690 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3691 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3692 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3693 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3694 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3695 Вызывает ExpectedResult.Add(UninitTaskFinished/*7*/)
3696 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3697 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932538"></a>

## FAITest_BTUninitializeDuringServiceTick::FAITest_BTUninitializeDuringServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3704 · function

```
FAITest_BTUninitializeDuringServiceTick::FAITest_BTUninitializeDuringServiceTick()
```

AST · строки 3704–3749

```
3706 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceTick, TaskExecute, Task2Execute, }
3719 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3720 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3723 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3725 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3728 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3730 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceTick, EBTTestServiceStopTiming::DuringTick, EBTTestStopAction::UnInitialize)
3733 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3734 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3737 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
3741 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3742 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3743 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3744 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3745 Вызывает ExpectedResult.Add(UninitServiceTick/*7*/)
3746 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3747 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3748 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932539"></a>

## FAITest_BTUninitializeDuringServiceBecomeRelevant::FAITest_BTUninitializeDuringServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3755 · function

```
FAITest_BTUninitializeDuringServiceBecomeRelevant::FAITest_BTUninitializeDuringServiceBecomeRelevant()
```

AST · строки 3755–3800

```
3757 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceBecomeRelevant, TaskExecute, Task2Execute, }
3770 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3771 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3774 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3776 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3779 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3781 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceBecomeRelevant, EBTTestServiceStopTiming::DuringBecomeRelevant, EBTTestStopAction::UnInitialize)
3784 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3785 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3788 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
3792 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3793 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3794 Вызывает ExpectedResult.Add(UninitServiceBecomeRelevant/*7*/)
3795 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3796 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3797 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3798 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3799 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932540"></a>

## FAITest_BTUninitializeDuringServiceCeaseRelevant::FAITest_BTUninitializeDuringServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3806 · function

```
FAITest_BTUninitializeDuringServiceCeaseRelevant::FAITest_BTUninitializeDuringServiceCeaseRelevant()
```

AST · строки 3806–3853

```
3808 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceCeaseRelevant, TaskExecute, Task2Execute, }
3821 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3822 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3825 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3827 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3830 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3832 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceCeaseRelevant, EBTTestServiceStopTiming::DuringCeaseRelevant, EBTTestStopAction::UnInitialize)
3835 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3836 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3839 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
3842 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3843 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3844 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3845 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3846 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3847 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3848 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3849 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
3850 Вызывает ExpectedResult.Add(UninitServiceCeaseRelevant/*7*/)
3851 Вызывает ExpectedResult.Add(Task2Execute/*9*/)
3852 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932541"></a>

## FAITest_BTUninitializeDuringTaskServiceTick::FAITest_BTUninitializeDuringTaskServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3859 · function

```
FAITest_BTUninitializeDuringTaskServiceTick::FAITest_BTUninitializeDuringTaskServiceTick()
```

AST · строки 3859–3899

```
3861 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceTick, TaskExecute, Task2Execute, }
3874 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3875 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3877 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3879 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3881 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3883 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3884 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3885 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceTick, EBTTestServiceStopTiming::DuringTick, EBTTestStopAction::UnInitialize)
3887 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
3891 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3892 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3893 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3894 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3895 Вызывает ExpectedResult.Add(UninitTaskServiceTick/*7*/)
3896 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3897 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3898 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932542"></a>

## FAITest_BTUninitializeDuringTaskServiceBecomeRelevant::FAITest_BTUninitializeDuringTaskServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3905 · function

```
FAITest_BTUninitializeDuringTaskServiceBecomeRelevant::FAITest_BTUninitializeDuringTaskServiceBecomeRelevant()
```

AST · строки 3905–3945

```
3907 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceBecomeRelevant, TaskExecute, Task2Execute, }
3920 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3921 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3923 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3925 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3927 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3929 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3930 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3931 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceBecomeRelevant, EBTTestServiceStopTiming::DuringBecomeRelevant, EBTTestStopAction::UnInitialize)
3933 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
3937 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3938 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3939 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3940 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3941 Вызывает ExpectedResult.Add(UninitTaskServiceBecomeRelevant/*7*/)
3942 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3943 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
3944 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932543"></a>

## FAITest_BTUninitializeDuringTaskServiceCeaseRelevant::FAITest_BTUninitializeDuringTaskServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 3950 · function

```
FAITest_BTUninitializeDuringTaskServiceCeaseRelevant::FAITest_BTUninitializeDuringTaskServiceCeaseRelevant()
```

AST файла · строки 3950–3993

```
3952 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceCeaseRelevant, TaskExecute, Task2Execute, }
3965 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
3966 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
3968 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
3970 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
3972 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
3974 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
3975 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
3976 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceCeaseRelevant, EBTTestServiceStopTiming::DuringCeaseRelevant, EBTTestStopAction::UnInitialize)
3978 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
3982 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
3983 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
3984 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3985 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3986 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
3987 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
3988 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
3989 Вызывает ExpectedResult.Add(UninitTaskServiceCeaseRelevant/*7*/)
3990 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
3991 Вызывает ExpectedResult.Add(Task2Execute/*9*/)
3992 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932544"></a>

## FAITest_BTCleanupDuringTaskExecute::FAITest_BTCleanupDuringTaskExecute

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4002 · function

```
FAITest_BTCleanupDuringTaskExecute::FAITest_BTCleanupDuringTaskExecute()
```

AST · строки 4002–4029

```
4004 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, UninitTaskExecute, }
4012 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4013 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4016 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4018 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4021 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskExecute, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringExecute, EBTTestStopAction::Cleanup)
4025 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4026 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4027 Вызывает ExpectedResult.Add(UninitTaskExecute/*4*/)
4028 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932545"></a>

## FAITest_BTCleanupDuringTaskTick::FAITest_BTCleanupDuringTaskTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4035 · function

```
FAITest_BTCleanupDuringTaskTick::FAITest_BTCleanupDuringTaskTick()
```

AST · строки 4035–4062

```
4037 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, UninitTaskTick, }
4045 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4046 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4049 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4051 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4054 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskTick, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringTick, EBTTestStopAction::Cleanup)
4058 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4059 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4060 Вызывает ExpectedResult.Add(UninitTaskTick/*4*/)
4061 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932546"></a>

## FAITest_BTCleanupDuringTaskAbort::FAITest_BTCleanupDuringTaskAbort

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4068 · function

```
FAITest_BTCleanupDuringTaskAbort::FAITest_BTCleanupDuringTaskAbort()
```

AST · строки 4068–4111

```
4070 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskAborting, TaskExecute, }
4082 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4083 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4086 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4088 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4091 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
4094 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskAborting, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringAbort, EBTTestStopAction::Cleanup)
4095 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4098 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
4102 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4103 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
4104 Вызывает ExpectedResult.Add(ServiceTick/*5*/)
4105 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4106 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4107 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4108 Вызывает ExpectedResult.Add(UninitTaskAborting/*7*/)
4109 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
4110 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932547"></a>

## FAITest_BTCleanupDuringTaskFinished::FAITest_BTCleanupDuringTaskFinished

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4117 · function

```
FAITest_BTCleanupDuringTaskFinished::FAITest_BTCleanupDuringTaskFinished()
```

AST · строки 4117–4160

```
4119 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskFinished, TaskExecute, }
4131 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4132 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4135 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4137 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4140 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
4143 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, UninitTaskFinished, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringFinish, EBTTestStopAction::Cleanup)
4144 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4147 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
4151 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4152 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
4153 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4154 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4155 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4156 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4157 Вызывает ExpectedResult.Add(UninitTaskFinished/*7*/)
4158 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
4159 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932548"></a>

## FAITest_BTCleanupDuringServiceTick::FAITest_BTCleanupDuringServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4166 · function

```
FAITest_BTCleanupDuringServiceTick::FAITest_BTCleanupDuringServiceTick()
```

AST · строки 4166–4211

```
4168 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceTick, TaskExecute, Task2Execute, }
4181 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4182 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4185 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4187 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4190 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
4192 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceTick, EBTTestServiceStopTiming::DuringTick, EBTTestStopAction::Cleanup)
4195 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
4196 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4199 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
4203 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4204 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
4205 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4206 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4207 Вызывает ExpectedResult.Add(UninitServiceTick/*7*/)
4208 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
4209 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
4210 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932549"></a>

## FAITest_BTCleanupDuringServiceBecomeRelevant::FAITest_BTCleanupDuringServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4217 · function

```
FAITest_BTCleanupDuringServiceBecomeRelevant::FAITest_BTCleanupDuringServiceBecomeRelevant()
```

AST · строки 4217–4262

```
4219 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceBecomeRelevant, TaskExecute, Task2Execute, }
4232 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4233 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4236 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4238 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4241 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
4243 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceBecomeRelevant, EBTTestServiceStopTiming::DuringBecomeRelevant, EBTTestStopAction::Cleanup)
4246 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
4247 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4250 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
4254 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4255 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
4256 Вызывает ExpectedResult.Add(UninitServiceBecomeRelevant/*7*/)
4257 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4258 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4259 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
4260 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
4261 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932550"></a>

## FAITest_BTCleanupDuringServiceCeaseRelevant::FAITest_BTCleanupDuringServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4268 · function

```
FAITest_BTCleanupDuringServiceCeaseRelevant::FAITest_BTCleanupDuringServiceCeaseRelevant()
```

AST · строки 4268–4315

```
4270 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitServiceCeaseRelevant, TaskExecute, Task2Execute, }
4283 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4284 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4287 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4289 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4292 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
4294 Вызывает FBTBuilder::WithServiceBTStopAction(Comp1Node, UninitServiceCeaseRelevant, EBTTestServiceStopTiming::DuringCeaseRelevant, EBTTestStopAction::Cleanup)
4297 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
4298 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4301 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
4304 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4305 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
4306 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4307 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4308 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
4309 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4310 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4311 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
4312 Вызывает ExpectedResult.Add(UninitServiceCeaseRelevant/*7*/)
4313 Вызывает ExpectedResult.Add(Task2Execute/*9*/)
4314 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932551"></a>

## FAITest_BTCleanupDuringTaskServiceTick::FAITest_BTCleanupDuringTaskServiceTick

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4321 · function

```
FAITest_BTCleanupDuringTaskServiceTick::FAITest_BTCleanupDuringTaskServiceTick()
```

AST · строки 4321–4361

```
4323 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceTick, TaskExecute, Task2Execute, }
4336 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4337 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4339 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4341 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4343 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
4345 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
4346 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4347 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceTick, EBTTestServiceStopTiming::DuringTick, EBTTestStopAction::Cleanup)
4349 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
4353 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4354 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
4355 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4356 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4357 Вызывает ExpectedResult.Add(UninitTaskServiceTick/*7*/)
4358 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
4359 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
4360 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932552"></a>

## FAITest_BTCleanupDuringTaskServiceBecomeRelevant::FAITest_BTCleanupDuringTaskServiceBecomeRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4367 · function

```
FAITest_BTCleanupDuringTaskServiceBecomeRelevant::FAITest_BTCleanupDuringTaskServiceBecomeRelevant()
```

AST · строки 4367–4407

```
4369 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceBecomeRelevant, TaskExecute, Task2Execute, }
4382 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4383 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4385 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4387 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4389 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
4391 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
4392 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4393 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceBecomeRelevant, EBTTestServiceStopTiming::DuringBecomeRelevant, EBTTestStopAction::Cleanup)
4395 Вызывает FBTBuilder::AddTask(Comp1Node, Task2Execute, EBTNodeResult::Succeeded)
4399 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4400 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
4401 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4402 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4403 Вызывает ExpectedResult.Add(UninitTaskServiceBecomeRelevant/*7*/)
4404 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
4405 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
4406 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
```

<a id="sym-932553"></a>

## FAITest_BTCleanupDuringTaskServiceCeaseRelevant::FAITest_BTCleanupDuringTaskServiceCeaseRelevant

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4413 · function

```
FAITest_BTCleanupDuringTaskServiceCeaseRelevant::FAITest_BTCleanupDuringTaskServiceCeaseRelevant()
```

AST · строки 4413–4456

```
4415 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, SubServiceActivate, SubServiceDeactivate, SubServiceTick, UninitTaskServiceCeaseRelevant, TaskExecute, Task2Execute, }
4428 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4429 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4431 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4433 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4435 Вызывает FBTBuilder::WithServiceLog(Comp1Node, SubServiceActivate, SubServiceDeactivate, SubServiceTick, TEXT("Bool1"))
4437 Вызывает FBTBuilder::AddTask(Comp1Node, TaskExecute, EBTNodeResult::Succeeded)
4438 Вызывает FBTBuilder::WithDecoratorBlackboard(Comp1Node, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4439 Вызывает FBTBuilder::WithTaskServiceBTStopAction(Comp1Node, UninitTaskServiceCeaseRelevant, EBTTestServiceStopTiming::DuringCeaseRelevant, EBTTestStopAction::Cleanup)
4441 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
4445 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4446 Вызывает ExpectedResult.Add(SubServiceActivate/*4*/)
4447 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4448 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4449 Вызывает ExpectedResult.Add(TaskExecute/*8*/)
4450 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4451 Вызывает ExpectedResult.Add(SubServiceTick/*6*/)
4452 Вызывает ExpectedResult.Add(UninitTaskServiceCeaseRelevant/*7*/)
4453 Вызывает ExpectedResult.Add(SubServiceDeactivate/*5*/)
4454 Вызывает ExpectedResult.Add(Task2Execute/*9*/)
4455 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932554"></a>

## FAITest_BTDefaultRestartDuringTaskExecute::FAITest_BTDefaultRestartDuringTaskExecute

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4465 · function

```
FAITest_BTDefaultRestartDuringTaskExecute::FAITest_BTDefaultRestartDuringTaskExecute()
```

AST · строки 4465–4507

```
4467 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, RestartTaskTaskExecute, ServiceActivate2, ServiceDeactivate2, ServiceTick2, Task2Execute }
4479 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4480 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4483 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4485 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4486 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4488 Вызывает FBTBuilder::WithServiceLog(Comp1Node, ServiceActivate2, ServiceDeactivate2, ServiceTick2, /*TickBoolKeyName*/NAME_None, /*bCallOnTickSearch*/false, /*BecomeRelevantBoolKeyName*/TEXT("Bool1"))
4491 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, RestartTaskTaskExecute, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringExecute, EBTTestStopAction::Restart_ForceReevaluateRootNode)
4493 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
4496 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4497 Вызывает ExpectedResult.Add(ServiceActivate2/*5*/)
4498 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4499 Вызывает ExpectedResult.Add(ServiceTick2/*7*/)
4500 Вызывает ExpectedResult.Add(RestartTaskTaskExecute/*4*/)
4501 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4502 Вызывает ExpectedResult.Add(ServiceTick2/*7*/)
4503 Вызывает ExpectedResult.Add(ServiceDeactivate2/*6*/)
4504 Вызывает ExpectedResult.Add(Task2Execute/*8*/)
4505 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4506 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932555"></a>

## FAITest_BTCompleteRestartDuringTaskExecute::FAITest_BTCompleteRestartDuringTaskExecute

Source/Developer/AITestSuite/Private/Tests/BTTest.cpp, строка 4513 · function

```
FAITest_BTCompleteRestartDuringTaskExecute::FAITest_BTCompleteRestartDuringTaskExecute()
```

AST · строки 4513–4556

```
4515 Операция — enum { ServiceActivate = 1, ServiceDeactivate, ServiceTick, RestartTaskTaskExecute, ServiceActivate2, ServiceDeactivate2, ServiceTick2, Task2Execute }
4527 Объявляет — UBTCompositeNode& RootNode = FBTBuilder::AddSelector(*BTAsset);
4528 Объявляет — UBTCompositeNode& CompNode = FBTBuilder::AddSelector(RootNode);
4531 Вызывает FBTBuilder::WithServiceLog(CompNode, ServiceActivate, ServiceDeactivate, ServiceTick)
4533 Объявляет — UBTCompositeNode& Comp1Node = FBTBuilder::AddSelector(CompNode);
4534 Вызывает FBTBuilder::WithDecoratorBlackboard(CompNode, EBasicKeyOperation::NotSet, EBTFlowAbortMode::Both, TEXT("Bool1"))
4536 Вызывает FBTBuilder::WithServiceLog(Comp1Node, ServiceActivate2, ServiceDeactivate2, ServiceTick2, /*TickBoolKeyName*/NAME_None, /*bCallOnTickSearch*/false, /*BecomeRelevantBoolKeyName*/TEXT("Bool1"))
4539 Вызывает FBTBuilder::AddTaskBTStopAction(Comp1Node, RestartTaskTaskExecute, EBTNodeResult::Succeeded, EBTTestTaskStopTiming::DuringExecute, EBTTestStopAction::Restart_Complete)
4541 Вызывает FBTBuilder::AddTask(CompNode, Task2Execute, EBTNodeResult::Succeeded)
4544 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4545 Вызывает ExpectedResult.Add(ServiceActivate2/*5*/)
4546 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4547 Вызывает ExpectedResult.Add(ServiceTick2/*7*/)
4548 Вызывает ExpectedResult.Add(RestartTaskTaskExecute/*4*/)
4549 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
4550 Вызывает ExpectedResult.Add(ServiceDeactivate2/*6*/)
4551 Вызывает ExpectedResult.Add(ServiceActivate/*1*/)
4552 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4553 Вызывает ExpectedResult.Add(Task2Execute/*8*/)
4554 Вызывает ExpectedResult.Add(ServiceTick/*3*/)
4555 Вызывает ExpectedResult.Add(ServiceDeactivate/*2*/)
```

<a id="sym-932556"></a>

## FAITest_GameplayTask_ComponentState::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 28 · function

```
bool FAITest_GameplayTask_ComponentState::InstantTest()
```

AST · строки 28–32

```
30 Вызывает AITEST_FALSE("UGameplayTasksComponent\'s default behavior is not to tick initially", Component->GetShouldTick())
31 Возвращает true
```

<a id="sym-932557"></a>

## FAITest_GameplayTask_ExternalCancelWithTick::SetUp

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 43 · function

```
bool FAITest_GameplayTask_ExternalCancelWithTick::SetUp()
```

AST · строки 43–63

```
45 Вызывает FAITest_GameplayTasksTest::SetUp()
47 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Activate)
48 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Tick)
49 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::ExternalCancel)
50 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Ended)
52 Объявляет — UWorld& World = GetWorld();
53 Записывает в Task значение UMockTask_Log::CreateTask(*Component, Logger)
54 Вызывает Task->EnableTick()
56 Вызывает AITEST_TRUE("Task should be \'uninitialized\' before Activate is called on it", Task->GetState() == EGameplayTaskState::AwaitingActivation)
58 Вызывает Task->ReadyForActivation()
59 Вызывает AITEST_TRUE("Task should be \'Active\' after basic call to ReadyForActivation", Task->GetState() == EGameplayTaskState::Active)
60 Вызывает AITEST_TRUE("Component should want to tick in this scenario", Component->GetShouldTick())
62 Возвращает true
```

<a id="sym-932558"></a>

## FAITest_GameplayTask_ExternalCancelWithTick::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 65 · function

```
bool FAITest_GameplayTask_ExternalCancelWithTick::InstantTest()
```

AST · строки 65–70

```
67 Вызывает TickComponent()
68 Вызывает Task->ExternalCancel()
69 Возвращает true
```

<a id="sym-932559"></a>

## FAITest_GameplayTask_SelfEnd::SetUp

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 82 · function

```
bool FAITest_GameplayTask_SelfEnd::SetUp()
```

AST · строки 82–94

```
84 Вызывает FAITest_GameplayTasksTest::SetUp()
86 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Activate)
87 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Ended)
89 Объявляет — UWorld& World = GetWorld();
90 Записывает в Task значение UMockTask_Log::CreateTask(*Component, Logger)
91 Вызывает Task->EnableTick()
92 Вызывает Task->ReadyForActivation()
93 Возвращает true
```

<a id="sym-932560"></a>

## FAITest_GameplayTask_SelfEnd::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 96 · function

```
bool FAITest_GameplayTask_SelfEnd::InstantTest()
```

AST · строки 96–100

```
98 Вызывает Task->EndTask()
99 Возвращает true
```

<a id="sym-932561"></a>

## FAITest_GameplayTask_SimulatanousTick::SetUp

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 111 · function

```
bool FAITest_GameplayTask_SimulatanousTick::SetUp()
```

AST · строки 111–136

```
113 Вызывает FAITest_GameplayTasksTest::SetUp()
115 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Activate)
116 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Activate)
117 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Activate)
118 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Tick)
119 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Tick)
120 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Tick)
121 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::ExternalCancel)
122 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Ended)
123 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::ExternalCancel)
124 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Ended)
125 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::ExternalCancel)
126 Вызывает Logger.ExpectedValues.Add(ETestTaskMessage::Ended)
128 Цикл — for (int32 Index = 0; Index < sizeof(Tasks) / sizeof(UMockTask_Log*); ++Index)
130   Записывает в Tasks[Index] значение UMockTask_Log::CreateTask(*Component, Logger)
131   Вызывает Tasks[Index]->EnableTick()
132   Вызывает Tasks[Index]->ReadyForActivation()
134 Вызывает AITEST_TRUE("Component should want to tick in this scenario", Component->GetShouldTick())
135 Возвращает true
```

<a id="sym-932562"></a>

## FAITest_GameplayTask_SimulatanousTick::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 138 · function

```
bool FAITest_GameplayTask_SimulatanousTick::InstantTest()
```

AST · строки 138–147

```
140 Вызывает TickComponent()
141 Цикл — for (int32 Index = 0; Index < sizeof(Tasks) / sizeof(UMockTask_Log*); ++Index)
143   Вызывает Tasks[Index]->ExternalCancel()
145 Вызывает AITEST_FALSE("Component should want to tick in this scenario", Component->GetShouldTick())
146 Возвращает true
```

<a id="sym-932563"></a>

## FAITest_GameplayTask_ResourceSet::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 156 · function

```
bool FAITest_GameplayTask_ResourceSet::InstantTest()
```

AST · строки 156–181

```
158 Объявляет — FGameplayResourceSet ResourcesSet;
159 Вызывает AITEST_TRUE("New FGameplayResourceSet should be empty initialy", ResourcesSet.IsEmpty())
160 Вызывает ResourcesSet.AddID(ResourceLogic)
161 Вызывает AITEST_FALSE("Added one ID, ResourcesSet should not be perceived as empty now", ResourcesSet.IsEmpty())
162 Вызывает ResourcesSet.RemoveID(ResourceAnimation)
163 Вызывает AITEST_FALSE("Removed ID not previously added, ResourcesSet should not be perceived as empty now", ResourcesSet.IsEmpty())
164 Вызывает ResourcesSet.RemoveID(ResourceLogic)
165 Вызывает AITEST_TRUE("Removed ID previously added, ResourcesSet should be empty now", ResourcesSet.IsEmpty())
167 Вызывает AITEST_FALSE("Single ID checking, not present ID", MoveAndAnimResourceSet.HasAnyID(LogicResourceSet))
168 Вызывает AITEST_TRUE("Single ID checking", MoveAndAnimResourceSet.HasAnyID(MovementResourceSet))
169 Вызывает AITEST_TRUE("Single ID checking", MoveAndAnimResourceSet.HasAnyID(AnimationResourceSet))
171 Вызывает AITEST_TRUE("Multiple ID checking - has all, self test", MoveAndAnimResourceSet.HasAllIDs(MoveAndAnimResourceSet))
172 Вызывает AITEST_TRUE("Multiple ID checking - has all, other identical", MoveAndAnimResourceSet.HasAllIDs(FGameplayResourceSet((1 << ResourceMovement) | (1 << ResourceAnimation))))
173 Вызывает AITEST_FALSE("Multiple ID checking - has all, other different", MoveAndAnimResourceSet.HasAllIDs(MoveAndLogicResourceSet))
174 Вызывает AITEST_TRUE("Multiple ID checking - overlap", MoveAndAnimResourceSet.GetOverlap(MoveAndLogicResourceSet) == MovementResourceSet)
175 Вызывает AITEST_TRUE("Multiple ID checking - substraction", MoveAndAnimResourceSet.GetDifference(MoveAndLogicResourceSet) == AnimationResourceSet)
177 Вызывает AITEST_FALSE("FGameplayResourceSet containing 0-th ID is not empty", MovementResourceSet.IsEmpty())
178 Вызывает AITEST_TRUE("FGameplayResourceSet has 0-th ID", MovementResourceSet.HasID(ResourceMovement))
180 Возвращает true
```

<a id="sym-932564"></a>

## FAITest_GameplayTask_NonOverlappingResources::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 192 · function

```
bool FAITest_GameplayTask_NonOverlappingResources::InstantTest()
```

AST · строки 192–213

```
194 Объявляет — UWorld& World = GetWorld();
196 Записывает в Tasks[0] значение UMockTask_Log::CreateTask(*Component, Logger, MoveAndAnimResourceSet)
197 Записывает в Tasks[1] значение UMockTask_Log::CreateTask(*Component, Logger, LogicResourceSet)
199 Вызывает Tasks[0]->ReadyForActivation()
200 Вызывает AITEST_TRUE("TasksComponent should claim it's using 0th task's resources", Component->GetCurrentlyUsedResources() == Tasks[0]->GetClaimedResources())
202 Вызывает Tasks[1]->ReadyForActivation()
203 Вызывает AITEST_TRUE("Both tasks should be \'Active\' since their resources do not overlap", Tasks[0]->GetState() == EGameplayTaskState::Active && Tasks[1]->GetState() == EGameplayTaskState::Active)
204 Вызывает AITEST_TRUE("TasksComponent should claim it's using only latter task's resources", Component->GetCurrentlyUsedResources() == MoveAnimLogicResourceSet)
206 Вызывает Tasks[0]->ExternalCancel()
207 Вызывает AITEST_TRUE("Only index 1 task's resources should be relevant now", Component->GetCurrentlyUsedResources() == Tasks[1]->GetClaimedResources())
209 Вызывает Tasks[1]->ExternalCancel()
210 Вызывает AITEST_TRUE("No resources should be occupied now", Component->GetCurrentlyUsedResources().IsEmpty())
212 Возвращает true
```

<a id="sym-932565"></a>

## FAITest_GameplayTask_OverlappingResources::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 224 · function

```
bool FAITest_GameplayTask_OverlappingResources::InstantTest()
```

AST · строки 224–244

```
226 Объявляет — UWorld& World = GetWorld();
228 Записывает в Tasks[0] значение UMockTask_Log::CreateTask(*Component, Logger, MoveAndAnimResourceSet)
229 Записывает в Tasks[1] значение UMockTask_Log::CreateTask(*Component, Logger, MoveAndLogicResourceSet)
231 Вызывает Tasks[0]->ReadyForActivation()
232 Вызывает Tasks[1]->ReadyForActivation()
234 Вызывает AITEST_TRUE("Only the latter task should be active since it shadows the other one in terms of required resources", Tasks[1]->GetState() == EGameplayTaskState::Active)
235 Вызывает AITEST_TRUE("The first task should be paused at this moment", Tasks[0]->GetState() == EGameplayTaskState::Paused)
236 Вызывает AITEST_TRUE("TasksComponent should claim it's using only latter task's resources", Component->GetCurrentlyUsedResources() == Tasks[1]->GetClaimedResources())
238 Вызывает Tasks[1]->ExternalCancel()
239 Вызывает AITEST_TRUE("Now the latter task should be marked as Finished", Tasks[1]->GetState() == EGameplayTaskState::Finished)
240 Вызывает AITEST_TRUE("And the first task should be resumed", Tasks[0]->GetState() == EGameplayTaskState::Active)
241 Вызывает AITEST_TRUE("TasksComponent should claim it's using only first task's resources", Component->GetCurrentlyUsedResources() == Tasks[0]->GetClaimedResources())
243 Возвращает true
```

<a id="sym-932566"></a>

## FAITest_GameplayTask_PausingTasksBlockingOtherTasks::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 255 · function

```
bool FAITest_GameplayTask_PausingTasksBlockingOtherTasks::InstantTest()
```

AST · строки 255–278

```
257 Объявляет — UWorld& World = GetWorld();
259 Записывает в Tasks[0] значение UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet)
260 Записывает в Tasks[1] значение UMockTask_Log::CreateTask(*Component, Logger, MoveAndLogicResourceSet)
261 Записывает в Tasks[2] значение UMockTask_Log::CreateTask(*Component, Logger, LogicResourceSet)
263 Вызывает Tasks[0]->ReadyForActivation()
264 Вызывает Tasks[1]->ReadyForActivation()
266 Вызывает AITEST_FALSE("First task should be paused since it's resources get overlapped", Tasks[0]->IsActive())
267 Вызывает AITEST_TRUE("Second task should on top and active", Tasks[1]->IsActive())
269 Вызывает Tasks[2]->ReadyForActivation()
270 Вызывает AITEST_FALSE("Second task should get paused since its resources got overlapped", Tasks[1]->IsActive())
271 Вызывает AITEST_FALSE("First task should remain paused since it's resources get overlapped by the paused task", Tasks[0]->IsActive())
273 Вызывает Tasks[2]->ExternalCancel()
274 Вызывает AITEST_FALSE("Nothing shoud change for the first task", Tasks[0]->IsActive())
275 Вызывает AITEST_TRUE("Second task should be active again", Tasks[1]->IsActive())
277 Возвращает true
```

<a id="sym-932567"></a>

## FAITest_GameplayTask_Priorities::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 289 · function

```
bool FAITest_GameplayTask_Priorities::InstantTest()
```

AST · строки 289–324

```
291 Объявляет — UWorld& World = GetWorld();
295 Записывает в Tasks[0] значение UMockTask_Log::CreateTask(*Component, Logger, MoveAndAnimResourceSet, LowPriority)
296 Вызывает Tasks[0]->EnableTick()
297 Записывает в Tasks[1] значение UMockTask_Log::CreateTask(*Component, Logger, MoveAndAnimResourceSet)
298 Вызывает Tasks[1]->EnableTick()
299 Записывает в Tasks[2] значение UMockTask_Log::CreateTask(*Component, Logger, MoveAndAnimResourceSet, HighPriority)
301 Вызывает Tasks[1]->ReadyForActivation()
302 Вызывает Tasks[0]->ReadyForActivation()
304 Вызывает AITEST_TRUE("Task at index 1 should be active at this point since it's higher priority", Tasks[1]->IsActive() && !Tasks[0]->IsActive())
305 Вызывает AITEST_TRUE("TasksComponent should claim it's using only resources of task 1", Component->GetCurrentlyUsedResources() == Tasks[1]->GetClaimedResources())
306 Вызывает AITEST_TRUE("Current top action wants to tick so Component should want that as well", Component->GetShouldTick())
308 Вызывает Tasks[2]->ReadyForActivation()
309 Вызывает AITEST_TRUE("Now the last pushed, highest priority task should be active", Tasks[2]->IsActive() && !Tasks[0]->IsActive() && !Tasks[1]->IsActive())
310 Вызывает AITEST_FALSE("No ticking task is active so Component should not want to tick", Component->GetShouldTick())
312 Вызывает Tasks[1]->ExternalCancel()
313 Вызывает AITEST_TRUE("Canceling mid-priority inactive task should not influence what's active", Tasks[2]->IsActive() && !Tasks[0]->IsActive() && !Tasks[1]->IsActive())
314 Вызывает AITEST_FALSE("Current top action still doesn't want to tick, so neither should the Component", Component->GetShouldTick())
316 Вызывает Tasks[2]->ExternalCancel()
317 Вызывает AITEST_TRUE("After canceling the top-priority task the lowest priority task remains to be active", !Tasks[2]->IsActive() && Tasks[0]->IsActive() && !Tasks[1]->IsActive())
318 Вызывает AITEST_TRUE("New top action wants tick, so should Component", Component->GetShouldTick())
320 Вызывает Tasks[0]->ExternalCancel()
321 Вызывает AITEST_FALSE("Task-less component should not want to tick", Component->GetShouldTick())
323 Возвращает true
```

<a id="sym-932568"></a>

## FAITest_GameplayTask_InternalEnding::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 340 · function

```
bool FAITest_GameplayTask_InternalEnding::InstantTest()
```

AST · строки 340–375

```
342 Объявляет — UWorld& World = GetWorld();
345 Записывает в Tasks[0] значение Task_SelfEndNoResources = UMockTask_Log::CreateTask(*Component, Logger)
346 Записывает в Tasks[1] значение Task_OwnerEndNoResources = UMockTask_Log::CreateTask(*Component, Logger)
348 Записывает в Tasks[2] значение Task_SelfEndWithResources = UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet)
349 Записывает в Tasks[3] значение Task_OwnerEndWithResources = UMockTask_Log::CreateTask(*Component, Logger, LogicResourceSet)
351 Цикл — for (int32 Index = 0; Index < TasksCount; ++Index)
353   Вызывает Tasks[Index]->ReadyForActivation()
354   Вызывает AITEST_TRUE("Trivial activation should succeed", Tasks[Index]->IsActive())
356 Вызывает AITEST_TRUE("Resources should sum up", Component->GetCurrentlyUsedResources() == MoveAndLogicResourceSet)
358 Вызывает Task_SelfEndNoResources->EndTask()
359 Вызывает AITEST_FALSE("Task_SelfEndNoResources should be \'done\' now", Task_SelfEndNoResources->IsActive())
361 Вызывает Task_OwnerEndNoResources->TaskOwnerEnded()
362 Вызывает AITEST_FALSE("Task_SelfEndNoResources should be \'done\' now", Task_OwnerEndNoResources->IsActive())
364 Вызывает Task_SelfEndWithResources->EndTask()
365 Вызывает AITEST_FALSE("Task_SelfEndWithResources should be \'done\' now", Task_SelfEndWithResources->IsActive())
366 Вызывает AITEST_TRUE("Only the other task's resources should matter now", Component->GetCurrentlyUsedResources() == LogicResourceSet)
367 Вызывает AITEST_TRUE("There should be only one active task in the priority queue", Component->GetTaskPriorityQueueSize() == 1)
369 Вызывает Task_OwnerEndWithResources->TaskOwnerEnded()
370 Вызывает AITEST_FALSE("Task_SelfEndWithResources should be \'done\' now", Task_OwnerEndWithResources->IsActive())
371 Вызывает AITEST_TRUE("No resources should be locked at this moment", Component->GetCurrentlyUsedResources().IsEmpty())
372 Вызывает AITEST_TRUE("Priority Task Queue should be empty", Component->GetTaskPriorityQueueSize() == 0)
374 Возвращает true
```

<a id="sym-932569"></a>

## FAITest_GameplayTask_MultipleOwners::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 389 · function

```
bool FAITest_GameplayTask_MultipleOwners::InstantTest()
```

AST · строки 389–418

```
391 Записывает в OtherOwner значение NewObject<UMockGameplayTaskOwner>()
392 Записывает в OtherOwner->GTComponent значение Component
393 Записывает в Tasks[0] значение UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet)
394 Записывает в Tasks[1] значение UMockTask_Log::CreateTask(*OtherOwner, Logger, MovementResourceSet)
395 Записывает в Tasks[2] значение UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet)
397 Цикл — for (int32 Index = 0; Index < TasksCount; ++Index)
399   Вызывает Tasks[Index]->ReadyForActivation()
403 Вызывает AITEST_TRUE("Last pushed task should be active now", Tasks[2]->IsActive())
404 Вызывает Component->EndAllResourceConsumingTasksOwnedBy(*Component)
405 Вызывает AITEST_TRUE("There should be only one task in the queue now", Component->GetTaskPriorityQueueSize() == 1)
406 Вызывает AITEST_TRUE("The last remaining task should be active now", Tasks[1]->IsActive())
410 Записывает в LowPriorityTask значение UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet, LowPriority)
411 Вызывает LowPriorityTask->ReadyForActivation()
412 Вызывает AITEST_TRUE("There should be 2 tasks in the queue now", Component->GetTaskPriorityQueueSize() == 2)
413 Вызывает Component->EndAllResourceConsumingTasksOwnedBy(*Component)
414 Вызывает AITEST_TRUE("There should be only one task in the queue after second pruning", Component->GetTaskPriorityQueueSize() == 1)
415 Вызывает AITEST_TRUE("The last remaining task should be still active", Tasks[1]->IsActive())
417 Возвращает true
```

<a id="sym-932570"></a>

## FAITest_GameplayTask_ClaimedResources::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 430 · function

```
bool FAITest_GameplayTask_ClaimedResources::InstantTest()
```

AST · строки 430–466

```
432 Объявляет — UWorld& World = GetWorld();
436 Записывает в Tasks[0] значение UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet)
437 Вызывает Tasks[0]->ReadyForActivation()
440 Записывает в Tasks[1] значение UMockTask_Log::CreateTask(*Component, Logger, AnimationResourceSet)
442 Вызывает Tasks[1]->AddClaimedResourceSet(MovementResourceSet)
444 Вызывает Tasks[1]->ReadyForActivation()
446 Вызывает AITEST_FALSE("The first task should get paused since its required resource is claimed, or shadowed, by the newer task", Tasks[0]->IsActive())
447 Вызывает AITEST_TRUE("The second task should be running, nothing obstructing it", Tasks[1]->IsActive())
450 Записывает в Tasks[2] значение UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet, LowPriority)
451 Вызывает Tasks[2]->ReadyForActivation()
452 Вызывает AITEST_FALSE("The new low-priority task should not be allowed to run neither", Tasks[2]->IsActive())
453 Вызывает AITEST_TRUE("The second task should be still running", Tasks[1]->IsActive())
459 Записывает в Tasks[3] значение UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet, HighPriority)
460 Вызывает Tasks[3]->ReadyForActivation()
461 Вызывает AITEST_TRUE("The new high-priority task should be allowed to run", Tasks[3]->IsActive())
463 Вызывает AITEST_TRUE("The second task should be still running, it's required resources are not being overlapped", Tasks[1]->IsActive())
465 Возвращает true
```

<a id="sym-932571"></a>

## FAITest_GameplayTask_ClaimedResourcesAndInstantFinish::InstantTest

Source/Developer/AITestSuite/Private/Tests/GameplayTasksTest.cpp, строка 478 · function

```
bool FAITest_GameplayTask_ClaimedResourcesAndInstantFinish::InstantTest()
```

AST · строки 478–490

```
480 Объявляет — UWorld& World = GetWorld();
482 Записывает в Task значение UMockTask_Log::CreateTask(*Component, Logger, MovementResourceSet)
483 Вызывает Task->SetInstaEnd(true)
484 Вызывает Task->ReadyForActivation()
486 Вызывает AITEST_TRUE("No claimed resources should be left behind", Component->GetCurrentlyUsedResources().IsEmpty())
487 Вызывает AITEST_TRUE("There should no active tasks when task auto-insta-ended", Component->GetTaskPriorityQueueSize() == 0)
489 Возвращает true
```

<a id="sym-932572"></a>

## FAITest_ResourceIDBasic::InstantTest

Source/Developer/AITestSuite/Private/Tests/ResourceIdTest.cpp, строка 12 · function

```
bool FAITest_ResourceIDBasic::InstantTest()
```

AST · строки 12–20

```
14 Вызывает AITEST_TRUE("There are always some resources as long as AIModule is present", FAIResources::GetResourcesCount() > 0)
16 Объявляет — const FAIResourceID& MovementID = FAIResources::GetResource(FAIResources::Movement);
17 Вызывает AITEST_TRUE("Resource ID's indexes are broken!", FAIResources::Movement == MovementID)
19 Возвращает true
```

<a id="sym-932573"></a>

## FAITest_ResourceLock::InstantTest

Source/Developer/AITestSuite/Private/Tests/ResourceIdTest.cpp, строка 29 · function

```
bool FAITest_ResourceLock::InstantTest()
```

AST · строки 29–70

```
31 Объявляет — FAIResourceLock MockLock;
34 Вызывает MockLock.SetLock(EAIRequestPriority::HardScript)
35 Вызывает AITEST_TRUE("Resource should be locked", MockLock.IsLocked())
36 Вызывает AITEST_TRUE("Resource should be locked with specified priority", MockLock.IsLockedBy(EAIRequestPriority::HardScript))
37 Вызывает AITEST_FALSE("Resource should not be available for lower priorities", MockLock.IsAvailableFor(EAIRequestPriority::Logic))
38 Вызывает AITEST_TRUE("Resource should be available for higher priorities", MockLock.IsAvailableFor(EAIRequestPriority::Reaction))
42 Вызывает MockLock.ClearLock(EAIRequestPriority::Logic)
43 Вызывает AITEST_TRUE("Resource should be still locked", MockLock.IsLocked())
44 Вызывает AITEST_FALSE("Resource should still not be available for lower priorities", MockLock.IsAvailableFor(EAIRequestPriority::Logic))
45 Вызывает AITEST_TRUE("Resource should still be available for higher priorities", MockLock.IsAvailableFor(EAIRequestPriority::Reaction))
48 Вызывает MockLock.ClearLock(EAIRequestPriority::HardScript)
49 Вызывает AITEST_FALSE("Resource should be available now", MockLock.IsLocked())
52 Вызывает MockLock.SetLock(EAIRequestPriority::HardScript)
53 Вызывает MockLock.SetLock(EAIRequestPriority::Logic)
54 Вызывает MockLock.SetLock(EAIRequestPriority::Reaction)
55 Объявляет — bool bWasLocked = MockLock.IsLocked();
56 Вызывает MockLock.ForceClearAllLocks()
57 Вызывает AITEST_TRUE("Resource should no longer be locked", bWasLocked == true && MockLock.IsLocked() == false)
60 Объявляет — FAIResourceLock MockLock2;
61 Вызывает MockLock.SetLock(EAIRequestPriority::HardScript)
62 Вызывает MockLock2.SetLock(EAIRequestPriority::Logic)
64 Обновляет MockLock2 операцией += с MockLock
65 Вызывает AITEST_TRUE("Resource should be locked on both priorities", MockLock2.IsLockedBy(EAIRequestPriority::Logic) && MockLock2.IsLockedBy(EAIRequestPriority::HardScript))
66 Вызывает MockLock2.ClearLock(EAIRequestPriority::Logic)
67 Вызывает AITEST_TRUE("At this point both locks should be identical", MockLock == MockLock2)
69 Возвращает true
```

<a id="sym-932574"></a>

## FAITest_ResourceSet::InstantTest

Source/Developer/AITestSuite/Private/Tests/ResourceIdTest.cpp, строка 79 · function

```
bool FAITest_ResourceSet::InstantTest()
```

AST · строки 79–129

```
82 Объявляет — FAIResourcesSet ResourceSet;
83 Вызывает AITEST_TRUE("Resource Set should be empty by default", ResourceSet.IsEmpty())
84 Цикл — for (uint8 FlagIndex = 0; FlagIndex < FAIResourcesSet::MaxFlags; ++FlagIndex)
86   Вызывает AITEST_FALSE("Resource Set should not contain any resources when empty", ResourceSet.ContainsResourceIndex(FlagIndex))
91 Объявляет — FAIResourcesSet ResourceSet(FAIResourcesSet::AllResources);
92 Вызывает AITEST_FALSE("Resource Set should be empty by default", ResourceSet.IsEmpty())
93 Цикл — for (uint8 FlagIndex = 0; FlagIndex < FAIResourcesSet::MaxFlags; ++FlagIndex)
95   Вызывает AITEST_TRUE("Full Resource Set should contain every resource", ResourceSet.ContainsResourceIndex(FlagIndex) == true)
100 Объявляет — const FAIResourceID& MovementResource = FAIResources::GetResource(FAIResources::Movement);
101 Объявляет — const FAIResourceID& PerceptionResource = FAIResources::GetResource(FAIResources::Perception);
103 Объявляет — FAIResourcesSet ResourceSet;
104 Вызывает ResourceSet.AddResource(PerceptionResource)
105 Вызывает AITEST_TRUE("Resource Set should contain added resource", ResourceSet.ContainsResource(PerceptionResource))
106 Вызывает AITEST_TRUE("Resource Set should contain added resource given by Index", ResourceSet.ContainsResourceIndex(PerceptionResource.Index))
107 Цикл — for (uint8 FlagIndex = 0; FlagIndex < FAIResourcesSet::MaxFlags; ++FlagIndex)
109   Если (FlagIndex != PerceptionResource.Index)
111     Вызывает AITEST_FALSE("Resource Set should not contain any other resources", ResourceSet.ContainsResourceIndex(FlagIndex))
114 Вызывает AITEST_FALSE("Resource Set should not be empty after adding a resource", ResourceSet.IsEmpty())
116 Вызывает ResourceSet.AddResourceIndex(MovementResource.Index)
117 Вызывает AITEST_TRUE("Resource Set should contain second added resource", ResourceSet.ContainsResource(MovementResource))
118 Вызывает AITEST_TRUE("Resource Set should contain second added resource given by Index", ResourceSet.ContainsResourceIndex(MovementResource.Index))
120 Вызывает ResourceSet.RemoveResource(MovementResource)
121 Вызывает AITEST_FALSE("Resource Set should no longer contain second added resource", ResourceSet.ContainsResource(MovementResource))
122 Вызывает AITEST_FALSE("Resource Set should still be not empty after removing one resource", ResourceSet.IsEmpty())
124 Вызывает ResourceSet.RemoveResourceIndex(PerceptionResource.Index)
125 Вызывает AITEST_TRUE("Resource Set should be empty after removing last resource", ResourceSet.IsEmpty() == true)
128 Возвращает true
```

<a id="sym-932575"></a>

## IAITestSuite::Get

Source/Developer/AITestSuite/Public/AITestSuite.h, строка 24 · function

```
IAITestSuite & IAITestSuite::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IAITestSuite >("AITestSuite")
```

<a id="sym-932576"></a>

## IAITestSuite::IsAvailable

Source/Developer/AITestSuite/Public/AITestSuite.h, строка 34 · function

```
bool IAITestSuite::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "AITestSuite" )
```

<a id="sym-932577"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAITestSuite,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-932578"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBehaviorTreeTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-932579"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 18 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FAITestCommand_WaitSeconds,float,Duration)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-932580"></a>

## UE::AITestSuite::ConditionallyBreakOnTestFail

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 23 · prototype

```
void UE::AITestSuite::ConditionallyBreakOnTestFail()
```

[Разбор связанной реализации](symbols-0933.md#sym-932423)

Комментарий исходника

```
Will cause UE_DEBUG_BREAK if `test.BreakOnTestFail` console variable is true
```

<a id="sym-932581"></a>

## FAITestCommand_WaitOneTick::FAITestCommand_WaitOneTick

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 29 · function

```
FAITestCommand_WaitOneTick::FAITestCommand_WaitOneTick()
```

AST · строки 29–31

```
30 Инициализирует — : bAlreadyRun(false)
31 Пустое тело функции.
```

<a id="sym-932582"></a>

## FAITestCommand_WaitOneTick::Update

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 32 · prototype

```
bool FAITestCommand_WaitOneTick::Update()
```

[Разбор связанной реализации](symbols-0933.md#sym-932427)

<a id="sym-932583"></a>

## FAITestHelpers::GetWorld

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 39 · prototype

```
UWorld * FAITestHelpers::GetWorld()
```

[Разбор связанной реализации](symbols-0933.md#sym-932432)

<a id="sym-932584"></a>

## FAITestHelpers::UpdateFrameCounter

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 42 · prototype

```
void FAITestHelpers::UpdateFrameCounter()
```

[Разбор связанной реализации](symbols-0933.md#sym-932424)

<a id="sym-932585"></a>

## FAITestHelpers::FramesCounter

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 43 · prototype

```
uint64 FAITestHelpers::FramesCounter()
```

[Разбор связанной реализации](symbols-0933.md#sym-932425)

<a id="sym-932586"></a>

## FAITestBase::FAITestBase

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 55 · function

```
FAITestBase::FAITestBase()
```

AST · строки 55–56

```
55 Инициализирует — : bTearedDown(false), TestRunner(nullptr)
56 Пустое тело функции.
```

<a id="sym-932587"></a>

## FAITestBase::NewAutoDestroyObject

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 59 · function

```
ClassToSpawn * FAITestBase::NewAutoDestroyObject(UObject * Outer=GetTransientPackage ())
```

AST · строки 59–65

```
61 Объявляет — ClassToSpawn* ObjectInstance = NewObject<ClassToSpawn>(Outer);
62 Вызывает ObjectInstance->AddToRoot()
63 Вызывает SpawnedObjects.Add(ObjectInstance)
64 Возвращает ObjectInstance
```

<a id="sym-932588"></a>

## FAITestBase::AddAutoDestroyObject

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 67 · prototype

```
void FAITestBase::AddAutoDestroyObject(UObject & ObjectRef)
```

[Разбор связанной реализации](symbols-0933.md#sym-932434)

<a id="sym-932589"></a>

## FAITestBase::GetWorld

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 68 · prototype

```
UWorld & FAITestBase::GetWorld() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932435)

<a id="sym-932590"></a>

## FAITestBase::GetTestRunner

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 70 · function

```
FAutomationTestBase & FAITestBase::GetTestRunner() const
```

Границы Ctags · строки 70–70

```
70 Вызывает check(TestRunner)
70 Возвращает *TestRunner
```

<a id="sym-932591"></a>

## FAITestBase::SetTestRunner

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 74 · function

```
void FAITestBase::SetTestRunner(FAutomationTestBase & AutomationTestInstance)
```

AST · строки 74–74

```
74 Записывает в TestRunner значение &AutomationTestInstance
```

<a id="sym-932592"></a>

## FAITestBase::~FAITestBase

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 77 · prototype

```
FAITestBase::~FAITestBase()
```

[Разбор связанной реализации](symbols-0933.md#sym-932433)

Комментарий исходника

```
interface
```

<a id="sym-932593"></a>

## FAITestBase::SetUp

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 79 · function

```
bool FAITestBase::SetUp()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-932594"></a>

## FAITestBase::Update

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 81 · function

```
bool FAITestBase::Update()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-932595"></a>

## FAITestBase::VerifyLatentResults

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 83 · function

```
void FAITestBase::VerifyLatentResults()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-932596"></a>

## FAITestBase::InstantTest

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 85 · function

```
bool FAITestBase::InstantTest()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-932597"></a>

## FAITestBase::TearDown

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 87 · prototype

```
void FAITestBase::TearDown()
```

[Разбор связанной реализации](symbols-0933.md#sym-932436)

Комментарий исходника

```
it's essential that overriding functions call the super-implementation. Otherwise, the check in ~FAITestBase will fail.
```

<a id="sym-932598"></a>

## FAITest_SimpleComponentBasedTest::FAITest_SimpleComponentBasedTest

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 178 · function

```
FAITest_SimpleComponentBasedTest::FAITest_SimpleComponentBasedTest()
```

AST · строки 178–181

```
180 Записывает в Component значение NewAutoDestroyObject<FReal>()
```

<a id="sym-932599"></a>

## FAITest_SimpleComponentBasedTest::SetTestRunner

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 183 · function

```
void FAITest_SimpleComponentBasedTest::SetTestRunner(FAutomationTestBase & AutomationTestInstance)
```

AST · строки 183–187

```
185 Вызывает FAITestBase::SetTestRunner(AutomationTestInstance)
186 Записывает в Logger.TestRunner значение TestRunner
```

<a id="sym-932600"></a>

## FAITest_SimpleComponentBasedTest::~FAITest_SimpleComponentBasedTest

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 189 · function

```
FAITest_SimpleComponentBasedTest::~FAITest_SimpleComponentBasedTest()
```

AST · строки 189–192

```
191 Вызывает GetTestRunner().TestTrue(TEXT("Not all expected values has been logged"), Logger.ExpectedValues.Num() == 0 || Logger.ExpectedValues.Num() == Logger.LoggedValues.Num())
```

<a id="sym-932601"></a>

## FAITest_SimpleComponentBasedTest::SetUp

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 194 · function

```
bool FAITest_SimpleComponentBasedTest::SetUp()
```

AST · строки 194–199

```
196 Объявляет — UWorld* World = FAITestHelpers::GetWorld();
197 Вызывает Component->RegisterComponentWithWorld(World)
198 Возвращает World != nullptr
```

<a id="sym-932602"></a>

## FAITest_SimpleComponentBasedTest::TickComponent

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 201 · function

```
void FAITest_SimpleComponentBasedTest::TickComponent()
```

Передаёт управление Component->TickComponent с аргументами FAITestHelpers::TickInterval, ELevelTick::LEVELTICK_All, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Component->TickComponent(FAITestHelpers::TickInterval, ELevelTick::LEVELTICK_All, nullptr)
```

<a id="sym-932603"></a>

## FTestHelpers::TestEqual

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 235 · function

```
bool FTestHelpers::TestEqual(const FString & Description,T1 Expression,T2 Expected,FAutomationTestBase & This)
```

Возвращает результат This.TestEqual с аргументами *Description, Expression, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает This.TestEqual(*Description, Expression, Expected)
```

<a id="sym-932604"></a>

## FTestHelpers::TestEqual

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 241 · function

```
bool FTestHelpers::TestEqual(const FString & Description,T1 * Expression,T2 * Expected,FAutomationTestBase & This)
```

AST · строки 241–244

```
243 Возвращает This.TestEqual(*Description, reinterpret_cast<uint64>(Expression), reinterpret_cast<uint64>(Expected))
```

<a id="sym-932605"></a>

## FTestHelpers::TestNotEqual

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 247 · function

```
bool FTestHelpers::TestNotEqual(const FString & Description,T1 Expression,T2 Expected,FAutomationTestBase & This)
```

Возвращает результат This.TestNotEqual с аргументами *Description, Expression, Expected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает This.TestNotEqual(*Description, Expression, Expected)
```

<a id="sym-932606"></a>

## FTestHelpers::TestNotEqual

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 253 · function

```
bool FTestHelpers::TestNotEqual(const FString & Description,T1 * Expression,T2 * Expected,FAutomationTestBase & This)
```

AST · строки 253–256

```
255 Возвращает This.TestNotEqual(*Description, reinterpret_cast<uint64>(Expression), reinterpret_cast<uint64>(Expected))
```

<a id="sym-932607"></a>

## FTestHelpers::AddInfo

Source/Developer/AITestSuite/Public/AITestsCommon.h, строка 258 · function

```
void FTestHelpers::AddInfo(const FString & Info,FAutomationTestBase & This)
```

Передаёт управление This.AddInfo с аргументами *Info. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает This.AddInfo(*Info)
```

<a id="sym-932608"></a>

## FBTBuilder::CreateBehaviorTree

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 35 · function

```
UBehaviorTree & FBTBuilder::CreateBehaviorTree()
```

Границы Ctags · строки 35–70

```
37 Объявляет — UBlackboardData* BB = NewObject<UBlackboardData>();
38 Объявляет — FBlackboardEntry KeyData;
40 Записывает в KeyData.EntryName значение TEXT("Bool1")
41 Записывает в KeyData.KeyType значение NewObject<UBlackboardKeyType_Bool>()
42 Вызывает BB->Keys.Add(KeyData)
44 Записывает в KeyData.EntryName значение TEXT("Bool2")
45 Записывает в KeyData.KeyType значение NewObject<UBlackboardKeyType_Bool>()
46 Вызывает BB->Keys.Add(KeyData)
48 Записывает в KeyData.EntryName значение TEXT("Bool3")
49 Записывает в KeyData.KeyType значение NewObject<UBlackboardKeyType_Bool>()
50 Вызывает BB->Keys.Add(KeyData)
52 Записывает в KeyData.EntryName значение TEXT("Bool4")
53 Записывает в KeyData.KeyType значение NewObject<UBlackboardKeyType_Bool>()
54 Вызывает BB->Keys.Add(KeyData)
56 Записывает в KeyData.EntryName значение TEXT("Int")
57 Записывает в KeyData.KeyType значение NewObject<UBlackboardKeyType_Int>()
58 Вызывает BB->Keys.Add(KeyData)
60 Записывает в KeyData.EntryName значение TEXT("Int2")
61 Записывает в KeyData.KeyType значение NewObject<UBlackboardKeyType_Int>()
62 Вызывает BB->Keys.Add(KeyData)
64 Вызывает BB->UpdateParentKeys()
66 Объявляет — UBehaviorTree* TreeOb = NewObject<UBehaviorTree>();
67 Записывает в TreeOb->BlackboardAsset значение BB
69 Возвращает *TreeOb
```

<a id="sym-932609"></a>

## FBTBuilder::CreateBehaviorTree

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 72 · function

```
UBehaviorTree & FBTBuilder::CreateBehaviorTree(UBehaviorTree & ParentTree)
```

Границы Ctags · строки 72–78

```
74 Объявляет — UBehaviorTree* TreeOb = NewObject<UBehaviorTree>();
75 Записывает в TreeOb->BlackboardAsset значение ParentTree.BlackboardAsset
77 Возвращает *TreeOb
```

<a id="sym-932610"></a>

## FBTBuilder::AddSelector

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 80 · function

```
UBTComposite_Selector & FBTBuilder::AddSelector(UBehaviorTree & TreeOb)
```

Границы Ctags · строки 80–86

```
82 Объявляет — UBTComposite_Selector* NodeOb = NewObject<UBTComposite_Selector>(&TreeOb);
83 Вызывает NodeOb->InitializeFromAsset(TreeOb)
84 Записывает в TreeOb.RootNode значение NodeOb
85 Возвращает *NodeOb
```

<a id="sym-932611"></a>

## FBTBuilder::AddSelector

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 88 · function

```
UBTComposite_Selector & FBTBuilder::AddSelector(UBTCompositeNode & ParentNode)
```

Границы Ctags · строки 88–97

```
90 Объявляет — UBTComposite_Selector* NodeOb = NewObject<UBTComposite_Selector>(ParentNode.GetTreeAsset());
91 Вызывает NodeOb->InitializeFromAsset(*ParentNode.GetTreeAsset())
93 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
94 Записывает в ParentNode.Children[ChildIdx].ChildComposite значение NodeOb
96 Возвращает *NodeOb
```

<a id="sym-932612"></a>

## FBTBuilder::AddSequence

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 99 · function

```
UBTComposite_Sequence & FBTBuilder::AddSequence(UBehaviorTree & TreeOb)
```

Границы Ctags · строки 99–105

```
101 Объявляет — UBTComposite_Sequence* NodeOb = NewObject<UBTComposite_Sequence>(&TreeOb);
102 Вызывает NodeOb->InitializeFromAsset(TreeOb)
103 Записывает в TreeOb.RootNode значение NodeOb
104 Возвращает *NodeOb
```

<a id="sym-932613"></a>

## FBTBuilder::AddSequence

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 107 · function

```
UBTComposite_Sequence & FBTBuilder::AddSequence(UBTCompositeNode & ParentNode)
```

Границы Ctags · строки 107–116

```
109 Объявляет — UBTComposite_Sequence* NodeOb = NewObject<UBTComposite_Sequence>(ParentNode.GetTreeAsset());
110 Вызывает NodeOb->InitializeFromAsset(*ParentNode.GetTreeAsset())
112 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
113 Записывает в ParentNode.Children[ChildIdx].ChildComposite значение NodeOb
115 Возвращает *NodeOb
```

<a id="sym-932614"></a>

## FBTBuilder::AddParallel

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 118 · function

```
UBTComposite_SimpleParallel & FBTBuilder::AddParallel(UBehaviorTree & TreeOb,EBTParallelMode::Type Mode)
```

Границы Ctags · строки 118–125

```
120 Объявляет — UBTComposite_SimpleParallel* NodeOb = NewObject<UBTComposite_SimpleParallel>(&TreeOb);
121 Записывает в NodeOb->FinishMode значение Mode
122 Вызывает NodeOb->InitializeFromAsset(TreeOb)
123 Записывает в TreeOb.RootNode значение NodeOb
124 Возвращает *NodeOb
```

<a id="sym-932615"></a>

## FBTBuilder::AddParallel

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 127 · function

```
UBTComposite_SimpleParallel & FBTBuilder::AddParallel(UBTCompositeNode & ParentNode,EBTParallelMode::Type Mode)
```

Границы Ctags · строки 127–137

```
129 Объявляет — UBTComposite_SimpleParallel* NodeOb = NewObject<UBTComposite_SimpleParallel>(ParentNode.GetTreeAsset());
130 Записывает в NodeOb->FinishMode значение Mode
131 Вызывает NodeOb->InitializeFromAsset(*ParentNode.GetTreeAsset())
133 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
134 Записывает в ParentNode.Children[ChildIdx].ChildComposite значение NodeOb
136 Возвращает *NodeOb
```

<a id="sym-932616"></a>

## FBTBuilder::AddTask

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 140 · function

```
T & FBTBuilder::AddTask(UBTCompositeNode & ParentNode,UClass * TaskClass=T::StaticClass ())
```

Границы Ctags · строки 140–146

```
142 Объявляет — T* TaskNode = NewObject<T>(ParentNode.GetTreeAsset());
143 Записывает в ParentNode.Children.Emplace_GetRef().ChildTask значение TaskNode
145 Возвращает *TaskNode
```

<a id="sym-932617"></a>

## FBTBuilder::AddTask

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 148 · function

```
void FBTBuilder::AddTask(UBTCompositeNode & ParentNode,int32 LogIndex,EBTNodeResult::Type NodeResult,int32 ExecutionTicks=0,int32 LogTickIndex=-1)
```

AST · строки 148–158

```
150 Объявляет — UTestBTTask_Log* TaskNode = NewObject<UTestBTTask_Log>(ParentNode.GetTreeAsset());
151 Записывает в TaskNode->LogIndex значение LogIndex
152 Записывает в TaskNode->LogResult значение NodeResult
153 Записывает в TaskNode->ExecutionTicks значение ExecutionTicks
154 Записывает в TaskNode->LogTickIndex значение LogTickIndex
156 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
157 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932618"></a>

## FBTBuilder::AddTaskLogFinish

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 160 · function

```
void FBTBuilder::AddTaskLogFinish(UBTCompositeNode & ParentNode,int32 LogIndex,int32 FinishIndex,EBTNodeResult::Type NodeResult,int32 ExecutionTicks=0)
```

AST · строки 160–170

```
162 Объявляет — UTestBTTask_Log* TaskNode = NewObject<UTestBTTask_Log>(ParentNode.GetTreeAsset());
163 Записывает в TaskNode->LogIndex значение LogIndex
164 Записывает в TaskNode->LogFinished значение FinishIndex
165 Записывает в TaskNode->LogResult значение NodeResult
166 Записывает в TaskNode->ExecutionTicks значение ExecutionTicks
168 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
169 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932619"></a>

## FBTBuilder::AddTaskFlagChange

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 172 · function

```
void FBTBuilder::AddTaskFlagChange(UBTCompositeNode & ParentNode,bool bValue,EBTNodeResult::Type NodeResult,FName BoolKeyName=TEXT ("Bool1"),FName BoolOnAbortKeyName=FName (),bool bOnAbortValue=false)
```

AST · строки 172–183

```
174 Объявляет — UTestBTTask_SetFlag* TaskNode = NewObject<UTestBTTask_SetFlag>(ParentNode.GetTreeAsset());
175 Записывает в TaskNode->bValue значение bValue
176 Записывает в TaskNode->TaskResult значение NodeResult
177 Записывает в TaskNode->KeyName значение BoolKeyName
178 Записывает в TaskNode->OnAbortKeyName значение BoolOnAbortKeyName
179 Записывает в TaskNode->bOnAbortValue значение bOnAbortValue
181 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
182 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932620"></a>

## FBTBuilder::AddTaskToggleFlag

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 185 · function

```
void FBTBuilder::AddTaskToggleFlag(UBTCompositeNode & ParentNode,EBTNodeResult::Type NodeResult,FName BoolKeyName,int32 NumToggles)
```

AST · строки 185–194

```
187 Объявляет — UTestBTTask_ToggleFlag* TaskNode = NewObject<UTestBTTask_ToggleFlag>(ParentNode.GetTreeAsset());
188 Записывает в TaskNode->TaskResult значение NodeResult
189 Записывает в TaskNode->KeyName значение BoolKeyName
190 Записывает в TaskNode->NumToggles значение NumToggles
192 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
193 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932621"></a>

## FBTBuilder::AddTaskValueChange

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 196 · function

```
void FBTBuilder::AddTaskValueChange(UBTCompositeNode & ParentNode,int32 Value,EBTNodeResult::Type NodeResult,FName IntKeyName=TEXT ("Int"),FName IntOnAbortKeyName=FName (),int32 OnAbortValue=0)
```

AST · строки 196–207

```
198 Объявляет — UTestBTTask_SetValue* TaskNode = NewObject<UTestBTTask_SetValue>(ParentNode.GetTreeAsset());
199 Записывает в TaskNode->Value значение Value
200 Записывает в TaskNode->TaskResult значение NodeResult
201 Записывает в TaskNode->KeyName значение IntKeyName
202 Записывает в TaskNode->OnAbortKeyName значение IntOnAbortKeyName
203 Записывает в TaskNode->OnAbortValue значение OnAbortValue
205 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
206 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932622"></a>

## FBTBuilder::AddTaskValuesChangedWithLogs

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 209 · function

```
void FBTBuilder::AddTaskValuesChangedWithLogs(UBTCompositeNode & ParentNode,int32 LogIndex,EBTNodeResult::Type NodeResult,int32 Value1,int32 Value2,FName IntKeyName1=TEXT ("Int"),FName IntKeyName2=TEXT ("Int2"),int32 ExecutionTicks1=0,int32 ExecutionTicks2=0,int32 LogTickIndex=-1,int32 LogFinished=-1,FName IntOnAbortKeyName=FName (),int32 OnAbortValue=0)
```

AST · строки 209–227

```
211 Объявляет — UTestBTTask_SetValuesWithLogs* TaskNode = NewObject<UTestBTTask_SetValuesWithLogs>(ParentNode.GetTreeAsset());
212 Записывает в TaskNode->LogIndex значение LogIndex
213 Записывает в TaskNode->LogFinished значение LogFinished
214 Записывает в TaskNode->ExecutionTicks1 значение ExecutionTicks1
215 Записывает в TaskNode->ExecutionTicks2 значение ExecutionTicks2
216 Записывает в TaskNode->LogTickIndex значение LogTickIndex
217 Записывает в TaskNode->KeyName1 значение IntKeyName1
218 Записывает в TaskNode->Value1 значение Value1
219 Записывает в TaskNode->KeyName2 значение IntKeyName2
220 Записывает в TaskNode->Value2 значение Value2
221 Записывает в TaskNode->OnAbortKeyName значение IntOnAbortKeyName
222 Записывает в TaskNode->OnAbortValue значение OnAbortValue
223 Записывает в TaskNode->TaskResult значение NodeResult
225 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
226 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932623"></a>

## FBTBuilder::AddTaskSubtree

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 229 · function

```
void FBTBuilder::AddTaskSubtree(UBTCompositeNode & ParentNode,UBehaviorTree * TreeAsset)
```

AST · строки 229–239

```
231 Объявляет — UBTTask_RunBehavior* TaskNode = NewObject<UBTTask_RunBehavior>(ParentNode.GetTreeAsset());
233 Объявляет — FObjectProperty* SubtreeProp = FindFProperty<FObjectProperty>(UBTTask_RunBehavior::StaticClass(), TEXT("BehaviorAsset"));
234 Объявляет — uint8* SubtreePropData = SubtreeProp->ContainerPtrToValuePtr<uint8>(TaskNode);
235 Вызывает SubtreeProp->SetObjectPropertyValue(SubtreePropData, TreeAsset)
237 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
238 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932624"></a>

## FBTBuilder::AddTaskLatentFlags

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 241 · function

```
void FBTBuilder::AddTaskLatentFlags(UBTCompositeNode & ParentNode,EBTNodeResult::Type NodeResult,int32 ExecuteHalfTicks,FName ExecuteKeyName,int32 ExecuteLogStart,int32 ExecuteLogFinish,int32 AbortHalfTicks=0,FName AbortKeyName=NAME_None,int32 AbortLogStart=0,int32 AbortLogFinish=0,EBTTestChangeFlagBehavior ChangeFlagBehavior=EBTTestChangeFlagBehavior::Set)
```

AST · строки 241–261

```
248 Объявляет — UTestBTTask_LatentWithFlags* TaskNode = NewObject<UTestBTTask_LatentWithFlags>(ParentNode.GetTreeAsset());
249 Записывает в TaskNode->ExecuteHalfTicks значение ExecuteHalfTicks
250 Записывает в TaskNode->KeyNameExecute значение ExecuteKeyName
251 Записывает в TaskNode->LogIndexExecuteStart значение ExecuteLogStart
252 Записывает в TaskNode->LogIndexExecuteFinish значение ExecuteLogFinish
253 Записывает в TaskNode->AbortHalfTicks значение AbortHalfTicks
254 Записывает в TaskNode->KeyNameAbort значение AbortKeyName
255 Записывает в TaskNode->LogIndexAbortStart значение AbortLogStart
256 Записывает в TaskNode->LogIndexAbortFinish значение AbortLogFinish
257 Записывает в TaskNode->ChangeFlagBehavior значение ChangeFlagBehavior
259 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
260 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932625"></a>

## FBTBuilder::AddTaskBTStopAction

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 263 · function

```
void FBTBuilder::AddTaskBTStopAction(UBTCompositeNode & ParentNode,int32 LogIndex,EBTNodeResult::Type NodeResult,EBTTestTaskStopTiming StopTiming,EBTTestStopAction StopAction)
```

AST · строки 263–273

```
265 Объявляет — UTestBTTask_BTStopAction* TaskNode = NewObject<UTestBTTask_BTStopAction>(ParentNode.GetTreeAsset());
266 Записывает в TaskNode->LogIndex значение LogIndex
267 Записывает в TaskNode->LogResult значение NodeResult
268 Записывает в TaskNode->StopTiming значение StopTiming
269 Записывает в TaskNode->StopAction значение StopAction
271 Объявляет — const int32 ChildIdx = ParentNode.Children.AddZeroed(1);
272 Записывает в ParentNode.Children[ChildIdx].ChildTask значение TaskNode
```

<a id="sym-932626"></a>

## FBTBuilder::WithDecorator

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 276 · function

```
T & FBTBuilder::WithDecorator(UBTCompositeNode & ParentNode,UClass * DecoratorClass=T::StaticClass ())
```

Границы Ctags · строки 276–285

```
278 Объявляет — T* DecoratorOb = NewObject<T>(ParentNode.GetTreeAsset());
279 Вызывает ParentNode.Children.Last().Decorators.Add(DecoratorOb)
282 Вызывает ParentNode.Children.Last().Decorators.Add(NewObject<UTestBTDecorator_NodeMemoryValidator>(ParentNode.GetTreeAsset()))
284 Возвращает *DecoratorOb
```

<a id="sym-932627"></a>

## FBTBuilder::WithDecoratorBlackboard

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 287 · function

```
void FBTBuilder::WithDecoratorBlackboard(UBTCompositeNode & ParentNode,EBasicKeyOperation::Type Condition,EBTFlowAbortMode::Type Observer,FName BoolKeyName=TEXT ("Bool1"),int32 LogIndexBecomeRelevant=-1,int32 LogIndexCeaseRelevant=-1,int32 LogIndexCalculate=-1)
```

AST · строки 287–307

```
291 Объявляет — UTestBTDecorator_Blackboard& BBDecorator = WithDecorator<UTestBTDecorator_Blackboard>(ParentNode);
292 Записывает в BBDecorator.LogIndexBecomeRelevant значение LogIndexBecomeRelevant
293 Записывает в BBDecorator.LogIndexCeaseRelevant значение LogIndexCeaseRelevant
294 Записывает в BBDecorator.LogIndexCalculate значение LogIndexCalculate
296 Объявляет — FByteProperty* ConditionProp = FindFProperty<FByteProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("OperationType"));
297 Объявляет — uint8* ConditionPropData = ConditionProp->ContainerPtrToValuePtr<uint8>(&BBDecorator);
298 Вызывает ConditionProp->SetIntPropertyValue(ConditionPropData, (uint64)Condition)
300 Объявляет — FByteProperty* ObserverProp = FindFProperty<FByteProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("FlowAbortMode"));
301 Объявляет — uint8* ObserverPropData = ObserverProp->ContainerPtrToValuePtr<uint8>(&BBDecorator);
302 Вызывает ObserverProp->SetIntPropertyValue(ObserverPropData, (uint64)Observer)
304 Объявляет — FStructProperty* KeyProp = FindFProperty<FStructProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("BlackboardKey"));
305 Объявляет — FBlackboardKeySelector* KeyPropData = KeyProp->ContainerPtrToValuePtr<FBlackboardKeySelector>(&BBDecorator);
306 Записывает в KeyPropData->SelectedKeyName значение BoolKeyName
```

<a id="sym-932628"></a>

## FBTBuilder::WithDecoratorBlackboard

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 309 · function

```
void FBTBuilder::WithDecoratorBlackboard(UBTCompositeNode & ParentNode,EArithmeticKeyOperation::Type Condition,int32 Value,EBTFlowAbortMode::Type Observer,EBTBlackboardRestart::Type NotifyMode,FName IntKeyName=TEXT ("Int"),int32 LogIndexBecomeRelevant=-1,int32 LogIndexCeaseRelevant=-1,int32 LogIndexCalculate=-1)
```

AST · строки 309–337

```
313 Объявляет — UTestBTDecorator_Blackboard& BBDecorator = WithDecorator<UTestBTDecorator_Blackboard>(ParentNode);
314 Записывает в BBDecorator.LogIndexBecomeRelevant значение LogIndexBecomeRelevant
315 Записывает в BBDecorator.LogIndexCeaseRelevant значение LogIndexCeaseRelevant
316 Записывает в BBDecorator.LogIndexCalculate значение LogIndexCalculate
318 Объявляет — FByteProperty* ConditionProp = FindFProperty<FByteProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("OperationType"));
319 Объявляет — uint8* ConditionPropData = ConditionProp->ContainerPtrToValuePtr<uint8>(&BBDecorator);
320 Вызывает ConditionProp->SetIntPropertyValue(ConditionPropData, (uint64)Condition)
322 Объявляет — FByteProperty* ObserverProp = FindFProperty<FByteProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("FlowAbortMode"));
323 Объявляет — uint8* ObserverPropData = ObserverProp->ContainerPtrToValuePtr<uint8>(&BBDecorator);
324 Вызывает ObserverProp->SetIntPropertyValue(ObserverPropData, (uint64)Observer)
326 Объявляет — FByteProperty* NotifyModeProp = FindFProperty<FByteProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("NotifyObserver"));
327 Объявляет — uint8* NotifyModePropData = NotifyModeProp->ContainerPtrToValuePtr<uint8>(&BBDecorator);
328 Вызывает NotifyModeProp->SetIntPropertyValue(NotifyModePropData, (uint64)NotifyMode)
330 Объявляет — FIntProperty* ConditionValueProp = FindFProperty<FIntProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("IntValue"));
331 Объявляет — uint8* ConditionValuePropData = ConditionValueProp->ContainerPtrToValuePtr<uint8>(&BBDecorator);
332 Вызывает ConditionValueProp->SetIntPropertyValue(ConditionValuePropData, (uint64)Value)
334 Объявляет — FStructProperty* KeyProp = FindFProperty<FStructProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("BlackboardKey"));
335 Объявляет — FBlackboardKeySelector* KeyPropData = KeyProp->ContainerPtrToValuePtr<FBlackboardKeySelector>(&BBDecorator);
336 Записывает в KeyPropData->SelectedKeyName значение IntKeyName
```

<a id="sym-932629"></a>

## FBTBuilder::WithDecoratorDelayedAbort

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 339 · function

```
void FBTBuilder::WithDecoratorDelayedAbort(UBTCompositeNode & ParentNode,int32 NumTicks,bool bAbortOnlyOnce=true)
```

AST · строки 339–344

```
341 Объявляет — UTestBTDecorator_DelayedAbort& AbortDecorator = WithDecorator<UTestBTDecorator_DelayedAbort>(ParentNode);
342 Записывает в AbortDecorator.DelayTicks значение NumTicks
343 Записывает в AbortDecorator.bOnlyOnce значение bAbortOnlyOnce
```

<a id="sym-932630"></a>

## FBTBuilder::WithDecoratorBlueprint

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 346 · function

```
void FBTBuilder::WithDecoratorBlueprint(UBTCompositeNode & ParentNode,EBTFlowAbortMode::Type Observer,EBPConditionType BPConditionType=EBPConditionType::TrueCondition,int32 LogIndexBecomeRelevant=-1,int32 LogIndexCeaseRelevant=-1,int32 LogIndexCalculate=-1,FName ObservingKeyName=NAME_None)
```

AST · строки 346–359

```
349 Объявляет — UTestBTDecorator_Blueprint& BPDecorator = WithDecorator<UTestBTDecorator_Blueprint>(ParentNode);
350 Записывает в BPDecorator.LogIndexBecomeRelevant значение LogIndexBecomeRelevant
351 Записывает в BPDecorator.LogIndexCeaseRelevant значение LogIndexCeaseRelevant
352 Записывает в BPDecorator.LogIndexCalculate значение LogIndexCalculate
353 Записывает в BPDecorator.BPConditionType значение BPConditionType
354 Записывает в BPDecorator.ObservingKeyName значение ObservingKeyName
356 Объявляет — FByteProperty* ObserverProp = FindFProperty<FByteProperty>(UBTDecorator_Blackboard::StaticClass(), TEXT("FlowAbortMode"));
357 Объявляет — uint8* ObserverPropData = ObserverProp->ContainerPtrToValuePtr<uint8>(&BPDecorator);
358 Вызывает ObserverProp->SetIntPropertyValue(ObserverPropData, (uint64)Observer)
```

<a id="sym-932631"></a>

## FBTBuilder::WithDecoratorLoop

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 361 · function

```
void FBTBuilder::WithDecoratorLoop(UBTCompositeNode & ParentNode,int32 NumLoops=2)
```

AST · строки 361–365

```
363 Объявляет — UBTDecorator_Loop& LoopDecorator = WithDecorator<UBTDecorator_Loop>(ParentNode);
364 Записывает в LoopDecorator.NumLoops значение NumLoops
```

<a id="sym-932632"></a>

## FBTBuilder::WithDecoratorLoopUntil

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 367 · function

```
void FBTBuilder::WithDecoratorLoopUntil(UBTCompositeNode & ParentNode,EBTNodeResult::Type RequiredResult)
```

AST · строки 367–371

```
369 Объявляет — UTestBTDecorator_LoopUntil& LoopUntilDecorator = WithDecorator<UTestBTDecorator_LoopUntil>(ParentNode);
370 Вызывает LoopUntilDecorator.SetRequiredResult(RequiredResult)
```

<a id="sym-932633"></a>

## FBTBuilder::WithService

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 374 · function

```
T & FBTBuilder::WithService(UBTCompositeNode & ParentNode,UClass * ServiceClass=T::StaticClass ())
```

Границы Ctags · строки 374–380

```
376 Объявляет — T* ServiceOb = NewObject<T>(ParentNode.GetTreeAsset());
377 Вызывает ParentNode.Services.Add(ServiceOb)
379 Возвращает *ServiceOb
```

<a id="sym-932634"></a>

## FBTBuilder::WithServiceLog

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 382 · function

```
void FBTBuilder::WithServiceLog(UBTCompositeNode & ParentNode,int32 ActivationIndex,int32 DeactivationIndex,int32 TickIndex=INDEX_NONE,FName TickBoolKeyName=NAME_None,bool bCallTickOnSearchStart=false,FName BecomeRelevantBoolKeyName=NAME_None,FName CeaseRelevantBoolKeyName=NAME_None,bool bToggleValue=false,int32 TicksDelaySetKeyNameTick=0)
```

AST · строки 382–393

```
384 Объявляет — UTestBTService_Log& LogService = WithService<UTestBTService_Log>(ParentNode);
385 Записывает в LogService.LogActivation значение ActivationIndex
386 Записывает в LogService.LogDeactivation значение DeactivationIndex
387 Записывает в LogService.LogTick значение TickIndex
388 Вызывает LogService.SetFlagOnTick(TickBoolKeyName, bCallTickOnSearchStart)
389 Записывает в LogService.KeyNameBecomeRelevant значение BecomeRelevantBoolKeyName
390 Записывает в LogService.KeyNameCeaseRelevant значение CeaseRelevantBoolKeyName
391 Записывает в LogService.bToggleValue значение bToggleValue
392 Записывает в LogService.TicksDelaySetKeyNameTick значение TicksDelaySetKeyNameTick
```

<a id="sym-932635"></a>

## FBTBuilder::WithServiceBTStopAction

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 395 · function

```
void FBTBuilder::WithServiceBTStopAction(UBTCompositeNode & ParentNode,int32 LogIndex,EBTTestServiceStopTiming StopTiming,EBTTestStopAction StopAction)
```

AST · строки 395–401

```
397 Объявляет — UTestBTService_BTStopAction& Service = WithService<UTestBTService_BTStopAction>(ParentNode);
398 Записывает в Service.LogIndex значение LogIndex
399 Записывает в Service.StopTiming значение StopTiming
400 Записывает в Service.StopAction значение StopAction
```

<a id="sym-932636"></a>

## FBTBuilder::WithTaskService

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 404 · function

```
T & FBTBuilder::WithTaskService(UBTCompositeNode & ParentNode,UClass * ServiceClass=T::StaticClass ())
```

Границы Ctags · строки 404–413

```
406 Объявляет — UBTTaskNode* TaskNode = ParentNode.Children.Last().ChildTask;
407 Вызывает check(TaskNode)
409 Объявляет — T* ServiceOb = NewObject<T>(ParentNode.GetTreeAsset());
410 Вызывает TaskNode->Services.Add(ServiceOb)
412 Возвращает *ServiceOb
```

<a id="sym-932637"></a>

## FBTBuilder::WithTaskServiceLog

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 415 · function

```
void FBTBuilder::WithTaskServiceLog(UBTCompositeNode & ParentNode,int32 ActivationIndex,int32 DeactivationIndex,int32 TickIndex=INDEX_NONE,FName TickBoolKeyName=NAME_None,bool bCallTickOnSearchStart=false,FName BecomeRelevantBoolKeyName=NAME_None,FName CeaseRelevantBoolKeyName=NAME_None,bool bToggleValue=false)
```

AST · строки 415–425

```
417 Объявляет — UTestBTService_Log& LogService = WithTaskService<UTestBTService_Log>(ParentNode);
418 Записывает в LogService.LogActivation значение ActivationIndex
419 Записывает в LogService.LogDeactivation значение DeactivationIndex
420 Записывает в LogService.LogTick значение TickIndex
421 Вызывает LogService.SetFlagOnTick(TickBoolKeyName, bCallTickOnSearchStart)
422 Записывает в LogService.KeyNameBecomeRelevant значение BecomeRelevantBoolKeyName
423 Записывает в LogService.KeyNameCeaseRelevant значение CeaseRelevantBoolKeyName
424 Записывает в LogService.bToggleValue значение bToggleValue
```

<a id="sym-932638"></a>

## FBTBuilder::WithTaskServiceBTStopAction

Source/Developer/AITestSuite/Public/BTBuilder.h, строка 427 · function

```
void FBTBuilder::WithTaskServiceBTStopAction(UBTCompositeNode & ParentNode,int32 LogIndex,EBTTestServiceStopTiming StopTiming,EBTTestStopAction StopAction)
```

AST · строки 427–433

```
429 Объявляет — UTestBTService_BTStopAction& Service = WithTaskService<UTestBTService_BTStopAction>(ParentNode);
430 Записывает в Service.LogIndex значение LogIndex
431 Записывает в Service.StopTiming значение StopTiming
432 Записывает в Service.StopAction значение StopAction
```

<a id="sym-932639"></a>

## FTestLogger::FTestLogger

Source/Developer/AITestSuite/Public/TestLogger.h, строка 16 · function

```
FTestLogger::FTestLogger(FAutomationTestBase * InTestRunner=nullptr)
```

AST · строки 16–19

```
16 Инициализирует — : TestRunner(InTestRunner)
17 Пустое тело функции.
```

<a id="sym-932640"></a>

## FTestLogger::~FTestLogger

Source/Developer/AITestSuite/Public/TestLogger.h, строка 21 · function

```
FTestLogger::~FTestLogger()
```

AST · строки 21–24

```
23 Вызывает TestRunner->TestTrue("Not all values expected values have been logged!", ExpectedValues.Num() == 0 || LoggedValues.Num() == ExpectedValues.Num())
```

<a id="sym-932641"></a>

## FTestLogger::Log

Source/Developer/AITestSuite/Public/TestLogger.h, строка 26 · function

```
void FTestLogger::Log(const ValueType & Value)
```

AST · строки 26–41

```
28 Вызывает LoggedValues.Add(Value)
30 Если (ExpectedValues.Num() > 0 && TestRunner != nullptr)
32   Если (LoggedValues.Num() <= ExpectedValues.Num())
34     Вызывает TestRunner->TestEqual("Logged value different then expected!", LoggedValues.Top(), ExpectedValues[LoggedValues.Num() - 1])
36   Иначе
38     Вызывает TestRunner->TestTrue("Logged more values than expected!", false)
```

<a id="sym-932642"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/AITestSuite/Public/TestableEnsures.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTestableEnsures,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-932643"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(AndroidDeviceDetectionLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-932644"></a>

## FAndroidDeviceDetectionRunnable::FAndroidDeviceDetectionRunnable

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 67 · function

```
FAndroidDeviceDetectionRunnable::FAndroidDeviceDetectionRunnable(TMap<FString,FAndroidDeviceInfo> & InDeviceMap,FCriticalSection * InDeviceMapLock,FCriticalSection * InADBPathCheckLock)
```

AST · строки 67–75

```
67 Инициализирует — : DeviceMap(InDeviceMap), DeviceMapLock(InDeviceMapLock), ADBPathCheckLock(InADBPathCheckLock), bHasADBPath(false), bForceCheck(false)
74 Записывает в TcpMessagingModule значение FModuleManager::LoadModulePtr<ITcpMessagingModule>("TcpMessaging")
```

<a id="sym-932645"></a>

## FAndroidDeviceDetectionRunnable::Init

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 80 · function

```
bool FAndroidDeviceDetectionRunnable::Init(void)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–83

```
82 Возвращает true
```

<a id="sym-932646"></a>

## FAndroidDeviceDetectionRunnable::Exit

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 85 · function

```
void FAndroidDeviceDetectionRunnable::Exit(void)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-932647"></a>

## FAndroidDeviceDetectionRunnable::Stop

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 89 · function

```
void FAndroidDeviceDetectionRunnable::Stop()
```

AST · строки 89–93

```
91 Вызывает bStopRequested.store(true, std::memory_order_relaxed)
92 Вызывает StopEvent.Notify()
```

<a id="sym-932648"></a>

## FAndroidDeviceDetectionRunnable::Run

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 95 · function

```
uint32 FAndroidDeviceDetectionRunnable::Run()
```

AST · строки 95–128

```
97 Если (bStopRequested.load(std::memory_order_relaxed))
99   Возвращает 0
102 Цикл — for (int32 LoopCount = 10;;)
105   Если (LoopCount++ >= GAndroidDeviceDetectionPollInterval || bForceCheck.load(std::memory_order_relaxed))
108     Объявляет — FScopeLock PathLock(ADBPathCheckLock);
109     Если (bHasADBPath)
111       Вызывает QueryConnectedDevices()
114     Записывает в LoopCount значение 0
115     Записывает в bForceCheck значение false
119   Объявляет — UE::FEventCountToken Token = StopEvent.PrepareWait();
120   Если (bStopRequested.load(std::memory_order_relaxed) || StopEvent.WaitFor(Token, UE::FMonotonicTimeSpan::FromSeconds(1.0)))
122     Выходит из ближайшего цикла или switch — break;
127 Возвращает 0
```

<a id="sym-932649"></a>

## FAndroidDeviceDetectionRunnable::UpdatePaths

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 130 · function

```
void FAndroidDeviceDetectionRunnable::UpdatePaths(FString InADBPath,FString InAvdHomePath,FString InGetPropCommand,bool InbGetExtensionsViaSurfaceFlinger)
```

AST · строки 130–146

```
132 Записывает в ADBPath значение MoveTemp(InADBPath)
133 Записывает в AvdHomePath значение MoveTemp(InAvdHomePath)
134 Записывает в GetPropCommand значение MoveTemp(InGetPropCommand)
135 Записывает в bGetExtensionsViaSurfaceFlinger значение InbGetExtensionsViaSurfaceFlinger
137 Записывает в bHasADBPath значение !ADBPath.IsEmpty()
139 Записывает в bForceCheck значение bHasADBPath
142 Если (!bHasADBPath && DeviceMap.Num() > 0)
144   Вызывает DeviceMap.Reset()
```

<a id="sym-932650"></a>

## FAndroidDeviceDetectionRunnable::ExecuteAdbCommand

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 149 · function

```
bool FAndroidDeviceDetectionRunnable::ExecuteAdbCommand(const FString & CommandLine,FString * OutStdOut) const
```

AST · строки 149–201

```
151 Если (bStopRequested.load(std::memory_order_relaxed) || !FPaths::FileExists(ADBPath))
153   Возвращает false
156 Объявляет — UE::HAL::FInputPipe InputPipe = UE::HAL::NewPipe;
157 Если (!InputPipe)
159   Возвращает false
162 Объявляет — UE::HAL::FProcess Process{{.Uri = *ADBPath, .Arguments = *CommandLine, .bDetached = true, .bHidden = true, .StdOut = InputPipe}};
163 Если (!Process)
165   Возвращает false
168 Объявляет — int32 ExitCode = -1;
170 Цикл — for (UE::FMonotonicTimePoint MaxTime = UE::FMonotonicTimePoint::Now() + UE::FMonotonicTimeSpan::FromSeconds(10.0);;)
172   Объявляет — bool bIsRunning = Process.IsRunning();
174   Если (OutStdOut)
176     Обновляет *OutStdOut операцией += с InputPipe.Read()
179   Если (!bIsRunning)
181     Записывает в ExitCode значение *Process.GetExitCode()
182     Выходит из ближайшего цикла или switch — break;
185   Вызывает FPlatformProcess::YieldThread()
187   Если (bStopRequested.load(std::memory_order_relaxed) || UE::FMonotonicTimePoint::Now() >= MaxTime)
189     Вызывает Process.Kill()
190     Выходит из ближайшего цикла или switch — break;
194 Если (ExitCode != 0)
196   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("The Android SDK command '%s' failed to run. Exit Code: %d\n"), *CommandLine, ExitCode)
197   Возвращает false
200 Возвращает true
```

<a id="sym-932651"></a>

## FAndroidDeviceDetectionRunnable::ExtractDPI

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 204 · function

```
int32 FAndroidDeviceDetectionRunnable::ExtractDPI(const FString & SurfaceFlingerOutput,const FString & DPIString)
```

AST · строки 204–237

```
206 Объявляет — int32 FoundDpi = INDEX_NONE;
208 Объявляет — int32 DpiIndex = SurfaceFlingerOutput.Find(DPIString);
209 Если (DpiIndex != INDEX_NONE)
211   Объявляет — int32 StartIndex = INDEX_NONE;
212   Цикл — for (int32 i = DpiIndex; i < SurfaceFlingerOutput.Len(); ++i)
216     Если (FChar::IsLinebreak(SurfaceFlingerOutput[i]))
218       Выходит из ближайшего цикла или switch — break;
222     Если (StartIndex == INDEX_NONE && FChar::IsDigit(SurfaceFlingerOutput[i]))
224       Записывает в StartIndex значение i
227     Иначе
227       Если (StartIndex != INDEX_NONE && !FChar::IsDigit(SurfaceFlingerOutput[i]))
229         Объявляет — FString str = SurfaceFlingerOutput.Mid(StartIndex, i - StartIndex);
230         Записывает в FoundDpi значение FCString::Atoi(*str)
231         Выходит из ближайшего цикла или switch — break;
236 Возвращает FoundDpi
```

<a id="sym-932652"></a>

## FAndroidDeviceDetectionRunnable::ExtractNextToken

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 240 · function

```
FString FAndroidDeviceDetectionRunnable::ExtractNextToken(int32 & InOutStartIndex,const FString & SurfaceFlingerOutput,const FString & Token)
```

AST · строки 240–275

```
242 Объявляет — FString OutString;
243 Объявляет — int32 StartIndex = InOutStartIndex;
245 Объявляет — int32 EndIndex = SurfaceFlingerOutput.Find(Token, ESearchCase::IgnoreCase, ESearchDir::FromStart, StartIndex);
247 Если (EndIndex != INDEX_NONE)
249   Записывает в InOutStartIndex значение EndIndex + 1
251   Операция — --EndIndex
253   Цикл — for (int32 i = StartIndex; i < EndIndex; ++i)
255     Если (!FChar::IsWhitespace(SurfaceFlingerOutput[i]))
257       Записывает в StartIndex значение i
258       Выходит из ближайшего цикла или switch — break;
262   Цикл — for (int32 i = EndIndex; i > StartIndex; --i)
264     Если (!FChar::IsWhitespace(SurfaceFlingerOutput[i]))
266       Записывает в EndIndex значение i
267       Выходит из ближайшего цикла или switch — break;
271   Записывает в OutString значение SurfaceFlingerOutput.Mid(StartIndex, FMath::Max(0, EndIndex - StartIndex + 1))
274 Возвращает OutString
```

<a id="sym-932653"></a>

## FAndroidDeviceDetectionRunnable::ExtractGPUInfo

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 277 · function

```
void FAndroidDeviceDetectionRunnable::ExtractGPUInfo(FString & outGLVersion,FString & outGPUFamily,const FString & SurfaceFlingerOutput)
```

AST · строки 277–304

```
279 Объявляет — int32 FoundDpi = INDEX_NONE;
281 Объявляет — int32 LineIndex = SurfaceFlingerOutput.Find(TEXT("GLES:"));
282 Если (LineIndex != INDEX_NONE)
284   Объявляет — int32 StartIndex = SurfaceFlingerOutput.Find(TEXT(":"), ESearchCase::IgnoreCase, ESearchDir::FromStart, LineIndex);
285   Если (StartIndex != INDEX_NONE)
287     Операция — ++StartIndex
289     Объявляет — FString GPUVendorString = ExtractNextToken(StartIndex, SurfaceFlingerOutput, TEXT(","));
290     Записывает в outGPUFamily значение ExtractNextToken(StartIndex, SurfaceFlingerOutput, TEXT(","))
291     Записывает в outGLVersion значение ExtractNextToken(StartIndex, SurfaceFlingerOutput, TEXT("\n"))
295     Объявляет — FRegexPattern AnglePattern(TEXT("ANGLE\\s*\\((.+)\\)"));
296     Объявляет — FRegexMatcher AngleMatcher(AnglePattern, outGLVersion);
297     Если (AngleMatcher.FindNext())
299       Записывает в outGPUFamily значение AngleMatcher.GetCaptureGroup(1)
```

<a id="sym-932654"></a>

## FAndroidDeviceDetectionRunnable::QueryConnectedDevices

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 306 · function

```
void FAndroidDeviceDetectionRunnable::QueryConnectedDevices()
```

AST · строки 306–884

```
309 Объявляет — FString StdOut;
310 Если (!ExecuteAdbCommand(TEXT("devices -l"), &StdOut))
312   Завершает вызов без значения
315 Объявляет — auto AbiToArchitecture = [](FStringView Abi) -> FStringView { if (Abi == TEXTVIEW("arm64-v8a")) { return TEXTVIEW("arm64"); } else if (Abi == TEXTVIEW("armeabi-v7a")) { return TEXTVIEW("arm32"); } else if (Abi == TEXTVIEW("x86_64")) { return TEXTVIEW("x64"); } else if (Abi == TEXTVIEW("x86")) { return TEXTVIEW("x86"); } else { return {}; } };
340 Объявляет — TArray<FString> DeviceStrings;
341 Записывает в StdOut значение StdOut.Replace(TEXT("\r"), TEXT("\n"))
342 Вызывает StdOut.ParseIntoArray(DeviceStrings, TEXT("\n"), true)
344 Объявляет — TArray<FString> AvdNames;
345 Вызывает IFileManager::Get().FindFiles(AvdNames, *AvdHomePath, TEXT("ini"))
347 Перебор — for (FString& AvdName : AvdNames)
349   Вызывает AvdName.LeftChopInline(4)
353 Объявляет — TArray<FString> PortForwardings;
356 Объявляет — TSet<FStringView> CurrentlyConnectedDevices;
358 Перебор — for (const FString& DeviceString : DeviceStrings)
360   Если (bStopRequested.load(std::memory_order_relaxed))
362     Завершает вызов без значения
366   Если (DeviceString.StartsWith("* ") || DeviceString.StartsWith("List "))
368     Переходит к следующей итерации — continue;
371   Объявляет — int32 TabIndex;
373   Если (!DeviceString.FindChar(TCHAR(' '), TabIndex) && !DeviceString.FindChar(TCHAR('\t'), TabIndex))
375     Переходит к следующей итерации — continue;
378   Объявляет — FStringView Status = FStringView{DeviceString}.Mid(TabIndex + 1).TrimStart();
380   Если (int32 TabIndex2; Status.FindChar(TCHAR(' '), TabIndex2) || Status.FindChar(TCHAR('\t'), TabIndex2))
382     Вызывает Status.LeftInline(TabIndex2)
385   Объявляет — bool bAuthorized = Status != TEXT("unauthorized");
387   Если (bAuthorized && Status != TEXT("device"))
389     Переходит к следующей итерации — continue;
392   Объявляет — FString SerialNumber = DeviceString.Left(TabIndex), DeviceId, AvdName;
395   Если (FString AvdNameOutput; SerialNumber.StartsWith("emulator-") && ExecuteAdbCommand(*(TEXT("-s ") + SerialNumber + TEXT(" emu avd name")), &AvdNameOutput))
397     Объявляет — const TCHAR* Ptr = *AvdNameOutput;
398     Вызывает FParse::Line(&Ptr, AvdName)
399     Записывает в DeviceId значение TEXT("avd-") + AvdName
401     Вызывает AvdNames.RemoveSingle(AvdName)
403   Иначе
405     Записывает в DeviceId значение SerialNumber
408   Объявляет — FAndroidDeviceInfo* Device = DeviceMap.Find(DeviceId);
410   Если (!Device || Device->bAuthorizedDevice != bAuthorized || Device->SerialNumber != SerialNumber)
412     Объявляет — FAndroidDeviceInfo NewDeviceInfo;
414     Если (!bAuthorized)
417       Записывает в NewDeviceInfo.DeviceName значение TEXT("Unauthorized - enable USB debugging")
419     Иначе
422       Объявляет — const FString AndroidVersionCommand = FString::Printf(TEXT("-s %s %s ro.build.version.release"), *SerialNumber, *GetPropCommand);
423       Если (!ExecuteAdbCommand(*AndroidVersionCommand, &NewDeviceInfo.HumanAndroidVersion))
425         Переходит к следующей итерации — continue;
427       Записывает в NewDeviceInfo.HumanAndroidVersion значение NewDeviceInfo.HumanAndroidVersion.Replace(TEXT("\r"), TEXT("")).Replace(TEXT("\n"), TEXT(""))
428       Вызывает NewDeviceInfo.HumanAndroidVersion.TrimStartAndEndInline()
431       Объявляет — const FString SDKVersionCommand = FString::Printf(TEXT("-s %s %s ro.build.version.sdk"), *SerialNumber, *GetPropCommand);
432       Объявляет — FString SDKVersionString;
433       Если (!ExecuteAdbCommand(*SDKVersionCommand, &SDKVersionString))
435         Переходит к следующей итерации — continue;
437       Записывает в NewDeviceInfo.SDKVersion значение FCString::Atoi(*SDKVersionString)
438       Если (NewDeviceInfo.SDKVersion <= 0)
440         Записывает в NewDeviceInfo.SDKVersion значение INDEX_NONE
443       Если (FString AbiOutput; !ExecuteAdbCommand(*FString::Printf(TEXT("-s %s shell getprop ro.product.cpu.abi"), *SerialNumber), &AbiOutput))
445         Переходит к следующей итерации — continue;
447       Иначе
449         Записывает в NewDeviceInfo.Architecture значение AbiToArchitecture(FStringView{AbiOutput}.TrimStartAndEnd())
452       Если (bGetExtensionsViaSurfaceFlinger)
455         Объявляет — const FString ExtensionsCommand = FString::Printf(TEXT("-s %s shell dumpsys SurfaceFlinger"), *SerialNumber);
456         Если (!ExecuteAdbCommand(*ExtensionsCommand, &NewDeviceInfo.GLESExtensions))
458           Переходит к следующей итерации — continue;
462         Объявляет — int32 XDpi = ExtractDPI(NewDeviceInfo.GLESExtensions, TEXT("x-dpi"));
463         Объявляет — int32 YDpi = ExtractDPI(NewDeviceInfo.GLESExtensions, TEXT("y-dpi"));
465         Если (XDpi != INDEX_NONE && YDpi != INDEX_NONE)
467           Записывает в NewDeviceInfo.DeviceDPI значение (XDpi + YDpi) / 2
471         Вызывает ExtractGPUInfo(NewDeviceInfo.OpenGLVersionString, NewDeviceInfo.GPUFamilyString, NewDeviceInfo.GLESExtensions)
476       Объявляет — FString ExecCommand = FString::Printf(TEXT("-s %s %s ro.product.brand"), *SerialNumber, *GetPropCommand);
478       Объявляет — FString RoProductBrand;
479       Вызывает ExecuteAdbCommand(*ExecCommand, &RoProductBrand)
480       Объявляет — const TCHAR* Ptr = *RoProductBrand;
481       Вызывает FParse::Line(&Ptr, NewDeviceInfo.DeviceBrand)
486       Объявляет — FString ResolutionString;
487       Объявляет — const FString ExecCommand = FString::Printf(TEXT("-s %s shell wm size"), *SerialNumber);
488       Если (ExecuteAdbCommand(*ExecCommand, &ResolutionString))
490         Объявляет — bool bFoundResX = false;
491         Объявляет — int32 StartIndex = INDEX_NONE;
492         Цикл — for (int32 Index = 0; Index < ResolutionString.Len(); ++Index)
494           Если (StartIndex == INDEX_NONE && FChar::IsDigit(ResolutionString[Index]))
496             Записывает в StartIndex значение Index
498           Иначе
498             Если (StartIndex != INDEX_NONE && !FChar::IsDigit(ResolutionString[Index]))
500               Объявляет — FString str = ResolutionString.Mid(StartIndex, Index - StartIndex);
502               Если (bFoundResX)
504                 Записывает в NewDeviceInfo.ResolutionY значение FCString::Atoi(*str)
505                 Выходит из ближайшего цикла или switch — break;
507               Иначе
509                 Записывает в NewDeviceInfo.ResolutionX значение FCString::Atoi(*str)
510                 Записывает в bFoundResX значение true
511                 Записывает в StartIndex значение INDEX_NONE
519       Объявляет — FString GLESVersionString;
520       Объявляет — const FString GLVersionCommand = FString::Printf(TEXT("-s %s %s ro.opengles.version"), *SerialNumber, *GetPropCommand);
521       Если (!ExecuteAdbCommand(*GLVersionCommand, &GLESVersionString))
523         Переходит к следующей итерации — continue;
525       Записывает в NewDeviceInfo.GLESVersion значение FCString::Atoi(*GLESVersionString)
529       Объявляет — FRegexPattern Pattern(TEXT("\\smodel:(.*?)(?=\\s+\\w+:|$)"));
530       Объявляет — FRegexMatcher Matcher(Pattern, DeviceString);
531       Если (Matcher.FindNext())
533         Записывает в NewDeviceInfo.Model значение Matcher.GetCaptureGroup(1).TrimStartAndEnd()
537       Объявляет — FString ModelCommand = FString::Printf(TEXT("-s %s %s ro.product.model"), *SerialNumber, *GetPropCommand);
538       Объявляет — FString RoProductModel;
539       Если (ExecuteAdbCommand(*ModelCommand, &RoProductModel) )
541         Если (!RoProductModel.IsEmpty())
543           Записывает в NewDeviceInfo.Model значение RoProductModel.TrimStartAndEnd()
548       Объявляет — FString BuildNumberString;
549       Объявляет — const FString BuildNumberCommand = FString::Printf(TEXT("-s %s %s ro.build.display.id"), *SerialNumber, *GetPropCommand);
550       Если (ExecuteAdbCommand(*BuildNumberCommand, &BuildNumberString))
552         Записывает в NewDeviceInfo.BuildNumber значение BuildNumberString.TrimStartAndEnd()
556       Объявляет — auto FindLineContaining = [](const FString& SourceString, const FString& ContainsTerm) { FString result; UE::String::ParseLines(SourceString, [&result, &ContainsTerm](const FStringView& Line) { if (result.IsEmpty() && Line.Contains(ContainsTerm)) { result = Line; } }); return result; };
572       Объявляет — auto MajorVK = [](uint32 Version) { return (((uint32_t)(Version) >> 22) & 0x7FU); };
573       Объявляет — auto MinorVK = [](uint32 Version) { return (((uint32_t)(Version) >> 12) & 0x3FFU); };
574       Объявляет — auto PatchVK = [](uint32 Version) { return ((uint32_t)(Version) & 0xFFFU); };
575       Объявляет — FString FeaturesString;
576       Объявляет — const FString FeaturesStringCommand = FString::Printf(TEXT("-s %s shell pm list features"), *SerialNumber);
577       Если (ExecuteAdbCommand(*FeaturesStringCommand, &FeaturesString))
579         Объявляет — FString VulkanVersionLine = FindLineContaining(FeaturesString, TEXT("android.hardware.vulkan.version"));
580         Объявляет — const FRegexPattern RegexPattern(TEXT("android\\.hardware\\.vulkan\\.version=(\\d*)"));
581         Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *VulkanVersionLine);
582         Если (RegexMatcher.FindNext())
584           Объявляет — uint32 PackedVersion = (uint32)FCString::Atoi64(*RegexMatcher.GetCaptureGroup(1));
585           Записывает в NewDeviceInfo.VulkanVersion значение FString::Printf(TEXT("%d.%d.%d"), MajorVK(PackedVersion), MinorVK(PackedVersion), PatchVK(PackedVersion))
590       Объявляет — FString VKJsonString;
591       Объявляет — const FString VKJsonStringCommand = FString::Printf(TEXT("-s %s shell cmd gpu vkjson"), *SerialNumber);
592       Если (ExecuteAdbCommand(*VKJsonStringCommand, &VKJsonString))
594         Объявляет — FString VulkanVersionLine = FindLineContaining(VKJsonString, TEXT("apiVersion"));
596         Объявляет — const FRegexPattern RegexPattern(TEXT("\"apiVersion\"\\s*:\\s*(\\d*)"));
597         Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *VulkanVersionLine);
598         Если (RegexMatcher.FindNext())
600           Объявляет — FString VulkanVersion = RegexMatcher.GetCaptureGroup(1);
601           Объявляет — uint32 PackedVersion = (uint32)FCString::Atoi64(*VulkanVersion);
602           Если (PackedVersion>0)
604             Записывает в NewDeviceInfo.VulkanVersion значение FString::Printf(TEXT("%d.%d.%d"), MajorVK(PackedVersion), MinorVK(PackedVersion), PatchVK(PackedVersion))
609       Если (NewDeviceInfo.VulkanVersion.IsEmpty())
611         Записывает в NewDeviceInfo.VulkanVersion значение TEXT("0.0.0")
615       Объявляет — FString HardwareCommand = FString::Printf(TEXT("-s %s %s ro.hardware"), *SerialNumber, *GetPropCommand);
616       Объявляет — FString RoHardware;
618       Вызывает ExecuteAdbCommand(*HardwareCommand, &RoHardware)
619       Объявляет — const TCHAR* Ptr = *RoHardware;
620       Вызывает FParse::Line(&Ptr, NewDeviceInfo.Hardware)
622       Если (RoHardware.Contains(TEXT("qcom")))
624         Записывает в HardwareCommand значение FString::Printf(TEXT("-s %s %s ro.hardware.chipname"), *SerialNumber, *GetPropCommand)
625         Вызывает ExecuteAdbCommand(*HardwareCommand, &RoHardware)
626         Объявляет — const TCHAR* Ptr = *RoHardware;
627         Вызывает FParse::Line(&Ptr, NewDeviceInfo.Hardware)
630       Записывает в HardwareCommand значение FString::Printf(TEXT("-s %s %s ro.soc.model"), *SerialNumber, *GetPropCommand)
631       Объявляет — FString RoSOCModelIn;
632       Объявляет — FString RoSOCModelOut;
633       Вызывает ExecuteAdbCommand(*HardwareCommand, &RoSOCModelIn)
634       Объявляет — const TCHAR* Ptr = *RoSOCModelIn;
635       Вызывает FParse::Line(&Ptr, RoSOCModelOut)
636       Если (!RoSOCModelOut.IsEmpty())
638         Записывает в NewDeviceInfo.Hardware значение RoSOCModelOut
643       Объявляет — FString CPUInfoString;
644       Объявляет — const FString CPUInfoCommand = FString::Printf(TEXT("-s %s shell cat /proc/cpuinfo"), *SerialNumber);
645       Если (ExecuteAdbCommand(*CPUInfoCommand, &CPUInfoString))
647         Объявляет — FString HardwareLine = FindLineContaining(CPUInfoString, TEXT("Hardware"));
649         Объявляет — const FRegexPattern RegexPattern(TEXT("Hardware\\s*:\\s*(.*)"));
650         Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *HardwareLine);
651         Если (RegexMatcher.FindNext())
653           Записывает в NewDeviceInfo.Hardware значение RegexMatcher.GetCaptureGroup(1)
658       Объявляет — FString MemTotalString;
659       Объявляет — const FString MemTotalCommand = FString::Printf(TEXT("-s %s shell cat /proc/meminfo"), *SerialNumber);
660       Если (ExecuteAdbCommand(*MemTotalCommand, &MemTotalString))
662         Объявляет — FString MemTotalLine = FindLineContaining(MemTotalString, TEXT("MemTotal"));
664         Объявляет — const FRegexPattern RegexPattern(TEXT("MemTotal:\\s*(\\d*)"));
665         Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *MemTotalLine);
666         Если (RegexMatcher.FindNext())
668           Записывает в NewDeviceInfo.TotalPhysicalKB значение (uint32)FCString::Atoi64(*RegexMatcher.GetCaptureGroup(1))
674       Объявляет — FRegexPattern Pattern(TEXT("\\sdevice:(.*?)(?=\\s+\\w+:|$)"));
675       Объявляет — FRegexMatcher Matcher(Pattern, DeviceString);
676       Если (Matcher.FindNext())
678         Записывает в NewDeviceInfo.DeviceName значение Matcher.GetCaptureGroup(1).TrimStartAndEnd()
682       Если (NewDeviceInfo.DeviceName.IsEmpty())
684         Объявляет — FString DeviceCommand = FString::Printf(TEXT("-s %s %s ro.product.device"), *SerialNumber, *GetPropCommand);
685         Объявляет — FString RoProductDevice;
686         Вызывает ExecuteAdbCommand(*DeviceCommand, &RoProductDevice)
687         Объявляет — const TCHAR* Ptr = *RoProductDevice;
688         Вызывает FParse::Line(&Ptr, NewDeviceInfo.DeviceName)
692       Если (TcpMessagingModule != nullptr)
695         Если (PortForwardings.Num() == 0)
697           Объявляет — FString ForwardList;
698           Если (ExecuteAdbCommand(TEXT("forward --list"), &ForwardList))
700             Записывает в ForwardList значение ForwardList.Replace(TEXT("\r"), TEXT("\n"))
701             Вызывает ForwardList.ParseIntoArray(PortForwardings, TEXT("\n"), true)
706         Перебор — for (FString& FwdString : PortForwardings)
708           Объявляет — const TCHAR* Ptr = *FwdString;
709           Объявляет — FString FwdSerialNumber, FwdHostPortString, FwdDevicePortString;
710           Объявляет — uint16 FwdHostPort, FwdDevicePort;
711           Если (FParse::Token(Ptr, FwdSerialNumber, false) && FwdSerialNumber == SerialNumber && FParse::Token(Ptr, FwdHostPortString, false) && FParse::Value(*FwdHostPortString, TEXT("tcp:"), FwdHostPort) && FParse::Token(Ptr, FwdDevicePortString, false) && FParse::Value(*FwdDevicePortString, TEXT("tcp:"), FwdDevicePort) && FwdDevicePort == 6666)
715             Записывает в NewDeviceInfo.HostMessageBusPort значение FwdHostPort
716             Выходит из ближайшего цикла или switch — break;
721         Если (NewDeviceInfo.HostMessageBusPort == 0)
723           Объявляет — uint16 HostMessageBusPort = 6666;
724           Объявляет — bool bFoundPort;
725           Тело цикла — do
727             Записывает в bFoundPort значение true
728             Цикл — for (auto It = DeviceMap.CreateConstIterator(); It; ++It)
730               Если (HostMessageBusPort == It.Value().HostMessageBusPort)
732                 Записывает в bFoundPort значение false
733                 Операция — HostMessageBusPort++
734                 Выходит из ближайшего цикла или switch — break;
725           Условие продолжения — (!bFoundPort)
739           Объявляет — FString DeviceCommand = FString::Printf(TEXT("-s %s forward tcp:%d tcp:6666"), *SerialNumber, HostMessageBusPort);
740           Вызывает ExecuteAdbCommand(*DeviceCommand, nullptr)
741           Записывает в NewDeviceInfo.HostMessageBusPort значение HostMessageBusPort
744         Вызывает TcpMessagingModule->AddOutgoingConnection(FString::Printf(TEXT("127.0.0.1:%d"), NewDeviceInfo.HostMessageBusPort))
748       Объявляет — uint16 ReversePortMappings[] { 41899, // Network file server, DEFAULT_TCP_FILE_SERVING_PORT in NetworkMessage.h 1981, // Unreal Insights data collection, TraceInsightsModule.cpp UE::Zen::IsDefaultServicePresent() ? UE::Zen::GetDefaultServiceInstance().GetEndpoint().GetPort() : uint16(0), // Zen Store, usually defaults to 8558 0 // end of list };
756       Цикл — for (int32 Idx=0; ReversePortMappings[Idx] > 0; Idx++)
758         Объявляет — FString DeviceCommand = FString::Printf(TEXT("-s %s reverse tcp:%d tcp:%d"), *SerialNumber, ReversePortMappings[Idx], ReversePortMappings[Idx]);
760         Вызывает ExecuteAdbCommand(*DeviceCommand, nullptr)
763       Объявляет — FString WindowDisplaysOutput;
764       Объявляет — const FString ExtensionsCommand = FString::Printf(TEXT("-s %s shell dumpsys window displays"), *SerialNumber);
765       Если (!ExecuteAdbCommand(*ExtensionsCommand, &WindowDisplaysOutput))
767         Переходит к следующей итерации — continue;
769       Иначе
771         Записывает в WindowDisplaysOutput значение WindowDisplaysOutput.ToLower()
772         Объявляет — const FRegexPattern RegexPattern(TEXT(".*initcutout.*insets=rect\\((\\d+)\\W*,\\s*(\\d+)\\W*-\\s*(\\d+)\\W*,\\s*(\\d+)\\W*\\)"));
773         Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *WindowDisplaysOutput);
774         Если (RegexMatcher.FindNext())
777           Записывает в NewDeviceInfo.InsetsLeft значение FCString::Atof(*RegexMatcher.GetCaptureGroup(1)) / NewDeviceInfo.ResolutionX
778           Записывает в NewDeviceInfo.InsetsTop значение FCString::Atof(*RegexMatcher.GetCaptureGroup(2)) / NewDeviceInfo.ResolutionY
779           Записывает в NewDeviceInfo.InsetsRight значение FCString::Atof(*RegexMatcher.GetCaptureGroup(3)) / NewDeviceInfo.ResolutionX
780           Записывает в NewDeviceInfo.InsetsBottom значение FCString::Atof(*RegexMatcher.GetCaptureGroup(4)) / NewDeviceInfo.ResolutionY
785     Записывает в NewDeviceInfo.DeviceId значение MoveTemp(DeviceId)
786     Записывает в NewDeviceInfo.AvdName значение MoveTemp(AvdName)
787     Записывает в NewDeviceInfo.bAuthorizedDevice значение bAuthorized
788     Записывает в NewDeviceInfo.SerialNumber значение MoveTemp(SerialNumber)
792     Объявляет — FScopeLock ScopeLock(DeviceMapLock);
794     Если (!Device)
796       Записывает в Device значение &DeviceMap.Add(NewDeviceInfo.DeviceId)
799     Записывает в *Device значение MoveTemp(NewDeviceInfo)
803   Вызывает CurrentlyConnectedDevices.Add(Device->DeviceId)
806 Перебор — for (FString& AvdName : AvdNames)
808   Если (bStopRequested.load(std::memory_order_relaxed))
810     Завершает вызов без значения
813   Объявляет — FString DeviceId = TEXT("avd-") + AvdName;
814   Объявляет — FAndroidDeviceInfo* Device = DeviceMap.Find(DeviceId);
816   Если (!Device || !Device->SerialNumber.IsEmpty())
818     Объявляет — FString Architecture;
820     Если (!FFileHelper::LoadFileToStringWithLineVisitor(*FPaths::Combine(AvdHomePath, AvdName + TEXT(".avd"), TEXT("config.ini")), [&](FStringView Line) { if (int32 Separator; Line.FindChar('=', Separator)) { if (FStringView Key = Line.Left(Separator).TrimStartAndEnd(); Key == TEXT("hw.cpu.arch")) { Architecture = AbiToArchitecture(Line.RightChop(Separator + 1).TrimStartAndEnd()); } } }))
831       Переходит к следующей итерации — continue;
834     Объявляет — FAndroidDeviceInfo NewDeviceInfo { .DeviceId = MoveTemp(DeviceId), .AvdName = MoveTemp(AvdName), .Architecture = MoveTemp(Architecture), .GLESExtensions = TEXT("GL_KHR_texture_compression_astc_ldr"), .GLESVersion = 0x30001, .bAuthorizedDevice = true, .VulkanVersion = TEXT("1.1.0") };
846     Объявляет — FScopeLock ScopeLock(DeviceMapLock);
848     Если (!Device)
850       Записывает в Device значение &DeviceMap.Add(NewDeviceInfo.DeviceId)
853     Записывает в *Device значение MoveTemp(NewDeviceInfo)
857   Вызывает CurrentlyConnectedDevices.Add(Device->DeviceId)
861 Объявляет — TArray<FString> DevicesToRemove;
863 Перебор — for (const auto& Pair : DeviceMap)
865   Если (!CurrentlyConnectedDevices.Contains(Pair.Key))
867     Если (TcpMessagingModule && Pair.Value.HostMessageBusPort != 0)
869       Вызывает TcpMessagingModule->RemoveOutgoingConnection(FString::Printf(TEXT("127.0.0.1:%d"), Pair.Value.HostMessageBusPort))
872     Вызывает DevicesToRemove.Add(Pair.Key)
877 Объявляет — FScopeLock ScopeLock(DeviceMapLock);
879 Перебор — for (const FString& Device : DevicesToRemove)
881   Вызывает DeviceMap.Remove(Device)
```

<a id="sym-932655"></a>

## FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0102

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 316 · function

```
FStringView FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0102(FStringView Abi)
```

Лямбда AST · строки 316–337

```
315 Захват лямбды — []
317 Если (Abi == TEXTVIEW("arm64-v8a"))
319   Возвращает TEXTVIEW("arm64")
321 Иначе
321   Если (Abi == TEXTVIEW("armeabi-v7a"))
323     Возвращает TEXTVIEW("arm32")
325   Иначе
325     Если (Abi == TEXTVIEW("x86_64"))
327       Возвращает TEXTVIEW("x64")
329     Иначе
329       Если (Abi == TEXTVIEW("x86"))
331         Возвращает TEXTVIEW("x86")
333       Иначе
335         Возвращает {}
```

<a id="sym-932656"></a>

## FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0202

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 557 · function

```
FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0202(const FString& SourceString, const FString& ContainsTerm)
```

Лямбда AST · строки 557–569

```
556 Захват лямбды — []
558 Объявляет — FString result;
559 Вызывает UE::String::ParseLines(SourceString, [&result, &ContainsTerm](const FStringView& Line) { if (result.IsEmpty() && Line.Contains(ContainsTerm)) { result = Line; } })
568 Возвращает result
```

<a id="sym-932657"></a>

## FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0202::__anon245bb7ba0302

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 561 · function

```
FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0202::__anon245bb7ba0302(const FStringView& Line)
```

Лямбда AST · строки 561–566

```
560 Захват лямбды — [&result, &ContainsTerm]
562 Если (result.IsEmpty() && Line.Contains(ContainsTerm))
564   Записывает в result значение Line
```

<a id="sym-932658"></a>

## FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0402

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 572 · function

```
FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0402(uint32 Version)
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — []
572 Возвращает (((uint32_t)(Version) >> 22) & 0x7FU)
```

<a id="sym-932659"></a>

## FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0502

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 573 · function

```
FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0502(uint32 Version)
```

Лямбда AST · строки 573–573

```
573 Захват лямбды — []
573 Возвращает (((uint32_t)(Version) >> 12) & 0x3FFU)
```

<a id="sym-932660"></a>

## FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0602

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 574 · function

```
FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0602(uint32 Version)
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — []
574 Возвращает ((uint32_t)(Version) & 0xFFFU)
```

<a id="sym-932661"></a>

## FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0702

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 821 · function

```
FAndroidDeviceDetectionRunnable::QueryConnectedDevices::__anon245bb7ba0702(FStringView Line)
```

Лямбда AST · строки 821–829

```
820 Захват лямбды — [&]
822 Если (int32 Separator; Line.FindChar('=', Separator))
824   Если (FStringView Key = Line.Left(Separator).TrimStartAndEnd(); Key == TEXT("hw.cpu.arch"))
826     Записывает в Architecture значение AbiToArchitecture(Line.RightChop(Separator + 1).TrimStartAndEnd())
```

<a id="sym-932662"></a>

## FAndroidDeviceDetection::FAndroidDeviceDetection

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 910 · function

```
FAndroidDeviceDetection::FAndroidDeviceDetection()
```

AST · строки 910–917

```
911 Инициализирует — : DetectionThread(nullptr) , DetectionThreadRunnable(nullptr)
915 Записывает в DetectionThreadRunnable значение new FAndroidDeviceDetectionRunnable(DeviceMap, &DeviceMapLock, &ADBPathCheckLock)
916 Записывает в DetectionThread значение FRunnableThread::Create(DetectionThreadRunnable, TEXT("FAndroidDeviceDetectionRunnable"))
```

<a id="sym-932663"></a>

## FAndroidDeviceDetection::~FAndroidDeviceDetection

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 919 · function

```
FAndroidDeviceDetection::~FAndroidDeviceDetection()
```

AST · строки 919–926

```
921 Если (DetectionThreadRunnable && DetectionThread)
923   Вызывает DetectionThreadRunnable->Stop()
924   Вызывает DetectionThread->WaitForCompletion()
```

<a id="sym-932664"></a>

## FAndroidDeviceDetection::Initialize

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 928 · function

```
void FAndroidDeviceDetection::Initialize(const TCHAR * InSDKDirectoryEnvVar,const TCHAR * InSDKRelativeExePath,const TCHAR * InGetPropCommand,bool InbGetExtensionsViaSurfaceFlinger)
```

AST · строки 928–935

```
930 Записывает в SDKDirEnvVar значение InSDKDirectoryEnvVar
931 Записывает в SDKRelativeExePath значение InSDKRelativeExePath
932 Записывает в GetPropCommand значение InGetPropCommand
933 Записывает в bGetExtensionsViaSurfaceFlinger значение InbGetExtensionsViaSurfaceFlinger
934 Вызывает UpdateADBPath()
```

<a id="sym-932665"></a>

## FAndroidDeviceDetection::GetDeviceMap

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 937 · function

```
const TMap<FString,FAndroidDeviceInfo> & FAndroidDeviceDetection::GetDeviceMap()
```

Границы Ctags · строки 937–940

```
939 Возвращает DeviceMap
```

<a id="sym-932666"></a>

## FAndroidDeviceDetection::GetDeviceMapLock

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 942 · function

```
FCriticalSection * FAndroidDeviceDetection::GetDeviceMapLock()
```

Применяет унарный оператор & к DeviceMapLock и возвращает результат.

AST · строки 942–945

```
944 Возвращает &DeviceMapLock
```

<a id="sym-932667"></a>

## FAndroidDeviceDetection::GetADBPath

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 947 · function

```
FString FAndroidDeviceDetection::GetADBPath()
```

AST · строки 947–951

```
949 Объявляет — FScopeLock PathUpdateLock(&ADBPathCheckLock);
950 Возвращает ADBPath
```

<a id="sym-932668"></a>

## FAndroidDeviceDetection::UpdateADBPath

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 953 · function

```
void FAndroidDeviceDetection::UpdateADBPath()
```

AST с фрагментами · строки 953–1070

```
955 Объявляет — FScopeLock PathUpdateLock(&ADBPathCheckLock);
957 Объявляет — FString AndroidHomeDirectory = FPlatformMisc::GetEnvironmentVariable(*SDKDirEnvVar);
958 Объявляет — FString AndroidUserHomeDirectory = FPlatformMisc::GetEnvironmentVariable(TEXT("ANDROID_USER_HOME"));
959 Объявляет — FString AndroidEmulatorHomeDirectory = FPlatformMisc::GetEnvironmentVariable(TEXT("ANDROID_EMULATOR_HOME"));
960 Объявляет — FString AndroidAvdHomeDirectory = FPlatformMisc::GetEnvironmentVariable(TEXT("ANDROID_AVD_HOME"));
962 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
963   Если (AndroidHomeDirectory.IsEmpty() || AndroidUserHomeDirectory.IsEmpty() || AndroidEmulatorHomeDirectory.IsEmpty() || AndroidAvdHomeDirectory.IsEmpty())
965     Ветка препроцессора — #if PLATFORM_LINUX
967       Объявляет — FArchive* FileReader = IFileManager::Get().CreateFileReader(*FString("~/.bashrc"));
968       Ветка препроцессора — #else
970         Объявляет — FArchive* FileReader = IFileManager::Get().CreateFileReader(*FString([@"~/.zshrc" stringByExpandingTildeInPath]));
971         Если (!FileReader)
974           Записывает в FileReader значение IFileManager::Get().CreateFileReader(*FString([@"~/.bashrc" stringByExpandingTildeInPath]))
975           Если (!FileReader)
977             Записывает в FileReader значение IFileManager::Get().CreateFileReader(*FString([@"~/.bash_profile" stringByExpandingTildeInPath]))
978             Вызывает UE_LOGF(LogCore, Warning, ".zshrc is missing. Falling back to .bash_profile.")
980           Иначе
982             Вызывает UE_LOGF(LogCore, Warning, ".zshrc is missing. Falling back to .bashrc.")
986     Если (FileReader)
988       Объявляет — const int64 FileSize = FileReader->TotalSize();
989       Объявляет — ANSICHAR* AnsiContents = (ANSICHAR*)FMemory::Malloc(FileSize + 1);
990       Вызывает FileReader->Serialize(AnsiContents, FileSize)
991       Вызывает FileReader->Close()
992       Операция — delete FileReader
994       Записывает в AnsiContents[FileSize] значение 0
995       Объявляет — TArray<FString> Lines;
996       Вызывает FString(ANSI_TO_TCHAR(AnsiContents)).ParseIntoArrayLines(Lines)
997       Вызывает FMemory::Free(AnsiContents)
999       Объявляет — auto UpdateEnvironmentVariable = [](const FString& Line, const TCHAR* Key, FString& Value) { if (Value.IsEmpty() && Line.StartsWith(FString::Printf(TEXT("export %s="), Key))) { FString Directory; Line.Split(TEXT("="), NULL, &Directory); Directory.ReplaceInline(TEXT("\""), TEXT("")); Value = MoveTemp(Directory); setenv(TCHAR_TO_ANSI(Key), TCHAR_TO_ANSI(*Value), 1); return true; } return false; };
1014       Цикл — for (int32 Index = Lines.Num()-1; Index >=0; Index--)
1016         Если (UpdateEnvironmentVariable(Lines[Index], *SDKDirEnvVar, AndroidHomeDirectory))
1018           Переходит к следующей итерации — continue;
1020         Иначе
1020           Если (UpdateEnvironmentVariable(Lines[Index], TEXT("ANDROID_USER_HOME"), AndroidUserHomeDirectory))
1022             Переходит к следующей итерации — continue;
1024           Иначе
1024             Если (UpdateEnvironmentVariable(Lines[Index], TEXT("ANDROID_EMULATOR_HOME"), AndroidEmulatorHomeDirectory))
1026               Переходит к следующей итерации — continue;
1028             Иначе
1028               Если (UpdateEnvironmentVariable(Lines[Index], TEXT("ANDROID_AVD_HOME"), AndroidAvdHomeDirectory))
1030                 Переходит к следующей итерации — continue;
1037 Если (!AndroidHomeDirectory.IsEmpty())
1039   Записывает в ADBPath значение FPaths::Combine(*AndroidHomeDirectory, SDKRelativeExePath)
1042   Если (!FPaths::FileExists(ADBPath))
1044     Вызывает ADBPath.Empty()
1047 Иначе
1049   Вызывает ADBPath.Empty()
1052 Если (AndroidAvdHomeDirectory.IsEmpty())
1054   Если (AndroidEmulatorHomeDirectory.IsEmpty())
1056     Если (AndroidUserHomeDirectory.IsEmpty())
1058       Записывает в AndroidUserHomeDirectory значение FPaths::Combine(FPlatformProcess::UserHomeDir(), TEXT(".android"))
1061     Записывает в AndroidEmulatorHomeDirectory значение MoveTemp(AndroidUserHomeDirectory)
1064   Записывает в AndroidAvdHomeDirectory значение FPaths::Combine(AndroidEmulatorHomeDirectory, TEXT("avd"))
1067 Записывает в AvdHomePath значение MoveTemp(AndroidAvdHomeDirectory)
1069 Вызывает DetectionThreadRunnable->UpdatePaths(ADBPath, AvdHomePath, GetPropCommand, bGetExtensionsViaSurfaceFlinger)
```

<a id="sym-932669"></a>

## FAndroidDeviceDetection::UpdateADBPath::__anon245bb7ba0802

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1000 · function

```
FAndroidDeviceDetection::UpdateADBPath::__anon245bb7ba0802(const FString& Line, const TCHAR* Key, FString& Value)
```

Лямбда AST · строки 1000–1012

```
999 Захват лямбды — []
1001 Если (Value.IsEmpty() && Line.StartsWith(FString::Printf(TEXT("export %s="), Key)))
1003   Объявляет — FString Directory;
1004   Вызывает Line.Split(TEXT("="), NULL, &Directory)
1005   Вызывает Directory.ReplaceInline(TEXT("\""), TEXT(""))
1006   Записывает в Value значение MoveTemp(Directory)
1007   Вызывает setenv(TCHAR_TO_ANSI(Key), TCHAR_TO_ANSI(*Value), 1)
1008   Возвращает true
1011 Возвращает false
```

<a id="sym-932670"></a>

## FAndroidDeviceDetection::ExportDeviceProfile

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1072 · function

```
void FAndroidDeviceDetection::ExportDeviceProfile(const FString & OutPath,const FString & DeviceName)
```

AST с фрагментами · строки 1072–1141

```
1075 Объявляет — FPIEPreviewDeviceSpecifications DeviceSpecs;
1077 Объявляет — bool bOpenGL3x = false;
1079 Объявляет — FScopeLock ExportLock(GetDeviceMapLock());
1081 Объявляет — const FAndroidDeviceInfo* DeviceInfo = GetDeviceMap().Find(DeviceName);
1082 Если (DeviceInfo == nullptr)
1084   Вызывает FMessageDialog::Open(EAppMsgType::Ok, EAppReturnType::Ok, LOCTEXT("loc_ExportError_Message", "Device disconnected!"), LOCTEXT("loc_ExportError_Title", "File export error."))
1085   Завершает вызов без значения
1089 Записывает в DeviceSpecs.DevicePlatform значение EPIEPreviewDeviceType::Android
1090 Записывает в DeviceSpecs.ResolutionX значение DeviceInfo->ResolutionX
1091 Записывает в DeviceSpecs.ResolutionY значение DeviceInfo->ResolutionY
1092 Записывает в DeviceSpecs.InsetsLeft значение DeviceInfo->InsetsLeft
1093 Записывает в DeviceSpecs.InsetsTop значение DeviceInfo->InsetsTop
1094 Записывает в DeviceSpecs.InsetsRight значение DeviceInfo->InsetsRight
1095 Записывает в DeviceSpecs.InsetsBottom значение DeviceInfo->InsetsBottom
1096 Записывает в DeviceSpecs.ResolutionYImmersiveMode значение 0
1097 Записывает в DeviceSpecs.PPI значение DeviceInfo->DeviceDPI
1098 Записывает в DeviceSpecs.ScaleFactors значение { 0.25f, 0.5f, 0.75f, 1.0f }
1101 Записывает в DeviceSpecs.AndroidProperties.Version значение ANDROID_DEVICE_PROPERTIES_VERSION
1102 Записывает в DeviceSpecs.AndroidProperties.AndroidVersion значение DeviceInfo->HumanAndroidVersion
1103 Записывает в DeviceSpecs.AndroidProperties.DeviceModel значение DeviceInfo->Model
1104 Записывает в DeviceSpecs.AndroidProperties.DeviceMake значение DeviceInfo->DeviceBrand
1105 Записывает в DeviceSpecs.AndroidProperties.GLVersion значение DeviceInfo->OpenGLVersionString
1106 Записывает в DeviceSpecs.AndroidProperties.GPUFamily значение DeviceInfo->GPUFamilyString
1107 Записывает в DeviceSpecs.AndroidProperties.VulkanVersion значение DeviceInfo->VulkanVersion
1108 Записывает в DeviceSpecs.AndroidProperties.Hardware значение DeviceInfo->Hardware
1109 Записывает в DeviceSpecs.AndroidProperties.DeviceBuildNumber значение DeviceInfo->BuildNumber
1112 Записывает в DeviceSpecs.AndroidProperties.TotalPhysicalGB значение FString::Printf(TEXT("%" UINT64_FMT),(((uint64)DeviceInfo->TotalPhysicalKB + 384 * 1024 - 1) / 1024 / 1024))
1114 Записывает в DeviceSpecs.AndroidProperties.UsingHoudini значение false
1115 Записывает в DeviceSpecs.AndroidProperties.VulkanAvailable значение !(DeviceInfo->VulkanVersion.IsEmpty() || DeviceInfo->VulkanVersion.Contains(TEXT("0.0.0")))
1118 Записывает в bOpenGL3x значение DeviceInfo->OpenGLVersionString.Contains(TEXT("OpenGL ES 3"))
1120 Если (!bOpenGL3x)
1122   Вызывает UE_LOGF(LogCore, Warning, "Cannot export device info, a minimum of OpenGL ES 3 is required.")
1123   Завершает вызов без значения
1128 Объявляет — TSharedPtr<FJsonObject> JsonObject = FJsonObjectConverter::UStructToJsonObject<FPIEPreviewDeviceSpecifications>(DeviceSpecs);
1131 Вызывает JsonObject->RemoveField(TEXT("IOSProperties"))
1132 Вызывает JsonObject->RemoveField(TEXT("switchProperties"))
1135 Объявляет — FString OutputString;
1136 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
1137 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
1140 Вызывает FFileHelper::SaveStringToFile(OutputString, *OutPath)
```

<a id="sym-932671"></a>

## FAndroidDeviceDetection::AddAndroidConfigExportSubMenus

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1167 · function

```
void FAndroidDeviceDetection::AddAndroidConfigExportSubMenus(FMenuBuilder & InMenuBuilder)
```

AST · строки 1167–1212

```
1169 Объявляет — TMap<FString, FAndroidDeviceInfo> AndroidDeviceMap;
1173 Объявляет — FCriticalSection* DeviceLock = GetDeviceMapLock();
1174 Объявляет — FScopeLock Lock(DeviceLock);
1175 Записывает в AndroidDeviceMap значение GetDeviceMap()
1178 Перебор — for (auto& Pair : AndroidDeviceMap)
1180   Объявляет — FAndroidDeviceInfo& DeviceInfo = Pair.Value;
1182   Объявляет — FString ModelName = DeviceInfo.Model + TEXT("[") + DeviceInfo.DeviceBrand + TEXT("]");
1185   Объявляет — auto LambdaSaveConfigFile = [DeviceName = Pair.Key, DefaultFileName = ModelName, this]() { TArray<FString> OutputFileName; FString DefaultFolder = FPaths::EngineContentDir() + TEXT("Editor/PIEPreviewDeviceSpecs/Android/"); bool bResult = FDesktopPlatformModule::Get()->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("PackagePluginDialogTitle", "Save platform configuration...").ToString(), DefaultFolder, DefaultFileName, TEXT("Json config file (*.json)|*.json"), 0, OutputFileName); if (bResult && OutputFileName.Num()) { ExportDeviceProfile(OutputFileName[0], DeviceName); } };
1205   Вызывает InMenuBuilder.AddMenuEntry( FText::FromString(ModelName), FText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset"), FUIAction(FExecuteAction::CreateLambda(LambdaSaveConfigFile)) )
```

<a id="sym-932672"></a>

## FAndroidDeviceDetection::AddAndroidConfigExportSubMenus::__anon245bb7ba0902

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1186 · function

```
FAndroidDeviceDetection::AddAndroidConfigExportSubMenus::__anon245bb7ba0902()
```

Лямбда AST · строки 1186–1203

```
1185 Захват лямбды — [DeviceName = Pair.Key, DefaultFileName = ModelName, this]
1187 Объявляет — TArray<FString> OutputFileName;
1188 Объявляет — FString DefaultFolder = FPaths::EngineContentDir() + TEXT("Editor/PIEPreviewDeviceSpecs/Android/");
1190 Объявляет — bool bResult = FDesktopPlatformModule::Get()->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("PackagePluginDialogTitle", "Save platform configuration...").ToString(), DefaultFolder, DefaultFileName, TEXT("Json config file (*.json)|*.json"), 0, OutputFileName);
1199 Если (bResult && OutputFileName.Num())
1201   Вызывает ExportDeviceProfile(OutputFileName[0], DeviceName)
```

<a id="sym-932673"></a>

## FAndroidDeviceDetection::AddAndroidConfigExportMenu

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1215 · function

```
void FAndroidDeviceDetection::AddAndroidConfigExportMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1215–1226

```
1217 Вызывает MenuBuilder.AddMenuSeparator()
1219 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("loc_AddAndroidConfigExportMenu", "Export device settings"), LOCTEXT("loc_tip_AddAndroidConfigExportMenu", "Export device settings to a Json file."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& Builder) { AddAndroidConfigExportSubMenus(Builder); }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.SaveAll") )
```

<a id="sym-932674"></a>

## FAndroidDeviceDetection::AddAndroidConfigExportMenu::__anon245bb7ba0a02

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1222 · function

```
FAndroidDeviceDetection::AddAndroidConfigExportMenu::__anon245bb7ba0a02(FMenuBuilder& Builder)
```

Лямбда AST · строки 1222–1222

```
1222 Захват лямбды — [this]
1222 Вызывает AddAndroidConfigExportSubMenus(Builder)
```

<a id="sym-932675"></a>

## FAndroidDeviceDetection::CreatePIEPreviewMenu

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1229 · function

```
void FAndroidDeviceDetection::CreatePIEPreviewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1229–1244

```
1232 Объявляет — bool bHasAndroidDevices = false;
1234 Объявляет — FCriticalSection* DeviceLock = GetDeviceMapLock();
1235 Объявляет — FScopeLock Lock(DeviceLock);
1236 Записывает в bHasAndroidDevices значение GetDeviceMap().Num() > 0
1240 Если (bHasAndroidDevices)
1242   Вызывает AddAndroidConfigExportMenu(MenuBuilder)
```

<a id="sym-932676"></a>

## FAndroidDeviceDetectionModule::~FAndroidDeviceDetectionModule

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1264 · function

```
FAndroidDeviceDetectionModule::~FAndroidDeviceDetectionModule()
```

AST · строки 1264–1271

```
1266 Перебор — for (auto It : AndroidDeviceDetectionSingletons)
1268   Операция — delete It.Value
1270 Вызывает AndroidDeviceDetectionSingletons.Empty()
```

<a id="sym-932677"></a>

## FAndroidDeviceDetectionModule::GetAndroidDeviceDetection

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1273 · function

```
IAndroidDeviceDetection * FAndroidDeviceDetectionModule::GetAndroidDeviceDetection(const TCHAR * OverridePlatformName)
```

AST · строки 1273–1282

```
1275 Объявляет — FString Key(OverridePlatformName);
1276 Объявляет — FAndroidDeviceDetection* Value = AndroidDeviceDetectionSingletons.FindRef(Key);
1277 Если (Value == nullptr)
1279   Записывает в Value значение AndroidDeviceDetectionSingletons.Add(Key, new FAndroidDeviceDetection())
1281 Возвращает Value
```

<a id="sym-932678"></a>

## IMPLEMENT_MODULE

Source/Developer/Android/AndroidDeviceDetection/Private/AndroidDeviceDetectionModule.cpp, строка 1289 · prototype

```
IMPLEMENT_MODULE(FAndroidDeviceDetectionModule,AndroidDeviceDetection)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-932679"></a>

## IAndroidDeviceDetection::Initialize

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetection.h, строка 91 · prototype

```
void IAndroidDeviceDetection::Initialize(const TCHAR * SDKDirectoryEnvVar,const TCHAR * SDKRelativeExePath,const TCHAR * GetPropCommand,bool bGetExtensionsViaSurfaceFlinger)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932680"></a>

## IAndroidDeviceDetection::GetDeviceMap

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetection.h, строка 92 · prototype

```
const TMap<FString,FAndroidDeviceInfo> & IAndroidDeviceDetection::GetDeviceMap()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932681"></a>

## IAndroidDeviceDetection::GetDeviceMapLock

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetection.h, строка 93 · prototype

```
FCriticalSection * IAndroidDeviceDetection::GetDeviceMapLock()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932682"></a>

## IAndroidDeviceDetection::UpdateADBPath

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetection.h, строка 94 · prototype

```
void IAndroidDeviceDetection::UpdateADBPath()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932683"></a>

## IAndroidDeviceDetection::GetADBPath

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetection.h, строка 95 · prototype

```
FString IAndroidDeviceDetection::GetADBPath()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932684"></a>

## IAndroidDeviceDetection::ExportDeviceProfile

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetection.h, строка 97 · prototype

```
void IAndroidDeviceDetection::ExportDeviceProfile(const FString & OutPath,const FString & DeviceName)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932685"></a>

## IAndroidDeviceDetection::~IAndroidDeviceDetection

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetection.h, строка 103 · prototype

```
IAndroidDeviceDetection::~IAndroidDeviceDetection()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-932686"></a>

## IAndroidDeviceDetectionModule::GetAndroidDeviceDetection

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetectionModule.h, строка 24 · prototype

```
IAndroidDeviceDetection * IAndroidDeviceDetectionModule::GetAndroidDeviceDetection(const TCHAR * AlternamePlatformName=TEXT (""))
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932687"></a>

## IAndroidDeviceDetectionModule::~IAndroidDeviceDetectionModule

Source/Developer/Android/AndroidDeviceDetection/Public/Interfaces/IAndroidDeviceDetectionModule.h, строка 31 · prototype

```
IAndroidDeviceDetectionModule::~IAndroidDeviceDetectionModule()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-932688"></a>

## SAndroidLicenseDialog::Construct

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.cpp, строка 33 · function

```
void SAndroidLicenseDialog::Construct(const FArguments & InArgs)
```

AST · строки 33–159

```
35 Записывает в bLicenseValid значение false
38 Объявляет — FString LicenseFilename = FPaths::EngineDir() + TEXT("Source/ThirdParty/Android/package.xml");
39 Объявляет — FString LicenseText = "Unable to read " + LicenseFilename;
42 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*LicenseFilename));
43 Если (FileReader)
46   Объявляет — uint32 BufferSize = IntCastChecked<uint32>(FileReader->TotalSize());
47   Объявляет — uint8* Buffer = (uint8*)FMemory::Malloc(BufferSize);
48   Вызывает FileReader->Serialize(Buffer, BufferSize)
50   Записывает в LicenseText значение "Invalid license!"
52   Объявляет — uint8 StartPattern[] = "<license id=\"android-sdk-license\" type=\"text\">";
53   Объявляет — int32 StartPatternLength = strlen((char *)StartPattern);
55   Объявляет — uint8* LicenseStart = Buffer;
56   Объявляет — uint8* BufferEnd = Buffer + BufferSize - StartPatternLength;
57   Цикл с условием — while (LicenseStart < BufferEnd)
59     Если (!memcmp(LicenseStart, StartPattern, StartPatternLength))
61       Выходит из ближайшего цикла или switch — break;
63     Операция — LicenseStart++
66   Если (LicenseStart < BufferEnd)
68     Обновляет LicenseStart операцией += с StartPatternLength
70     Объявляет — uint8 EndPattern[] = "</license>";
71     Объявляет — int32 EndPatternLength = strlen((char *)EndPattern);
73     Объявляет — uint8* LicenseEnd = LicenseStart;
74     Записывает в BufferEnd значение Buffer + BufferSize - EndPatternLength
75     Цикл с условием — while (LicenseEnd < BufferEnd)
77       Если (!memcmp(LicenseEnd, EndPattern, EndPatternLength))
79         Выходит из ближайшего цикла или switch — break;
81       Операция — LicenseEnd++
84     Если (LicenseEnd < BufferEnd)
86       Объявляет — int32 LicenseLength = IntCastChecked<int32>(LicenseEnd - LicenseStart);
89       Объявляет — const FUTF8ToTCHAR ConvertedString(reinterpret_cast<ANSICHAR*>(LicenseStart), LicenseLength);
90       Записывает в LicenseText значение FString::ConstructFromPtrSize(ConvertedString.Get(), ConvertedString.Length())
93       Вызывает FSHA1::HashBuffer(LicenseStart, LicenseLength, LicenseHash.Hash)
95       Записывает в bLicenseValid значение true
98   Вызывает FMemory::Free(Buffer)
101 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(ScrollBox, SScrollBox) .Style(FAppStyle::Get(), "ScrollBox") + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SRichTextBlock) .Text(FText::FromString(LicenseText)) .DecoratorStyleSet(&FAppStyle::Get()) .AutoWrapText(true) .Justification(ETextJustify::Left) ] ] ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20, 5, 20, 5) .AutoWidth() [ SNew(SButton) .IsEnabled(bLicenseValid) .OnClicked(this, &SAndroidLicenseDialog::OnAgree) [ SNew(STextBlock) .Text(LOCTEXT("AndroidLicenseAgreement_Agree", "Agree")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .Padding(20, 5, 20, 5) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SAndroidLicenseDialog::OnCancel) [ SNew(STextBlock) .Text(LOCTEXT("AndroidLicenseAgreement_Cancel", "Cancel")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
```

<a id="sym-932689"></a>

## GetLicensePath

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.cpp, строка 161 · function

```
FString GetLicensePath()
```

AST · строки 161–184

```
163 Объявляет — auto &AndroidDeviceDetection = FModuleManager::LoadModuleChecked<IAndroidDeviceDetectionModule>("AndroidDeviceDetection");
164 Объявляет — IAndroidDeviceDetection* DeviceDetection = AndroidDeviceDetection.GetAndroidDeviceDetection();
165 Объявляет — FString ADBPath = DeviceDetection->GetADBPath();
167 Если (!FPaths::FileExists(ADBPath))
169   Возвращает TEXT("")
173 Объявляет — FString PlatformToolsPath;
174 Объявляет — FString Filename;
175 Объявляет — FString Extension;
176 Вызывает FPaths::Split(ADBPath, PlatformToolsPath, Filename, Extension)
179 Вызывает FPaths::NormalizeDirectoryName(PlatformToolsPath)
180 Объявляет — FString LicensePath = PlatformToolsPath + "/../licenses";
181 Вызывает FPaths::CollapseRelativeDirectories(LicensePath)
183 Возвращает LicensePath
```

<a id="sym-932690"></a>

## SAndroidLicenseDialog::HasLicense

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.cpp, строка 186 · function

```
bool SAndroidLicenseDialog::HasLicense()
```

AST · строки 186–226

```
188 Объявляет — FString LicensePath = GetLicensePath();
190 Если (LicensePath.IsEmpty())
192   Возвращает false
196 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
197 Если (!PlatformFile.DirectoryExists(*LicensePath))
199   Возвращает false
203 Объявляет — FString LicenseFilename = LicensePath + "/android-sdk-license";
204 Если (!PlatformFile.FileExists(*LicenseFilename))
206   Возвращает false
210 Объявляет — FString FileData = "";
211 Вызывает FFileHelper::LoadFileToString(FileData, *LicenseFilename)
212 Объявляет — TArray<FString> lines;
213 Объявляет — int32 lineCount = FileData.ParseIntoArray(lines, TEXT("\n"), true);
215 Объявляет — FString LicenseString = LicenseHash.ToString().ToLower();
216 Перебор — for (FString &line : lines)
218   Если (line.TrimStartAndEnd().Equals(LicenseString))
220     Возвращает true
225 Возвращает false
```

<a id="sym-932691"></a>

## SAndroidLicenseDialog::SetLicenseAcceptedCallback

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.cpp, строка 228 · function

```
void SAndroidLicenseDialog::SetLicenseAcceptedCallback(const FSimpleDelegate & InOnLicenseAccepted)
```

Выполняет присваивание OnLicenseAccepted из InOnLicenseAccepted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–231

```
230 Записывает в OnLicenseAccepted значение InOnLicenseAccepted
```

<a id="sym-932692"></a>

## SAndroidLicenseDialog::OnAgree

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.cpp, строка 233 · function

```
FReply SAndroidLicenseDialog::OnAgree()
```

AST · строки 233–266

```
235 Объявляет — FString LicensePath = GetLicensePath();
237 Если (!LicensePath.IsEmpty())
240   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
241   Если (!PlatformFile.DirectoryExists(*LicensePath))
243     Вызывает PlatformFile.CreateDirectory(*LicensePath)
246   Объявляет — FString LicenseFilename = LicensePath + "/android-sdk-license";
247   Объявляет — IFileHandle* FileHandle = PlatformFile.OpenWrite(*LicenseFilename);
248   Если (FileHandle)
250     Объявляет — FString HashText = TEXT("\015\012") + LicenseHash.ToString().ToLower();
251     Вызывает FileHandle->Write((const uint8*)TCHAR_TO_ANSI(*HashText), HashText.Len())
252     Операция — delete FileHandle
254   Иначе
256     Объявляет — FText ErrorText = FText::Format(LOCTEXT("CouldntWriteLicense", "Couldn't write license file {0}. Make sure you have the permissions to modify the file and try again."), FText::FromString(LicenseFilename));
257     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ErrorText.ToString(), TEXT("Error"))
261 Вызывает OnLicenseAccepted.ExecuteIfBound()
263 Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared()).ToSharedRef();
264 Вызывает FSlateApplication::Get().RequestDestroyWindow(ParentWindow)
265 Возвращает FReply::Handled()
```

<a id="sym-932693"></a>

## SAndroidLicenseDialog::OnCancel

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.cpp, строка 268 · function

```
FReply SAndroidLicenseDialog::OnCancel()
```

AST · строки 268–273

```
270 Объявляет — TSharedRef<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared()).ToSharedRef();
271 Вызывает FSlateApplication::Get().RequestDestroyWindow(ParentWindow)
272 Возвращает FReply::Handled()
```

<a id="sym-932694"></a>

## SAndroidLicenseDialog::SLATE_BEGIN_ARGS

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.h, строка 19 · function

```
SAndroidLicenseDialog::SLATE_BEGIN_ARGS(SAndroidLicenseDialog)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-932695"></a>

## SAndroidLicenseDialog::SLATE_END_ARGS

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.h, строка 21 · prototype

```
SAndroidLicenseDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-932696"></a>

## SAndroidLicenseDialog::HasLicense

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.h, строка 28 · prototype

```
bool SAndroidLicenseDialog::HasLicense()
```

[Разбор связанной реализации](symbols-0933.md#sym-932690)

<a id="sym-932697"></a>

## SAndroidLicenseDialog::SetLicenseAcceptedCallback

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.h, строка 30 · prototype

```
void SAndroidLicenseDialog::SetLicenseAcceptedCallback(const FSimpleDelegate & InOnLicenseAccepted)
```

[Разбор связанной реализации](symbols-0933.md#sym-932691)

<a id="sym-932698"></a>

## SAndroidLicenseDialog::OnAgree

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.h, строка 35 · prototype

```
FReply SAndroidLicenseDialog::OnAgree()
```

[Разбор связанной реализации](symbols-0933.md#sym-932692)

<a id="sym-932699"></a>

## SAndroidLicenseDialog::OnCancel

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidLicenseDialog.h, строка 36 · prototype

```
FReply SAndroidLicenseDialog::OnCancel()
```

[Разбор связанной реализации](symbols-0933.md#sym-932693)

<a id="sym-932700"></a>

## FAndroidPlatformEditorModule::StartupModule

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidPlatformEditorModule.cpp, строка 35 · function

```
void FAndroidPlatformEditorModule::StartupModule()
```

AST · строки 35–144

```
38 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
39 Вызывает PropertyModule.RegisterCustomClassLayout( UAndroidRuntimeSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FAndroidTargetSettingsCustomization::MakeInstance) )
44 Вызывает PropertyModule.RegisterCustomClassLayout( UAndroidSDKSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FAndroidSDKSettingsCustomization::MakeInstance) )
49 Объявляет — FOnUpdateMaterialShaderQuality UpdateMaterials = FOnUpdateMaterialShaderQuality::CreateLambda([]() { FGlobalComponentRecreateRenderStateContext Recreate; FlushRenderingCommands(); UMaterial::AllMaterialsCacheResourceShadersForRendering(); UMaterialInstance::AllMaterialsCacheResourceShadersForRendering(); });
57 Вызывает PropertyModule.RegisterCustomClassLayout( UShaderPlatformQualitySettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialShaderQualitySettingsCustomization::MakeInstance, UpdateMaterials) )
62 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
65 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
67 Если (SettingsModule != nullptr)
69   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "Android", LOCTEXT("RuntimeSettingsName", "Android"), LOCTEXT("RuntimeSettingsDescription", "Project settings for Android apps"), GetMutableDefault<UAndroidRuntimeSettings>() )
75   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "AndroidSDK", LOCTEXT("SDKSettingsName", "Android SDK"), LOCTEXT("SDKSettingsDescription", "Settings for Android SDK (for all projects)"), GetMutableDefault<UAndroidSDKSettings>() )
82   Объявляет — static FName NAME_GLSL_ES3_1_ANDROID(TEXT("GLSL_ES3_1_ANDROID"));
83   Объявляет — UShaderPlatformQualitySettings* AndroidMaterialQualitySettings = UMaterialShaderQualitySettings::Get()->GetShaderPlatformQualitySettings(NAME_GLSL_ES3_1_ANDROID);
84   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "AndroidOpenGLMobileQuality", LOCTEXT("AndroidOpenGLMobileQualitySettingsName", "Android Material Quality - OpenGL Mobile"), LOCTEXT("AndroidOpenGLMobileQualitySettingsDescription", "Settings for Android OpenGL Mobile material quality"), AndroidMaterialQualitySettings )
91   Объявляет — static FName NAME_SF_VULKAN_ES31_ANDROID(TEXT("SF_VULKAN_ES31_ANDROID"));
92   Объявляет — UShaderPlatformQualitySettings* AndroidMaterialQualitySettings = UMaterialShaderQualitySettings::Get()->GetShaderPlatformQualitySettings(NAME_SF_VULKAN_ES31_ANDROID);
93   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "AndroidVulkanQuality", LOCTEXT("AndroidVulkanQualitySettingsName", "Android Material Quality - Vulkan"), LOCTEXT("AndroidVulkanQualitySettingsDescription", "Settings for Android Vulkan material quality"), AndroidMaterialQualitySettings )
100   Объявляет — static FName NAME_SF_VULKAN_SM5_ANDROID(TEXT("SF_VULKAN_SM5_ANDROID"));
101   Объявляет — UShaderPlatformQualitySettings* AndroidMaterialQualitySettings = UMaterialShaderQualitySettings::Get()->GetShaderPlatformQualitySettings(NAME_SF_VULKAN_SM5_ANDROID);
102   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "AndroidVulkanSM5Quality", LOCTEXT("AndroidVulkanSM5QualitySettingsName", "Android SM5 Material Quality - Vulkan"), LOCTEXT("AndroidVulkanSM5QualitySettingsDescription", "Settings for Android Vulkan SM5 material quality"), AndroidMaterialQualitySettings )
112 Объявляет — auto AndroidRuntimeSettings = GetMutableDefault<UAndroidRuntimeSettings>();
113 Если (AndroidRuntimeSettings)
115   Вызывает AndroidRuntimeSettings->OnPropertyChanged.AddLambda([this, AndroidRuntimeSettings](struct FPropertyChangedEvent& PropertyChangedEvent) { if (PropertyChangedEvent.Property != nullptr) { if (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bBuildForES31) && AndroidRuntimeSettings->bBuildForES31 == false) { FCoreDelegates::OnFeatureLevelDisabled.Broadcast(ERHIFeatureLevel::ES3_1, FName()); return; } if (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bSupportsVulkan) && AndroidRuntimeSettings->bSupportsVulkan == false) { FCoreDelegates::OnFeatureLevelDisabled.Broadcast(ERHIFeatureLevel::ES3_1, LegacyShaderPlatformToShaderFormat(SP_VULKAN_ES3_1_ANDROID)); return; } } })
138 Объявляет — auto &TargetPlatformManagerModule = FModuleManager::LoadModuleChecked<ITargetPlatformManagerModule>("TargetPlatform");
139 Объявляет — UAndroidSDKSettings * settings = GetMutableDefault<UAndroidSDKSettings>();
140 Вызывает settings->SetTargetModule(&TargetPlatformManagerModule)
141 Объявляет — auto &AndroidDeviceDetection = FModuleManager::LoadModuleChecked<IAndroidDeviceDetectionModule>("AndroidDeviceDetection");
142 Вызывает settings->SetDeviceDetection(AndroidDeviceDetection.GetAndroidDeviceDetection())
143 Вызывает settings->UpdateTargetModulePaths()
```

<a id="sym-932701"></a>

## FAndroidPlatformEditorModule::StartupModule::__anon331ae7940102

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidPlatformEditorModule.cpp, строка 50 · function

```
FAndroidPlatformEditorModule::StartupModule::__anon331ae7940102()
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — []
51 Объявляет — FGlobalComponentRecreateRenderStateContext Recreate;
52 Вызывает FlushRenderingCommands()
53 Вызывает UMaterial::AllMaterialsCacheResourceShadersForRendering()
54 Вызывает UMaterialInstance::AllMaterialsCacheResourceShadersForRendering()
```

<a id="sym-932702"></a>

## FAndroidPlatformEditorModule::StartupModule::__anon331ae7940202

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidPlatformEditorModule.cpp, строка 116 · function

```
FAndroidPlatformEditorModule::StartupModule::__anon331ae7940202(struct FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 116–134

```
115 Захват лямбды — [this, AndroidRuntimeSettings]
117 Если (PropertyChangedEvent.Property != nullptr)
119   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bBuildForES31) && AndroidRuntimeSettings->bBuildForES31 == false)
122     Вызывает FCoreDelegates::OnFeatureLevelDisabled.Broadcast(ERHIFeatureLevel::ES3_1, FName())
123     Завершает вызов без значения
126   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bSupportsVulkan) && AndroidRuntimeSettings->bSupportsVulkan == false)
129     Вызывает FCoreDelegates::OnFeatureLevelDisabled.Broadcast(ERHIFeatureLevel::ES3_1, LegacyShaderPlatformToShaderFormat(SP_VULKAN_ES3_1_ANDROID))
130     Завершает вызов без значения
```

<a id="sym-932703"></a>

## FAndroidPlatformEditorModule::ShutdownModule

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidPlatformEditorModule.cpp, строка 146 · function

```
void FAndroidPlatformEditorModule::ShutdownModule()
```

AST · строки 146–157

```
148 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
150 Если (SettingsModule != nullptr)
152   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "Android")
153   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "AndroidSDK")
154   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "AndroidES31Quality")
155   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "AndroidVulkanQuality")
```

<a id="sym-932704"></a>

## IMPLEMENT_MODULE

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidPlatformEditorModule.cpp, строка 161 · prototype

```
IMPLEMENT_MODULE(FAndroidPlatformEditorModule,AndroidPlatformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-932705"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(AndroidSDKSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-932706"></a>

## UAndroidSDKSettings::UAndroidSDKSettings

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.cpp, строка 14 · function

```
UAndroidSDKSettings::UAndroidSDKSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-932707"></a>

## UAndroidSDKSettings::PostEditChangeProperty

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.cpp, строка 21 · function

```
void UAndroidSDKSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–25

```
23 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
24 Вызывает UpdateTargetModulePaths()
```

<a id="sym-932708"></a>

## UAndroidSDKSettings::SetTargetModule

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.cpp, строка 27 · function

```
void UAndroidSDKSettings::SetTargetModule(ITargetPlatformManagerModule * InTargetManagerModule)
```

Выполняет присваивание TargetManagerModule из InTargetManagerModule. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в TargetManagerModule значение InTargetManagerModule
```

<a id="sym-932709"></a>

## UAndroidSDKSettings::SetDeviceDetection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.cpp, строка 32 · function

```
void UAndroidSDKSettings::SetDeviceDetection(IAndroidDeviceDetection * InAndroidDeviceDetection)
```

Выполняет присваивание AndroidDeviceDetection из InAndroidDeviceDetection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в AndroidDeviceDetection значение InAndroidDeviceDetection
```

<a id="sym-932710"></a>

## UAndroidSDKSettings::UpdateTargetModulePaths

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.cpp, строка 37 · function

```
void UAndroidSDKSettings::UpdateTargetModulePaths()
```

AST · строки 37–70

```
39 Объявляет — TArray<FString> Keys;
40 Объявляет — TArray<FString> Values;
42 Если (!SDKPath.Path.IsEmpty())
44   Вызывает FPaths::NormalizeFilename(SDKPath.Path)
45   Вызывает Keys.Add(TEXT("ANDROID_HOME"))
46   Вызывает Values.Add(SDKPath.Path)
49 Если (!NDKPath.Path.IsEmpty())
51   Вызывает FPaths::NormalizeFilename(NDKPath.Path)
52   Вызывает Keys.Add(TEXT("NDKROOT"))
53   Вызывает Values.Add(NDKPath.Path)
56 Если (!JavaPath.Path.IsEmpty())
58   Вызывает FPaths::NormalizeFilename(JavaPath.Path)
59   Вызывает Keys.Add(TEXT("JAVA_HOME"))
60   Вызывает Values.Add(JavaPath.Path)
63 Вызывает SaveConfig()
65 Если (Keys.Num() != 0)
67   Вызывает TargetManagerModule->SetupEnvironmentVariables(Keys, Values)
68   Вызывает AndroidDeviceDetection->UpdateADBPath()
```

<a id="sym-932711"></a>

## UAndroidSDKSettings::PostEditChangeProperty

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.h, строка 48 · prototype

```
UE_API void UAndroidSDKSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0933.md#sym-932707)

Комментарий исходника

```
UObject interface
```

<a id="sym-932712"></a>

## UAndroidSDKSettings::SetTargetModule

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.h, строка 50 · prototype

```
UE_API void UAndroidSDKSettings::SetTargetModule(ITargetPlatformManagerModule * TargetManagerModule)
```

[Разбор связанной реализации](symbols-0933.md#sym-932708)

Комментарий исходника

```
End of UObject interface
```

<a id="sym-932713"></a>

## UAndroidSDKSettings::SetDeviceDetection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.h, строка 51 · prototype

```
UE_API void UAndroidSDKSettings::SetDeviceDetection(IAndroidDeviceDetection * AndroidDeviceDetection)
```

[Разбор связанной реализации](symbols-0933.md#sym-932709)

<a id="sym-932714"></a>

## UAndroidSDKSettings::UpdateTargetModulePaths

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettings.h, строка 52 · prototype

```
UE_API void UAndroidSDKSettings::UpdateTargetModulePaths()
```

[Разбор связанной реализации](symbols-0933.md#sym-932710)

<a id="sym-932715"></a>

## FAndroidSDKSettingsCustomization::MakeInstance

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettingsCustomization.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FAndroidSDKSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAndroidSDKSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FAndroidSDKSettingsCustomization)
```

<a id="sym-932716"></a>

## FAndroidSDKSettingsCustomization::FAndroidSDKSettingsCustomization

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettingsCustomization.cpp, строка 24 · function

```
FAndroidSDKSettingsCustomization::FAndroidSDKSettingsCustomization()
```

AST · строки 24–27

```
26 Записывает в TargetPlatformManagerModule значение &FModuleManager::LoadModuleChecked<ITargetPlatformManagerModule>("TargetPlatform")
```

<a id="sym-932717"></a>

## FAndroidSDKSettingsCustomization::CustomizeDetails

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettingsCustomization.cpp, строка 29 · function

```
void FAndroidSDKSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 29–33

```
31 Записывает в SavedLayoutBuilder значение &DetailLayout
32 Вызывает BuildSDKPathSection(DetailLayout)
```

<a id="sym-932718"></a>

## FAndroidSDKSettingsCustomization::BuildSDKPathSection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettingsCustomization.cpp, строка 36 · function

```
void FAndroidSDKSettingsCustomization::BuildSDKPathSection(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-932719"></a>

## FAndroidSDKSettingsCustomization::MakeInstance

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettingsCustomization.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FAndroidSDKSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0933.md#sym-932715)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-932720"></a>

## FAndroidSDKSettingsCustomization::CustomizeDetails

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettingsCustomization.h, строка 21 · prototype

```
void FAndroidSDKSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0933.md#sym-932717)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-932721"></a>

## FAndroidSDKSettingsCustomization::FAndroidSDKSettingsCustomization

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettingsCustomization.h, строка 25 · prototype

```
FAndroidSDKSettingsCustomization::FAndroidSDKSettingsCustomization()
```

[Разбор связанной реализации](symbols-0933.md#sym-932716)

<a id="sym-932722"></a>

## FAndroidSDKSettingsCustomization::BuildSDKPathSection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidSDKSettingsCustomization.h, строка 27 · prototype

```
void FAndroidSDKSettingsCustomization::BuildSDKPathSection(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0933.md#sym-932718)

<a id="sym-932723"></a>

## FAndroidTargetSettingsCustomization::MakeInstance

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 50 · function

```
TSharedRef<IDetailCustomization> FAndroidTargetSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAndroidTargetSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает MakeShareable(new FAndroidTargetSettingsCustomization)
```

<a id="sym-932724"></a>

## FAndroidTargetSettingsCustomization::FAndroidTargetSettingsCustomization

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 55 · function

```
FAndroidTargetSettingsCustomization::FAndroidTargetSettingsCustomization()
```

AST · строки 55–77

```
56 Инициализирует — : LastLicenseChecktime(-1.0) , AndroidRelativePath(TEXT("")) , EngineAndroidPath(FPaths::EngineDir() + TEXT("Build/Android/Java")) , GameAndroidPath(FPaths::ProjectDir() + TEXT("Build/Android")) , EngineGooglePlayAppIDPath(EngineAndroidPath / TEXT("res") / TEXT("values") / TEXT("GooglePlayAppID.xml")) , GameGooglePlayAppIDPath(GameAndroidPath / TEXT("res") / TEXT("values") / TEXT("GooglePlayAppID.xml")) , EngineProguardPath(EngineAndroidPath / TEXT("proguard-project.txt")) , GameProguardPath(GameAndroidPath / TEXT("proguard-project.txt")) , EngineProjectPropertiesPath(EngineAndroidPath / TEXT("project.properties")) , GameProjectPropertiesPath(GameAndroidPath / TEXT("project.properties"))
67 Вызывает IconNames.Emplace(TEXT("res/drawable/icon.png"), LOCTEXT("SettingsIcon", "Icon"), FText::GetEmpty(), 48, 48, FPlatformIconInfo::Required)
68 Вызывает IconNames.Emplace(TEXT("res/drawable-ldpi/icon.png"), LOCTEXT("SettingsIcon_LDPI", "LDPI Icon"), FText::GetEmpty(), 36, 36, FPlatformIconInfo::Required)
69 Вызывает IconNames.Emplace(TEXT("res/drawable-mdpi/icon.png"), LOCTEXT("SettingsIcon_MDPI", "MDPI Icon"), FText::GetEmpty(), 48, 48, FPlatformIconInfo::Required)
70 Вызывает IconNames.Emplace(TEXT("res/drawable-hdpi/icon.png"), LOCTEXT("SettingsIcon_HDPI", "HDPI Icon"), FText::GetEmpty(), 72, 72, FPlatformIconInfo::Required)
71 Вызывает IconNames.Emplace(TEXT("res/drawable-xhdpi/icon.png"), LOCTEXT("SettingsIcon_XHDPI", "XHDPI Icon"), FText::GetEmpty(), 96, 96, FPlatformIconInfo::Required)
73 Вызывает LaunchImageNames.Emplace(TEXT("res/drawable/downloadimagev.png"), LOCTEXT("SettingsIcon_DownloadImageV", "Download Background Vertical Image"), FText::GetEmpty(), 720, 1280, FPlatformIconInfo::Required)
74 Вызывает LaunchImageNames.Emplace(TEXT("res/drawable/downloadimageh.png"), LOCTEXT("SettingsIcon_DownloadImageH", "Download Background Horizontal Image"), FText::GetEmpty(), 1280, 720, FPlatformIconInfo::Required)
75 Вызывает LaunchImageNames.Emplace(TEXT("res/drawable/splashscreen_portrait.png"), LOCTEXT("LaunchImage_Portrait", "Launch Portrait"), FText::GetEmpty(), 360, 640, FPlatformIconInfo::Required)
76 Вызывает LaunchImageNames.Emplace(TEXT("res/drawable/splashscreen_landscape.png"), LOCTEXT("LaunchImage_Landscape", "Launch Landscape"), FText::GetEmpty(), 640, 360, FPlatformIconInfo::Required)
```

<a id="sym-932725"></a>

## FAndroidTargetSettingsCustomization::CustomizeDetails

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 79 · function

```
void FAndroidTargetSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 79–89

```
81 Записывает в SavedLayoutBuilder значение &DetailLayout
83 Вызывает BuildAppManifestSection(DetailLayout)
84 Вызывает BuildIconSection(DetailLayout)
85 Вызывает BuildLaunchImageSection(DetailLayout)
86 Вызывает AudioPluginWidgetManager.BuildAudioCategory(DetailLayout, FString(TEXT("Android")))
88 Вызывает UE::ShaderPlatformConfigEditor::AddShaderPlatformConfigsFromSettingsModule(DetailLayout, "AndroidTargetPlatformSettings")
```

<a id="sym-932726"></a>

## OnBrowserLinkClicked

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 91 · function

```
void OnBrowserLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 91–99

```
93 Объявляет — const FString* URL = Metadata.Find(TEXT("href"));
95 Если (URL)
97   Вызывает FPlatformProcess::LaunchURL(**URL, nullptr, nullptr)
```

<a id="sym-932727"></a>

## FAndroidTargetSettingsCustomization::BuildAppManifestSection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 102 · function

```
void FAndroidTargetSettingsCustomization::BuildAppManifestSection(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 102–318

```
105 Объявляет — IDetailCategoryBuilder& APKPackagingCategory = DetailLayout.EditCategory(TEXT("APK Packaging"));
106 Объявляет — IDetailCategoryBuilder& BuildCategory = DetailLayout.EditCategory(TEXT("Build"));
107 Объявляет — IDetailCategoryBuilder& AdvancedBuildCategory = DetailLayout.EditCategory(TEXT("AdvancedBuild"));
108 Вызывает AdvancedBuildCategory.InitiallyCollapsed(true)
109 Объявляет — IDetailCategoryBuilder& SDKConfigCategory = DetailLayout.EditCategory(TEXT("Project SDK Override"));
110 Вызывает SDKConfigCategory.InitiallyCollapsed(true)
111 Объявляет — IDetailCategoryBuilder& DebugSigningCategory = DetailLayout.EditCategory(TEXT("DebugSigning"));
112 Вызывает DebugSigningCategory.InitiallyCollapsed(true)
114 Объявляет — IDetailCategoryBuilder& DistributionSigningCategory = DetailLayout.EditCategory(TEXT("DistributionSigning"));
116 Объявляет — TSharedRef<SPlatformSetupMessage> PlatformSetupMessage = SNew(SPlatformSetupMessage, GameProjectPropertiesPath) .PlatformName(LOCTEXT("AndroidPlatformName", "Android")) .OnSetupClicked(this, &FAndroidTargetSettingsCustomization::CopySetupFilesIntoProject);
120 Записывает в SetupForPlatformAttribute значение PlatformSetupMessage->GetReadyToGoAttribute()
122 Операция — APKPackagingCategory.AddCustomRow(LOCTEXT("Warning", "Warning"), false) .WholeRowWidget [ PlatformSetupMessage ]
128 Операция — APKPackagingCategory.AddCustomRow(LOCTEXT("UpgradeInfo", "Upgrade Info"), false) .WholeRowWidget [ SNew(SBorder) .Padding(1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(10, 10, 10, 10)) .FillWidth(1.0f) [ SNew(SRichTextBlock) .Text(LOCTEXT("UpgradeInfoMessage", "<RichTextBlock.TextHighlight>Note to users from 4.6 or earlier</>: We now <RichTextBlock.TextHighlight>GENERATE</> an AndroidManifest.xml when building, so if you have customized your .xml file, you will need to put all of your changes into the below settings. Note that we don't touch your AndroidManifest.xml that is in your project directory.\nAdditionally, we no longer use SigningConfig.xml, the settings are now set in the Distribution Signing section.\n\n<RichTextBlock.TextHighlight>NOTE</>: You must accept the SDK license agreement (click on button below) to use Gradle if it isn't grayed out.")) .TextStyle(FAppStyle::Get(), "MessageLog") .DecoratorStyleSet(&FAppStyle::Get()) .AutoWrapText(true) + SRichTextBlock::HyperlinkDecorator(TEXT("browser"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnBrowserLinkClicked)) ] ] ]
149 Операция — APKPackagingCategory.AddCustomRow(LOCTEXT("AndroidSDKLicenses", "Android SDK Licenses"), false) .WholeRowWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 5, 5, 5)) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &FAndroidTargetSettingsCustomization::OnAcceptSDKLicenseClicked) .IsEnabled(this, &FAndroidTargetSettingsCustomization::IsLicenseInvalid) [ SNew(STextBlock) .Text(LOCTEXT("AcceptSDKLicense", "Accept SDK License")) ] ] ]
169 Операция — APKPackagingCategory.AddCustomRow(LOCTEXT("BuildFolderLabel", "Build Folder"), false) .IsEnabled(SetupForPlatformAttribute) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("BuildFolderLabel", "Build Folder")) .Font(DetailLayout.GetDetailFont()) ] ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("OpenBuildFolderButton", "Open Build Folder")) .ToolTipText(LOCTEXT("OpenManifestFolderButton_Tooltip", "Opens the folder containing the build files in Explorer or Finder (it's recommended you check these in to revision control to share with your team)")) .OnClicked(this, &FAndroidTargetSettingsCustomization::OpenBuildFolder) ] ]
196 Операция — SDKConfigCategory.AddCustomRow(LOCTEXT("SDKConfigInfo", "SDK Config Info"), false) .WholeRowWidget [ SNew(SBorder) .Padding(1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(10, 10, 10, 10)) .FillWidth(1.0f) [ SNew(SRichTextBlock) .Text(LOCTEXT("SDKConfigMessage", "Leave these fields blank to use global Android SDK project settings. Changing these settings will only affect this project.")) .TextStyle(FAppStyle::Get(), "MessageLog") .DecoratorStyleSet(&FAppStyle::Get()) .AutoWrapText(true) ] ] ]
216 Объявляет — TSharedRef<IPropertyHandle> SDKAPILevelOverrideProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, SDKAPILevelOverride));
217 Вызывает SDKConfigCategory.AddProperty(SDKAPILevelOverrideProperty)
219 Объявляет — TSharedRef<IPropertyHandle> NDKAPILevelOverrideProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, NDKAPILevelOverride));
220 Вызывает SDKConfigCategory.AddProperty(NDKAPILevelOverrideProperty)
223 Операция — DistributionSigningCategory.AddCustomRow(LOCTEXT("SigningHyperlink", "Signing Hyperlink"), false) .WholeRowWidget [ SNew(SBox) .HAlign(HAlign_Center) [ SNew(SHyperlinkLaunchURL, TEXT("http://developer.android.com/tools/publishing/app-signing.html#releasemode")) .Text(LOCTEXT("AndroidDeveloperSigningPage", "Android Developer page on Signing for Distribution")) .ToolTipText(LOCTEXT("AndroidDeveloperSigningPageTooltip", "Opens a page that discusses the signing using keytool")) ] ]
236 Объявляет — IDetailCategoryBuilder& GooglePlayCategory = DetailLayout.EditCategory(TEXT("GooglePlayServices"));
238 Объявляет — TSharedRef<SPlatformSetupMessage> GooglePlaySetupMessage = SNew(SPlatformSetupMessage, GameGooglePlayAppIDPath) .PlatformName(LOCTEXT("GooglePlayPlatformName", "Google Play services")) .OnSetupClicked(this, &FAndroidTargetSettingsCustomization::CopyGooglePlayAppIDFileIntoProject);
242 Записывает в SetupForGooglePlayAttribute значение GooglePlaySetupMessage->GetReadyToGoAttribute()
244 Операция — GooglePlayCategory.AddCustomRow(LOCTEXT("Warning", "Warning"), false) .WholeRowWidget [ GooglePlaySetupMessage ]
250 Операция — GooglePlayCategory.AddCustomRow(LOCTEXT("AppIDHyperlink", "App ID Hyperlink"), false) .WholeRowWidget [ SNew(SBox) .HAlign(HAlign_Center) [ SNew(SHyperlinkLaunchURL, TEXT("http://developer.android.com/google/index.html")) .Text(LOCTEXT("GooglePlayDeveloperPage", "Android Developer Page on Google Play services")) .ToolTipText(LOCTEXT("GooglePlayDeveloperPageTooltip", "Opens a page that discusses Google Play services")) ] ]
262 Объявляет — TSharedRef<IPropertyHandle> EnabledProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bEnableGooglePlaySupport));
263 Вызывает GooglePlayCategory.AddProperty(EnabledProperty) .EditCondition(SetupForGooglePlayAttribute, NULL)
266 Объявляет — TSharedRef<IPropertyHandle> AppIDProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, GamesAppID));
267 Вызывает AppIDProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FAndroidTargetSettingsCustomization::OnAppIDModified))
268 Вызывает GooglePlayCategory.AddProperty(AppIDProperty) .EditCondition(SetupForGooglePlayAttribute, NULL)
271 Объявляет — TSharedRef<IPropertyHandle> SupportAdMobProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, bSupportAdMob));
272 Вызывает GooglePlayCategory.AddProperty(SupportAdMobProperty) .EditCondition(SetupForGooglePlayAttribute, NULL)
275 Объявляет — TSharedRef<IPropertyHandle> AdMobAppIDProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, AdMobAppID));
276 Вызывает GooglePlayCategory.AddProperty(AdMobAppIDProperty)
278 Объявляет — TSharedRef<IPropertyHandle> TagForChildDirectedTreatmentProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, TagForChildDirectedTreatment));
279 Вызывает GooglePlayCategory.AddProperty(TagForChildDirectedTreatmentProperty)
281 Объявляет — TSharedRef<IPropertyHandle> TagForUnderAgeOfConsentProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, TagForUnderAgeOfConsent));
282 Вызывает GooglePlayCategory.AddProperty(TagForUnderAgeOfConsentProperty)
284 Объявляет — TSharedRef<IPropertyHandle> MaxAdContentRatingProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, MaxAdContentRating));
285 Вызывает GooglePlayCategory.AddProperty(MaxAdContentRatingProperty)
287 Объявляет — TSharedRef<IPropertyHandle> AdMobAdUnitIDProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, AdMobAdUnitID));
288 Вызывает AdMobAdUnitIDProperty->MarkHiddenByCustomization()
290 Объявляет — TSharedRef<IPropertyHandle> AdMobAdUnitIDsProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, AdMobAdUnitIDs));
291 Вызывает GooglePlayCategory.AddProperty(AdMobAdUnitIDsProperty) .EditCondition(SetupForGooglePlayAttribute, NULL)
294 Объявляет — TSharedRef<IPropertyHandle> GooglePlayLicenseKeyProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, GooglePlayLicenseKey));
295 Вызывает GooglePlayCategory.AddProperty(GooglePlayLicenseKeyProperty) .EditCondition(SetupForGooglePlayAttribute, NULL)
298 Операция — #define SETUP_ANDROIDARCH_PROP(ArchFragment, PropName, Category, Tip) \ { \ TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, PropName)); \ Category.AddProperty(PropertyHandle) \ .IsEnabled(FInstalledPlatformInfo::Get().IsValidPlatformArchitecture(TEXT("Android"), ArchFragment)) \ .ToolTip(FInstalledPlatformInfo::Get().IsValidPlatformArchitecture(TEXT("Android"), ArchFragment) ? Tip : FAndroidTargetSettingsCustomizationConstants::DisabledTip); \ }
306 Операция — #define SETUP_SOURCEONLY_PROP(PropName, Category, Tip) \ { \ TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAndroidRuntimeSettings, PropName)); \ Category.AddProperty(PropertyHandle) \ .IsEnabled(FEngineBuildSettings::IsSourceDistribution()) \ .ToolTip(FEngineBuildSettings::IsSourceDistribution() ? Tip : FAndroidTargetSettingsCustomizationConstants::DisabledTip); \ }
313 Вызывает SETUP_ANDROIDARCH_PROP(TEXT("arm64"), bBuildForArm64, BuildCategory, LOCTEXT("BuildForArm64ToolTip", "Enable Arm64 CPU architecture support? (use at least NDK r11c, requires Lollipop (android-21) minimum)"))
314 Вызывает SETUP_ANDROIDARCH_PROP(TEXT("x64"), bBuildForX8664, BuildCategory, LOCTEXT("BuildForX8664ToolTip", "Enable X86-64 CPU architecture support?"))
```

<a id="sym-932728"></a>

## FAndroidTargetSettingsCustomization::IsLicenseInvalid

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 320 · function

```
bool FAndroidTargetSettingsCustomization::IsLicenseInvalid() const
```

AST · строки 320–335

```
322 Объявляет — static bool bInvalid = true;
325 Объявляет — double CurrentTime = FApp::GetCurrentTime();
326 Если (LastLicenseChecktime < 0.0 || CurrentTime - LastLicenseChecktime >= 30.0)
328   Записывает в const_cast<FAndroidTargetSettingsCustomization *>(this)->LastLicenseChecktime значение CurrentTime
330   Объявляет — TSharedPtr<SAndroidLicenseDialog> LicenseDialog = SNew(SAndroidLicenseDialog);
331   Записывает в bInvalid значение !LicenseDialog->HasLicense()
334 Возвращает bInvalid
```

<a id="sym-932729"></a>

## FAndroidTargetSettingsCustomization::OnLicenseAccepted

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 337 · function

```
void FAndroidTargetSettingsCustomization::OnLicenseAccepted()
```

Выполняет присваивание LastLicenseChecktime из -1.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–340

```
339 Записывает в LastLicenseChecktime значение -1.0
```

<a id="sym-932730"></a>

## FAndroidTargetSettingsCustomization::OnAcceptSDKLicenseClicked

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 342 · function

```
FReply FAndroidTargetSettingsCustomization::OnAcceptSDKLicenseClicked()
```

AST · строки 342–380

```
345 Объявляет — TSharedPtr<SAndroidLicenseDialog> LicenseDialog = SNew(SAndroidLicenseDialog);
346 Если (!LicenseDialog->HasLicense())
348   Объявляет — FSimpleDelegate LicenseAcceptedCallback = FSimpleDelegate::CreateSP(this, &FAndroidTargetSettingsCustomization::OnLicenseAccepted);
349   Вызывает LicenseDialog->SetLicenseAcceptedCallback(LicenseAcceptedCallback)
351   Объявляет — const FText AndroidLicenseWindowTitle = LOCTEXT("AndroidLicenseUnrealEditor", "Android SDK License");
353   Объявляет — TSharedPtr<SWindow> AndroidLicenseWindow = SNew(SWindow) .Title(AndroidLicenseWindowTitle) .ClientSize(FVector2D(600.f, 700.f)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) [ LicenseDialog.ToSharedRef() ];
364   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
365   Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
367   Если (ParentWindow.IsValid())
369     Вызывает FSlateApplication::Get().AddModalWindow(AndroidLicenseWindow.ToSharedRef(), ParentWindow.ToSharedRef())
371   Иначе
373     Вызывает FSlateApplication::Get().AddWindow(AndroidLicenseWindow.ToSharedRef())
377 Записывает в LastLicenseChecktime значение -1.0
379 Возвращает FReply::Handled()
```

<a id="sym-932731"></a>

## FAndroidTargetSettingsCustomization::BuildIconSection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 382 · function

```
void FAndroidTargetSettingsCustomization::BuildIconSection(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 382–433

```
385 Объявляет — IDetailCategoryBuilder& IconCategory = DetailLayout.EditCategory(TEXT("Icons"));
387 Операция — IconCategory.AddCustomRow(LOCTEXT("IconsHyperlink", "Icons Hyperlink"), false) .WholeRowWidget [ SNew(SBox) .HAlign(HAlign_Center) [ SNew(SHyperlinkLaunchURL, TEXT("https://material.io/design/iconography/product-icons.html")) .Text(LOCTEXT("AndroidDeveloperIconographyPage", "Android Developer Page on Iconography")) .ToolTipText(LOCTEXT("AndroidDeveloperIconographyPageTooltip", "Opens a page on Android Iconography")) ] ]
399 Перебор — for (const FPlatformIconInfo& Info : IconNames)
401   Объявляет — const FString AutomaticImagePath = EngineAndroidPath / Info.IconPath;
402   Объявляет — const FString TargetImagePath = GameAndroidPath / Info.IconPath;
404   Операция — IconCategory.AddCustomRow(Info.IconName) .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( FMargin( 0, 1, 0, 1 ) ) .FillWidth(1.0f) [ SNew(STextBlock) .Text(Info.IconName) .Font(DetailLayout.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(400.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, AutomaticImagePath, TargetImagePath) .FileDescription(Info.IconDescription) .RequiredSize(Info.IconRequiredSize) .MaxDisplaySize(FVector2D(FMath::Min(96, Info.IconRequiredSize.X), FMath::Min(96, Info.IconRequiredSize.Y))) ] ]
```

<a id="sym-932732"></a>

## FAndroidTargetSettingsCustomization::BuildLaunchImageSection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 435 · function

```
void FAndroidTargetSettingsCustomization::BuildLaunchImageSection(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 435–496

```
438 Объявляет — IDetailCategoryBuilder& LaunchImageCategory = DetailLayout.EditCategory(TEXT("LaunchImages"));
439 Операция — LaunchImageCategory.AddCustomRow(LOCTEXT("LaunchImageInfo", "Launch Image Info"), false) .WholeRowWidget [ SNew(SBorder) .Padding(1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(10, 10, 10, 10)) .FillWidth(1.0f) [ SNew(SRichTextBlock) .Text(LOCTEXT("LaunchImageInfoMessage", "The <RichTextBlock.TextHighlight>Download Background</> image is used as the background for OBB downloading.  The <RichTextBlock.TextHighlight>Launch Portrait</> image is used as a splash screen for applications with Portrait, Reverse Portrait, Sensor Portrait, Sensor, or Full Sensor orientation.  The <RichTextBlock.TextHighlight>Launch Landscape</> image is used as a splash screen for applications with Landscape, Sensor Landscape, Reverse Landscape, Sensor, or Full Sensor orientation.\n\nThe launch images will be scaled to fit the device in the active orientation. Additional optional launch images may be provided as overrides for LDPI, MDPI, HDPI, and XHDPI by placing them in the project's corresponding Build/Android/res/drawable-* directory.")) .TextStyle(FAppStyle::Get(), "MessageLog") .DecoratorStyleSet(&FAppStyle::Get()) .AutoWrapText(true) + SRichTextBlock::HyperlinkDecorator(TEXT("browser"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnBrowserLinkClicked)) ] ] ]
460 Объявляет — const FVector2D LaunchImageMaxSize(150.0f, 150.0f);
462 Перебор — for (const FPlatformIconInfo& Info : LaunchImageNames)
464   Объявляет — const FString AutomaticImagePath = EngineAndroidPath / Info.IconPath;
465   Объявляет — const FString TargetImagePath = GameAndroidPath / Info.IconPath;
467   Операция — LaunchImageCategory.AddCustomRow(Info.IconName) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(Info.IconName) .Font(DetailLayout.GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(400.0f) .MinDesiredWidth(100.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SExternalImageReference, AutomaticImagePath, TargetImagePath) .FileDescription(Info.IconDescription) // .RequiredSize(Info.IconRequiredSize) .MaxDisplaySize(LaunchImageMaxSize) ] ]
```

<a id="sym-932733"></a>

## FAndroidTargetSettingsCustomization::OpenBuildFolder

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 498 · function

```
FReply FAndroidTargetSettingsCustomization::OpenBuildFolder()
```

AST · строки 498–504

```
500 Объявляет — const FString BuildFolder = FPaths::ConvertRelativePathToFull(FPaths::GetPath(GameProjectPropertiesPath));
501 Вызывает FPlatformProcess::ExploreFolder(*BuildFolder)
503 Возвращает FReply::Handled()
```

<a id="sym-932734"></a>

## FAndroidTargetSettingsCustomization::CopySetupFilesIntoProject

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 506 · function

```
void FAndroidTargetSettingsCustomization::CopySetupFilesIntoProject()
```

AST · строки 506–547

```
509 Объявляет — FText ErrorMessage;
510 Если (!SourceControlHelpers::CopyFileUnderSourceControl(GameProjectPropertiesPath, EngineProjectPropertiesPath, LOCTEXT("ProjectProperties", "Project Properties"), /*out*/ ErrorMessage))
512   Объявляет — FNotificationInfo Info(ErrorMessage);
513   Записывает в Info.ExpireDuration значение 3.0f
514   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
516 Иначе
519   Перебор — for (const FPlatformIconInfo& Info : IconNames)
521     Объявляет — const FString EngineImagePath = EngineAndroidPath / Info.IconPath;
522     Объявляет — const FString ProjectImagePath = GameAndroidPath / Info.IconPath;
524     Если (!FPaths::FileExists(ProjectImagePath))
526       Вызывает SourceControlHelpers::CopyFileUnderSourceControl(ProjectImagePath, EngineImagePath, Info.IconName, /*out*/ ErrorMessage)
531   Перебор — for (const FPlatformIconInfo& Info : LaunchImageNames)
533     Объявляет — const FString EngineImagePath = EngineAndroidPath / Info.IconPath;
534     Объявляет — const FString ProjectImagePath = GameAndroidPath / Info.IconPath;
536     Если (!FPaths::FileExists(ProjectImagePath))
538       Вызывает SourceControlHelpers::CopyFileUnderSourceControl(ProjectImagePath, EngineImagePath, Info.IconName, /*out*/ ErrorMessage)
546 Вызывает SavedLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-932735"></a>

## FAndroidTargetSettingsCustomization::CopyGooglePlayAppIDFileIntoProject

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 549 · function

```
void FAndroidTargetSettingsCustomization::CopyGooglePlayAppIDFileIntoProject()
```

AST · строки 549–560

```
551 Объявляет — FText ErrorMessage;
552 Если (!SourceControlHelpers::CopyFileUnderSourceControl(GameGooglePlayAppIDPath, EngineGooglePlayAppIDPath, LOCTEXT("GooglePlayAppID", "GooglePlayAppID.xml"), /*out*/ ErrorMessage))
554   Объявляет — FNotificationInfo Info(ErrorMessage);
555   Записывает в Info.ExpireDuration значение 3.0f
556   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
559 Вызывает SavedLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-932736"></a>

## FAndroidTargetSettingsCustomization::OnAppIDModified

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.cpp, строка 562 · function

```
void FAndroidTargetSettingsCustomization::OnAppIDModified()
```

AST · строки 562–585

```
564 Объявляет — const FString NewIDString = GetDefault<UAndroidRuntimeSettings>()->GamesAppID;
566 Если (NewIDString.Len() > 0 && !FCString::IsNumeric(*NewIDString))
568   Объявляет — FNotificationInfo Info(LOCTEXT("InvalidGamesAppID", "The Games App ID you provided is invalid"));
569   Записывает в Info.ExpireDuration значение 3.0f
570   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
572   Завершает вызов без значения
575 Если (FPaths::FileExists(GameGooglePlayAppIDPath))
577   Объявляет — FManifestUpdateHelper Updater(GameGooglePlayAppIDPath);
579   Объявляет — const FString AppIDTag(TEXT("name=\"app_id\">"));
580   Объявляет — const FString ClosingTag(TEXT("</string>"));
581   Вызывает Updater.ReplaceKey(AppIDTag, ClosingTag, NewIDString)
583   Вызывает Updater.Finalize(GameGooglePlayAppIDPath)
```

<a id="sym-932737"></a>

## FAndroidTargetSettingsCustomization::MakeInstance

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FAndroidTargetSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0933.md#sym-932723)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-932738"></a>

## FAndroidTargetSettingsCustomization::CustomizeDetails

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 24 · prototype

```
void FAndroidTargetSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0933.md#sym-932725)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-932739"></a>

## FAndroidTargetSettingsCustomization::FAndroidTargetSettingsCustomization

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 28 · prototype

```
FAndroidTargetSettingsCustomization::FAndroidTargetSettingsCustomization()
```

[Разбор связанной реализации](symbols-0933.md#sym-932724)

<a id="sym-932740"></a>

## FAndroidTargetSettingsCustomization::BuildAppManifestSection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 30 · prototype

```
void FAndroidTargetSettingsCustomization::BuildAppManifestSection(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0933.md#sym-932727)

<a id="sym-932741"></a>

## FAndroidTargetSettingsCustomization::BuildIconSection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 31 · prototype

```
void FAndroidTargetSettingsCustomization::BuildIconSection(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0933.md#sym-932731)

<a id="sym-932742"></a>

## FAndroidTargetSettingsCustomization::BuildLaunchImageSection

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 32 · prototype

```
void FAndroidTargetSettingsCustomization::BuildLaunchImageSection(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0933.md#sym-932732)

<a id="sym-932743"></a>

## FAndroidTargetSettingsCustomization::OpenBuildFolder

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 35 · prototype

```
FReply FAndroidTargetSettingsCustomization::OpenBuildFolder()
```

[Разбор связанной реализации](symbols-0933.md#sym-932733)

Комментарий исходника

```
Navigates to the build files in the explorer or finder
```

<a id="sym-932744"></a>

## FAndroidTargetSettingsCustomization::CopySetupFilesIntoProject

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 38 · prototype

```
void FAndroidTargetSettingsCustomization::CopySetupFilesIntoProject()
```

[Разбор связанной реализации](symbols-0933.md#sym-932734)

Комментарий исходника

```
Copies the setup files for the platform into the project
```

<a id="sym-932745"></a>

## FAndroidTargetSettingsCustomization::CopyGooglePlayAppIDFileIntoProject

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 41 · prototype

```
void FAndroidTargetSettingsCustomization::CopyGooglePlayAppIDFileIntoProject()
```

[Разбор связанной реализации](symbols-0933.md#sym-932735)

Комментарий исходника

```
Copies the strings.xml file for the platform into the project
```

<a id="sym-932746"></a>

## FAndroidTargetSettingsCustomization::OnAppIDModified

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 44 · prototype

```
void FAndroidTargetSettingsCustomization::OnAppIDModified()
```

[Разбор связанной реализации](symbols-0933.md#sym-932736)

Комментарий исходника

```
Called when the app id is modified
```

<a id="sym-932747"></a>

## FAndroidTargetSettingsCustomization::OnLicenseAccepted

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 47 · prototype

```
void FAndroidTargetSettingsCustomization::OnLicenseAccepted()
```

[Разбор связанной реализации](symbols-0933.md#sym-932729)

Комментарий исходника

```
Called when License accepted
```

<a id="sym-932748"></a>

## FAndroidTargetSettingsCustomization::IsLicenseInvalid

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 50 · prototype

```
bool FAndroidTargetSettingsCustomization::IsLicenseInvalid() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932728)

Комментарий исходника

```
returns whether Android SDK license valid
```

<a id="sym-932749"></a>

## FAndroidTargetSettingsCustomization::OnAcceptSDKLicenseClicked

Source/Developer/Android/AndroidPlatformEditor/Private/AndroidTargetSettingsCustomization.h, строка 53 · prototype

```
FReply FAndroidTargetSettingsCustomization::OnAcceptSDKLicenseClicked()
```

[Разбор связанной реализации](symbols-0933.md#sym-932730)

Комментарий исходника

```
Show license agreement for user to accept
```

<a id="sym-932750"></a>

## FAndroidTargetPlatformModule::GetTargetPlatforms

Source/Developer/Android/AndroidTargetPlatform/Private/AndroidTargetPlatformModule.cpp, строка 18 · function

```
void FAndroidTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-932751"></a>

## FAndroidTargetPlatformModule::GetTargetPlatforms

Source/Developer/Android/AndroidTargetPlatform/Private/AndroidTargetPlatformModule.cpp, строка 23 · function

```
void FAndroidTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

AST · строки 23–29

```
25 Перебор — for (ITargetPlatformControls* TargetPlatformControlsIt : TargetPlatformControls)
27   Вызывает TargetPlatforms.Add(new FTargetPlatformMerged(TargetPlatformControlsIt->GetTargetPlatformSettings(), TargetPlatformControlsIt))
```

<a id="sym-932752"></a>

## IMPLEMENT_MODULE

Source/Developer/Android/AndroidTargetPlatform/Private/AndroidTargetPlatformModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FAndroidTargetPlatformModule,AndroidTargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-932753"></a>

## IAndroidTargetPlatformModule::NotifyMultiSelectedFormatsChanged

Source/Developer/Android/AndroidTargetPlatform/Public/IAndroidTargetPlatformModule.h, строка 18 · prototype

```
void IAndroidTargetPlatformModule::NotifyMultiSelectedFormatsChanged()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932754"></a>

## FAndroidTargetDevice::FAndroidTargetDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 53 · function

```
FAndroidTargetDevice::FAndroidTargetDevice(const ITargetPlatformControls & InTargetPlatformControls,const FString & InDeviceId,const FString & InAndroidVariant)
```

AST · строки 53–59

```
54 Инициализирует — : DeviceId{InDeviceId} , AndroidVariant(InAndroidVariant) , bIsDeviceAuthorized(false) , AndroidSDKVersion(INDEX_NONE) , TargetPlatformControls(InTargetPlatformControls)
59 Пустое тело функции.
```

<a id="sym-932755"></a>

## FAndroidTargetDevice::GetDeviceId

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 62 · function

```
const FString & FAndroidTargetDevice::GetDeviceId() const
```

Границы Ctags · строки 62–65

```
64 Возвращает DeviceId
```

<a id="sym-932756"></a>

## FAndroidTargetDevice::SetConnected

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 72 · function

```
void FAndroidTargetDevice::SetConnected(bool bInConnected)
```

Выполняет присваивание bConnected из bInConnected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в bConnected значение bInConnected
```

<a id="sym-932757"></a>

## FAndroidTargetDevice::SetAuthorized

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 82 · function

```
void FAndroidTargetDevice::SetAuthorized(bool bInIsAuthorized)
```

Выполняет присваивание bIsDeviceAuthorized из bInIsAuthorized. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в bIsDeviceAuthorized значение bInIsAuthorized
```

<a id="sym-932758"></a>

## FAndroidTargetDevice::SetVersions

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 93 · function

```
void FAndroidTargetDevice::SetVersions(int32 InSDKVersion,const FString & InReleaseVersion)
```

AST · строки 93–97

```
95 Записывает в AndroidSDKVersion значение InSDKVersion
96 Записывает в AndroidVersionString значение InReleaseVersion
```

<a id="sym-932759"></a>

## FAndroidTargetDevice::SetArchitecture

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 104 · function

```
void FAndroidTargetDevice::SetArchitecture(FString InArchitecture)
```

AST · строки 104–107

```
106 Записывает в Architecture значение MoveTemp(InArchitecture)
```

<a id="sym-932760"></a>

## FAndroidTargetDevice::SetName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 114 · function

```
void FAndroidTargetDevice::SetName(FString InName)
```

AST · строки 114–117

```
116 Записывает в Name значение MoveTemp(InName)
```

<a id="sym-932761"></a>

## FAndroidTargetDevice::SetDeviceName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 124 · function

```
void FAndroidTargetDevice::SetDeviceName(const FString & InDeviceName)
```

Выполняет присваивание DeviceName из InDeviceName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в DeviceName значение InDeviceName
```

<a id="sym-932762"></a>

## FAndroidTargetDevice::SetModel

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 134 · function

```
void FAndroidTargetDevice::SetModel(const FString & InModel)
```

Выполняет присваивание Model из InModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в Model значение InModel
```

<a id="sym-932763"></a>

## FAndroidTargetDevice::SetSerialNumber

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 144 · function

```
void FAndroidTargetDevice::SetSerialNumber(FString InSerialNumber)
```

AST · строки 144–147

```
146 Записывает в SerialNumber значение MoveTemp(InSerialNumber)
```

<a id="sym-932764"></a>

## FAndroidTargetDevice::GetSerialNumber

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 149 · function

```
const FString & FAndroidTargetDevice::GetSerialNumber() const
```

Границы Ctags · строки 149–152

```
151 Возвращает SerialNumber
```

<a id="sym-932765"></a>

## FAndroidTargetDevice::Connect

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 157 · function

```
bool FAndroidTargetDevice::Connect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–160

```
159 Возвращает true
```

<a id="sym-932766"></a>

## FAndroidTargetDevice::Disconnect

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 162 · function

```
void FAndroidTargetDevice::Disconnect()
```

AST · строки 162–164

```
163 Пустое тело функции.
```

<a id="sym-932767"></a>

## FAndroidTargetDevice::GetDeviceType

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 166 · function

```
ETargetDeviceTypes FAndroidTargetDevice::GetDeviceType() const
```

AST · строки 166–170

```
169 Возвращает ETargetDeviceTypes::Tablet
```

<a id="sym-932768"></a>

## FAndroidTargetDevice::GetId

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 172 · function

```
FTargetDeviceId FAndroidTargetDevice::GetId() const
```

AST · строки 172–175

```
174 Возвращает FTargetDeviceId(TargetPlatformControls.PlatformName(), DeviceId)
```

<a id="sym-932769"></a>

## FAndroidTargetDevice::GetName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 177 · function

```
FString FAndroidTargetDevice::GetName() const
```

AST · строки 177–181

```
180 Возвращает Name
```

<a id="sym-932770"></a>

## FAndroidTargetDevice::GetModelId

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 183 · function

```
FString FAndroidTargetDevice::GetModelId() const
```

AST · строки 183–186

```
185 Возвращает Model
```

<a id="sym-932771"></a>

## FAndroidTargetDevice::GetOSVersion

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 188 · function

```
FString FAndroidTargetDevice::GetOSVersion() const
```

AST · строки 188–191

```
190 Возвращает AndroidVersionString
```

<a id="sym-932772"></a>

## FAndroidTargetDevice::GetArchitecture

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 193 · function

```
FStringView FAndroidTargetDevice::GetArchitecture() const
```

AST · строки 193–196

```
195 Возвращает Architecture
```

<a id="sym-932773"></a>

## FAndroidTargetDevice::GetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 198 · function

```
const class ITargetPlatformSettings & FAndroidTargetDevice::GetPlatformSettings() const
```

Границы Ctags · строки 198–201

```
200 Возвращает *(TargetPlatformControls.GetTargetPlatformSettings())
```

<a id="sym-932774"></a>

## FAndroidTargetDevice::GetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 202 · function

```
const class ITargetPlatformControls & FAndroidTargetDevice::GetPlatformControls() const
```

Границы Ctags · строки 202–205

```
204 Возвращает TargetPlatformControls
```

<a id="sym-932775"></a>

## FAndroidTargetDevice::GetOperatingSystemName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 207 · prototype

```
FString FAndroidTargetDevice::GetOperatingSystemName()
```

[Разбор связанной реализации](symbols-0933.md#sym-932795)

<a id="sym-932776"></a>

## FAndroidTargetDevice::GetProcessSnapshot

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 209 · prototype

```
int32 FAndroidTargetDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

[Разбор связанной реализации](symbols-0933.md#sym-932796)

<a id="sym-932777"></a>

## FAndroidTargetDevice::IsConnected

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 211 · function

```
bool FAndroidTargetDevice::IsConnected()
```

AST · строки 211–214

```
213 Возвращает bConnected
```

<a id="sym-932778"></a>

## FAndroidTargetDevice::IsDefault

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 216 · function

```
bool FAndroidTargetDevice::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–219

```
218 Возвращает true
```

<a id="sym-932779"></a>

## FAndroidTargetDevice::IsAuthorized

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 221 · function

```
bool FAndroidTargetDevice::IsAuthorized() const
```

AST · строки 221–224

```
223 Возвращает bIsDeviceAuthorized
```

<a id="sym-932780"></a>

## FAndroidTargetDevice::PowerOn

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 226 · prototype

```
bool FAndroidTargetDevice::PowerOn()
```

[Разбор связанной реализации](symbols-0933.md#sym-932798)

<a id="sym-932781"></a>

## FAndroidTargetDevice::PowerOff

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 227 · prototype

```
bool FAndroidTargetDevice::PowerOff(bool Force)
```

[Разбор связанной реализации](symbols-0933.md#sym-932799)

<a id="sym-932782"></a>

## FAndroidTargetDevice::IsPlatformAggregated

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 230 · function

```
bool FAndroidTargetDevice::IsPlatformAggregated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 230–233

```
232 Возвращает true
```

<a id="sym-932783"></a>

## FAndroidTargetDevice::GetAllDevicesName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 236 · prototype

```
FString FAndroidTargetDevice::GetAllDevicesName() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932800)

Комментарий исходника

```
the name of the aggregate (All_<platform>_devices_on_<host>) proxy
```

<a id="sym-932784"></a>

## FAndroidTargetDevice::GetAllDevicesDefaultVariant

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 239 · function

```
FName FAndroidTargetDevice::GetAllDevicesDefaultVariant() const
```

AST · строки 239–244

```
243 Возвращает "Android_Multi"
```

<a id="sym-932785"></a>

## FAndroidTargetDevice::Reboot

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 246 · prototype

```
bool FAndroidTargetDevice::Reboot(bool bReconnect=false)
```

[Разбор связанной реализации](symbols-0933.md#sym-932797)

<a id="sym-932786"></a>

## FAndroidTargetDevice::TerminateLaunchedProcess

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 247 · prototype

```
bool FAndroidTargetDevice::TerminateLaunchedProcess(const FString & ProcessIdentifier)
```

[Разбор связанной реализации](symbols-0933.md#sym-932801)

<a id="sym-932787"></a>

## FAndroidTargetDevice::SupportsFeature

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 248 · prototype

```
bool FAndroidTargetDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932802)

<a id="sym-932788"></a>

## FAndroidTargetDevice::TerminateProcess

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 249 · prototype

```
bool FAndroidTargetDevice::TerminateProcess(const int64 ProcessId)
```

[Разбор связанной реализации](symbols-0933.md#sym-932803)

<a id="sym-932789"></a>

## FAndroidTargetDevice::SetUserCredentials

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 250 · prototype

```
void FAndroidTargetDevice::SetUserCredentials(const FString & UserName,const FString & UserPassword)
```

[Разбор связанной реализации](symbols-0933.md#sym-932804)

<a id="sym-932790"></a>

## FAndroidTargetDevice::GetUserCredentials

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 251 · prototype

```
bool FAndroidTargetDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

[Разбор связанной реализации](symbols-0933.md#sym-932805)

<a id="sym-932791"></a>

## FAndroidTargetDevice::ExecuteConsoleCommand

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 252 · prototype

```
void FAndroidTargetDevice::ExecuteConsoleCommand(const FString & ExecCommand) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932806)

<a id="sym-932792"></a>

## FAndroidTargetDevice::CreateDeviceOutputRouter

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 253 · prototype

```
ITargetDeviceOutputPtr FAndroidTargetDevice::CreateDeviceOutputRouter(FOutputDevice * Output) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932807)

<a id="sym-932793"></a>

## FAndroidTargetDevice::GetAdbFullFilename

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 257 · prototype

```
bool FAndroidTargetDevice::GetAdbFullFilename(FString & OutFilename)
```

[Разбор связанной реализации](symbols-0933.md#sym-932808)

Комментарий исходника

```
Full filename for ADB executable.
```

<a id="sym-932794"></a>

## FAndroidTargetDevice::ExecuteAdbCommand

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.h, строка 270 · prototype

```
bool FAndroidTargetDevice::ExecuteAdbCommand(const FString & Params,FString * OutStdOut,FString * OutStdErr) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932809)

Комментарий исходника

```
Executes an SDK command with the specified command line on this device only using ADB.

@param Params - The command line parameters.
@param OutStdOut - Optional pointer to a string that will hold the command's output log.
@param OutStdErr - Optional pointer to a string that will hold the error message, if any.

@return true on success, false otherwise.
```

<a id="sym-932795"></a>

## FAndroidTargetDevice::GetOperatingSystemName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 17 · function

```
FString FAndroidTargetDevice::GetOperatingSystemName()
```

AST · строки 17–27

```
19 Если (!AndroidVersionString.IsEmpty())
21   Возвращает FString::Printf(TEXT("Android %s, API level %d"), *AndroidVersionString, AndroidSDKVersion)
23 Иначе
25   Возвращает TEXT("Android")
```

<a id="sym-932796"></a>

## FAndroidTargetDevice::GetProcessSnapshot

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 29 · function

```
int32 FAndroidTargetDevice::GetProcessSnapshot(TArray<FTargetDeviceProcessInfo> & OutProcessInfos)
```

AST · строки 29–32

```
31 Возвращает 0
```

<a id="sym-932797"></a>

## FAndroidTargetDevice::Reboot

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 35 · function

```
bool FAndroidTargetDevice::Reboot(bool bReconnect)
```

AST · строки 35–43

```
37 Если (!ExecuteAdbCommand(TEXT("reboot"), NULL, NULL))
39   Возвращает false
42 Возвращает true
```

<a id="sym-932798"></a>

## FAndroidTargetDevice::PowerOn

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 45 · function

```
bool FAndroidTargetDevice::PowerOn()
```

AST · строки 45–55

```
47 Вызывает check(DeviceId.StartsWith(TEXT("avd-")))
49 Если (FString AndroidHomeDirectory = FPlatformMisc::GetEnvironmentVariable(TEXT("ANDROID_HOME")); !AndroidHomeDirectory.IsEmpty())
51   Возвращает bool{UE::HAL::FProcess{{.Uri = *FPaths::Combine(AndroidHomeDirectory, TEXT("emulator"), TEXT("emulator")), .Arguments = *(TEXT("-avd ") + DeviceId.RightChop(4)), .bDetached = true, .bHidden = true}}}
54 Возвращает false
```

<a id="sym-932799"></a>

## FAndroidTargetDevice::PowerOff

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 57 · function

```
bool FAndroidTargetDevice::PowerOff(bool Force)
```

AST · строки 57–60

```
59 Возвращает ExecuteAdbCommand(TEXT("reboot -p"), nullptr, nullptr)
```

<a id="sym-932800"></a>

## FAndroidTargetDevice::GetAllDevicesName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 62 · function

```
FString FAndroidTargetDevice::GetAllDevicesName() const
```

AST · строки 62–65

```
64 Возвращает FString::Printf(TEXT("All_%s_On_%s"), *(GetPlatformSettings().IniPlatformName()), FPlatformProcess::ComputerName())
```

<a id="sym-932801"></a>

## FAndroidTargetDevice::TerminateLaunchedProcess

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 68 · function

```
bool FAndroidTargetDevice::TerminateLaunchedProcess(const FString & ProcessIdentifier)
```

AST · строки 68–72

```
70 Объявляет — FString AdbCommand = FString::Printf(TEXT("shell am force-stop '%s' -s %s"), *ProcessIdentifier, *SerialNumber);
71 Возвращает ExecuteAdbCommand(AdbCommand, nullptr, nullptr)
```

<a id="sym-932802"></a>

## FAndroidTargetDevice::SupportsFeature

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 74 · function

```
bool FAndroidTargetDevice::SupportsFeature(ETargetDeviceFeatures Feature) const
```

AST · строки 74–90

```
76 Выбор ветви — switch (Feature)
78   Ветка ETargetDeviceFeatures::PowerOff
79     Возвращает bIsDeviceAuthorized
81   Ветка ETargetDeviceFeatures::PowerOn
82     Возвращает SerialNumber.IsEmpty() && DeviceId.StartsWith(TEXT("avd-"))
84   Ветка ETargetDeviceFeatures::Reboot
85     Возвращает bIsDeviceAuthorized
87   Ветка default
88     Возвращает false
```

<a id="sym-932803"></a>

## FAndroidTargetDevice::TerminateProcess

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 93 · function

```
bool FAndroidTargetDevice::TerminateProcess(const int64 ProcessId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–96

```
95 Возвращает false
```

<a id="sym-932804"></a>

## FAndroidTargetDevice::SetUserCredentials

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 99 · function

```
void FAndroidTargetDevice::SetUserCredentials(const FString & UserName,const FString & UserPassword)
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-932805"></a>

## FAndroidTargetDevice::GetUserCredentials

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 104 · function

```
bool FAndroidTargetDevice::GetUserCredentials(FString & OutUserName,FString & OutUserPassword)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–107

```
106 Возвращает false
```

<a id="sym-932806"></a>

## FAndroidTargetDevice::ExecuteConsoleCommand

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 109 · function

```
void FAndroidTargetDevice::ExecuteConsoleCommand(const FString & ExecCommand) const
```

AST · строки 109–113

```
111 Объявляет — FString AdbCommand = FString::Printf(TEXT("shell \"am broadcast -a android.intent.action.RUN -e cmd '%s'\""), *ExecCommand);
112 Вызывает ExecuteAdbCommand(AdbCommand, nullptr, nullptr)
```

<a id="sym-932807"></a>

## FAndroidTargetDevice::CreateDeviceOutputRouter

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 115 · function

```
ITargetDeviceOutputPtr FAndroidTargetDevice::CreateDeviceOutputRouter(FOutputDevice * Output) const
```

AST · строки 115–124

```
117 Объявляет — FAndroidTargetDeviceOutputPtr DeviceOutputPtr = MakeShareable(new FAndroidTargetDeviceOutput());
118 Если (DeviceOutputPtr->Init(*this, Output))
120   Возвращает DeviceOutputPtr
123 Возвращает nullptr
```

<a id="sym-932808"></a>

## FAndroidTargetDevice::GetAdbFullFilename

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 129 · function

```
bool FAndroidTargetDevice::GetAdbFullFilename(FString & OutFilename)
```

AST · строки 129–147

```
131 Объявляет — TOptional<FString> ResultPath;
134 Объявляет — FString AndroidDirectory = FPlatformMisc::GetEnvironmentVariable(TEXT("ANDROID_HOME"));
135 Если (AndroidDirectory.Len() == 0)
137   Возвращает false
140 Ветка препроцессора — #if PLATFORM_WINDOWS
141   Записывает в OutFilename значение FString::Printf(TEXT("%s\\platform-tools\\adb.exe"), *AndroidDirectory)
142   Ветка препроцессора — #else
143     Записывает в OutFilename значение FString::Printf(TEXT("%s/platform-tools/adb"), *AndroidDirectory)
146 Возвращает true
```

<a id="sym-932809"></a>

## FAndroidTargetDevice::ExecuteAdbCommand

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDevice.inl, строка 149 · function

```
bool FAndroidTargetDevice::ExecuteAdbCommand(const FString & CommandLine,FString * OutStdOut,FString * OutStdErr) const
```

AST · строки 149–188

```
151 Объявляет — FString Filename;
152 Если (!GetAdbFullFilename(Filename))
154   Возвращает false
158 Объявляет — int32 ReturnCode;
159 Объявляет — FString DefaultError;
162 Если (!OutStdErr)
164   Записывает в OutStdErr значение &DefaultError
167 Объявляет — FString CommandLineWithDevice;
169 Если (CommandLine == TEXT("devices"))
171   Записывает в CommandLineWithDevice значение CommandLine
173 Иначе
175   Записывает в CommandLineWithDevice значение FString::Printf(TEXT("-s %s %s"), *SerialNumber, *CommandLine)
178 Вызывает FPlatformProcess::ExecProcess(*Filename, *CommandLineWithDevice, &ReturnCode, OutStdOut, OutStdErr)
180 Если (ReturnCode != 0)
182   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("The Android SDK command '%s' failed to run. Return code: %d, Error: %s\n"), *CommandLineWithDevice, ReturnCode, **OutStdErr)
184   Возвращает false
187 Возвращает true
```

<a id="sym-932810"></a>

## FAndroidDeviceOutputReaderRunnable::FAndroidDeviceOutputReaderRunnable

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.h, строка 20 · prototype

```
FAndroidDeviceOutputReaderRunnable::FAndroidDeviceOutputReaderRunnable(const FString & AdbFilename,const FString & DeviceSerialNumber,FOutputDevice * Output)
```

[Разбор связанной реализации](symbols-0933.md#sym-932817)

<a id="sym-932811"></a>

## FAndroidDeviceOutputReaderRunnable::Init

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.h, строка 23 · prototype

```
bool FAndroidDeviceOutputReaderRunnable::Init(void)
```

[Разбор связанной реализации](symbols-0933.md#sym-932819)

Комментарий исходника

```
FRunnable interface.
```

<a id="sym-932812"></a>

## FAndroidDeviceOutputReaderRunnable::Exit

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.h, строка 24 · prototype

```
void FAndroidDeviceOutputReaderRunnable::Exit(void)
```

[Разбор связанной реализации](symbols-0933.md#sym-932820)

<a id="sym-932813"></a>

## FAndroidDeviceOutputReaderRunnable::Stop

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.h, строка 25 · prototype

```
void FAndroidDeviceOutputReaderRunnable::Stop(void)
```

[Разбор связанной реализации](symbols-0933.md#sym-932821)

<a id="sym-932814"></a>

## FAndroidDeviceOutputReaderRunnable::Run

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.h, строка 26 · prototype

```
uint32 FAndroidDeviceOutputReaderRunnable::Run(void)
```

[Разбор связанной реализации](symbols-0933.md#sym-932822)

<a id="sym-932815"></a>

## FAndroidDeviceOutputReaderRunnable::StartLogcatProcess

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.h, строка 29 · prototype

```
bool FAndroidDeviceOutputReaderRunnable::StartLogcatProcess(void)
```

[Разбор связанной реализации](symbols-0933.md#sym-932818)

<a id="sym-932816"></a>

## FAndroidTargetDeviceOutput::Init

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.h, строка 50 · prototype

```
bool FAndroidTargetDeviceOutput::Init(const FAndroidTargetDevice & TargetDevice,FOutputDevice * Output)
```

[Разбор связанной реализации](symbols-0933.md#sym-932823)

<a id="sym-932817"></a>

## FAndroidDeviceOutputReaderRunnable::FAndroidDeviceOutputReaderRunnable

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.inl, строка 12 · function

```
FAndroidDeviceOutputReaderRunnable::FAndroidDeviceOutputReaderRunnable(const FString & InAdbFilename,const FString & InDeviceSerialNumber,FOutputDevice * InOutput)
```

AST · строки 12–20

```
13 Инициализирует — : StopTaskCounter(0) , AdbFilename(InAdbFilename) , DeviceSerialNumber(InDeviceSerialNumber) , Output(InOutput) , LogcatReadPipe(nullptr) , LogcatWritePipe(nullptr)
19 Пустое тело функции.
```

<a id="sym-932818"></a>

## FAndroidDeviceOutputReaderRunnable::StartLogcatProcess

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.inl, строка 22 · function

```
bool FAndroidDeviceOutputReaderRunnable::StartLogcatProcess(void)
```

AST · строки 22–27

```
24 Объявляет — FString Params = FString::Printf(TEXT(" -s %s logcat UE:V DEBUG:V *:S -v tag"), *DeviceSerialNumber);
25 Записывает в LogcatProcHandle значение FPlatformProcess::CreateProc(*AdbFilename, *Params, true, false, false, NULL, 0, NULL, LogcatWritePipe)
26 Возвращает LogcatProcHandle.IsValid()
```

<a id="sym-932819"></a>

## FAndroidDeviceOutputReaderRunnable::Init

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.inl, строка 29 · function

```
bool FAndroidDeviceOutputReaderRunnable::Init(void)
```

AST · строки 29–33

```
31 Вызывает FPlatformProcess::CreatePipe(LogcatReadPipe, LogcatWritePipe)
32 Возвращает StartLogcatProcess()
```

<a id="sym-932820"></a>

## FAndroidDeviceOutputReaderRunnable::Exit

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.inl, строка 35 · function

```
void FAndroidDeviceOutputReaderRunnable::Exit(void)
```

AST · строки 35–42

```
37 Если (LogcatProcHandle.IsValid())
39   Вызывает FPlatformProcess::CloseProc(LogcatProcHandle)
41 Вызывает FPlatformProcess::ClosePipe(LogcatReadPipe, LogcatWritePipe)
```

<a id="sym-932821"></a>

## FAndroidDeviceOutputReaderRunnable::Stop

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.inl, строка 44 · function

```
void FAndroidDeviceOutputReaderRunnable::Stop(void)
```

Передаёт управление StopTaskCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает StopTaskCounter.Increment()
```

<a id="sym-932822"></a>

## FAndroidDeviceOutputReaderRunnable::Run

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.inl, строка 49 · function

```
uint32 FAndroidDeviceOutputReaderRunnable::Run(void)
```

AST · строки 49–102

```
51 Объявляет — FString LogcatOutput;
53 Цикл с условием — while (StopTaskCounter.GetValue() == 0 && LogcatProcHandle.IsValid())
55   Если (!FPlatformProcess::IsProcRunning(LogcatProcHandle))
59     Вызывает Output->Serialize(TEXT("Trying to restore connection to device..."), ELogVerbosity::Log, NAME_None)
60     Вызывает FPlatformProcess::CloseProc(LogcatProcHandle)
61     Если (StartLogcatProcess())
63       Вызывает FPlatformProcess::Sleep(1.0f)
65     Иначе
67       Вызывает Output->Serialize(TEXT("Failed to start adb proccess"), ELogVerbosity::Log, NAME_None)
68       Вызывает Stop()
71   Иначе
73     Вызывает LogcatOutput.Append(FPlatformProcess::ReadPipe(LogcatReadPipe))
75     Если (LogcatOutput.Len() > 0)
77       Объявляет — TArray<FString> OutputLines;
78       Вызывает LogcatOutput.ParseIntoArray(OutputLines, TEXT("\n"), false)
80       Если (!LogcatOutput.EndsWith(TEXT("\n")))
83         Записывает в LogcatOutput значение OutputLines.Last()
84         Вызывает OutputLines.RemoveAt(OutputLines.Num() - 1)
86       Иначе
88         Вызывает LogcatOutput.Reset()
91       Цикл — for (int32 i = 0; i < OutputLines.Num(); ++i)
93         Вызывает Output->Serialize(*OutputLines[i], ELogVerbosity::Log, NAME_None)
97     Вызывает FPlatformProcess::Sleep(0.1f)
101 Возвращает 0
```

<a id="sym-932823"></a>

## FAndroidTargetDeviceOutput::Init

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetDeviceOutput.inl, строка 104 · function

```
bool FAndroidTargetDeviceOutput::Init(const FAndroidTargetDevice & TargetDevice,FOutputDevice * Output)
```

AST · строки 104–122

```
106 Вызывает check(Output)
108 Вызывает check(Output->CanBeUsedOnAnyThread())
110 Записывает в DeviceSerialNumber значение TargetDevice.GetSerialNumber()
111 Записывает в DeviceName значение TargetDevice.GetName()
113 Объявляет — FString AdbFilename;
114 Если (FAndroidTargetDevice::GetAdbFullFilename(AdbFilename))
116   Объявляет — auto* Runnable = new FAndroidDeviceOutputReaderRunnable(AdbFilename, DeviceSerialNumber, Output);
117   Записывает в DeviceOutputThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(Runnable, TEXT("FAndroidDeviceOutputReaderRunnable")))
118   Возвращает true
121 Возвращает false
```

<a id="sym-932824"></a>

## GetLicensePath

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 55 · function

```
FString GetLicensePath()
```

AST · строки 55–78

```
57 Объявляет — auto &AndroidDeviceDetection = FModuleManager::LoadModuleChecked<IAndroidDeviceDetectionModule>("AndroidDeviceDetection");
58 Объявляет — IAndroidDeviceDetection* DeviceDetection = AndroidDeviceDetection.GetAndroidDeviceDetection();
59 Объявляет — FString ADBPath = DeviceDetection->GetADBPath();
61 Если (!FPaths::FileExists(ADBPath))
63   Возвращает TEXT("")
67 Объявляет — FString PlatformToolsPath;
68 Объявляет — FString Filename;
69 Объявляет — FString Extension;
70 Вызывает FPaths::Split(ADBPath, PlatformToolsPath, Filename, Extension)
73 Вызывает FPaths::NormalizeDirectoryName(PlatformToolsPath)
74 Объявляет — FString LicensePath = PlatformToolsPath + "/../licenses";
75 Вызывает FPaths::CollapseRelativeDirectories(LicensePath)
77 Возвращает LicensePath
```

<a id="sym-932825"></a>

## GetLicenseHash

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 81 · function

```
bool GetLicenseHash(FSHAHash & LicenseHash)
```

AST · строки 81–140

```
83 Объявляет — bool bLicenseValid = false;
86 Объявляет — FString LicenseFilename = FPaths::EngineDir() + TEXT("Source/ThirdParty/Android/package.xml");
89 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*LicenseFilename));
90 Если (FileReader)
93   Объявляет — uint32 BufferSize = IntCastChecked<uint32>(FileReader->TotalSize());
94   Объявляет — uint8* Buffer = (uint8*)FMemory::Malloc(BufferSize);
95   Вызывает FileReader->Serialize(Buffer, BufferSize)
97   Объявляет — uint8 StartPattern[] = "<license id=\"android-sdk-license\" type=\"text\">";
98   Объявляет — int32 StartPatternLength = strlen((char *)StartPattern);
100   Объявляет — uint8* LicenseStart = Buffer;
101   Объявляет — uint8* BufferEnd = Buffer + BufferSize - StartPatternLength;
102   Цикл с условием — while (LicenseStart < BufferEnd)
104     Если (!memcmp(LicenseStart, StartPattern, StartPatternLength))
106       Выходит из ближайшего цикла или switch — break;
108     Операция — LicenseStart++
111   Если (LicenseStart < BufferEnd)
113     Обновляет LicenseStart операцией += с StartPatternLength
115     Объявляет — uint8 EndPattern[] = "</license>";
116     Объявляет — int32 EndPatternLength = strlen((char *)EndPattern);
118     Объявляет — uint8* LicenseEnd = LicenseStart;
119     Записывает в BufferEnd значение Buffer + BufferSize - EndPatternLength
120     Цикл с условием — while (LicenseEnd < BufferEnd)
122       Если (!memcmp(LicenseEnd, EndPattern, EndPatternLength))
124         Выходит из ближайшего цикла или switch — break;
126       Операция — LicenseEnd++
129     Если (LicenseEnd < BufferEnd)
131       Объявляет — int32 LicenseLength = IntCastChecked<int32>(LicenseEnd - LicenseStart);
132       Вызывает FSHA1::HashBuffer(LicenseStart, LicenseLength, LicenseHash.Hash)
133       Записывает в bLicenseValid значение true
136   Вызывает FMemory::Free(Buffer)
139 Возвращает bLicenseValid
```

<a id="sym-932826"></a>

## HasLicense

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 143 · function

```
bool HasLicense()
```

AST · строки 143–191

```
145 Ветка препроцессора — #if WITH_ENGINE
146   Объявляет — FString LicensePath = GetLicensePath();
148   Если (LicensePath.IsEmpty())
150     Возвращает false
154   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
155   Если (!PlatformFile.DirectoryExists(*LicensePath))
157     Возвращает false
161   Объявляет — FString LicenseFilename = LicensePath + "/android-sdk-license";
162   Если (!PlatformFile.FileExists(*LicenseFilename))
164     Возвращает false
167   Объявляет — FSHAHash LicenseHash;
168   Если (!GetLicenseHash(LicenseHash))
170     Возвращает false
174   Объявляет — FString FileData = "";
175   Вызывает FFileHelper::LoadFileToString(FileData, *LicenseFilename)
176   Объявляет — TArray<FString> lines;
177   Объявляет — int32 lineCount = FileData.ParseIntoArray(lines, TEXT("\n"), true);
179   Объявляет — FString LicenseString = LicenseHash.ToString().ToLower();
180   Перебор — for (FString &line : lines)
182     Если (line.TrimStartAndEnd().Equals(LicenseString))
184       Возвращает true
190 Возвращает false
```

<a id="sym-932827"></a>

## FAndroidTargetPlatformControls::FAndroidTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 193 · function

```
FAndroidTargetPlatformControls::FAndroidTargetPlatformControls(bool bInIsClient,ITargetPlatformSettings * InTargetPlatformSettings,const TCHAR * FlavorName,const TCHAR * OverrideIniPlatformName)
```

AST · строки 193–202

```
194 Инициализирует — : TNonDesktopTargetPlatformControlsBase(bInIsClient, InTargetPlatformSettings, FlavorName, OverrideIniPlatformName) , DeviceDetection(nullptr)
198 Записывает в TickDelegate значение FTickerDelegate::CreateRaw(this, &FAndroidTargetPlatformControls::HandleTicker)
199 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(TickDelegate, 4.0f)
201 Записывает в AndroidTargetPlatformSettings значение (FAndroidTargetPlatformSettings*)TargetPlatformSettings
```

<a id="sym-932828"></a>

## FAndroidTargetPlatformControls::~FAndroidTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 205 · function

```
FAndroidTargetPlatformControls::~FAndroidTargetPlatformControls()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
```

<a id="sym-932829"></a>

## FAndroidTargetPlatformControls::GetAllDevices

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 214 · function

```
void FAndroidTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

AST · строки 214–222

```
216 Вызывает OutDevices.Reset()
218 Цикл — for (auto Iter = Devices.CreateConstIterator(); Iter; ++Iter)
220   Вызывает OutDevices.Add(Iter.Value())
```

<a id="sym-932830"></a>

## FAndroidTargetPlatformControls::GetDefaultDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 224 · function

```
ITargetDevicePtr FAndroidTargetPlatformControls::GetDefaultDevice() const
```

AST · строки 224–237

```
227 Если (Devices.Num() > 0)
229   Объявляет — auto Iter = Devices.CreateConstIterator();
230   Если (Iter)
232     Возвращает Iter.Value()
236 Возвращает nullptr
```

<a id="sym-932831"></a>

## FAndroidTargetPlatformControls::GetDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 239 · function

```
ITargetDevicePtr FAndroidTargetPlatformControls::GetDevice(const FTargetDeviceId & DeviceId)
```

AST · строки 239–247

```
241 Если (DeviceId.GetPlatformName() == PlatformName())
243   Возвращает Devices.FindRef(DeviceId.GetDeviceName())
246 Возвращает nullptr
```

<a id="sym-932832"></a>

## FAndroidTargetPlatformControls::IsSdkInstalled

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 250 · function

```
bool FAndroidTargetPlatformControls::IsSdkInstalled(bool bProjectHasCode,FString & OutDocumentationPath) const
```

AST · строки 250–254

```
252 Записывает в OutDocumentationPath значение FString("Shared/Tutorials/SettingUpAndroidTutorial")
253 Возвращает true
```

<a id="sym-932833"></a>

## FAndroidTargetPlatformControls::CheckRequirements

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 256 · function

```
int32 FAndroidTargetPlatformControls::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

AST · строки 256–275

```
258 Записывает в OutDocumentationPath значение TEXT("Platforms/Android/GettingStarted")
260 Объявляет — int32 bReadyToBuild = ETargetPlatformReadyStatus::Ready;
261 Если (!IsSdkInstalled(bProjectHasCode, OutTutorialPath))
263   Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::SDKNotFound
267 Если (!HasLicense())
269   Вызывает OutTutorialPath.Empty()
270   Записывает в CustomizedLogMessage значение LOCTEXT("AndroidLicenseNotAcceptedMessageDetail", "SDK License must be accepted in the Android project settings to deploy your app to the device.")
271   Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::LicenseNotAccepted
274 Возвращает bReadyToBuild
```

<a id="sym-932834"></a>

## FAndroidTargetPlatformControls::GetPlatformSpecificProjectAnalytics

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 277 · function

```
void FAndroidTargetPlatformControls::GetPlatformSpecificProjectAnalytics(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

AST · строки 277–290

```
279 Вызывает TTargetPlatformControlsBase<FAndroidPlatformProperties>::GetPlatformSpecificProjectAnalytics(AnalyticsParamArray)
281 Вызывает AppendAnalyticsEventAttributeArray(AnalyticsParamArray, TEXT("AndroidVariant"), GetAndroidVariantName(), TEXT("SupportsVulkan"), AndroidTargetPlatformSettings->SupportsVulkan(), TEXT("SupportsVulkanSM5"), AndroidTargetPlatformSettings->SupportsVulkanSM5(), TEXT("SupportsES31"), AndroidTargetPlatformSettings->SupportsES31() )
288 Вызывает AppendAnalyticsEventConfigBool(AnalyticsParamArray, TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bPackageForMetaQuest"), GEngineIni)
289 Вызывает AppendAnalyticsEventConfigBool(AnalyticsParamArray, TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bPackageForOpenXRImmersive"), GEngineIni)
```

<a id="sym-932835"></a>

## FAndroidTargetPlatformControls::FinalizeVirtualTextureLayerFormat

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 294 · function

```
FName FAndroidTargetPlatformControls::FinalizeVirtualTextureLayerFormat(FName Format) const
```

AST · строки 294–332

```
296 Ветка препроцессора — #if WITH_EDITOR
308   Объявляет — const static FName VTRemap[][2] = { { { FName(TEXT("ASTC_RGB")) }, { AndroidTexFormat::NameETC2_RGB } }, { { FName(TEXT("ASTC_RGBA")) }, { AndroidTexFormat::NameETC2_RGBA } }, { { FName(TEXT("ASTC_RGBA_HQ")) }, { AndroidTexFormat::NameETC2_RGBA } }, // { { FName(TEXT("ASTC_RGB_HDR")) }, { NameRGBA16F } }, // ? { { FName(TEXT("ASTC_RGBAuto")) }, { AndroidTexFormat::NameAutoETC2 } }, { { FName(TEXT("ASTC_NormalAG")) }, { AndroidTexFormat::NameETC2_RGB } }, { { AndroidTexFormat::NameASTC_NormalRG }, { AndroidTexFormat::NameETC2_RG11 } }, { { AndroidTexFormat::NameASTC_NormalLA }, { AndroidTexFormat::NameETC2_RG11 } }, { { AndroidTexFormat::NameDXT1 }, { AndroidTexFormat::NameETC2_RGB } }, { { AndroidTexFormat::NameDXT5 }, { AndroidTexFormat::NameETC2_RGBA } }, { { AndroidTexFormat::NameAutoDXT }, { AndroidTexFormat::NameAutoETC2 } } };
323   Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(VTRemap); RemapIndex++)
325     Если (VTRemap[RemapIndex][0] == Format)
327       Возвращает VTRemap[RemapIndex][1]
331 Возвращает Format
```

<a id="sym-932836"></a>

## FAndroidTargetPlatformControls::SupportsVariants

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 335 · function

```
bool FAndroidTargetPlatformControls::SupportsVariants() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 335–338

```
337 Возвращает true
```

<a id="sym-932837"></a>

## FAndroidTargetPlatformControls::InitializeDeviceDetection

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 343 · function

```
void FAndroidTargetPlatformControls::InitializeDeviceDetection()
```

AST с фрагментами · строки 343–353

```
345 Записывает в DeviceDetection значение FModuleManager::LoadModuleChecked<IAndroidDeviceDetectionModule>("AndroidDeviceDetection").GetAndroidDeviceDetection()
346 Фрагмент с неоднозначным синтаксисом — DeviceDetection->Initialize(TEXT("ANDROID_HOME"),
347 Ветка препроцессора — #if PLATFORM_WINDOWS
348   Операция — TEXT("platform-tools\\adb.exe"), #else TEXT("platform-tools/adb"), #endif TEXT("shell getprop"), true
```

<a id="sym-932838"></a>

## FAndroidTargetPlatformControls::ShouldExpandTo32Bit

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 355 · function

```
bool FAndroidTargetPlatformControls::ShouldExpandTo32Bit(const uint16 * Indices,const int32 NumIndices) const
```

AST · строки 355–374

```
357 Объявляет — bool bIsMaliBugIndex = false;
358 Объявляет — const uint16 MaliBugIndexMaxDiff = 16;
359 Объявляет — uint16 LastIndex = Indices[0];
360 Цикл — for (int32 i = 1; i < NumIndices; ++i)
362   Объявляет — uint16 CurrentIndex = Indices[i];
363   Если ((FMath::Abs(LastIndex - CurrentIndex) > MaliBugIndexMaxDiff))
365     Записывает в bIsMaliBugIndex значение true
366     Выходит из ближайшего цикла или switch — break;
368   Иначе
370     Записывает в LastIndex значение CurrentIndex
373 Возвращает bIsMaliBugIndex
```

<a id="sym-932839"></a>

## FAndroidTargetPlatformControls::HandleTicker

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 379 · function

```
bool FAndroidTargetPlatformControls::HandleTicker(float DeltaTime)
```

AST · строки 379–474

```
381 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAndroidTargetPlatform_HandleTicker)
383 Если (DeviceDetection == nullptr)
385   Вызывает InitializeDeviceDetection()
386   Вызывает checkf(DeviceDetection != nullptr, TEXT("A target platform didn't create a device detection object in InitializeDeviceDetection()!"))
389 Объявляет — TArray<FStringView> ConnectedDeviceIds;
392 Объявляет — FScopeLock ScopeLock(DeviceDetection->GetDeviceMapLock());
394 Перебор — for (const auto& Pair : DeviceDetection->GetDeviceMap())
396   Объявляет — const FAndroidDeviceInfo& DeviceInfo = Pair.Value;
399   Если (FAndroidTargetDevicePtr TestDevice = Devices.FindRef(Pair.Key))
402     Если (DeviceInfo.bAuthorizedDevice == TestDevice->IsAuthorized() && DeviceInfo.SerialNumber == TestDevice->GetSerialNumber())
404       Вызывает ConnectedDeviceIds.Add(TestDevice->GetDeviceId())
405       Переходит к следующей итерации — continue;
409     Вызывает TestDevice->SetConnected(false)
410     Вызывает Devices.Remove(Pair.Key)
412     Вызывает OnDeviceLost().Broadcast(TestDevice.ToSharedRef())
416   Если (!SupportedByExtensionsString(DeviceInfo.GLESExtensions, DeviceInfo.GLESVersion))
418     Переходит к следующей итерации — continue;
422   Объявляет — FAndroidTargetDevicePtr& Device = Devices.Add(Pair.Key);
424   Записывает в Device значение CreateTargetDevice(*this, DeviceInfo.DeviceId, GetAndroidVariantName())
427   Если (!DeviceInfo.SerialNumber.IsEmpty())
429     Если (!DeviceInfo.Model.IsEmpty())
431       Вызывает Device->SetName((!DeviceInfo.AvdName.IsEmpty() ? DeviceInfo.AvdName : DeviceInfo.Model) + TEXT(" (") + DeviceInfo.SerialNumber + TEXT(")"))
433     Иначе
435       Вызывает Device->SetName(DeviceInfo.SerialNumber + TEXT(" [UNAUTHORIZED]"))
438     Вызывает Device->SetConnected(true)
440   Иначе
442     Вызывает Device->SetName(DeviceInfo.AvdName + TEXT(" [OFFLINE]"))
443     Вызывает Device->SetConnected(false)
446   Вызывает Device->SetModel(DeviceInfo.Model)
447   Вызывает Device->SetDeviceName(DeviceInfo.DeviceName)
448   Вызывает Device->SetAuthorized(DeviceInfo.bAuthorizedDevice)
449   Вызывает Device->SetVersions(DeviceInfo.SDKVersion, DeviceInfo.HumanAndroidVersion)
450   Вызывает Device->SetArchitecture(DeviceInfo.Architecture)
451   Вызывает Device->SetSerialNumber(DeviceInfo.SerialNumber)
453   Вызывает ITargetPlatformControls::OnDeviceDiscovered().Broadcast(Device.ToSharedRef())
455   Вызывает ConnectedDeviceIds.Add(Device->GetDeviceId())
460 Цикл — for (auto Iter = Devices.CreateIterator(); Iter; ++Iter)
462   Если (!ConnectedDeviceIds.Contains(Iter.Key()))
464     Объявляет — FAndroidTargetDevicePtr RemovedDevice = Iter.Value();
465     Вызывает RemovedDevice->SetConnected(false)
467     Вызывает Iter.RemoveCurrent()
469     Вызывает OnDeviceLost().Broadcast(RemovedDevice.ToSharedRef())
473 Возвращает true
```

<a id="sym-932840"></a>

## FAndroidTargetPlatformControls::CreateNewDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 476 · function

```
FAndroidTargetDeviceRef FAndroidTargetPlatformControls::CreateNewDevice(const FAndroidDeviceInfo & DeviceInfo)
```

AST · строки 476–479

```
478 Возвращает MakeShareable(new FAndroidTargetDevice(*this, DeviceInfo.DeviceId, GetAndroidVariantName()))
```

<a id="sym-932841"></a>

## FAndroidTargetPlatformControls::CreateTargetDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 481 · function

```
FAndroidTargetDevicePtr FAndroidTargetPlatformControls::CreateTargetDevice(const ITargetPlatformControls & InTargetPlatform,const FString & InDeviceId,const FString & InAndroidVariant) const
```

AST · строки 481–484

```
483 Возвращает MakeShareable(new FAndroidTargetDevice(InTargetPlatform, InDeviceId, InAndroidVariant))
```

<a id="sym-932842"></a>

## FAndroidTargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 487 · function

```
void FAndroidTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 487–540

```
493 Вызывает check(Texture)
496 Объявляет — const bool bSupportCompressedVolumeTexture = AndroidTargetPlatformSettings->SupportsTextureFormatCategory(EAndroidTextureFormatCategory::ASTC);
500 Объявляет — const bool bSupportFilteredFloat32Textures = false;
503 Объявляет — bool bCompressLandscapeWeightMaps = false;
504 Вызывает GetTargetPlatformSettings()->GetConfigSystem()->GetBool(TEXT("/Script/Engine.RendererSettings"), TEXT("r.Mobile.CompressLandscapeWeightMaps"), bCompressLandscapeWeightMaps, GEngineIni)
506 Объявляет — TArray<FName>& LayerFormats = OutFormats.AddDefaulted_GetRef();
507 Объявляет — int32 BlockSize = 1;
509 Вызывает GetDefaultTextureFormatNamePerLayer(LayerFormats, this->GetTargetPlatformSettings(), this, Texture, bSupportCompressedVolumeTexture, BlockSize, bSupportFilteredFloat32Textures)
511 Перебор — for (FName& TextureFormatName : LayerFormats)
516   Если (Texture->LODGroup == TEXTUREGROUP_Terrain_Weightmap && bCompressLandscapeWeightMaps)
518     Записывает в TextureFormatName значение AndroidTexFormat::NameAutoDXT
521   Если (Texture->GetTextureClass() == ETextureClass::Cube)
523     Объявляет — FTextureFormatSettings FormatSettings;
524     Вызывает Texture->GetDefaultFormatSettings(FormatSettings)
526     Если (FormatSettings.CompressionSettings == TC_EncodedReflectionCapture && !FormatSettings.CompressionNone)
528       Записывает в TextureFormatName значение FName(TEXT("ETC2_RGBA"))
532   Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(AndroidTexFormat::GenericRemap); ++RemapIndex)
534     Если (TextureFormatName == AndroidTexFormat::GenericRemap[RemapIndex][0])
536       Записывает в TextureFormatName значение AndroidTexFormat::GenericRemap[RemapIndex][1]
```

<a id="sym-932843"></a>

## FAndroid_ASTCTargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 542 · function

```
void FAndroid_ASTCTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 542–602

```
544 Вызывает FAndroidTargetPlatformControls::GetTextureFormats(Texture, OutFormats)
547 Объявляет — const bool bSupportsNormalLA = GetTargetPlatformSettings()->SupportsFeature(ETargetPlatformFeatures::NormalmapLAEncodingMode);
550 Объявляет — TArray<FName>& LayerFormats = OutFormats.Last();
551 Перебор — for (FName& TextureFormatName : LayerFormats)
553   Если (bSupportsNormalLA && TextureFormatName == AndroidTexFormat::NameBC5)
555     Записывает в TextureFormatName значение AndroidTexFormat::NameASTC_NormalLA
556     Переходит к следующей итерации — continue;
559   Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(AndroidTexFormat::ASTCRemap); ++RemapIndex)
561     Если (TextureFormatName == AndroidTexFormat::ASTCRemap[RemapIndex][0])
563       Записывает в TextureFormatName значение AndroidTexFormat::ASTCRemap[RemapIndex][1]
564       Выходит из ближайшего цикла или switch — break;
568   Если (Texture && Texture->GetTextureClass() == ETextureClass::Volume)
571     Объявляет — const static FName VolumeTexRemap[][2] = { { AndroidTexFormat::NameAutoASTC, AndroidTexFormat::NameAutoETC2 }, { FName(TEXT("ASTC_RGBA")), AndroidTexFormat::NameETC2_RGBA }, { FName(TEXT("ASTC_RGB")), AndroidTexFormat::NameETC2_RGB }, { FName(TEXT("ASTC_RGBA_HQ")), AndroidTexFormat::NameETC2_RGBA } };
579     Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(VolumeTexRemap); ++RemapIndex)
581       Если (TextureFormatName == VolumeTexRemap[RemapIndex][0])
583         Записывает в TextureFormatName значение VolumeTexRemap[RemapIndex][1]
584         Выходит из ближайшего цикла или switch — break;
590 Объявляет — bool bSupportASTCHDR = AndroidTargetPlatformSettings->UsesASTCHDR();
592 Если (!bSupportASTCHDR)
594   Перебор — for (FName& TextureFormatName : LayerFormats)
596     Если (TextureFormatName == AndroidTexFormat::NameASTC_RGB_HDR)
598       Записывает в TextureFormatName значение GetTargetPlatformSettings()->GetFallbackASTCHDR()
```

<a id="sym-932844"></a>

## FAndroid_DXTTargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 604 · function

```
void FAndroid_DXTTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 604–626

```
606 Вызывает FAndroidTargetPlatformControls::GetTextureFormats(Texture, OutFormats)
608 Объявляет — bool bSupportsDX11Formats = false;
610 Если (!bSupportsDX11Formats)
612   Объявляет — TArray<FName>& LayerFormats = OutFormats.Last();
614   Перебор — for (FName& TextureFormatName : LayerFormats)
616     Если (TextureFormatName == AndroidTexFormat::NameBC6H)
618       Записывает в TextureFormatName значение AndroidTexFormat::NameRGBA16F
620     Иначе
620       Если (TextureFormatName == AndroidTexFormat::NameBC7)
622         Записывает в TextureFormatName значение AndroidTexFormat::NameDXT5
```

<a id="sym-932845"></a>

## FAndroid_ETC2TargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 628 · function

```
void FAndroid_ETC2TargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 628–645

```
630 Вызывает FAndroidTargetPlatformControls::GetTextureFormats(Texture, OutFormats)
633 Объявляет — TArray<FName>& LayerFormats = OutFormats.Last();
634 Перебор — for (FName& TextureFormatName : LayerFormats)
636   Цикл — for (int32 RemapIndex = 0; RemapIndex < UE_ARRAY_COUNT(AndroidTexFormat::ETCRemap); ++RemapIndex)
638     Если (TextureFormatName == AndroidTexFormat::ETCRemap[RemapIndex][0])
640       Записывает в TextureFormatName значение AndroidTexFormat::ETCRemap[RemapIndex][1]
641       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-932846"></a>

## FAndroid_MultiTargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 647 · function

```
void FAndroid_MultiTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 647–668

```
650 Перебор — for (ITargetPlatformControls* Platform : FormatTargetPlatforms)
652   Объявляет — TArray< TArray<FName> > PlatformFormats;
653   Вызывает Platform->GetTextureFormats(Texture, PlatformFormats)
654   Перебор — for (TArray<FName>& FormatPerLayer : PlatformFormats)
657     Перебор — for (FName& TextureFormatName : FormatPerLayer)
659       Если (TextureFormatName == AndroidTexFormat::NameASTC_NormalLA)
661         Записывает в TextureFormatName значение AndroidTexFormat::NameASTC_NormalRG
665     Вызывает OutFormats.AddUnique(FormatPerLayer)
```

<a id="sym-932847"></a>

## FAndroid_MultiTargetPlatformControls::DisplayName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.cpp, строка 672 · function

```
FText FAndroid_MultiTargetPlatformControls::DisplayName() const
```

AST · строки 672–675

```
674 Возвращает FText::Format(LOCTEXT("Android_Multi", "Android (Multi:{0})"), FText::FromString(FormatTargetString))
```

<a id="sym-932848"></a>

## FAndroidTargetPlatformControls::FAndroidTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 45 · prototype

```
FAndroidTargetPlatformControls::FAndroidTargetPlatformControls(bool bInIsClient,ITargetPlatformSettings * TargetPlatformSettings,const TCHAR * FlavorName,const TCHAR * OverrideIniPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-0933.md#sym-932827)

Комментарий исходника

```
Default constructor.
```

<a id="sym-932849"></a>

## FAndroidTargetPlatformControls::~FAndroidTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 50 · prototype

```
FAndroidTargetPlatformControls::~FAndroidTargetPlatformControls()
```

[Разбор связанной реализации](symbols-0933.md#sym-932828)

Комментарий исходника

```
Destructor
```

<a id="sym-932850"></a>

## FAndroidTargetPlatformControls::GetAndroidVariantName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 59 · function

```
FString FAndroidTargetPlatformControls::GetAndroidVariantName() const
```

Возвращает результат PlatformInfo->PlatformFlavor.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает PlatformInfo->PlatformFlavor.ToString()
```

<a id="sym-932851"></a>

## FAndroidTargetPlatformControls::EnableDeviceCheck

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 68 · function

```
void FAndroidTargetPlatformControls::EnableDeviceCheck(bool OnOff)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-932852"></a>

## FAndroidTargetPlatformControls::AddDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 70 · function

```
bool FAndroidTargetPlatformControls::AddDevice(const FString & DeviceName,bool bDefault)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–73

```
72 Возвращает false
```

<a id="sym-932853"></a>

## FAndroidTargetPlatformControls::GetAllDevices

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 75 · prototype

```
void FAndroidTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932829)

<a id="sym-932854"></a>

## FAndroidTargetPlatformControls::GenerateStreamingInstallManifest

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 77 · function

```
bool FAndroidTargetPlatformControls::GenerateStreamingInstallManifest(const TMultiMap<FString,int32> & PakchunkMap,const TSet<int32> & PakchunkIndicesInUse) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–80

```
79 Возвращает true
```

<a id="sym-932855"></a>

## FAndroidTargetPlatformControls::GetDefaultDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 82 · prototype

```
ITargetDevicePtr FAndroidTargetPlatformControls::GetDefaultDevice() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932830)

<a id="sym-932856"></a>

## FAndroidTargetPlatformControls::GetDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 84 · prototype

```
ITargetDevicePtr FAndroidTargetPlatformControls::GetDevice(const FTargetDeviceId & DeviceId)
```

[Разбор связанной реализации](symbols-0933.md#sym-932831)

<a id="sym-932857"></a>

## FAndroidTargetPlatformControls::IsSdkInstalled

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 86 · prototype

```
bool FAndroidTargetPlatformControls::IsSdkInstalled(bool bProjectHasCode,FString & OutDocumentationPath) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932832)

<a id="sym-932858"></a>

## FAndroidTargetPlatformControls::CheckRequirements

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 88 · prototype

```
int32 FAndroidTargetPlatformControls::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932833)

<a id="sym-932859"></a>

## FAndroidTargetPlatformControls::GetPlatformSpecificProjectAnalytics

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 90 · prototype

```
void FAndroidTargetPlatformControls::GetPlatformSpecificProjectAnalytics(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932834)

<a id="sym-932860"></a>

## FAndroidTargetPlatformControls::SupportsCompressedNonPOT

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 92 · function

```
bool FAndroidTargetPlatformControls::SupportsCompressedNonPOT() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–96

```
95 Возвращает true
```

<a id="sym-932861"></a>

## FAndroidTargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 99 · prototype

```
void FAndroidTargetPlatformControls::GetTextureFormats(const UTexture * InTexture,TArray<TArray<FName>> & OutFormats) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932842)

<a id="sym-932862"></a>

## FAndroidTargetPlatformControls::FinalizeVirtualTextureLayerFormat

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 100 · prototype

```
FName FAndroidTargetPlatformControls::FinalizeVirtualTextureLayerFormat(FName Format) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932835)

<a id="sym-932863"></a>

## FAndroidTargetPlatformControls::SupportsVariants

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 103 · prototype

```
bool FAndroidTargetPlatformControls::SupportsVariants() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932836)

<a id="sym-932864"></a>

## FAndroidTargetPlatformControls::GetBuildProjectSettingKeys

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 105 · function

```
void FAndroidTargetPlatformControls::GetBuildProjectSettingKeys(FString & OutSection,TArray<FString> & InBoolKeys,TArray<FString> & InIntKeys,TArray<FString> & InStringKeys) const
```

AST · строки 105–111

```
107 Записывает в OutSection значение TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings")
108 Вызывает InBoolKeys.Add(TEXT("bBuildForArm64"))
108 Вызывает InBoolKeys.Add(TEXT("bBuildForX8664"))
109 Вызывает InBoolKeys.Add(TEXT("bBuildForES31"))
109 Вызывает InBoolKeys.Add(TEXT("bBuildWithHiddenSymbolVisibility"))
110 Вызывает InBoolKeys.Add(TEXT("bSaveSymbols"))
110 Вызывает InStringKeys.Add(TEXT("NDKAPILevel"))
```

<a id="sym-932865"></a>

## FAndroidTargetPlatformControls::ShouldExpandTo32Bit

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 113 · prototype

```
bool FAndroidTargetPlatformControls::ShouldExpandTo32Bit(const uint16 * Indices,const int32 NumIndices) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932838)

<a id="sym-932866"></a>

## FAndroidTargetPlatformControls::InitializeDeviceDetection

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 116 · prototype

```
void FAndroidTargetPlatformControls::InitializeDeviceDetection()
```

[Разбор связанной реализации](symbols-0933.md#sym-932837)

<a id="sym-932867"></a>

## FAndroidTargetPlatformControls::CreateTargetDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 120 · prototype

```
FAndroidTargetDevicePtr FAndroidTargetPlatformControls::CreateTargetDevice(const ITargetPlatformControls & InTargetPlatform,const FString & InDeviceId,const FString & InAndroidVariant) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932841)

<a id="sym-932868"></a>

## FAndroidTargetPlatformControls::SupportedByExtensionsString

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 129 · function

```
bool FAndroidTargetPlatformControls::SupportedByExtensionsString(const FString & ExtensionsString,const int GLESVersion) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–132

```
131 Возвращает true
```

<a id="sym-932869"></a>

## FAndroidTargetPlatformControls::HandleTicker

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 135 · prototype

```
bool FAndroidTargetPlatformControls::HandleTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-0933.md#sym-932839)

Комментарий исходника

```
Handles when the ticker fires.
```

<a id="sym-932870"></a>

## FAndroidTargetPlatformControls::CreateNewDevice

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 137 · prototype

```
FAndroidTargetDeviceRef FAndroidTargetPlatformControls::CreateNewDevice(const FAndroidDeviceInfo & DeviceInfo)
```

[Разбор связанной реализации](symbols-0933.md#sym-932840)

<a id="sym-932871"></a>

## FAndroid_DXTTargetPlatformControls::FAndroid_DXTTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 162 · function

```
FAndroid_DXTTargetPlatformControls::FAndroid_DXTTargetPlatformControls(bool bIsClient,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 162–164

```
162 Инициализирует — : FAndroidTargetPlatformControls(bIsClient, TargetPlatformSettings, TEXT("DXT"))
163 Пустое тело функции.
```

<a id="sym-932872"></a>

## FAndroid_DXTTargetPlatformControls::SupportedByExtensionsString

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 166 · function

```
bool FAndroid_DXTTargetPlatformControls::SupportedByExtensionsString(const FString & ExtensionsString,const int GLESVersion) const
```

AST · строки 166–169

```
168 Возвращает (ExtensionsString.Contains(TEXT("GL_NV_texture_compression_s3tc")) || ExtensionsString.Contains(TEXT("GL_EXT_texture_compression_s3tc")))
```

<a id="sym-932873"></a>

## FAndroid_DXTTargetPlatformControls::GetVariantPriority

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 171 · function

```
float FAndroid_DXTTargetPlatformControls::GetVariantPriority() const
```

AST · строки 171–176

```
173 Объявляет — float Priority;
174 Возвращает (GConfig->GetFloat(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("TextureFormatPriority_DXT"), Priority, GEngineIni) ? Priority : 0.6f) * 10.0f + (IsClientOnly() ? 0.25f : 0.5f)
```

<a id="sym-932874"></a>

## FAndroid_DXTTargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 179 · prototype

```
void FAndroid_DXTTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932844)

<a id="sym-932875"></a>

## FAndroid_ASTCTargetPlatformControls::FAndroid_ASTCTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 186 · function

```
FAndroid_ASTCTargetPlatformControls::FAndroid_ASTCTargetPlatformControls(bool bIsClient,ITargetPlatformSettings * TargetPlatformSettings,const TCHAR * OverrideIniPlatformName=TEXT ("ASTC"))
```

AST · строки 186–189

```
187 Инициализирует — : FAndroidTargetPlatformControls(bIsClient, TargetPlatformSettings, OverrideIniPlatformName)
188 Пустое тело функции.
```

<a id="sym-932876"></a>

## FAndroid_ASTCTargetPlatformControls::SupportedByExtensionsString

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 191 · function

```
bool FAndroid_ASTCTargetPlatformControls::SupportedByExtensionsString(const FString & ExtensionsString,const int GLESVersion) const
```

AST · строки 191–194

```
193 Возвращает ExtensionsString.Contains(TEXT("GL_KHR_texture_compression_astc_ldr"))
```

<a id="sym-932877"></a>

## FAndroid_ASTCTargetPlatformControls::GetVariantPriority

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 196 · function

```
float FAndroid_ASTCTargetPlatformControls::GetVariantPriority() const
```

AST · строки 196–201

```
198 Объявляет — float Priority;
199 Возвращает (GConfig->GetFloat(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("TextureFormatPriority_ASTC"), Priority, GEngineIni) ? Priority : 0.9f) * 10.0f + (IsClientOnly() ? 0.25f : 0.5f)
```

<a id="sym-932878"></a>

## FAndroid_ASTCTargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 204 · prototype

```
void FAndroid_ASTCTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932843)

<a id="sym-932879"></a>

## FAndroid_DefaultTargetPlatformControls::FAndroid_DefaultTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 212 · function

```
FAndroid_DefaultTargetPlatformControls::FAndroid_DefaultTargetPlatformControls(bool bIsClient,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 212–215

```
213 Инициализирует — : FAndroid_ASTCTargetPlatformControls(bIsClient, TargetPlatformSettings, nullptr)
214 Пустое тело функции.
```

<a id="sym-932880"></a>

## FAndroid_ETC2TargetPlatformControls::FAndroid_ETC2TargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 222 · function

```
FAndroid_ETC2TargetPlatformControls::FAndroid_ETC2TargetPlatformControls(bool bIsClient,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 222–224

```
222 Инициализирует — : FAndroidTargetPlatformControls(bIsClient, TargetPlatformSettings, TEXT("ETC2"))
223 Пустое тело функции.
```

<a id="sym-932881"></a>

## FAndroid_ETC2TargetPlatformControls::SupportedByExtensionsString

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 226 · function

```
bool FAndroid_ETC2TargetPlatformControls::SupportedByExtensionsString(const FString & ExtensionsString,const int GLESVersion) const
```

AST · строки 226–229

```
228 Возвращает GLESVersion >= 0x30000
```

<a id="sym-932882"></a>

## FAndroid_ETC2TargetPlatformControls::GetVariantPriority

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 231 · function

```
float FAndroid_ETC2TargetPlatformControls::GetVariantPriority() const
```

AST · строки 231–236

```
233 Объявляет — float Priority;
234 Возвращает (GConfig->GetFloat(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("TextureFormatPriority_ETC2"), Priority, GEngineIni) ? Priority : 0.2f) * 10.0f + (IsClientOnly() ? 0.25f : 0.5f)
```

<a id="sym-932883"></a>

## FAndroid_ETC2TargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 239 · prototype

```
void FAndroid_ETC2TargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932845)

<a id="sym-932884"></a>

## FAndroid_MultiTargetPlatformControls::FAndroid_MultiTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 249 · function

```
FAndroid_MultiTargetPlatformControls::FAndroid_MultiTargetPlatformControls(bool bIsClient,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 249–251

```
249 Инициализирует — : FAndroidTargetPlatformControls(bIsClient, TargetPlatformSettings, TEXT("Multi"))
250 Пустое тело функции.
```

<a id="sym-932885"></a>

## FAndroid_MultiTargetPlatformControls::LoadFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 254 · function

```
void FAndroid_MultiTargetPlatformControls::LoadFormats(TArray<FAndroidTargetPlatformControls * > SingleFormatTPs)
```

AST · строки 254–300

```
258 Вызывает SingleFormatTPs.Sort([](const FAndroidTargetPlatformControls& A, const FAndroidTargetPlatformControls& B) { float PriorityA = 0.f; float PriorityB = 0.f; FString VariantA = A.GetAndroidVariantName().Replace(TEXT("Client"), TEXT("")); FString VariantB = B.GetAndroidVariantName().Replace(TEXT("Client"), TEXT("")); GConfig->GetFloat(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), *(FString(TEXT("TextureFormatPriority_")) + VariantA), PriorityA, GEngineIni); GConfig->GetFloat(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), *(FString(TEXT("TextureFormatPriority_")) + VariantB), PriorityB, GEngineIni); return PriorityA > PriorityB; })
269 Вызывает FormatTargetPlatforms.Empty()
270 Записывает в FormatTargetString значение TEXT("")
272 Объявляет — TSet<FString> SeenFormats;
275 Перебор — for (FAndroidTargetPlatformControls* SingleFormatTP : SingleFormatTPs)
278   Если (SeenFormats.Contains(SingleFormatTP->GetAndroidVariantName()))
280     Переходит к следующей итерации — continue;
282   Вызывает SeenFormats.Add(SingleFormatTP->GetAndroidVariantName())
284   Объявляет — bool bEnabled = false;
285   Объявляет — FString SettingsName = FString(TEXT("bMultiTargetFormat_")) + *SingleFormatTP->GetAndroidVariantName();
286   Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), *SettingsName, bEnabled, GEngineIni)
287   Если (bEnabled)
289     Если (FormatTargetPlatforms.Num())
291       Обновляет FormatTargetString операцией += с TEXT(",")
293     Обновляет FormatTargetString операцией += с SingleFormatTP->GetAndroidVariantName()
294     Вызывает FormatTargetPlatforms.Add(SingleFormatTP)
299 Вызывает PlatformInfo::UpdatePlatformDisplayName(TEXT("Android_Multi"), DisplayName())
```

<a id="sym-932886"></a>

## FAndroid_MultiTargetPlatformControls::LoadFormats::__anon0bd5631b0102

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 259 · function

```
FAndroid_MultiTargetPlatformControls::LoadFormats::__anon0bd5631b0102(const FAndroidTargetPlatformControls& A, const FAndroidTargetPlatformControls& B)
```

Лямбда AST · строки 259–267

```
258 Захват лямбды — []
260 Объявляет — float PriorityA = 0.f;
261 Объявляет — float PriorityB = 0.f;
262 Объявляет — FString VariantA = A.GetAndroidVariantName().Replace(TEXT("Client"), TEXT(""));
263 Объявляет — FString VariantB = B.GetAndroidVariantName().Replace(TEXT("Client"), TEXT(""));
264 Вызывает GConfig->GetFloat(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), *(FString(TEXT("TextureFormatPriority_")) + VariantA), PriorityA, GEngineIni)
265 Вызывает GConfig->GetFloat(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), *(FString(TEXT("TextureFormatPriority_")) + VariantB), PriorityB, GEngineIni)
266 Возвращает PriorityA > PriorityB
```

<a id="sym-932887"></a>

## FAndroid_MultiTargetPlatformControls::GetVariantPriority

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 302 · function

```
float FAndroid_MultiTargetPlatformControls::GetVariantPriority() const
```

AST · строки 302–306

```
305 Возвращает (IsClientOnly() ? 0.25f : 0.5f)
```

<a id="sym-932888"></a>

## FAndroid_MultiTargetPlatformControls::GetTextureFormats

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 309 · prototype

```
void FAndroid_MultiTargetPlatformControls::GetTextureFormats(const UTexture * Texture,TArray<TArray<FName>> & OutFormats) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932846)

<a id="sym-932889"></a>

## FAndroid_MultiTargetPlatformControls::DisplayName

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControls.h, строка 311 · prototype

```
FText FAndroid_MultiTargetPlatformControls::DisplayName() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932847)

<a id="sym-932890"></a>

## FAndroidTargetPlatformControlsModule::GetTargetPlatforms

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControlsModule.cpp, строка 22 · function

```
void FAndroidTargetPlatformControlsModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-932891"></a>

## FAndroidTargetPlatformControlsModule::~FAndroidTargetPlatformControlsModule

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControlsModule.cpp, строка 27 · function

```
FAndroidTargetPlatformControlsModule::~FAndroidTargetPlatformControlsModule()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-932892"></a>

## FAndroidTargetPlatformControlsModule::GetTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControlsModule.cpp, строка 31 · function

```
void FAndroidTargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

AST · строки 31–71

```
33 Если (FAndroidTargetPlatformControls::IsUsable())
36   Вызывает check(SinglePlatforms.IsEmpty())
38   Объявляет — TMap<EAndroidTextureFormatCategory, ITargetPlatformSettings*> OutMap;
39   Объявляет — ITargetPlatformSettings* OutMulti = nullptr;
40   Объявляет — ITargetPlatformSettings* OutXR = nullptr;
41   Объявляет — IAndroidTargetPlatformSettingsModule* Module = FModuleManager::GetModulePtr<IAndroidTargetPlatformSettingsModule>(PlatformSettingsModuleName);
42   Если (Module != nullptr)
44     Вызывает Module->GetSinglePlatformSettings(OutMap)
45     Записывает в OutMulti значение Module->GetMultiPlatformSettings()
46     Записывает в OutXR значение Module->GetXRPlatformSettings()
49   Цикл — for (int32 Type = 0; Type < 2; Type++)
51     Объявляет — bool bIsClient = Type == 1;
55     Вызывает SinglePlatforms.Add(new FAndroid_DefaultTargetPlatformControls(bIsClient, OutMap[EAndroidTextureFormatCategory::Count]))
56     Вызывает SinglePlatforms.Add(new FAndroid_ASTCTargetPlatformControls(bIsClient, OutMap[EAndroidTextureFormatCategory::ASTC]))
57     Вызывает SinglePlatforms.Add(new FAndroid_DXTTargetPlatformControls(bIsClient, OutMap[EAndroidTextureFormatCategory::DXT]))
58     Вызывает SinglePlatforms.Add(new FAndroid_ETC2TargetPlatformControls(bIsClient, OutMap[EAndroidTextureFormatCategory::ETC2]))
61     Вызывает MultiPlatforms.Add(new FAndroid_MultiTargetPlatformControls(bIsClient, OutMulti))
65   Вызывает TargetPlatforms.Append(SinglePlatforms)
66   Вызывает TargetPlatforms.Append(MultiPlatforms)
69   Вызывает NotifyMultiSelectedFormatsChanged()
```

<a id="sym-932893"></a>

## FAndroidTargetPlatformControlsModule::NotifyMultiSelectedFormatsChanged

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControlsModule.cpp, строка 73 · function

```
void FAndroidTargetPlatformControlsModule::NotifyMultiSelectedFormatsChanged()
```

AST · строки 73–80

```
75 Перебор — for (FAndroid_MultiTargetPlatformControls* TP : MultiPlatforms)
77   Вызывает TP->LoadFormats(SinglePlatforms)
```

<a id="sym-932894"></a>

## IMPLEMENT_MODULE

Source/Developer/Android/AndroidTargetPlatformControls/Private/AndroidTargetPlatformControlsModule.cpp, строка 92 · prototype

```
IMPLEMENT_MODULE(FAndroidTargetPlatformControlsModule,AndroidTargetPlatformControls)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-932895"></a>

## IAndroidTargetPlatformControlsModule::NotifyMultiSelectedFormatsChanged

Source/Developer/Android/AndroidTargetPlatformControls/Public/IAndroidTargetPlatformControlsModule.h, строка 18 · prototype

```
void IAndroidTargetPlatformControlsModule::NotifyMultiSelectedFormatsChanged()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932896"></a>

## FAndroidTargetPlatformSettings::FAndroidTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 10 · function

```
FAndroidTargetPlatformSettings::FAndroidTargetPlatformSettings(const TCHAR * CookFlavor,const TCHAR * OverrideIniPlatformName)
```

AST · строки 10–17

```
11 Инициализирует — : TTargetPlatformSettingsBase(CookFlavor, OverrideIniPlatformName)
13 Ветка препроцессора — #if WITH_ENGINE
14   Записывает в TextureLODSettings значение nullptr
15   Вызывает StaticMeshLODSettings.Initialize(this)
```

<a id="sym-932897"></a>

## FAndroidTargetPlatformSettings::GetIsDistanceField

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 20 · function

```
bool FAndroidTargetPlatformSettings::GetIsDistanceField() const
```

AST · строки 20–37

```
22 Объявляет — static TOptional<bool> bDistanceField;
23 Если (!bDistanceField.IsSet())
25   Записывает в bDistanceField значение false
26   Ветка препроцессора — #if WITH_ENGINE
27     Объявляет — static IConsoleVariable* CvarDistanceFields = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DistanceFields"));
28     Если (CvarDistanceFields != nullptr)
30       Записывает в bDistanceField значение CvarDistanceFields->GetInt() != 0
33     Вызывает GetConfigSystem()->GetBool(TEXT("/Script/Engine.RendererSettings"), TEXT("r.DistanceFields"), bDistanceField.GetValue(), GEngineIni)
36 Возвращает bDistanceField.GetValue()
```

<a id="sym-932898"></a>

## FAndroidTargetPlatformSettings::GetMobileShadingPath

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 39 · function

```
int32 FAndroidTargetPlatformSettings::GetMobileShadingPath() const
```

AST · строки 39–54

```
41 Объявляет — static TOptional<int32> MobileShadingPath;
42 Если (!MobileShadingPath.IsSet())
44   Записывает в MobileShadingPath значение 0
45   Ветка препроцессора — #if WITH_ENGINE
46     Объявляет — static IConsoleVariable* CvarShadingPath = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.ShadingPath"));
47     Если (CvarShadingPath != nullptr)
49       Записывает в MobileShadingPath значение CvarShadingPath->GetPlatformValueVariable(*IniPlatformName())->GetInt()
53 Возвращает MobileShadingPath.GetValue()
```

<a id="sym-932899"></a>

## FAndroidTargetPlatformSettings::GetIsMobileForwardEnableClusteredReflections

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 56 · function

```
bool FAndroidTargetPlatformSettings::GetIsMobileForwardEnableClusteredReflections() const
```

AST · строки 56–71

```
58 Объявляет — static TOptional<bool> bMobileForwardEnableClusteredReflections;
59 Если (!bMobileForwardEnableClusteredReflections.IsSet())
61   Записывает в bMobileForwardEnableClusteredReflections значение false
62   Ветка препроцессора — #if WITH_ENGINE
63     Объявляет — static IConsoleVariable* CvarFwdEnableClusteredReflections = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.Forward.EnableClusteredReflections"));
64     Если (CvarFwdEnableClusteredReflections != nullptr)
66       Записывает в bMobileForwardEnableClusteredReflections значение CvarFwdEnableClusteredReflections->GetPlatformValueVariable(*IniPlatformName())->GetInt() != 0
70 Возвращает bMobileForwardEnableClusteredReflections.GetValue()
```

<a id="sym-932900"></a>

## FAndroidTargetPlatformSettings::UsesDistanceFields

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 73 · function

```
bool FAndroidTargetPlatformSettings::UsesDistanceFields() const
```

Возвращает результат GetIsDistanceField без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает GetIsDistanceField()
```

<a id="sym-932901"></a>

## FAndroidTargetPlatformSettings::SupportsES31

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 78 · function

```
bool FAndroidTargetPlatformSettings::SupportsES31() const
```

AST · строки 78–86

```
81 Объявляет — bool bBuildForES31 = false;
82 Ветка препроцессора — #if WITH_ENGINE
83   Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bBuildForES31"), bBuildForES31, GEngineIni)
85 Возвращает bBuildForES31
```

<a id="sym-932902"></a>

## FAndroidTargetPlatformSettings::SupportsVulkan

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 88 · function

```
bool FAndroidTargetPlatformSettings::SupportsVulkan() const
```

AST · строки 88–96

```
91 Объявляет — bool bSupportsVulkan = false;
92 Ветка препроцессора — #if WITH_ENGINE
93   Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bSupportsVulkan"), bSupportsVulkan, GEngineIni)
95 Возвращает bSupportsVulkan
```

<a id="sym-932903"></a>

## FAndroidTargetPlatformSettings::SupportsVulkanSM5

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 98 · function

```
bool FAndroidTargetPlatformSettings::SupportsVulkanSM5() const
```

AST · строки 98–106

```
101 Объявляет — bool bSupportsMobileVulkanSM5 = false;
102 Ветка препроцессора — #if WITH_ENGINE
103   Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bSupportsVulkanSM5"), bSupportsMobileVulkanSM5, GEngineIni)
105 Возвращает bSupportsMobileVulkanSM5
```

<a id="sym-932904"></a>

## FAndroidTargetPlatformSettings::SupportsFeature

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 108 · function

```
bool FAndroidTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 108–138

```
110 Выбор ветви — switch (Feature)
112   Ветка ETargetPlatformFeatures::Packaging
113   Ветка ETargetPlatformFeatures::DeviceOutputLog
114     Возвращает true
116   Ветка ETargetPlatformFeatures::ShowAggregateDevice
117     Возвращает false
119   Ветка ETargetPlatformFeatures::LowQualityLightmaps
120   Ветка ETargetPlatformFeatures::MobileRendering
121     Возвращает SupportsES31() || SupportsVulkan()
123   Ветка ETargetPlatformFeatures::HighQualityLightmaps
124   Ветка ETargetPlatformFeatures::DeferredRendering
125     Возвращает SupportsVulkanSM5()
127   Ветка ETargetPlatformFeatures::DistanceFieldAO
128     Возвращает UsesDistanceFields()
130   Ветка ETargetPlatformFeatures::NormalmapLAEncodingMode
131     Возвращает SupportsTextureFormatCategory(EAndroidTextureFormatCategory::ASTC)
133   Ветка default
134     Выходит из ближайшего цикла или switch — break;
137 Возвращает TTargetPlatformSettingsBase<FAndroidPlatformProperties>::SupportsFeature(Feature)
```

<a id="sym-932905"></a>

## FAndroidTargetPlatformSettings::GetReflectionCaptureFormats

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 141 · function

```
void FAndroidTargetPlatformSettings::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

AST · строки 141–153

```
143 Объявляет — const bool bMobileDeferredShading = (GetMobileShadingPath() == 1);
145 Если (SupportsVulkanSM5() || bMobileDeferredShading || GetIsMobileForwardEnableClusteredReflections())
148   Вызывает OutFormats.Add(FName(TEXT("FullHDR")))
152 Вызывает OutFormats.Add(FName(TEXT("EncodedHDR")))
```

<a id="sym-932906"></a>

## FAndroidTargetPlatformSettings::GetTextureLODSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 154 · function

```
const UTextureLODSettings & FAndroidTargetPlatformSettings::GetTextureLODSettings() const
```

Границы Ctags · строки 154–157

```
156 Возвращает *TextureLODSettings
```

<a id="sym-932907"></a>

## FAndroidTargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 160 · function

```
void FAndroidTargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 160–180

```
162 Объявляет — static FName NAME_SF_VULKAN_ES31_ANDROID(TEXT("SF_VULKAN_ES31_ANDROID"));
163 Объявляет — static FName NAME_GLSL_ES3_1_ANDROID(TEXT("GLSL_ES3_1_ANDROID"));
164 Объявляет — static FName NAME_SF_VULKAN_SM5_ANDROID(TEXT("SF_VULKAN_SM5_ANDROID"));
166 Если (SupportsVulkan())
168   Вызывает OutFormats.AddUnique(NAME_SF_VULKAN_ES31_ANDROID)
171 Если (SupportsVulkanSM5())
173   Вызывает OutFormats.AddUnique(NAME_SF_VULKAN_SM5_ANDROID)
176 Если (SupportsES31())
178   Вызывает OutFormats.AddUnique(NAME_GLSL_ES3_1_ANDROID)
```

<a id="sym-932908"></a>

## FAndroidTargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 182 · function

```
void FAndroidTargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

Передаёт управление GetAllPossibleShaderFormats с аргументами OutFormats. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает GetAllPossibleShaderFormats(OutFormats)
```

<a id="sym-932909"></a>

## FAndroidTargetPlatformSettings::GetStaticMeshLODSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettings.cpp, строка 189 · function

```
const FStaticMeshLODSettings & FAndroidTargetPlatformSettings::GetStaticMeshLODSettings() const
```

Границы Ctags · строки 189–192

```
191 Возвращает StaticMeshLODSettings
```

<a id="sym-932910"></a>

## FAndroidTargetPlatformSettingsModule::~FAndroidTargetPlatformSettingsModule

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettingsModule.cpp, строка 22 · function

```
FAndroidTargetPlatformSettingsModule::~FAndroidTargetPlatformSettingsModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-932911"></a>

## FAndroidTargetPlatformSettingsModule::GetTargetPlatforms

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettingsModule.cpp, строка 27 · function

```
void FAndroidTargetPlatformSettingsModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-932912"></a>

## FAndroidTargetPlatformSettingsModule::GetSinglePlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettingsModule.cpp, строка 31 · function

```
void FAndroidTargetPlatformSettingsModule::GetSinglePlatformSettings(TMap<EAndroidTextureFormatCategory,ITargetPlatformSettings * > & OutMap)
```

Выполняет присваивание OutMap из SinglePlatformSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в OutMap значение SinglePlatformSettings
```

<a id="sym-932913"></a>

## FAndroidTargetPlatformSettingsModule::GetMultiPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettingsModule.cpp, строка 36 · function

```
ITargetPlatformSettings * FAndroidTargetPlatformSettingsModule::GetMultiPlatformSettings()
```

AST · строки 36–39

```
38 Возвращает MultiTargetPlatformSettings
```

<a id="sym-932914"></a>

## FAndroidTargetPlatformSettingsModule::GetXRPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettingsModule.cpp, строка 41 · function

```
ITargetPlatformSettings * FAndroidTargetPlatformSettingsModule::GetXRPlatformSettings()
```

AST · строки 41–44

```
43 Возвращает XRTargetPlatformSettings
```

<a id="sym-932915"></a>

## FAndroidTargetPlatformSettingsModule::GetTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettingsModule.cpp, строка 47 · function

```
void FAndroidTargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

AST · строки 47–72

```
49 Объявляет — ITargetPlatformSettings* VanillaTP = new FAndroidTargetPlatformSettings();
50 Вызывает TargetPlatforms.Add(VanillaTP)
51 Вызывает SinglePlatformSettings.Add(EAndroidTextureFormatCategory::Count, VanillaTP)
53 Объявляет — ITargetPlatformSettings* DXTTP = new FAndroid_DXTTargetPlatformSettings();
54 Вызывает TargetPlatforms.Add(DXTTP)
55 Вызывает SinglePlatformSettings.Add(EAndroidTextureFormatCategory::DXT, DXTTP)
57 Объявляет — ITargetPlatformSettings* ETC2TP = new FAndroid_ETC2TargetPlatformSettings();
58 Вызывает TargetPlatforms.Add(ETC2TP)
59 Вызывает SinglePlatformSettings.Add(EAndroidTextureFormatCategory::ETC2, ETC2TP)
61 Объявляет — ITargetPlatformSettings*ASTCTP = new FAndroid_ASTCTargetPlatformSettings();
62 Вызывает TargetPlatforms.Add(ASTCTP)
63 Вызывает SinglePlatformSettings.Add(EAndroidTextureFormatCategory::ASTC, ASTCTP)
65 Объявляет — ITargetPlatformSettings* MultiTP = new FAndroid_MultiTargetPlatformSettings();
66 Вызывает TargetPlatforms.Add(MultiTP)
67 Записывает в MultiTargetPlatformSettings значение MultiTP
69 Объявляет — ITargetPlatformSettings* OpenXRTP = new FAndroid_OpenXRTargetPlatformSettings();
70 Вызывает TargetPlatforms.Add(OpenXRTP)
71 Записывает в XRTargetPlatformSettings значение OpenXRTP
```

<a id="sym-932916"></a>

## IMPLEMENT_MODULE

Source/Developer/Android/AndroidTargetPlatformSettings/Private/AndroidTargetPlatformSettingsModule.cpp, строка 79 · prototype

```
IMPLEMENT_MODULE(FAndroidTargetPlatformSettingsModule,AndroidTargetPlatformSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-932917"></a>

## FAndroidTargetPlatformSettings::FAndroidTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 99 · prototype

```
FAndroidTargetPlatformSettings::FAndroidTargetPlatformSettings(const TCHAR * CookFlavor=nullptr,const TCHAR * OverrideIniPlatformName=nullptr)
```

[Разбор связанной реализации](symbols-0933.md#sym-932896)

<a id="sym-932918"></a>

## FAndroidTargetPlatformSettings::~FAndroidTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 104 · prototype

```
FAndroidTargetPlatformSettings::~FAndroidTargetPlatformSettings()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-932919"></a>

## FAndroidTargetPlatformSettings::SupportsTextureFormatCategory

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 106 · function

```
bool FAndroidTargetPlatformSettings::SupportsTextureFormatCategory(EAndroidTextureFormatCategory Category) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-932920"></a>

## FAndroidTargetPlatformSettings::SupportsFeature

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 111 · prototype

```
bool FAndroidTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932904)

<a id="sym-932921"></a>

## FAndroidTargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 112 · prototype

```
void FAndroidTargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932907)

<a id="sym-932922"></a>

## FAndroidTargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 113 · prototype

```
void FAndroidTargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932908)

<a id="sym-932923"></a>

## FAndroidTargetPlatformSettings::UsesRayTracing

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 115 · function

```
bool FAndroidTargetPlatformSettings::UsesRayTracing() const
```

AST · строки 115–121

```
117 Объявляет — bool bEnableRayTracing = false;
118 Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bEnableRayTracing"), bEnableRayTracing, GEngineIni)
120 Возвращает bEnableRayTracing
```

<a id="sym-932924"></a>

## FAndroidTargetPlatformSettings::GetRayTracingMode

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 123 · function

```
ERayTracingRuntimeMode FAndroidTargetPlatformSettings::GetRayTracingMode() const
```

AST · строки 123–126

```
125 Возвращает UsesRayTracing() ? ERayTracingRuntimeMode::Inline : ERayTracingRuntimeMode::Disabled
```

<a id="sym-932925"></a>

## FAndroidTargetPlatformSettings::GetReflectionCaptureFormats

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 129 · prototype

```
void FAndroidTargetPlatformSettings::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0933.md#sym-932905)

<a id="sym-932926"></a>

## FAndroidTargetPlatformSettings::GetTextureLODSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 130 · prototype

```
const UTextureLODSettings & FAndroidTargetPlatformSettings::GetTextureLODSettings() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932906)

<a id="sym-932927"></a>

## FAndroidTargetPlatformSettings::RegisterTextureLODSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 131 · function

```
void FAndroidTargetPlatformSettings::RegisterTextureLODSettings(const UTextureLODSettings * InTextureLODSettings)
```

Выполняет присваивание TextureLODSettings из InTextureLODSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в TextureLODSettings значение InTextureLODSettings
```

<a id="sym-932928"></a>

## FAndroidTargetPlatformSettings::GetStaticMeshLODSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 135 · prototype

```
const class FStaticMeshLODSettings & FAndroidTargetPlatformSettings::GetStaticMeshLODSettings() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932909)

<a id="sym-932929"></a>

## FAndroidTargetPlatformSettings::SupportsES31

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 138 · prototype

```
bool FAndroidTargetPlatformSettings::SupportsES31() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932901)

Комментарий исходника

```
query for rendering mode support
```

<a id="sym-932930"></a>

## FAndroidTargetPlatformSettings::SupportsVulkan

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 139 · prototype

```
bool FAndroidTargetPlatformSettings::SupportsVulkan() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932902)

<a id="sym-932931"></a>

## FAndroidTargetPlatformSettings::SupportsVulkanSM5

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 140 · prototype

```
bool FAndroidTargetPlatformSettings::SupportsVulkanSM5() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932903)

<a id="sym-932932"></a>

## FAndroidTargetPlatformSettings::UsesDistanceFields

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 142 · prototype

```
bool FAndroidTargetPlatformSettings::UsesDistanceFields() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932900)

<a id="sym-932933"></a>

## FAndroidTargetPlatformSettings::GetIsDistanceField

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 153 · prototype

```
bool FAndroidTargetPlatformSettings::GetIsDistanceField() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932897)

<a id="sym-932934"></a>

## FAndroidTargetPlatformSettings::GetMobileShadingPath

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 154 · prototype

```
int32 FAndroidTargetPlatformSettings::GetMobileShadingPath() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932898)

<a id="sym-932935"></a>

## FAndroidTargetPlatformSettings::GetIsMobileForwardEnableClusteredReflections

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 155 · prototype

```
bool FAndroidTargetPlatformSettings::GetIsMobileForwardEnableClusteredReflections() const
```

[Разбор связанной реализации](symbols-0933.md#sym-932899)

<a id="sym-932936"></a>

## FAndroid_DXTTargetPlatformSettings::FAndroid_DXTTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 161 · function

```
FAndroid_DXTTargetPlatformSettings::FAndroid_DXTTargetPlatformSettings()
```

AST · строки 161–163

```
161 Инициализирует — : FAndroidTargetPlatformSettings(TEXT("DXT"))
162 Пустое тело функции.
```

<a id="sym-932937"></a>

## FAndroid_DXTTargetPlatformSettings::SupportsTextureFormatCategory

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 165 · function

```
bool FAndroid_DXTTargetPlatformSettings::SupportsTextureFormatCategory(EAndroidTextureFormatCategory Category) const
```

Результат определяет оператор == для левого операнда Category и правого операнда EAndroidTextureFormatCategory::DXT.

AST · строки 165–168

```
167 Возвращает Category == EAndroidTextureFormatCategory::DXT
```

<a id="sym-932938"></a>

## FAndroid_ASTCTargetPlatformSettings::FAndroid_ASTCTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 174 · function

```
FAndroid_ASTCTargetPlatformSettings::FAndroid_ASTCTargetPlatformSettings(const TCHAR * Name=TEXT ("ASTC"))
```

AST · строки 174–176

```
174 Инициализирует — : FAndroidTargetPlatformSettings(Name)
175 Пустое тело функции.
```

<a id="sym-932939"></a>

## FAndroid_ASTCTargetPlatformSettings::SupportsTextureFormatCategory

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 178 · function

```
bool FAndroid_ASTCTargetPlatformSettings::SupportsTextureFormatCategory(EAndroidTextureFormatCategory Category) const
```

Результат определяет оператор == для левого операнда Category и правого операнда EAndroidTextureFormatCategory::ASTC.

AST · строки 178–181

```
180 Возвращает Category == EAndroidTextureFormatCategory::ASTC
```

<a id="sym-932940"></a>

## FAndroid_ETC2TargetPlatformSettings::FAndroid_ETC2TargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 189 · function

```
FAndroid_ETC2TargetPlatformSettings::FAndroid_ETC2TargetPlatformSettings()
```

AST · строки 189–191

```
189 Инициализирует — : FAndroidTargetPlatformSettings(TEXT("ETC2"))
190 Пустое тело функции.
```

<a id="sym-932941"></a>

## FAndroid_ETC2TargetPlatformSettings::SupportsTextureFormatCategory

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 193 · function

```
bool FAndroid_ETC2TargetPlatformSettings::SupportsTextureFormatCategory(EAndroidTextureFormatCategory Category) const
```

Результат определяет оператор == для левого операнда Category и правого операнда EAndroidTextureFormatCategory::ETC2.

AST · строки 193–196

```
195 Возвращает Category == EAndroidTextureFormatCategory::ETC2
```

<a id="sym-932942"></a>

## FAndroid_MultiTargetPlatformSettings::FAndroid_MultiTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 203 · function

```
FAndroid_MultiTargetPlatformSettings::FAndroid_MultiTargetPlatformSettings()
```

AST · строки 203–205

```
203 Инициализирует — : FAndroidTargetPlatformSettings(TEXT("Multi"))
204 Пустое тело функции.
```

<a id="sym-932943"></a>

## FAndroid_MultiTargetPlatformSettings::SupportsFeature

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 207 · function

```
bool FAndroid_MultiTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 207–216

```
211 Если (Feature == ETargetPlatformFeatures::NormalmapLAEncodingMode)
213   Возвращает false
215 Возвращает FAndroidTargetPlatformSettings::SupportsFeature(Feature)
```

<a id="sym-932944"></a>

## FAndroid_OpenXRTargetPlatformSettings::FAndroid_OpenXRTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/AndroidTargetPlatformSettings.h, строка 223 · function

```
FAndroid_OpenXRTargetPlatformSettings::FAndroid_OpenXRTargetPlatformSettings()
```

AST · строки 223–225

```
223 Инициализирует — : FAndroid_ASTCTargetPlatformSettings(TEXT("OpenXR"))
224 Пустое тело функции.
```

<a id="sym-932945"></a>

## IAndroidTargetPlatformSettingsModule::GetSinglePlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/IAndroidTargetPlatformSettingsModule.h, строка 16 · prototype

```
void IAndroidTargetPlatformSettingsModule::GetSinglePlatformSettings(TMap<EAndroidTextureFormatCategory,ITargetPlatformSettings * > & OutMap)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932946"></a>

## IAndroidTargetPlatformSettingsModule::GetMultiPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/IAndroidTargetPlatformSettingsModule.h, строка 17 · prototype

```
ITargetPlatformSettings * IAndroidTargetPlatformSettingsModule::GetMultiPlatformSettings()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932947"></a>

## IAndroidTargetPlatformSettingsModule::GetXRPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/Public/IAndroidTargetPlatformSettingsModule.h, строка 18 · prototype

```
ITargetPlatformSettings * IAndroidTargetPlatformSettingsModule::GetXRPlatformSettings()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-932948"></a>

## StartAndroidPortForwarder

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 18 · prototype

```
void StartAndroidPortForwarder(LogCallback Callback,void * UsrPtr,const char * ADBPath,const uint32_t * ADBServerPortOpt,uint32_t ZenServerPort)
```

[Разбор связанной реализации](symbols-0933.md#sym-932964)

<a id="sym-932949"></a>

## StopAndroidPortForwarder

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 19 · prototype

```
void StopAndroidPortForwarder()
```

[Разбор связанной реализации](symbols-0933.md#sym-932965)

<a id="sym-932950"></a>

## LogMessage

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 27 · function

```
void LogMessage(zen::TransportLogger * Logger,const zen::TransportLogger::LogLevel Level,const char * Format,...)
```

AST · строки 27–46

```
29 Объявляет — char Buffer[1024];
31 Объявляет — va_list Args;
32 Вызывает va_start(Args, Format)
33 Объявляет — const int RequiredSize = vsnprintf(Buffer, sizeof(Buffer), Format, Args);
34 Если (RequiredSize < sizeof(Buffer))
36   Вызывает Logger->LogMessage(Level, Buffer)
38 Иначе
40   Объявляет — char* AllocBuffer = (char*)malloc(RequiredSize + 1);
41   Вызывает vsnprintf(AllocBuffer, RequiredSize + 1, Format, Args)
42   Вызывает Logger->LogMessage(Level, AllocBuffer)
43   Вызывает free(AllocBuffer)
45 Вызывает va_end(Args)
```

<a id="sym-932951"></a>

## ZenServerAdapter::ZenServerAdapter

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 55 · function

```
ZenServerAdapter::ZenServerAdapter(zen::TransportLogger * InLogger)
```

AST · строки 55–58

```
56 Инициализирует — : Logger(InLogger)
57 Пустое тело функции.
```

<a id="sym-932952"></a>

## ZenServerAdapter::~ZenServerAdapter

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 59 · prototype

```
ZenServerAdapter::~ZenServerAdapter()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-932953"></a>

## ZenServerAdapter::AddRef

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 61 · function

```
uint32_t ZenServerAdapter::AddRef() const
```

AST · строки 61–64

```
63 Возвращает const_cast<ZenServerAdapter*>(this)->ReferenceCount.fetch_add(1) + 1
```

<a id="sym-932954"></a>

## ZenServerAdapter::Release

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 66 · function

```
uint32_t ZenServerAdapter::Release() const
```

AST · строки 66–74

```
68 Объявляет — const uint32_t RefCount = const_cast<ZenServerAdapter*>(this)->ReferenceCount.fetch_sub(1);
69 Если (RefCount <= 1)
71   Операция — delete this
73 Возвращает RefCount - 1
```

<a id="sym-932955"></a>

## ZenServerAdapter::Configure

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 76 · function

```
void ZenServerAdapter::Configure(const char * OptionTag,const char * OptionValue)
```

AST · строки 76–101

```
78 Если (!strcmp(OptionTag, "port"))
80   Если (!ParseOption(OptionValue, ZenServerPort))
82     Вызывает LOG_ERR(Logger, "Can't parse zen server port value '%s'", OptionValue)
85 Иначе
85   Если (!strcmp(OptionTag, "adb_server_port"))
87     Объявляет — uint32_t ServerPortTemp = 0;
88     Если (ParseOption(OptionValue, ServerPortTemp))
90       Записывает в ADBServerPort значение ServerPortTemp
92     Иначе
94       Вызывает LOG_ERR(Logger, "Can't parse adb server port value '%s'", OptionValue)
97   Иначе
97     Если (!strcmp(OptionTag, "adb_path"))
99       Записывает в ADBPath значение std::string(OptionValue)
```

<a id="sym-932956"></a>

## ZenServerAdapter::Initialize

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 103 · function

```
void ZenServerAdapter::Initialize(zen::TransportServer * ServerInterface)
```

AST · строки 103–114

```
105 Объявляет — uint32_t ADBServerPortTemp = ADBServerPort.value_or(0);
106 Объявляет — const uint32_t* ADBServerPortTempPtr = ADBServerPort.has_value() ? &ADBServerPortTemp : nullptr;
108 Вызывает StartAndroidPortForwarder( [](void* ThisPtr, int32_t Level, const char* Buffer) { static_cast<ZenServerAdapter*>(ThisPtr)->Logger->LogMessage(Level == 1 ? zen::TransportLogger::LogLevel::Err : zen::TransportLogger::LogLevel::Info, Buffer); }, this, ADBPath.has_value() ? ADBPath.value().c_str() : nullptr, ADBServerPortTempPtr, ZenServerPort)
```

<a id="sym-932957"></a>

## ZenServerAdapter::Initialize::__anon028f9e570102

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 110 · function

```
ZenServerAdapter::Initialize::__anon028f9e570102(void* ThisPtr, int32_t Level, const char* Buffer)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — []
111 Вызывает static_cast<ZenServerAdapter*>(ThisPtr)->Logger->LogMessage(Level == 1 ? zen::TransportLogger::LogLevel::Err : zen::TransportLogger::LogLevel::Info, Buffer)
```

<a id="sym-932958"></a>

## ZenServerAdapter::Shutdown

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 116 · function

```
void ZenServerAdapter::Shutdown()
```

Передаёт управление StopAndroidPortForwarder без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает StopAndroidPortForwarder()
```

<a id="sym-932959"></a>

## ZenServerAdapter::GetDebugName

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 121 · function

```
const char * ZenServerAdapter::GetDebugName()
```

AST · строки 121–124

```
123 Возвращает "AndroidPortForwarder"
```

<a id="sym-932960"></a>

## ZenServerAdapter::IsAvailable

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 126 · function

```
bool ZenServerAdapter::IsAvailable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–129

```
128 Возвращает true
```

<a id="sym-932961"></a>

## ZenServerAdapter::ParseOption

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 138 · function

```
bool ZenServerAdapter::ParseOption(const char * Option,uint32_t & Result)
```

AST · строки 138–150

```
140 Объявляет — char* EndPtr = nullptr;
141 Объявляет — const unsigned long Value = std::strtoul(Option, &EndPtr, 10);
143 Если (Option == EndPtr || Value > UINT32_MAX)
145   Возвращает false
148 Записывает в Result значение static_cast<uint32_t>(Value)
149 Возвращает true
```

<a id="sym-932962"></a>

## GetTransportPluginVersion

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 159 · function

```
DLL_TRANSPORT_API void GetTransportPluginVersion(uint32_t * OutApiVersion,uint32_t * OutPluginVersion)
```

AST · строки 159–170

```
161 Если (OutApiVersion != nullptr)
163   Записывает в *OutApiVersion значение zen::kTransportApiVersion
166 Если (OutPluginVersion != nullptr)
168   Записывает в *OutPluginVersion значение kPluginVersion
```

<a id="sym-932963"></a>

## CreateTransportPlugin

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 172 · function

```
DLL_TRANSPORT_API zen::TransportPlugin * CreateTransportPlugin(zen::TransportLogger * Logger)
```

Границы Ctags · строки 172–175

```
174 Возвращает new ZenServerAdapter(Logger)
```

<a id="sym-932964"></a>

## StartAndroidPortForwarder

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 181 · function

```
void StartAndroidPortForwarder(LogCallback Callback,void * UsrPtr,const char * ADBServerPortOpt,const uint32_t * ADBServerPortOpt,uint32_t ZenServerPort)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-932965"></a>

## StopAndroidPortForwarder

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 182 · function

```
void StopAndroidPortForwarder()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-932966"></a>

## StubTransportLogger::LogMessage

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 188 · function

```
void StubTransportLogger::LogMessage(LogLevel Level,const char * Message)
```

AST · строки 188–188

```
188 Вызывает printf("%u %s\n", (uint8_t)Level, Message)
```

<a id="sym-932967"></a>

## main

Source/Developer/Android/AndroidZenServerPlugin/ZenServerAdapter/ZenServerAdapter.cpp, строка 191 · function

```
int main()
```

AST · строки 191–201

```
193 Объявляет — auto Plugin = CreateTransportPlugin(new StubTransportLogger);
194 Вызывает Plugin->Configure("port", "abc")
195 Вызывает Plugin->Initialize(nullptr)
196 Цикл с условием — while (true)
198   Вызывает Sleep(100)
200 Возвращает 0
```

<a id="sym-932968"></a>

## UAnimDataController::SetModel

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 26 · function

```
void UAnimDataController::SetModel(TScriptInterface<IAnimationDataModel> InModel)
```

AST · строки 26–37

```
28 Если (Model != nullptr)
30   Вызывает Model->GetModifiedEvent().RemoveAll(this)
33 Записывает в ModelInterface значение InModel
34 Записывает в Model значение CastChecked<UAnimDataModel>(InModel.GetObject(), ECastCheckedType::NullAllowed)
36 Вызывает ChangeTransactor.SetTransactionObject(Model.Get())
```

<a id="sym-932969"></a>

## UAnimDataController::OpenBracket

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 39 · function

```
void UAnimDataController::OpenBracket(const FText & InTitle,bool bShouldTransact)
```

AST · строки 39–64

```
41 Вызывает ValidateModel()
43 Если (BracketDepth == 0)
45   Записывает в bShouldTransactBracket значение bShouldTransact
48 Если (UE::FChangeTransactor::CanTransactChanges() && !ChangeTransactor.IsTransactionPending() && ShouldTransact(bShouldTransact))
50   Вызывает ChangeTransactor.OpenTransaction(InTitle)
52   Вызывает ConditionalAction<UE::Anim::FCloseBracketAction>(bShouldTransact, InTitle.ToString())
55 Если (BracketDepth == 0)
57   Объявляет — FBracketPayload Payload;
58   Записывает в Payload.Description значение InTitle.ToString()
60   Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::BracketOpened, Payload)
63 Операция — ++BracketDepth
```

<a id="sym-932970"></a>

## UAnimDataController::CloseBracket

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 66 · function

```
void UAnimDataController::CloseBracket(bool bShouldTransact)
```

AST · строки 66–93

```
68 Вызывает ValidateModel()
70 Если (BracketDepth == 0)
72   Вызывает Report(ELogVerbosity::Error, LOCTEXT("NoExistingBracketError", "Attempt to close bracket that was not previously opened"))
73   Завершает вызов без значения
76 Операция — --BracketDepth
78 Если (BracketDepth == 0)
80   Если (UE::FChangeTransactor::CanTransactChanges() && ShouldTransact(bShouldTransact && bShouldTransactBracket))
82     Вызывает ensure(ChangeTransactor.IsTransactionPending())
84     Вызывает ConditionalAction<UE::Anim::FOpenBracketAction>(bShouldTransact, TEXT("Open Bracket"))
86     Вызывает ChangeTransactor.CloseTransaction()
89   Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::BracketClosed)
91   Записывает в bShouldTransactBracket значение false
```

<a id="sym-932971"></a>

## UAnimDataController::SetNumberOfFrames

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 95 · function

```
void UAnimDataController::SetNumberOfFrames(FFrameNumber Length,bool bShouldTransact)
```

AST · строки 95–106

```
97 Вызывает ValidateModel()
98 Объявляет — const FFrameNumber CurrentNumberOfFrames = Model->GetNumberOfFrames();
100 Объявляет — const int32 DeltaFrames = FMath::Abs(Length.Value - CurrentNumberOfFrames.Value);
102 Объявляет — const FFrameNumber T0 = Length > CurrentNumberOfFrames ? CurrentNumberOfFrames : CurrentNumberOfFrames - DeltaFrames;
103 Объявляет — const FFrameNumber T1 = Length > CurrentNumberOfFrames ? Length : CurrentNumberOfFrames;
105 Вызывает ResizeNumberOfFrames(Length, T0, T1, bShouldTransact)
```

<a id="sym-932972"></a>

## UAnimDataController::ResizeNumberOfFrames

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 108 · function

```
void UAnimDataController::ResizeNumberOfFrames(FFrameNumber NewLength,FFrameNumber T0,FFrameNumber T1,bool bShouldTransact)
```

AST с фрагментами · строки 108–165

```
110 Вызывает ValidateModel()
112 Объявляет — const TRange<FFrameNumber> PlayRange(TRange<FFrameNumber>::BoundsType::Inclusive(0), TRange<FFrameNumber>::BoundsType::Exclusive(FMath::Max(1, Model->GetNumberOfKeys())));
113 Если (NewLength >= 0)
115   Если (NewLength != Model->GetNumberOfFrames())
118     Если (PlayRange.Contains(T0))
121       Если (T0 < T1)
123         Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("ResizePlayLength", "Resizing Play Length"), bShouldTransact);
125         Объявляет — const FFrameRate CurrentFrameRate = Model->GetFrameRate();
126         Объявляет — const FFrameNumber CurrentNumberOfFrames = Model->GetNumberOfFrames();
128         Объявляет — FSequenceLengthChangedPayload Payload;
129         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Payload.T0 = static_cast<float>(CurrentFrameRate.AsSeconds(T0));
131         Записывает в Payload.T1 значение static_cast<float>(CurrentFrameRate.AsSeconds(T1))
132         Записывает в Payload.PreviousLength значение static_cast<float>(CurrentFrameRate.AsSeconds(CurrentNumberOfFrames))
133         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Payload.PreviousNumberOfFrames = CurrentNumberOfFrames;
136         Записывает в Payload.Frame0 значение T0
137         Записывает в Payload.Frame1 значение T1
139         Вызывает ConditionalAction<UE::Anim::FResizePlayLengthInFramesAction>(bShouldTransact, Model.Get(), Payload.Frame0, Payload.Frame1)
141         Записывает в Model->NumberOfFrames значение NewLength.Value
142         Записывает в Model->NumberOfKeys значение Model->NumberOfFrames + 1
144         Вызывает Model->GetNotifier().Notify<FSequenceLengthChangedPayload>(EAnimDataModelNotifyType::SequenceLengthChanged, Payload)
146       Иначе
148         Вызывает ReportErrorf(LOCTEXT("InvalidEndTimeError", "Invalid T1, smaller that T0 value: T0 {0}, T1 {1}"), FText::AsNumber(T0.Value), FText::AsNumber(T0.Value))
151     Иначе
153       Вызывает ReportErrorf(LOCTEXT("InvalidStartTimeError", "Invalid T0, not within existing play range: T0 {0}, Play Length {1}"), FText::AsNumber(T0.Value), FText::AsNumber(Model->GetPlayLength()))
156   Иначе
156     Если (Model->bPopulated)
158       Вызывает Reportf(ELogVerbosity::Display,LOCTEXT("SamePlayLengthWarning", "New play length is same as existing one: {0} frames"), FText::AsNumber(NewLength.Value))
161 Иначе
163   Вызывает ReportErrorf(LOCTEXT("InvalidPlayLengthError", "Invalid play length value provided: {0} frames"), FText::AsNumber(NewLength.Value))
```

<a id="sym-932973"></a>

## UAnimDataController::ResizeInFrames

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 167 · function

```
void UAnimDataController::ResizeInFrames(FFrameNumber NewLength,FFrameNumber T0,FFrameNumber T1,bool bShouldTransact)
```

AST · строки 167–212

```
169 Вызывает ValidateModel()
171 Объявляет — const int32 CurrentNumberOFrames = Model->GetNumberOfFrames();
173 Объявляет — const TRange<FFrameNumber> PlayRange(TRange<FFrameNumber>::BoundsType::Inclusive(0), TRange<FFrameNumber>::BoundsType::Exclusive(FMath::Max(1,Model->GetNumberOfKeys())));
174 Если (NewLength >= 0)
176   Если (NewLength != Model->GetNumberOfFrames())
179     Если (PlayRange.Contains(T0))
182       Если (T0 < T1)
184         Объявляет — FBracket Bracket = ConditionalBracket(LOCTEXT("ResizeModel", "Resizing Animation Data"), bShouldTransact);
186         Объявляет — const bool bInserted = NewLength > CurrentNumberOFrames;
187         Вызывает ResizeNumberOfFrames(NewLength, T0, T1, bShouldTransact)
189         Объявляет — const FFrameRate CurrentFrameRate = Model->GetFrameRate();
190         Вызывает ResizeCurves(static_cast<float>(CurrentFrameRate.AsSeconds(NewLength)), bInserted, static_cast<float>(CurrentFrameRate.AsSeconds(T0)), static_cast<float>(CurrentFrameRate.AsSeconds(T1)), bShouldTransact)
191         Вызывает ResizeAttributes(static_cast<float>(CurrentFrameRate.AsSeconds(NewLength)), bInserted, static_cast<float>(CurrentFrameRate.AsSeconds(T0)), static_cast<float>(CurrentFrameRate.AsSeconds(T1)), bShouldTransact)
193       Иначе
195         Вызывает ReportErrorf(LOCTEXT("InvalidEndTimeError", "Invalid T1, smaller that T0 value: T0 {0}, T1 {1}"), FText::AsNumber(T0.Value), FText::AsNumber(T1.Value))
198     Иначе
200       Вызывает ReportErrorf(LOCTEXT("InvalidStartTimeError", "Invalid T0, not within existing play range: T0 {0}, Play Length {1}"), FText::AsNumber(T0.Value), FText::AsNumber(CurrentNumberOFrames))
203   Иначе
203     Если (Model->bPopulated)
205       Вызывает Reportf(ELogVerbosity::Display,LOCTEXT("SameGetPlayLengthWarning", "New play length is same as existing one: {0} frames"), FText::AsNumber(CurrentNumberOFrames))
208 Иначе
210   Вызывает ReportErrorf(LOCTEXT("InvalidGetPlayLengthError", "Invalid play length value provided: {0} frames"), FText::AsNumber(CurrentNumberOFrames))
```

<a id="sym-932974"></a>

## UAnimDataController::SetPlayLength

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 214 · function

```
void UAnimDataController::SetPlayLength(float Length,bool bShouldTransact)
```

AST · строки 214–217

```
216 Вызывает SetNumberOfFrames(ConvertSecondsToFrameNumber(Length), bShouldTransact)
```

<a id="sym-932975"></a>

## UAnimDataController::Resize

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 219 · function

```
void UAnimDataController::Resize(float Length,float T0,float T1,bool bShouldTransact)
```

AST · строки 219–224

```
221 Вызывает ValidateModel()
223 Вызывает ResizeInFrames(ConvertSecondsToFrameNumber(Length), ConvertSecondsToFrameNumber(T0), ConvertSecondsToFrameNumber(T1), bShouldTransact)
```

<a id="sym-932976"></a>

## UAnimDataController::SetFrameRate

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 226 · function

```
void UAnimDataController::SetFrameRate(FFrameRate FrameRate,bool bShouldTransact)
```

AST · строки 226–262

```
228 Вызывает ValidateModel()
231 Объявляет — const double FrameRateInterval = FrameRate.AsInterval();
232 Если ( FrameRate.IsValid() && !FMath::IsNearlyZero(FrameRateInterval) && FrameRateInterval > 0.0)
235   Объявляет — const FFrameRate CurrentFrameRate = Model->GetFrameRate();
236   Если (FrameRate.IsMultipleOf(CurrentFrameRate) || FrameRate.IsFactorOf(CurrentFrameRate) || !Model->bPopulated)
238     Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("SetFrameRate", "Setting Frame Rate"), bShouldTransact);
239     Вызывает ConditionalAction<UE::Anim::FSetFrameRateAction>(bShouldTransact, Model.Get())
241     Объявляет — const FFrameNumber CurrentNumberOfFrames = Model->GetNumberOfFrames();
242     Объявляет — const FFrameTime ConvertedLastFrameTime = FFrameRate::TransformTime(CurrentNumberOfFrames, CurrentFrameRate, FrameRate);
243     Вызывает ensure(FMath::IsNearlyZero(ConvertedLastFrameTime.GetSubFrame()) || !Model->bPopulated)
245     Записывает в Model->FrameRate значение FrameRate
246     Записывает в Model->NumberOfFrames значение ConvertedLastFrameTime.GetFrame().Value
247     Записывает в Model->NumberOfKeys значение Model->NumberOfFrames + 1
249     Объявляет — FFrameRateChangedPayload Payload;
250     Записывает в Payload.PreviousFrameRate значение CurrentFrameRate
251     Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::FrameRateChanged, Payload)
253   Иначе
255     Вызывает ReportErrorf(LOCTEXT("NonCompatibleFrameRateError", "Incompatible frame rate provided: {0} not a multiple or fact or {1}"), FrameRate.ToPrettyText(), CurrentFrameRate.ToPrettyText())
258 Иначе
260   Вызывает ReportErrorf(LOCTEXT("InvalidFrameRateError", "Invalid frame rate provided: {0}"), FrameRate.ToPrettyText())
```

<a id="sym-932977"></a>

## UAnimDataController::RemoveBoneTracksMissingFromSkeleton

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 264 · function

```
bool UAnimDataController::RemoveBoneTracksMissingFromSkeleton(const USkeleton * Skeleton,bool bShouldTransact)
```

AST · строки 264–320

```
266 Если (!ModelInterface->GetAnimationSequence())
268   Возвращает false
271 Если (Skeleton)
273   Объявляет — TArray<FName> TracksToBeRemoved;
274   Объявляет — TArray<FName> TracksUpdated;
275   Объявляет — const FReferenceSkeleton& ReferenceSkeleton = Skeleton->GetReferenceSkeleton();
277   Перебор — for (FBoneAnimationTrack& Track : Model->BoneAnimationTracks)
280     Объявляет — const int32 BoneIndex = ReferenceSkeleton.FindBoneIndex(Track.Name);
282     Если (BoneIndex != INDEX_NONE && BoneIndex != Track.BoneTreeIndex)
285       Записывает в Track.BoneTreeIndex значение BoneIndex
286       Вызывает TracksUpdated.Add(Track.Name)
288     Иначе
288       Если (BoneIndex == INDEX_NONE)
291         Вызывает TracksToBeRemoved.Add(Track.Name)
292         Вызывает Reportf(ELogVerbosity::Display, LOCTEXT("InvalidBoneIndexWarning", "Unable to find bone index, animation track will be removed: {0}"), FText::FromName(Track.Name))
296   Если (TracksToBeRemoved.Num() || TracksUpdated.Num())
298     Объявляет — FBracket Bracket = ConditionalBracket(LOCTEXT("RemoveBoneTracksMissingFromSkeleton", "Validating Bone Animation Track Data against Skeleton"), bShouldTransact);
299     Перебор — for (const FName& TrackName : TracksToBeRemoved)
301       Вызывает RemoveBoneTrack(TrackName, bShouldTransact)
304     Перебор — for (const FName& TrackName : TracksUpdated)
306       Объявляет — FAnimationTrackChangedPayload Payload;
307       Записывает в Payload.Name значение TrackName
308       Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::TrackChanged, Payload)
312   Возвращает TracksToBeRemoved.Num() > 0 || TracksUpdated.Num() > 0
314 Иначе
316   Вызывает Report(ELogVerbosity::Error, LOCTEXT("InvalidSkeletonError", "Invalid USkeleton supplied"))
319 Возвращает false
```

<a id="sym-932978"></a>

## UAnimDataController::UpdateAttributesFromSkeleton

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 322 · function

```
void UAnimDataController::UpdateAttributesFromSkeleton(const USkeleton * Skeleton,bool bShouldTransact)
```

AST · строки 322–368

```
324 Вызывает ValidateModel()
326 Если (Skeleton)
329   Объявляет — TArray<FAnimationAttributeIdentifier> ToRemoveIdentifiers;
330   Объявляет — TArray<TPair<FAnimationAttributeIdentifier, int32>> ToDuplicateIdentifiers;
332   Перебор — for (const FAnimatedBoneAttribute& Attribute : Model->AnimatedBoneAttributes)
334     Объявляет — const int32 NewBoneIndex = Skeleton->GetReferenceSkeleton().FindBoneIndex(Attribute.Identifier.GetBoneName());
336     Если (NewBoneIndex == INDEX_NONE)
338       Вызывает ToRemoveIdentifiers.Add(Attribute.Identifier)
340     Иначе
340       Если (NewBoneIndex != Attribute.Identifier.GetBoneIndex())
342         Вызывает ToDuplicateIdentifiers.Add(TPair<FAnimationAttributeIdentifier, int32>(Attribute.Identifier, NewBoneIndex))
346   Если (ToRemoveIdentifiers.Num() || ToDuplicateIdentifiers.Num())
348     Объявляет — FBracket Bracket = ConditionalBracket(LOCTEXT("VerifyAttributeBoneNames", "Remapping Animation Attribute Data"), bShouldTransact);
349     Перебор — for (const FAnimationAttributeIdentifier& Identifier : ToRemoveIdentifiers)
351       Вызывает RemoveAttribute(Identifier, bShouldTransact)
354     Перебор — for (const TPair<FAnimationAttributeIdentifier, int32>& Pair : ToDuplicateIdentifiers)
356       Объявляет — const FAnimationAttributeIdentifier& DuplicateIdentifier = Pair.Key;
357       Объявляет — FAnimationAttributeIdentifier NewIdentifier(DuplicateIdentifier.GetName(), Pair.Value, DuplicateIdentifier.GetBoneName(), DuplicateIdentifier.GetType());
359       Вызывает DuplicateAttribute(Pair.Key, NewIdentifier, bShouldTransact)
360       Вызывает RemoveAttribute(Pair.Key, bShouldTransact)
364 Иначе
366   Вызывает Report(ELogVerbosity::Error, LOCTEXT("InvalidSkeletonError", "Invalid USkeleton supplied"))
```

<a id="sym-932979"></a>

## UAnimDataController::ResetModel

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 370 · function

```
void UAnimDataController::ResetModel(bool bShouldTransact)
```

AST · строки 370–390

```
372 Вызывает ValidateModel()
374 Объявляет — FBracket Bracket = ConditionalBracket(LOCTEXT("ResetModel", "Clearing Animation Data"), bShouldTransact);
376 Если (Model->GetOuter()->IsA<UAnimSequence>())
378   Вызывает RemoveAllBoneTracks(bShouldTransact)
381 Вызывает RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Float, bShouldTransact)
382 Вызывает RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Transform, bShouldTransact)
383 Вызывает RemoveAllAttributes(bShouldTransact)
386 Вызывает SetFrameRate(UAnimationSettings::Get()->GetDefaultFrameRate(), bShouldTransact)
387 Вызывает SetNumberOfFrames(1, bShouldTransact)
389 Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::Reset)
```

<a id="sym-932980"></a>

## UAnimDataController::AddCurve

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 392 · function

```
bool UAnimDataController::AddCurve(const FAnimationCurveIdentifier & CurveId,int32 CurveFlags,bool bShouldTransact)
```

AST · строки 392–449

```
394 Вызывает ValidateModel()
395 Если (CurveId.CurveName != NAME_None)
397   Если (IsSupportedCurveType(CurveId.CurveType))
399     Если (!Model->FindCurve(CurveId))
401       Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("AddRawCurve", "Adding Animation Curve"), bShouldTransact);
403       Объявляет — FCurveAddedPayload Payload;
404       Записывает в Payload.Identifier значение CurveId
406       Объявляет — auto AddNewCurve = [CurveName = CurveId.CurveName, CurveFlags](auto& CurveTypeArray) { CurveTypeArray.Add({ CurveName, CurveFlags}); };
411       Выбор ветви — switch (CurveId.CurveType)
413         Ветка ERawCurveTrackTypes::RCT_Transform
414           Вызывает AddNewCurve(Model->CurveData.TransformCurves)
415           Выходит из ближайшего цикла или switch — break;
416         Ветка ERawCurveTrackTypes::RCT_Float
417           Вызывает AddNewCurve(Model->CurveData.FloatCurves)
418           Выходит из ближайшего цикла или switch — break;
419         Ветка ERawCurveTrackTypes::RCT_Vector
420         Ветка default
421           Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveId.CurveType);
422           Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(CurveId.CurveType)))
425       Вызывает ConditionalAction<UE::Anim::FRemoveCurveAction>(bShouldTransact, CurveId)
426       Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveAdded, Payload)
428       Возвращает true
430     Иначе
432       Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveId.CurveType);
433       Вызывает ReportWarningf(LOCTEXT("ExistingCurveNameWarning", "Curve with name {0} and type {1} ({2}) already exists"), FText::FromName(CurveId.CurveName), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(CurveId.CurveType)))
436   Иначе
438     Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveId.CurveType);
439     Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(CurveId.CurveType)))
442 Иначе
444   Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveId.CurveType);
445   Вызывает ReportWarningf(LOCTEXT("InvalidCurveIdentifierWarning", "Invalid curve identifier provided: name: {0}, type: {1}"), FText::FromName(CurveId.CurveName), FText::FromString(CurveTypeAsString))
448 Возвращает false
```

<a id="sym-932981"></a>

## UAnimDataController::AddCurve::__anonde9d8e050102

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 407 · function

```
UAnimDataController::AddCurve::__anonde9d8e050102(auto& CurveTypeArray)
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [CurveName = CurveId.CurveName, CurveFlags]
408 Вызывает CurveTypeArray.Add({ CurveName, CurveFlags})
```

<a id="sym-932982"></a>

## UAnimDataController::DuplicateCurve

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 451 · function

```
bool UAnimDataController::DuplicateCurve(const FAnimationCurveIdentifier & CopyCurveId,const FAnimationCurveIdentifier & NewCurveId,bool bShouldTransact)
```

AST · строки 451–522

```
453 Вызывает ValidateModel()
455 Объявляет — ERawCurveTrackTypes SupportedCurveType = CopyCurveId.CurveType;
457 Если (CopyCurveId.CurveName != NAME_None && NewCurveId.CurveName != NAME_None)
459   Если (IsSupportedCurveType(SupportedCurveType))
461     Если (CopyCurveId.CurveType == NewCurveId.CurveType)
463       Если (Model->FindCurve(CopyCurveId))
465         Если (!Model->FindCurve(NewCurveId))
467           Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("CopyRawCurve", "Duplicating Animation Curve"), bShouldTransact);
469           Объявляет — auto DuplicateCurve = [NewCurveName = NewCurveId.CurveName](auto& CurveDataArray, const auto& SourceCurve) { auto& DuplicatedCurve = CurveDataArray.Add_GetRef( { NewCurveName, SourceCurve.GetCurveTypeFlags() }); DuplicatedCurve.CopyCurve(SourceCurve); };
475           Выбор ветви — switch (SupportedCurveType)
477             Ветка ERawCurveTrackTypes::RCT_Transform
478               Вызывает DuplicateCurve(Model->CurveData.TransformCurves, Model->GetTransformCurve(CopyCurveId))
479               Выходит из ближайшего цикла или switch — break;
480             Ветка ERawCurveTrackTypes::RCT_Float
481               Вызывает DuplicateCurve(Model->CurveData.FloatCurves, Model->GetFloatCurve(CopyCurveId))
482               Выходит из ближайшего цикла или switch — break;
483             Ветка ERawCurveTrackTypes::RCT_Vector
484             Ветка default
485               Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
486               Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(SupportedCurveType)))
489           Объявляет — FCurveAddedPayload Payload;
490           Записывает в Payload.Identifier значение NewCurveId
491           Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveAdded, Payload)
493           Вызывает ConditionalAction<UE::Anim::FRemoveCurveAction>(bShouldTransact, NewCurveId)
495           Возвращает true
497         Иначе
499           Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(NewCurveId.CurveType);
500           Вызывает ReportWarningf(LOCTEXT("ExistingCurveNameWarning", "Curve with name {0} and type {1} ({2}) already exists"), FText::FromName(NewCurveId.CurveName), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(NewCurveId.CurveType)))
503       Иначе
505         Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CopyCurveId.CurveType);
506         Вызывает ReportWarningf(LOCTEXT("CurveNameToDuplicateNotFoundWarning", "Could not find curve with name {0} and type {1} ({2}) for duplication"), FText::FromName(NewCurveId.CurveName), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(NewCurveId.CurveType)))
510   Иначе
512     Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
513     Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(SupportedCurveType)))
516 Иначе
518   Вызывает ReportWarningf(LOCTEXT("DuplicateInvalidCurveIdentifierWarning", "Invalid curve identifier provided for duplicate: copy: {0}, new: {1}"), FText::FromName(CopyCurveId.CurveName), FText::FromName(NewCurveId.CurveName))
521 Возвращает false
```

<a id="sym-932983"></a>

## UAnimDataController::DuplicateCurve::__anonde9d8e050202

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 470 · function

```
UAnimDataController::DuplicateCurve::__anonde9d8e050202(auto& CurveDataArray, const auto& SourceCurve)
```

Лямбда AST · строки 470–473

```
469 Захват лямбды — [NewCurveName = NewCurveId.CurveName]
471 Объявляет — auto& DuplicatedCurve = CurveDataArray.Add_GetRef( { NewCurveName, SourceCurve.GetCurveTypeFlags() });
472 Вызывает DuplicatedCurve.CopyCurve(SourceCurve)
```

<a id="sym-932984"></a>

## UAnimDataController::RemoveCurve

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 525 · function

```
bool UAnimDataController::RemoveCurve(const FAnimationCurveIdentifier & CurveId,bool bShouldTransact)
```

AST · строки 525–585

```
527 Вызывает ValidateModel()
528 Объявляет — ERawCurveTrackTypes SupportedCurveType = CurveId.CurveType;
530 Если (CurveId.CurveName != NAME_None)
532   Если (IsSupportedCurveType(CurveId.CurveType))
534     Если (Model->FindCurve(CurveId) != nullptr)
536       Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("RemoveCurve", "Removing Animation Curve"), bShouldTransact);
538       Выбор ветви — switch (SupportedCurveType)
540         Ветка ERawCurveTrackTypes::RCT_Transform
542           Объявляет — const FTransformCurve& TransformCurve = Model->GetTransformCurve(CurveId);
543           Вызывает ConditionalAction<UE::Anim::FAddTransformCurveAction>(bShouldTransact, CurveId, TransformCurve.GetCurveTypeFlags(), TransformCurve)
544           Вызывает Model->CurveData.TransformCurves.RemoveAll([Name = TransformCurve.GetName()](const FTransformCurve& ToRemoveCurve) { return ToRemoveCurve.GetName() == Name; })
545           Выходит из ближайшего цикла или switch — break;
547         Ветка ERawCurveTrackTypes::RCT_Float
549           Объявляет — const FFloatCurve& FloatCurve = Model->GetFloatCurve(CurveId);
550           Вызывает ConditionalAction<UE::Anim::FAddFloatCurveAction>(bShouldTransact, CurveId, FloatCurve.GetCurveTypeFlags(), FloatCurve.FloatCurve.GetConstRefOfKeys(), FloatCurve.Color)
551           Вызывает Model->CurveData.FloatCurves.RemoveAll([Name = FloatCurve.GetName()](const FFloatCurve& ToRemoveCurve) { return ToRemoveCurve.GetName() == Name; })
552           Выходит из ближайшего цикла или switch — break;
554         Ветка ERawCurveTrackTypes::RCT_Vector
555         Ветка default
556           Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
557           Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(SupportedCurveType)))
560       Объявляет — FCurveRemovedPayload Payload;
561       Записывает в Payload.Identifier значение CurveId
562       Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveRemoved, Payload)
564       Возвращает true
566     Иначе
568       Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
569       Вызывает ReportWarningf(LOCTEXT("UnableToFindCurveForRemovalWarning", "Unable to find curve: {0} of type {1}"), FText::FromName(CurveId.CurveName), FText::FromString(CurveTypeAsString))
572   Иначе
574     Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveId.CurveType);
575     Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(CurveId.CurveType)))
578 Иначе
580   Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveId.CurveType);
581   Вызывает ReportWarningf(LOCTEXT("InvalidCurveIdentifierWarning", "Invalid curve identifier provided: name: {0}, type: {1}"), FText::FromName(CurveId.CurveName), FText::FromString(CurveTypeAsString))
584 Возвращает false
```

<a id="sym-932985"></a>

## UAnimDataController::RemoveCurve::__anonde9d8e050302

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 544 · function

```
UAnimDataController::RemoveCurve::__anonde9d8e050302(const FTransformCurve& ToRemoveCurve)
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — [Name = TransformCurve.GetName()]
544 Возвращает ToRemoveCurve.GetName() == Name
```

<a id="sym-932986"></a>

## UAnimDataController::RemoveCurve::__anonde9d8e050402

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 551 · function

```
UAnimDataController::RemoveCurve::__anonde9d8e050402(const FFloatCurve& ToRemoveCurve)
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — [Name = FloatCurve.GetName()]
551 Возвращает ToRemoveCurve.GetName() == Name
```

<a id="sym-932987"></a>

## UAnimDataController::RemoveAllCurvesOfType

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 587 · function

```
void UAnimDataController::RemoveAllCurvesOfType(ERawCurveTrackTypes SupportedCurveType,bool bShouldTransact)
```

AST · строки 587–618

```
589 Вызывает ValidateModel()
591 Объявляет — FBracket Bracket = ConditionalBracket(LOCTEXT("DeleteAllRawCurve", "Deleting All Animation Curve"), bShouldTransact);
592 Выбор ветви — switch (SupportedCurveType)
594   Ветка ERawCurveTrackTypes::RCT_Transform
596     Объявляет — TArray<FTransformCurve> TransformCurves = Model->CurveData.TransformCurves;
597     Перебор — for (const FTransformCurve& Curve : TransformCurves)
599       Вызывает RemoveCurve(FAnimationCurveIdentifier(Curve.GetName(), ERawCurveTrackTypes::RCT_Transform), bShouldTransact)
601     Выходит из ближайшего цикла или switch — break;
603   Ветка ERawCurveTrackTypes::RCT_Float
605     Объявляет — TArray<FFloatCurve> FloatCurves = Model->CurveData.FloatCurves;
606     Перебор — for (const FFloatCurve& Curve : FloatCurves)
608       Вызывает RemoveCurve(FAnimationCurveIdentifier(Curve.GetName(), ERawCurveTrackTypes::RCT_Float), bShouldTransact)
610     Выходит из ближайшего цикла или switch — break;
612   Ветка ERawCurveTrackTypes::RCT_Vector
613   Ветка default
614     Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
615     Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(SupportedCurveType)))
```

<a id="sym-932988"></a>

## UAnimDataController::SetCurveFlag

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 620 · function

```
bool UAnimDataController::SetCurveFlag(const FAnimationCurveIdentifier & CurveId,EAnimAssetCurveFlags Flag,bool bState,bool bShouldTransact)
```

AST · строки 620–667

```
622 Вызывает ValidateModel()
624 Объявляет — const ERawCurveTrackTypes SupportedCurveType = CurveId.CurveType;
626 Объявляет — FAnimCurveBase* Curve = nullptr;
628 Если (SupportedCurveType == ERawCurveTrackTypes::RCT_Float)
630   Записывает в Curve значение Model->FindMutableFloatCurveById(CurveId)
632 Иначе
632   Если (SupportedCurveType == ERawCurveTrackTypes::RCT_Transform)
634     Записывает в Curve значение Model->FindMutableTransformCurveById(CurveId)
636   Иначе
638     Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
639     Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(SupportedCurveType)))
642 Если (Curve)
644   Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("SetCurveFlag", "Setting Raw Curve Flag"), bShouldTransact);
646   Объявляет — const int32 CurrentFlags = Curve->GetCurveTypeFlags();
648   Вызывает ConditionalAction<UE::Anim::FSetCurveFlagsAction>(bShouldTransact, CurveId, CurrentFlags, SupportedCurveType)
650   Объявляет — FCurveFlagsChangedPayload Payload;
651   Записывает в Payload.Identifier значение CurveId
652   Записывает в Payload.OldFlags значение Curve->GetCurveTypeFlags()
654   Вызывает Curve->SetCurveTypeFlag(Flag, bState)
656   Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveFlagsChanged, Payload)
658   Возвращает true
660 Иначе
662   Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
663   Вызывает ReportWarningf(LOCTEXT("UnableToFindCurveWarning", "Unable to find curve: {0} of type {1}"), FText::FromName(CurveId.CurveName), FText::FromString(CurveTypeAsString))
666 Возвращает false
```

<a id="sym-932989"></a>

## UAnimDataController::SetCurveFlags

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 669 · function

```
bool UAnimDataController::SetCurveFlags(const FAnimationCurveIdentifier & CurveId,int32 Flags,bool bShouldTransact)
```

AST · строки 669–715

```
671 Вызывает ValidateModel()
673 Объявляет — FAnimCurveBase* Curve = nullptr;
675 Объявляет — const ERawCurveTrackTypes SupportedCurveType = CurveId.CurveType;
676 Если (SupportedCurveType == ERawCurveTrackTypes::RCT_Float)
678   Записывает в Curve значение Model->FindMutableFloatCurveById(CurveId)
680 Иначе
680   Если (SupportedCurveType == ERawCurveTrackTypes::RCT_Transform)
682     Записывает в Curve значение Model->FindMutableTransformCurveById(CurveId)
684   Иначе
686     Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
687     Вызывает ReportWarningf(LOCTEXT("InvalidCurveTypeWarning", "Invalid curve type provided: {0} ({1})"), FText::FromString(CurveTypeAsString), FText::AsNumber(static_cast<int32>(SupportedCurveType)))
690 Если (Curve)
692   Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("SetRawCurveFlag", "Setting Raw Curve Flags"), bShouldTransact);
694   Объявляет — const int32 CurrentFlags = Curve->GetCurveTypeFlags();
696   Вызывает ConditionalAction<UE::Anim::FSetCurveFlagsAction>(bShouldTransact, CurveId, CurrentFlags, SupportedCurveType)
698   Объявляет — FCurveFlagsChangedPayload Payload;
699   Записывает в Payload.Identifier значение CurveId
700   Записывает в Payload.OldFlags значение Curve->GetCurveTypeFlags()
702   Вызывает Curve->SetCurveTypeFlags(Flags)
704   Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveFlagsChanged, Payload)
706   Возвращает true
708 Иначе
710   Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(SupportedCurveType);
711   Вызывает ReportWarningf(LOCTEXT("UnableToFindCurveForRemovalWarning", "Unable to find curve: {0} of type {1}"), FText::FromName(CurveId.CurveName), FText::FromString(CurveTypeAsString))
714 Возвращает false
```

<a id="sym-932990"></a>

## UAnimDataController::SetTransformCurveKeys

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 717 · function

```
bool UAnimDataController::SetTransformCurveKeys(const FAnimationCurveIdentifier & CurveId,const TArray<FTransform> & TransformValues,const TArray<float> & TimeKeys,bool bShouldTransact)
```

AST · строки 717–796

```
719 Вызывает ValidateModel()
721 Если (TransformValues.Num() == TimeKeys.Num())
723   Если (Model->FindMutableTransformCurveById(CurveId) != nullptr)
725     Объявляет — FBracket Bracket = ConditionalBracket(LOCTEXT("SetTransformCurveKeys_Bracket", "Setting Transform Curve Keys"), bShouldTransact);
727     Операция — struct FKeys { FKeys(int32 NumKeys) { for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex) { ChannelKeys[ChannelIndex].SetNum(NumKeys); } } TArray<FRichCurveKey> ChannelKeys[3]; }
740     Объявляет — FKeys TranslationKeys(TransformValues.Num());
741     Объявляет — FKeys RotationKeys(TransformValues.Num());
742     Объявляет — FKeys ScaleKeys(TransformValues.Num());
744     Объявляет — FKeys* SubCurveKeys[3] = { &TranslationKeys, &RotationKeys, &ScaleKeys };
747     Цикл — for (int32 KeyIndex = 0; KeyIndex < TransformValues.Num(); ++KeyIndex)
749       Объявляет — const FTransform& Value = TransformValues[KeyIndex];
750       Объявляет — const float& Time = TimeKeys[KeyIndex];
752       Объявляет — const FVector Translation = Value.GetLocation();
753       Объявляет — const FVector Rotation = Value.GetRotation().Euler();
754       Объявляет — const FVector Scale = Value.GetScale3D();
756       Объявляет — auto SetKey = [Time, KeyIndex](FKeys& Key, const FVector& Vector) { for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex) { Key.ChannelKeys[ChannelIndex][KeyIndex] = FRichCurveKey(Time, static_cast<float>(Vector[ChannelIndex])); } };
764       Вызывает SetKey(TranslationKeys, Translation)
765       Вызывает SetKey(RotationKeys, Rotation)
766       Вызывает SetKey(ScaleKeys, Scale)
769     Цикл — for (int32 SubCurveIndex = 0; SubCurveIndex < 3; ++SubCurveIndex)
771       Объявляет — const ETransformCurveChannel Channel = static_cast<ETransformCurveChannel>(SubCurveIndex);
772       Объявляет — const FKeys* CurveKeys = SubCurveKeys[SubCurveIndex];
773       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
775         Объявляет — const EVectorCurveChannel Axis = static_cast<EVectorCurveChannel>(ChannelIndex);
776         Объявляет — FAnimationCurveIdentifier TargetCurveIdentifier = CurveId;
777         Вызывает UAnimationCurveIdentifierExtensions::GetTransformChildCurveIdentifier(TargetCurveIdentifier, Channel, Axis)
778         Вызывает SetCurveKeys(TargetCurveIdentifier, CurveKeys->ChannelKeys[ChannelIndex], bShouldTransact)
782     Возвращает true
784   Иначе
786     Вызывает ReportWarningf(LOCTEXT("UnableToFindTransformCurveWarning", "Unable to find transform curve: {0}"), FText::FromName(CurveId.CurveName))
789 Иначе
792   Вызывает ReportWarningf(LOCTEXT("InvalidNumberOfTimeAndKeyEntriesWarning", "Number of times and key entries do not match: number of time values {0}, number of key values {1}"), FText::AsNumber(TimeKeys.Num()), FText::AsNumber(TransformValues.Num()))
795 Возвращает false
```

<a id="sym-932991"></a>

## UAnimDataController::SetTransformCurveKeys::FKeys::FKeys

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 729 · function

```
UAnimDataController::SetTransformCurveKeys::FKeys::FKeys(int32 NumKeys)
```

AST · строки 729–735

```
731 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
733   Вызывает ChannelKeys[ChannelIndex].SetNum(NumKeys)
```

<a id="sym-932992"></a>

## UAnimDataController::SetTransformCurveKeys::__anonde9d8e050502

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 757 · function

```
UAnimDataController::SetTransformCurveKeys::__anonde9d8e050502(FKeys& Key, const FVector& Vector)
```

Лямбда AST · строки 757–762

```
756 Захват лямбды — [Time, KeyIndex]
758 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
760   Записывает в Key.ChannelKeys[ChannelIndex][KeyIndex] значение FRichCurveKey(Time, static_cast<float>(Vector[ChannelIndex]))
```

<a id="sym-932993"></a>

## UAnimDataController::SetTransformCurveKey

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 799 · function

```
bool UAnimDataController::SetTransformCurveKey(const FAnimationCurveIdentifier & CurveId,float Time,const FTransform & Value,bool bShouldTransact)
```

AST · строки 799–851

```
801 Вызывает ValidateModel()
803 Если (Model->FindMutableTransformCurveById(CurveId) != nullptr)
805   Объявляет — FBracket Bracket = ConditionalBracket(LOCTEXT("AddTransformCurveKey_Bracket", "Setting Transform Curve Key"), bShouldTransact);
806   Операция — struct FKeys { FRichCurveKey ChannelKeys[3]; }
811   Объявляет — FKeys VectorKeys[3];
814   Объявляет — const FVector Translation = Value.GetLocation();
815   Объявляет — const FVector Rotation = Value.GetRotation().Euler();
816   Объявляет — const FVector Scale = Value.GetScale3D();
818   Объявляет — auto SetKey = [Time](FKeys& Key, const FVector& Vector) { for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex) { Key.ChannelKeys[ChannelIndex] = FRichCurveKey(Time, static_cast<float>(Vector[ChannelIndex])); } };
826   Вызывает SetKey(VectorKeys[0], Translation)
827   Вызывает SetKey(VectorKeys[1], Rotation)
828   Вызывает SetKey(VectorKeys[2], Scale)
830   Цикл — for (int32 SubCurveIndex = 0; SubCurveIndex < 3; ++SubCurveIndex)
832     Объявляет — const ETransformCurveChannel Channel = static_cast<ETransformCurveChannel>(SubCurveIndex);
833     Объявляет — const FKeys& VectorCurveKeys = VectorKeys[SubCurveIndex];
834     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
836       Объявляет — const EVectorCurveChannel Axis = static_cast<EVectorCurveChannel>(ChannelIndex);
837       Объявляет — FAnimationCurveIdentifier TargetCurveIdentifier = CurveId;
838       Вызывает UAnimationCurveIdentifierExtensions::GetTransformChildCurveIdentifier(TargetCurveIdentifier, Channel, Axis)
839       Вызывает SetCurveKey(TargetCurveIdentifier, VectorCurveKeys.ChannelKeys[ChannelIndex], bShouldTransact)
843   Возвращает true
845 Иначе
847   Вызывает ReportWarningf(LOCTEXT("UnableToFindTransformCurveWarning", "Unable to find transform curve: {0}"), FText::FromName(CurveId.CurveName))
850 Возвращает false
```

<a id="sym-932994"></a>

## UAnimDataController::SetTransformCurveKey::__anonde9d8e050602

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 819 · function

```
UAnimDataController::SetTransformCurveKey::__anonde9d8e050602(FKeys& Key, const FVector& Vector)
```

Лямбда AST · строки 819–824

```
818 Захват лямбды — [Time]
820 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
822   Записывает в Key.ChannelKeys[ChannelIndex] значение FRichCurveKey(Time, static_cast<float>(Vector[ChannelIndex]))
```

<a id="sym-932995"></a>

## UAnimDataController::RemoveTransformCurveKey

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 854 · function

```
bool UAnimDataController::RemoveTransformCurveKey(const FAnimationCurveIdentifier & CurveId,float Time,bool bShouldTransact)
```

AST · строки 854–886

```
856 Вызывает ValidateModel()
858 Если (Model->FindMutableTransformCurveById(CurveId))
860   Объявляет — const FString BaseCurveName = CurveId.CurveName.ToString();
861   Объявляет — const TArray<FString> SubCurveNames = { TEXT( "Translation"), TEXT( "Rotation"), TEXT( "Scale") };
862   Объявляет — const TArray<FString> ChannelCurveNames = { TEXT("X"), TEXT("Y"), TEXT("Z") };
864   Объявляет — FBracket Bracket = ConditionalBracket(LOCTEXT("RemoveTransformCurveKey_Bracket", "Deleting Animation Transform Curve Key"), bShouldTransact);
866   Цикл — for (int32 SubCurveIndex = 0; SubCurveIndex < 3; ++SubCurveIndex)
868     Объявляет — const ETransformCurveChannel Channel = static_cast<ETransformCurveChannel>(SubCurveIndex);
869     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 3; ++ChannelIndex)
871       Объявляет — const EVectorCurveChannel Axis = static_cast<EVectorCurveChannel>(ChannelIndex);
872       Объявляет — FAnimationCurveIdentifier TargetCurveIdentifier = CurveId;
873       Вызывает UAnimationCurveIdentifierExtensions::GetTransformChildCurveIdentifier(TargetCurveIdentifier, Channel, Axis)
874       Вызывает RemoveCurveKey(TargetCurveIdentifier, Time, bShouldTransact)
878   Возвращает true
880 Иначе
882   Вызывает ReportWarningf(LOCTEXT("UnableToFindTransformCurveWarning", "Unable to find transform curve: {0}"), FText::FromName(CurveId.CurveName))
885 Возвращает false
```

<a id="sym-932996"></a>

## UAnimDataController::RenameCurve

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 888 · function

```
bool UAnimDataController::RenameCurve(const FAnimationCurveIdentifier & CurveToRenameId,const FAnimationCurveIdentifier & NewCurveId,bool bShouldTransact)
```

AST · строки 888–940

```
890 Вызывает ValidateModel()
892 Если (NewCurveId.IsValid())
894   Если (CurveToRenameId != NewCurveId)
896     Если (CurveToRenameId.CurveType == NewCurveId.CurveType)
898       Если (FAnimCurveBase* Curve = Model->FindMutableCurveById(CurveToRenameId))
900         Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("RenameCurve", "Renaming Curve"), bShouldTransact);
902         Объявляет — FCurveRenamedPayload Payload;
903         Записывает в Payload.Identifier значение FAnimationCurveIdentifier(Curve->GetName(), CurveToRenameId.CurveType)
905         Вызывает Curve->SetName(NewCurveId.CurveName)
906         Записывает в Payload.NewIdentifier значение NewCurveId
908         Вызывает ConditionalAction<UE::Anim::FRenameCurveAction>(bShouldTransact, NewCurveId, CurveToRenameId)
910         Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveRenamed, Payload)
912         Возвращает true
914       Иначе
916         Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveToRenameId.CurveType);
917         Вызывает ReportWarningf(LOCTEXT("UnableToFindCurveWarning", "Unable to find curve: {0} of type {1}"), FText::FromName(CurveToRenameId.CurveName), FText::FromString(CurveTypeAsString))
920     Иначе
922       Объявляет — const FString CurrentCurveTypeAsString = GetCurveTypeValueName(CurveToRenameId.CurveType);
923       Объявляет — const FString NewCurveTypeAsString = GetCurveTypeValueName(NewCurveId.CurveType);
924       Вызывает ReportWarningf(LOCTEXT("MismatchOfCurveTypesWarning", "Different curve types provided between current and new curve names: {0} ({1}) and {2} ({3})"), FText::FromName(CurveToRenameId.CurveName), FText::FromString(CurrentCurveTypeAsString), FText::FromName(NewCurveId.CurveName), FText::FromString(NewCurveTypeAsString))
928   Иначе
930     Вызывает ReportWarningf(LOCTEXT("MatchingCurveNamesWarning", "Provided curve names are the same: {0}"), FText::FromName(CurveToRenameId.CurveName))
934 Иначе
936   Вызывает ReportWarningf(LOCTEXT("InvalidCurveIdentiferProvidedWarning", "Invalid new curve identifier provided: {0}"), FText::FromName(NewCurveId.CurveName))
939 Возвращает false
```

<a id="sym-932997"></a>

## UAnimDataController::SetCurveColor

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 942 · function

```
bool UAnimDataController::SetCurveColor(const FAnimationCurveIdentifier & CurveId,FLinearColor Color,bool bShouldTransact)
```

AST · строки 942–981

```
944 Вызывает ValidateModel()
946 Если (CurveId.IsValid())
948   Если (CurveId.CurveType == ERawCurveTrackTypes::RCT_Float)
950     Если (FFloatCurve* Curve = Model->FindMutableFloatCurveById(CurveId))
952       Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("ChangingCurveColor", "Changing Curve Color"), bShouldTransact);
954       Вызывает ConditionalAction<UE::Anim::FSetCurveColorAction>(bShouldTransact, CurveId, Curve->Color)
956       Записывает в Curve->Color значение Color
958       Объявляет — FCurveChangedPayload Payload;
959       Записывает в Payload.Identifier значение CurveId
960       Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveColorChanged, Payload)
962       Возвращает true
964     Иначе
966       Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveId.CurveType);
967       Вызывает ReportWarningf(LOCTEXT("UnableToFindCurveWarning", "Unable to find curve: {0} of type {1}"), FText::FromName(CurveId.CurveName), FText::FromString(CurveTypeAsString))
970   Иначе
972     Вызывает Report(ELogVerbosity::Warning, LOCTEXT("NonSupportedCurveColorSetWarning", "Changing curve color is currently only supported for float curves"))
975 Иначе
977   Вызывает ReportWarningf(LOCTEXT("InvalidCurveIdentifier", "Invalid Curve Identifier : {0}"), FText::FromName(CurveId.CurveName))
980 Возвращает false
```

<a id="sym-932998"></a>

## UAnimDataController::SetCurveComment

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 983 · function

```
bool UAnimDataController::SetCurveComment(const FAnimationCurveIdentifier & CurveId,const FString & Comment,bool bShouldTransact)
```

AST · строки 983–1022

```
985 Вызывает ValidateModel()
987 Если (CurveId.IsValid())
989   Если (CurveId.CurveType == ERawCurveTrackTypes::RCT_Float)
991     Если (FFloatCurve* Curve = Model->FindMutableFloatCurveById(CurveId))
993       Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("ChangingCurveComment", "Changing Curve Comment"), bShouldTransact);
995       Вызывает ConditionalAction<UE::Anim::FSetCurveCommentAction>(bShouldTransact, CurveId, Curve->Comment)
997       Записывает в Curve->Comment значение Comment
999       Объявляет — FCurveChangedPayload Payload;
1000       Записывает в Payload.Identifier значение CurveId
1001       Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveCommentChanged, Payload)
1003       Возвращает true
1005     Иначе
1007       Объявляет — const FString CurveTypeAsString = GetCurveTypeValueName(CurveId.CurveType);
1008       Вызывает ReportWarningf(LOCTEXT("UnableToFindCurveWarning", "Unable to find curve: {0} of type {1}"), FText::FromName(CurveId.CurveName), FText::FromString(CurveTypeAsString))
1011   Иначе
1013     Вызывает Report(ELogVerbosity::Warning, LOCTEXT("NonSupportedCurveCommentSetWarning", "Changing curve comment is currently only supported for float curves"))
1016 Иначе
1018   Вызывает ReportWarningf(LOCTEXT("InvalidCurveIdentifier", "Invalid Curve Identifier : {0}"), FText::FromName(CurveId.CurveName))
1021 Возвращает false
```

<a id="sym-932999"></a>

## UAnimDataController::ScaleCurve

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 1024 · function

```
bool UAnimDataController::ScaleCurve(const FAnimationCurveIdentifier & CurveId,float Origin,float Factor,bool bShouldTransact)
```

AST · строки 1024–1059

```
1026 Вызывает ValidateModel()
1028 Объявляет — const ERawCurveTrackTypes SupportedCurveType = CurveId.CurveType;
1029 Если (SupportedCurveType == ERawCurveTrackTypes::RCT_Float)
1031   Если (FFloatCurve* Curve = Model->FindMutableFloatCurveById(CurveId))
1033     Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("ScalingCurve", "Scaling Curve"), bShouldTransact);
1035     Вызывает Curve->FloatCurve.ScaleCurve(Origin, Factor)
1037     Объявляет — FCurveScaledPayload Payload;
1038     Записывает в Payload.Identifier значение CurveId
1039     Записывает в Payload.Factor значение Factor
1040     Записывает в Payload.Origin значение Origin
1042     Вызывает ConditionalAction<UE::Anim::FScaleCurveAction>(bShouldTransact, CurveId, Origin, 1.0f / Factor, SupportedCurveType)
1044     Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveScaled, Payload)
1046     Возвращает true
1048   Иначе
1050     Вызывает ReportWarningf(LOCTEXT("UnableToFindFloatCurveWarning", "Unable to find float curve: {0}"), FText::FromName(CurveId.CurveName))
1053 Иначе
1055   Вызывает Report(ELogVerbosity::Warning, LOCTEXT("NonSupportedCurveScalingWarning", "Scaling curves is currently only supported for float curves"))
1058 Возвращает false
```

<a id="sym-933000"></a>

## UAnimDataController::SetCurveKey

Source/Developer/AnimationDataController/Private/AnimDataController.cpp, строка 1061 · function

```
bool UAnimDataController::SetCurveKey(const FAnimationCurveIdentifier & CurveId,const FRichCurveKey & Key,bool bShouldTransact)
```

AST · строки 1061–1099

```
1063 Вызывает ValidateModel()
1065 Если (FRichCurve* RichCurve = Model->GetMutableRichCurve(CurveId))
1067   Объявляет — FCurveChangedPayload Payload;
1068   Записывает в Payload.Identifier значение CurveId
1071   Объявляет — const FKeyHandle Handle = RichCurve->FindKey(Key.Time);
1072   Если (Handle != FKeyHandle::Invalid())
1074     Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("SetNamedCurveKey", "Setting Curve Key"), bShouldTransact);
1076     Объявляет — const FRichCurveKey CurrentKey = RichCurve->GetKey(Handle);
1077     Вызывает ConditionalAction<UE::Anim::FSetRichCurveKeyAction>(bShouldTransact, CurveId, CurrentKey)
1080     Вызывает RichCurve->SetKeyValue(Handle, Key.Value)
1082     Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveChanged, Payload)
1084   Иначе
1086     Объявляет — FTransaction Transaction = ConditionalTransaction(LOCTEXT("AddNamedCurveKey", "Adding Curve Key"), bShouldTransact);
1087     Вызывает ConditionalAction<UE::Anim::FRemoveRichCurveKeyAction>(bShouldTransact, CurveId, Key.Time)
1090     Вызывает RichCurve->AddKey(Key.Time, Key.Value)
1092     Вызывает Model->GetNotifier().Notify(EAnimDataModelNotifyType::CurveChanged, Payload)
1095   Возвращает true
1098 Возвращает false
```

