# Записи 1189001–1190000

[По модулям](README.md) · [Предыдущий том](symbols-1189.md) · [Следующий том](symbols-1191.md)

<a id="sym-1189001"></a>

## LZ4_getPositionOnHash

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 845 · function

```
const BYTE * LZ4_getPositionOnHash(U32 h,const void * tableBase,tableType_t tableType,const BYTE * srcBase)
```

AST · строки 845–850

```
847 Если (tableType == byPtr)
847   Объявляет — const BYTE* const* hashTable = (const BYTE* const*) tableBase;
847   Возвращает hashTable[h]
848 Если (tableType == byU32)
848   Объявляет — const U32* const hashTable = (const U32*) tableBase;
848   Возвращает hashTable[h] + srcBase
849 Объявляет — const U16* const hashTable = (const U16*) tableBase;
849 Возвращает hashTable[h] + srcBase
```

<a id="sym-1189002"></a>

## LZ4_getPosition

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 853 · function

```
LZ4_FORCE_INLINE const BYTE * LZ4_getPosition(const BYTE * p,const void * tableBase,tableType_t tableType,const BYTE * srcBase)
```

AST · строки 853–859

```
857 Объявляет — U32 const h = LZ4_hashPosition(p, tableType);
858 Возвращает LZ4_getPositionOnHash(h, tableBase, tableType, srcBase)
```

<a id="sym-1189003"></a>

## LZ4_prepareTable

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 862 · function

```
LZ4_FORCE_INLINE void LZ4_prepareTable(LZ4_stream_t_internal * const cctx,const int inputSize,const tableType_t tableType)
```

AST с фрагментами · строки 862–900

```
869 Если ((tableType_t)cctx->tableType != clearedTable)
870   Вызывает assert(inputSize >= 0)
871   Если ((tableType_t)cctx->tableType != tableType || ((tableType == byU16) && cctx->currentOffset + (unsigned)inputSize >= 0xFFFFU) || ((tableType == byU32) && cctx->currentOffset > 1 GB) || tableType == byPtr || inputSize >= 4 KB)
877     Вызывает DEBUGLOG(4, "LZ4_prepareTable: Resetting table in %p", cctx)
878     Вызывает MEM_INIT(cctx->hashTable, 0, LZ4_HASHTABLESIZE)
879     Записывает в cctx->currentOffset значение 0
880     Записывает в cctx->tableType значение (U32)clearedTable
881   Иначе
882     Вызывает DEBUGLOG(4, "LZ4_prepareTable: Re-use hash table (no reset)")
891 Если (cctx->currentOffset != 0 && tableType == byU32)
892   Вызывает DEBUGLOG(5, "LZ4_prepareTable: adding 64KB to currentOffset")
893   Обновляет cctx->currentOffset операцией += с 64
897 Записывает в cctx->dictCtx значение NULL
898 Записывает в cctx->dictionary значение NULL
899 Записывает в cctx->dictSize значение 0
```

<a id="sym-1189004"></a>

## LZ4_compress_generic_validated

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 908 · function

```
LZ4_FORCE_INLINE int LZ4_compress_generic_validated(LZ4_stream_t_internal * const cctx,const char * const source,char * const dest,const int inputSize,int * inputConsumed,const int maxOutputSize,const limitedOutput_directive outputDirective,const tableType_t tableType,const dict_directive dictDirective,const dictIssue_directive dictIssue,const int acceleration)
```

AST с фрагментами · строки 908–1300

```
921 Объявляет — int result;
922 Объявляет — const BYTE* ip = (const BYTE*) source;
924 Объявляет — U32 const startIndex = cctx->currentOffset;
925 Объявляет — const BYTE* base = (const BYTE*) source - startIndex;
926 Объявляет — const BYTE* lowLimit;
928 Объявляет — const LZ4_stream_t_internal* dictCtx = (const LZ4_stream_t_internal*) cctx->dictCtx;
929 Объявляет — const BYTE* const dictionary = dictDirective == usingDictCtx ? dictCtx->dictionary : cctx->dictionary;
931 Объявляет — const U32 dictSize = dictDirective == usingDictCtx ? dictCtx->dictSize : cctx->dictSize;
933 Объявляет — const U32 dictDelta = (dictDirective == usingDictCtx) ? startIndex - dictCtx->currentOffset : 0;
935 Объявляет — int const maybe_extMem = (dictDirective == usingExtDict) || (dictDirective == usingDictCtx);
936 Объявляет — U32 const prefixIdxLimit = startIndex - dictSize;
937 Объявляет — const BYTE* const dictEnd = dictionary ? dictionary + dictSize : dictionary;
938 Объявляет — const BYTE* anchor = (const BYTE*) source;
939 Объявляет — const BYTE* const iend = ip + inputSize;
940 Объявляет — const BYTE* const mflimitPlusOne = iend - MFLIMIT + 1;
941 Объявляет — const BYTE* const matchlimit = iend - LASTLITERALS;
945 Объявляет — const BYTE* dictBase = (dictionary == NULL) ? NULL : (dictDirective == usingDictCtx) ? dictionary + dictSize - dictCtx->currentOffset : dictionary + dictSize - startIndex;
950 Объявляет — BYTE* op = (BYTE*) dest;
951 Объявляет — BYTE* const olimit = op + maxOutputSize;
953 Объявляет — U32 offset = 0;
954 Объявляет — U32 forwardH;
956 Вызывает DEBUGLOG(5, "LZ4_compress_generic_validated: srcSize=%i, tableType=%u", inputSize, tableType)
957 Вызывает assert(ip != NULL)
960 Если (outputDirective == fillOutput && maxOutputSize < 1)
960   Возвращает 0
961 Если ((tableType == byU16) && (inputSize>=LZ4_64Klimit))
961   Возвращает 0
962 Если (tableType==byPtr)
962   Вызывает assert(dictDirective==noDict)
963 Вызывает assert(acceleration >= 1)
965 Записывает в lowLimit значение (const BYTE*)source - (dictDirective == withPrefix64k ? dictSize : 0)
968 Если (dictDirective == usingDictCtx)
971   Записывает в cctx->dictCtx значение NULL
972   Записывает в cctx->dictSize значение (U32)inputSize
973 Иначе
974   Обновляет cctx->dictSize операцией += с (U32)inputSize
976 Обновляет cctx->currentOffset операцией += с (U32)inputSize
977 Записывает в cctx->tableType значение (U32)tableType
979 Если (inputSize<LZ4_minLength)
979   Переходит к метке — goto _last_literals;
982 Вызывает LZ4_putPosition(ip, cctx->hashTable, tableType, base)
983 Операция — ip++
983 Записывает в forwardH значение LZ4_hashPosition(ip, tableType)
986 Цикл — for ( ; ; )
987   Объявляет — const BYTE* match;
988   Объявляет — BYTE* token;
989   Объявляет — const BYTE* filledIp;
992   Если (tableType == byPtr)
993     Объявляет — const BYTE* forwardIp = ip;
994     Объявляет — int step = 1;
995     Объявляет — int searchMatchNb = acceleration << LZ4_skipTrigger;
996     Тело цикла — do
997       Объявляет — U32 const h = forwardH;
998       Записывает в ip значение forwardIp
999       Обновляет forwardIp операцией += с step
1000       Записывает в step значение (searchMatchNb++ >> LZ4_skipTrigger)
1002       Если (unlikely(forwardIp > mflimitPlusOne))
1002         Переходит к метке — goto _last_literals;
1003       Вызывает assert(ip < mflimitPlusOne)
1005       Записывает в match значение LZ4_getPositionOnHash(h, cctx->hashTable, tableType, base)
1006       Записывает в forwardH значение LZ4_hashPosition(forwardIp, tableType)
1007       Вызывает LZ4_putPositionOnHash(ip, h, cctx->hashTable, tableType, base)
996     Условие продолжения — ( (match+LZ4_DISTANCE_MAX < ip) || (LZ4_read32(match) != LZ4_read32(ip)) )
1012   Иначе
1014     Объявляет — const BYTE* forwardIp = ip;
1015     Объявляет — int step = 1;
1016     Объявляет — int searchMatchNb = acceleration << LZ4_skipTrigger;
1017     Тело цикла — do
1018       Объявляет — U32 const h = forwardH;
1019       Объявляет — U32 const current = (U32)(forwardIp - base);
1020       Объявляет — U32 matchIndex = LZ4_getIndexOnHash(h, cctx->hashTable, tableType);
1021       Вызывает assert(matchIndex <= current)
1022       Вызывает assert(forwardIp - base < (ptrdiff_t)(2 GB - 1))
1023       Записывает в ip значение forwardIp
1024       Обновляет forwardIp операцией += с step
1025       Записывает в step значение (searchMatchNb++ >> LZ4_skipTrigger)
1027       Если (unlikely(forwardIp > mflimitPlusOne))
1027         Переходит к метке — goto _last_literals;
1028       Вызывает assert(ip < mflimitPlusOne)
1030       Если (dictDirective == usingDictCtx)
1031         Если (matchIndex < startIndex)
1033           Вызывает assert(tableType == byU32)
1034           Записывает в matchIndex значение LZ4_getIndexOnHash(h, dictCtx->hashTable, byU32)
1035           Записывает в match значение dictBase + matchIndex
1036           Обновляет matchIndex операцией += с dictDelta
1037           Записывает в lowLimit значение dictionary
1038         Иначе
1039           Записывает в match значение base + matchIndex
1040           Записывает в lowLimit значение (const BYTE*)source
1042       Иначе
1042         Если (dictDirective == usingExtDict)
1043           Если (matchIndex < startIndex)
1044             Вызывает DEBUGLOG(7, "extDict candidate: matchIndex=%5u  <  startIndex=%5u", matchIndex, startIndex)
1045             Вызывает assert(startIndex - matchIndex >= MINMATCH)
1046             Вызывает assert(dictBase)
1047             Записывает в match значение dictBase + matchIndex
1048             Записывает в lowLimit значение dictionary
1049           Иначе
1050             Записывает в match значение base + matchIndex
1051             Записывает в lowLimit значение (const BYTE*)source
1053         Иначе
1054           Записывает в match значение base + matchIndex
1056       Записывает в forwardH значение LZ4_hashPosition(forwardIp, tableType)
1057       Вызывает LZ4_putIndexOnHash(current, h, cctx->hashTable, tableType)
1059       Вызывает DEBUGLOG(7, "candidate at pos=%u  (offset=%u \n", matchIndex, current - matchIndex)
1060       Если ((dictIssue == dictSmall) && (matchIndex < prefixIdxLimit))
1060         Переходит к следующей итерации — continue;
1061       Вызывает assert(matchIndex < current)
1062       Если ( ((tableType != byU16) || (LZ4_DISTANCE_MAX < LZ4_DISTANCE_ABSOLUTE_MAX)) && (matchIndex+LZ4_DISTANCE_MAX < current))
1064         Переходит к следующей итерации — continue;
1066       Вызывает assert((current - matchIndex) <= LZ4_DISTANCE_MAX)
1068       Если (LZ4_read32(match) == LZ4_read32(ip))
1069         Если (maybe_extMem)
1069           Записывает в offset значение current - matchIndex
1070         Выходит из ближайшего цикла или switch — break;
1017     Условие продолжения — (1)
1077   Записывает в filledIp значение ip
1078   Цикл с условием — while (((ip>anchor) & (match > lowLimit)) && (unlikely(ip[-1]==match[-1])))
1078     Операция — ip--
1078     Операция — match--
1081   Объявляет — unsigned const litLength = (unsigned)(ip - anchor);
1082   Записывает в token значение op++
1083   Если ((outputDirective == limitedOutput) && /* Check output buffer overflow */ (unlikely(op + litLength + (2 + 1 + LASTLITERALS) + (litLength/255) > olimit)) )
1085     Возвращает 0
1087   Если ((outputDirective == fillOutput) && (unlikely(op + (litLength+240)/255 /* litlen */ + litLength /* literals */ + 2 /* offset */ + 1 /* token */ + MFLIMIT - MINMATCH /* min last literals so last match is <= end - MFLIMIT */ > olimit)))
1089     Операция — op--
1090     Переходит к метке — goto _last_literals;
1092   Если (litLength >= RUN_MASK)
1093     Объявляет — int len = (int)(litLength - RUN_MASK);
1094     Записывает в *token значение (RUN_MASK<<ML_BITS)
1095     Цикл — for(; len >= 255 ; len-=255)
1095       Записывает в *op++ значение 255
1096     Записывает в *op++ значение (BYTE)len
1098   Иначе
1098     Записывает в *token значение (BYTE)(litLength<<ML_BITS)
1101   Вызывает LZ4_wildCopy8(op, anchor, op+litLength)
1102   Обновляет op операцией += с litLength
1103   Вызывает DEBUGLOG(6, "seq.start:%i, literals=%u, match.start:%i", (int)(anchor-(const BYTE*)source), litLength, (int)(ip-(const BYTE*)source))
1107   Операция — _next_match: /* at this stage, the following variables must be correctly set : * - ip : at start of LZ operation * - match : at start of previous pattern occurrence; can be within current prefix, or within extDict * - offset : if maybe_ext_memSegment==1 (constant) * - lowLimit : must be == dictionary to mean "match is within extDict"; must be == source otherwise * - token and *token : position to write 4-bits for match length; higher 4-bits for literal length supposed already written */ if ((outputDirective == fillOutput) && (op + 2 /* offset */ + 1 /* token */ + MFLIMIT - MINMATCH /* min last literals so last match is <= end - MFLIMIT */ > olimit)) { /* the match was too close to the end, rewind and go to last literals */ op = token; goto _last_literals; }
1124   Если (maybe_extMem)
1125     Вызывает DEBUGLOG(6, "             with offset=%u  (ext if > %i)", offset, (int)(ip - (const BYTE*)source))
1126     Вызывает assert(offset <= LZ4_DISTANCE_MAX && offset > 0)
1127     Вызывает LZ4_writeLE16(op, (U16)offset)
1127     Обновляет op операцией += с 2
1128   Иначе
1129     Вызывает DEBUGLOG(6, "             with offset=%u  (same segment)", (U32)(ip - match))
1130     Вызывает assert(ip-match <= LZ4_DISTANCE_MAX)
1131     Вызывает LZ4_writeLE16(op, (U16)(ip - match))
1131     Обновляет op операцией += с 2
1135   Объявляет — unsigned matchCode;
1137   Если ( (dictDirective==usingExtDict || dictDirective==usingDictCtx) && (lowLimit==dictionary) /* match within extDict */ )
1139     Объявляет — const BYTE* limit = ip + (dictEnd-match);
1140     Вызывает assert(dictEnd > match)
1141     Если (limit > matchlimit)
1141       Записывает в limit значение matchlimit
1142     Записывает в matchCode значение LZ4_count(ip+MINMATCH, match+MINMATCH, limit)
1143     Обновляет ip операцией += с (size_t)matchCode + MINMATCH
1144     Если (ip==limit)
1145       Объявляет — unsigned const more = LZ4_count(limit, (const BYTE*)source, matchlimit);
1146       Обновляет matchCode операцией += с more
1147       Обновляет ip операцией += с more
1149     Вызывает DEBUGLOG(6, "             with matchLength=%u starting in extDict", matchCode+MINMATCH)
1150   Иначе
1151     Записывает в matchCode значение LZ4_count(ip+MINMATCH, match+MINMATCH, matchlimit)
1152     Обновляет ip операцией += с (size_t)matchCode + MINMATCH
1153     Вызывает DEBUGLOG(6, "             with matchLength=%u", matchCode+MINMATCH)
1156   Если ((outputDirective) && /* Check output buffer overflow */ (unlikely(op + (1 + LASTLITERALS) + (matchCode+240)/255 > olimit)) )
1158     Если (outputDirective == fillOutput)
1160       Объявляет — U32 newMatchCode = 15 /* in token */ - 1 /* to avoid needing a zero byte */ + ((U32)(olimit - op) - 1 - LASTLITERALS) * 255;
1161       Обновляет ip операцией -= с matchCode - newMatchCode
1162       Вызывает assert(newMatchCode < matchCode)
1163       Записывает в matchCode значение newMatchCode
1164       Если (unlikely(ip <= filledIp))
1170         Объявляет — const BYTE* ptr;
1171         Вызывает DEBUGLOG(5, "Clearing %u positions", (U32)(filledIp - ip))
1172         Цикл — for (ptr = ip; ptr <= filledIp; ++ptr)
1173           Объявляет — U32 const h = LZ4_hashPosition(ptr, tableType);
1174           Вызывает LZ4_clearHash(h, cctx->hashTable, tableType)
1177     Иначе
1178       Вызывает assert(outputDirective == limitedOutput)
1179       Возвращает 0
1182   Если (matchCode >= ML_MASK)
1183     Обновляет *token операцией += с ML_MASK
1184     Обновляет matchCode операцией -= с ML_MASK
1185     Вызывает LZ4_write32(op, 0xFFFFFFFF)
1186     Цикл с условием — while (matchCode >= 4*255)
1187       Обновляет op операцией += с 4
1188       Вызывает LZ4_write32(op, 0xFFFFFFFF)
1189       Обновляет matchCode операцией -= с 4*255
1191     Обновляет op операцией += с matchCode / 255
1192     Записывает в *op++ значение (BYTE)(matchCode % 255)
1193   Иначе
1194     Обновляет *token операцией += с (BYTE)(matchCode)
1197   Вызывает assert(!(outputDirective == fillOutput && op + 1 + LASTLITERALS > olimit))
1199   Записывает в anchor значение ip
1202   Если (ip >= mflimitPlusOne)
1202     Выходит из ближайшего цикла или switch — break;
1205   Вызывает LZ4_putPosition(ip-2, cctx->hashTable, tableType, base)
1208   Если (tableType == byPtr)
1210     Записывает в match значение LZ4_getPosition(ip, cctx->hashTable, tableType, base)
1211     Вызывает LZ4_putPosition(ip, cctx->hashTable, tableType, base)
1212     Если ( (match+LZ4_DISTANCE_MAX >= ip) && (LZ4_read32(match) == LZ4_read32(ip)) )
1214       Записывает в token значение op++
1214       Записывает в *token значение 0
1214       Переходит к метке — goto _next_match;
1216   Иначе
1218     Объявляет — U32 const h = LZ4_hashPosition(ip, tableType);
1219     Объявляет — U32 const current = (U32)(ip-base);
1220     Объявляет — U32 matchIndex = LZ4_getIndexOnHash(h, cctx->hashTable, tableType);
1221     Вызывает assert(matchIndex < current)
1222     Если (dictDirective == usingDictCtx)
1223       Если (matchIndex < startIndex)
1225         Записывает в matchIndex значение LZ4_getIndexOnHash(h, dictCtx->hashTable, byU32)
1226         Записывает в match значение dictBase + matchIndex
1227         Записывает в lowLimit значение dictionary
1228         Обновляет matchIndex операцией += с dictDelta
1229       Иначе
1230         Записывает в match значение base + matchIndex
1231         Записывает в lowLimit значение (const BYTE*)source
1233     Иначе
1233       Если (dictDirective==usingExtDict)
1234         Если (matchIndex < startIndex)
1235           Вызывает assert(dictBase)
1236           Записывает в match значение dictBase + matchIndex
1237           Записывает в lowLimit значение dictionary
1238         Иначе
1239           Записывает в match значение base + matchIndex
1240           Записывает в lowLimit значение (const BYTE*)source
1242       Иначе
1243         Записывает в match значение base + matchIndex
1245     Вызывает LZ4_putIndexOnHash(current, h, cctx->hashTable, tableType)
1246     Вызывает assert(matchIndex < current)
1247     Если ( ((dictIssue==dictSmall) ? (matchIndex >= prefixIdxLimit) : 1) && (((tableType==byU16) && (LZ4_DISTANCE_MAX == LZ4_DISTANCE_ABSOLUTE_MAX)) ? 1 : (matchIndex+LZ4_DISTANCE_MAX >= current)) && (LZ4_read32(match) == LZ4_read32(ip)) )
1250       Записывает в token значение op++
1251       Записывает в *token значение 0
1252       Если (maybe_extMem)
1252         Записывает в offset значение current - matchIndex
1253       Вызывает DEBUGLOG(6, "seq.start:%i, literals=%u, match.start:%i", (int)(anchor-(const BYTE*)source), 0, (int)(ip-(const BYTE*)source))
1255       Переходит к метке — goto _next_match;
1260   Записывает в forwardH значение LZ4_hashPosition(++ip, tableType)
1264 Операция — _last_literals: /* Encode Last Literals */ { size_t lastRun = (size_t)(iend - anchor); if ( (outputDirective) && /* Check output buffer overflow */ (op + lastRun + 1 + ((lastRun+255-RUN_MASK)/255) > olimit)) { if (outputDirective == fillOutput) { /* adapt lastRun to fill 'dst' */ assert(olimit >= op); lastRun = (size_t)(olimit-op) - 1/*token*/; lastRun -= (lastRun + 256 - RUN_MASK) / 256; /*additional length tokens*/ } else { assert(outputDirective == limitedOutput); return 0; /* cannot compress within `dst` budget. Stored indexes in hash table are nonetheless fine */ } } DEBUGLOG(6, "Final literal run : %i literals", (int)lastRun); if (lastRun >= RUN_MASK) { size_t accumulator = lastRun - RUN_MASK; *op++ = RUN_MASK << ML_BITS; for(; accumulator >= 255 ; accumulator-=255) *op++ = 255; *op++ = (BYTE) accumulator; } else { *op++ = (BYTE)(lastRun<<ML_BITS); } LZ4_memcpy(op, anchor, lastRun); ip = anchor + lastRun; op += lastRun; }
1293 Если (outputDirective == fillOutput)
1294   Записывает в *inputConsumed значение (int) (((const char*)ip)-source)
1296 Записывает в result значение (int)(((char*)op) - dest)
1297 Вызывает assert(result > 0)
1298 Вызывает DEBUGLOG(5, "LZ4_compress_generic: compressed %i bytes into %i bytes", inputSize, result)
1299 Возвращает result
```

<a id="sym-1189005"></a>

## LZ4_compress_generic

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1306 · function

```
LZ4_FORCE_INLINE int LZ4_compress_generic(LZ4_stream_t_internal * const cctx,const char * const src,char * const dst,const int srcSize,int * inputConsumed,const int dstCapacity,const limitedOutput_directive outputDirective,const tableType_t tableType,const dict_directive dictDirective,const dictIssue_directive dictIssue,const int acceleration)
```

AST · строки 1306–1341

```
1319 Вызывает DEBUGLOG(5, "LZ4_compress_generic: srcSize=%i, dstCapacity=%i", srcSize, dstCapacity)
1322 Если ((U32)srcSize > (U32)LZ4_MAX_INPUT_SIZE)
1322   Возвращает 0
1323 Если (srcSize == 0)
1324   Если (outputDirective != notLimited && dstCapacity <= 0)
1324     Возвращает 0
1325   Вызывает DEBUGLOG(5, "Generating an empty block")
1326   Вызывает assert(outputDirective == notLimited || dstCapacity >= 1)
1327   Вызывает assert(dst != NULL)
1328   Записывает в dst[0] значение 0
1329   Если (outputDirective == fillOutput)
1330     Вызывает assert (inputConsumed != NULL)
1331     Записывает в *inputConsumed значение 0
1333   Возвращает 1
1335 Вызывает assert(src != NULL)
1337 Возвращает LZ4_compress_generic_validated(cctx, src, dst, srcSize, inputConsumed, /* only written into if outputDirective == fillOutput */ dstCapacity, outputDirective, tableType, dictDirective, dictIssue, acceleration)
```

<a id="sym-1189006"></a>

## LZ4_compress_fast_extState

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1344 · function

```
int LZ4_compress_fast_extState(void * state,const char * source,char * dest,int inputSize,int maxOutputSize,int acceleration)
```

AST · строки 1344–1365

```
1346 Объявляет — LZ4_stream_t_internal* const ctx = & LZ4_initStream(state, sizeof(LZ4_stream_t)) -> internal_donotuse;
1347 Вызывает assert(ctx != NULL)
1348 Если (acceleration < 1)
1348   Записывает в acceleration значение LZ4_ACCELERATION_DEFAULT
1349 Если (acceleration > LZ4_ACCELERATION_MAX)
1349   Записывает в acceleration значение LZ4_ACCELERATION_MAX
1350 Если (maxOutputSize >= LZ4_compressBound(inputSize))
1351   Если (inputSize < LZ4_64Klimit)
1352     Возвращает LZ4_compress_generic(ctx, source, dest, inputSize, NULL, 0, notLimited, byU16, noDict, noDictIssue, acceleration)
1353   Иначе
1354     Объявляет — const tableType_t tableType = ((sizeof(void*)==4) && ((uptrval)source > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1355     Возвращает LZ4_compress_generic(ctx, source, dest, inputSize, NULL, 0, notLimited, tableType, noDict, noDictIssue, acceleration)
1357 Иначе
1358   Если (inputSize < LZ4_64Klimit)
1359     Возвращает LZ4_compress_generic(ctx, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, byU16, noDict, noDictIssue, acceleration)
1360   Иначе
1361     Объявляет — const tableType_t tableType = ((sizeof(void*)==4) && ((uptrval)source > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1362     Возвращает LZ4_compress_generic(ctx, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, noDict, noDictIssue, acceleration)
```

<a id="sym-1189007"></a>

## LZ4_compress_fast_extState_fastReset

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1376 · function

```
int LZ4_compress_fast_extState_fastReset(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

AST · строки 1376–1411

```
1378 Объявляет — LZ4_stream_t_internal* ctx = &((LZ4_stream_t*)state)->internal_donotuse;
1379 Если (acceleration < 1)
1379   Записывает в acceleration значение LZ4_ACCELERATION_DEFAULT
1380 Если (acceleration > LZ4_ACCELERATION_MAX)
1380   Записывает в acceleration значение LZ4_ACCELERATION_MAX
1382 Если (dstCapacity >= LZ4_compressBound(srcSize))
1383   Если (srcSize < LZ4_64Klimit)
1384     Объявляет — const tableType_t tableType = byU16;
1385     Вызывает LZ4_prepareTable(ctx, srcSize, tableType)
1386     Если (ctx->currentOffset)
1387       Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, 0, notLimited, tableType, noDict, dictSmall, acceleration)
1388     Иначе
1389       Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, 0, notLimited, tableType, noDict, noDictIssue, acceleration)
1391   Иначе
1392     Объявляет — const tableType_t tableType = ((sizeof(void*)==4) && ((uptrval)src > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1393     Вызывает LZ4_prepareTable(ctx, srcSize, tableType)
1394     Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, 0, notLimited, tableType, noDict, noDictIssue, acceleration)
1396 Иначе
1397   Если (srcSize < LZ4_64Klimit)
1398     Объявляет — const tableType_t tableType = byU16;
1399     Вызывает LZ4_prepareTable(ctx, srcSize, tableType)
1400     Если (ctx->currentOffset)
1401       Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, dstCapacity, limitedOutput, tableType, noDict, dictSmall, acceleration)
1402     Иначе
1403       Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, dstCapacity, limitedOutput, tableType, noDict, noDictIssue, acceleration)
1405   Иначе
1406     Объявляет — const tableType_t tableType = ((sizeof(void*)==4) && ((uptrval)src > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1407     Вызывает LZ4_prepareTable(ctx, srcSize, tableType)
1408     Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, dstCapacity, limitedOutput, tableType, noDict, noDictIssue, acceleration)
```

<a id="sym-1189008"></a>

## LZ4_compress_fast

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1414 · function

```
int LZ4_compress_fast(const char * source,char * dest,int inputSize,int maxOutputSize,int acceleration)
```

AST · строки 1414–1430

```
1416 Объявляет — int result;
1417 Ветка препроцессора — #if (LZ4_HEAPMODE)
1418   Объявляет — LZ4_stream_t* ctxPtr = (LZ4_stream_t*)ALLOC(sizeof(LZ4_stream_t));
1419   Если (ctxPtr == NULL)
1419     Возвращает 0
1420   Ветка препроцессора — #else
1421     Объявляет — LZ4_stream_t ctx;
1422     Объявляет — LZ4_stream_t* const ctxPtr = &ctx;
1424 Записывает в result значение LZ4_compress_fast_extState(ctxPtr, source, dest, inputSize, maxOutputSize, acceleration)
1426 Ветка препроцессора — #if (LZ4_HEAPMODE)
1427   Вызывает FREEMEM(ctxPtr)
1429 Возвращает result
```

<a id="sym-1189009"></a>

## LZ4_compress_default

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1433 · function

```
int LZ4_compress_default(const char * src,char * dst,int srcSize,int maxOutputSize)
```

Возвращает результат LZ4_compress_fast с аргументами src, dst, srcSize, maxOutputSize, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1433–1436

```
1435 Возвращает LZ4_compress_fast(src, dst, srcSize, maxOutputSize, 1)
```

<a id="sym-1189010"></a>

## LZ4_compress_destSize_extState

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1442 · function

```
int LZ4_compress_destSize_extState(LZ4_stream_t * state,const char * src,char * dst,int * srcSizePtr,int targetDstSize)
```

AST · строки 1442–1456

```
1444 Объявляет — void* const s = LZ4_initStream(state, sizeof (*state));
1445 Вызывает assert(s != NULL)
1445 Операция — (void)s
1447 Если (targetDstSize >= LZ4_compressBound(*srcSizePtr))
1448   Возвращает LZ4_compress_fast_extState(state, src, dst, *srcSizePtr, targetDstSize, 1)
1449 Иначе
1450   Если (*srcSizePtr < LZ4_64Klimit)
1451     Возвращает LZ4_compress_generic(&state->internal_donotuse, src, dst, *srcSizePtr, srcSizePtr, targetDstSize, fillOutput, byU16, noDict, noDictIssue, 1)
1452   Иначе
1453     Объявляет — tableType_t const addrMode = ((sizeof(void*)==4) && ((uptrval)src > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1454     Возвращает LZ4_compress_generic(&state->internal_donotuse, src, dst, *srcSizePtr, srcSizePtr, targetDstSize, fillOutput, addrMode, noDict, noDictIssue, 1)
```

<a id="sym-1189011"></a>

## LZ4_compress_destSize

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1459 · function

```
int LZ4_compress_destSize(const char * src,char * dst,int * srcSizePtr,int targetDstSize)
```

AST · строки 1459–1475

```
1461 Ветка препроцессора — #if (LZ4_HEAPMODE)
1462   Объявляет — LZ4_stream_t* ctx = (LZ4_stream_t*)ALLOC(sizeof(LZ4_stream_t));
1463   Если (ctx == NULL)
1463     Возвращает 0
1464   Ветка препроцессора — #else
1465     Объявляет — LZ4_stream_t ctxBody;
1466     Объявляет — LZ4_stream_t* ctx = &ctxBody;
1469 Объявляет — int result = LZ4_compress_destSize_extState(ctx, src, dst, srcSizePtr, targetDstSize);
1471 Ветка препроцессора — #if (LZ4_HEAPMODE)
1472   Вызывает FREEMEM(ctx)
1474 Возвращает result
```

<a id="sym-1189012"></a>

## LZ4_createStream

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1484 · function

```
LZ4_stream_t * LZ4_createStream(void)
```

AST · строки 1484–1492

```
1486 Объявляет — LZ4_stream_t* const lz4s = (LZ4_stream_t*)ALLOC(sizeof(LZ4_stream_t));
1487 Вызывает LZ4_STATIC_ASSERT(sizeof(LZ4_stream_t) >= sizeof(LZ4_stream_t_internal))
1488 Вызывает DEBUGLOG(4, "LZ4_createStream %p", lz4s)
1489 Если (lz4s == NULL)
1489   Возвращает NULL
1490 Вызывает LZ4_initStream(lz4s, sizeof(*lz4s))
1491 Возвращает lz4s
```

<a id="sym-1189013"></a>

## LZ4_stream_t_alignment

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1495 · function

```
size_t LZ4_stream_t_alignment(void)
```

AST · строки 1495–1503

```
1497 Ветка препроцессора — #if LZ4_ALIGN_TEST
1498   Операция — typedef struct { char c; LZ4_stream_t t; } t_a;
1499   Возвращает sizeof(t_a) - sizeof(LZ4_stream_t)
1500   Ветка препроцессора — #else
1501     Возвращает 1
```

<a id="sym-1189014"></a>

## LZ4_initStream

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1505 · function

```
LZ4_stream_t * LZ4_initStream(void * buffer,size_t size)
```

AST · строки 1505–1513

```
1507 Вызывает DEBUGLOG(5, "LZ4_initStream")
1508 Если (buffer == NULL)
1508   Возвращает NULL
1509 Если (size < sizeof(LZ4_stream_t))
1509   Возвращает NULL
1510 Если (!LZ4_isAligned(buffer, LZ4_stream_t_alignment()))
1510   Возвращает NULL
1511 Вызывает MEM_INIT(buffer, 0, sizeof(LZ4_stream_t_internal))
1512 Возвращает (LZ4_stream_t*)buffer
```

<a id="sym-1189015"></a>

## LZ4_resetStream

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1517 · function

```
void LZ4_resetStream(LZ4_stream_t * LZ4_stream)
```

AST · строки 1517–1521

```
1519 Вызывает DEBUGLOG(5, "LZ4_resetStream (ctx:%p)", LZ4_stream)
1520 Вызывает MEM_INIT(LZ4_stream, 0, sizeof(LZ4_stream_t_internal))
```

<a id="sym-1189016"></a>

## LZ4_resetStream_fast

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1523 · function

```
void LZ4_resetStream_fast(LZ4_stream_t * ctx)
```

AST · строки 1523–1525

```
1524 Вызывает LZ4_prepareTable(&(ctx->internal_donotuse), 0, byU32)
```

<a id="sym-1189017"></a>

## LZ4_freeStream

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1528 · function

```
int LZ4_freeStream(LZ4_stream_t * LZ4_stream)
```

AST · строки 1528–1534

```
1530 Если (!LZ4_stream)
1530   Возвращает 0
1531 Вызывает DEBUGLOG(5, "LZ4_freeStream %p", LZ4_stream)
1532 Вызывает FREEMEM(LZ4_stream)
1533 Возвращает (0)
```

<a id="sym-1189018"></a>

## LZ4_loadDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1539 · function

```
int LZ4_loadDict(LZ4_stream_t * LZ4_dict,const char * dictionary,int dictSize)
```

AST с фрагментами · строки 1539–1579

```
1541 Объявляет — LZ4_stream_t_internal* dict = &LZ4_dict->internal_donotuse;
1542 Объявляет — const tableType_t tableType = byU32;
1543 Объявляет — const BYTE* p = (const BYTE*)dictionary;
1544 Объявляет — const BYTE* const dictEnd = p + dictSize;
1545 Объявляет — const BYTE* base;
1547 Вызывает DEBUGLOG(4, "LZ4_loadDict (%i bytes from %p into %p)", dictSize, dictionary, LZ4_dict)
1553 Вызывает LZ4_resetStream(LZ4_dict)
1561 Обновляет dict->currentOffset операцией += с 64
1563 Если (dictSize < (int)HASH_UNIT)
1564   Возвращает 0
1567 Если ((dictEnd - p) > 64 KB)
1567   Записывает в p значение dictEnd - 64
1568 Записывает в base значение dictEnd - dict->currentOffset
1569 Записывает в dict->dictionary значение p
1570 Записывает в dict->dictSize значение (U32)(dictEnd - p)
1571 Записывает в dict->tableType значение (U32)tableType
1573 Цикл с условием — while (p <= dictEnd-HASH_UNIT)
1574   Вызывает LZ4_putPosition(p, dict->hashTable, tableType, base)
1575   Обновляет p операцией += с 3
1578 Возвращает (int)dict->dictSize
```

<a id="sym-1189019"></a>

## LZ4_attach_dictionary

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1581 · function

```
void LZ4_attach_dictionary(LZ4_stream_t * workingStream,const LZ4_stream_t * dictionaryStream)
```

AST с фрагментами · строки 1581–1607

```
1583 Объявляет — const LZ4_stream_t_internal* dictCtx = (dictionaryStream == NULL) ? NULL : &(dictionaryStream->internal_donotuse);
1586 Вызывает DEBUGLOG(4, "LZ4_attach_dictionary (%p, %p, size %u)", workingStream, dictionaryStream, dictCtx != NULL ? dictCtx->dictSize : 0)
1590 Если (dictCtx != NULL)
1596   Если (workingStream->internal_donotuse.currentOffset == 0)
1597     Записывает в workingStream->internal_donotuse.currentOffset значение 64
1602   Если (dictCtx->dictSize == 0)
1603     Записывает в dictCtx значение NULL
1606 Записывает в workingStream->internal_donotuse.dictCtx значение dictCtx
```

<a id="sym-1189020"></a>

## LZ4_renormDictT

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1610 · function

```
void LZ4_renormDictT(LZ4_stream_t_internal * LZ4_dict,int nextSize)
```

AST с фрагментами · строки 1610–1627

```
1612 Вызывает assert(nextSize >= 0)
1613 Если (LZ4_dict->currentOffset + (unsigned)nextSize > 0x80000000)
1615   Объявляет — U32 const delta = LZ4_dict->currentOffset - 64 KB;
1616   Объявляет — const BYTE* dictEnd = LZ4_dict->dictionary + LZ4_dict->dictSize;
1617   Объявляет — int i;
1618   Вызывает DEBUGLOG(4, "LZ4_renormDictT")
1619   Цикл — for (i=0; i<LZ4_HASH_SIZE_U32; i++)
1620     Если (LZ4_dict->hashTable[i] < delta)
1620       Записывает в LZ4_dict->hashTable[i] значение 0
1621     Иначе
1621       Обновляет LZ4_dict->hashTable[i] операцией -= с delta
1623   Записывает в LZ4_dict->currentOffset значение 64
1624   Если (LZ4_dict->dictSize > 64 KB)
1624     Записывает в LZ4_dict->dictSize значение 64
1625   Записывает в LZ4_dict->dictionary значение dictEnd - LZ4_dict->dictSize
```

<a id="sym-1189021"></a>

## LZ4_compress_fast_continue

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1630 · function

```
int LZ4_compress_fast_continue(LZ4_stream_t * LZ4_stream,const char * source,char * dest,int inputSize,int maxOutputSize,int acceleration)
```

AST с фрагментами · строки 1630–1706

```
1635 Объявляет — const tableType_t tableType = byU32;
1636 Объявляет — LZ4_stream_t_internal* const streamPtr = &LZ4_stream->internal_donotuse;
1637 Объявляет — const char* dictEnd = streamPtr->dictSize ? (const char*)streamPtr->dictionary + streamPtr->dictSize : NULL;
1639 Вызывает DEBUGLOG(5, "LZ4_compress_fast_continue (inputSize=%i, dictSize=%u)", inputSize, streamPtr->dictSize)
1641 Вызывает LZ4_renormDictT(streamPtr, inputSize)
1642 Если (acceleration < 1)
1642   Записывает в acceleration значение LZ4_ACCELERATION_DEFAULT
1643 Если (acceleration > LZ4_ACCELERATION_MAX)
1643   Записывает в acceleration значение LZ4_ACCELERATION_MAX
1646 Если ( (streamPtr->dictSize < 4) /* tiny dictionary : not enough for a hash */ && (dictEnd != source) /* prefix mode */ && (inputSize > 0) /* tolerance : don't lose history, in case next invocation would use prefix mode */ && (streamPtr->dictCtx == NULL) /* usingDictCtx */ )
1651   Вызывает DEBUGLOG(5, "LZ4_compress_fast_continue: dictSize(%u) at addr:%p is too small", streamPtr->dictSize, streamPtr->dictionary)
1653   Записывает в streamPtr->dictSize значение 0
1654   Записывает в streamPtr->dictionary значение (const BYTE*)source
1655   Записывает в dictEnd значение source
1659 Объявляет — const char* const sourceEnd = source + inputSize;
1660 Если ((sourceEnd > (const char*)streamPtr->dictionary) && (sourceEnd < dictEnd))
1661   Записывает в streamPtr->dictSize значение (U32)(dictEnd - sourceEnd)
1662   Если (streamPtr->dictSize > 64 KB)
1662     Записывает в streamPtr->dictSize значение 64
1663   Если (streamPtr->dictSize < 4)
1663     Записывает в streamPtr->dictSize значение 0
1664   Записывает в streamPtr->dictionary значение (const BYTE*)dictEnd - streamPtr->dictSize
1669 Если (dictEnd == source)
1670   Если ((streamPtr->dictSize < 64 KB) && (streamPtr->dictSize < streamPtr->currentOffset))
1671     Возвращает LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, withPrefix64k, dictSmall, acceleration)
1672   Иначе
1673     Возвращает LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, withPrefix64k, noDictIssue, acceleration)
1677 Объявляет — int result;
1678 Если (streamPtr->dictCtx)
1685   Если (inputSize > 4 KB)
1690     Вызывает LZ4_memcpy(streamPtr, streamPtr->dictCtx, sizeof(*streamPtr))
1691     Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, usingExtDict, noDictIssue, acceleration)
1692   Иначе
1693     Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, usingDictCtx, noDictIssue, acceleration)
1695 Иначе
1696   Если ((streamPtr->dictSize < 64 KB) && (streamPtr->dictSize < streamPtr->currentOffset))
1697     Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, usingExtDict, dictSmall, acceleration)
1698   Иначе
1699     Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, usingExtDict, noDictIssue, acceleration)
1702 Записывает в streamPtr->dictionary значение (const BYTE*)source
1703 Записывает в streamPtr->dictSize значение (U32)inputSize
1704 Возвращает result
```

<a id="sym-1189022"></a>

## LZ4_compress_forceExtDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1710 · function

```
int LZ4_compress_forceExtDict(LZ4_stream_t * LZ4_dict,const char * source,char * dest,int srcSize)
```

AST с фрагментами · строки 1710–1727

```
1712 Объявляет — LZ4_stream_t_internal* streamPtr = &LZ4_dict->internal_donotuse;
1713 Объявляет — int result;
1715 Вызывает LZ4_renormDictT(streamPtr, srcSize)
1717 Если ((streamPtr->dictSize < 64 KB) && (streamPtr->dictSize < streamPtr->currentOffset))
1718   Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, srcSize, NULL, 0, notLimited, byU32, usingExtDict, dictSmall, 1)
1719 Иначе
1720   Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, srcSize, NULL, 0, notLimited, byU32, usingExtDict, noDictIssue, 1)
1723 Записывает в streamPtr->dictionary значение (const BYTE*)source
1724 Записывает в streamPtr->dictSize значение (U32)srcSize
1726 Возвращает result
```

<a id="sym-1189023"></a>

## LZ4_saveDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1737 · function

```
int LZ4_saveDict(LZ4_stream_t * LZ4_dict,char * safeBuffer,int dictSize)
```

AST с фрагментами · строки 1737–1757

```
1739 Объявляет — LZ4_stream_t_internal* const dict = &LZ4_dict->internal_donotuse;
1741 Вызывает DEBUGLOG(5, "LZ4_saveDict : dictSize=%i, safeBuffer=%p", dictSize, safeBuffer)
1743 Если ((U32)dictSize > 64 KB)
1743   Записывает в dictSize значение 64
1744 Если ((U32)dictSize > dict->dictSize)
1744   Записывает в dictSize значение (int)dict->dictSize
1746 Если (safeBuffer == NULL)
1746   Вызывает assert(dictSize == 0)
1747 Если (dictSize > 0)
1748   Объявляет — const BYTE* const previousDictEnd = dict->dictionary + dict->dictSize;
1749   Вызывает assert(dict->dictionary)
1750   Вызывает LZ4_memmove(safeBuffer, previousDictEnd - dictSize, (size_t)dictSize)
1753 Записывает в dict->dictionary значение (const BYTE*)safeBuffer
1754 Записывает в dict->dictSize значение (U32)dictSize
1756 Возвращает dictSize
```

<a id="sym-1189024"></a>

## read_long_length_no_check

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1775 · function

```
size_t read_long_length_no_check(const BYTE ** pp)
```

AST с фрагментами · строки 1775–1781

```
1777 Объявляет — size_t b, l = 0;
1778 Тело цикла — do
1778   Записывает в b значение **pp
1778   Операция — (*pp)++
1778   Обновляет l операцией += с b
1778 Условие продолжения — (b==255)
1779 Вызывает DEBUGLOG(6, "read_long_length_no_check: +length=%zu using %zu input bytes", l, l/255 + 1)
1780 Возвращает l
```

<a id="sym-1189025"></a>

## LZ4_decompress_unsafe_generic

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1793 · function

```
LZ4_FORCE_INLINE int LZ4_decompress_unsafe_generic(const BYTE * const istart,BYTE * const ostart,int decompressedSize,size_t prefixSize,const BYTE * const dictStart,const size_t dictSize)
```

AST · строки 1793–1889

```
1803 Объявляет — const BYTE* ip = istart;
1804 Объявляет — BYTE* op = (BYTE*)ostart;
1805 Объявляет — BYTE* const oend = ostart + decompressedSize;
1806 Объявляет — const BYTE* const prefixStart = ostart - prefixSize;
1808 Вызывает DEBUGLOG(5, "LZ4_decompress_unsafe_generic")
1809 Если (dictStart == NULL)
1809   Вызывает assert(dictSize == 0)
1811 Цикл с условием — while (1)
1813   Объявляет — unsigned token = *ip++;
1816   Объявляет — size_t ll = token >> ML_BITS;
1817   Если (ll==15)
1819     Обновляет ll операцией += с read_long_length_no_check(&ip)
1821   Если ((size_t)(oend-op) < ll)
1821     Возвращает -1
1822   Вызывает LZ4_memmove(op, ip, ll)
1823   Обновляет op операцией += с ll
1824   Обновляет ip операцией += с ll
1825   Если ((size_t)(oend-op) < MFLIMIT)
1826     Если (op==oend)
1826       Выходит из ближайшего цикла или switch — break;
1827     Вызывает DEBUGLOG(5, "invalid: literals end at distance %zi from end of block", oend-op)
1830     Возвращает -1
1834   Объявляет — size_t ml = token & 15;
1835   Объявляет — size_t const offset = LZ4_readLE16(ip);
1836   Обновляет ip операцией += с 2
1838   Если (ml==15)
1840     Обновляет ml операцией += с read_long_length_no_check(&ip)
1842   Обновляет ml операцией += с MINMATCH
1844   Если ((size_t)(oend-op) < ml)
1844     Возвращает -1
1846   Объявляет — const BYTE* match = op - offset;
1849   Если (offset > (size_t)(op - prefixStart) + dictSize)
1850     Вызывает DEBUGLOG(6, "offset out of range")
1851     Возвращает -1
1855   Если (offset > (size_t)(op - prefixStart))
1857     Объявляет — const BYTE* const dictEnd = dictStart + dictSize;
1858     Объявляет — const BYTE* extMatch = dictEnd - (offset - (size_t)(op-prefixStart));
1859     Объявляет — size_t const extml = (size_t)(dictEnd - extMatch);
1860     Если (extml > ml)
1862       Вызывает LZ4_memmove(op, extMatch, ml)
1863       Обновляет op операцией += с ml
1864       Записывает в ml значение 0
1865     Иначе
1867       Вызывает LZ4_memmove(op, extMatch, extml)
1868       Обновляет op операцией += с extml
1869       Обновляет ml операцией -= с extml
1871     Записывает в match значение prefixStart
1875   Объявляет — size_t u;
1876   Цикл — for (u=0; u<ml; u++)
1877     Записывает в op[u] значение match[u]
1879   Обновляет op операцией += с ml
1880   Если ((size_t)(oend-op) < LASTLITERALS)
1881     Вызывает DEBUGLOG(5, "invalid: match ends at distance %zi from end of block", oend-op)
1884     Возвращает -1
1888 Возвращает (int)(ip - istart)
```

<a id="sym-1189026"></a>

## read_variable_length

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1902 · function

```
LZ4_FORCE_INLINE Rvl_t read_variable_length(const BYTE ** ip,const BYTE * ilimit,int initial_check)
```

AST · строки 1902–1926

```
1905 Объявляет — Rvl_t s, length = 0;
1906 Вызывает assert(ip != NULL)
1907 Вызывает assert(*ip != NULL)
1908 Вызывает assert(ilimit != NULL)
1909 Если (initial_check && unlikely((*ip) >= ilimit))
1910   Возвращает rvl_error
1912 Тело цикла — do
1913   Записывает в s значение **ip
1914   Операция — (*ip)++
1915   Обновляет length операцией += с s
1916   Если (unlikely((*ip) > ilimit))
1917     Возвращает rvl_error
1920   Если ((sizeof(length)<8) && unlikely(length > ((Rvl_t)(-1)/2)) )
1921     Возвращает rvl_error
1912 Условие продолжения — (s==255)
1925 Возвращает length
```

<a id="sym-1189027"></a>

## LZ4_decompress_generic

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 1935 · function

```
LZ4_FORCE_INLINE int LZ4_decompress_generic(const char * const src,char * const dst,int srcSize,int outputSize,earlyEnd_directive partialDecoding,dict_directive dict,const BYTE * const lowPrefix,const BYTE * const dictStart,const size_t dictSize)
```

AST с фрагментами · строки 1935–2337

```
1948 Если ((src == NULL) || (outputSize < 0))
1948   Возвращает -1
1950 Объявляет — const BYTE* ip = (const BYTE*) src;
1951 Объявляет — const BYTE* const iend = ip + srcSize;
1953 Объявляет — BYTE* op = (BYTE*) dst;
1954 Объявляет — BYTE* const oend = op + outputSize;
1955 Объявляет — BYTE* cpy;
1957 Объявляет — const BYTE* const dictEnd = (dictStart == NULL) ? NULL : dictStart + dictSize;
1959 Объявляет — const int checkOffset = (dictSize < (int)(64 KB));
1963 Объявляет — const BYTE* const shortiend = iend - 14 /*maxLL*/ - 2 /*offset*/;
1964 Объявляет — const BYTE* const shortoend = oend - 14 /*maxLL*/ - 18 /*maxML*/;
1966 Объявляет — const BYTE* match;
1967 Объявляет — size_t offset;
1968 Объявляет — unsigned token;
1969 Объявляет — size_t length;
1972 Вызывает DEBUGLOG(5, "LZ4_decompress_generic (srcSize:%i, dstSize:%i)", srcSize, outputSize)
1975 Вызывает assert(lowPrefix <= op)
1976 Если (unlikely(outputSize==0))
1978   Если (partialDecoding)
1978     Возвращает 0
1979   Возвращает ((srcSize==1) && (*ip==0)) ? 0 : -1
1981 Если (unlikely(srcSize==0))
1981   Возвращает -1
1987 Ветка препроцессора — #if LZ4_FAST_DEC_LOOP
1988   Если ((oend - op) < FASTLOOP_SAFE_DISTANCE)
1989     Вызывает DEBUGLOG(6, "skip fast decode loop")
1990     Переходит к метке — goto safe_decode;
1994   Цикл с условием — while (1)
1996     Вызывает assert(oend - op >= FASTLOOP_SAFE_DISTANCE)
1997     Вызывает assert(ip < iend)
1998     Записывает в token значение *ip++
1999     Записывает в length значение token >> ML_BITS
2002     Если (length == RUN_MASK)
2003       Объявляет — size_t const addl = read_variable_length(&ip, iend-RUN_MASK, 1);
2004       Если (addl == rvl_error)
2004         Переходит к метке — goto _output_error;
2005       Обновляет length операцией += с addl
2006       Если (unlikely((uptrval)(op)+length<(uptrval)(op)))
2006         Переходит к метке — goto _output_error;
2007       Если (unlikely((uptrval)(ip)+length<(uptrval)(ip)))
2007         Переходит к метке — goto _output_error;
2010       Записывает в cpy значение op+length
2011       Вызывает LZ4_STATIC_ASSERT(MFLIMIT >= WILDCOPYLENGTH)
2012       Если ((cpy>oend-32) || (ip+length>iend-32))
2012         Переходит к метке — goto safe_literal_copy;
2013       Вызывает LZ4_wildCopy32(op, ip, cpy)
2014       Обновляет ip операцией += с length
2014       Записывает в op значение cpy
2015     Иначе
2016       Записывает в cpy значение op+length
2017       Вызывает DEBUGLOG(7, "copy %u bytes in a 16-bytes stripe", (unsigned)length)
2019       Если (ip > iend-(16 + 1/*max lit + offset + nextToken*/))
2019         Переходит к метке — goto safe_literal_copy;
2021       Вызывает LZ4_memcpy(op, ip, 16)
2022       Обновляет ip операцией += с length
2022       Записывает в op значение cpy
2026     Записывает в offset значение LZ4_readLE16(ip)
2026     Обновляет ip операцией += с 2
2027     Записывает в match значение op - offset
2028     Вызывает assert(match <= op)
2031     Записывает в length значение token & ML_MASK
2033     Если (length == ML_MASK)
2034       Объявляет — size_t const addl = read_variable_length(&ip, iend - LASTLITERALS + 1, 0);
2035       Если (addl == rvl_error)
2035         Переходит к метке — goto _output_error;
2036       Обновляет length операцией += с addl
2037       Обновляет length операцией += с MINMATCH
2038       Если (unlikely((uptrval)(op)+length<(uptrval)op))
2038         Переходит к метке — goto _output_error;
2039       Если ((checkOffset) && (unlikely(match + dictSize < lowPrefix)))
2039         Переходит к метке — goto _output_error;
2040       Если (op + length >= oend - FASTLOOP_SAFE_DISTANCE)
2041         Переходит к метке — goto safe_match_copy;
2043     Иначе
2044       Обновляет length операцией += с MINMATCH
2045       Если (op + length >= oend - FASTLOOP_SAFE_DISTANCE)
2046         Переходит к метке — goto safe_match_copy;
2050       Если ((dict == withPrefix64k) || (match >= lowPrefix))
2051         Если (offset >= 8)
2052           Вызывает assert(match >= lowPrefix)
2053           Вызывает assert(match <= op)
2054           Вызывает assert(op + 18 <= oend)
2056           Вызывает LZ4_memcpy(op, match, 8)
2057           Вызывает LZ4_memcpy(op+8, match+8, 8)
2058           Вызывает LZ4_memcpy(op+16, match+16, 2)
2059           Обновляет op операцией += с length
2060           Переходит к следующей итерации — continue;
2063     Если (checkOffset && (unlikely(match + dictSize < lowPrefix)))
2063       Переходит к метке — goto _output_error;
2065     Если ((dict==usingExtDict) && (match < lowPrefix))
2066       Вызывает assert(dictEnd != NULL)
2067       Если (unlikely(op+length > oend-LASTLITERALS))
2068         Если (partialDecoding)
2069           Вызывает DEBUGLOG(7, "partialDecoding: dictionary match, close to dstEnd")
2070           Записывает в length значение MIN(length, (size_t)(oend-op))
2071         Иначе
2072           Переходит к метке — goto _output_error;
2075       Если (length <= (size_t)(lowPrefix-match))
2077         Вызывает LZ4_memmove(op, dictEnd - (lowPrefix-match), length)
2078         Обновляет op операцией += с length
2079       Иначе
2081         Объявляет — size_t const copySize = (size_t)(lowPrefix - match);
2082         Объявляет — size_t const restSize = length - copySize;
2083         Вызывает LZ4_memcpy(op, dictEnd - copySize, copySize)
2084         Обновляет op операцией += с copySize
2085         Если (restSize > (size_t)(op - lowPrefix))
2086           Объявляет — BYTE* const endOfMatch = op + restSize;
2087           Объявляет — const BYTE* copyFrom = lowPrefix;
2088           Цикл с условием — while (op < endOfMatch)
2088             Записывает в *op++ значение *copyFrom++
2089         Иначе
2090           Вызывает LZ4_memcpy(op, lowPrefix, restSize)
2091           Обновляет op операцией += с restSize
2093       Переходит к следующей итерации — continue;
2097     Записывает в cpy значение op + length
2099     Вызывает assert((op <= oend) && (oend-op >= 32))
2100     Если (unlikely(offset<16))
2101       Вызывает LZ4_memcpy_using_offset(op, match, cpy, offset)
2102     Иначе
2103       Вызывает LZ4_wildCopy32(op, match, cpy)
2106     Записывает в op значение cpy
2108   Операция — safe_decode:
2112 Цикл с условием — while (1)
2113   Вызывает assert(ip < iend)
2114   Записывает в token значение *ip++
2115   Записывает в length значение token >> ML_BITS
2126   Если ( (length != RUN_MASK) /* strictly "less than" on input, to re-enter the loop with at least one byte */ && likely((ip < shortiend) & (op <= shortoend)) )
2130     Вызывает LZ4_memcpy(op, ip, 16)
2131     Обновляет op операцией += с length
2131     Обновляет ip операцией += с length
2135     Записывает в length значение token & ML_MASK
2136     Записывает в offset значение LZ4_readLE16(ip)
2136     Обновляет ip операцией += с 2
2137     Записывает в match значение op - offset
2138     Вызывает assert(match <= op)
2141     Если ( (length != ML_MASK) && (offset >= 8) && (dict==withPrefix64k || match >= lowPrefix) )
2145       Вызывает LZ4_memcpy(op + 0, match + 0, 8)
2146       Вызывает LZ4_memcpy(op + 8, match + 8, 8)
2147       Вызывает LZ4_memcpy(op +16, match +16, 2)
2148       Обновляет op операцией += с length + MINMATCH
2150       Переходит к следующей итерации — continue;
2155     Переходит к метке — goto _copy_match;
2159   Если (length == RUN_MASK)
2160     Объявляет — size_t const addl = read_variable_length(&ip, iend-RUN_MASK, 1);
2161     Если (addl == rvl_error)
2161       Переходит к метке — goto _output_error;
2162     Обновляет length операцией += с addl
2163     Если (unlikely((uptrval)(op)+length<(uptrval)(op)))
2163       Переходит к метке — goto _output_error;
2164     Если (unlikely((uptrval)(ip)+length<(uptrval)(ip)))
2164       Переходит к метке — goto _output_error;
2168   Записывает в cpy значение op+length
2169   Фрагмент с неоднозначным синтаксисом — #if LZ4_FAST_DEC_LOOP safe_literal_copy: #endif LZ4_STATIC_ASSERT(MFLIMIT >= WILDCOPYLENGTH); if ((cpy>oend-MFLIMIT) || (ip+length>iend-(2+1+LASTLITERALS))) { /* We've either hit the input parsing restriction or the output parsing restriction.
                 * In the normal scenario, decoding a full block, it must be the last sequence,
                 * otherwise it's an error (invalid input or dimensions). * In partialDecoding scenario, it's necessary to ensure there is no buffer overflow.
                 */
                if (partialDecoding) {
                    /* Since we are partial decoding we may be in this block because of the output parsing
                     * restriction, which is not valid since the output buffer is allowed to be undersized.
                     */
                    DEBUGLOG(7, "partialDecoding: copying literals, close to input or output end")
                    DEBUGLOG(7, "partialDecoding: literal length = %u", (unsigned)length);
                    DEBUGLOG(7, "partialDecoding: remaining space in dstBuffer : %i", (int)(oend - op));
                    DEBUGLOG(7, "partialDecoding: remaining space in srcBuffer : %i", (int)(iend - ip));
                    /* Finishing in the middle of a literals segment,
                     * due to lack of input.
                     */
                    if (ip+length > iend) {
                        length = (size_t)(iend-ip);
                        cpy = op + length;
                    }
                    /* Finishing in the middle of a literals segment,
                     * due to lack of output space.
                     */
                    if (cpy > oend) {
                        cpy = oend;
                        assert(op<=oend);
                        length = (size_t)(oend-op);
                    }
                } else {
                     /* We must be on the last sequence (or invalid) because of the parsing limitations
                      * so check that we exactly consume the input and don't overrun the output buffer. */ if ((ip+length != iend) || (cpy > oend)) { DEBUGLOG(6, "should have been last run of literals") DEBUGLOG(6, "ip(%p) + length(%i) = %p != iend (%p)", ip, (int)length, ip+length, iend); DEBUGLOG(6, "or cpy(%p) > oend(%p)", cpy, oend); goto _output_error; } } LZ4_memmove(op, ip, length); /* supports overlapping memory regions, for in-place decompression scenarios */ ip += length; op += length; /* Necessarily EOF when !partialDecoding. * When partialDecoding, it is EOF if we've either
                 * filled the output buffer or
                 * can't proceed with reading an offset for following match. */ if (!partialDecoding || (cpy == oend) || (ip >= (iend-2))) { break; } } else { LZ4_wildCopy8(op, ip, cpy); /* can overwrite up to 8 bytes beyond cpy */ ip += length; op = cpy; } /* get offset */ offset = LZ4_readLE16(ip); ip+=2; match = op - offset; /* get matchlength */ length = token & ML_MASK; _copy_match: if (length == ML_MASK) { size_t const addl = read_variable_length(&ip, iend - LASTLITERALS + 1, 0); if (addl == rvl_error) { goto _output_error; } length += addl; if (unlikely((uptrval)(op)+length<(uptrval)op)) goto _output_error; /* overflow detection */ } length += MINMATCH; #if LZ4_FAST_DEC_LOOP safe_match_copy: #endif if ((checkOffset) && (unlikely(match + dictSize < lowPrefix))) goto _output_error; /* Error : offset outside buffers */ /* match starting within external dictionary */ if ((dict==usingExtDict) && (match < lowPrefix)) { assert(dictEnd != NULL); if (unlikely(op+length > oend-LASTLITERALS)) { if (partialDecoding) length = MIN(length, (size_t)(oend-op)); else goto _output_error; /* doesn't respect parsing restriction */ } if (length <= (size_t)(lowPrefix-match)) { /* match fits entirely within external dictionary : just copy */ LZ4_memmove(op, dictEnd - (lowPrefix-match), length); op += length; } else { /* match stretches into both external dictionary and current block */ size_t const copySize = (size_t)(lowPrefix - match); size_t const restSize = length - copySize; LZ4_memcpy(op, dictEnd - copySize, copySize); op += copySize; if (restSize > (size_t)(op - lowPrefix)) { /* overlap copy */ BYTE* const endOfMatch = op + restSize; const BYTE* copyFrom = lowPrefix; while (op < endOfMatch) *op++ = *copyFrom++; } else { LZ4_memcpy(op, lowPrefix, restSize); op += restSize; } } continue; } assert(match >= lowPrefix); /* copy match within block */ cpy = op + length; /* partialDecoding : may end anywhere within the block */ assert(op<=oend); if (partialDecoding && (cpy > oend-MATCH_SAFEGUARD_DISTANCE)) { size_t const mlen = MIN(length, (size_t)(oend-op)); const BYTE* const matchEnd = match + mlen; BYTE* const copyEnd = op + mlen; if (matchEnd > op) { /* overlap copy */ while (op < copyEnd) { *op++ = *match++; } } else { LZ4_memcpy(op, match, mlen); } op = copyEnd; if (op == oend) { break; } continue; } if (unlikely(offset<8)) { LZ4_write32(op, 0); /* silence msan warning when offset==0 */ op[0] = match[0]; op[1] = match[1]; op[2] = match[2]; op[3] = match[3]; match += inc32table[offset]; LZ4_memcpy(op+4, match, 4); match -= dec64table[offset]; } else { LZ4_memcpy(op, match, 8); match += 8; } op += 8; if (unlikely(cpy > oend-MATCH_SAFEGUARD_DISTANCE)) { BYTE* const oCopyLimit = oend - (WILDCOPYLENGTH-1); if (cpy > oend-LASTLITERALS) { goto _output_error; } /* Error : last LASTLITERALS bytes must be literals (uncompressed) */ if (op < oCopyLimit) { LZ4_wildCopy8(op, match, oCopyLimit); match += oCopyLimit - op; op = oCopyLimit; } while (op < cpy) { *op++ = *match++; } } else { LZ4_memcpy(op, match, 8); if (length > 16) { LZ4_wildCopy8(op+8, match+8, cpy); } } op = cpy; /* wildcopy correction */ } /* end of decoding */ DEBUGLOG(5, "decoded %i bytes", (int) (((char*)op)-dst)); return (int) (((char*)op)-dst); /* Nb of output bytes decoded */ /* Overflow error detected */ _output_error: return (int) (-(((const char*)ip)-src))-1;
```

<a id="sym-1189028"></a>

## LZ4_decompress_safe

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2343 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe(const char * source,char * dest,int compressedSize,int maxDecompressedSize)
```

AST · строки 2343–2348

```
2345 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxDecompressedSize, decode_full_block, noDict, (BYTE*)dest, NULL, 0)
```

<a id="sym-1189029"></a>

## LZ4_decompress_safe_partial

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2351 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe_partial(const char * src,char * dst,int compressedSize,int targetOutputSize,int dstCapacity)
```

AST · строки 2351–2357

```
2353 Записывает в dstCapacity значение MIN(targetOutputSize, dstCapacity)
2354 Возвращает LZ4_decompress_generic(src, dst, compressedSize, dstCapacity, partial_decode, noDict, (BYTE*)dst, NULL, 0)
```

<a id="sym-1189030"></a>

## LZ4_decompress_fast

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2360 · function

```
LZ4_FORCE_O2 int LZ4_decompress_fast(const char * source,char * dest,int originalSize)
```

AST · строки 2360–2366

```
2362 Вызывает DEBUGLOG(5, "LZ4_decompress_fast")
2363 Возвращает LZ4_decompress_unsafe_generic( (const BYTE*)source, (BYTE*)dest, originalSize, 0, NULL, 0)
```

<a id="sym-1189031"></a>

## LZ4_decompress_safe_withPrefix64k

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2371 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe_withPrefix64k(const char * source,char * dest,int compressedSize,int maxOutputSize)
```

AST с фрагментами · строки 2371–2376

```
2373 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxOutputSize, decode_full_block, withPrefix64k, (BYTE*)dest - 64 KB, NULL, 0)
```

<a id="sym-1189032"></a>

## LZ4_decompress_safe_partial_withPrefix64k

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2379 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe_partial_withPrefix64k(const char * source,char * dest,int compressedSize,int targetOutputSize,int dstCapacity)
```

AST с фрагментами · строки 2379–2385

```
2381 Записывает в dstCapacity значение MIN(targetOutputSize, dstCapacity)
2382 Возвращает LZ4_decompress_generic(source, dest, compressedSize, dstCapacity, partial_decode, withPrefix64k, (BYTE*)dest - 64 KB, NULL, 0)
```

<a id="sym-1189033"></a>

## LZ4_decompress_fast_withPrefix64k

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2388 · function

```
int LZ4_decompress_fast_withPrefix64k(const char * source,char * dest,int originalSize)
```

AST с фрагментами · строки 2388–2393

```
2390 Возвращает LZ4_decompress_unsafe_generic( (const BYTE*)source, (BYTE*)dest, originalSize, 64 KB, NULL, 0)
```

<a id="sym-1189034"></a>

## LZ4_decompress_safe_withSmallPrefix

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2396 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe_withSmallPrefix(const char * source,char * dest,int compressedSize,int maxOutputSize,size_t prefixSize)
```

AST · строки 2396–2402

```
2399 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxOutputSize, decode_full_block, noDict, (BYTE*)dest-prefixSize, NULL, 0)
```

<a id="sym-1189035"></a>

## LZ4_decompress_safe_partial_withSmallPrefix

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2405 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe_partial_withSmallPrefix(const char * source,char * dest,int compressedSize,int targetOutputSize,int dstCapacity,size_t prefixSize)
```

AST · строки 2405–2412

```
2408 Записывает в dstCapacity значение MIN(targetOutputSize, dstCapacity)
2409 Возвращает LZ4_decompress_generic(source, dest, compressedSize, dstCapacity, partial_decode, noDict, (BYTE*)dest-prefixSize, NULL, 0)
```

<a id="sym-1189036"></a>

## LZ4_decompress_safe_forceExtDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2415 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe_forceExtDict(const char * source,char * dest,int compressedSize,int maxOutputSize,const void * dictStart,size_t dictSize)
```

AST · строки 2415–2422

```
2419 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxOutputSize, decode_full_block, usingExtDict, (BYTE*)dest, (const BYTE*)dictStart, dictSize)
```

<a id="sym-1189037"></a>

## LZ4_decompress_safe_partial_forceExtDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2425 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe_partial_forceExtDict(const char * source,char * dest,int compressedSize,int targetOutputSize,int dstCapacity,const void * dictStart,size_t dictSize)
```

AST · строки 2425–2433

```
2429 Записывает в dstCapacity значение MIN(targetOutputSize, dstCapacity)
2430 Возвращает LZ4_decompress_generic(source, dest, compressedSize, dstCapacity, partial_decode, usingExtDict, (BYTE*)dest, (const BYTE*)dictStart, dictSize)
```

<a id="sym-1189038"></a>

## LZ4_decompress_fast_extDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2436 · function

```
LZ4_FORCE_O2 int LZ4_decompress_fast_extDict(const char * source,char * dest,int originalSize,const void * dictStart,size_t dictSize)
```

AST · строки 2436–2442

```
2439 Возвращает LZ4_decompress_unsafe_generic( (const BYTE*)source, (BYTE*)dest, originalSize, 0, (const BYTE*)dictStart, dictSize)
```

<a id="sym-1189039"></a>

## LZ4_decompress_safe_doubleDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2449 · function

```
LZ4_FORCE_INLINE int LZ4_decompress_safe_doubleDict(const char * source,char * dest,int compressedSize,int maxOutputSize,size_t prefixSize,const void * dictStart,size_t dictSize)
```

AST · строки 2449–2455

```
2452 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxOutputSize, decode_full_block, usingExtDict, (BYTE*)dest-prefixSize, (const BYTE*)dictStart, dictSize)
```

<a id="sym-1189040"></a>

## LZ4_createStreamDecode

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2460 · function

```
LZ4_streamDecode_t * LZ4_createStreamDecode(void)
```

AST · строки 2460–2464

```
2462 Вызывает LZ4_STATIC_ASSERT(sizeof(LZ4_streamDecode_t) >= sizeof(LZ4_streamDecode_t_internal))
2463 Возвращает (LZ4_streamDecode_t*) ALLOC_AND_ZERO(sizeof(LZ4_streamDecode_t))
```

<a id="sym-1189041"></a>

## LZ4_freeStreamDecode

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2466 · function

```
int LZ4_freeStreamDecode(LZ4_streamDecode_t * LZ4_stream)
```

AST · строки 2466–2471

```
2468 Если (LZ4_stream == NULL)
2468   Возвращает 0
2469 Вызывает FREEMEM(LZ4_stream)
2470 Возвращает 0
```

<a id="sym-1189042"></a>

## LZ4_setStreamDecode

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2480 · function

```
int LZ4_setStreamDecode(LZ4_streamDecode_t * LZ4_streamDecode,const char * dictionary,int dictSize)
```

AST · строки 2480–2493

```
2482 Объявляет — LZ4_streamDecode_t_internal* lz4sd = &LZ4_streamDecode->internal_donotuse;
2483 Записывает в lz4sd->prefixSize значение (size_t)dictSize
2484 Если (dictSize)
2485   Вызывает assert(dictionary != NULL)
2486   Записывает в lz4sd->prefixEnd значение (const BYTE*) dictionary + dictSize
2487 Иначе
2488   Записывает в lz4sd->prefixEnd значение (const BYTE*) dictionary
2490 Записывает в lz4sd->externalDict значение NULL
2491 Записывает в lz4sd->extDictSize значение 0
2492 Возвращает 1
```

<a id="sym-1189043"></a>

## LZ4_decoderRingBufferSize

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2506 · function

```
int LZ4_decoderRingBufferSize(int maxBlockSize)
```

AST · строки 2506–2512

```
2508 Если (maxBlockSize < 0)
2508   Возвращает 0
2509 Если (maxBlockSize > LZ4_MAX_INPUT_SIZE)
2509   Возвращает 0
2510 Если (maxBlockSize < 16)
2510   Записывает в maxBlockSize значение 16
2511 Возвращает LZ4_DECODER_RING_BUFFER_SIZE(maxBlockSize)
```

<a id="sym-1189044"></a>

## LZ4_decompress_safe_continue

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2522 · function

```
LZ4_FORCE_O2 int LZ4_decompress_safe_continue(LZ4_streamDecode_t * LZ4_streamDecode,const char * source,char * dest,int compressedSize,int maxOutputSize)
```

AST с фрагментами · строки 2522–2559

```
2524 Объявляет — LZ4_streamDecode_t_internal* lz4sd = &LZ4_streamDecode->internal_donotuse;
2525 Объявляет — int result;
2527 Если (lz4sd->prefixSize == 0)
2529   Вызывает assert(lz4sd->extDictSize == 0)
2530   Записывает в result значение LZ4_decompress_safe(source, dest, compressedSize, maxOutputSize)
2531   Если (result <= 0)
2531     Возвращает result
2532   Записывает в lz4sd->prefixSize значение (size_t)result
2533   Записывает в lz4sd->prefixEnd значение (BYTE*)dest + result
2534 Иначе
2534   Если (lz4sd->prefixEnd == (BYTE*)dest)
2536     Если (lz4sd->prefixSize >= 64 KB - 1)
2537       Записывает в result значение LZ4_decompress_safe_withPrefix64k(source, dest, compressedSize, maxOutputSize)
2538     Иначе
2538       Если (lz4sd->extDictSize == 0)
2539         Записывает в result значение LZ4_decompress_safe_withSmallPrefix(source, dest, compressedSize, maxOutputSize, lz4sd->prefixSize)
2541       Иначе
2542         Записывает в result значение LZ4_decompress_safe_doubleDict(source, dest, compressedSize, maxOutputSize, lz4sd->prefixSize, lz4sd->externalDict, lz4sd->extDictSize)
2544     Если (result <= 0)
2544       Возвращает result
2545     Обновляет lz4sd->prefixSize операцией += с (size_t)result
2546     Обновляет lz4sd->prefixEnd операцией += с result
2547   Иначе
2549     Записывает в lz4sd->extDictSize значение lz4sd->prefixSize
2550     Записывает в lz4sd->externalDict значение lz4sd->prefixEnd - lz4sd->extDictSize
2551     Записывает в result значение LZ4_decompress_safe_forceExtDict(source, dest, compressedSize, maxOutputSize, lz4sd->externalDict, lz4sd->extDictSize)
2553     Если (result <= 0)
2553       Возвращает result
2554     Записывает в lz4sd->prefixSize значение (size_t)result
2555     Записывает в lz4sd->prefixEnd значение (BYTE*)dest + result
2558 Возвращает result
```

<a id="sym-1189045"></a>

## LZ4_decompress_fast_continue

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2562 · function

```
LZ4_FORCE_O2 int LZ4_decompress_fast_continue(LZ4_streamDecode_t * LZ4_streamDecode,const char * source,char * dest,int originalSize)
```

AST · строки 2562–2600

```
2565 Объявляет — LZ4_streamDecode_t_internal* const lz4sd = (assert(LZ4_streamDecode!=NULL), &LZ4_streamDecode->internal_donotuse);
2567 Объявляет — int result;
2569 Вызывает DEBUGLOG(5, "LZ4_decompress_fast_continue (toDecodeSize=%i)", originalSize)
2570 Вызывает assert(originalSize >= 0)
2572 Если (lz4sd->prefixSize == 0)
2573   Вызывает DEBUGLOG(5, "first invocation : no prefix nor extDict")
2574   Вызывает assert(lz4sd->extDictSize == 0)
2575   Записывает в result значение LZ4_decompress_fast(source, dest, originalSize)
2576   Если (result <= 0)
2576     Возвращает result
2577   Записывает в lz4sd->prefixSize значение (size_t)originalSize
2578   Записывает в lz4sd->prefixEnd значение (BYTE*)dest + originalSize
2579 Иначе
2579   Если (lz4sd->prefixEnd == (BYTE*)dest)
2580     Вызывает DEBUGLOG(5, "continue using existing prefix")
2581     Записывает в result значение LZ4_decompress_unsafe_generic( (const BYTE*)source, (BYTE*)dest, originalSize, lz4sd->prefixSize, lz4sd->externalDict, lz4sd->extDictSize)
2585     Если (result <= 0)
2585       Возвращает result
2586     Обновляет lz4sd->prefixSize операцией += с (size_t)originalSize
2587     Обновляет lz4sd->prefixEnd операцией += с originalSize
2588   Иначе
2589     Вызывает DEBUGLOG(5, "prefix becomes extDict")
2590     Записывает в lz4sd->extDictSize значение lz4sd->prefixSize
2591     Записывает в lz4sd->externalDict значение lz4sd->prefixEnd - lz4sd->extDictSize
2592     Записывает в result значение LZ4_decompress_fast_extDict(source, dest, originalSize, lz4sd->externalDict, lz4sd->extDictSize)
2594     Если (result <= 0)
2594       Возвращает result
2595     Записывает в lz4sd->prefixSize значение (size_t)originalSize
2596     Записывает в lz4sd->prefixEnd значение (BYTE*)dest + originalSize
2599 Возвращает result
```

<a id="sym-1189046"></a>

## LZ4_decompress_safe_usingDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2610 · function

```
int LZ4_decompress_safe_usingDict(const char * source,char * dest,int compressedSize,int maxOutputSize,const char * dictStart,int dictSize)
```

AST с фрагментами · строки 2610–2623

```
2612 Если (dictSize==0)
2613   Возвращает LZ4_decompress_safe(source, dest, compressedSize, maxOutputSize)
2614 Если (dictStart+dictSize == dest)
2615   Если (dictSize >= 64 KB - 1)
2616     Возвращает LZ4_decompress_safe_withPrefix64k(source, dest, compressedSize, maxOutputSize)
2618   Вызывает assert(dictSize >= 0)
2619   Возвращает LZ4_decompress_safe_withSmallPrefix(source, dest, compressedSize, maxOutputSize, (size_t)dictSize)
2621 Вызывает assert(dictSize >= 0)
2622 Возвращает LZ4_decompress_safe_forceExtDict(source, dest, compressedSize, maxOutputSize, dictStart, (size_t)dictSize)
```

<a id="sym-1189047"></a>

## LZ4_decompress_safe_partial_usingDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2625 · function

```
int LZ4_decompress_safe_partial_usingDict(const char * source,char * dest,int compressedSize,int targetOutputSize,int dstCapacity,const char * dictStart,int dictSize)
```

AST с фрагментами · строки 2625–2638

```
2627 Если (dictSize==0)
2628   Возвращает LZ4_decompress_safe_partial(source, dest, compressedSize, targetOutputSize, dstCapacity)
2629 Если (dictStart+dictSize == dest)
2630   Если (dictSize >= 64 KB - 1)
2631     Возвращает LZ4_decompress_safe_partial_withPrefix64k(source, dest, compressedSize, targetOutputSize, dstCapacity)
2633   Вызывает assert(dictSize >= 0)
2634   Возвращает LZ4_decompress_safe_partial_withSmallPrefix(source, dest, compressedSize, targetOutputSize, dstCapacity, (size_t)dictSize)
2636 Вызывает assert(dictSize >= 0)
2637 Возвращает LZ4_decompress_safe_partial_forceExtDict(source, dest, compressedSize, targetOutputSize, dstCapacity, dictStart, (size_t)dictSize)
```

<a id="sym-1189048"></a>

## LZ4_decompress_fast_usingDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2640 · function

```
int LZ4_decompress_fast_usingDict(const char * source,char * dest,int originalSize,const char * dictStart,int dictSize)
```

AST · строки 2640–2648

```
2642 Если (dictSize==0 || dictStart+dictSize == dest)
2643   Возвращает LZ4_decompress_unsafe_generic( (const BYTE*)source, (BYTE*)dest, originalSize, (size_t)dictSize, NULL, 0)
2646 Вызывает assert(dictSize >= 0)
2647 Возвращает LZ4_decompress_fast_extDict(source, dest, originalSize, dictStart, (size_t)dictSize)
```

<a id="sym-1189049"></a>

## LZ4_compress_limitedOutput

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2655 · function

```
int LZ4_compress_limitedOutput(const char * source,char * dest,int inputSize,int maxOutputSize)
```

Возвращает результат LZ4_compress_default с аргументами source, dest, inputSize, maxOutputSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2655–2658

```
2657 Возвращает LZ4_compress_default(source, dest, inputSize, maxOutputSize)
```

<a id="sym-1189050"></a>

## LZ4_compress

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2659 · function

```
int LZ4_compress(const char * src,char * dest,int srcSize)
```

AST · строки 2659–2662

```
2661 Возвращает LZ4_compress_default(src, dest, srcSize, LZ4_compressBound(srcSize))
```

<a id="sym-1189051"></a>

## LZ4_compress_limitedOutput_withState

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2663 · function

```
int LZ4_compress_limitedOutput_withState(void * state,const char * src,char * dst,int srcSize,int dstSize)
```

Возвращает результат LZ4_compress_fast_extState с аргументами state, src, dst, srcSize, dstSize, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2663–2666

```
2665 Возвращает LZ4_compress_fast_extState(state, src, dst, srcSize, dstSize, 1)
```

<a id="sym-1189052"></a>

## LZ4_compress_withState

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2667 · function

```
int LZ4_compress_withState(void * state,const char * src,char * dst,int srcSize)
```

AST · строки 2667–2670

```
2669 Возвращает LZ4_compress_fast_extState(state, src, dst, srcSize, LZ4_compressBound(srcSize), 1)
```

<a id="sym-1189053"></a>

## LZ4_compress_limitedOutput_continue

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2671 · function

```
int LZ4_compress_limitedOutput_continue(LZ4_stream_t * LZ4_stream,const char * src,char * dst,int srcSize,int dstCapacity)
```

Возвращает результат LZ4_compress_fast_continue с аргументами LZ4_stream, src, dst, srcSize, dstCapacity, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2671–2674

```
2673 Возвращает LZ4_compress_fast_continue(LZ4_stream, src, dst, srcSize, dstCapacity, 1)
```

<a id="sym-1189054"></a>

## LZ4_compress_continue

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2675 · function

```
int LZ4_compress_continue(LZ4_stream_t * LZ4_stream,const char * source,char * dest,int inputSize)
```

AST · строки 2675–2678

```
2677 Возвращает LZ4_compress_fast_continue(LZ4_stream, source, dest, inputSize, LZ4_compressBound(inputSize), 1)
```

<a id="sym-1189055"></a>

## LZ4_uncompress

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2686 · function

```
int LZ4_uncompress(const char * source,char * dest,int outputSize)
```

Возвращает результат LZ4_decompress_fast с аргументами source, dest, outputSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2686–2689

```
2688 Возвращает LZ4_decompress_fast(source, dest, outputSize)
```

<a id="sym-1189056"></a>

## LZ4_uncompress_unknownOutputSize

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2690 · function

```
int LZ4_uncompress_unknownOutputSize(const char * source,char * dest,int isize,int maxOutputSize)
```

Возвращает результат LZ4_decompress_safe с аргументами source, dest, isize, maxOutputSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2690–2693

```
2692 Возвращает LZ4_decompress_safe(source, dest, isize, maxOutputSize)
```

<a id="sym-1189057"></a>

## LZ4_sizeofStreamState

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2697 · function

```
int LZ4_sizeofStreamState(void)
```

Возвращает результат sizeof с аргументами LZ4_stream_t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2697–2697

```
2697 Возвращает sizeof(LZ4_stream_t)
```

<a id="sym-1189058"></a>

## LZ4_resetStreamState

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2699 · function

```
int LZ4_resetStreamState(void * state,char * inputBuffer)
```

AST · строки 2699–2704

```
2701 Операция — (void)inputBuffer
2702 Вызывает LZ4_resetStream((LZ4_stream_t*)state)
2703 Возвращает 0
```

<a id="sym-1189059"></a>

## LZ4_create

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2707 · function

```
void * LZ4_create(char * inputBuffer)
```

AST · строки 2707–2711

```
2709 Операция — (void)inputBuffer
2710 Возвращает LZ4_createStream()
```

<a id="sym-1189060"></a>

## LZ4_slideInputBuffer

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 2714 · function

```
char * LZ4_slideInputBuffer(void * state)
```

AST · строки 2714–2718

```
2717 Возвращает (char *)(uptrval)((LZ4_stream_t*)state)->internal_donotuse.dictionary
```

<a id="sym-1189061"></a>

## lz4Min

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 81 · function

```
T lz4Min(T a,T b)
```

AST · строки 81–84

```
83 Возвращает (a < b) ? a : b
```

<a id="sym-1189062"></a>

## lz4Max

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 87 · function

```
T lz4Max(T a,T b)
```

AST · строки 87–90

```
89 Возвращает (a > b) ? a : b
```

<a id="sym-1189063"></a>

## LZ4HC_hashPtr

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 98 · function

```
U32 LZ4HC_hashPtr(const void * ptr)
```

AST · строки 98–98

```
98 Возвращает HASH_FUNCTION(LZ4_read32(ptr))
```

<a id="sym-1189064"></a>

## LZ4HC_clearTables

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 104 · function

```
void LZ4HC_clearTables(LZ4HC_CCtx_internal * hc4)
```

AST · строки 104–108

```
106 Вызывает MEM_INIT(hc4->hashTable, 0, sizeof(hc4->hashTable))
107 Вызывает MEM_INIT(hc4->chainTable, 0xFF, sizeof(hc4->chainTable))
```

<a id="sym-1189065"></a>

## LZ4HC_init_internal

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 110 · function

```
void LZ4HC_init_internal(LZ4HC_CCtx_internal * hc4,const BYTE * start)
```

AST с фрагментами · строки 110–126

```
112 Объявляет — size_t const bufferSize = (size_t)(hc4->end - hc4->prefixStart);
113 Объявляет — size_t newStartingOffset = bufferSize + hc4->dictLimit;
114 Вызывает assert(newStartingOffset >= bufferSize)
115 Если (newStartingOffset > 1 GB)
116   Вызывает LZ4HC_clearTables(hc4)
117   Записывает в newStartingOffset значение 0
119 Обновляет newStartingOffset операцией += с 64
120 Записывает в hc4->nextToUpdate значение (U32)newStartingOffset
121 Записывает в hc4->prefixStart значение start
122 Записывает в hc4->end значение start
123 Записывает в hc4->dictStart значение start
124 Записывает в hc4->dictLimit значение (U32)newStartingOffset
125 Записывает в hc4->lowLimit значение (U32)newStartingOffset
```

<a id="sym-1189066"></a>

## LZ4HC_Insert

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 130 · function

```
LZ4_FORCE_INLINE void LZ4HC_Insert(LZ4HC_CCtx_internal * hc4,const BYTE * ip)
```

AST · строки 130–151

```
132 Объявляет — U16* const chainTable = hc4->chainTable;
133 Объявляет — U32* const hashTable = hc4->hashTable;
134 Объявляет — const BYTE* const prefixPtr = hc4->prefixStart;
135 Объявляет — U32 const prefixIdx = hc4->dictLimit;
136 Объявляет — U32 const target = (U32)(ip - prefixPtr) + prefixIdx;
137 Объявляет — U32 idx = hc4->nextToUpdate;
138 Вызывает assert(ip >= prefixPtr)
139 Вызывает assert(target >= prefixIdx)
141 Цикл с условием — while (idx < target)
142   Объявляет — U32 const h = LZ4HC_hashPtr(prefixPtr+idx-prefixIdx);
143   Объявляет — size_t delta = idx - hashTable[h];
144   Если (delta>LZ4_DISTANCE_MAX)
144     Записывает в delta значение LZ4_DISTANCE_MAX
145   Записывает в DELTANEXTU16(chainTable, idx) значение (U16)delta
146   Записывает в hashTable[h] значение idx
147   Операция — idx++
150 Записывает в hc4->nextToUpdate значение target
```

<a id="sym-1189067"></a>

## LZ4HC_countBack

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 156 · function

```
LZ4_FORCE_INLINE int LZ4HC_countBack(const BYTE * const ip,const BYTE * const match,const BYTE * const iMin,const BYTE * const mMin)
```

AST · строки 156–168

```
159 Объявляет — int back = 0;
160 Объявляет — int const min = (int)lz4Max(iMin - ip, mMin - match);
161 Вызывает assert(min <= 0)
162 Вызывает assert(ip >= iMin)
162 Вызывает assert((size_t)(ip-iMin) < (1U<<31))
163 Вызывает assert(match >= mMin)
163 Вызывает assert((size_t)(match - mMin) < (1U<<31))
164 Цикл с условием — while ( (back > min) && (ip[back-1] == match[back-1]) )
166   Операция — back--
167 Возвращает back
```

<a id="sym-1189068"></a>

## LZ4HC_rotatePattern

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 177 · function

```
U32 LZ4HC_rotatePattern(size_t const rotate,U32 const pattern)
```

AST · строки 177–182

```
179 Объявляет — size_t const bitsToRotate = (rotate & (sizeof(pattern) - 1)) << 3;
180 Если (bitsToRotate == 0)
180   Возвращает pattern
181 Возвращает LZ4HC_rotl32(pattern, (int)bitsToRotate)
```

<a id="sym-1189069"></a>

## LZ4HC_countPattern

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 187 · function

```
unsigned LZ4HC_countPattern(const BYTE * ip,const BYTE * const iEnd,U32 const pattern32)
```

AST · строки 187–214

```
189 Объявляет — const BYTE* const iStart = ip;
190 Объявляет — reg_t const pattern = (sizeof(pattern)==8) ? (reg_t)pattern32 + (((reg_t)pattern32) << (sizeof(pattern)*4)) : pattern32;
193 Цикл с условием — while (likely(ip < iEnd-(sizeof(pattern)-1)))
194   Объявляет — reg_t const diff = LZ4_read_ARCH(ip) ^ pattern;
195   Если (!diff)
195     Обновляет ip операцией += с sizeof(pattern)
195     Переходит к следующей итерации — continue;
196   Обновляет ip операцией += с LZ4_NbCommonBytes(diff)
197   Возвращает (unsigned)(ip - iStart)
200 Если (LZ4_isLittleEndian())
201   Объявляет — reg_t patternByte = pattern;
202   Цикл с условием — while ((ip<iEnd) && (*ip == (BYTE)patternByte))
203     Операция — ip++
203     Обновляет patternByte операцией >>= с 8
205 Иначе
206   Объявляет — U32 bitOffset = (sizeof(pattern)*8) - 8;
207   Цикл с условием — while (ip < iEnd)
208     Объявляет — BYTE const byte = (BYTE)(pattern >> bitOffset);
209     Если (*ip != byte)
209       Выходит из ближайшего цикла или switch — break;
210     Операция — ip ++
210     Обновляет bitOffset операцией -= с 8
213 Возвращает (unsigned)(ip - iStart)
```

<a id="sym-1189070"></a>

## LZ4HC_reverseCountPattern

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 220 · function

```
unsigned LZ4HC_reverseCountPattern(const BYTE * ip,const BYTE * const iLow,U32 pattern)
```

AST · строки 220–234

```
222 Объявляет — const BYTE* const iStart = ip;
224 Цикл с условием — while (likely(ip >= iLow+4))
225   Если (LZ4_read32(ip-4) != pattern)
225     Выходит из ближайшего цикла или switch — break;
226   Обновляет ip операцией -= с 4
228 Объявляет — const BYTE* bytePtr = (const BYTE*)(&pattern) + 3;
229 Цикл с условием — while (likely(ip>iLow))
230   Если (ip[-1] != *bytePtr)
230     Выходит из ближайшего цикла или switch — break;
231   Операция — ip--
231   Операция — bytePtr--
233 Возвращает (unsigned)(iStart - ip)
```

<a id="sym-1189071"></a>

## LZ4HC_protectDictEnd

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 241 · function

```
int LZ4HC_protectDictEnd(U32 const dictLimit,U32 const matchIndex)
```

AST · строки 241–244

```
243 Возвращает ((U32)((dictLimit - 1) - matchIndex) >= 3)
```

<a id="sym-1189072"></a>

## LZ4HC_InsertAndGetWiderMatch

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 250 · function

```
LZ4_FORCE_INLINE int LZ4HC_InsertAndGetWiderMatch(LZ4HC_CCtx_internal * const hc4,const BYTE * const ip,const BYTE * const iLowLimit,const BYTE * const iHighLimit,int longest,const BYTE ** matchpos,const BYTE ** startpos,const int maxNbAttempts,const int patternAnalysis,const int chainSwap,const dictCtx_directive dict,const HCfavor_e favorDecSpeed)
```

AST с фрагментами · строки 250–457

```
262 Объявляет — U16* const chainTable = hc4->chainTable;
263 Объявляет — U32* const HashTable = hc4->hashTable;
264 Объявляет — const LZ4HC_CCtx_internal * const dictCtx = hc4->dictCtx;
265 Объявляет — const BYTE* const prefixPtr = hc4->prefixStart;
266 Объявляет — const U32 prefixIdx = hc4->dictLimit;
267 Объявляет — const U32 ipIndex = (U32)(ip - prefixPtr) + prefixIdx;
268 Объявляет — const int withinStartDistance = (hc4->lowLimit + (LZ4_DISTANCE_MAX + 1) > ipIndex);
269 Объявляет — const U32 lowestMatchIndex = (withinStartDistance) ? hc4->lowLimit : ipIndex - LZ4_DISTANCE_MAX;
270 Объявляет — const BYTE* const dictStart = hc4->dictStart;
271 Объявляет — const U32 dictIdx = hc4->lowLimit;
272 Объявляет — const BYTE* const dictEnd = dictStart + prefixIdx - dictIdx;
273 Объявляет — int const lookBackLength = (int)(ip-iLowLimit);
274 Объявляет — int nbAttempts = maxNbAttempts;
275 Объявляет — U32 matchChainPos = 0;
276 Объявляет — U32 const pattern = LZ4_read32(ip);
277 Объявляет — U32 matchIndex;
278 Объявляет — repeat_state_e repeat = rep_untested;
279 Объявляет — size_t srcPatternLength = 0;
281 Вызывает DEBUGLOG(7, "LZ4HC_InsertAndGetWiderMatch")
283 Вызывает LZ4HC_Insert(hc4, ip)
284 Записывает в matchIndex значение HashTable[LZ4HC_hashPtr(ip)]
285 Вызывает DEBUGLOG(7, "First match at index %u / %u (lowestMatchIndex)", matchIndex, lowestMatchIndex)
288 Цикл с условием — while ((matchIndex>=lowestMatchIndex) && (nbAttempts>0))
289   Объявляет — int matchLength=0;
290   Операция — nbAttempts--
291   Вызывает assert(matchIndex < ipIndex)
292   Если (favorDecSpeed && (ipIndex - matchIndex < 8))
294   Иначе
294     Если (matchIndex >= prefixIdx)
295       Объявляет — const BYTE* const matchPtr = prefixPtr + matchIndex - prefixIdx;
296       Вызывает assert(matchPtr < ip)
297       Вызывает assert(longest >= 1)
298       Если (LZ4_read16(iLowLimit + longest - 1) == LZ4_read16(matchPtr - lookBackLength + longest - 1))
299         Если (LZ4_read32(matchPtr) == pattern)
300           Объявляет — int const back = lookBackLength ? LZ4HC_countBack(ip, matchPtr, iLowLimit, prefixPtr) : 0;
301           Записывает в matchLength значение MINMATCH + (int)LZ4_count(ip+MINMATCH, matchPtr+MINMATCH, iHighLimit)
302           Обновляет matchLength операцией -= с back
303           Если (matchLength > longest)
304             Записывает в longest значение matchLength
305             Записывает в *matchpos значение matchPtr + back
306             Записывает в *startpos значение ip + back
308     Иначе
309       Объявляет — const BYTE* const matchPtr = dictStart + (matchIndex - dictIdx);
310       Вызывает assert(matchIndex >= dictIdx)
311       Если ( likely(matchIndex <= prefixIdx - 4) && (LZ4_read32(matchPtr) == pattern) )
313         Объявляет — int back = 0;
314         Объявляет — const BYTE* vLimit = ip + (prefixIdx - matchIndex);
315         Если (vLimit > iHighLimit)
315           Записывает в vLimit значение iHighLimit
316         Записывает в matchLength значение (int)LZ4_count(ip+MINMATCH, matchPtr+MINMATCH, vLimit) + MINMATCH
317         Если ((ip+matchLength == vLimit) && (vLimit < iHighLimit))
318           Обновляет matchLength операцией += с LZ4_count(ip+matchLength, prefixPtr, iHighLimit)
319         Записывает в back значение lookBackLength ? LZ4HC_countBack(ip, matchPtr, iLowLimit, dictStart) : 0
320         Обновляет matchLength операцией -= с back
321         Если (matchLength > longest)
322           Записывает в longest значение matchLength
323           Записывает в *matchpos значение prefixPtr - prefixIdx + matchIndex + back
324           Записывает в *startpos значение ip + back
327   Если (chainSwap && matchLength==longest)
328     Вызывает assert(lookBackLength==0)
329     Если (matchIndex + (U32)longest <= ipIndex)
330       Объявляет — int const kTrigger = 4;
331       Объявляет — U32 distanceToNextMatch = 1;
332       Объявляет — int const end = longest - MINMATCH + 1;
333       Объявляет — int step = 1;
334       Объявляет — int accel = 1 << kTrigger;
335       Объявляет — int pos;
336       Цикл — for (pos = 0; pos < end; pos += step)
337         Объявляет — U32 const candidateDist = DELTANEXTU16(chainTable, matchIndex + (U32)pos);
338         Записывает в step значение (accel++ >> kTrigger)
339         Если (candidateDist > distanceToNextMatch)
340           Записывает в distanceToNextMatch значение candidateDist
341           Записывает в matchChainPos значение (U32)pos
342           Записывает в accel значение 1 << kTrigger
344       Если (distanceToNextMatch > 1)
345         Если (distanceToNextMatch > matchIndex)
345           Выходит из ближайшего цикла или switch — break;
346         Обновляет matchIndex операцией -= с distanceToNextMatch
347         Переходит к следующей итерации — continue;
350   Объявляет — U32 const distNextMatch = DELTANEXTU16(chainTable, matchIndex);
351   Если (patternAnalysis && distNextMatch==1 && matchChainPos==0)
352     Объявляет — U32 const matchCandidateIdx = matchIndex-1;
354     Если (repeat == rep_untested)
355       Если ( ((pattern & 0xFFFF) == (pattern >> 16)) & ((pattern & 0xFF) == (pattern >> 24)) )
357         Записывает в repeat значение rep_confirmed
358         Записывает в srcPatternLength значение LZ4HC_countPattern(ip+sizeof(pattern), iHighLimit, pattern) + sizeof(pattern)
359       Иначе
360         Записывает в repeat значение rep_not
362     Если ( (repeat == rep_confirmed) && (matchCandidateIdx >= lowestMatchIndex) && LZ4HC_protectDictEnd(prefixIdx, matchCandidateIdx) )
364       Объявляет — const int extDict = matchCandidateIdx < prefixIdx;
365       Объявляет — const BYTE* const matchPtr = (extDict ? dictStart - dictIdx : prefixPtr - prefixIdx) + matchCandidateIdx;
366       Если (LZ4_read32(matchPtr) == pattern)
367         Объявляет — const BYTE* const iLimit = extDict ? dictEnd : iHighLimit;
368         Объявляет — size_t forwardPatternLength = LZ4HC_countPattern(matchPtr+sizeof(pattern), iLimit, pattern) + sizeof(pattern);
369         Если (extDict && matchPtr + forwardPatternLength == iLimit)
370           Объявляет — U32 const rotatedPattern = LZ4HC_rotatePattern(forwardPatternLength, pattern);
371           Обновляет forwardPatternLength операцией += с LZ4HC_countPattern(prefixPtr, iHighLimit, rotatedPattern)
373         Объявляет — const BYTE* const lowestMatchPtr = extDict ? dictStart : prefixPtr;
374         Объявляет — size_t backLength = LZ4HC_reverseCountPattern(matchPtr, lowestMatchPtr, pattern);
375         Объявляет — size_t currentSegmentLength;
376         Если (!extDict && matchPtr - backLength == prefixPtr && dictIdx < prefixIdx)
379           Объявляет — U32 const rotatedPattern = LZ4HC_rotatePattern((U32)(-(int)backLength), pattern);
380           Обновляет backLength операцией += с LZ4HC_reverseCountPattern(dictEnd, dictStart, rotatedPattern)
383         Записывает в backLength значение matchCandidateIdx - lz4Max(matchCandidateIdx - (U32)backLength, lowestMatchIndex)
384         Вызывает assert(matchCandidateIdx - backLength >= lowestMatchIndex)
385         Записывает в currentSegmentLength значение backLength + forwardPatternLength
387         Если ( (currentSegmentLength >= srcPatternLength) /* current pattern segment large enough to contain full srcPatternLength */ && (forwardPatternLength <= srcPatternLength) )
389           Объявляет — U32 const newMatchIndex = matchCandidateIdx + (U32)forwardPatternLength - (U32)srcPatternLength;
390           Если (LZ4HC_protectDictEnd(prefixIdx, newMatchIndex))
391             Записывает в matchIndex значение newMatchIndex
392           Иначе
394             Вызывает assert(newMatchIndex >= prefixIdx - 3 && newMatchIndex < prefixIdx && !extDict)
395             Записывает в matchIndex значение prefixIdx
397         Иначе
398           Объявляет — U32 const newMatchIndex = matchCandidateIdx - (U32)backLength;
399           Если (!LZ4HC_protectDictEnd(prefixIdx, newMatchIndex))
400             Вызывает assert(newMatchIndex >= prefixIdx - 3 && newMatchIndex < prefixIdx && !extDict)
401             Записывает в matchIndex значение prefixIdx
402           Иначе
403             Записывает в matchIndex значение newMatchIndex
404             Если (lookBackLength==0)
405               Объявляет — size_t const maxML = lz4Min(currentSegmentLength, srcPatternLength);
406               Если ((size_t)longest < maxML)
407                 Вызывает assert(prefixPtr - prefixIdx + matchIndex != ip)
408                 Если ((size_t)(ip - prefixPtr) + prefixIdx - matchIndex > LZ4_DISTANCE_MAX)
408                   Выходит из ближайшего цикла или switch — break;
409                 Вызывает assert(maxML < 2 GB)
410                 Записывает в longest значение (int)maxML
411                 Записывает в *matchpos значение prefixPtr - prefixIdx + matchIndex
412                 Записывает в *startpos значение ip
414               Объявляет — U32 const distToNextPattern = DELTANEXTU16(chainTable, matchIndex);
415               Если (distToNextPattern > matchIndex)
415                 Выходит из ближайшего цикла или switch — break;
416               Обновляет matchIndex операцией -= с distToNextPattern
418         Переходит к следующей итерации — continue;
423   Обновляет matchIndex операцией -= с DELTANEXTU16(chainTable, matchIndex + matchChainPos)
427 Если ( dict == usingDictCtxHc && nbAttempts > 0 && ipIndex - lowestMatchIndex < LZ4_DISTANCE_MAX)
430   Объявляет — size_t const dictEndOffset = (size_t)(dictCtx->end - dictCtx->prefixStart) + dictCtx->dictLimit;
431   Объявляет — U32 dictMatchIndex = dictCtx->hashTable[LZ4HC_hashPtr(ip)];
432   Вызывает assert(dictEndOffset <= 1 GB)
433   Записывает в matchIndex значение dictMatchIndex + lowestMatchIndex - (U32)dictEndOffset
434   Цикл с условием — while (ipIndex - matchIndex <= LZ4_DISTANCE_MAX && nbAttempts--)
435     Объявляет — const BYTE* const matchPtr = dictCtx->prefixStart - dictCtx->dictLimit + dictMatchIndex;
437     Если (LZ4_read32(matchPtr) == pattern)
438       Объявляет — int mlt;
439       Объявляет — int back = 0;
440       Объявляет — const BYTE* vLimit = ip + (dictEndOffset - dictMatchIndex);
441       Если (vLimit > iHighLimit)
441         Записывает в vLimit значение iHighLimit
442       Записывает в mlt значение (int)LZ4_count(ip+MINMATCH, matchPtr+MINMATCH, vLimit) + MINMATCH
443       Записывает в back значение lookBackLength ? LZ4HC_countBack(ip, matchPtr, iLowLimit, dictCtx->prefixStart) : 0
444       Обновляет mlt операцией -= с back
445       Если (mlt > longest)
446         Записывает в longest значение mlt
447         Записывает в *matchpos значение prefixPtr - prefixIdx + matchIndex + back
448         Записывает в *startpos значение ip + back
451     Объявляет — U32 const nextOffset = DELTANEXTU16(dictCtx->chainTable, dictMatchIndex);
452     Обновляет dictMatchIndex операцией -= с nextOffset
453     Обновляет matchIndex операцией -= с nextOffset
456 Возвращает longest
```

<a id="sym-1189073"></a>

## LZ4HC_InsertAndFindBestMatch

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 460 · function

```
LZ4_FORCE_INLINE int LZ4HC_InsertAndFindBestMatch(LZ4HC_CCtx_internal * const hc4,const BYTE * const ip,const BYTE * const iLimit,const BYTE ** matchpos,const int maxNbAttempts,const int patternAnalysis,const dictCtx_directive dict)
```

AST · строки 460–472

```
467 Объявляет — const BYTE* uselessPtr = ip;
471 Возвращает LZ4HC_InsertAndGetWiderMatch(hc4, ip, ip, iLimit, MINMATCH-1, matchpos, &uselessPtr, maxNbAttempts, patternAnalysis, 0 /*chainSwap*/, dict, favorCompressionRatio)
```

<a id="sym-1189074"></a>

## LZ4HC_encodeSequence

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 477 · function

```
LZ4_FORCE_INLINE int LZ4HC_encodeSequence(const BYTE ** _ip,BYTE ** _op,const BYTE ** _anchor,int matchLength,const BYTE * const match,limitedOutput_directive limit,BYTE * oend)
```

AST · строки 477–558

```
486 Операция — #define ip (*_ip)
487 Операция — #define op (*_op)
488 Операция — #define anchor (*_anchor)
490 Объявляет — size_t length;
491 Объявляет — BYTE* const token = op++;
493 Ветка препроцессора — #if defined(LZ4_DEBUG) && (LZ4_DEBUG >= 6)
494   Объявляет — static const BYTE* start = NULL;
495   Объявляет — static U32 totalCost = 0;
496   Объявляет — U32 const pos = (start==NULL) ? 0 : (U32)(anchor - start);
497   Объявляет — U32 const ll = (U32)(ip - anchor);
498   Объявляет — U32 const llAdd = (ll>=15) ? ((ll-15) / 255) + 1 : 0;
499   Объявляет — U32 const mlAdd = (matchLength>=19) ? ((matchLength-19) / 255) + 1 : 0;
500   Объявляет — U32 const cost = 1 + llAdd + ll + 2 + mlAdd;
501   Если (start==NULL)
501     Записывает в start значение anchor
503   Вызывает DEBUGLOG(6, "pos:%7u -- literals:%4u, match:%4i, offset:%5u, cost:%4u + %5u", pos, (U32)(ip - anchor), matchLength, (U32)(ip-match), cost, totalCost)
507   Обновляет totalCost операцией += с cost
511 Записывает в length значение (size_t)(ip - anchor)
512 Вызывает LZ4_STATIC_ASSERT(notLimited == 0)
514 Если (limit && ((op + (length / 255) + length + (2 + 1 + LASTLITERALS)) > oend))
515   Вызывает DEBUGLOG(6, "Not enough room to write %i literals (%i bytes remaining)", (int)length, (int)(oend - op))
517   Возвращает 1
519 Если (length >= RUN_MASK)
520   Объявляет — size_t len = length - RUN_MASK;
521   Записывает в *token значение (RUN_MASK << ML_BITS)
522   Цикл — for(; len >= 255 ; len -= 255)
522     Записывает в *op++ значение 255
523   Записывает в *op++ значение (BYTE)len
524 Иначе
525   Записывает в *token значение (BYTE)(length << ML_BITS)
529 Вызывает LZ4_wildCopy8(op, anchor, op + length)
530 Обновляет op операцией += с length
533 Вызывает assert( (ip - match) <= LZ4_DISTANCE_MAX )
534 Вызывает LZ4_writeLE16(op, (U16)(ip - match))
534 Обновляет op операцией += с 2
537 Вызывает assert(matchLength >= MINMATCH)
538 Записывает в length значение (size_t)matchLength - MINMATCH
539 Если (limit && (op + (length / 255) + (1 + LASTLITERALS) > oend))
540   Вызывает DEBUGLOG(6, "Not enough room to write match length")
541   Возвращает 1
543 Если (length >= ML_MASK)
544   Обновляет *token операцией += с ML_MASK
545   Обновляет length операцией -= с ML_MASK
546   Цикл — for(; length >= 510 ; length -= 510)
546     Записывает в *op++ значение 255
546     Записывает в *op++ значение 255
547   Если (length >= 255)
547     Обновляет length операцией -= с 255
547     Записывает в *op++ значение 255
548   Записывает в *op++ значение (BYTE)length
549 Иначе
550   Обновляет *token операцией += с (BYTE)(length)
554 Обновляет ip операцией += с matchLength
555 Записывает в anchor значение ip
557 Возвращает 0
```

<a id="sym-1189075"></a>

## LZ4HC_compress_hashChain

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 563 · function

```
LZ4_FORCE_INLINE int LZ4HC_compress_hashChain(LZ4HC_CCtx_internal * const ctx,const char * const source,char * const dest,int * srcSizePtr,int const maxOutputSize,int maxNbAttempts,const limitedOutput_directive limit,const dictCtx_directive dict)
```

AST · строки 563–798

```
574 Объявляет — const int inputSize = *srcSizePtr;
575 Объявляет — const int patternAnalysis = (maxNbAttempts > 128);
577 Объявляет — const BYTE* ip = (const BYTE*) source;
578 Объявляет — const BYTE* anchor = ip;
579 Объявляет — const BYTE* const iend = ip + inputSize;
580 Объявляет — const BYTE* const mflimit = iend - MFLIMIT;
581 Объявляет — const BYTE* const matchlimit = (iend - LASTLITERALS);
583 Объявляет — BYTE* optr = (BYTE*) dest;
584 Объявляет — BYTE* op = (BYTE*) dest;
585 Объявляет — BYTE* oend = op + maxOutputSize;
587 Объявляет — int ml0, ml, ml2, ml3;
588 Объявляет — const BYTE* start0;
589 Объявляет — const BYTE* ref0;
590 Объявляет — const BYTE* ref = NULL;
591 Объявляет — const BYTE* start2 = NULL;
592 Объявляет — const BYTE* ref2 = NULL;
593 Объявляет — const BYTE* start3 = NULL;
594 Объявляет — const BYTE* ref3 = NULL;
597 Записывает в *srcSizePtr значение 0
598 Если (limit == fillOutput)
598   Обновляет oend операцией -= с LASTLITERALS
599 Если (inputSize < LZ4_minLength)
599   Переходит к метке — goto _last_literals;
602 Цикл с условием — while (ip <= mflimit)
603   Записывает в ml значение LZ4HC_InsertAndFindBestMatch(ctx, ip, matchlimit, &ref, maxNbAttempts, patternAnalysis, dict)
604   Если (ml<MINMATCH)
604     Операция — ip++
604     Переходит к следующей итерации — continue;
607   Записывает в start0 значение ip
607   Записывает в ref0 значение ref
607   Записывает в ml0 значение ml
609   Операция — _Search2: if (ip+ml <= mflimit) { ml2 = LZ4HC_InsertAndGetWiderMatch(ctx, ip + ml - 2, ip + 0, matchlimit, ml, &ref2, &start2, maxNbAttempts, patternAnalysis, 0, dict, favorCompressionRatio); } else { ml2 = ml; }
618   Если (ml2 == ml)
619     Записывает в optr значение op
620     Если (LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), ml, ref, limit, oend))
620       Переходит к метке — goto _dest_overflow;
621     Переходит к следующей итерации — continue;
624   Если (start0 < ip)
625     Если (start2 < ip + ml0)
626       Записывает в ip значение start0
626       Записывает в ref значение ref0
626       Записывает в ml значение ml0
630   Если ((start2 - ip) < 3)
631     Записывает в ml значение ml2
632     Записывает в ip значение start2
633     Записывает в ref значение ref2
634     Переходит к метке — goto _Search2;
637   Операция — _Search3: /* At this stage, we have : * ml2 > ml1, and * ip1+3 <= ip2 (usually < ip1+ml1) */ if ((start2 - ip) < OPTIMAL_ML) { int correction; int new_ml = ml; if (new_ml > OPTIMAL_ML) new_ml = OPTIMAL_ML; if (ip+new_ml > start2 + ml2 - MINMATCH) new_ml = (int)(start2 - ip) + ml2 - MINMATCH; correction = new_ml - (int)(start2 - ip); if (correction > 0) { start2 += correction; ref2 += correction; ml2 -= correction; } }
655   Если (start2 + ml2 <= mflimit)
656     Записывает в ml3 значение LZ4HC_InsertAndGetWiderMatch(ctx, start2 + ml2 - 3, start2, matchlimit, ml2, &ref3, &start3, maxNbAttempts, patternAnalysis, 0, dict, favorCompressionRatio)
659   Иначе
660     Записывает в ml3 значение ml2
663   Если (ml3 == ml2)
665     Если (start2 < ip+ml)
665       Записывает в ml значение (int)(start2 - ip)
667     Записывает в optr значение op
668     Если (LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), ml, ref, limit, oend))
668       Переходит к метке — goto _dest_overflow;
669     Записывает в ip значение start2
670     Записывает в optr значение op
671     Если (LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), ml2, ref2, limit, oend))
672       Записывает в ml значение ml2
673       Записывает в ref значение ref2
674       Переходит к метке — goto _dest_overflow;
676     Переходит к следующей итерации — continue;
679   Если (start3 < ip+ml+3)
680     Если (start3 >= (ip+ml))
681       Если (start2 < ip+ml)
682         Объявляет — int correction = (int)(ip+ml - start2);
683         Обновляет start2 операцией += с correction
684         Обновляет ref2 операцией += с correction
685         Обновляет ml2 операцией -= с correction
686         Если (ml2 < MINMATCH)
687           Записывает в start2 значение start3
688           Записывает в ref2 значение ref3
689           Записывает в ml2 значение ml3
693       Записывает в optr значение op
694       Если (LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), ml, ref, limit, oend))
694         Переходит к метке — goto _dest_overflow;
695       Записывает в ip значение start3
696       Записывает в ref значение ref3
697       Записывает в ml значение ml3
699       Записывает в start0 значение start2
700       Записывает в ref0 значение ref2
701       Записывает в ml0 значение ml2
702       Переходит к метке — goto _Search2;
705     Записывает в start2 значение start3
706     Записывает в ref2 значение ref3
707     Записывает в ml2 значение ml3
708     Переходит к метке — goto _Search3;
716   Если (start2 < ip+ml)
717     Если ((start2 - ip) < OPTIMAL_ML)
718       Объявляет — int correction;
719       Если (ml > OPTIMAL_ML)
719         Записывает в ml значение OPTIMAL_ML
720       Если (ip + ml > start2 + ml2 - MINMATCH)
720         Записывает в ml значение (int)(start2 - ip) + ml2 - MINMATCH
721       Записывает в correction значение ml - (int)(start2 - ip)
722       Если (correction > 0)
723         Обновляет start2 операцией += с correction
724         Обновляет ref2 операцией += с correction
725         Обновляет ml2 операцией -= с correction
727     Иначе
728       Записывает в ml значение (int)(start2 - ip)
731   Записывает в optr значение op
732   Если (LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), ml, ref, limit, oend))
732     Переходит к метке — goto _dest_overflow;
735   Записывает в ip значение start2
735   Записывает в ref значение ref2
735   Записывает в ml значение ml2
738   Записывает в start2 значение start3
738   Записывает в ref2 значение ref3
738   Записывает в ml2 значение ml3
741   Переходит к метке — goto _Search3;
744 Операция — _last_literals: /* Encode Last Literals */ { size_t lastRunSize = (size_t)(iend - anchor); /* literals */ size_t llAdd = (lastRunSize + 255 - RUN_MASK) / 255; size_t const totalSize = 1 + llAdd + lastRunSize; if (limit == fillOutput) oend += LASTLITERALS; /* restore correct value */ if (limit && (op + totalSize > oend)) { if (limit == limitedOutput) return 0; /* adapt lastRunSize to fill 'dest' */ lastRunSize = (size_t)(oend - op) - 1 /*token*/; llAdd = (lastRunSize + 256 - RUN_MASK) / 256; lastRunSize -= llAdd; } DEBUGLOG(6, "Final literal run : %i literals", (int)lastRunSize); ip = anchor + lastRunSize; /* can be != iend if limit==fillOutput */ if (lastRunSize >= RUN_MASK) { size_t accumulator = lastRunSize - RUN_MASK; *op++ = (RUN_MASK << ML_BITS); for(; accumulator >= 255 ; accumulator -= 255) *op++ = 255; *op++ = (BYTE) accumulator; } else { *op++ = (BYTE)(lastRunSize << ML_BITS); } LZ4_memcpy(op, anchor, lastRunSize); op += lastRunSize; }
773 Записывает в *srcSizePtr значение (int) (((const char*)ip) - source)
774 Возвращает (int) (((char*)op)-dest)
776 Операция — _dest_overflow: if (limit == fillOutput) { /* Assumption : ip, anchor, ml and ref must be set correctly */ size_t const ll = (size_t)(ip - anchor); size_t const ll_addbytes = (ll + 240) / 255; size_t const ll_totalCost = 1 + ll_addbytes + ll; BYTE* const maxLitPos = oend - 3; /* 2 for offset, 1 for token */ DEBUGLOG(6, "Last sequence overflowing"); op = optr; /* restore correct out pointer */ if (op + ll_totalCost <= maxLitPos) { /* ll validated; now adjust match length */ size_t const bytesLeftForMl = (size_t)(maxLitPos - (op+ll_totalCost)); size_t const maxMlSize = MINMATCH + (ML_MASK-1) + (bytesLeftForMl * 255); assert(maxMlSize < INT_MAX); assert(ml >= 0); if ((size_t)ml > maxMlSize) ml = (int)maxMlSize; if ((oend + LASTLITERALS) - (op + ll_totalCost + 2) - 1 + ml >= MFLIMIT) { LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), ml, ref, notLimited, oend); } } goto _last_literals; }
797 Возвращает 0
```

<a id="sym-1189076"></a>

## LZ4HC_compress_optimal

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 801 · prototype

```
int LZ4HC_compress_optimal(LZ4HC_CCtx_internal * ctx,const char * const source,char * dst,int * srcSizePtr,int dstCapacity,int const nbSearches,size_t sufficient_len,const limitedOutput_directive limit,int const fullUpdate,const dictCtx_directive dict,const HCfavor_e favorDecSpeed)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189122)

<a id="sym-1189077"></a>

## LZ4HC_compress_generic_internal

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 810 · function

```
LZ4_FORCE_INLINE int LZ4HC_compress_generic_internal(LZ4HC_CCtx_internal * const ctx,const char * const src,char * const dst,int * const srcSizePtr,int const dstCapacity,int cLevel,const limitedOutput_directive limit,const dictCtx_directive dict)
```

AST · строки 810–871

```
821 Операция — typedef enum { lz4hc, lz4opt } lz4hc_strat_e;
822 Операция — typedef struct { lz4hc_strat_e strat; int nbSearches; U32 targetLength; } cParams_t;
827 Объявляет — static const cParams_t clTable[LZ4HC_CLEVEL_MAX+1] = { { lz4hc, 2, 16 }, /* 0, unused */ { lz4hc, 2, 16 }, /* 1, unused */ { lz4hc, 2, 16 }, /* 2, unused */ { lz4hc, 4, 16 }, /* 3 */ { lz4hc, 8, 16 }, /* 4 */ { lz4hc, 16, 16 }, /* 5 */ { lz4hc, 32, 16 }, /* 6 */ { lz4hc, 64, 16 }, /* 7 */ { lz4hc, 128, 16 }, /* 8 */ { lz4hc, 256, 16 }, /* 9 */ { lz4opt, 96, 64 }, /*10==LZ4HC_CLEVEL_OPT_MIN*/ { lz4opt, 512,128 }, /*11 */ { lz4opt,16384,LZ4_OPT_NUM }, /* 12==LZ4HC_CLEVEL_MAX */ };
843 Вызывает DEBUGLOG(4, "LZ4HC_compress_generic(ctx=%p, src=%p, srcSize=%d, limit=%d)", ctx, src, *srcSizePtr, limit)
846 Если (limit == fillOutput && dstCapacity < 1)
846   Возвращает 0
847 Если ((U32)*srcSizePtr > (U32)LZ4_MAX_INPUT_SIZE)
847   Возвращает 0
849 Обновляет ctx->end операцией += с *srcSizePtr
850 Если (cLevel < 1)
850   Записывает в cLevel значение LZ4HC_CLEVEL_DEFAULT
851 Записывает в cLevel значение lz4Min(LZ4HC_CLEVEL_MAX, cLevel)
852 Объявляет — cParams_t const cParam = clTable[cLevel];
853 Объявляет — HCfavor_e const favor = ctx->favorDecSpeed ? favorDecompressionSpeed : favorCompressionRatio;
854 Объявляет — int result;
856 Если (cParam.strat == lz4hc)
857   Записывает в result значение LZ4HC_compress_hashChain(ctx, src, dst, srcSizePtr, dstCapacity, cParam.nbSearches, limit, dict)
860 Иначе
861   Вызывает assert(cParam.strat == lz4opt)
862   Записывает в result значение LZ4HC_compress_optimal(ctx, src, dst, srcSizePtr, dstCapacity, cParam.nbSearches, cParam.targetLength, limit, cLevel == LZ4HC_CLEVEL_MAX, /* ultra mode */ dict, favor)
868 Если (result <= 0)
868   Записывает в ctx->dirty значение 1
869 Возвращает result
```

<a id="sym-1189078"></a>

## LZ4HC_setExternalDict

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 873 · prototype

```
void LZ4HC_setExternalDict(LZ4HC_CCtx_internal * ctxPtr,const BYTE * newBlock)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189097)

<a id="sym-1189079"></a>

## LZ4HC_compress_generic_noDictCtx

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 876 · function

```
int LZ4HC_compress_generic_noDictCtx(LZ4HC_CCtx_internal * const ctx,const char * const src,char * const dst,int * const srcSizePtr,int const dstCapacity,int cLevel,limitedOutput_directive limit)
```

AST · строки 876–888

```
886 Вызывает assert(ctx->dictCtx == NULL)
887 Возвращает LZ4HC_compress_generic_internal(ctx, src, dst, srcSizePtr, dstCapacity, cLevel, limit, noDictCtx)
```

<a id="sym-1189080"></a>

## LZ4HC_compress_generic_dictCtx

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 891 · function

```
int LZ4HC_compress_generic_dictCtx(LZ4HC_CCtx_internal * const ctx,const char * const src,char * const dst,int * const srcSizePtr,int const dstCapacity,int cLevel,limitedOutput_directive limit)
```

AST с фрагментами · строки 891–914

```
901 Объявляет — const size_t position = (size_t)(ctx->end - ctx->prefixStart) + (ctx->dictLimit - ctx->lowLimit);
902 Вызывает assert(ctx->dictCtx != NULL)
903 Если (position >= 64 KB)
904   Записывает в ctx->dictCtx значение NULL
905   Возвращает LZ4HC_compress_generic_noDictCtx(ctx, src, dst, srcSizePtr, dstCapacity, cLevel, limit)
906 Иначе
906   Если (position == 0 && *srcSizePtr > 4 KB)
907     Вызывает LZ4_memcpy(ctx, ctx->dictCtx, sizeof(LZ4HC_CCtx_internal))
908     Вызывает LZ4HC_setExternalDict(ctx, (const BYTE *)src)
909     Записывает в ctx->compressionLevel значение (short)cLevel
910     Возвращает LZ4HC_compress_generic_noDictCtx(ctx, src, dst, srcSizePtr, dstCapacity, cLevel, limit)
911   Иначе
912     Возвращает LZ4HC_compress_generic_internal(ctx, src, dst, srcSizePtr, dstCapacity, cLevel, limit, usingDictCtxHc)
```

<a id="sym-1189081"></a>

## LZ4HC_compress_generic

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 917 · function

```
int LZ4HC_compress_generic(LZ4HC_CCtx_internal * const ctx,const char * const src,char * const dst,int * const srcSizePtr,int const dstCapacity,int cLevel,limitedOutput_directive limit)
```

AST · строки 917–932

```
927 Если (ctx->dictCtx == NULL)
928   Возвращает LZ4HC_compress_generic_noDictCtx(ctx, src, dst, srcSizePtr, dstCapacity, cLevel, limit)
929 Иначе
930   Возвращает LZ4HC_compress_generic_dictCtx(ctx, src, dst, srcSizePtr, dstCapacity, cLevel, limit)
```

<a id="sym-1189082"></a>

## LZ4_sizeofStateHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 935 · function

```
int LZ4_sizeofStateHC(void)
```

AST · строки 935–935

```
935 Возвращает (int)sizeof(LZ4_streamHC_t)
```

<a id="sym-1189083"></a>

## LZ4_streamHC_t_alignment

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 937 · function

```
size_t LZ4_streamHC_t_alignment(void)
```

AST · строки 937–945

```
939 Ветка препроцессора — #if LZ4_ALIGN_TEST
940   Операция — typedef struct { char c; LZ4_streamHC_t t; } t_a;
941   Возвращает sizeof(t_a) - sizeof(LZ4_streamHC_t)
942   Ветка препроцессора — #else
943     Возвращает 1
```

<a id="sym-1189084"></a>

## LZ4_compress_HC_extStateHC_fastReset

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 949 · function

```
int LZ4_compress_HC_extStateHC_fastReset(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int compressionLevel)
```

AST · строки 949–959

```
951 Объявляет — LZ4HC_CCtx_internal* const ctx = &((LZ4_streamHC_t*)state)->internal_donotuse;
952 Если (!LZ4_isAligned(state, LZ4_streamHC_t_alignment()))
952   Возвращает 0
953 Вызывает LZ4_resetStreamHC_fast((LZ4_streamHC_t*)state, compressionLevel)
954 Вызывает LZ4HC_init_internal (ctx, (const BYTE*)src)
955 Если (dstCapacity < LZ4_compressBound(srcSize))
956   Возвращает LZ4HC_compress_generic (ctx, src, dst, &srcSize, dstCapacity, compressionLevel, limitedOutput)
957 Иначе
958   Возвращает LZ4HC_compress_generic (ctx, src, dst, &srcSize, dstCapacity, compressionLevel, notLimited)
```

<a id="sym-1189085"></a>

## LZ4_compress_HC_extStateHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 961 · function

```
int LZ4_compress_HC_extStateHC(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int compressionLevel)
```

AST · строки 961–966

```
963 Объявляет — LZ4_streamHC_t* const ctx = LZ4_initStreamHC(state, sizeof(*ctx));
964 Если (ctx==NULL)
964   Возвращает 0
965 Возвращает LZ4_compress_HC_extStateHC_fastReset(state, src, dst, srcSize, dstCapacity, compressionLevel)
```

<a id="sym-1189086"></a>

## LZ4_compress_HC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 968 · function

```
int LZ4_compress_HC(const char * src,char * dst,int srcSize,int dstCapacity,int compressionLevel)
```

AST · строки 968–983

```
970 Объявляет — int cSize;
971 Ветка препроцессора — #if defined(LZ4HC_HEAPMODE) && LZ4HC_HEAPMODE==1
972   Объявляет — LZ4_streamHC_t* const statePtr = (LZ4_streamHC_t*)ALLOC(sizeof(LZ4_streamHC_t));
973   Если (statePtr==NULL)
973     Возвращает 0
974   Ветка препроцессора — #else
975     Объявляет — LZ4_streamHC_t state;
976     Объявляет — LZ4_streamHC_t* const statePtr = &state;
978 Записывает в cSize значение LZ4_compress_HC_extStateHC(statePtr, src, dst, srcSize, dstCapacity, compressionLevel)
979 Ветка препроцессора — #if defined(LZ4HC_HEAPMODE) && LZ4HC_HEAPMODE==1
980   Вызывает FREEMEM(statePtr)
982 Возвращает cSize
```

<a id="sym-1189087"></a>

## LZ4_compress_HC_destSize

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 986 · function

```
int LZ4_compress_HC_destSize(void * state,const char * source,char * dest,int * sourceSizePtr,int targetDestSize,int cLevel)
```

AST · строки 986–993

```
988 Объявляет — LZ4_streamHC_t* const ctx = LZ4_initStreamHC(state, sizeof(*ctx));
989 Если (ctx==NULL)
989   Возвращает 0
990 Вызывает LZ4HC_init_internal(&ctx->internal_donotuse, (const BYTE*) source)
991 Вызывает LZ4_setCompressionLevel(ctx, cLevel)
992 Возвращает LZ4HC_compress_generic(&ctx->internal_donotuse, source, dest, sourceSizePtr, targetDestSize, cLevel, fillOutput)
```

<a id="sym-1189088"></a>

## LZ4_createStreamHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1002 · function

```
LZ4_streamHC_t * LZ4_createStreamHC(void)
```

AST · строки 1002–1009

```
1004 Объявляет — LZ4_streamHC_t* const state = (LZ4_streamHC_t*)ALLOC_AND_ZERO(sizeof(LZ4_streamHC_t));
1006 Если (state == NULL)
1006   Возвращает NULL
1007 Вызывает LZ4_setCompressionLevel(state, LZ4HC_CLEVEL_DEFAULT)
1008 Возвращает state
```

<a id="sym-1189089"></a>

## LZ4_freeStreamHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1011 · function

```
int LZ4_freeStreamHC(LZ4_streamHC_t * LZ4_streamHCPtr)
```

AST · строки 1011–1017

```
1013 Вызывает DEBUGLOG(4, "LZ4_freeStreamHC(%p)", LZ4_streamHCPtr)
1014 Если (!LZ4_streamHCPtr)
1014   Возвращает 0
1015 Вызывает FREEMEM(LZ4_streamHCPtr)
1016 Возвращает 0
```

<a id="sym-1189090"></a>

## LZ4_initStreamHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1021 · function

```
LZ4_streamHC_t * LZ4_initStreamHC(void * buffer,size_t size)
```

AST · строки 1021–1034

```
1023 Объявляет — LZ4_streamHC_t* const LZ4_streamHCPtr = (LZ4_streamHC_t*)buffer;
1024 Вызывает DEBUGLOG(4, "LZ4_initStreamHC(%p, %u)", buffer, (unsigned)size)
1026 Если (buffer == NULL)
1026   Возвращает NULL
1027 Если (size < sizeof(LZ4_streamHC_t))
1027   Возвращает NULL
1028 Если (!LZ4_isAligned(buffer, LZ4_streamHC_t_alignment()))
1028   Возвращает NULL
1030 Объявляет — LZ4HC_CCtx_internal* const hcstate = &(LZ4_streamHCPtr->internal_donotuse);
1031 Вызывает MEM_INIT(hcstate, 0, sizeof(*hcstate))
1032 Вызывает LZ4_setCompressionLevel(LZ4_streamHCPtr, LZ4HC_CLEVEL_DEFAULT)
1033 Возвращает LZ4_streamHCPtr
```

<a id="sym-1189091"></a>

## LZ4_resetStreamHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1037 · function

```
void LZ4_resetStreamHC(LZ4_streamHC_t * LZ4_streamHCPtr,int compressionLevel)
```

AST · строки 1037–1041

```
1039 Вызывает LZ4_initStreamHC(LZ4_streamHCPtr, sizeof(*LZ4_streamHCPtr))
1040 Вызывает LZ4_setCompressionLevel(LZ4_streamHCPtr, compressionLevel)
```

<a id="sym-1189092"></a>

## LZ4_resetStreamHC_fast

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1043 · function

```
void LZ4_resetStreamHC_fast(LZ4_streamHC_t * LZ4_streamHCPtr,int compressionLevel)
```

AST · строки 1043–1059

```
1045 Вызывает DEBUGLOG(4, "LZ4_resetStreamHC_fast(%p, %d)", LZ4_streamHCPtr, compressionLevel)
1046 Если (LZ4_streamHCPtr->internal_donotuse.dirty)
1047   Вызывает LZ4_initStreamHC(LZ4_streamHCPtr, sizeof(*LZ4_streamHCPtr))
1048 Иначе
1050   Если (LZ4_streamHCPtr->internal_donotuse.end != NULL)
1051     Обновляет LZ4_streamHCPtr->internal_donotuse.end операцией -= с (uptrval)LZ4_streamHCPtr->internal_donotuse.prefixStart
1052   Иначе
1053     Вызывает assert(LZ4_streamHCPtr->internal_donotuse.prefixStart == NULL)
1055   Записывает в LZ4_streamHCPtr->internal_donotuse.prefixStart значение NULL
1056   Записывает в LZ4_streamHCPtr->internal_donotuse.dictCtx значение NULL
1058 Вызывает LZ4_setCompressionLevel(LZ4_streamHCPtr, compressionLevel)
```

<a id="sym-1189093"></a>

## LZ4_setCompressionLevel

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1061 · function

```
void LZ4_setCompressionLevel(LZ4_streamHC_t * LZ4_streamHCPtr,int compressionLevel)
```

AST · строки 1061–1067

```
1063 Вызывает DEBUGLOG(5, "LZ4_setCompressionLevel(%p, %d)", LZ4_streamHCPtr, compressionLevel)
1064 Если (compressionLevel < 1)
1064   Записывает в compressionLevel значение LZ4HC_CLEVEL_DEFAULT
1065 Если (compressionLevel > LZ4HC_CLEVEL_MAX)
1065   Записывает в compressionLevel значение LZ4HC_CLEVEL_MAX
1066 Записывает в LZ4_streamHCPtr->internal_donotuse.compressionLevel значение (short)compressionLevel
```

<a id="sym-1189094"></a>

## LZ4_favorDecompressionSpeed

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1069 · function

```
void LZ4_favorDecompressionSpeed(LZ4_streamHC_t * LZ4_streamHCPtr,int favor)
```

AST · строки 1069–1072

```
1071 Записывает в LZ4_streamHCPtr->internal_donotuse.favorDecSpeed значение (favor!=0)
```

<a id="sym-1189095"></a>

## LZ4_loadDictHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1076 · function

```
int LZ4_loadDictHC(LZ4_streamHC_t * LZ4_streamHCPtr,const char * dictionary,int dictSize)
```

AST с фрагментами · строки 1076–1095

```
1079 Объявляет — LZ4HC_CCtx_internal* const ctxPtr = &LZ4_streamHCPtr->internal_donotuse;
1080 Вызывает DEBUGLOG(4, "LZ4_loadDictHC(ctx:%p, dict:%p, dictSize:%d)", LZ4_streamHCPtr, dictionary, dictSize)
1081 Вызывает assert(LZ4_streamHCPtr != NULL)
1082 Если (dictSize > 64 KB)
1083   Обновляет dictionary операцией += с (size_t)dictSize - 64
1084   Записывает в dictSize значение 64
1087 Объявляет — int const cLevel = ctxPtr->compressionLevel;
1088 Вызывает LZ4_initStreamHC(LZ4_streamHCPtr, sizeof(*LZ4_streamHCPtr))
1089 Вызывает LZ4_setCompressionLevel(LZ4_streamHCPtr, cLevel)
1091 Вызывает LZ4HC_init_internal (ctxPtr, (const BYTE*)dictionary)
1092 Записывает в ctxPtr->end значение (const BYTE*)dictionary + dictSize
1093 Если (dictSize >= 4)
1093   Вызывает LZ4HC_Insert (ctxPtr, ctxPtr->end-3)
1094 Возвращает dictSize
```

<a id="sym-1189096"></a>

## LZ4_attach_HC_dictionary

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1097 · function

```
void LZ4_attach_HC_dictionary(LZ4_streamHC_t * working_stream,const LZ4_streamHC_t * dictionary_stream)
```

AST · строки 1097–1099

```
1098 Записывает в working_stream->internal_donotuse.dictCtx значение dictionary_stream != NULL ? &(dictionary_stream->internal_donotuse) : NULL
```

<a id="sym-1189097"></a>

## LZ4HC_setExternalDict

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1103 · function

```
void LZ4HC_setExternalDict(LZ4HC_CCtx_internal * ctxPtr,const BYTE * newBlock)
```

AST · строки 1103–1119

```
1105 Вызывает DEBUGLOG(4, "LZ4HC_setExternalDict(%p, %p)", ctxPtr, newBlock)
1106 Если (ctxPtr->end >= ctxPtr->prefixStart + 4)
1107   Вызывает LZ4HC_Insert (ctxPtr, ctxPtr->end-3)
1110 Записывает в ctxPtr->lowLimit значение ctxPtr->dictLimit
1111 Записывает в ctxPtr->dictStart значение ctxPtr->prefixStart
1112 Обновляет ctxPtr->dictLimit операцией += с (U32)(ctxPtr->end - ctxPtr->prefixStart)
1113 Записывает в ctxPtr->prefixStart значение newBlock
1114 Записывает в ctxPtr->end значение newBlock
1115 Записывает в ctxPtr->nextToUpdate значение ctxPtr->dictLimit
1118 Записывает в ctxPtr->dictCtx значение NULL
```

<a id="sym-1189098"></a>

## LZ4_compressHC_continue_generic

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1122 · function

```
int LZ4_compressHC_continue_generic(LZ4_streamHC_t * LZ4_streamHCPtr,const char * src,char * dst,int * srcSizePtr,int dstCapacity,limitedOutput_directive limit)
```

AST с фрагментами · строки 1122–1159

```
1127 Объявляет — LZ4HC_CCtx_internal* const ctxPtr = &LZ4_streamHCPtr->internal_donotuse;
1128 Вызывает DEBUGLOG(5, "LZ4_compressHC_continue_generic(ctx=%p, src=%p, srcSize=%d, limit=%d)", LZ4_streamHCPtr, src, *srcSizePtr, limit)
1130 Вызывает assert(ctxPtr != NULL)
1132 Если (ctxPtr->prefixStart == NULL)
1132   Вызывает LZ4HC_init_internal (ctxPtr, (const BYTE*) src)
1135 Если ((size_t)(ctxPtr->end - ctxPtr->prefixStart) + ctxPtr->dictLimit > 2 GB)
1136   Объявляет — size_t dictSize = (size_t)(ctxPtr->end - ctxPtr->prefixStart);
1137   Если (dictSize > 64 KB)
1137     Записывает в dictSize значение 64
1138   Вызывает LZ4_loadDictHC(LZ4_streamHCPtr, (const char*)(ctxPtr->end) - dictSize, (int)dictSize)
1142 Если ((const BYTE*)src != ctxPtr->end)
1143   Вызывает LZ4HC_setExternalDict(ctxPtr, (const BYTE*)src)
1146 Объявляет — const BYTE* sourceEnd = (const BYTE*) src + *srcSizePtr;
1147 Объявляет — const BYTE* const dictBegin = ctxPtr->dictStart;
1148 Объявляет — const BYTE* const dictEnd = ctxPtr->dictStart + (ctxPtr->dictLimit - ctxPtr->lowLimit);
1149 Если ((sourceEnd > dictBegin) && ((const BYTE*)src < dictEnd))
1150   Если (sourceEnd > dictEnd)
1150     Записывает в sourceEnd значение dictEnd
1151   Обновляет ctxPtr->lowLimit операцией += с (U32)(sourceEnd - ctxPtr->dictStart)
1152   Обновляет ctxPtr->dictStart операцией += с (U32)(sourceEnd - ctxPtr->dictStart)
1153   Если (ctxPtr->dictLimit - ctxPtr->lowLimit < 4)
1154     Записывает в ctxPtr->lowLimit значение ctxPtr->dictLimit
1155     Записывает в ctxPtr->dictStart значение ctxPtr->prefixStart
1158 Возвращает LZ4HC_compress_generic (ctxPtr, src, dst, srcSizePtr, dstCapacity, ctxPtr->compressionLevel, limit)
```

<a id="sym-1189099"></a>

## LZ4_compress_HC_continue

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1161 · function

```
int LZ4_compress_HC_continue(LZ4_streamHC_t * LZ4_streamHCPtr,const char * src,char * dst,int srcSize,int dstCapacity)
```

AST · строки 1161–1167

```
1163 Если (dstCapacity < LZ4_compressBound(srcSize))
1164   Возвращает LZ4_compressHC_continue_generic (LZ4_streamHCPtr, src, dst, &srcSize, dstCapacity, limitedOutput)
1165 Иначе
1166   Возвращает LZ4_compressHC_continue_generic (LZ4_streamHCPtr, src, dst, &srcSize, dstCapacity, notLimited)
```

<a id="sym-1189100"></a>

## LZ4_compress_HC_continue_destSize

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1169 · function

```
int LZ4_compress_HC_continue_destSize(LZ4_streamHC_t * LZ4_streamHCPtr,const char * src,char * dst,int * srcSizePtr,int targetDestSize)
```

Возвращает результат LZ4_compressHC_continue_generic с аргументами LZ4_streamHCPtr, src, dst, srcSizePtr, targetDestSize, fillOutput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1172

```
1171 Возвращает LZ4_compressHC_continue_generic(LZ4_streamHCPtr, src, dst, srcSizePtr, targetDestSize, fillOutput)
```

<a id="sym-1189101"></a>

## LZ4_saveDictHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1181 · function

```
int LZ4_saveDictHC(LZ4_streamHC_t * LZ4_streamHCPtr,char * safeBuffer,int dictSize)
```

AST с фрагментами · строки 1181–1203

```
1183 Объявляет — LZ4HC_CCtx_internal* const streamPtr = &LZ4_streamHCPtr->internal_donotuse;
1184 Объявляет — int const prefixSize = (int)(streamPtr->end - streamPtr->prefixStart);
1185 Вызывает DEBUGLOG(5, "LZ4_saveDictHC(%p, %p, %d)", LZ4_streamHCPtr, safeBuffer, dictSize)
1186 Вызывает assert(prefixSize >= 0)
1187 Если (dictSize > 64 KB)
1187   Записывает в dictSize значение 64
1188 Если (dictSize < 4)
1188   Записывает в dictSize значение 0
1189 Если (dictSize > prefixSize)
1189   Записывает в dictSize значение prefixSize
1190 Если (safeBuffer == NULL)
1190   Вызывает assert(dictSize == 0)
1191 Если (dictSize > 0)
1192   Вызывает LZ4_memmove(safeBuffer, streamPtr->end - dictSize, dictSize)
1193 Объявляет — U32 const endIndex = (U32)(streamPtr->end - streamPtr->prefixStart) + streamPtr->dictLimit;
1194 Записывает в streamPtr->end значение (const BYTE*)safeBuffer + dictSize
1195 Записывает в streamPtr->prefixStart значение streamPtr->end - dictSize
1196 Записывает в streamPtr->dictLimit значение endIndex - (U32)dictSize
1197 Записывает в streamPtr->lowLimit значение endIndex - (U32)dictSize
1198 Записывает в streamPtr->dictStart значение streamPtr->prefixStart
1199 Если (streamPtr->nextToUpdate < streamPtr->dictLimit)
1200   Записывает в streamPtr->nextToUpdate значение streamPtr->dictLimit
1202 Возвращает dictSize
```

<a id="sym-1189102"></a>

## LZ4_compressHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1213 · function

```
int LZ4_compressHC(const char * src,char * dst,int srcSize)
```

AST · строки 1213–1213

```
1213 Возвращает LZ4_compress_HC (src, dst, srcSize, LZ4_compressBound(srcSize), 0)
```

<a id="sym-1189103"></a>

## LZ4_compressHC_limitedOutput

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1214 · function

```
int LZ4_compressHC_limitedOutput(const char * src,char * dst,int srcSize,int maxDstSize)
```

Возвращает результат LZ4_compress_HC с аргументами src, dst, srcSize, maxDstSize, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1214–1214

```
1214 Возвращает LZ4_compress_HC(src, dst, srcSize, maxDstSize, 0)
```

<a id="sym-1189104"></a>

## LZ4_compressHC2

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1215 · function

```
int LZ4_compressHC2(const char * src,char * dst,int srcSize,int cLevel)
```

AST · строки 1215–1215

```
1215 Возвращает LZ4_compress_HC (src, dst, srcSize, LZ4_compressBound(srcSize), cLevel)
```

<a id="sym-1189105"></a>

## LZ4_compressHC2_limitedOutput

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1216 · function

```
int LZ4_compressHC2_limitedOutput(const char * src,char * dst,int srcSize,int maxDstSize,int cLevel)
```

Возвращает результат LZ4_compress_HC с аргументами src, dst, srcSize, maxDstSize, cLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1216–1216

```
1216 Возвращает LZ4_compress_HC(src, dst, srcSize, maxDstSize, cLevel)
```

<a id="sym-1189106"></a>

## LZ4_compressHC_withStateHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1217 · function

```
int LZ4_compressHC_withStateHC(void * state,const char * src,char * dst,int srcSize)
```

AST · строки 1217–1217

```
1217 Возвращает LZ4_compress_HC_extStateHC (state, src, dst, srcSize, LZ4_compressBound(srcSize), 0)
```

<a id="sym-1189107"></a>

## LZ4_compressHC_limitedOutput_withStateHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1218 · function

```
int LZ4_compressHC_limitedOutput_withStateHC(void * state,const char * src,char * dst,int srcSize,int maxDstSize)
```

AST · строки 1218–1218

```
1218 Возвращает LZ4_compress_HC_extStateHC (state, src, dst, srcSize, maxDstSize, 0)
```

<a id="sym-1189108"></a>

## LZ4_compressHC2_withStateHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1219 · function

```
int LZ4_compressHC2_withStateHC(void * state,const char * src,char * dst,int srcSize,int cLevel)
```

AST · строки 1219–1219

```
1219 Возвращает LZ4_compress_HC_extStateHC(state, src, dst, srcSize, LZ4_compressBound(srcSize), cLevel)
```

<a id="sym-1189109"></a>

## LZ4_compressHC2_limitedOutput_withStateHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1220 · function

```
int LZ4_compressHC2_limitedOutput_withStateHC(void * state,const char * src,char * dst,int srcSize,int maxDstSize,int cLevel)
```

Возвращает результат LZ4_compress_HC_extStateHC с аргументами state, src, dst, srcSize, maxDstSize, cLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1220–1220

```
1220 Возвращает LZ4_compress_HC_extStateHC(state, src, dst, srcSize, maxDstSize, cLevel)
```

<a id="sym-1189110"></a>

## LZ4_compressHC_continue

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1221 · function

```
int LZ4_compressHC_continue(LZ4_streamHC_t * ctx,const char * src,char * dst,int srcSize)
```

AST · строки 1221–1221

```
1221 Возвращает LZ4_compress_HC_continue (ctx, src, dst, srcSize, LZ4_compressBound(srcSize))
```

<a id="sym-1189111"></a>

## LZ4_compressHC_limitedOutput_continue

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1222 · function

```
int LZ4_compressHC_limitedOutput_continue(LZ4_streamHC_t * ctx,const char * src,char * dst,int srcSize,int maxDstSize)
```

AST · строки 1222–1222

```
1222 Возвращает LZ4_compress_HC_continue (ctx, src, dst, srcSize, maxDstSize)
```

<a id="sym-1189112"></a>

## LZ4_sizeofStreamStateHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1226 · function

```
int LZ4_sizeofStreamStateHC(void)
```

Возвращает результат sizeof с аргументами LZ4_streamHC_t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1226–1226

```
1226 Возвращает sizeof(LZ4_streamHC_t)
```

<a id="sym-1189113"></a>

## LZ4_resetStreamStateHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1230 · function

```
int LZ4_resetStreamStateHC(void * state,char * inputBuffer)
```

AST · строки 1230–1236

```
1232 Объявляет — LZ4_streamHC_t* const hc4 = LZ4_initStreamHC(state, sizeof(*hc4));
1233 Если (hc4 == NULL)
1233   Возвращает 1
1234 Вызывает LZ4HC_init_internal (&hc4->internal_donotuse, (const BYTE*)inputBuffer)
1235 Возвращает 0
```

<a id="sym-1189114"></a>

## LZ4_createHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1239 · function

```
void * LZ4_createHC(const char * inputBuffer)
```

AST · строки 1239–1245

```
1241 Объявляет — LZ4_streamHC_t* const hc4 = LZ4_createStreamHC();
1242 Если (hc4 == NULL)
1242   Возвращает NULL
1243 Вызывает LZ4HC_init_internal (&hc4->internal_donotuse, (const BYTE*)inputBuffer)
1244 Возвращает hc4
```

<a id="sym-1189115"></a>

## LZ4_freeHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1247 · function

```
int LZ4_freeHC(void * LZ4HC_Data)
```

AST · строки 1247–1252

```
1249 Если (!LZ4HC_Data)
1249   Возвращает 0
1250 Вызывает FREEMEM(LZ4HC_Data)
1251 Возвращает 0
```

<a id="sym-1189116"></a>

## LZ4_compressHC2_continue

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1255 · function

```
int LZ4_compressHC2_continue(void * LZ4HC_Data,const char * src,char * dst,int srcSize,int cLevel)
```

AST · строки 1255–1258

```
1257 Возвращает LZ4HC_compress_generic (&((LZ4_streamHC_t*)LZ4HC_Data)->internal_donotuse, src, dst, &srcSize, 0, cLevel, notLimited)
```

<a id="sym-1189117"></a>

## LZ4_compressHC2_limitedOutput_continue

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1260 · function

```
int LZ4_compressHC2_limitedOutput_continue(void * LZ4HC_Data,const char * src,char * dst,int srcSize,int dstCapacity,int cLevel)
```

AST · строки 1260–1263

```
1262 Возвращает LZ4HC_compress_generic (&((LZ4_streamHC_t*)LZ4HC_Data)->internal_donotuse, src, dst, &srcSize, dstCapacity, cLevel, limitedOutput)
```

<a id="sym-1189118"></a>

## LZ4_slideInputBufferHC

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1265 · function

```
char * LZ4_slideInputBufferHC(void * LZ4HC_Data)
```

AST · строки 1265–1272

```
1267 Объявляет — LZ4_streamHC_t* const ctx = (LZ4_streamHC_t*)LZ4HC_Data;
1268 Объявляет — const BYTE* bufferStart = ctx->internal_donotuse.prefixStart - ctx->internal_donotuse.dictLimit + ctx->internal_donotuse.lowLimit;
1269 Вызывает LZ4_resetStreamHC_fast(ctx, ctx->internal_donotuse.compressionLevel)
1271 Возвращает (char*)(uptrval)bufferStart
```

<a id="sym-1189119"></a>

## LZ4HC_literalsPrice

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1286 · function

```
LZ4_FORCE_INLINE int LZ4HC_literalsPrice(int const litlen)
```

AST · строки 1286–1293

```
1288 Объявляет — int price = litlen;
1289 Вызывает assert(litlen >= 0)
1290 Если (litlen >= (int)RUN_MASK)
1291   Обновляет price операцией += с 1 + ((litlen-(int)RUN_MASK) / 255)
1292 Возвращает price
```

<a id="sym-1189120"></a>

## LZ4HC_sequencePrice

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1297 · function

```
LZ4_FORCE_INLINE int LZ4HC_sequencePrice(int litlen,int mlen)
```

AST · строки 1297–1309

```
1299 Объявляет — int price = 1 + 2 ;
1300 Вызывает assert(litlen >= 0)
1301 Вызывает assert(mlen >= MINMATCH)
1303 Обновляет price операцией += с LZ4HC_literalsPrice(litlen)
1305 Если (mlen >= (int)(ML_MASK+MINMATCH))
1306   Обновляет price операцией += с 1 + ((mlen-(int)(ML_MASK+MINMATCH)) / 255)
1308 Возвращает price
```

<a id="sym-1189121"></a>

## LZ4HC_FindLongerMatch

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1318 · function

```
LZ4_FORCE_INLINE LZ4HC_match_t LZ4HC_FindLongerMatch(LZ4HC_CCtx_internal * const ctx,const BYTE * ip,const BYTE * const iHighLimit,int minLen,int nbSearches,const dictCtx_directive dict,const HCfavor_e favorDecSpeed)
```

AST · строки 1318–1337

```
1324 Объявляет — LZ4HC_match_t match = { 0 , 0 };
1325 Объявляет — const BYTE* matchPtr = NULL;
1329 Объявляет — int matchLength = LZ4HC_InsertAndGetWiderMatch(ctx, ip, ip, iHighLimit, minLen, &matchPtr, &ip, nbSearches, 1 /*patternAnalysis*/, 1 /*chainSwap*/, dict, favorDecSpeed);
1330 Если (matchLength <= minLen)
1330   Возвращает match
1331 Если (favorDecSpeed)
1332   Если ((matchLength>18) & (matchLength<=36))
1332     Записывает в matchLength значение 18
1334 Записывает в match.len значение matchLength
1335 Записывает в match.off значение (int)(ip-matchPtr)
1336 Возвращает match
```

<a id="sym-1189122"></a>

## LZ4HC_compress_optimal

Source/Runtime/Core/Private/Compression/lz4hc.cpp, строка 1340 · function

```
int LZ4HC_compress_optimal(LZ4HC_CCtx_internal * ctx,const char * const source,char * dst,int * srcSizePtr,int dstCapacity,int const nbSearches,size_t sufficient_len,const limitedOutput_directive limit,int const fullUpdate,const dictCtx_directive dict,const HCfavor_e favorDecSpeed)
```

AST с фрагментами · строки 1340–1641

```
1352 Объявляет — int retval = 0;
1353 Операция — #define TRAILING_LITERALS 3
1354 Ветка препроцессора — #if defined(LZ4HC_HEAPMODE) && LZ4HC_HEAPMODE==1
1355   Объявляет — LZ4HC_optimal_t* const opt = (LZ4HC_optimal_t*)ALLOC(sizeof(LZ4HC_optimal_t) * (LZ4_OPT_NUM + TRAILING_LITERALS));
1356   Ветка препроцессора — #else
1357     Объявляет — LZ4HC_optimal_t opt[LZ4_OPT_NUM + TRAILING_LITERALS];
1360 Объявляет — const BYTE* ip = (const BYTE*) source;
1361 Объявляет — const BYTE* anchor = ip;
1362 Объявляет — const BYTE* const iend = ip + *srcSizePtr;
1363 Объявляет — const BYTE* const mflimit = iend - MFLIMIT;
1364 Объявляет — const BYTE* const matchlimit = iend - LASTLITERALS;
1365 Объявляет — BYTE* op = (BYTE*) dst;
1366 Объявляет — BYTE* opSaved = (BYTE*) dst;
1367 Объявляет — BYTE* oend = op + dstCapacity;
1368 Объявляет — int ovml = MINMATCH;
1369 Объявляет — const BYTE* ovref = NULL;
1372 Ветка препроцессора — #if defined(LZ4HC_HEAPMODE) && LZ4HC_HEAPMODE==1
1373   Если (opt == NULL)
1373     Переходит к метке — goto _return_label;
1375 Вызывает DEBUGLOG(5, "LZ4HC_compress_optimal(dst=%p, dstCapa=%u)", dst, (unsigned)dstCapacity)
1376 Записывает в *srcSizePtr значение 0
1377 Если (limit == fillOutput)
1377   Обновляет oend операцией -= с LASTLITERALS
1378 Если (sufficient_len >= LZ4_OPT_NUM)
1378   Записывает в sufficient_len значение LZ4_OPT_NUM-1
1381 Цикл с условием — while (ip <= mflimit)
1382   Объявляет — int const llen = (int)(ip - anchor);
1383   Объявляет — int best_mlen, best_off;
1384   Объявляет — int cur, last_match_pos = 0;
1386   Объявляет — LZ4HC_match_t const firstMatch = LZ4HC_FindLongerMatch(ctx, ip, matchlimit, MINMATCH-1, nbSearches, dict, favorDecSpeed);
1387   Если (firstMatch.len==0)
1387     Операция — ip++
1387     Переходит к следующей итерации — continue;
1389   Если ((size_t)firstMatch.len > sufficient_len)
1391     Объявляет — int const firstML = firstMatch.len;
1392     Объявляет — const BYTE* const matchPos = ip - firstMatch.off;
1393     Записывает в opSaved значение op
1394     Если ( LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), firstML, matchPos, limit, oend) )
1395       Записывает в ovml значение firstML
1396       Записывает в ovref значение matchPos
1397       Переходит к метке — goto _dest_overflow;
1399     Переходит к следующей итерации — continue;
1403   Объявляет — int rPos;
1404   Цикл — for (rPos = 0 ; rPos < MINMATCH ; rPos++)
1405     Объявляет — int const cost = LZ4HC_literalsPrice(llen + rPos);
1406     Записывает в opt[rPos].mlen значение 1
1407     Записывает в opt[rPos].off значение 0
1408     Записывает в opt[rPos].litlen значение llen + rPos
1409     Записывает в opt[rPos].price значение cost
1410     Вызывает DEBUGLOG(7, "rPos:%3i => price:%3i (litlen=%i) -- initial setup", rPos, cost, opt[rPos].litlen)
1414   Объявляет — int mlen = MINMATCH;
1415   Объявляет — int const matchML = firstMatch.len;
1416   Объявляет — int const offset = firstMatch.off;
1417   Вызывает assert(matchML < LZ4_OPT_NUM)
1418   Цикл — for ( ; mlen <= matchML ; mlen++)
1419     Объявляет — int const cost = LZ4HC_sequencePrice(llen, mlen);
1420     Записывает в opt[mlen].mlen значение mlen
1421     Записывает в opt[mlen].off значение offset
1422     Записывает в opt[mlen].litlen значение llen
1423     Записывает в opt[mlen].price значение cost
1424     Вызывает DEBUGLOG(7, "rPos:%3i => price:%3i (matchlen=%i) -- initial setup", mlen, cost, mlen)
1427   Записывает в last_match_pos значение firstMatch.len
1428   Объявляет — int addLit;
1429   Цикл — for (addLit = 1; addLit <= TRAILING_LITERALS; addLit ++)
1430     Записывает в opt[last_match_pos+addLit].mlen значение 1
1431     Записывает в opt[last_match_pos+addLit].off значение 0
1432     Записывает в opt[last_match_pos+addLit].litlen значение addLit
1433     Записывает в opt[last_match_pos+addLit].price значение opt[last_match_pos].price + LZ4HC_literalsPrice(addLit)
1434     Вызывает DEBUGLOG(7, "rPos:%3i => price:%3i (litlen=%i) -- initial setup", last_match_pos+addLit, opt[last_match_pos+addLit].price, addLit)
1439   Цикл — for (cur = 1; cur < last_match_pos; cur++)
1440     Объявляет — const BYTE* const curPtr = ip + cur;
1441     Объявляет — LZ4HC_match_t newMatch;
1443     Если (curPtr > mflimit)
1443       Выходит из ближайшего цикла или switch — break;
1444     Вызывает DEBUGLOG(7, "rPos:%u[%u] vs [%u]%u", cur, opt[cur].price, opt[cur+1].price, cur+1)
1446     Если (fullUpdate)
1448       Если ( (opt[cur+1].price <= opt[cur].price) /* in some cases, next position has same cost, but cost rises sharply after, so a small match would still be beneficial */ && (opt[cur+MINMATCH].price < opt[cur].price + 3/*min seq price*/) )
1451         Переходит к следующей итерации — continue;
1452     Иначе
1454       Если (opt[cur+1].price <= opt[cur].price)
1454         Переходит к следующей итерации — continue;
1457     Вызывает DEBUGLOG(7, "search at rPos:%u", cur)
1458     Если (fullUpdate)
1459       Записывает в newMatch значение LZ4HC_FindLongerMatch(ctx, curPtr, matchlimit, MINMATCH-1, nbSearches, dict, favorDecSpeed)
1460     Иначе
1462       Записывает в newMatch значение LZ4HC_FindLongerMatch(ctx, curPtr, matchlimit, last_match_pos - cur, nbSearches, dict, favorDecSpeed)
1463     Если (!newMatch.len)
1463       Переходит к следующей итерации — continue;
1465     Если ( ((size_t)newMatch.len > sufficient_len) || (newMatch.len + cur >= LZ4_OPT_NUM) )
1468       Записывает в best_mlen значение newMatch.len
1469       Записывает в best_off значение newMatch.off
1470       Записывает в last_match_pos значение cur + 1
1471       Переходит к метке — goto encode;
1475     Объявляет — int const baseLitlen = opt[cur].litlen;
1476     Объявляет — int litlen;
1477     Цикл — for (litlen = 1; litlen < MINMATCH; litlen++)
1478       Объявляет — int const price = opt[cur].price - LZ4HC_literalsPrice(baseLitlen) + LZ4HC_literalsPrice(baseLitlen+litlen);
1479       Объявляет — int const pos = cur + litlen;
1480       Если (price < opt[pos].price)
1481         Записывает в opt[pos].mlen значение 1
1482         Записывает в opt[pos].off значение 0
1483         Записывает в opt[pos].litlen значение baseLitlen+litlen
1484         Записывает в opt[pos].price значение price
1485         Вызывает DEBUGLOG(7, "rPos:%3i => price:%3i (litlen=%i)", pos, price, opt[pos].litlen)
1490     Объявляет — int const matchML = newMatch.len;
1491     Объявляет — int ml = MINMATCH;
1493     Вызывает assert(cur + newMatch.len < LZ4_OPT_NUM)
1494     Цикл — for ( ; ml <= matchML ; ml++)
1495       Объявляет — int const pos = cur + ml;
1496       Объявляет — int const offset = newMatch.off;
1497       Объявляет — int price;
1498       Объявляет — int ll;
1499       Вызывает DEBUGLOG(7, "testing price rPos %i (last_match_pos=%i)", pos, last_match_pos)
1501       Если (opt[cur].mlen == 1)
1502         Записывает в ll значение opt[cur].litlen
1503         Записывает в price значение ((cur > ll) ? opt[cur - ll].price : 0) + LZ4HC_sequencePrice(ll, ml)
1505       Иначе
1506         Записывает в ll значение 0
1507         Записывает в price значение opt[cur].price + LZ4HC_sequencePrice(0, ml)
1510       Вызывает assert((U32)favorDecSpeed <= 1)
1511       Если (pos > last_match_pos+TRAILING_LITERALS || price <= opt[pos].price - (int)favorDecSpeed)
1513         Вызывает DEBUGLOG(7, "rPos:%3i => price:%3i (matchlen=%i)", pos, price, ml)
1515         Вызывает assert(pos < LZ4_OPT_NUM)
1516         Если ( (ml == matchML) /* last pos of last match */ && (last_match_pos < pos) )
1518           Записывает в last_match_pos значение pos
1519         Записывает в opt[pos].mlen значение ml
1520         Записывает в opt[pos].off значение offset
1521         Записывает в opt[pos].litlen значение ll
1522         Записывает в opt[pos].price значение price
1525     Объявляет — int addLit;
1526     Цикл — for (addLit = 1; addLit <= TRAILING_LITERALS; addLit ++)
1527       Записывает в opt[last_match_pos+addLit].mlen значение 1
1528       Записывает в opt[last_match_pos+addLit].off значение 0
1529       Записывает в opt[last_match_pos+addLit].litlen значение addLit
1530       Записывает в opt[last_match_pos+addLit].price значение opt[last_match_pos].price + LZ4HC_literalsPrice(addLit)
1531       Вызывает DEBUGLOG(7, "rPos:%3i => price:%3i (litlen=%i)", last_match_pos+addLit, opt[last_match_pos+addLit].price, addLit)
1535   Вызывает assert(last_match_pos < LZ4_OPT_NUM + TRAILING_LITERALS)
1536   Записывает в best_mlen значение opt[last_match_pos].mlen
1537   Записывает в best_off значение opt[last_match_pos].off
1538   Записывает в cur значение last_match_pos - best_mlen
1540   Операция — encode: /* cur, last_match_pos, best_mlen, best_off must be set */ assert(cur < LZ4_OPT_NUM);
1542   Вызывает assert(last_match_pos >= 1)
1543   Вызывает DEBUGLOG(6, "reverse traversal, looking for shortest path (last_match_pos=%i)", last_match_pos)
1544   Объявляет — int candidate_pos = cur;
1545   Объявляет — int selected_matchLength = best_mlen;
1546   Объявляет — int selected_offset = best_off;
1547   Цикл с условием — while (1)
1548     Объявляет — int const next_matchLength = opt[candidate_pos].mlen;
1549     Объявляет — int const next_offset = opt[candidate_pos].off;
1550     Вызывает DEBUGLOG(7, "pos %i: sequence length %i", candidate_pos, selected_matchLength)
1551     Записывает в opt[candidate_pos].mlen значение selected_matchLength
1552     Записывает в opt[candidate_pos].off значение selected_offset
1553     Записывает в selected_matchLength значение next_matchLength
1554     Записывает в selected_offset значение next_offset
1555     Если (next_matchLength > candidate_pos)
1555       Выходит из ближайшего цикла или switch — break;
1556     Вызывает assert(next_matchLength > 0)
1557     Обновляет candidate_pos операцией -= с next_matchLength
1561   Объявляет — int rPos = 0;
1562   Цикл с условием — while (rPos < last_match_pos)
1563     Объявляет — int const ml = opt[rPos].mlen;
1564     Объявляет — int const offset = opt[rPos].off;
1565     Если (ml == 1)
1565       Операция — ip++
1565       Операция — rPos++
1565       Переходит к следующей итерации — continue;
1566     Обновляет rPos операцией += с ml
1567     Вызывает assert(ml >= MINMATCH)
1568     Вызывает assert((offset >= 1) && (offset <= LZ4_DISTANCE_MAX))
1569     Записывает в opSaved значение op
1570     Если ( LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), ml, ip - offset, limit, oend) )
1571       Записывает в ovml значение ml
1572       Записывает в ovref значение ip - offset
1573       Переходит к метке — goto _dest_overflow;
1577 Операция — _last_literals: /* Encode Last Literals */ { size_t lastRunSize = (size_t)(iend - anchor); /* literals */ size_t llAdd = (lastRunSize + 255 - RUN_MASK) / 255; size_t const totalSize = 1 + llAdd + lastRunSize; if (limit == fillOutput) oend += LASTLITERALS; /* restore correct value */ if (limit && (op + totalSize > oend)) { if (limit == limitedOutput) { /* Check output limit */ retval = 0; goto _return_label; } /* adapt lastRunSize to fill 'dst' */ lastRunSize = (size_t)(oend - op) - 1 /*token*/; llAdd = (lastRunSize + 256 - RUN_MASK) / 256; lastRunSize -= llAdd; } DEBUGLOG(6, "Final literal run : %i literals", (int)lastRunSize); ip = anchor + lastRunSize; /* can be != iend if limit==fillOutput */ if (lastRunSize >= RUN_MASK) { size_t accumulator = lastRunSize - RUN_MASK; *op++ = (RUN_MASK << ML_BITS); for(; accumulator >= 255 ; accumulator -= 255) *op++ = 255; *op++ = (BYTE) accumulator; } else { *op++ = (BYTE)(lastRunSize << ML_BITS); } LZ4_memcpy(op, anchor, lastRunSize); op += lastRunSize; }
1609 Записывает в *srcSizePtr значение (int) (((const char*)ip) - source)
1610 Записывает в retval значение (int) ((char*)op-dst)
1611 Переходит к метке — goto _return_label;
1613 Операция — _dest_overflow: if (limit == fillOutput) { /* Assumption : ip, anchor, ovml and ovref must be set correctly */ size_t const ll = (size_t)(ip - anchor); size_t const ll_addbytes = (ll + 240) / 255; size_t const ll_totalCost = 1 + ll_addbytes + ll; BYTE* const maxLitPos = oend - 3; /* 2 for offset, 1 for token */ DEBUGLOG(6, "Last sequence overflowing (only %i bytes remaining)", (int)(oend-1-opSaved)); op = opSaved; /* restore correct out pointer */ if (op + ll_totalCost <= maxLitPos) { /* ll validated; now adjust match length */ size_t const bytesLeftForMl = (size_t)(maxLitPos - (op+ll_totalCost)); size_t const maxMlSize = MINMATCH + (ML_MASK-1) + (bytesLeftForMl * 255); assert(maxMlSize < INT_MAX); assert(ovml >= 0); if ((size_t)ovml > maxMlSize) ovml = (int)maxMlSize; if ((oend + LASTLITERALS) - (op + ll_totalCost + 2) - 1 + ovml >= MFLIMIT) { DEBUGLOG(6, "Space to end : %i + ml (%i)", (int)((oend + LASTLITERALS) - (op + ll_totalCost + 2) - 1), ovml); DEBUGLOG(6, "Before : ip = %p, anchor = %p", ip, anchor); LZ4HC_encodeSequence(UPDATABLE(ip, op, anchor), ovml, ovref, notLimited, oend); DEBUGLOG(6, "After : ip = %p, anchor = %p", ip, anchor); } } goto _last_literals; }
1636 Операция — _return_label:
1637 Ветка препроцессора — #if defined(LZ4HC_HEAPMODE) && LZ4HC_HEAPMODE==1
1638   Вызывает FREEMEM(opt)
1640 Возвращает retval
```

<a id="sym-1189123"></a>

## UE::Impl::FFixedTestRangeUnsigned::FFixedTestRangeUnsigned

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 37 · function

```
UE::Impl::FFixedTestRangeUnsigned::FFixedTestRangeUnsigned()
```

AST · строки 37–44

```
39 Объявляет — uint8 Count = 0;
40 Перебор — for (uint8& N : Numbers)
42   Записывает в N значение Count++
```

<a id="sym-1189124"></a>

## UE::Impl::FFixedTestRangeUnsigned::Num

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 45 · function

```
uint8 UE::Impl::FFixedTestRangeUnsigned::Num() const
```

Возвращает результат UE_ARRAY_COUNT с аргументами Numbers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает UE_ARRAY_COUNT(Numbers)
```

<a id="sym-1189125"></a>

## UE::Impl::FFixedTestRangeUnsigned::GetData

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 49 · function

```
const uint8 * UE::Impl::FFixedTestRangeUnsigned::GetData() const
```

AST · строки 49–52

```
51 Возвращает Numbers
```

<a id="sym-1189126"></a>

## FAlgosTestBase::FTestData::FTestData

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 70 · function

```
FAlgosTestBase::FTestData::FTestData(FString && InName,int32 InAge,bool bInRetired=false)
```

AST · строки 70–75

```
71 Инициализирует — : Name(MoveTemp(InName)) , Age(InAge) , bRetired(bInRetired)
74 Пустое тело функции.
```

<a id="sym-1189127"></a>

## FAlgosTestBase::operator ==

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 77 · function

```
bool FAlgosTestBase::operator ==(const FTestData & A,const FTestData & B)
```

AST · строки 77–80

```
79 Возвращает A.Name == B.Name && A.Age == B.Age && A.bRetired == B.bRetired
```

<a id="sym-1189128"></a>

## FAlgosTestBase::FTestData::IsTeenager

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 81 · function

```
bool FAlgosTestBase::FTestData::IsTeenager() const
```

AST · строки 81–84

```
83 Возвращает Age >= 13 && Age <= 19
```

<a id="sym-1189129"></a>

## FAlgosTestBase::FTestData::GetName

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 86 · function

```
FString FAlgosTestBase::FTestData::GetName() const
```

AST · строки 86–89

```
88 Возвращает Name
```

<a id="sym-1189130"></a>

## FAlgosTestBase::Initialize

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 96 · function

```
void FAlgosTestBase::Initialize()
```

AST · строки 96–106

```
98 Цикл — for (int i = 0; i < NumTestObjects; ++i)
100   Вызывает TestData.Add(i)
102 Цикл — for (int i = 0; i < NumTestObjects; ++i)
104   Вызывает TestData2.Add(FMath::Rand())
```

<a id="sym-1189131"></a>

## FAlgosTestBase::Cleanup

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 108 · function

```
void FAlgosTestBase::Cleanup()
```

AST · строки 108–112

```
110 Вызывает TestData2.Empty()
111 Вызывает TestData.Empty()
```

<a id="sym-1189132"></a>

## FAlgosTestBase::TestCopy

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 114 · function

```
void FAlgosTestBase::TestCopy()
```

AST · строки 114–131

```
116 Объявляет — TArray<int> TestArray;
118 Вызывает Algo::Copy(TestData, TestArray)
119 Вызывает check(TestArray == TestData)
121 Вызывает Algo::Copy(TestData2, TestArray)
122 Вызывает check(TestArray.Num() == NumTestObjects * 2)
123 Цикл — for (int i = 0; i < NumTestObjects; ++i)
125   Вызывает check(TestArray[i] == TestData[i])
127 Цикл — for (int i = 0; i < NumTestObjects; ++i)
129   Вызывает check(TestArray[i + NumTestObjects] == TestData2[i])
```

<a id="sym-1189133"></a>

## FAlgosTestBase::TestCopyIf

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 133 · function

```
void FAlgosTestBase::TestCopyIf()
```

AST с фрагментами · строки 133–167

```
135 Объявляет — TArray<int> TestArray;
137 Вызывает Algo::CopyIf(TestData, TestArray, [](int i) { return (i % 2) == 0; })
138 Объявляет — int j = 0;
139 Цикл — for (int i = 0; i < NumTestObjects; ++i)
141   Если (TestData[i] % 2 == 0)
143     Вызывает check(TestArray[j] == TestData[i])
144     Операция — ++j
148 Вызывает Algo::CopyIf(TestData2, TestArray, [](int i) { return (i % 2) == 0; })
149 Записывает в j значение 0
150 Цикл — for (int i = 0; i < NumTestObjects; ++i)
152   Если (TestData[i] % 2 == 0)
154     Вызывает check(TestArray[j] == TestData[i])
155     Операция — ++j
158 Цикл — for (int i = 0; i < NumTestObjects; ++i)
160   Если (TestData2[i] % 2 == 0)
162     Вызывает check(TestArray[j] == TestData2[i])
163     Операция — ++j
166 Вызывает check(j == TestArray.Num())
```

<a id="sym-1189134"></a>

## FAlgosTestBase::TestCopyIf::__anon05a040580202

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 137 · function

```
FAlgosTestBase::TestCopyIf::__anon05a040580202(int i)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Возвращает (i % 2) == 0
```

<a id="sym-1189135"></a>

## FAlgosTestBase::TestCopyIf::__anon05a040580302

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 148 · function

```
FAlgosTestBase::TestCopyIf::__anon05a040580302(int i)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — []
148 Возвращает (i % 2) == 0
```

<a id="sym-1189136"></a>

## FAlgosTestBase::TestTransform

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 169 · function

```
void FAlgosTestBase::TestTransform()
```

AST · строки 169–243

```
171 Объявляет — TArray<float> TestArray;
175 Вызывает Algo::Transform(TestData, TestArray, [](int i) { return FMath::DegreesToRadians((float)i); })
176 Вызывает check(TestArray.Num() == NumTestObjects)
177 Цикл — for (int i = 0; i < TestArray.Num(); ++i)
179   Вызывает check(TestArray[i] == FMath::DegreesToRadians((float)TestData[i]))
185 Вызывает Algo::Transform(TestData2, TestArray, [](int i) { return FMath::DegreesToRadians((float)i); })
186 Вызывает check(TestArray.Num() == NumTestObjects * 2)
187 Цикл — for (int i = 0; i < NumTestObjects; ++i)
189   Вызывает check(TestArray[i] == FMath::DegreesToRadians((float)TestData[i]))
191 Цикл — for (int i = 0; i < NumTestObjects; ++i)
193   Вызывает check(TestArray[i + NumTestObjects] == FMath::DegreesToRadians((float)TestData2[i]))
199 Объявляет — TArray<FString> Strings = { TEXT("Hello"), TEXT("this"), TEXT("is"), TEXT("a"), TEXT("projection"), TEXT("test") };
208 Объявляет — TArray<int32> Lengths;
209 Вызывает Algo::Transform(Strings, Lengths, &FString::Len)
210 Вызывает check(Lengths == TArray<int32>({ 5, 4, 2, 1, 10, 4 }))
215 Объявляет — TArray<FTestData> Data = { FTestData(TEXT("Alice"), 31), FTestData(TEXT("Bob"), 25), FTestData(TEXT("Charles"), 19), FTestData(TEXT("Donna"), 13) };
222 Объявляет — TArray<int32> Ages;
223 Вызывает Algo::Transform(Data, Ages, &FTestData::Age)
225 Вызывает check(Ages == TArray<int32>({ 31, 25, 19, 13 }))
230 Объявляет — TArray<TUniquePtr<FTestData>> Data;
231 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Elsa"), 61))
232 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Fred"), 11))
233 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Georgina"), 34))
234 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Henry"), 54))
235 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Ichabod"), 87))
237 Объявляет — TArray<FString> Names;
238 Вызывает Algo::Transform(Data, Names, &FTestData::Name)
240 Объявляет — TArray<FString> ExpectedNames = { TEXT("Elsa"), TEXT("Fred"), TEXT("Georgina"), TEXT("Henry"), TEXT("Ichabod") };
241 Вызывает check(Names == ExpectedNames)
```

<a id="sym-1189137"></a>

## FAlgosTestBase::TestTransform::__anon05a040580402

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 175 · function

```
FAlgosTestBase::TestTransform::__anon05a040580402(int i)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — []
175 Возвращает FMath::DegreesToRadians((float)i)
```

<a id="sym-1189138"></a>

## FAlgosTestBase::TestTransform::__anon05a040580502

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 185 · function

```
FAlgosTestBase::TestTransform::__anon05a040580502(int i)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — []
185 Возвращает FMath::DegreesToRadians((float)i)
```

<a id="sym-1189139"></a>

## FAlgosTestBase::TestTransformIf

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 245 · function

```
void FAlgosTestBase::TestTransformIf()
```

AST · строки 245–308

```
247 Объявляет — TArray<float> TestArray;
251 Вызывает Algo::TransformIf(TestData, TestArray, [](int i) { return (i % 2) == 0; }, [](int i) { return FMath::DegreesToRadians((float)i); })
252 Объявляет — int j = 0;
253 Цикл — for (int i = 0; i < NumTestObjects; ++i)
255   Если (TestData[i] % 2 == 0)
257     Вызывает check(TestArray[j] == FMath::DegreesToRadians((float)TestData[i]))
258     Операция — ++j
265 Вызывает Algo::TransformIf(TestData2, TestArray, [](int i) { return (i % 2) == 0; }, [](int i) { return FMath::DegreesToRadians((float)i); })
266 Объявляет — int j = 0;
267 Цикл — for (int i = 0; i < NumTestObjects; ++i)
269   Если (TestData[i] % 2 == 0)
271     Вызывает check(TestArray[j] == FMath::DegreesToRadians((float)TestData[i]))
272     Операция — ++j
275 Цикл — for (int i = 0; i < NumTestObjects; ++i)
277   Если (TestData2[i] % 2 == 0)
279     Вызывает check(TestArray[j] == FMath::DegreesToRadians((float)TestData2[i]))
280     Операция — ++j
283 Вызывает check(j == TestArray.Num())
286 Объявляет — TArray<TUniquePtr<FTestData>> Data;
287 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Jeff"), 15, false))
288 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Katrina"), 77, true))
289 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Lenny"), 29, false))
290 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Michelle"), 13, false))
291 Вызывает Data.Add(MakeUnique<FTestData>(TEXT("Nico"), 65, true))
295 Объявляет — TArray<FString> NamesOfRetired;
296 Вызывает Algo::TransformIf(Data, NamesOfRetired, &FTestData::bRetired, &FTestData::Name)
297 Объявляет — TArray<FString> ExpectedNamesOfRetired = { TEXT("Katrina"), TEXT("Nico") };
298 Вызывает check(NamesOfRetired == ExpectedNamesOfRetired)
303 Объявляет — TArray<FString> NamesOfTeenagers;
304 Вызывает Algo::TransformIf(Data, NamesOfTeenagers, &FTestData::IsTeenager, &FTestData::GetName)
305 Объявляет — TArray<FString> ExpectedNamesOfTeenagers = { TEXT("Jeff"), TEXT("Michelle") };
306 Вызывает check(NamesOfTeenagers == ExpectedNamesOfTeenagers)
```

<a id="sym-1189140"></a>

## FAlgosTestBase::TestTransformIf::__anon05a040580602

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 251 · function

```
FAlgosTestBase::TestTransformIf::__anon05a040580602(int i)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1189140)

<a id="sym-1189141"></a>

## FAlgosTestBase::TestTransformIf::__anon05a040580702

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 251 · function

```
FAlgosTestBase::TestTransformIf::__anon05a040580702(int i)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1189141)

<a id="sym-1189142"></a>

## FAlgosTestBase::TestTransformIf::__anon05a040580802

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 265 · function

```
FAlgosTestBase::TestTransformIf::__anon05a040580802(int i)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1189142)

<a id="sym-1189143"></a>

## FAlgosTestBase::TestTransformIf::__anon05a040580902

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 265 · function

```
FAlgosTestBase::TestTransformIf::__anon05a040580902(int i)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1189143)

<a id="sym-1189144"></a>

## FAlgosTestBase::TestBinarySearch

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 310 · function

```
void FAlgosTestBase::TestBinarySearch()
```

AST · строки 310–344

```
313 Объявляет — int StaticArray[] = { 2,4,6,6,6,8 };
315 Вызывает check(Algo::BinarySearch(StaticArray, 6) == 2)
316 Вызывает check(Algo::BinarySearch(StaticArray, 5) == INDEX_NONE)
317 Вызывает check(Algo::BinarySearchBy(StaticArray, 4, FIdentityFunctor()) == 1)
319 Вызывает check(Algo::LowerBound(StaticArray, 6) == 2)
320 Вызывает check(Algo::LowerBound(StaticArray, 5) == 2)
321 Вызывает check(Algo::UpperBound(StaticArray, 6) == 5)
322 Вызывает check(Algo::LowerBound(StaticArray, 7) == 5)
323 Вызывает check(Algo::LowerBound(StaticArray, 9) == 6)
324 Вызывает check(Algo::LowerBoundBy(StaticArray, 6, FIdentityFunctor()) == 2)
325 Вызывает check(Algo::UpperBoundBy(StaticArray, 6, FIdentityFunctor()) == 5)
328 Объявляет — TArray<int32> IntArray = { 2,2,4,4,6,6,6,8,8 };
330 Вызывает check(Algo::BinarySearch(IntArray, 6) == 4)
331 Вызывает check(Algo::BinarySearch(IntArray, 5) == INDEX_NONE)
332 Вызывает check(Algo::BinarySearchBy(IntArray, 4, FIdentityFunctor()) == 2)
334 Вызывает check(Algo::LowerBound(IntArray, 2) == 0)
335 Вызывает check(Algo::UpperBound(IntArray, 2) == 2)
336 Вызывает check(Algo::LowerBound(IntArray, 6) == 4)
337 Вызывает check(Algo::UpperBound(IntArray, 6) == 7)
338 Вызывает check(Algo::LowerBound(IntArray, 5) == 4)
339 Вызывает check(Algo::UpperBound(IntArray, 5) == 4)
340 Вызывает check(Algo::LowerBound(IntArray, 7) == 7)
341 Вызывает check(Algo::LowerBound(IntArray, 9) == 9)
342 Вызывает check(Algo::LowerBoundBy(IntArray, 6, FIdentityFunctor()) == 4)
343 Вызывает check(Algo::UpperBoundBy(IntArray, 6, FIdentityFunctor()) == 7)
```

<a id="sym-1189145"></a>

## FAlgosTestBase::TestIndexOf

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 346 · function

```
void FAlgosTestBase::TestIndexOf()
```

AST · строки 346–382

```
348 Объявляет — TArray<FTestData> Data = { FTestData(TEXT("Alice"), 31), FTestData(TEXT("Bob"), 25), FTestData(TEXT("Charles"), 19), FTestData(TEXT("Donna"), 13) };
355 Объявляет — int FixedArray[] = { 2,4,6,6,6,8 };
356 Вызывает check(Algo::IndexOf(FixedArray, 2) == 0)
357 Вызывает check(Algo::IndexOf(FixedArray, 6) == 2)
358 Вызывает check(Algo::IndexOf(FixedArray, 8) == 5)
359 Вызывает check(Algo::IndexOf(FixedArray, 0) == INDEX_NONE)
361 Вызывает check(Algo::IndexOf(Data, FTestData(TEXT("Alice"), 31)) == 0)
362 Вызывает check(Algo::IndexOf(Data, FTestData(TEXT("Alice"), 32)) == INDEX_NONE)
364 Вызывает check(Algo::IndexOfBy(Data, TEXT("Donna"), &FTestData::Name) == 3)
365 Вызывает check(Algo::IndexOfBy(Data, 19, &FTestData::Age) == 2)
366 Вызывает check(Algo::IndexOfBy(Data, 0, &FTestData::Age) == INDEX_NONE)
368 Объявляет — auto GetAge = [](const FTestData& In) { return In.Age; };
369 Вызывает check(Algo::IndexOfBy(Data, 19, GetAge) == 2)
370 Вызывает check(Algo::IndexOfBy(Data, 0, GetAge) == INDEX_NONE)
372 Вызывает check(Algo::IndexOfByPredicate(Data, [](const FTestData& In) { return In.Age < 25; }) == 2)
373 Вызывает check(Algo::IndexOfByPredicate(Data, [](const FTestData& In) { return In.Age > 19; }) == 0)
374 Вызывает check(Algo::IndexOfByPredicate(Data, [](const FTestData& In) { return In.Age > 31; }) == INDEX_NONE)
376 Объявляет — static const uint8 InvalidIndex = (uint8)-1;
377 Объявляет — UE::Impl::FFixedTestRangeUnsigned TestRange;
378 Вызывает check(Algo::IndexOf(TestRange, 25) == 25)
379 Вызывает check(Algo::IndexOf(TestRange, 254) == 254)
380 Вызывает check(Algo::IndexOf(TestRange, 255) == InvalidIndex)
381 Вызывает check(Algo::IndexOf(TestRange, 1024) == InvalidIndex)
```

<a id="sym-1189146"></a>

## FAlgosTestBase::TestIndexOf::__anon05a040580a02

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 368 · function

```
FAlgosTestBase::TestIndexOf::__anon05a040580a02(const FTestData& In)
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — []
368 Возвращает In.Age
```

<a id="sym-1189147"></a>

## FAlgosTestBase::TestIndexOf::__anon05a040580b02

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 372 · function

```
FAlgosTestBase::TestIndexOf::__anon05a040580b02(const FTestData& In)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — []
372 Возвращает In.Age < 25
```

<a id="sym-1189148"></a>

## FAlgosTestBase::TestIndexOf::__anon05a040580c02

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 373 · function

```
FAlgosTestBase::TestIndexOf::__anon05a040580c02(const FTestData& In)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — []
373 Возвращает In.Age > 19
```

<a id="sym-1189149"></a>

## FAlgosTestBase::TestIndexOf::__anon05a040580d02

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 374 · function

```
FAlgosTestBase::TestIndexOf::__anon05a040580d02(const FTestData& In)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — []
374 Возвращает In.Age > 31
```

<a id="sym-1189150"></a>

## FAlgosTestBase::TestHeapify

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 384 · function

```
void FAlgosTestBase::TestHeapify()
```

AST · строки 384–390

```
386 Объявляет — TArray<int> TestArray = TestData2;
387 Вызывает Algo::Heapify(TestArray)
389 Вызывает check(Algo::IsHeap(TestArray))
```

<a id="sym-1189151"></a>

## FAlgosTestBase::TestHeapSort

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 392 · function

```
void FAlgosTestBase::TestHeapSort()
```

AST · строки 392–400

```
394 Объявляет — TArray<int> TestArray = TestData2;
395 Вызывает Algo::HeapSort(TestArray)
397 Вызывает check(Algo::IsHeap(TestArray))
399 Вызывает check(Algo::IsSorted(TestArray))
```

<a id="sym-1189152"></a>

## FAlgosTestBase::TestIntroSort

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 402 · function

```
void FAlgosTestBase::TestIntroSort()
```

AST · строки 402–408

```
404 Объявляет — TArray<int> TestArray = TestData2;
405 Вызывает Algo::IntroSort(TestArray)
407 Вызывает check(Algo::IsSorted(TestArray))
```

<a id="sym-1189153"></a>

## FAlgosTestBase::TestSort

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 410 · function

```
void FAlgosTestBase::TestSort()
```

AST · строки 410–444

```
413 Объявляет — TArray<int> TestArray = TestData2;
414 Вызывает Algo::Sort(TestArray)
416 Вызывает check(Algo::IsSorted(TestArray))
419 Записывает в TestArray значение TestData2
421 Объявляет — TGreater<> Predicate;
422 Вызывает Algo::Sort(TestArray, Predicate)
424 Вызывает check(Algo::IsSorted(TestArray, Predicate))
427 Записывает в TestArray значение TestData2
429 Объявляет — auto Projection = [](int Val) -> int { return Val % 1000; // will sort using the last 3 digits only };
434 Вызывает Algo::SortBy(TestArray, Projection)
436 Вызывает check(Algo::IsSortedBy(TestArray, Projection))
439 Записывает в TestArray значение TestData2
441 Вызывает Algo::SortBy(TestArray, Projection, Predicate)
443 Вызывает check(Algo::IsSortedBy(TestArray, Projection, Predicate))
```

<a id="sym-1189154"></a>

## FAlgosTestBase::TestSort::__anon05a040580e02

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 430 · function

```
int FAlgosTestBase::TestSort::__anon05a040580e02(int Val)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — []
431 Возвращает Val % 1000
```

<a id="sym-1189155"></a>

## FAlgosTestBase::TestEditDistance

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 446 · function

```
void FAlgosTestBase::TestEditDistance()
```

AST · строки 446–510

```
448 Операция — struct FEditDistanceTestData { const TCHAR* A; const TCHAR* B; ESearchCase::Type SearchCase; int32 ExpectedResultDistance; }
456 Объявляет — const FEditDistanceTestData EditDistanceTests[] = { //Empty tests { TEXT(""), TEXT("Saturday"), ESearchCase::CaseSensitive, 8 }, { TEXT(""), TEXT("Saturday"), ESearchCase::IgnoreCase, 8 }, { TEXT("Saturday"), TEXT(""), ESearchCase::CaseSensitive, 8 }, { TEXT("Saturday"), TEXT(""), ESearchCase::IgnoreCase, 8 }, //One letter tests { TEXT("a"), TEXT("a"), ESearchCase::CaseSensitive, 0 }, { TEXT("a"), TEXT("b"), ESearchCase::CaseSensitive, 1 }, //Equal tests { TEXT("Saturday"), TEXT("Saturday"), ESearchCase::CaseSensitive, 0 }, { TEXT("Saturday"), TEXT("Saturday"), ESearchCase::IgnoreCase, 0 }, //Simple casing test { TEXT("Saturday"), TEXT("saturday"), ESearchCase::CaseSensitive, 1 }, { TEXT("Saturday"), TEXT("saturday"), ESearchCase::IgnoreCase, 0 }, { TEXT("saturday"), TEXT("Saturday"), ESearchCase::CaseSensitive, 1 }, { TEXT("saturday"), TEXT("Saturday"), ESearchCase::IgnoreCase, 0 }, { TEXT("SaturdaY"), TEXT("saturday"), ESearchCase::CaseSensitive, 2 }, { TEXT("SaturdaY"), TEXT("saturday"), ESearchCase::IgnoreCase, 0 }, { TEXT("saturdaY"), TEXT("Saturday"), ESearchCase::CaseSensitive, 2 }, { TEXT("saturdaY"), TEXT("Saturday"), ESearchCase::IgnoreCase, 0 }, { TEXT("SATURDAY"), TEXT("saturday"), ESearchCase::CaseSensitive, 8 }, { TEXT("SATURDAY"), TEXT("saturday"), ESearchCase::IgnoreCase, 0 }, //First char diff { TEXT("Saturday"), TEXT("baturday"), ESearchCase::CaseSensitive, 1 }, { TEXT("Saturday"), TEXT("baturday"), ESearchCase::IgnoreCase, 1 }, //Last char diff { TEXT("Saturday"), TEXT("Saturdai"), ESearchCase::CaseSensitive, 1 }, { TEXT("Saturday"), TEXT("Saturdai"), ESearchCase::IgnoreCase, 1 }, //Middle char diff { TEXT("Satyrday"), TEXT("Saturday"), ESearchCase::CaseSensitive, 1 }, { TEXT("Satyrday"), TEXT("Saturday"), ESearchCase::IgnoreCase, 1 }, //Real cases { TEXT("Copy_Body"), TEXT("Body"), ESearchCase::CaseSensitive, 5 }, { TEXT("Copy_Body"), TEXT("Body"), ESearchCase::IgnoreCase, 5 }, { TEXT("copy_Body"), TEXT("Paste_Body"), ESearchCase::CaseSensitive, 5 }, { TEXT("copy_Body"), TEXT("Paste_Body"), ESearchCase::IgnoreCase, 5 }, { TEXT("legs"), TEXT("Legs_1"), ESearchCase::CaseSensitive, 3 }, { TEXT("legs"), TEXT("Legs_1"), ESearchCase::IgnoreCase, 2 }, { TEXT("arms"), TEXT("Arms"), ESearchCase::CaseSensitive, 1 }, { TEXT("arms"), TEXT("Arms"), ESearchCase::IgnoreCase, 0 }, { TEXT("Saturday"), TEXT("Sunday"), ESearchCase::CaseSensitive, 3 }, { TEXT("Saturday"), TEXT("Sunday"), ESearchCase::IgnoreCase, 3 }, { TEXT("Saturday"), TEXT("suNday"), ESearchCase::CaseSensitive, 4 }, { TEXT("Saturday"), TEXT("suNday"), ESearchCase::IgnoreCase, 3 }, { TEXT("Saturday"), TEXT("sUnday"), ESearchCase::CaseSensitive, 5 }, { TEXT("Saturday"), TEXT("sUnday"), ESearchCase::IgnoreCase, 3 }, };
506 Перебор — for (const FEditDistanceTestData& Test : EditDistanceTests)
508   Вызывает RunEditDistanceTest(Test.A, Test.B, Test.SearchCase, Test.ExpectedResultDistance)
```

<a id="sym-1189156"></a>

## FAlgosTestBase::RunEditDistanceTest

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 512 · function

```
void FAlgosTestBase::RunEditDistanceTest(const FString & A,const FString & B,const ESearchCase::Type SearchCase,const int32 ExpectedResultDistance)
```

AST · строки 512–530

```
515 Объявляет — int32 ResultDistance = MAX_int32;
516 Если (SearchCase == ESearchCase::IgnoreCase)
518   Записывает в ResultDistance значение Algo::LevenshteinDistance(A.ToLower(), B.ToLower())
520 Иначе
522   Записывает в ResultDistance значение Algo::LevenshteinDistance(A, B)
525 Если (ResultDistance != ExpectedResultDistance)
527   Объявляет — FString SearchCaseStr = SearchCase == ESearchCase::CaseSensitive ? TEXT("CaseSensitive") : TEXT("IgnoreCase");
528   Вызывает AddError(FString::Printf(TEXT("Algo::EditDistance return the wrong distance between 2 string (A '%s', B '%s', case '%s', result '%d', expected '%d')."), *A, *B, *SearchCaseStr, ResultDistance, ExpectedResultDistance))
```

<a id="sym-1189157"></a>

## FAlgosTestBase::TestEditDistanceArray

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 532 · function

```
void FAlgosTestBase::TestEditDistanceArray()
```

AST · строки 532–563

```
534 Операция — struct FEditDistanceArrayTestData { const TCHAR* ArrayDescriptionA; const TCHAR* ArrayDescriptionB; TArray<int32> A; TArray<int32> B; int32 ExpectedResultDistance; }
543 Объявляет — const FEditDistanceArrayTestData EditDistanceArrayTests[] = { //Identical array { TEXT("{1, 2, 3, 4}"), TEXT("{1, 2, 3, 4}"), {1, 2, 3, 4}, {1, 2, 3, 4}, 0 }, //1 difference { TEXT("{1, 2, 3, 4}"), TEXT("{1, 2, 3, 10}"), {1, 2, 3, 4}, {1, 2, 3, 10}, 1 }, //1 character less { TEXT("{1, 2, 3, 4}"), TEXT("{1, 2, 3}"), {1, 2, 3, 4}, {1, 2, 3}, 1 }, //1 character more { TEXT("{1, 2, 3, 4}"), TEXT("{1, 2, 3, 4, 5}"), {1, 2, 3, 4}, {1, 2, 3, 4, 5}, 1 }, //2 character more { TEXT("{1, 2, 3, 4}"), TEXT("{1, 2, 3, 4, 5, 6}"), {1, 2, 3, 4}, {1, 2, 3, 4, 5, 6}, 2 }, //B string empty { TEXT("{1, 2, 3, 4}"), TEXT("{}"), {1, 2, 3, 4}, {}, 4 }, };
559 Перебор — for (const FEditDistanceArrayTestData& Test : EditDistanceArrayTests)
561   Вызывает RunEditDistanceTestArray(Test.ArrayDescriptionA, Test.ArrayDescriptionB, Test.A, Test.B, Test.ExpectedResultDistance)
```

<a id="sym-1189158"></a>

## FAlgosTestBase::RunEditDistanceTestArray

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 565 · function

```
void FAlgosTestBase::RunEditDistanceTestArray(const FString & ArrayDescriptionA,const FString & ArrayDescriptionB,const TArray<int32> & A,const TArray<int32> & B,const int32 ExpectedResultDistance)
```

AST · строки 565–574

```
568 Объявляет — int32 ResultDistance = Algo::LevenshteinDistance(A, B);
570 Если (ResultDistance != ExpectedResultDistance)
572   Вызывает AddError(FString::Printf(TEXT("Algo::EditDistance return the wrong distance between 2 array (A '%s', B '%s', result '%d', expected '%d')."), *ArrayDescriptionA, *ArrayDescriptionB, ResultDistance, ExpectedResultDistance))
```

<a id="sym-1189159"></a>

## FAlgosTestBase::TestIncludes

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 576 · function

```
void FAlgosTestBase::TestIncludes()
```

AST · строки 576–687

```
580 Объявляет — constexpr int32 FixedArrayA[] = { 1, 2, 3, 4, 5 };
581 Объявляет — constexpr int32 FixedArrayB[] = { 1, 3, 4 };
582 Объявляет — constexpr int32 FixedArrayC[] = { 5, 4, 3, 2, 1 };
583 Объявляет — constexpr int32 FixedArrayD[] = { 4, 3, 1 };
584 Объявляет — const TArrayView<int32> Empty;
587 Вызывает check(Algo::Includes(FixedArrayA, FixedArrayA))
589 Вызывает check(Algo::Includes(FixedArrayA, FixedArrayB))
591 Вызывает check(Algo::Includes(FixedArrayA, Empty))
593 Вызывает check(Algo::Includes(Empty, Empty))
595 Вызывает check(!Algo::Includes(Empty, FixedArrayA))
597 Вызывает check(!Algo::Includes(FixedArrayB, FixedArrayA))
599 Вызывает check(!Algo::Includes(FixedArrayC, FixedArrayB))
601 Вызывает check(!Algo::Includes(FixedArrayA, FixedArrayD))
604 Вызывает check(Algo::Includes(FixedArrayC, FixedArrayC, TGreater<>()))
606 Вызывает check(Algo::Includes(FixedArrayC, FixedArrayD, TGreater<>()))
608 Вызывает check(Algo::Includes(FixedArrayC, Empty, TGreater<>()))
610 Вызывает check(Algo::Includes(Empty, Empty, TGreater<>()))
612 Вызывает check(!Algo::Includes(Empty, FixedArrayC, TGreater<>()))
614 Вызывает check(!Algo::Includes(FixedArrayD, FixedArrayC, TGreater<>()))
616 Вызывает check(!Algo::Includes(FixedArrayA, FixedArrayD, TGreater<>()))
618 Вызывает check(!Algo::Includes(FixedArrayC, FixedArrayB, TGreater<>()))
623 Объявляет — TArray<FTestData> DynamicArrayA = { FTestData(TEXT("1"), 1), FTestData(TEXT("2"), 2), FTestData(TEXT("3"), 3), FTestData(TEXT("4"), 4), FTestData(TEXT("5"), 5) };
631 Объявляет — TArray<FTestData> DynamicArrayB = { FTestData(TEXT("1"), 1), FTestData(TEXT("3"), 3), FTestData(TEXT("4"), 4) };
637 Объявляет — TArray<FTestData> DynamicArrayC = { FTestData(TEXT("5"), 5), FTestData(TEXT("4"), 4), FTestData(TEXT("3"), 3), FTestData(TEXT("2"), 2), FTestData(TEXT("1"), 1) };
645 Объявляет — TArray<FTestData> DynamicArrayD = { FTestData(TEXT("4"), 4), FTestData(TEXT("3"), 3), FTestData(TEXT("1"), 1) };
651 Объявляет — const TArrayView<FTestData> Empty;
654 Вызывает check(Algo::IncludesBy(DynamicArrayA, DynamicArrayA, &FTestData::Name))
656 Вызывает check(Algo::IncludesBy(DynamicArrayA, DynamicArrayB, &FTestData::Name))
658 Вызывает check(Algo::IncludesBy(DynamicArrayA, Empty, &FTestData::Name))
660 Вызывает check(Algo::IncludesBy(Empty, Empty, &FTestData::Name))
662 Вызывает check(!Algo::IncludesBy(Empty, DynamicArrayA, &FTestData::Name))
664 Вызывает check(!Algo::IncludesBy(DynamicArrayB, DynamicArrayA, &FTestData::Name))
666 Вызывает check(!Algo::IncludesBy(DynamicArrayC, DynamicArrayB, &FTestData::Name))
668 Вызывает check(!Algo::IncludesBy(DynamicArrayA, DynamicArrayD, &FTestData::Name))
671 Вызывает check(Algo::IncludesBy(DynamicArrayC, DynamicArrayC, &FTestData::Name, TGreater<>()))
673 Вызывает check(Algo::IncludesBy(DynamicArrayC, DynamicArrayD, &FTestData::Name, TGreater<>()))
675 Вызывает check(Algo::IncludesBy(DynamicArrayC, Empty, &FTestData::Name, TGreater<>()))
677 Вызывает check(Algo::IncludesBy(Empty, Empty, &FTestData::Name, TGreater<>()))
679 Вызывает check(!Algo::IncludesBy(Empty, DynamicArrayC, &FTestData::Name, TGreater<>()))
681 Вызывает check(!Algo::IncludesBy(DynamicArrayD, DynamicArrayC, &FTestData::Name, TGreater<>()))
683 Вызывает check(!Algo::IncludesBy(DynamicArrayA, DynamicArrayD, &FTestData::Name, TGreater<>()))
685 Вызывает check(!Algo::IncludesBy(DynamicArrayC, DynamicArrayB, &FTestData::Name, TGreater<>()))
```

<a id="sym-1189160"></a>

## FAlgosTestBase::TestMismatch

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 689 · function

```
void FAlgosTestBase::TestMismatch()
```

AST · строки 689–812

```
692 Объявляет — TArray<int32> Empty;
693 Объявляет — TArray<int32> DataA = { 1, 2, 3, 4, 5, 6 };
694 Объявляет — TArray<int32> DataB = { 1, 2, 3, 7, 8, 9 };
695 Объявляет — TArray<int32> DataC = { 1, 2, 3, 4, 5, 6, 7, 8, 9 };
698 Вызывает check(Algo::Mismatch(Empty, Empty) == 0)
699 Вызывает check(Algo::Mismatch(Empty, DataA) == 0)
700 Вызывает check(Algo::Mismatch(DataA, Empty) == 0)
703 Вызывает check(Algo::Mismatch(DataA, DataB) == 3)
704 Вызывает check(Algo::Mismatch(DataB, DataA) == 3)
707 Вызывает check(Algo::Mismatch(DataA, DataA) == 6)
708 Вызывает check(Algo::Mismatch(DataB, DataB) == 6)
709 Вызывает check(Algo::Mismatch(DataC, DataC) == 9)
712 Вызывает check(Algo::Mismatch(DataA, DataC) == 6)
713 Вызывает check(Algo::Mismatch(DataC, DataA) == 6)
717 Объявляет — auto CompareCaseInsensitive = [](TCHAR Lhs, TCHAR Rhs) { return FChar::ToUpper(Lhs) == FChar::ToUpper(Rhs); };
722 Объявляет — FString Empty;
723 Объявляет — FString DataA = "HeLlO wOrLd";
724 Объявляет — FString DataB = "HELLO GOODBYE";
725 Объявляет — FString DataC = "hello";
728 Вызывает check(Algo::Mismatch(Empty, Empty, CompareCaseInsensitive) == 0)
729 Вызывает check(Algo::Mismatch(Empty, DataA, CompareCaseInsensitive) == 0)
730 Вызывает check(Algo::Mismatch(DataA, Empty, CompareCaseInsensitive) == 0)
733 Вызывает check(Algo::Mismatch(DataA, DataB, CompareCaseInsensitive) == 6)
734 Вызывает check(Algo::Mismatch(DataB, DataA, CompareCaseInsensitive) == 6)
737 Вызывает check(Algo::Mismatch(DataA, DataA, CompareCaseInsensitive) == 11)
738 Вызывает check(Algo::Mismatch(DataB, DataB, CompareCaseInsensitive) == 13)
739 Вызывает check(Algo::Mismatch(DataC, DataC, CompareCaseInsensitive) == 5)
742 Вызывает check(Algo::Mismatch(DataA, DataC, CompareCaseInsensitive) == 5)
743 Вызывает check(Algo::Mismatch(DataC, DataA, CompareCaseInsensitive) == 5)
744 Вызывает check(Algo::Mismatch(DataB, DataC, CompareCaseInsensitive) == 5)
745 Вызывает check(Algo::Mismatch(DataC, DataB, CompareCaseInsensitive) == 5)
749 Объявляет — auto Square = [](int32 Val) { return Val * Val; };
754 Объявляет — TArray<int32> Empty;
755 Объявляет — TArray<int32> DataA = { 1, 2, 3, 4, 5, 6 };
756 Объявляет — TArray<int32> DataB = { -1, -2, -3, -7, -8, -9 };
757 Объявляет — TArray<int32> DataC = { 1, -2, 3, -4, 5, -6, 7, -8, 9 };
760 Вызывает check(Algo::MismatchBy(Empty, Empty, Square) == 0)
761 Вызывает check(Algo::MismatchBy(Empty, DataA, Square) == 0)
762 Вызывает check(Algo::MismatchBy(DataA, Empty, Square) == 0)
765 Вызывает check(Algo::MismatchBy(DataA, DataB, Square) == 3)
766 Вызывает check(Algo::MismatchBy(DataB, DataA, Square) == 3)
769 Вызывает check(Algo::MismatchBy(DataA, DataA, Square) == 6)
770 Вызывает check(Algo::MismatchBy(DataB, DataB, Square) == 6)
771 Вызывает check(Algo::MismatchBy(DataC, DataC, Square) == 9)
774 Вызывает check(Algo::MismatchBy(DataA, DataC, Square) == 6)
775 Вызывает check(Algo::MismatchBy(DataC, DataA, Square) == 6)
779 Операция — struct FStringWrapper { FString Str; }
784 Объявляет — auto CompareCaseInsensitive = [](const FString& Lhs, const FString& Rhs) { return Lhs.Equals(Rhs, ESearchCase::IgnoreCase); };
789 Объявляет — TArray<FStringWrapper> Empty;
790 Объявляет — TArray<FStringWrapper> DataA = { { TEXT("Class") }, { TEXT("Struct") }, { TEXT("Enum") }, { TEXT("Float") }, { TEXT("Int") }, { TEXT("Char") } };
791 Объявляет — TArray<FStringWrapper> DataB = { { TEXT("class") }, { TEXT("struct") }, { TEXT("enum") }, { TEXT("public") }, { TEXT("protected") }, { TEXT("private") } };
792 Объявляет — TArray<FStringWrapper> DataC = { { TEXT("CLASS") }, { TEXT("STRUCT") }, { TEXT("ENUM") }, { TEXT("FLOAT") }, { TEXT("INT") }, { TEXT("CHAR") }, { TEXT("PUBLIC") }, { TEXT("PROTECTED") }, { TEXT("PRIVATE") } };
795 Вызывает check(Algo::MismatchBy(Empty, Empty, &FStringWrapper::Str, CompareCaseInsensitive) == 0)
796 Вызывает check(Algo::MismatchBy(Empty, DataA, &FStringWrapper::Str, CompareCaseInsensitive) == 0)
797 Вызывает check(Algo::MismatchBy(DataA, Empty, &FStringWrapper::Str, CompareCaseInsensitive) == 0)
800 Вызывает check(Algo::MismatchBy(DataA, DataB, &FStringWrapper::Str, CompareCaseInsensitive) == 3)
801 Вызывает check(Algo::MismatchBy(DataB, DataA, &FStringWrapper::Str, CompareCaseInsensitive) == 3)
804 Вызывает check(Algo::MismatchBy(DataA, DataA, &FStringWrapper::Str, CompareCaseInsensitive) == 6)
805 Вызывает check(Algo::MismatchBy(DataB, DataB, &FStringWrapper::Str, CompareCaseInsensitive) == 6)
806 Вызывает check(Algo::MismatchBy(DataC, DataC, &FStringWrapper::Str, CompareCaseInsensitive) == 9)
809 Вызывает check(Algo::MismatchBy(DataA, DataC, &FStringWrapper::Str, CompareCaseInsensitive) == 6)
810 Вызывает check(Algo::MismatchBy(DataC, DataA, &FStringWrapper::Str, CompareCaseInsensitive) == 6)
```

<a id="sym-1189161"></a>

## FAlgosTestBase::TestMismatch::__anon05a040580f02

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 718 · function

```
FAlgosTestBase::TestMismatch::__anon05a040580f02(TCHAR Lhs, TCHAR Rhs)
```

Лямбда AST · строки 718–720

```
717 Захват лямбды — []
719 Возвращает FChar::ToUpper(Lhs) == FChar::ToUpper(Rhs)
```

<a id="sym-1189162"></a>

## FAlgosTestBase::TestMismatch::__anon05a040581002

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 750 · function

```
FAlgosTestBase::TestMismatch::__anon05a040581002(int32 Val)
```

Лямбда AST · строки 750–752

```
749 Захват лямбды — []
751 Возвращает Val * Val
```

<a id="sym-1189163"></a>

## FAlgosTestBase::TestMismatch::__anon05a040581102

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 785 · function

```
FAlgosTestBase::TestMismatch::__anon05a040581102(const FString& Lhs, const FString& Rhs)
```

Лямбда AST · строки 785–787

```
784 Захват лямбды — []
786 Возвращает Lhs.Equals(Rhs, ESearchCase::IgnoreCase)
```

<a id="sym-1189164"></a>

## FAlgosTestBase::TestRemoveIf

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 814 · function

```
void FAlgosTestBase::TestRemoveIf()
```

AST · строки 814–925

```
816 Операция — struct FStringWrapper { FString Str; bool bMovedFrom = false; mutable bool bPredicateInvoked = false; FStringWrapper(FString&& InStr) : Str(MoveTemp(InStr)) { } ~FStringWrapper() = default; // These shouldn't be called FStringWrapper(FStringWrapper&&) = delete; FStringWrapper(const FStringWrapper&) = delete; bool operator=(const FStringWrapper&) = delete; FStringWrapper& operator=(FStringWrapper&& Rhs) { checkf(!Rhs.bMovedFrom, TEXT("Algo::RemoveIf - attempting to move a moved-from object")); Str = MoveTemp(Rhs.Str); bMovedFrom = false; Rhs.bMovedFrom = true; return *this; } }
843 Объявляет — auto Test = [](std::initializer_list<const ANSICHAR*> Input, std::initializer_list<const ANSICHAR*> ExpectedResult) { { TArray<FStringWrapper> TestArray; for (const ANSICHAR* InputStr : Input) { TestArray.Emplace(InputStr); } int32 NumCalls = 0; auto ShouldRemove = [&NumCalls](const FStringWrapper& Wrapper) { ++NumCalls; checkf(!Wrapper.bPredicateInvoked, TEXT("Algo::RemoveIf - running predicate on the same object multiple times")); Wrapper.bPredicateInvoked = true; return Wrapper.Str.StartsWith(TEXT("Remove-")); }; int32 Result = Algo::RemoveIf(TestArray, ShouldRemove); checkf(NumCalls == Input.size(), TEXT("Algo::RemoveIf - expected predicate to be run %d times, got %d"), (int32)Input.size(), NumCalls); checkf(Result == ExpectedResult.size(), TEXT("Algo::RemoveIf - expected %d elements to be kept, got %d"), (int32)ExpectedResult.size(), Result); checkf(Algo::AllOf(TestArray, &FStringWrapper::bPredicateInvoked), TEXT("Algo::RemoveIf - expected predicate to be run over all elements but found one that was not")); TestArray.RemoveAt(Result, TestArray.Num() - Result, EAllowShrinking::No); checkf(Algo::NoneOf(TestArray, &FStringWrapper::bMovedFrom), TEXT("Algo::RemoveIf - found non-removed element in a moved-from state")); checkf(Algo::AllOf(ExpectedResult, [&TestArray](const ANSICHAR* ExpectedStr){ return Algo::ContainsBy(TestArray, ExpectedStr, &FStringWrapper::Str); }), TEXT("Algo::RemoveIf - actual result does not match expected result")); } { TArray<FStringWrapper> TestArray; for (const ANSICHAR* InputStr : Input) { TestArray.Emplace(InputStr); } int32 NumCalls = 0; auto ShouldRemove = [&NumCalls](const FStringWrapper& Wrapper) { ++NumCalls; checkf(!Wrapper.bPredicateInvoked, TEXT("Algo::StableRemoveIf - running predicate on the same object multiple times")); Wrapper.bPredicateInvoked = true; return Wrapper.Str.StartsWith(TEXT("Remove-")); }; int32 Result = Algo::StableRemoveIf(TestArray, ShouldRemove); checkf(NumCalls == Input.size(), TEXT("Algo::StableRemoveIf - expected predicate to be run %d times, got %d"), (int32)Input.size(), NumCalls); checkf(Result == ExpectedResult.size(), TEXT("Algo::StableRemoveIf - expected %d elements to be kept, got %d"), (int32)ExpectedResult.size(), Result); checkf(Algo::AllOf(TestArray, &FStringWrapper::bPredicateInvoked), TEXT("Algo::StableRemoveIf - expected predicate to be run over all elements but found one that was not")); TestArray.RemoveAt(Result, TestArray.Num() - Result, EAllowShrinking::No); checkf(Algo::NoneOf(TestArray, &FStringWrapper::bMovedFrom), TEXT("Algo::StableRemoveIf - found non-removed element in a moved-from state")); checkf(Algo::Compare(TestArray, ExpectedResult, [](const FStringWrapper& Lhs, const ANSICHAR* Rhs){ return Lhs.Str == Rhs; }), TEXT("Algo::StableRemoveIf - actual result does not match expected result")); } };
903 Вызывает Test({}, {})
906 Вызывает Test({ "1", "2", "3", "4" }, { "1", "2", "3", "4" })
909 Вызывает Test({ "Remove-1", "Remove-2", "Remove-3", "Remove-4" }, {})
912 Вызывает Test({ "Remove-1", "2", "3", "4" }, { "2", "3", "4" })
915 Вызывает Test({ "1", "Remove-2", "Remove-3", "Remove-4" }, { "1" })
918 Вызывает Test({ "1", "2", "3", "Remove-4" }, { "1", "2", "3" })
921 Вызывает Test({ "Remove-1", "Remove-2", "Remove-3", "4" }, { "4" })
924 Вызывает Test({ "Remove-1", "2", "3", "4", "Remove-5", "Remove-6", "7", "Remove-8", "9" }, { "2", "3", "4", "7", "9" })
```

<a id="sym-1189165"></a>

## FAlgosTestBase::TestRemoveIf::FStringWrapper::FStringWrapper

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 822 · function

```
FAlgosTestBase::TestRemoveIf::FStringWrapper::FStringWrapper(FString && InStr)
```

AST · строки 822–825

```
823 Инициализирует — : Str(MoveTemp(InStr))
824 Пустое тело функции.
```

<a id="sym-1189166"></a>

## FAlgosTestBase::TestRemoveIf::FStringWrapper::~FStringWrapper

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 826 · prototype

```
FAlgosTestBase::TestRemoveIf::FStringWrapper::~FStringWrapper()
```

Явное объявление · строки 826–826

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1189167"></a>

## FAlgosTestBase::TestRemoveIf::FStringWrapper::FStringWrapper

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 829 · prototype

```
FAlgosTestBase::TestRemoveIf::FStringWrapper::FStringWrapper(FStringWrapper &&)
```

Явное объявление · строки 829–829

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1189168"></a>

## FAlgosTestBase::TestRemoveIf::FStringWrapper::FStringWrapper

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 830 · prototype

```
FAlgosTestBase::TestRemoveIf::FStringWrapper::FStringWrapper(const FStringWrapper &)
```

Явное объявление · строки 830–830

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1189169"></a>

## FAlgosTestBase::TestRemoveIf::FStringWrapper::operator =

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 831 · prototype

```
bool FAlgosTestBase::TestRemoveIf::FStringWrapper::operator =(const FStringWrapper &)
```

Явное объявление · строки 831–831

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1189170"></a>

## FAlgosTestBase::TestRemoveIf::FStringWrapper::operator =

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 833 · function

```
FStringWrapper & FAlgosTestBase::TestRemoveIf::FStringWrapper::operator =(FStringWrapper && Rhs)
```

Границы Ctags · строки 833–840

```
835 Вызывает checkf(!Rhs.bMovedFrom, TEXT("Algo::RemoveIf - attempting to move a moved-from object"))
836 Записывает в Str значение MoveTemp(Rhs.Str)
837 Записывает в bMovedFrom значение false
838 Записывает в Rhs.bMovedFrom значение true
839 Возвращает *this
```

<a id="sym-1189171"></a>

## FAlgosTestBase::TestRemoveIf::__anon05a040581202

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 844 · function

```
FAlgosTestBase::TestRemoveIf::__anon05a040581202(std::initializer_list<const ANSICHAR*> Input, std::initializer_list<const ANSICHAR*> ExpectedResult)
```

Лямбда AST · строки 844–900

```
843 Захват лямбды — []
846 Объявляет — TArray<FStringWrapper> TestArray;
847 Перебор — for (const ANSICHAR* InputStr : Input)
849   Вызывает TestArray.Emplace(InputStr)
852 Объявляет — int32 NumCalls = 0;
853 Объявляет — auto ShouldRemove = [&NumCalls](const FStringWrapper& Wrapper) { ++NumCalls; checkf(!Wrapper.bPredicateInvoked, TEXT("Algo::RemoveIf - running predicate on the same object multiple times")); Wrapper.bPredicateInvoked = true; return Wrapper.Str.StartsWith(TEXT("Remove-")); };
861 Объявляет — int32 Result = Algo::RemoveIf(TestArray, ShouldRemove);
863 Вызывает checkf(NumCalls == Input.size(), TEXT("Algo::RemoveIf - expected predicate to be run %d times, got %d"), (int32)Input.size(), NumCalls)
864 Вызывает checkf(Result == ExpectedResult.size(), TEXT("Algo::RemoveIf - expected %d elements to be kept, got %d"), (int32)ExpectedResult.size(), Result)
865 Вызывает checkf(Algo::AllOf(TestArray, &FStringWrapper::bPredicateInvoked), TEXT("Algo::RemoveIf - expected predicate to be run over all elements but found one that was not"))
867 Вызывает TestArray.RemoveAt(Result, TestArray.Num() - Result, EAllowShrinking::No)
869 Вызывает checkf(Algo::NoneOf(TestArray, &FStringWrapper::bMovedFrom), TEXT("Algo::RemoveIf - found non-removed element in a moved-from state"))
870 Вызывает checkf(Algo::AllOf(ExpectedResult, [&TestArray](const ANSICHAR* ExpectedStr){ return Algo::ContainsBy(TestArray, ExpectedStr, &FStringWrapper::Str); }), TEXT("Algo::RemoveIf - actual result does not match expected result"))
874 Объявляет — TArray<FStringWrapper> TestArray;
875 Перебор — for (const ANSICHAR* InputStr : Input)
877   Вызывает TestArray.Emplace(InputStr)
880 Объявляет — int32 NumCalls = 0;
881 Объявляет — auto ShouldRemove = [&NumCalls](const FStringWrapper& Wrapper) { ++NumCalls; checkf(!Wrapper.bPredicateInvoked, TEXT("Algo::StableRemoveIf - running predicate on the same object multiple times")); Wrapper.bPredicateInvoked = true; return Wrapper.Str.StartsWith(TEXT("Remove-")); };
889 Объявляет — int32 Result = Algo::StableRemoveIf(TestArray, ShouldRemove);
891 Вызывает checkf(NumCalls == Input.size(), TEXT("Algo::StableRemoveIf - expected predicate to be run %d times, got %d"), (int32)Input.size(), NumCalls)
892 Вызывает checkf(Result == ExpectedResult.size(), TEXT("Algo::StableRemoveIf - expected %d elements to be kept, got %d"), (int32)ExpectedResult.size(), Result)
893 Вызывает checkf(Algo::AllOf(TestArray, &FStringWrapper::bPredicateInvoked), TEXT("Algo::StableRemoveIf - expected predicate to be run over all elements but found one that was not"))
895 Вызывает TestArray.RemoveAt(Result, TestArray.Num() - Result, EAllowShrinking::No)
897 Вызывает checkf(Algo::NoneOf(TestArray, &FStringWrapper::bMovedFrom), TEXT("Algo::StableRemoveIf - found non-removed element in a moved-from state"))
898 Вызывает checkf(Algo::Compare(TestArray, ExpectedResult, [](const FStringWrapper& Lhs, const ANSICHAR* Rhs){ return Lhs.Str == Rhs; }), TEXT("Algo::StableRemoveIf - actual result does not match expected result"))
```

<a id="sym-1189172"></a>

## FAlgosTestBase::TestRemoveIf::__anon05a040581202::__anon05a040581302

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 854 · function

```
FAlgosTestBase::TestRemoveIf::__anon05a040581202::__anon05a040581302(const FStringWrapper& Wrapper)
```

Лямбда AST · строки 854–859

```
853 Захват лямбды — [&NumCalls]
855 Операция — ++NumCalls
856 Вызывает checkf(!Wrapper.bPredicateInvoked, TEXT("Algo::RemoveIf - running predicate on the same object multiple times"))
857 Записывает в Wrapper.bPredicateInvoked значение true
858 Возвращает Wrapper.Str.StartsWith(TEXT("Remove-"))
```

<a id="sym-1189173"></a>

## FAlgosTestBase::TestRemoveIf::__anon05a040581202::__anon05a040581402

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 870 · function

```
FAlgosTestBase::TestRemoveIf::__anon05a040581202::__anon05a040581402(const ANSICHAR* ExpectedStr)
```

Лямбда AST · строки 870–870

```
870 Захват лямбды — [&TestArray]
870 Возвращает Algo::ContainsBy(TestArray, ExpectedStr, &FStringWrapper::Str)
```

<a id="sym-1189174"></a>

## FAlgosTestBase::TestRemoveIf::__anon05a040581202::__anon05a040581502

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 882 · function

```
FAlgosTestBase::TestRemoveIf::__anon05a040581202::__anon05a040581502(const FStringWrapper& Wrapper)
```

Лямбда AST · строки 882–887

```
881 Захват лямбды — [&NumCalls]
883 Операция — ++NumCalls
884 Вызывает checkf(!Wrapper.bPredicateInvoked, TEXT("Algo::StableRemoveIf - running predicate on the same object multiple times"))
885 Записывает в Wrapper.bPredicateInvoked значение true
886 Возвращает Wrapper.Str.StartsWith(TEXT("Remove-"))
```

<a id="sym-1189175"></a>

## FAlgosTestBase::TestRemoveIf::__anon05a040581202::__anon05a040581602

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 898 · function

```
FAlgosTestBase::TestRemoveIf::__anon05a040581202::__anon05a040581602(const FStringWrapper& Lhs, const ANSICHAR* Rhs)
```

Лямбда AST · строки 898–898

```
898 Захват лямбды — []
898 Возвращает Lhs.Str == Rhs
```

<a id="sym-1189176"></a>

## FAlgosTest::RunTest

Source/Runtime/Core/Private/Containers/Algo/AlgosTest.cpp, строка 934 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FAlgosTest,FAlgosTestBase,"System.Core.Misc.Algos",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FAlgosTest::RunTest(const FString & Parameters)
```

AST · строки 934–955

```
936 Вызывает Initialize()
937 Вызывает TestCopy()
938 Вызывает TestCopyIf()
939 Вызывает TestTransform()
940 Вызывает TestTransformIf()
941 Вызывает TestBinarySearch()
942 Вызывает TestIndexOf()
943 Вызывает TestHeapify()
944 Вызывает TestHeapSort()
945 Вызывает TestIntroSort()
946 Вызывает TestSort()
947 Вызывает TestEditDistance()
948 Вызывает TestEditDistanceArray()
949 Вызывает TestIncludes()
950 Вызывает TestMismatch()
951 Вызывает TestRemoveIf()
952 Вызывает Cleanup()
954 Возвращает true
```

<a id="sym-1189177"></a>

## Algo::FindSortedStringCaseInsensitive

Source/Runtime/Core/Private/Containers/Algo/FindSortedStringCaseInsensitive.cpp, строка 19 · function

```
int32 Algo::FindSortedStringCaseInsensitive(const TCHAR * Str,const TCHAR * const * SortedArray,int32 ArrayCount)
```

AST · строки 19–118

```
22 Объявляет — int32 CharIndex = 0;
25 Объявляет — auto SubArray = SortedArray;
26 Объявляет — auto SubArrayEnd = SubArray + ArrayCount;
28 Цикл — for (;;)
31   Если (SubArray == SubArrayEnd)
33     Возвращает -1
37   Если (SubArray + 1 == SubArrayEnd)
39     Возвращает (FCString::Stricmp(*SubArray + CharIndex, Str + CharIndex) == 0) ? UE_PTRDIFF_TO_INT32(SubArray - SortedArray) : -1
43   Объявляет — TCHAR Ch = FChar::ToLower(Str[CharIndex]);
46   Если (Ch == TEXT('\0'))
50     Возвращает ((*SubArray)[CharIndex] == TEXT('\0')) ? UE_PTRDIFF_TO_INT32(SubArray - SortedArray) : -1
54   Цикл — for (;;)
57     Если (SubArray == SubArrayEnd)
59       Возвращает -1
63     Объявляет — auto Midpoint = SubArray + (SubArrayEnd - SubArray) / 2;
64     Объявляет — TCHAR ArrCh = FChar::ToLower((*Midpoint)[CharIndex]);
66     Если (ArrCh < Ch)
69       Записывает в SubArray значение Midpoint + 1
71     Иначе
71       Если (ArrCh > Ch)
74         Записывает в SubArrayEnd значение Midpoint
76       Иначе
79         Объявляет — auto LowerBoundEnd = Midpoint;
80         Цикл с условием — while (SubArray != LowerBoundEnd)
82           Объявляет — auto LowerBoundMid = SubArray + (LowerBoundEnd - SubArray) / 2;
84           Объявляет — TCHAR LowerBoundCh = FChar::ToLower((*LowerBoundMid)[CharIndex]);
85           Если (LowerBoundCh < Ch)
87             Записывает в SubArray значение LowerBoundMid + 1
89           Иначе
91             Записывает в LowerBoundEnd значение LowerBoundMid
96         Объявляет — auto UpperBound = Midpoint + 1;
97         Цикл с условием — while (UpperBound != SubArrayEnd)
99           Объявляет — auto UpperBoundMid = UpperBound + (SubArrayEnd - UpperBound) / 2;
101           Объявляет — TCHAR UpperBoundCh = FChar::ToLower((*UpperBoundMid)[CharIndex]);
102           Если (Ch >= UpperBoundCh)
104             Записывает в UpperBound значение UpperBoundMid + 1
106           Иначе
108             Записывает в SubArrayEnd значение UpperBoundMid
112         Выходит из ближайшего цикла или switch — break;
116   Операция — ++CharIndex
```

<a id="sym-1189178"></a>

## FTSBackgroundableTicker::GetCoreTicker

Source/Runtime/Core/Private/Containers/BackgroundableTicker.cpp, строка 10 · function

```
FTSBackgroundableTicker & FTSBackgroundableTicker::GetCoreTicker()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FTSBackgroundableTicker Singleton;
13 Возвращает Singleton
```

<a id="sym-1189179"></a>

## FTSBackgroundableTicker::FTSBackgroundableTicker

Source/Runtime/Core/Private/Containers/BackgroundableTicker.cpp, строка 16 · function

```
FTSBackgroundableTicker::FTSBackgroundableTicker()
```

AST · строки 16–36

```
18 Записывает в CoreTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("FBackgroundableTicker"), 0.0f, [this](float DeltaTime) -> bool { QUICK_SCOPE_CYCLE_COUNTER(STAT_FBackgroundableTicker_ForegroundTick); if (bWasBackgrounded) { // When returning to the foreground, ensure we do not report enormous delta time values coming from the foreground ticker. bWasBackgrounded = false; DeltaTime = FMath::Clamp(DeltaTime, 0.0f, 1.0f / 60.0f); } Tick(DeltaTime); return true; })
30 Записывает в BackgroundTickerHandle значение FCoreDelegates::MobileBackgroundTickDelegate.AddLambda([this](float DeltaTime) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FBackgroundableTicker_BackgroundTick); bWasBackgrounded = true; Tick(DeltaTime); })
```

<a id="sym-1189180"></a>

## FTSBackgroundableTicker::FTSBackgroundableTicker::__anon54c74ca60102

Source/Runtime/Core/Private/Containers/BackgroundableTicker.cpp, строка 19 · function

```
bool FTSBackgroundableTicker::FTSBackgroundableTicker::__anon54c74ca60102(float DeltaTime)
```

Лямбда AST · строки 19–29

```
18 Захват лямбды — [this]
20 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FBackgroundableTicker_ForegroundTick)
21 Если (bWasBackgrounded)
24   Записывает в bWasBackgrounded значение false
25   Записывает в DeltaTime значение FMath::Clamp(DeltaTime, 0.0f, 1.0f / 60.0f)
27 Вызывает Tick(DeltaTime)
28 Возвращает true
```

<a id="sym-1189181"></a>

## FTSBackgroundableTicker::FTSBackgroundableTicker::__anon54c74ca60202

Source/Runtime/Core/Private/Containers/BackgroundableTicker.cpp, строка 31 · function

```
FTSBackgroundableTicker::FTSBackgroundableTicker::__anon54c74ca60202(float DeltaTime)
```

Лямбда AST · строки 31–35

```
30 Захват лямбды — [this]
32 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FBackgroundableTicker_BackgroundTick)
33 Записывает в bWasBackgrounded значение true
34 Вызывает Tick(DeltaTime)
```

<a id="sym-1189182"></a>

## FTSBackgroundableTicker::~FTSBackgroundableTicker

Source/Runtime/Core/Private/Containers/BackgroundableTicker.cpp, строка 38 · function

```
FTSBackgroundableTicker::~FTSBackgroundableTicker()
```

AST · строки 38–42

```
40 Вызывает FTSTicker::RemoveTicker(CoreTickerHandle)
41 Вызывает FCoreDelegates::MobileBackgroundTickDelegate.Remove(BackgroundTickerHandle)
```

<a id="sym-1189183"></a>

## FBitArrayMemory::MemmoveBitsWordOrder

Source/Runtime/Core/Private/Containers/BitArray.cpp, строка 7 · function

```
void FBitArrayMemory::MemmoveBitsWordOrder(uint32 * StartDest,int32 DestOffset,const uint32 * StartSource,int32 SourceOffset,uint32 NumBits)
```

AST · строки 7–195

```
10 Вызывает check(NumBits >= 0)
11 Если (NumBits <= 0)
13   Завершает вызов без значения
15 Вызывает ModularizeWordOffset(StartDest, DestOffset)
16 Вызывает ModularizeWordOffset(StartSource, SourceOffset)
20 Объявляет — const int32 DeltaOffset = DestOffset - SourceOffset;
21 Если (DeltaOffset == 0)
23   Вызывает MemmoveBitsWordOrderAlignedInternal(StartDest, StartSource, DestOffset, NumBits)
24   Завершает вызов без значения
28 Объявляет — const uint32 FirstBitInLowerDestWord = (DeltaOffset >= 0) ? DeltaOffset : DeltaOffset + NumBitsPerDWORD;
29 Объявляет — const uint32 UpShiftToLowerDestWord = FirstBitInLowerDestWord;
30 Объявляет — const uint32 DownShiftToUpperDestWord = NumBitsPerDWORD - FirstBitInLowerDestWord;
33 Объявляет — const uint32 EndDestOffset = (DestOffset + NumBits - 1) % NumBitsPerDWORD + 1;
34 Объявляет — const uint32 StartDestMask = DestOffset == 0 ? MAX_uint32 : (MAX_uint32 << DestOffset);
35 Объявляет — const uint32 EndDestMask = MAX_uint32 >> (NumBitsPerDWORD - EndDestOffset);
38 Объявляет — uint32* const FinalDest = StartDest + (DestOffset + NumBits - 1) / NumBitsPerDWORD;
39 Объявляет — const uint32* const FinalSource = StartSource + (SourceOffset + NumBits - 1) / NumBitsPerDWORD;
42 Если (StartDest == FinalDest)
44   Объявляет — uint32 CombinedDestMask = StartDestMask & EndDestMask;
47   Если (SourceOffset < DestOffset)
52     Объявляет — const uint32 DestBitsFromUpperSourceWord = *(StartSource) << UpShiftToLowerDestWord;
53     Записывает в *StartDest значение (*StartDest & ~CombinedDestMask) | (DestBitsFromUpperSourceWord & CombinedDestMask)
55   Иначе
55     Если (StartSource == FinalSource)
60       Объявляет — const uint32 DestBitsFromLowerSourceWord = ((*StartSource) >> DownShiftToUpperDestWord);
61       Записывает в *StartDest значение (*StartDest & ~CombinedDestMask) | (DestBitsFromLowerSourceWord & CombinedDestMask)
63     Иначе
68       Объявляет — const uint32 DestBitsFromLowerSourceWord = ((*StartSource) >> DownShiftToUpperDestWord);
69       Объявляет — const uint32 DestBitsFromUpperSourceWord = *(FinalSource) << UpShiftToLowerDestWord;
70       Записывает в *StartDest значение (*StartDest & ~CombinedDestMask) | ((DestBitsFromLowerSourceWord | DestBitsFromUpperSourceWord) & CombinedDestMask)
72   Завершает вызов без значения
78 Объявляет — const bool bRequiresBackward = (StartSource < StartDest) & (StartDest <= FinalSource);
79 Если (!bRequiresBackward)
81   Объявляет — uint32* CurrentDest = StartDest;
82   Объявляет — const uint32* CurrentSource = StartSource;
83   Объявляет — uint32 DestBitsFromLowerSourceWord;
84   Объявляет — uint32 DestBitsFromUpperSourceWord;
85   Объявляет — uint32 NextDestBitsFromLowerSourceWord;
88   Если (SourceOffset < DestOffset)
92     Записывает в DestBitsFromUpperSourceWord значение *(CurrentSource) << UpShiftToLowerDestWord
93     Записывает в NextDestBitsFromLowerSourceWord значение *(CurrentSource) >> DownShiftToUpperDestWord
94     Записывает в *CurrentDest значение (*CurrentDest & ~(StartDestMask)) | (DestBitsFromUpperSourceWord & StartDestMask)
96   Иначе
99     Записывает в DestBitsFromLowerSourceWord значение *(CurrentSource) >> DownShiftToUpperDestWord
100     Операция — ++CurrentSource
101     Записывает в DestBitsFromUpperSourceWord значение *(CurrentSource) << UpShiftToLowerDestWord
102     Записывает в NextDestBitsFromLowerSourceWord значение *(CurrentSource) >> DownShiftToUpperDestWord
103     Записывает в *CurrentDest значение (*CurrentDest & ~(StartDestMask)) | ((DestBitsFromLowerSourceWord | DestBitsFromUpperSourceWord) & StartDestMask)
108   Операция — ++CurrentDest
110   Записывает в DestBitsFromLowerSourceWord значение NextDestBitsFromLowerSourceWord
112   Цикл с условием — while (CurrentDest != FinalDest)
114     Операция — ++CurrentSource
115     Записывает в DestBitsFromUpperSourceWord значение *(CurrentSource) << UpShiftToLowerDestWord
116     Записывает в NextDestBitsFromLowerSourceWord значение *(CurrentSource) >> DownShiftToUpperDestWord
117     Записывает в *CurrentDest значение DestBitsFromLowerSourceWord | DestBitsFromUpperSourceWord
118     Операция — ++CurrentDest
119     Записывает в DestBitsFromLowerSourceWord значение NextDestBitsFromLowerSourceWord
123   Если (EndDestOffset <= FirstBitInLowerDestWord)
127     Записывает в DestBitsFromUpperSourceWord значение 0
129   Иначе
132     Операция — ++CurrentSource
133     Записывает в DestBitsFromUpperSourceWord значение *(CurrentSource) << UpShiftToLowerDestWord
135   Записывает в *CurrentDest значение ((DestBitsFromLowerSourceWord | DestBitsFromUpperSourceWord) & EndDestMask) | (*CurrentDest & ~(EndDestMask))
137 Иначе
139   Объявляет — uint32* CurrentDest = FinalDest;
140   Объявляет — const uint32* CurrentSource = FinalSource;
141   Объявляет — uint32 DestBitsFromLowerSourceWord;
142   Объявляет — uint32 DestBitsFromUpperSourceWord;
143   Объявляет — uint32 NextDestBitsFromUpperSourceWord;
146   Если (EndDestOffset <= FirstBitInLowerDestWord)
150     Записывает в DestBitsFromLowerSourceWord значение *(CurrentSource) >> DownShiftToUpperDestWord
151     Записывает в NextDestBitsFromUpperSourceWord значение *(CurrentSource) << UpShiftToLowerDestWord
152     Записывает в *CurrentDest значение (DestBitsFromLowerSourceWord & EndDestMask) | (*CurrentDest & ~(EndDestMask))
154   Иначе
157     Записывает в DestBitsFromUpperSourceWord значение *(CurrentSource) << UpShiftToLowerDestWord
158     Операция — --CurrentSource
159     Записывает в DestBitsFromLowerSourceWord значение *(CurrentSource) >> DownShiftToUpperDestWord
160     Записывает в NextDestBitsFromUpperSourceWord значение *(CurrentSource) << UpShiftToLowerDestWord
161     Записывает в *CurrentDest значение ((DestBitsFromLowerSourceWord | DestBitsFromUpperSourceWord) & EndDestMask) | (*CurrentDest & ~(EndDestMask))
166   Операция — --CurrentDest
168   Записывает в DestBitsFromUpperSourceWord значение NextDestBitsFromUpperSourceWord
170   Цикл с условием — while (CurrentDest != StartDest)
172     Операция — --CurrentSource
173     Записывает в DestBitsFromLowerSourceWord значение *(CurrentSource) >> DownShiftToUpperDestWord
174     Записывает в NextDestBitsFromUpperSourceWord значение *(CurrentSource) << UpShiftToLowerDestWord
175     Записывает в *CurrentDest значение DestBitsFromLowerSourceWord | DestBitsFromUpperSourceWord
176     Операция — --CurrentDest
177     Записывает в DestBitsFromUpperSourceWord значение NextDestBitsFromUpperSourceWord
181   Если (SourceOffset < DestOffset)
185     Записывает в DestBitsFromLowerSourceWord значение 0
187   Иначе
190     Операция — --CurrentSource
191     Записывает в DestBitsFromLowerSourceWord значение *(CurrentSource) >> DownShiftToUpperDestWord
193   Записывает в *CurrentDest значение (*CurrentDest & ~(StartDestMask)) | ((DestBitsFromLowerSourceWord | DestBitsFromUpperSourceWord) & StartDestMask)
```

<a id="sym-1189184"></a>

## FBitArrayMemory::MemmoveBitsWordOrderAlignedInternal

Source/Runtime/Core/Private/Containers/BitArray.cpp, строка 197 · function

```
void FBitArrayMemory::MemmoveBitsWordOrderAlignedInternal(uint32 * const StartDest,const uint32 * const StartSource,int32 StartOffset,uint32 NumBits)
```

AST · строки 197–247

```
204 Объявляет — const int32 EndOffset = (StartOffset + NumBits - 1) % NumBitsPerDWORD + 1;
205 Объявляет — const uint32 StartMask = MAX_uint32 << StartOffset;
206 Объявляет — const uint32 EndMask = MAX_uint32 >> (NumBitsPerDWORD - EndOffset);
209 Объявляет — const uint32 OffsetToLastWord = (StartOffset + NumBits - 1) / NumBitsPerDWORD;
210 Объявляет — uint32* const FinalDest = StartDest + OffsetToLastWord;
211 Объявляет — const uint32* const FinalSource = StartSource + OffsetToLastWord;
214 Если (OffsetToLastWord == 0)
216   Объявляет — uint32 CombinedMask = StartMask & EndMask;
217   Записывает в *StartDest значение (*StartDest & ~CombinedMask) | (*StartSource & CombinedMask)
218   Завершает вызов без значения
224 Объявляет — const bool bRequiresBackward = (StartSource < StartDest) & (StartDest <= FinalSource);
225 Если (!bRequiresBackward)
227   Записывает в *StartDest значение (*StartDest & ~StartMask) | (*StartSource & StartMask)
228   Объявляет — uint32* CurrentDest = StartDest + 1;
229   Объявляет — const uint32* CurrentSource = StartSource + 1;
230   Цикл с условием — while (CurrentDest < FinalDest)
232     Записывает в *CurrentDest++ значение *CurrentSource++
234   Записывает в *FinalDest значение (*FinalSource & EndMask) | (*FinalDest & ~EndMask)
236 Иначе
238   Записывает в *FinalDest значение (*FinalSource & EndMask) | (*FinalDest & ~EndMask)
239   Объявляет — uint32* CurrentDest = FinalDest - 1;
240   Объявляет — const uint32* CurrentSource = FinalSource - 1;
241   Цикл с условием — while (CurrentDest > StartDest)
243     Записывает в *CurrentDest-- значение *CurrentSource--
245   Записывает в *StartDest значение (*StartDest & ~StartMask) | (*StartSource & StartMask)
```

<a id="sym-1189185"></a>

## FBitArrayMemory::ModularizeWordOffset

Source/Runtime/Core/Private/Containers/BitArray.cpp, строка 249 · function

```
void FBitArrayMemory::ModularizeWordOffset(uint32 const * & Data,int32 & Offset)
```

AST · строки 249–262

```
251 Если ((Offset < 0) | (NumBitsPerDWORD <= Offset))
253   Объявляет — int32 NumWords = Offset / NumBitsPerDWORD;
254   Обновляет Data операцией += с NumWords
255   Обновляет Offset операцией -= с NumWords * NumBitsPerDWORD
256   Если (Offset < 0)
258     Операция — --Data
259     Обновляет Offset операцией += с NumBitsPerDWORD
```

<a id="sym-1189186"></a>

## UE::Core::Private::OnInvalidAlignedHeapAllocatorNum

Source/Runtime/Core/Private/Containers/ContainerAllocationPolicies.cpp, строка 6 · function

```
FORCENOINLINE void UE::Core::Private::OnInvalidAlignedHeapAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Границы Ctags с фрагментами · строки 6–10

```
8 Вызывает UE_LOG(LogCore, Fatal, TEXT("Trying to resize TAlignedHeapAllocator to an invalid size of %d with element size %" SIZE_T_FMT), NewNum, NumBytesPerElement)
9 Цикл — for (;;)
9   Операция — ;
```

<a id="sym-1189187"></a>

## UE::Core::Private::OnInvalidSizedHeapAllocatorNum

Source/Runtime/Core/Private/Containers/ContainerAllocationPolicies.cpp, строка 12 · function

```
FORCENOINLINE void UE::Core::Private::OnInvalidSizedHeapAllocatorNum(int32 IndexSize,int64 NewNum,SIZE_T NumBytesPerElement)
```

Границы Ctags с фрагментами · строки 12–16

```
14 Вызывает UE_LOG(LogCore, Fatal, TEXT("Trying to resize TSizedHeapAllocator<%d> to an invalid size of %" INT64_FMT " with element size %" SIZE_T_FMT), IndexSize, NewNum, NumBytesPerElement)
15 Цикл — for (;;)
15   Операция — ;
```

<a id="sym-1189188"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/Containers/ContainerAllocationPolicies.cpp, строка 19 · prototype

```
void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189189"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/Containers/ContainerAllocationPolicies.cpp, строка 20 · prototype

```
void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189190"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/Containers/ContainerAllocationPolicies.cpp, строка 21 · prototype

```
void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189191"></a>

## TSizedHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/Containers/ContainerAllocationPolicies.cpp, строка 22 · prototype

```
void TSizedHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189192"></a>

## UE::Core::Private::OnInvalidArrayNum

Source/Runtime/Core/Private/Containers/ContainerHelpers.cpp, строка 6 · function

```
void UE::Core::Private::OnInvalidArrayNum(unsigned long long NewNum)
```

Границы Ctags · строки 6–10

```
8 Вызывает UE_LOGF(LogCore, Fatal, "Trying to resize TArray to an invalid size of %llu", NewNum)
9 Цикл — for (;;)
9   Операция — ;
```

<a id="sym-1189193"></a>

## UE::Core::Private::OnInvalidSetNum

Source/Runtime/Core/Private/Containers/ContainerHelpers.cpp, строка 12 · function

```
void UE::Core::Private::OnInvalidSetNum(unsigned long long NewNum)
```

Границы Ctags · строки 12–16

```
14 Вызывает UE_LOGF(LogCore, Fatal, "Trying to resize TSet to an invalid size of %llu", NewNum)
15 Цикл — for (;;)
15   Операция — ;
```

<a id="sym-1189194"></a>

## __anon7ce519c60111::FContainerTestStats::FContainerTestStats

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 62 · function

```
__anon7ce519c60111::FContainerTestStats::FContainerTestStats()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Reset()
```

<a id="sym-1189195"></a>

## __anon7ce519c60111::FContainerTestStats::Reset

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 67 · function

```
void __anon7ce519c60111::FContainerTestStats::Reset()
```

AST · строки 67–71

```
69 Записывает в NextId значение 1
70 Записывает в End значение ConstructedIDs
```

<a id="sym-1189196"></a>

## __anon7ce519c60111::FContainerTestStats::Num

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 73 · function

```
int32 __anon7ce519c60111::FContainerTestStats::Num() const
```

Возвращает результат UE_PTRDIFF_TO_INT32 с аргументами End - ConstructedIDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает UE_PTRDIFF_TO_INT32(End - ConstructedIDs)
```

<a id="sym-1189197"></a>

## __anon7ce519c60111::FContainerTestStats::Add

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 78 · function

```
int32 __anon7ce519c60111::FContainerTestStats::Add()
```

AST · строки 78–85

```
81 Вызывает check(Num() < MAX_TEST_OBJECTS)
84 Возвращает *End++ = NextId++
```

<a id="sym-1189198"></a>

## __anon7ce519c60111::FContainerTestStats::Remove

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 87 · function

```
void __anon7ce519c60111::FContainerTestStats::Remove(int32 ObjId)
```

AST · строки 87–105

```
89 Цикл — for (int32* It = ConstructedIDs; It != End; ++It)
91   Если (*It != ObjId)
92     Переходит к следующей итерации — continue;
95   Операция — --End
96   Цикл — for (; It != End; ++It)
98     Записывает в *It значение *(It + 1)
100   Завершает вызов без значения
104 Вызывает check(false)
```

<a id="sym-1189199"></a>

## __anon7ce519c60111::FContainerTestValueType::FContainerTestValueType

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 110 · function

```
__anon7ce519c60111::FContainerTestValueType::FContainerTestValueType()
```

AST · строки 110–113

```
111 Инициализирует — : FContainerTestValueType(TEXT("<default value>"))
112 Пустое тело функции.
```

<a id="sym-1189200"></a>

## __anon7ce519c60111::FContainerTestValueType::FContainerTestValueType

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 115 · function

```
__anon7ce519c60111::FContainerTestValueType::FContainerTestValueType(const TCHAR * InStr)
```

AST · строки 115–119

```
116 Инициализирует — : Str(InStr) , Id(ContainerTestStats.Add())
118 Пустое тело функции.
```

<a id="sym-1189201"></a>

## __anon7ce519c60111::FContainerTestValueType::FContainerTestValueType

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 120 · function

```
__anon7ce519c60111::FContainerTestValueType::FContainerTestValueType(FContainerTestValueType && Other)
```

AST · строки 120–126

```
121 Инициализирует — : Str(Other.Str) , Id(ContainerTestStats.Add())
124 Записывает в Other.Str значение nullptr
125 Записывает в Other.bMovedFrom значение true
```

<a id="sym-1189202"></a>

## __anon7ce519c60111::FContainerTestValueType::FContainerTestValueType

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 128 · function

```
__anon7ce519c60111::FContainerTestValueType::FContainerTestValueType(const FContainerTestValueType & Other)
```

AST · строки 128–133

```
129 Инициализирует — : Str(Other.Str) , Id(ContainerTestStats.Add()) , bMovedFrom(Other.bMovedFrom)
132 Пустое тело функции.
```

<a id="sym-1189203"></a>

## __anon7ce519c60111::FContainerTestValueType::operator =

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 135 · function

```
FContainerTestValueType & __anon7ce519c60111::FContainerTestValueType::operator =(FContainerTestValueType && Other)
```

Границы Ctags · строки 135–144

```
137 Записывает в Str значение Other.Str
138 Записывает в bMovedFrom значение Other.bMovedFrom
140 Записывает в Other.Str значение nullptr
141 Записывает в Other.bMovedFrom значение true
143 Возвращает *this
```

<a id="sym-1189204"></a>

## __anon7ce519c60111::FContainerTestValueType::operator =

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 146 · function

```
FContainerTestValueType & __anon7ce519c60111::FContainerTestValueType::operator =(const FContainerTestValueType & Other)
```

Границы Ctags · строки 146–152

```
148 Записывает в Str значение Other.Str
149 Записывает в bMovedFrom значение Other.bMovedFrom
151 Возвращает *this
```

<a id="sym-1189205"></a>

## __anon7ce519c60111::FContainerTestValueType::~FContainerTestValueType

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 154 · function

```
__anon7ce519c60111::FContainerTestValueType::~FContainerTestValueType()
```

Передаёт управление ContainerTestStats.Remove с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает ContainerTestStats.Remove(Id)
```

<a id="sym-1189206"></a>

## __anon7ce519c60111::operator ==

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 163 · function

```
bool __anon7ce519c60111::operator ==(const FContainerTestValueType & Lhs,const FContainerTestValueType & Rhs)
```

AST · строки 163–166

```
165 Возвращает Lhs.bMovedFrom == Rhs.bMovedFrom && Lhs.Id == Rhs.Id && !FCString::Strcmp(Lhs.Str, Rhs.Str)
```

<a id="sym-1189207"></a>

## __anon7ce519c60111::operator !=

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 168 · function

```
bool __anon7ce519c60111::operator !=(const FContainerTestValueType & Lhs,const FContainerTestValueType & Rhs)
```

AST · строки 168–171

```
170 Возвращает !(Lhs == Rhs)
```

<a id="sym-1189208"></a>

## __anon7ce519c60111::CheckContainerElements

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 175 · function

```
void __anon7ce519c60111::CheckContainerElements(Container & Cont)
```

AST · строки 175–194

```
177 Объявляет — auto It = Cont.CreateIterator();
178 Объявляет — auto CIt = Cont.CreateConstIterator();
179 Перебор — for (auto& E : Cont)
181   Вызывает check(*It == E)
182   Вызывает check(*CIt == E)
184   Объявляет — FSetElementId Id = It.GetId();
185   Объявляет — FSetElementId CId = It.GetId();
186   Вызывает check(Cont.IsValidId(Id))
187   Вызывает check(Cont.IsValidId(CId))
188   Вызывает check(Cont.Get(Id) == E)
189   Вызывает check(Cont.Get(CId) == E)
191   Операция — ++It
192   Операция — ++CIt
```

<a id="sym-1189209"></a>

## __anon7ce519c60111::CheckContainerSelfEquality

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 197 · function

```
void __anon7ce519c60111::CheckContainerSelfEquality(Container & Cont)
```

AST · строки 197–203

```
199 Если (TModels_V<CEqualityComparable, Container>)
201   Вызывает check(Cont == Cont)
```

<a id="sym-1189210"></a>

## __anon7ce519c60111::CheckContainerNum

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 206 · function

```
void __anon7ce519c60111::CheckContainerNum(Container & Cont)
```

AST · строки 206–229

```
208 Объявляет — int32 Count = 0;
209 Цикл — for (auto It = Cont.CreateIterator(); It; ++It)
211   Операция — ++Count
214 Объявляет — int32 CCount = 0;
215 Цикл — for (auto It = Cont.CreateConstIterator(); It; ++It)
217   Операция — ++CCount
220 Объявляет — int32 RCount = 0;
221 Перебор — for (auto& It : Cont)
223   Операция — ++RCount
226 Вызывает check(Count == Cont.Num())
227 Вызывает check(CCount == Cont.Num())
228 Вызывает check(RCount == Cont.Num())
```

<a id="sym-1189211"></a>

## __anon7ce519c60111::CheckContainerEnds

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 232 · function

```
void __anon7ce519c60111::CheckContainerEnds(Container & Cont)
```

AST · строки 232–245

```
234 Объявляет — auto Iter = Cont.CreateIterator();
235 Объявляет — auto CIter = Cont.CreateConstIterator();
237 Цикл — for (int32 Num = Cont.Num(); Num; --Num)
239   Операция — ++Iter
240   Операция — ++CIter
243 Вызывает check(!Iter)
244 Вызывает check(!CIter)
```

<a id="sym-1189212"></a>

## __anon7ce519c60111::CheckContainerSorted

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 248 · function

```
void __anon7ce519c60111::CheckContainerSorted(Container & Cont)
```

AST · строки 248–259

```
250 Операция — using ElementType = typename Container::ElementType;
252 Объявляет — const ElementType* PrevElement = nullptr;
253 Цикл — for (auto Iter = Cont.CreateConstIterator(); Iter; ++Iter)
255   Объявляет — const ElementType* CurrElement = &*Iter;
256   Вызывает check(!PrevElement || *PrevElement < *CurrElement)
257   Записывает в PrevElement значение CurrElement
```

<a id="sym-1189213"></a>

## __anon7ce519c60111::TestKeyGenerator::GetKey

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 264 · function

```
KeyType __anon7ce519c60111::TestKeyGenerator::GetKey(int32 Input)
```

AST · строки 264–267

```
266 Возвращает (KeyType)Input
```

<a id="sym-1189214"></a>

## __anon7ce519c60111::TestKeyGenerator::GetKey

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 273 · function

```
FName __anon7ce519c60111::TestKeyGenerator::GetKey(int32 Input)
```

AST · строки 273–277

```
276 Возвращает FName(*FString::Printf(TEXT("TestName%d"), Input))
```

<a id="sym-1189215"></a>

## __anon7ce519c60111::TestKeyGenerator::GetKey

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 283 · function

```
FString __anon7ce519c60111::TestKeyGenerator::GetKey(int32 Input)
```

AST · строки 283–286

```
285 Возвращает FString::Printf(TEXT("TestString%d"), Input)
```

<a id="sym-1189216"></a>

## __anon7ce519c60111::TestKeyGenerator::GetKey

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 292 · function

```
TPair<Ti,Tj> __anon7ce519c60111::TestKeyGenerator::GetKey(int32 Input)
```

AST · строки 292–297

```
294 Возвращает TPair<Ti, Tj>( TestKeyGenerator<Ti>::GetKey(Input), TestKeyGenerator<Tj>::GetKey(Input + 100))
```

<a id="sym-1189217"></a>

## __anon7ce519c60111::RunPadToNumTests

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 301 · function

```
void __anon7ce519c60111::RunPadToNumTests(const typename ArrayType::ElementType & PaddingValue1,const typename ArrayType::ElementType & PaddingValue2)
```

AST · строки 301–382

```
303 Операция — using ElementType = typename ArrayType::ElementType;
305 Объявляет — ArrayType Array;
309 Объявляет — auto Result = Array.PadToNumDefaulted(0);
310 Вызывает check(Result == 0)
311 Вызывает check(Array.IsEmpty())
314 Объявляет — auto Result = Array.PadToNum(0, PaddingValue1);
315 Вызывает check(Result == 0)
316 Вызывает check(Array.IsEmpty())
321 Объявляет — auto Result = Array.PadToNumDefaulted(5);
322 Вызывает check(Result == 5)
323 Вызывает check(Array.Num() == 5)
324 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{} }))
329 Объявляет — auto Result = Array.PadToNumDefaulted(4);
330 Вызывает check(Result == 0)
331 Вызывает check(Array.Num() == 5)
332 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{} }))
335 Объявляет — auto Result = Array.PadToNum(4, PaddingValue1);
336 Вызывает check(Result == 0)
337 Вызывает check(Array.Num() == 5)
338 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{} }))
343 Объявляет — auto Result = Array.PadToNumDefaulted(5);
344 Вызывает check(Result == 0)
345 Вызывает check(Array.Num() == 5)
346 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{} }))
349 Объявляет — auto Result = Array.PadToNum(5, PaddingValue1);
350 Вызывает check(Result == 0)
351 Вызывает check(Array.Num() == 5)
352 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{} }))
357 Объявляет — auto Result = Array.PadToNumDefaulted(6);
358 Вызывает check(Result == 1)
359 Вызывает check(Array.Num() == 6)
360 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{} }))
363 Объявляет — auto Result = Array.PadToNum(7, PaddingValue1);
364 Вызывает check(Result == 1)
365 Вызывает check(Array.Num() == 7)
366 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{}, PaddingValue1 }))
371 Объявляет — auto Result = Array.PadToNumDefaulted(10);
372 Вызывает check(Result == 3)
373 Вызывает check(Array.Num() == 10)
374 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{}, PaddingValue1, ElementType{}, ElementType{}, ElementType{} }))
377 Объявляет — auto Result = Array.PadToNum(14, PaddingValue2);
378 Вызывает check(Result == 4)
379 Вызывает check(Array.Num() == 14)
380 Вызывает check(Array == (ArrayType{ ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{}, ElementType{}, PaddingValue1, ElementType{}, ElementType{}, ElementType{}, PaddingValue2, PaddingValue2, PaddingValue2, PaddingValue2 }))
```

<a id="sym-1189218"></a>

## __anon7ce519c60111::RunMapTests

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 385 · function

```
void __anon7ce519c60111::RunMapTests()
```

AST · строки 385–533

```
387 Объявляет — MapType Map;
389 Объявляет — int32 MaxNum = 0;
390 Объявляет — SIZE_T MaxAllocatedSize = 0;
391 Объявляет — const SIZE_T InitialAllocatedSize = Map.GetAllocatedSize();
393 Вызывает ContainerTestStats.Reset()
395 Объявляет — auto CheckMap = [&Map]() { CheckContainerNum(Map); CheckContainerEnds(Map); CheckContainerElements(Map); CheckContainerSelfEquality(Map); };
405 Цикл — for (int32 Count = 0; Count < MAX_TEST_OBJECTS - 1; Count += MAX_TEST_OBJECTS_STEP)
407   Цикл — for (int32 N = 0; N != Count; ++N)
409     Вызывает Map.Add(TestKeyGenerator<KeyType>::GetKey(N), FContainerTestValueType(TEXT("New Value")))
410     Вызывает CheckMap()
412   Записывает в MaxNum значение Map.Num()
413   Записывает в MaxAllocatedSize значение Map.GetAllocatedSize()
415   Цикл — for (int32 N = 0; N != Count; ++N)
417     Вызывает check(Map.Remove(TestKeyGenerator<KeyType>::GetKey(N)) == 1)
418     Вызывает CheckMap()
421   Вызывает check(Map.IsEmpty())
423   Цикл — for (int32 N = 0; N != Count; ++N)
425     Вызывает Map.Add(TestKeyGenerator<KeyType>::GetKey((Count - 1) - N), FContainerTestValueType(TEXT("New Value")))
426     Вызывает CheckMap()
429   Цикл — for (int32 N = 0; N != Count; ++N)
431     Вызывает check(Map.Remove(TestKeyGenerator<KeyType>::GetKey(N)) == 1)
432     Вызывает CheckMap()
435   Вызывает check(Map.IsEmpty())
441 Вызывает Map.Empty()
442 Вызывает CheckMap()
443 Вызывает check(Map.GetAllocatedSize() == InitialAllocatedSize)
446 Цикл — for (int32 N = 0; N < MaxNum; ++N)
448   Вызывает Map.Add(TestKeyGenerator<KeyType>::GetKey(N), FContainerTestValueType(TEXT("New Value")))
450 Вызывает CheckMap()
451 Вызывает check(Map.GetAllocatedSize() == MaxAllocatedSize)
455 Объявляет — SIZE_T PrevAllocatedSize = Map.GetAllocatedSize();
456 Цикл — for (int32 N = MaxNum - 1; N >= MaxNum / 4; --N)
458   Вызывает check(Map.Remove(TestKeyGenerator<KeyType>::GetKey(N)) == 1)
459   Вызывает Map.Shrink()
460   Вызывает CheckMap()
461   Вызывает check(Map.GetAllocatedSize() <= PrevAllocatedSize)
462   Записывает в PrevAllocatedSize значение Map.GetAllocatedSize()
467 Вызывает Map.Empty()
468 Вызывает check(Map.IsEmpty())
469 Вызывает check(Map.GetAllocatedSize() == InitialAllocatedSize)
474 Операция — static_assert(std::is_same_v<decltype((Map.CreateKeyIterator (DeclVal<KeyType&>())->Key)), KeyType&>);
475 Операция — static_assert(std::is_same_v<decltype((Map.CreateKeyIterator (DeclVal<KeyType&>())->Value)), FContainerTestValueType&>);
476 Операция — static_assert(std::is_same_v<decltype((Map.CreateConstKeyIterator(DeclVal<KeyType&>())->Key)), const KeyType&>);
477 Операция — static_assert(std::is_same_v<decltype((Map.CreateConstKeyIterator(DeclVal<KeyType&>())->Value)), const FContainerTestValueType&>);
479 Объявляет — const TCHAR* RegularValue = TEXT("Regular");
480 Объявляет — const TCHAR* ReplacedValue = TEXT("Replaced");
482 Цикл — for (int32 Count = 0; Count < MAX_TEST_OBJECTS - 1; Count += MAX_TEST_OBJECTS_STEP)
484   Вызывает Map.Empty()
485   Вызывает CheckMap()
487   Цикл — for (int32 N = 0; N != Count; ++N)
489     Вызывает Map.Add(TestKeyGenerator<KeyType>::GetKey(N), FContainerTestValueType(RegularValue))
490     Вызывает CheckMap()
494   Цикл — for (int32 KeyValue = -2; KeyValue < Count + 2; ++KeyValue)
496     Объявляет — KeyType Key = TestKeyGenerator<KeyType>::GetKey(KeyValue);
499     Объявляет — const KeyType* FoundConstKey = nullptr;
500     Цикл — for (auto It = Map.CreateConstKeyIterator(Key); It; ++It)
502       Вызывает check(!FoundConstKey)
503       Вызывает check(It->Key == Key)
504       Вызывает check(Map.Get(It.GetId()) == *It)
505       Записывает в FoundConstKey значение &It->Key
509     Объявляет — KeyType* FoundKey = nullptr;
510     Цикл — for (auto It = Map.CreateKeyIterator(Key); It; ++It)
512       Вызывает check(!FoundKey)
513       Вызывает check(It->Key == Key)
514       Вызывает check(Map.Get(It.GetId()) == *It)
515       Записывает в FoundKey значение &It->Key
516       Записывает в It->Value.Str значение ReplacedValue
520     Вызывает check(FoundKey == FoundConstKey)
521     Если (FoundConstKey)
523       Вызывает check(KeyValue >= 0 && KeyValue < Count)
524       Вызывает check(Map[Key].Str == ReplacedValue)
526     Иначе
528       Вызывает check(KeyValue < 0 || KeyValue >= Count)
```

<a id="sym-1189219"></a>

## __anon7ce519c60111::RunMapTests::__anon7ce519c60202

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 396 · function

```
__anon7ce519c60111::RunMapTests::__anon7ce519c60202()
```

Лямбда AST · строки 396–401

```
395 Захват лямбды — [&Map]
397 Вызывает CheckContainerNum(Map)
398 Вызывает CheckContainerEnds(Map)
399 Вызывает CheckContainerElements(Map)
400 Вызывает CheckContainerSelfEquality(Map)
```

<a id="sym-1189220"></a>

## __anon7ce519c60111::RunSetTests

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 536 · function

```
void __anon7ce519c60111::RunSetTests()
```

AST · строки 536–790

```
538 Объявляет — SetType Set;
540 Объявляет — int32 MaxNum = 0;
541 Объявляет — SIZE_T MaxAllocatedSize = 0;
542 Объявляет — const SIZE_T InitialAllocatedSize = Set.GetAllocatedSize();
544 Вызывает ContainerTestStats.Reset()
546 Объявляет — auto CheckSet = [](SetType& Set) { CheckContainerNum(Set); CheckContainerEnds(Set); CheckContainerElements(Set); CheckContainerSelfEquality(Set); if constexpr (bSorted) { CheckContainerSorted(Set); } };
560 Цикл — for (int32 Count = 0; Count < MAX_TEST_OBJECTS - 1; Count += MAX_TEST_OBJECTS_STEP)
562   Цикл — for (int32 N = 0; N != Count; ++N)
564     Вызывает Set.Add(TestKeyGenerator<KeyType>::GetKey(N))
565     Вызывает CheckSet(Set)
567   Записывает в MaxNum значение Set.Num()
568   Записывает в MaxAllocatedSize значение Set.GetAllocatedSize()
570   Цикл — for (int32 N = 0; N != Count; ++N)
572     Объявляет — auto* ElementPtr = Set.FindArbitraryElement();
573     Вызывает check(ElementPtr)
574     Вызывает check(Set.Remove(*ElementPtr) == 1)
575     Вызывает CheckSet(Set)
578   Вызывает check(Set.IsEmpty())
580   Цикл — for (int32 N = 0; N != Count; ++N)
582     Вызывает Set.Add(TestKeyGenerator<KeyType>::GetKey((Count - 1) - N))
583     Вызывает CheckSet(Set)
586   Цикл — for (int32 N = 0; N != Count; ++N)
588     Объявляет — auto* ElementPtr = Set.FindArbitraryElement();
589     Вызывает check(ElementPtr)
590     Вызывает check(Set.Remove(*ElementPtr) == 1)
591     Вызывает CheckSet(Set)
594   Вызывает check(Set.IsEmpty())
600 Вызывает Set.Empty()
601 Вызывает CheckSet(Set)
602 Вызывает check(Set.GetAllocatedSize() == InitialAllocatedSize)
605 Цикл — for (int32 N = 0; N < MaxNum; ++N)
607   Вызывает Set.Add(TestKeyGenerator<KeyType>::GetKey(N))
609 Вызывает CheckSet(Set)
610 Вызывает check(Set.GetAllocatedSize() == MaxAllocatedSize)
614 Объявляет — SIZE_T PrevAllocatedSize = Set.GetAllocatedSize();
615 Цикл — for (int32 N = MaxNum - 1; N >= MaxNum / 4; --N)
617   Объявляет — auto* ElementPtr = Set.FindArbitraryElement();
618   Вызывает check(ElementPtr)
619   Вызывает Set.Remove(*ElementPtr)
620   Вызывает Set.Shrink()
621   Вызывает CheckSet(Set)
622   Вызывает check(Set.GetAllocatedSize() <= PrevAllocatedSize)
623   Записывает в PrevAllocatedSize значение Set.GetAllocatedSize()
628 Вызывает Set.Empty()
629 Вызывает check(Set.IsEmpty())
630 Вызывает check(Set.GetAllocatedSize() == InitialAllocatedSize)
635 Операция — static_assert(std::is_same_v<decltype(*Set.CreateIterator ()), KeyType&>);
636 Операция — static_assert(std::is_same_v<decltype(*Set.CreateConstIterator()), const KeyType&>);
638 Цикл — for (int32 Count = 0; Count < MAX_TEST_OBJECTS - 1; Count += MAX_TEST_OBJECTS_STEP)
640   Вызывает Set.Empty()
641   Вызывает CheckSet(Set)
643   Цикл — for (int32 N = 0; N != Count; ++N)
645     Вызывает Set.Add(TestKeyGenerator<KeyType>::GetKey(N))
646     Вызывает CheckSet(Set)
650   Объявляет — SetType Clone = Set;
651   Цикл — for (auto It = Set.CreateConstIterator(); It; ++It)
653     Вызывает check(Clone.Contains(*It))
654     Вызывает check(Clone.Remove(*It) == 1)
656   Вызывает check(Clone.IsEmpty())
659   Записывает в Clone значение Set
660   Цикл — for (auto It = Set.CreateConstIterator(); It; ++It)
662     Вызывает check(Clone.Contains(*It))
663     Вызывает check(Clone.Remove(*It) == 1)
665   Вызывает check(Clone.IsEmpty())
671 Объявляет — auto TestAppend = [&CheckSet](std::initializer_list<KeyType> InitSet, std::initializer_list<KeyType> Append, std::initializer_list<KeyType> ExpectedResult) { auto CheckSetEquals = [&CheckSet](SetType& Set, std::initializer_list<KeyType> ExpectedResult) { // Check set integrity CheckSet(Set); // Check if constexpr (bSorted) { TArray<KeyType> ExpectedResultArray = ExpectedResult; ExpectedResultArray.Sort(); check(Set.Array() == ExpectedResultArray); } else { // Check every expected result value is there and no more for (const KeyType& Key : ExpectedResult) { check(Set.Remove(Key) == 1); } check(Set.IsEmpty()); } }; SetType DestSet; TArray<KeyType> SrcArray = Append; // Check append by copy { DestSet = InitSet; // Copy elements to set DestSet.Append(SrcArray); // Check that the source is unchanged check(SrcArray == TArray<KeyType>(Append)); // Check that the set contains the expected values (this may mutate the set) CheckSetEquals(DestSet, ExpectedResult); } // Check append by move { DestSet = InitSet; // Copy elements to set DestSet.Append(SrcArray); // Check that the source is unchanged check(SrcArray == TArray<KeyType>(Append)); // Check that the set contains the expected values (this may mutate the set) CheckSetEquals(DestSet, ExpectedResult); } };
729 Объявляет — const KeyType Key1 = TestKeyGenerator<KeyType>::GetKey(1);
730 Объявляет — const KeyType Key2 = TestKeyGenerator<KeyType>::GetKey(2);
731 Объявляет — const KeyType Key3 = TestKeyGenerator<KeyType>::GetKey(3);
732 Объявляет — const KeyType Key4 = TestKeyGenerator<KeyType>::GetKey(4);
733 Объявляет — const KeyType Key5 = TestKeyGenerator<KeyType>::GetKey(5);
734 Объявляет — const KeyType Key7 = TestKeyGenerator<KeyType>::GetKey(7);
735 Вызывает TestAppend( {}, { Key1, Key2, Key3, Key4, Key5 }, { Key1, Key2, Key3, Key4, Key5 } )
742 Вызывает TestAppend( {}, { Key3, Key5, Key1, Key2, Key4 }, { Key1, Key2, Key3, Key4, Key5 } )
749 Вызывает TestAppend( {}, { Key1, Key1, Key2, Key3, Key3, Key3, Key4, Key5, Key5 }, { Key1, Key2, Key3, Key4, Key5 } )
756 Вызывает TestAppend( {}, { Key3, Key5, Key1, Key1, Key4, Key2, Key5, Key4, Key3, Key1 }, { Key1, Key2, Key3, Key4, Key5 } )
763 Вызывает TestAppend( { Key1, Key5, Key7 }, { Key1, Key2, Key3, Key4, Key5 }, { Key1, Key2, Key3, Key4, Key5, Key7 } )
770 Вызывает TestAppend( { Key1, Key5, Key7 }, { Key3, Key5, Key1, Key2, Key4 }, { Key1, Key2, Key3, Key4, Key5, Key7 } )
777 Вызывает TestAppend( { Key1, Key5, Key7 }, { Key1, Key1, Key2, Key3, Key3, Key3, Key4, Key5, Key5 }, { Key1, Key2, Key3, Key4, Key5, Key7 } )
784 Вызывает TestAppend( { Key1, Key5, Key7 }, { Key3, Key5, Key1, Key1, Key4, Key2, Key5, Key4, Key3, Key1 }, { Key1, Key2, Key3, Key4, Key5, Key7 } )
```

<a id="sym-1189221"></a>

## __anon7ce519c60111::RunSetTests::__anon7ce519c60302

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 547 · function

```
__anon7ce519c60111::RunSetTests::__anon7ce519c60302(SetType& Set)
```

Лямбда AST · строки 547–556

```
546 Захват лямбды — []
548 Вызывает CheckContainerNum(Set)
549 Вызывает CheckContainerEnds(Set)
550 Вызывает CheckContainerElements(Set)
551 Вызывает CheckContainerSelfEquality(Set)
552 Если (bSorted)
554   Вызывает CheckContainerSorted(Set)
```

<a id="sym-1189222"></a>

## __anon7ce519c60111::RunSetTests::__anon7ce519c60402

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 672 · function

```
__anon7ce519c60111::RunSetTests::__anon7ce519c60402(std::initializer_list<KeyType> InitSet, std::initializer_list<KeyType> Append, std::initializer_list<KeyType> ExpectedResult)
```

Лямбда AST · строки 672–726

```
671 Захват лямбды — [&CheckSet]
673 Объявляет — auto CheckSetEquals = [&CheckSet](SetType& Set, std::initializer_list<KeyType> ExpectedResult) { // Check set integrity CheckSet(Set); // Check if constexpr (bSorted) { TArray<KeyType> ExpectedResultArray = ExpectedResult; ExpectedResultArray.Sort(); check(Set.Array() == ExpectedResultArray); } else { // Check every expected result value is there and no more for (const KeyType& Key : ExpectedResult) { check(Set.Remove(Key) == 1); } check(Set.IsEmpty()); } };
696 Объявляет — SetType DestSet;
697 Объявляет — TArray<KeyType> SrcArray = Append;
701 Записывает в DestSet значение InitSet
704 Вызывает DestSet.Append(SrcArray)
707 Вызывает check(SrcArray == TArray<KeyType>(Append))
710 Вызывает CheckSetEquals(DestSet, ExpectedResult)
715 Записывает в DestSet значение InitSet
718 Вызывает DestSet.Append(SrcArray)
721 Вызывает check(SrcArray == TArray<KeyType>(Append))
724 Вызывает CheckSetEquals(DestSet, ExpectedResult)
```

<a id="sym-1189223"></a>

## __anon7ce519c60111::RunSetTests::__anon7ce519c60402::__anon7ce519c60502

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 674 · function

```
__anon7ce519c60111::RunSetTests::__anon7ce519c60402::__anon7ce519c60502(SetType& Set, std::initializer_list<KeyType> ExpectedResult)
```

Лямбда AST · строки 674–694

```
673 Захват лямбды — [&CheckSet]
676 Вызывает CheckSet(Set)
679 Если (bSorted)
681   Объявляет — TArray<KeyType> ExpectedResultArray = ExpectedResult;
682   Вызывает ExpectedResultArray.Sort()
683   Вызывает check(Set.Array() == ExpectedResultArray)
685 Иначе
688   Перебор — for (const KeyType& Key : ExpectedResult)
690     Вызывает check(Set.Remove(Key) == 1)
692   Вызывает check(Set.IsEmpty())
```

<a id="sym-1189224"></a>

## __anon7ce519c60111::RunMapConsistencyTests

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 795 · function

```
void __anon7ce519c60111::RunMapConsistencyTests()
```

AST · строки 795–836

```
797 Объявляет — MapType Map;
801 Объявляет — const KeyType Key0 = TestKeyGenerator<KeyType>::GetKey(0);
802 Объявляет — const KeyType Key1 = TestKeyGenerator<KeyType>::GetKey(1);
803 Объявляет — const KeyType Key2 = TestKeyGenerator<KeyType>::GetKey(2);
804 Объявляет — const FContainerTestValueType Value = FContainerTestValueType(TEXT("New Value"));
805 Вызывает Map.Add(Key0, Value)
806 Вызывает Map.Add(Key1, Value)
807 Вызывает Map.Add(Key2, Value)
808 Объявляет — const FContainerTestValueType* ValuePtr0 = Map.Find(Key0);
809 Объявляет — const FContainerTestValueType* ValuePtr1 = Map.Find(Key1);
810 Объявляет — const FContainerTestValueType* ValuePtr2 = Map.Find(Key2);
811 Вызывает check(ValuePtr0 != nullptr)
812 Вызывает check(ValuePtr1 != nullptr)
813 Вызывает check(ValuePtr2 != nullptr)
814 Вызывает check(Map.Remove(Key1) == 1)
815 Вызывает check(Map.Remove(Key2) == 1)
817 Если (requires { Map.SortFreeList(); })
824   Вызывает Map.SortFreeList()
825   Вызывает Map.Add(Key1, Value)
826   Вызывает Map.Add(Key2, Value)
827   Объявляет — const FContainerTestValueType* NewValuePtr0 = Map.Find(Key0);
828   Объявляет — const FContainerTestValueType* NewValuePtr1 = Map.Find(Key1);
829   Объявляет — const FContainerTestValueType* NewValuePtr2 = Map.Find(Key2);
831   Вызывает check(ValuePtr0 == NewValuePtr0)
832   Вызывает check(ValuePtr1 == NewValuePtr1)
833   Вызывает check(ValuePtr2 == NewValuePtr2)
```

<a id="sym-1189225"></a>

## __anon7ce519c60111::RunEmptyContainerSelfEqualityTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 839 · function

```
void __anon7ce519c60111::RunEmptyContainerSelfEqualityTest()
```

AST · строки 839–843

```
841 Объявляет — Container Cont;
842 Вызывает CheckContainerSelfEquality(Cont)
```

<a id="sym-1189226"></a>

## __anon7ce519c60111::RunMapPerformanceTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 846 · function

```
void __anon7ce519c60111::RunMapPerformanceTest(const FString & Description,int32 NumObjects,int32 NumOperations)
```

AST · строки 846–887

```
848 Вызывает ContainerTestStats.Reset()
850 Объявляет — MapType Map;
851 Объявляет — FRandomStream RandomStream(RANDOM_SEED);
854 Объявляет — TArray<KeyType> KeyArray;
855 Вызывает KeyArray.Reserve(NumObjects)
857 Цикл — for (int32 i = 0; i < NumObjects; i++)
859   Вызывает KeyArray.Add(TestKeyGenerator<KeyType>::GetKey(i))
862 Цикл — for (int32 i = 0; i < NumObjects; i++)
864   Объявляет — int32 SwapIndex = RandomStream.RandRange(0, NumObjects - 1);
865   Если (i != SwapIndex)
867     Вызывает KeyArray.Swap(i, SwapIndex)
871 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%s objects=%d count=%d"), *Description, NumObjects, NumOperations), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
874 Цикл — for (int32 i = 0; i < NumObjects; i++)
876   Вызывает Map.Add(KeyArray[i], FString("New Value"))
880 Цикл — for (int32 i = 0; i < NumOperations; i++)
882   Объявляет — KeyType& Key = KeyArray[RandomStream.RandRange(0, NumObjects - 1)];
884   Объявляет — FString* FoundValue = Map.Find(Key);
885   Вызывает check(FoundValue)
```

<a id="sym-1189227"></a>

## __anon7ce519c60111::RunSetPerformanceTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 890 · function

```
void __anon7ce519c60111::RunSetPerformanceTest(const FString & Description,int32 NumObjects,int32 NumOperations)
```

AST · строки 890–931

```
892 Вызывает ContainerTestStats.Reset()
894 Объявляет — SetType Set;
895 Объявляет — FRandomStream RandomStream(RANDOM_SEED);
898 Объявляет — TArray<KeyType> KeyArray;
899 Вызывает KeyArray.Reserve(NumObjects)
901 Цикл — for (int32 i = 0; i < NumObjects; i++)
903   Вызывает KeyArray.Add(TestKeyGenerator<KeyType>::GetKey(i))
906 Цикл — for (int32 i = 0; i < NumObjects; i++)
908   Объявляет — int32 SwapIndex = RandomStream.RandRange(0, NumObjects - 1);
909   Если (i != SwapIndex)
911     Вызывает KeyArray.Swap(i, SwapIndex)
915 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%s objects=%d count=%d"), *Description, NumObjects, NumOperations), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
918 Цикл — for (int32 i = 0; i < NumObjects; i++)
920   Вызывает Set.Add(KeyArray[i])
924 Цикл — for (int32 i = 0; i < NumOperations; i++)
926   Объявляет — KeyType& Key = KeyArray[RandomStream.RandRange(0, NumObjects - 1)];
928   Объявляет — bool FoundValue = Set.Contains(Key);
929   Вызывает check(FoundValue)
```

<a id="sym-1189228"></a>

## __anon7ce519c60111::FCaseSensitiveLookupKeyFuncs::GetSetKey

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 936 · function

```
const FString & __anon7ce519c60111::FCaseSensitiveLookupKeyFuncs::GetSetKey(const TPair<FString,TValueType> & Element)
```

Границы Ctags · строки 936–939

```
938 Возвращает Element.Key
```

<a id="sym-1189229"></a>

## __anon7ce519c60111::FCaseSensitiveLookupKeyFuncs::Matches

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 940 · function

```
bool __anon7ce519c60111::FCaseSensitiveLookupKeyFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–943

```
942 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1189230"></a>

## __anon7ce519c60111::FCaseSensitiveLookupKeyFuncs::GetKeyHash

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 944 · function

```
uint32 __anon7ce519c60111::FCaseSensitiveLookupKeyFuncs::GetKeyHash(const FString & Key)
```

AST · строки 944–947

```
946 Возвращает FCrc::StrCrc32<TCHAR>(*Key)
```

<a id="sym-1189231"></a>

## __anon7ce519c60111::RunGetRefTests

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 950 · function

```
void __anon7ce519c60111::RunGetRefTests()
```

AST · строки 950–982

```
953 Объявляет — TArray<FString> Arr;
954 Объявляет — FString* Str1 = &Arr.AddDefaulted_GetRef();
955 Вызывает check(Str1->IsEmpty())
956 Вызывает check(Str1 == &Arr.Last())
958 Объявляет — FString* Str2 = &Arr.AddZeroed_GetRef();
959 Вызывает check(Str2->IsEmpty())
960 Вызывает check(Str2 == &Arr.Last())
962 Объявляет — FString* Str3 = &Arr.Add_GetRef(TEXT("Abc"));
963 Вызывает check(*Str3 == TEXT("Abc"))
964 Вызывает check(Str3 == &Arr.Last())
966 Объявляет — FString* Str4 = &Arr.Emplace_GetRef(TEXT("Def"));
967 Вызывает check(*Str4 == TEXT("Def"))
968 Вызывает check(Str4 == &Arr.Last())
970 Объявляет — FString* Str5 = &Arr.EmplaceAt_GetRef(3, TEXT("Ghi"));
971 Вызывает check(*Str5 == TEXT("Ghi"))
972 Вызывает check(Str5 == &Arr[3])
974 Объявляет — FString* Str6 = &Arr.InsertDefaulted_GetRef(2);
975 Вызывает check(Str6->IsEmpty())
976 Вызывает check(Str6 == &Arr[2])
978 Объявляет — FString* Str7 = &Arr.InsertZeroed_GetRef(4);
979 Вызывает check(Str7->IsEmpty())
980 Вызывает check(Str7 == &Arr[4])
```

<a id="sym-1189232"></a>

## RunSetTestsWithType

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 986 · function

```
void RunSetTestsWithType()
```

AST · строки 986–995

```
988 Вызывает RunSetTests<TSet<T>, T>()
989 Вызывает RunSetTests<TSet<T, DefaultKeyFuncs<T>, TInlineSetAllocator<32>>, T>()
990 Вызывает RunSetTests<TSet<T, DefaultKeyFuncs<T>, TFixedSetAllocator<64>>, T>()
992 Вызывает RunSetTests<TSortedSet<T>, T, true>()
993 Вызывает RunSetTests<TSortedSet<T, TInlineAllocator<32>>, T, true>()
994 Вызывает RunSetTests<TSortedSet<T, TFixedAllocator<64>>, T, true>()
```

<a id="sym-1189233"></a>

## RunSetEmplaceSingleTestsWithType

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 998 · function

```
void RunSetEmplaceSingleTestsWithType()
```

AST · строки 998–1090

```
1001 Цикл — for (int32 Count = 1; Count < MAX_TEST_OBJECTS; Count += MAX_TEST_OBJECTS_STEP)
1003   Объявляет — SetType Set;
1005   Цикл — for (int32 N = 0; N != Count; ++N)
1007     Вызывает check(Set.Num() == N)
1009     Объявляет — KeyType Key = TestKeyGenerator<KeyType>::GetKey(N);
1011     Объявляет — bool bAlreadyInSet = false;
1012     Объявляет — FSetElementId ElementId = Set.Emplace(Key, &bAlreadyInSet);
1013     Вызывает check(!bAlreadyInSet)
1014     Вызывает check(Set.IsValidId(ElementId))
1015     Вызывает check(Set.Get(ElementId) == Key)
1016     Вызывает check(Set.Contains(Key))
1018     Объявляет — FSetElementId RepeatedElementId = Set.Emplace(Key, &bAlreadyInSet);
1019     Вызывает check(bAlreadyInSet)
1020     Вызывает check(ElementId == RepeatedElementId)
1021     Вызывает check(Set.IsValidId(ElementId))
1022     Вызывает check(Set.Get(ElementId) == Key)
1023     Вызывает check(Set.Contains(Key))
1026   Вызывает check(Set.Num() == Count)
1028   Цикл — for (int32 N = 0; N != Count; ++N)
1030     Вызывает check(Set.Num() == Count - N)
1032     Объявляет — KeyType Key = TestKeyGenerator<KeyType>::GetKey(N);
1034     Вызывает check(Set.Contains(Key))
1035     Вызывает check(Set.Remove(Key) == 1)
1037     Вызывает check(!Set.Contains(Key))
1038     Вызывает check(Set.Remove(Key) == 0)
1041   Вызывает check(Set.IsEmpty())
1042   Вызывает check(Set.Num() == 0)
1046 Цикл — for (int32 Count = 1; Count < MAX_TEST_OBJECTS; Count += MAX_TEST_OBJECTS_STEP)
1048   Объявляет — SetType Set;
1050   Цикл — for (int32 N = 0; N != Count; ++N)
1052     Вызывает check(Set.Num() == N)
1054     Объявляет — KeyType Key = TestKeyGenerator<KeyType>::GetKey(N);
1056     Объявляет — TPair<FSetElementId, bool> EmplaceResult = Set.Emplace(InPlace, Key);
1057     Объявляет — const auto& [ElementId, bAlreadyInSet] = EmplaceResult;
1058     Вызывает check(!bAlreadyInSet)
1059     Вызывает check(Set.IsValidId(ElementId))
1060     Вызывает check(Set.Get(ElementId) == Key)
1061     Вызывает check(Set.Contains(Key))
1063     Объявляет — TPair<FSetElementId, bool> RepeatedEmplaceResult = Set.Emplace(InPlace, Key);
1064     Объявляет — const auto& [RepeatedElementId, bRepeatedAlreadyInSet] = RepeatedEmplaceResult;
1065     Вызывает check(bRepeatedAlreadyInSet)
1066     Вызывает check(ElementId == RepeatedElementId)
1067     Вызывает check(Set.IsValidId(ElementId))
1068     Вызывает check(Set.Get(ElementId) == Key)
1069     Вызывает check(Set.Contains(Key))
1072   Вызывает check(Set.Num() == Count)
1074   Цикл — for (int32 N = 0; N != Count; ++N)
1076     Вызывает check(Set.Num() == Count - N)
1078     Объявляет — KeyType Key = TestKeyGenerator<KeyType>::GetKey(N);
1080     Вызывает check(Set.Contains(Key))
1081     Вызывает check(Set.Remove(Key) == 1)
1083     Вызывает check(!Set.Contains(Key))
1084     Вызывает check(Set.Remove(Key) == 0)
1087   Вызывает check(Set.IsEmpty())
1088   Вызывает check(Set.Num() == 0)
```

<a id="sym-1189234"></a>

## RunSetEmplaceDoubleTestsWithType

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1093 · function

```
void RunSetEmplaceDoubleTestsWithType()
```

AST · строки 1093–1144

```
1096 Цикл — for (int32 Count = 1; Count < MAX_TEST_OBJECTS; Count += MAX_TEST_OBJECTS_STEP)
1098   Объявляет — SetType Set;
1100   Цикл — for (int32 N = 0; N != Count; ++N)
1102     Вызывает check(Set.Num() == N)
1104     Объявляет — Key0Type Key0 = TestKeyGenerator<Key0Type>::GetKey(N);
1105     Объявляет — Key1Type Key1 = TestKeyGenerator<Key1Type>::GetKey(N + 100);
1106     Объявляет — TPair<Key0Type, Key1Type> Key{Key0, Key1};
1108     Объявляет — TPair<FSetElementId, bool> EmplaceResult = Set.Emplace(InPlace, Key0, Key1);
1109     Объявляет — const auto& [ElementId, bAlreadyInSet] = EmplaceResult;
1110     Вызывает check(!bAlreadyInSet)
1111     Вызывает check(Set.IsValidId(ElementId))
1112     Вызывает check(Set.Get(ElementId) == Key)
1113     Вызывает check(Set.Contains(Key))
1115     Объявляет — TPair<FSetElementId, bool> RepeatedEmplaceResult = Set.Emplace(InPlace, Key0, Key1);
1116     Объявляет — const auto& [RepeatedElementId, bRepeatedAlreadyInSet] = RepeatedEmplaceResult;
1117     Вызывает check(bRepeatedAlreadyInSet)
1118     Вызывает check(ElementId == RepeatedElementId)
1119     Вызывает check(Set.IsValidId(ElementId))
1120     Вызывает check(Set.Get(ElementId) == Key)
1121     Вызывает check(Set.Contains(Key))
1124   Вызывает check(Set.Num() == Count)
1126   Цикл — for (int32 N = 0; N != Count; ++N)
1128     Вызывает check(Set.Num() == Count - N)
1130     Объявляет — Key0Type Key0 = TestKeyGenerator<Key0Type>::GetKey(N);
1131     Объявляет — Key1Type Key1 = TestKeyGenerator<Key1Type>::GetKey(N + 100);
1132     Объявляет — TPair<Key0Type, Key1Type> Key{Key0, Key1};
1134     Вызывает check(Set.Contains(Key))
1135     Вызывает check(Set.Remove(Key) == 1)
1137     Вызывает check(!Set.Contains(Key))
1138     Вызывает check(Set.Remove(Key) == 0)
1141   Вызывает check(Set.IsEmpty())
1142   Вызывает check(Set.Num() == 0)
```

<a id="sym-1189235"></a>

## FContainersSmokeTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1147 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainersSmokeTest,"System.Core.Containers.Smoke",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FContainersSmokeTest::RunTest(const FString & Parameters)
```

AST · строки 1147–1166

```
1149 Вызывает RunMapTests<TMap<int32, FContainerTestValueType>, int32>()
1150 Вызывает RunMapTests<TMap<int32, FContainerTestValueType, TInlineSetAllocator<32>>, int32>()
1151 Вызывает RunMapTests<TMap<int32, FContainerTestValueType, TFixedSetAllocator<64>>, int32>()
1153 Вызывает RunMapTests<TSortedMap<int32, FContainerTestValueType>, int32>()
1154 Вызывает RunMapTests<TSortedMap<int32, FContainerTestValueType, TInlineAllocator<32>>, int32>()
1155 Вызывает RunMapTests<TSortedMap<int32, FContainerTestValueType, TFixedAllocator<64>>, int32>()
1157 Вызывает RunSetTestsWithType<int32>()
1159 Вызывает RunSetEmplaceSingleTestsWithType<TSet<int32>, int32>()
1160 Вызывает RunSetEmplaceSingleTestsWithType<TSet<FString>, FString>()
1162 Вызывает RunSetEmplaceDoubleTestsWithType<TSet<TPair<int32, FString>>, int32, FString>()
1163 Вызывает RunSetEmplaceDoubleTestsWithType<TSet<TPair<FName, FName>>, FName, FName>()
1165 Возвращает true
```

<a id="sym-1189236"></a>

## FContainersFullTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1169 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainersFullTest,"System.Core.Containers.Full",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FContainersFullTest::RunTest(const FString & Parameters)
```

AST · строки 1169–1225

```
1171 Вызывает RunPadToNumTests<TArray<int32>>(5, 7)
1172 Вызывает RunPadToNumTests<TArray<FString>>("Hello", "World")
1174 Вызывает RunMapTests<TMap<int32, FContainerTestValueType>, int32>()
1175 Вызывает RunMapTests<TMap<FName, FContainerTestValueType>, FName>()
1176 Вызывает RunMapTests<TMap<FString, FContainerTestValueType>, FString>()
1177 Вызывает RunMapTests<TMap<int32, FContainerTestValueType, TInlineSetAllocator<32>>, int32>()
1178 Вызывает RunMapTests<TMap<int32, FContainerTestValueType, TInlineSetAllocator<64>>, int32>()
1179 Вызывает RunMapTests<TMap<int32, FContainerTestValueType, TFixedSetAllocator<64>>, int32>()
1180 Вызывает RunMapTests<TMap<FString, FContainerTestValueType, FDefaultSetAllocator, FCaseSensitiveLookupKeyFuncs<FContainerTestValueType>>, FString>()
1182 Вызывает RunMapConsistencyTests<TMap<int32, FContainerTestValueType>, int32>()
1183 Вызывает RunMapConsistencyTests<TMap<int32, FContainerTestValueType, TInlineSetAllocator<32>>, int32>()
1184 Вызывает RunMapConsistencyTests<TMap<int32, FContainerTestValueType, TFixedSetAllocator<64>>, int32>()
1186 Вызывает RunMapTests<TSortedMap<int32, FContainerTestValueType>, int32>()
1187 Вызывает RunMapTests<TSortedMap<FName, FContainerTestValueType, FDefaultAllocator, FNameLexicalLess>, FName>()
1188 Вызывает RunMapTests<TSortedMap<FString, FContainerTestValueType>, FString>()
1189 Вызывает RunMapTests<TSortedMap<FString, FContainerTestValueType, TInlineAllocator<64>>, FString>()
1191 Вызывает RunEmptyContainerSelfEqualityTest<TArray<int32>>()
1193 Вызывает RunSetTestsWithType<int32>()
1194 Вызывает RunSetTestsWithType<FString>()
1195 Вызывает RunSetTestsWithType<TPair<int32, int16>>()
1196 Вызывает RunSetTestsWithType<TPair<FString, FString>>()
1198 Вызывает RunSetEmplaceSingleTestsWithType<TSet<int32>, int32>()
1199 Вызывает RunSetEmplaceSingleTestsWithType<TSet<FString>, FString>()
1200 Вызывает RunSetEmplaceSingleTestsWithType<TSet<FName>, FName>()
1202 Вызывает RunSetEmplaceDoubleTestsWithType<TSet<TPair<FString, int32>>, FString, int32>()
1203 Вызывает RunSetEmplaceDoubleTestsWithType<TSet<TPair<int32, FString>>, int32, FString>()
1204 Вызывает RunSetEmplaceDoubleTestsWithType<TSet<TPair<FName, FName>>, FName, FName>()
1208 Объявляет — TSortedMap<FName, int32, FDefaultAllocator, FNameFastLess> NameMap;
1209 Вызывает NameMap.Add(NAME_NameProperty)
1210 Вызывает NameMap.Add(NAME_FloatProperty)
1211 Вызывает NameMap.Add(NAME_None)
1212 Вызывает NameMap.Add(NAME_IntProperty)
1214 Объявляет — auto It = NameMap.CreateConstIterator();
1216 Вызывает check(It->Key == NAME_None)
1216 Операция — ++It
1217 Вызывает check(It->Key == NAME_IntProperty)
1217 Операция — ++It
1218 Вызывает check(It->Key == NAME_FloatProperty)
1218 Операция — ++It
1219 Вызывает check(It->Key == NAME_NameProperty)
1219 Операция — ++It
1220 Вызывает check(!It)
1222 Вызывает RunGetRefTests()
1224 Возвращает true
```

<a id="sym-1189237"></a>

## FContainerPerformanceTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1228 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainerPerformanceTest,"System.Core.Containers.Performance",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FContainerPerformanceTest::RunTest(const FString & Parameters)
```

AST · строки 1228–1275

```
1230 Вызывает RunMapPerformanceTest<TMap<int32, FString>, int32>(TEXT("TMap int32"), 1, 1000000)
1231 Вызывает RunMapPerformanceTest<TMap<int32, FString>, int32>(TEXT("TMap int32"), 10, 1000000)
1232 Вызывает RunMapPerformanceTest<TMap<int32, FString>, int32>(TEXT("TMap int32"), 100, 1000000)
1233 Вызывает RunMapPerformanceTest<TMap<int32, FString>, int32>(TEXT("TMap int32"), 1000, 1000000)
1234 Вызывает RunMapPerformanceTest<TMap<int32, FString>, int32>(TEXT("TMap int32"), 10000, 1000000)
1236 Вызывает RunMapPerformanceTest<TMap<FName, FString>, FName>(TEXT("TMap FName"), 1, 1000000)
1237 Вызывает RunMapPerformanceTest<TMap<FName, FString>, FName>(TEXT("TMap FName"), 10, 1000000)
1238 Вызывает RunMapPerformanceTest<TMap<FName, FString>, FName>(TEXT("TMap FName"), 100, 1000000)
1239 Вызывает RunMapPerformanceTest<TMap<FName, FString>, FName>(TEXT("TMap FName"), 1000, 1000000)
1240 Вызывает RunMapPerformanceTest<TMap<FName, FString>, FName>(TEXT("TMap FName"), 10000, 1000000)
1242 Вызывает RunMapPerformanceTest<TMap<FString, FString>, FString>(TEXT("TMap FString"), 1, 1000000)
1243 Вызывает RunMapPerformanceTest<TMap<FString, FString>, FString>(TEXT("TMap FString"), 10, 1000000)
1244 Вызывает RunMapPerformanceTest<TMap<FString, FString>, FString>(TEXT("TMap FString"), 100, 1000000)
1245 Вызывает RunMapPerformanceTest<TMap<FString, FString>, FString>(TEXT("TMap FString"), 1000, 1000000)
1246 Вызывает RunMapPerformanceTest<TMap<FString, FString>, FString>(TEXT("TMap FString"), 10000, 1000000)
1248 Вызывает RunMapPerformanceTest<TSortedMap<int32, FString>, int32>(TEXT("TSortedMap int32"), 1, 1000000)
1249 Вызывает RunMapPerformanceTest<TSortedMap<int32, FString>, int32>(TEXT("TSortedMap int32"), 10, 1000000)
1250 Вызывает RunMapPerformanceTest<TSortedMap<int32, FString>, int32>(TEXT("TSortedMap int32"), 100, 1000000)
1251 Вызывает RunMapPerformanceTest<TSortedMap<int32, FString>, int32>(TEXT("TSortedMap int32"), 1000, 1000000)
1252 Вызывает RunMapPerformanceTest<TSortedMap<int32, FString>, int32>(TEXT("TSortedMap int32"), 10000, 1000000)
1254 Вызывает RunMapPerformanceTest<TSortedMap<FName, FString, FDefaultAllocator, FNameLexicalLess>, FName>(TEXT("TSortedMap FName"), 1, 1000000)
1255 Вызывает RunMapPerformanceTest<TSortedMap<FName, FString, FDefaultAllocator, FNameLexicalLess>, FName>(TEXT("TSortedMap FName"), 10, 1000000)
1256 Вызывает RunMapPerformanceTest<TSortedMap<FName, FString, FDefaultAllocator, FNameLexicalLess>, FName>(TEXT("TSortedMap FName"), 100, 1000000)
1257 Вызывает RunMapPerformanceTest<TSortedMap<FName, FString, FDefaultAllocator, FNameLexicalLess>, FName>(TEXT("TSortedMap FName"), 1000, 1000000)
1258 Вызывает RunMapPerformanceTest<TSortedMap<FName, FString, FDefaultAllocator, FNameLexicalLess>, FName>(TEXT("TSortedMap FName"), 10000, 1000000)
1260 Вызывает RunMapPerformanceTest<TSortedMap<FString, FString>, FString>(TEXT("TSortedMap FString"), 1, 1000000)
1261 Вызывает RunMapPerformanceTest<TSortedMap<FString, FString>, FString>(TEXT("TSortedMap FString"), 10, 1000000)
1262 Вызывает RunMapPerformanceTest<TSortedMap<FString, FString>, FString>(TEXT("TSortedMap FString"), 100, 1000000)
1263 Вызывает RunMapPerformanceTest<TSortedMap<FString, FString>, FString>(TEXT("TSortedMap FString"), 1000, 1000000)
1264 Вызывает RunMapPerformanceTest<TSortedMap<FString, FString>, FString>(TEXT("TSortedMap FString"), 10000, 1000000)
1266 Вызывает RunSetPerformanceTest<TSet<FName>, FName>(TEXT("TSet FName"), 1, 1000000)
1267 Вызывает RunSetPerformanceTest<TSet<FName>, FName>(TEXT("TSet FName"), 10, 1000000)
1268 Вызывает RunSetPerformanceTest<TSet<FName>, FName>(TEXT("TSet FName"), 100, 1000000)
1270 Вызывает RunSetPerformanceTest<TArray<FName>, FName>(TEXT("TArray FName"), 1, 1000000)
1271 Вызывает RunSetPerformanceTest<TArray<FName>, FName>(TEXT("TArray FName"), 10, 1000000)
1272 Вызывает RunSetPerformanceTest<TArray<FName>, FName>(TEXT("TArray FName"), 100, 1000000)
1274 Возвращает true
```

<a id="sym-1189238"></a>

## ContainersTSetTest::FRecorder::FRecorder

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1281 · function

```
ContainersTSetTest::FRecorder::FRecorder(uint32 InKey=0,uint32 InPayload=0)
```

AST · строки 1281–1286

```
1282 Инициализирует — : Id(NextId++) , Key(InKey) , Payload(InPayload)
1285 Пустое тело функции.
```

<a id="sym-1189239"></a>

## ContainersTSetTest::FRecorder::FRecorder

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1287 · function

```
ContainersTSetTest::FRecorder::FRecorder(const FRecorder & Other)
```

AST · строки 1287–1294

```
1288 Инициализирует — : Id(NextId++) , Key(Other.Key) , Payload(Other.Payload) , NumCopies(Other.NumCopies+1) , NumMoves(Other.NumMoves)
1293 Пустое тело функции.
```

<a id="sym-1189240"></a>

## ContainersTSetTest::FRecorder::FRecorder

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1295 · function

```
ContainersTSetTest::FRecorder::FRecorder(FRecorder && Other)
```

AST · строки 1295–1302

```
1296 Инициализирует — : Id(NextId++) , Key(Other.Key) , Payload(Other.Payload) , NumCopies(Other.NumCopies) , NumMoves(Other.NumMoves+1)
1301 Пустое тело функции.
```

<a id="sym-1189241"></a>

## ContainersTSetTest::FRecorder::operator ==

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1304 · function

```
bool ContainersTSetTest::FRecorder::operator ==(const FRecorder & Other) const
```

Результат определяет оператор == для левого операнда Key и правого операнда Other.Key.

AST · строки 1304–1307

```
1306 Возвращает Key == Other.Key
```

<a id="sym-1189242"></a>

## ContainersTSetTest::GetTypeHash

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1319 · function

```
uint32 ContainersTSetTest::GetTypeHash(const FRecorder & Recorder)
```

AST · строки 1319–1322

```
1321 Возвращает Recorder.Key
```

<a id="sym-1189243"></a>

## FContainersTSetTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1326 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainersTSetTest,"System.Core.Containers.TSet",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FContainersTSetTest::RunTest(const FString & Parameters)
```

AST · строки 1326–1488

```
1328 Объявляет — using namespace ContainersTSetTest;
1330 Операция — enum class EArgType { Copy, Move }
1335 Операция — enum class EHashType { Internal, PassedIn }
1341 Перебор — for (EHashType HashType : { EHashType::Internal, EHashType::PassedIn})
1343   Перебор — for (EArgType ArgType : {EArgType::Copy, EArgType::Move})
1345     Объявляет — FString FuncName;
1346     Объявляет — auto FullText = [HashType,ArgType,&FuncName](const TCHAR* Message) { const TCHAR* HashText = HashType == EHashType::Internal ? TEXT("") : TEXT("ByHash"); const TCHAR* ArgText = ArgType == EArgType::Copy ? TEXT("const&") : TEXT("&&"); return FString::Printf(TEXT("TSet::%s%s(%s) %s"), *FuncName, HashText, ArgText, Message); };
1354     Записывает в FuncName значение TEXT("Add")
1356     Объявляет — TSet<FRecorder> Set;
1357     Объявляет — FRecorder First(37, 43);
1358     Объявляет — bool bAlreadyInSet = true;
1360     Если (HashType == EHashType::Internal)
1361       Если (ArgType == EArgType::Copy)
1362         Вызывает Set.Add(First, &bAlreadyInSet)
1363       Иначе
1364         Вызывает Set.Add(MoveTemp(First), &bAlreadyInSet)
1365     Иначе
1366       Если (ArgType == EArgType::Copy)
1367         Вызывает Set.AddByHash(GetTypeHash(First), First, &bAlreadyInSet)
1368       Иначе
1369         Вызывает Set.AddByHash(GetTypeHash(First), MoveTemp(First), &bAlreadyInSet)
1370     Вызывает TestFalse(FullText(TEXT("returns bAlreadyInSet==false for first add")), bAlreadyInSet)
1372     Объявляет — FRecorder* Found = Set.Find(First);
1373     Если (ArgType == EArgType::Copy)
1374       Вызывает TestTrue(FullText(TEXT("constructs a copy")), Found && Found->Id > First.Id && Found->NumCopies > 0 && Found->Payload == First.Payload)
1375     Иначе
1376       Вызывает TestTrue(FullText(TEXT("constructs a move")), Found && Found->Id > First.Id && Found->NumCopies == 0 && Found->NumMoves >= 1 && Found->Payload == First.Payload)
1378     Объявляет — uint32 FoundId = Found ? Found->Id : 0;
1379     Записывает в Found значение Set.Find(First)
1380     Вызывает TestTrue(TEXT("Finding an element returns a reference, no copies"), Found && Found->Id == FoundId)
1382     Объявляет — FRecorder Second(37, 56);
1383     Если (HashType == EHashType::Internal)
1384       Если (ArgType == EArgType::Copy)
1385         Вызывает Set.Add(Second, &bAlreadyInSet)
1386       Иначе
1387         Вызывает Set.Add(MoveTemp(Second), &bAlreadyInSet)
1388     Иначе
1389       Если (ArgType == EArgType::Copy)
1390         Вызывает Set.AddByHash(GetTypeHash(Second), Second, &bAlreadyInSet)
1391       Иначе
1392         Вызывает Set.AddByHash(GetTypeHash(Second), MoveTemp(Second), &bAlreadyInSet)
1393     Вызывает TestTrue(FullText(TEXT("returns bAlreadyInSet==true for second add")), bAlreadyInSet)
1394     Записывает в Found значение Set.Find(First)
1395     Вызывает TestTrue(FullText(TEXT("with a duplicate key constructs a copy of the new key")), Found && Found->Id > Second.Id && Found->Payload == Second.Payload)
1399     Записывает в FuncName значение TEXT("FindOrAdd")
1401     Объявляет — TSet<FRecorder> Set;
1402     Объявляет — FRecorder First(37, 43);
1403     Объявляет — bool bAlreadyInSet = true;
1405     Объявляет — FRecorder* FindOrAddResult;
1406     Если (HashType == EHashType::Internal)
1407       Если (ArgType == EArgType::Copy)
1408         Записывает в FindOrAddResult значение &Set.FindOrAdd(First, &bAlreadyInSet)
1409       Иначе
1410         Записывает в FindOrAddResult значение &Set.FindOrAdd(MoveTemp(First), &bAlreadyInSet)
1411     Иначе
1412       Если (ArgType == EArgType::Copy)
1413         Записывает в FindOrAddResult значение &Set.FindOrAddByHash(GetTypeHash(First), First, &bAlreadyInSet)
1414       Иначе
1415         Записывает в FindOrAddResult значение &Set.FindOrAddByHash(GetTypeHash(First), MoveTemp(First), &bAlreadyInSet)
1416     Вызывает TestFalse(FullText(TEXT("returns bAlreadyInSet==false for first add")), bAlreadyInSet)
1417     Если (ArgType == EArgType::Copy)
1418       Вызывает TestTrue(FullText(TEXT("on the first constructs a copy")), FindOrAddResult->Id > First.Id && FindOrAddResult->NumCopies > 0 && FindOrAddResult->Payload == First.Payload)
1419     Иначе
1420       Вызывает TestTrue(FullText(TEXT("on the first constructs a move")), FindOrAddResult->Id > First.Id && FindOrAddResult->NumCopies == 0 && FindOrAddResult->NumMoves >= 1 && FindOrAddResult->Payload == First.Payload)
1421     Объявляет — uint32 FoundId = FindOrAddResult->Id;
1423     Объявляет — FRecorder* Found = Set.Find(First);
1424     Вызывает TestTrue(FullText(TEXT("returns same value as future find")), Found&& Found->Id == FindOrAddResult->Id)
1425     Записывает в Found значение Set.Find(First)
1426     Вызывает TestTrue(TEXT("Finding an element returns a reference, no copies"), Found && Found->Id == FoundId)
1428     Объявляет — FRecorder Second(37, 56);
1429     Если (HashType == EHashType::Internal)
1430       Если (ArgType == EArgType::Copy)
1431         Записывает в FindOrAddResult значение &Set.FindOrAdd(Second, &bAlreadyInSet)
1432       Иначе
1433         Записывает в FindOrAddResult значение &Set.FindOrAdd(MoveTemp(Second), &bAlreadyInSet)
1434     Иначе
1435       Если (ArgType == EArgType::Copy)
1436         Записывает в FindOrAddResult значение &Set.FindOrAddByHash(GetTypeHash(Second), Second, &bAlreadyInSet)
1437       Иначе
1438         Записывает в FindOrAddResult значение &Set.FindOrAddByHash(GetTypeHash(Second), MoveTemp(Second), &bAlreadyInSet)
1439     Вызывает TestTrue(FullText(TEXT("returns bAlreadyInSet==true for second add")), bAlreadyInSet)
1440     Вызывает TestTrue(FullText(TEXT("with a duplicate key keeps the original key, returned from FindOrAdd")), FindOrAddResult->Id == FoundId && FindOrAddResult->Payload == First.Payload)
1441     Записывает в Found значение Set.Find(First)
1442     Вызывает TestTrue(FullText(TEXT("with a duplicate key keeps the original key, returned from future Finds")), Found->Id == FoundId && Found->Payload == First.Payload)
1450 Объявляет — TSet<FString> Set;
1451 Объявляет — FString* Found = Set.FindArbitraryElement();
1452 Вызывает TestNull(TEXT("FindArbitraryElement returns null on an empty set"), Found)
1456 Объявляет — constexpr int32 ElementsToAdd = 100;
1457 Объявляет — constexpr int32 IndexToKeep = 67;
1459 Объявляет — TSet<FString> Set;
1460 Цикл — for (int32 I = 0; I != ElementsToAdd; ++I)
1462   Вызывает Set.Add(LexToString(I))
1464 Цикл — for (int32 I = 0; I != ElementsToAdd; ++I)
1466   Если (I != IndexToKeep)
1468     Вызывает check(Set.Remove(LexToString(I)) == 1)
1472 Объявляет — FString* Found = Set.FindArbitraryElement();
1473 Если (Found)
1475   Вызывает TestNotNull(TEXT("FindArbitraryElement finds a value on a highly sparse set"), Found)
1476   Вызывает TestEqual(TEXT("FindArbitraryElement finds the correct value on a highly sparse set"), *Found, LexToString(IndexToKeep))
1479 Записывает в Found значение nullptr
1480 Вызывает check(Set.Remove(LexToString(IndexToKeep)) == 1)
1482 Объявляет — FString* Found2 = Set.FindArbitraryElement();
1483 Вызывает TestNull(TEXT("FindArbitraryElement returns null on an emptied set"), Found2)
1487 Возвращает !HasAnyErrors()
```

<a id="sym-1189244"></a>

## FContainersTSetTest::RunTest::__anon7ce519c60602

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1347 · function

```
FContainersTSetTest::RunTest::__anon7ce519c60602(const TCHAR* Message)
```

Лямбда AST · строки 1347–1351

```
1346 Захват лямбды — [HashType,ArgType,&FuncName]
1348 Объявляет — const TCHAR* HashText = HashType == EHashType::Internal ? TEXT("") : TEXT("ByHash");
1349 Объявляет — const TCHAR* ArgText = ArgType == EArgType::Copy ? TEXT("const&") : TEXT("&&");
1350 Возвращает FString::Printf(TEXT("TSet::%s%s(%s) %s"), *FuncName, HashText, ArgText, Message)
```

<a id="sym-1189245"></a>

## FContainersTMapTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1491 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainersTMapTest,"System.Core.Containers.TMap",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FContainersTMapTest::RunTest(const FString & Parameters)
```

AST · строки 1491–1536

```
1496 Объявляет — TMap<int32, FString> Map;
1497 Объявляет — TPair<int32, FString>* Found = Map.FindArbitraryElement();
1498 Вызывает TestNull(TEXT("FindArbitraryElement returns null on an empty map"), Found)
1502 Объявляет — constexpr int32 ElementsToAdd = 100;
1503 Объявляет — constexpr int32 IndexToKeep = 23;
1505 Объявляет — TMap<int32, FString> Map;
1506 Цикл — for (int32 I = 0; I != ElementsToAdd; ++I)
1508   Вызывает Map.Add(I, LexToString(I))
1510 Цикл — for (int32 I = 0; I != ElementsToAdd; ++I)
1512   Если (I != IndexToKeep)
1514     Вызывает check(Map.Remove(I) == 1)
1518 Объявляет — TPair<int32, FString>* Found = Map.FindArbitraryElement();
1520 Вызывает TestNotNull(TEXT("FindArbitraryElement finds a value on a highly sparse map"), Found)
1521 Если (Found)
1523   Вызывает TestEqual(TEXT("FindArbitraryElement finds the correct key on a highly sparse map"), Found->Key, IndexToKeep)
1524   Вызывает TestEqual(TEXT("FindArbitraryElement finds the correct value on a highly sparse map"), Found->Value, LexToString(IndexToKeep))
1527 Записывает в Found значение nullptr
1528 Вызывает check(Map.Remove(IndexToKeep) == 1)
1530 Объявляет — TPair<int32, FString>* Found2 = Map.FindArbitraryElement();
1531 Вызывает TestNull(TEXT("FindArbitraryElement returns null on an emptied map"), Found2)
1535 Возвращает !HasAnyErrors()
```

<a id="sym-1189246"></a>

## FContainersTSortedMapTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1539 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainersTSortedMapTest,"System.Core.Containers.TSortedMap",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FContainersTSortedMapTest::RunTest(const FString & Parameters)
```

AST · строки 1539–1584

```
1544 Объявляет — TSortedMap<int32, FString> Map;
1545 Объявляет — TPair<int32, FString>* Found = Map.FindArbitraryElement();
1546 Вызывает TestNull(TEXT("FindArbitraryElement returns null on an empty map"), Found)
1550 Объявляет — constexpr int32 ElementsToAdd = 100;
1551 Объявляет — constexpr int32 IndexToKeep = 23;
1553 Объявляет — TSortedMap<int32, FString> Map;
1554 Цикл — for (int32 I = 0; I != ElementsToAdd; ++I)
1556   Вызывает Map.Add(I, LexToString(I))
1558 Цикл — for (int32 I = 0; I != ElementsToAdd; ++I)
1560   Если (I != IndexToKeep)
1562     Вызывает check(Map.Remove(I) == 1)
1566 Объявляет — TPair<int32, FString>* Found = Map.FindArbitraryElement();
1568 Вызывает TestNotNull(TEXT("FindArbitraryElement finds a value on a highly sparse map"), Found)
1569 Если (Found)
1571   Вызывает TestEqual(TEXT("FindArbitraryElement finds the correct key on a highly sparse map"), Found->Key, IndexToKeep)
1572   Вызывает TestEqual(TEXT("FindArbitraryElement finds the correct value on a highly sparse map"), Found->Value, LexToString(IndexToKeep))
1575 Записывает в Found значение nullptr
1576 Вызывает check(Map.Remove(IndexToKeep) == 1)
1578 Объявляет — TPair<int32, FString>* Found2 = Map.FindArbitraryElement();
1579 Вызывает TestNull(TEXT("FindArbitraryElement returns null on an emptied map"), Found2)
1583 Возвращает !HasAnyErrors()
```

<a id="sym-1189247"></a>

## UE::Private::FHashTableHelper::TestHashList

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1598 · function

```
void UE::Private::FHashTableHelper::TestHashList(const TCHAR * TestString,FAutomationTestBase * Test,const FHashTable & InTable,uint32 First,uint32 Second,Values &&...Rest)
```

AST · строки 1598–1611

```
1600 Вызывает Test->TestEqual(TestString, InTable.First(First), Second)
1602 Если (sizeof...(Rest) > 0)
1604   Вызывает TestHashListInner(TestString, Test, InTable, Second, Rest...)
1606 Иначе
1609   Вызывает Test->TestEqual(TestString, InTable.Next(Second), ~0u)
```

<a id="sym-1189248"></a>

## UE::Private::FHashTableHelper::TestHashListInner

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1615 · function

```
void UE::Private::FHashTableHelper::TestHashListInner(const TCHAR * TestString,FAutomationTestBase * Test,const FHashTable & InTable,uint32 First,uint32 Second,Values &&...Rest)
```

AST · строки 1615–1628

```
1617 Вызывает Test->TestEqual(TestString, InTable.Next(First), Second)
1619 Если (sizeof...(Rest) > 0)
1621   Вызывает TestHashListInner(TestString, Test, InTable, Second, Rest...)
1623 Иначе
1626   Вызывает Test->TestEqual(TestString, InTable.Next(Second), ~0u)
```

<a id="sym-1189249"></a>

## FContainersFHashTableTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1633 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainersFHashTableTest,"System.Core.Containers.FHashTable",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FContainersFHashTableTest::RunTest(const FString & Parameters)
```

AST · строки 1633–1687

```
1635 Объявляет — FHashTable HashTable(1024, 16);
1640 Вызывает HashTable.Add(1, 1)
1641 Вызывает HashTable.Add(1, 2)
1642 Вызывает HashTable.Add(1, 13)
1643 Вызывает HashTable.Add(1, 10)
1644 Вызывает HashTable.Add(1, 3)
1646 Вызывает UE::Private::FHashTableHelper::TestHashList(TEXT("Middle gap initial list is correct"), this, HashTable, 1, 3, 10, 13, 2, 1)
1649 Вызывает HashTable.Resize(8)
1651 Вызывает UE::Private::FHashTableHelper::TestHashList(TEXT("Middle gap resized list is correct"), this, HashTable, 1, 3, 2, 1)
1653 Вызывает HashTable.Clear(1024, 16)
1656 Вызывает HashTable.Add(1, 10)
1657 Вызывает HashTable.Add(1, 11)
1658 Вызывает HashTable.Add(1, 12)
1659 Вызывает HashTable.Add(1, 13)
1660 Вызывает HashTable.Add(1, 1)
1662 Вызывает UE::Private::FHashTableHelper::TestHashList(TEXT("Open end list is correct"), this, HashTable, 1, 1, 13, 12, 11, 10)
1665 Вызывает HashTable.Resize(8)
1667 Вызывает UE::Private::FHashTableHelper::TestHashList(TEXT("Open end list is correct after resize"), this, HashTable, 1, 1)
1669 Вызывает HashTable.Clear(1024, 16)
1672 Вызывает HashTable.Add(1, 1)
1673 Вызывает HashTable.Add(1, 10)
1674 Вызывает HashTable.Add(1, 11)
1675 Вызывает HashTable.Add(1, 12)
1676 Вызывает HashTable.Add(1, 13)
1678 Вызывает UE::Private::FHashTableHelper::TestHashList(TEXT("Open begin list is correct"), this, HashTable, 1, 13, 12, 11, 10, 1)
1681 Вызывает HashTable.Resize(8)
1683 Вызывает UE::Private::FHashTableHelper::TestHashList(TEXT("Open begin list is correct after resize"), this, HashTable, 1, 1)
1686 Возвращает !HasAnyErrors()
```

<a id="sym-1189250"></a>

## FContainersTArrayTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1690 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainersTArrayTest,"System.Core.Containers.TArray",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FContainersTArrayTest::RunTest(const FString & Parameters)
```

AST · строки 1690–1844

```
1696 Объявляет — TArray<int32> From = { 1, 2, 3, 4, 5 };
1697 Объявляет — TArray<int32> To = MoveTemp(From);
1698 Вызывает TestTrue(TEXT("Move constructing an array relocates the elements"), From.IsEmpty() && To == TArray<int32>{ 1, 2, 3, 4, 5 })
1704 Объявляет — TArray<int32> From = { 1, 2, 3, 4, 5 };
1705 Объявляет — TArray<uint32> To(MoveTemp(From));
1706 Вызывает TestTrue(TEXT("Move constructing an array relocates the elements with bitwise compatible elements"), From.IsEmpty() && To == TArray<uint32>{ 1, 2, 3, 4, 5 })
1712 Объявляет — TArray<int32> From = { 1, 2, 3, 4, 5 };
1713 Объявляет — TArray<int64> To(MoveTemp(From));
1714 Вызывает TestTrue(TEXT("Move constructing an array does not relocate the elements with bitwise incompatible elements"), From == TArray<int32>{ 1, 2, 3, 4, 5 } && To == TArray<int64>{ 1, 2, 3, 4, 5 })
1720 Объявляет — TArray<int32> From = { 1, 2, 3, 4, 5 };
1721 Объявляет — TArray<const int32> To(MoveTemp(From));
1722 Вызывает TestTrue(TEXT("Move constructing an array when adding const relocates the elements"), From.IsEmpty() && To == TArray<const int32>{ 1, 2, 3, 4, 5 })
1728 Объявляет — TArray<const int32> From = { 1, 2, 3, 4, 5 };
1729 Объявляет — TArray<int32> To(MoveTemp(From));
1730 Вызывает TestTrue(TEXT("Move constructing an array when removing conts copies the elements"), From == TArray<const int32>{ 1, 2, 3, 4, 5 } && To == TArray<int32>{ 1, 2, 3, 4, 5 })
1735 Объявляет — auto RunArrayShrinkTests = [this](auto InContainer, EAllowShrinking AllowsShrinking) { using Container = decltype(InContainer); { Container Array; Array.SetNum(1000); Array.SetNum(1); TestEqual(TEXT("SetNum handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); Array.SetNumZeroed(1); TestEqual(TEXT("SetNumZeroed handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); Array.SetNumUninitialized(1); TestEqual(TEXT("SetNumUninitialized handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); for (int Count=0; Count<1000; ++Count) { Array.Pop(); } TestEqual(TEXT("Pop handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); for (int Index=999; Index>=0; --Index) { Array.RemoveAt(Index); } TestEqual(TEXT("RemoveAt(Index) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); for (int Index=999; Index>=0; --Index) { Array.RemoveAt(Index, 1); } TestEqual(TEXT("RemoveAt(Index, Count) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); for (int Count=0; Count<1000; ++Count) { Array.RemoveAtSwap(0); } TestEqual(TEXT("RemoveAtSwap(Index) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); for (int Count=0; Count<1000; ++Count) { Array.RemoveAtSwap(0, 1); } TestEqual(TEXT("RemoveAtSwap(Index, Count) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); for (int Count=0; Count<1000; ++Count) { Array.RemoveAtSwap(0, 1); } TestEqual(TEXT("RemoveAtSwap(Index, Count) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNum(1000); Array.RemoveAllSwap([](int) -> bool { return true; }); TestEqual(TEXT("RemoveAllSwap handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNumZeroed(1000); for (int Count=0; Count<1000; ++Count) { Array.RemoveSingleSwap(0); } TestEqual(TEXT("RemoveSingleSwap handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } { Container Array; Array.SetNumZeroed(1000); Array.RemoveSwap(0); TestEqual(TEXT("RemoveSwap handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000)); } // NOTE: the Heap methods of TArray are currently untested. };
1837 Вызывает RunArrayShrinkTests(TArray<int, FDefaultAllocator>(), EAllowShrinking::Yes)
1838 Вызывает RunArrayShrinkTests(TArray<int, FNonshrinkingAllocator>(), EAllowShrinking::No)
1840 Вызывает RunArrayShrinkTests(TArray<int, TInlineAllocator<32, FDefaultAllocator>>(), EAllowShrinking::Yes)
1841 Вызывает RunArrayShrinkTests(TArray<int, TInlineAllocator<32, FNonshrinkingAllocator>>(), EAllowShrinking::No)
1843 Возвращает !HasAnyErrors()
```

<a id="sym-1189251"></a>

## FContainersTArrayTest::RunTest::__anon7ce519c60702

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1736 · function

```
FContainersTArrayTest::RunTest::__anon7ce519c60702(auto InContainer, EAllowShrinking AllowsShrinking)
```

Лямбда AST · строки 1736–1835

```
1735 Захват лямбды — [this]
1737 Операция — using Container = decltype(InContainer);
1739 Объявляет — Container Array;
1740 Вызывает Array.SetNum(1000)
1741 Вызывает Array.SetNum(1)
1742 Вызывает TestEqual(TEXT("SetNum handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1745 Объявляет — Container Array;
1746 Вызывает Array.SetNum(1000)
1747 Вызывает Array.SetNumZeroed(1)
1748 Вызывает TestEqual(TEXT("SetNumZeroed handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1751 Объявляет — Container Array;
1752 Вызывает Array.SetNum(1000)
1753 Вызывает Array.SetNumUninitialized(1)
1754 Вызывает TestEqual(TEXT("SetNumUninitialized handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1757 Объявляет — Container Array;
1758 Вызывает Array.SetNum(1000)
1759 Цикл — for (int Count=0; Count<1000; ++Count)
1761   Вызывает Array.Pop()
1763 Вызывает TestEqual(TEXT("Pop handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1766 Объявляет — Container Array;
1767 Вызывает Array.SetNum(1000)
1768 Цикл — for (int Index=999; Index>=0; --Index)
1770   Вызывает Array.RemoveAt(Index)
1772 Вызывает TestEqual(TEXT("RemoveAt(Index) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1775 Объявляет — Container Array;
1776 Вызывает Array.SetNum(1000)
1777 Цикл — for (int Index=999; Index>=0; --Index)
1779   Вызывает Array.RemoveAt(Index, 1)
1781 Вызывает TestEqual(TEXT("RemoveAt(Index, Count) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1784 Объявляет — Container Array;
1785 Вызывает Array.SetNum(1000)
1786 Цикл — for (int Count=0; Count<1000; ++Count)
1788   Вызывает Array.RemoveAtSwap(0)
1790 Вызывает TestEqual(TEXT("RemoveAtSwap(Index) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1793 Объявляет — Container Array;
1794 Вызывает Array.SetNum(1000)
1795 Цикл — for (int Count=0; Count<1000; ++Count)
1797   Вызывает Array.RemoveAtSwap(0, 1)
1799 Вызывает TestEqual(TEXT("RemoveAtSwap(Index, Count) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1802 Объявляет — Container Array;
1803 Вызывает Array.SetNum(1000)
1804 Цикл — for (int Count=0; Count<1000; ++Count)
1806   Вызывает Array.RemoveAtSwap(0, 1)
1808 Вызывает TestEqual(TEXT("RemoveAtSwap(Index, Count) handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1811 Объявляет — Container Array;
1812 Вызывает Array.SetNum(1000)
1813 Вызывает Array.RemoveAllSwap([](int) -> bool { return true; })
1817 Вызывает TestEqual(TEXT("RemoveAllSwap handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1820 Объявляет — Container Array;
1821 Вызывает Array.SetNumZeroed(1000)
1822 Цикл — for (int Count=0; Count<1000; ++Count)
1824   Вызывает Array.RemoveSingleSwap(0)
1826 Вызывает TestEqual(TEXT("RemoveSingleSwap handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
1829 Объявляет — Container Array;
1830 Вызывает Array.SetNumZeroed(1000)
1831 Вызывает Array.RemoveSwap(0)
1832 Вызывает TestEqual(TEXT("RemoveSwap handles shrinking correctly"), (AllowsShrinking == EAllowShrinking::Yes), (Array.Max() < 1000))
```

<a id="sym-1189252"></a>

## FContainersTArrayTest::RunTest::__anon7ce519c60702::__anon7ce519c60802

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1814 · function

```
bool FContainersTArrayTest::RunTest::__anon7ce519c60702::__anon7ce519c60802(int)
```

Лямбда AST · строки 1814–1816

```
1813 Захват лямбды — []
1815 Возвращает true
```

<a id="sym-1189253"></a>

## ArrayViewTests::TestFunction

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1861 · function

```
void ArrayViewTests::TestFunction(TArrayView<T>)
```

AST · строки 1861–1863

```
1862 Пустое тело функции.
```

<a id="sym-1189254"></a>

## ArrayViewTests::TestFunction64

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1866 · function

```
void ArrayViewTests::TestFunction64(TArrayView64<T>)
```

AST · строки 1866–1868

```
1867 Пустое тело функции.
```

<a id="sym-1189255"></a>

## ArrayViewTests::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1870 · function

```
bool ArrayViewTests::RunTest()
```

AST · строки 1870–1935

```
1873 Объявляет — Derived test1[13];
1874 Вызывает TestFunction<Derived>(test1)
1877 Вызывает TestFunction64<Derived>(test1)
1880 Объявляет — Derived* test2[13];
1881 Вызывает TestFunction<const Derived* const>(test2)
1883 Вызывает TestFunction<Derived* const>(test2)
1885 Вызывает TestFunction64<const Derived* const>(test2)
1886 Вызывает TestFunction64<Derived* const>(test2)
1889 Объявляет — TArray<Derived> test3;
1890 Вызывает TestFunction<Derived>(test3)
1893 Вызывает TestFunction64<Derived>(test3)
1896 Объявляет — const TArray<Base> test4;
1897 Вызывает TestFunction<const Base>(test4)
1899 Вызывает TestFunction64<const Base>(test4)
1902 Объявляет — TArray<const Base> test5;
1903 Вызывает TestFunction<const Base>(test5)
1905 Вызывает TestFunction64<const Base>(test5)
1908 Операция — struct Test6 { Base test[13]; }
1912 Вызывает TestFunction<const Base>(Test6().test)
1914 Вызывает TestFunction64<const Base>(Test6().test)
1917 Объявляет — TArrayView<Derived> test7 = test1;
1918 Вызывает TestFunction64<Derived>(test7)
1923 Объявляет — TArrayView<Derived> test8;
1924 Объявляет — TArrayView<Derived> test8_64;
1925 Объявляет — TArray<Derived> test8_32from32(test8);
1926 Объявляет — TArray<Derived> test8_32from64(test8_64);
1927 Объявляет — TArray64<Derived> test8_64from32(test8);
1928 Объявляет — TArray64<Derived> test8_64from64(test8_64);
1929 Записывает в test8_32from32 значение test8
1930 Записывает в test8_32from64 значение test8_64
1931 Записывает в test8_64from32 значение test8
1932 Записывает в test8_64from64 значение test8_64
1934 Возвращает true
```

<a id="sym-1189256"></a>

## PlaceBreakpointHere

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 1940 · function

```
UE_DISABLE_OPTIMIZATION_SHIP FORCENOINLINE void PlaceBreakpointHere()
```

AST · строки 1940–1947

```
1945 Объявляет — void* Temp = FMemory::Malloc(16);
1946 Вызывает FMemory::Free(Temp)
```

<a id="sym-1189257"></a>

## TSetNatvisTest::TSetNatvisTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 2034 · function

```
TSetNatvisTest::TSetNatvisTest()
```

AST · строки 2034–2046

```
2036 Вызывает SlackSet.Reserve(16)
2037 Вызывает SlackSetVals.Reserve(16)
2038 Вызывает SparseSetVals.Remove(1)
2039 Вызывает SparseSetVals.Remove(5)
2040 Вызывает SetUniqueStrs.Reserve(5)
2041 Вызывает SetUniqueStrs.Add(MakeUnique<FString>("d1"))
2042 Вызывает SetUniqueStrs.Add(MakeUnique<FString>("a2"))
2043 Вызывает SetUniqueStrs.Add(MakeUnique<FString>("b3"))
2044 Вызывает SetUniqueStrs.Add(MakeUnique<FString>("e4"))
2045 Вызывает SetUniqueStrs.Add(MakeUnique<FString>("c5"))
```

<a id="sym-1189258"></a>

## TMapNatvisTest::TMapNatvisTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 2104 · function

```
TMapNatvisTest::TMapNatvisTest()
```

AST · строки 2104–2116

```
2106 Вызывает SlackMap.Reserve(16)
2107 Вызывает SlackMapVals.Reserve(16)
2108 Вызывает SparseMapVals.Remove("a")
2109 Вызывает SparseMapVals.Remove("e")
2110 Вызывает MapUniqueVals.Reserve(5)
2111 Вызывает MapUniqueVals.Emplace(MakeUnique<FString>("d"), 1)
2112 Вызывает MapUniqueVals.Emplace(MakeUnique<FString>("a"), 2)
2113 Вызывает MapUniqueVals.Emplace(MakeUnique<FString>("b"), 3)
2114 Вызывает MapUniqueVals.Emplace(MakeUnique<FString>("e"), 4)
2115 Вызывает MapUniqueVals.Emplace(MakeUnique<FString>("c"), 5)
```

<a id="sym-1189259"></a>

## FContainersNatvisTest::RunTest

Source/Runtime/Core/Private/Containers/ContainersTest.cpp, строка 2120 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FContainersNatvisTest,"System.Core.Containers.Natvis",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FContainersNatvisTest::RunTest(const FString & Parameters)
```

AST · строки 2120–2379

```
2131 Объявляет — TArray<int32> EmptyArr;
2136 Объявляет — TArray<int32> SlackArr;
2137 Вызывает SlackArr.Reserve(16)
2147 Объявляет — TArray<int32> ArrVals = { 4, 1, 2, 5, 3 };
2155 Объявляет — TArray<int32> SlackArrVals = { 4, 1, 2, 5, 3 };
2156 Вызывает SlackArrVals.RemoveAt(3)
2157 Вызывает SlackArrVals.RemoveAt(1)
2177 Объявляет — TArray<FString> ArrStrs = { "d1", "a2", "b3", "e4", "c5" };
2197 Объявляет — TArray<TUniquePtr<FString>> ArrUniqueStrs;
2198 Вызывает ArrUniqueStrs.Reserve(5)
2199 Вызывает ArrUniqueStrs.Add(MakeUnique<FString>("d1"))
2200 Вызывает ArrUniqueStrs.Add(MakeUnique<FString>("a2"))
2201 Вызывает ArrUniqueStrs.Add(MakeUnique<FString>("b3"))
2202 Вызывает ArrUniqueStrs.Add(MakeUnique<FString>("e4"))
2203 Вызывает ArrUniqueStrs.Add(MakeUnique<FString>("c5"))
2205 Вызывает PlaceBreakpointHere()
2210 Объявляет — TSetNatvisTest<FSetResolver> SetNatvisTest;
2211 Объявляет — TSetNatvisTest<FSparseSetResolver> SparseSetNatvisTest;
2212 Объявляет — TSetNatvisTest<FCompactSetResolver> CompactNatvisTest;
2215 Объявляет — TMapNatvisTest<FSetResolver> MapNatvisTest;
2216 Объявляет — TMapNatvisTest<FSparseSetResolver> SparseMapNatvisTest;
2217 Объявляет — TMapNatvisTest<FCompactSetResolver> CompactMapNatvisTest;
2219 Вызывает PlaceBreakpointHere()
2227 Объявляет — TSortedSet<int32> EmptySSet;
2232 Объявляет — TSortedSet<int32> SlackSSet;
2233 Вызывает SlackSSet.Reserve(16)
2243 Объявляет — TSortedSet<int32> SSetVals = { 4, 1, 2, 5, 3 };
2253 Объявляет — TSortedSet<int32> SlackSSetVals = { 4, 1, 2, 5, 3 };
2254 Вызывает SlackSSetVals.Reserve(16)
2262 Объявляет — TSortedSet<int32> SparseSSetVals = { 4, 1, 2, 5, 3 };
2263 Вызывает SparseSSetVals.Remove(1)
2264 Вызывает SparseSSetVals.Remove(5)
2284 Объявляет — TSortedSet<FString> SSetStrs = { "d1", "a2", "b3", "e4", "c5" };
2304 Объявляет — TSortedSet<TUniquePtr<FString>> SSetUniqueStrs;
2305 Вызывает SSetUniqueStrs.Reserve(5)
2306 Вызывает SSetUniqueStrs.Add(MakeUnique<FString>("d1"))
2307 Вызывает SSetUniqueStrs.Add(MakeUnique<FString>("a2"))
2308 Вызывает SSetUniqueStrs.Add(MakeUnique<FString>("b3"))
2309 Вызывает SSetUniqueStrs.Add(MakeUnique<FString>("e4"))
2310 Вызывает SSetUniqueStrs.Add(MakeUnique<FString>("c5"))
2312 Вызывает PlaceBreakpointHere()
2320 Объявляет — TSortedMap<FString, int32> EmptySMap;
2325 Объявляет — TSortedMap<FString, int32> SlackSMap;
2326 Вызывает SlackSMap.Reserve(16)
2336 Объявляет — TSortedMap<FString, int32> SMapVals = { { "d", 1 }, { "a", 2 }, { "b", 3 }, { "e", 4 }, { "c", 5 } };
2346 Объявляет — TSortedMap<FString, int32> SlackSMapVals = { { "d", 1 }, { "a", 2 }, { "b", 3 }, { "e", 4 }, { "c", 5 } };
2347 Вызывает SlackSMapVals.Reserve(16)
2355 Объявляет — TSortedMap<FString, int32> SparseSMapVals = { { "d", 1 }, { "a", 2 }, { "b", 3 }, { "e", 4 }, { "c", 5 } };
2356 Вызывает SparseSMapVals.Remove("a")
2357 Вызывает SparseSMapVals.Remove("e")
2367 Объявляет — TSortedMap<TUniquePtr<FString>, int32> SMapUniqueVals;
2368 Вызывает SMapUniqueVals.Reserve(5)
2369 Вызывает SMapUniqueVals.Emplace(MakeUnique<FString>("d"), 1)
2370 Вызывает SMapUniqueVals.Emplace(MakeUnique<FString>("a"), 2)
2371 Вызывает SMapUniqueVals.Emplace(MakeUnique<FString>("b"), 3)
2372 Вызывает SMapUniqueVals.Emplace(MakeUnique<FString>("e"), 4)
2373 Вызывает SMapUniqueVals.Emplace(MakeUnique<FString>("c"), 5)
2375 Вызывает PlaceBreakpointHere()
2378 Возвращает true
```

<a id="sym-1189260"></a>

## UE::DirectoryTree::FixupPathSeparator

Source/Runtime/Core/Private/Containers/DirectoryTree.cpp, строка 12 · function

```
void UE::DirectoryTree::FixupPathSeparator(FStringBuilderBase & InOutPath,int32 StartIndex,TCHAR InPathSeparator)
```

AST · строки 12–24

```
14 Если (InPathSeparator == '/')
16   Завершает вызов без значения
18 Объявляет — int32 SeparatorIndex;
19 Цикл с условием — while (InOutPath.ToView().RightChop(StartIndex).FindChar('/', SeparatorIndex))
21   Обновляет StartIndex операцией += с SeparatorIndex
22   Записывает в InOutPath.GetData()[StartIndex] значение InPathSeparator
```

<a id="sym-1189261"></a>

## UE::DirectoryTree::FindInsertionIndex

Source/Runtime/Core/Private/Containers/DirectoryTree.cpp, строка 26 · function

```
int32 UE::DirectoryTree::FindInsertionIndex(int32 NumChildNodes,const TUniquePtr<FString[]> & RelPaths,FStringView FirstPathComponent,bool & bOutExists)
```

AST · строки 26–37

```
28 Объявляет — TConstArrayView<FString> RelPathsRange(RelPaths.Get(), NumChildNodes);
29 Объявляет — int32 Index = Algo::LowerBound(RelPathsRange, FirstPathComponent, [](const FString& ChildRelPath, FStringView FirstPathComponent) { return FPathViews::Less(ChildRelPath, FirstPathComponent); } );
35 Записывает в bOutExists значение Index < NumChildNodes && FPathViews::IsParentPathOf(FirstPathComponent, RelPaths[Index])
36 Возвращает Index
```

<a id="sym-1189262"></a>

## UE::DirectoryTree::FindInsertionIndex::__anonba095df50102

Source/Runtime/Core/Private/Containers/DirectoryTree.cpp, строка 31 · function

```
UE::DirectoryTree::FindInsertionIndex::__anonba095df50102(const FString& ChildRelPath, FStringView FirstPathComponent)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Возвращает FPathViews::Less(ChildRelPath, FirstPathComponent)
```

<a id="sym-1189263"></a>

## FHashTable::Resize

Source/Runtime/Core/Private/Containers/HashTable.cpp, строка 7 · function

```
void FHashTable::Resize(uint32 NewIndexSize)
```

AST · строки 7–61

```
9 Если ( NewIndexSize == IndexSize )
11   Завершает вызов без значения
14 Если ( NewIndexSize == 0 )
16   Вызывает Free()
17   Завершает вызов без значения
20 Если ( IndexSize == 0 )
22   Записывает в HashMask значение (uint16)(HashSize - 1)
23   Записывает в Hash значение new uint32[ HashSize ]
24   Вызывает FMemory::Memset( Hash, 0xff, HashSize * 4 )
27 Объявляет — uint32* NewNextIndex = new uint32[ NewIndexSize ];
29 Если ( NextIndex )
31   Если (NewIndexSize < IndexSize)
35     Цикл — for(uint32 ListIndex = 0; ListIndex < HashSize; ++ListIndex)
37       Объявляет — uint32* Node = &Hash[ListIndex];
39       Цикл с условием — while(IsValid(*Node))
42         Если (*Node >= NewIndexSize)
44           Записывает в *Node значение NextIndex[*Node]
46           Переходит к следующей итерации — continue;
49         Записывает в Node значение &NextIndex[*Node]
54   Вызывает FMemory::Memcpy( NewNextIndex, NextIndex, FMath::Min(IndexSize, NewIndexSize) * 4 )
56   Операция — delete[] NextIndex
59 Записывает в IndexSize значение NewIndexSize
60 Записывает в NextIndex значение NewNextIndex
```

<a id="sym-1189264"></a>

## FHashTable::GetAllocatedSize

Source/Runtime/Core/Private/Containers/HashTable.cpp, строка 63 · function

```
SIZE_T FHashTable::GetAllocatedSize() const
```

AST · строки 63–69

```
65 Возвращает sizeof(EmptyHash) + (sizeof(uint32*) * 2) + (sizeof(uint32) * (3 + IndexSize + HashSize))
```

<a id="sym-1189265"></a>

## FHashTable::AverageSearch

Source/Runtime/Core/Private/Containers/HashTable.cpp, строка 71 · function

```
float FHashTable::AverageSearch() const
```

AST · строки 71–87

```
73 Объявляет — uint32 SumAvgSearch = 0;
74 Объявляет — uint32 NumElements = 0;
75 Цикл — for( uint32 Key = 0; Key < HashSize; Key++ )
77   Объявляет — uint32 NumInBucket = 0;
78   Цикл — for( uint32 i = First( (uint16)Key ); IsValid( i ); i = Next( i ) )
80     Операция — NumInBucket++
83   Обновляет SumAvgSearch операцией += с NumInBucket * ( NumInBucket + 1 )
84   Обновляет NumElements операцией += с NumInBucket
86 Возвращает (float)( SumAvgSearch >> 1 ) / (float)NumElements
```

<a id="sym-1189266"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogLockFreeList)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1189267"></a>

## DoTestCriticalStall

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 18 · function

```
void DoTestCriticalStall()
```

AST · строки 18–29

```
20 Объявляет — float Test = FMath::FRand();
21 Если (Test < .001)
23   Вызывает FPlatformProcess::SleepNoStats(0.001f)
25 Иначе
25   Если (Test < .01f)
27     Вызывает FPlatformProcess::SleepNoStats(0.0f)
```

<a id="sym-1189268"></a>

## LockFreeTagCounterHasOverflowed

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 41 · function

```
void LockFreeTagCounterHasOverflowed()
```

AST · строки 41–45

```
43 Вызывает UE_LOGF(LogTemp, Log, "LockFree Tag has overflowed...(not a problem).")
44 Вызывает FPlatformProcess::Sleep(.001f)
```

<a id="sym-1189269"></a>

## LockFreeLinksExhausted

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 47 · function

```
void LockFreeLinksExhausted(uint32 TotalNum)
```

Передаёт управление UE_LOGF с аргументами LogTemp, Fatal, "Consumed %d lock free links; there are no more.", TotalNum. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает UE_LOGF(LogTemp, Fatal, "Consumed %d lock free links; there are no more.", TotalNum)
```

<a id="sym-1189270"></a>

## ChangeMem

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 52 · function

```
void ChangeMem(int64 Delta)
```

AST · строки 52–62

```
54 Ветка препроцессора — #if 0 // this is not safe; we cannot change stats in the middle of a lock free operation
55   Объявляет — static FThreadSafeCounter LockFreeListMem;
56   Вызывает LockFreeListMem.Add(Delta)
57   Если (GIsRunning)
59     Вызывает SET_MEMORY_STAT(STAT_LockFreeListLinks, LockFreeListMem.GetValue())
```

<a id="sym-1189271"></a>

## LockFreeAllocLinks

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 64 · function

```
void * LockFreeAllocLinks(SIZE_T AllocSize)
```

AST · строки 64–68

```
66 Вызывает ChangeMem(AllocSize)
67 Возвращает FMemory::Malloc(AllocSize)
```

<a id="sym-1189272"></a>

## LockFreeFreeLinks

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 69 · function

```
void LockFreeFreeLinks(SIZE_T AllocSize,void * Ptr)
```

AST · строки 69–73

```
71 Вызывает ChangeMem(-int32(AllocSize))
72 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1189273"></a>

## LockFreeLinkAllocator_TLSCache::LockFreeLinkAllocator_TLSCache

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 87 · function

```
LockFreeLinkAllocator_TLSCache::LockFreeLinkAllocator_TLSCache()
```

AST с фрагментами · строки 87–102

```
89 Вызывает checkf(!AutoRTFM::IsClosed() || !AutoRTFM::IsOnCurrentTransactionStack(this), TEXT("Not allowed to construct a stack local within a transaction."))
91 Операция — UE_AUTORTFM_OPEN { check(IsInGameThread())
94 Записывает в TlsSlot значение FPlatformTLS::AllocTlsSlot()
95 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
```

<a id="sym-1189274"></a>

## LockFreeLinkAllocator_TLSCache::LockFreeLinkAllocator_TLSCache::__anonb9e356f70202

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 98 · function

```
LockFreeLinkAllocator_TLSCache::LockFreeLinkAllocator_TLSCache::__anonb9e356f70202
```

Тело лямбды · строки 98–101

```
99 Вызывает FPlatformTLS::FreeTlsSlot(TlsSlot)
100 Записывает в TlsSlot значение FPlatformTLS::InvalidTlsSlot
```

<a id="sym-1189275"></a>

## LockFreeLinkAllocator_TLSCache::~LockFreeLinkAllocator_TLSCache

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 105 · function

```
LockFreeLinkAllocator_TLSCache::~LockFreeLinkAllocator_TLSCache()
```

AST · строки 105–113

```
107 Вызывает AutoRTFM::PopAllOnAbortHandlers(this)
108 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
112 Операция — ;
```

<a id="sym-1189276"></a>

## LockFreeLinkAllocator_TLSCache::Pop

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 121 · function

```
TLinkPtr LockFreeLinkAllocator_TLSCache::Pop()
```

AST · строки 121–171

```
123 Если (AutoRTFM::IsClosed())
125   Объявляет — TLinkPtr Ptr = AutoRTFM::Open([&] { return Pop(); });
129   Вызывает AutoRTFM::PushOnAbortHandler(this, [this, Ptr] { Push(Ptr); })
133   Возвращает Ptr
136 Объявляет — FThreadLocalCache& TLS = GetTLS();
138 Если (!TLS.PartialBundle)
140   Если (TLS.FullBundle)
142     Записывает в TLS.PartialBundle значение TLS.FullBundle
143     Записывает в TLS.FullBundle значение 0
145   Иначе
147     Записывает в TLS.PartialBundle значение GlobalFreeListBundles.Pop()
148     Если (!TLS.PartialBundle)
150       Объявляет — int32 FirstIndex = FLockFreeLinkPolicy::LinkAllocator.Alloc(NUM_PER_BUNDLE);
151       Цикл — for (int32 Index = 0; Index < NUM_PER_BUNDLE; Index++)
153         Объявляет — TLink* Event = FLockFreeLinkPolicy::IndexToLink(FirstIndex + Index);
154         Вызывает Event->DoubleNext.Init()
155         Вызывает Event->SingleNext.store(0, std::memory_order_relaxed)
156         Вызывает Event->Payload.store((void*)UPTRINT(TLS.PartialBundle), std::memory_order_relaxed)
157         Записывает в TLS.PartialBundle значение FLockFreeLinkPolicy::IndexToPtr(FirstIndex + Index)
161   Записывает в TLS.NumPartial значение NUM_PER_BUNDLE
163 Объявляет — TLinkPtr Result = TLS.PartialBundle;
164 Объявляет — TLink* ResultP = FLockFreeLinkPolicy::DerefLink(TLS.PartialBundle);
165 Записывает в TLS.PartialBundle значение TLinkPtr(UPTRINT(ResultP->Payload.load(std::memory_order_relaxed)))
166 Операция — TLS.NumPartial--
168 Вызывает ResultP->Payload.store(nullptr, std::memory_order_relaxed)
169 Вызывает checkLockFreePointerList(!ResultP->DoubleNext.GetPtr() && !ResultP->SingleNext.load(std::memory_order_relaxed))
170 Возвращает Result
```

<a id="sym-1189277"></a>

## LockFreeLinkAllocator_TLSCache::Pop::__anonb9e356f70302

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 126 · function

```
LockFreeLinkAllocator_TLSCache::Pop::__anonb9e356f70302
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [&]
127 Возвращает Pop()
```

<a id="sym-1189278"></a>

## LockFreeLinkAllocator_TLSCache::Pop::__anonb9e356f70402

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 130 · function

```
LockFreeLinkAllocator_TLSCache::Pop::__anonb9e356f70402
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this, Ptr]
131 Вызывает Push(Ptr)
```

<a id="sym-1189279"></a>

## LockFreeLinkAllocator_TLSCache::Push

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 179 · function

```
void LockFreeLinkAllocator_TLSCache::Push(TLinkPtr Item)
```

AST · строки 179–209

```
181 Если (AutoRTFM::IsClosed())
183   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, Item)
186   Операция — ;
188 Иначе
190   Объявляет — FThreadLocalCache& TLS = GetTLS();
191   Если (TLS.NumPartial >= NUM_PER_BUNDLE)
193     Если (TLS.FullBundle)
195       Вызывает GlobalFreeListBundles.Push(TLS.FullBundle)
198     Записывает в TLS.FullBundle значение TLS.PartialBundle
199     Записывает в TLS.PartialBundle значение 0
200     Записывает в TLS.NumPartial значение 0
202   Объявляет — TLink* ItemP = FLockFreeLinkPolicy::DerefLink(Item);
203   Вызывает ItemP->DoubleNext.SetPtr(0)
204   Вызывает ItemP->SingleNext.store(0, std::memory_order_relaxed)
205   Вызывает ItemP->Payload.store((void*)UPTRINT(TLS.PartialBundle), std::memory_order_relaxed)
206   Записывает в TLS.PartialBundle значение Item
207   Операция — TLS.NumPartial++
```

<a id="sym-1189280"></a>

## LockFreeLinkAllocator_TLSCache::FThreadLocalCache::FThreadLocalCache

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 220 · function

```
LockFreeLinkAllocator_TLSCache::FThreadLocalCache::FThreadLocalCache()
```

AST · строки 220–225

```
221 Инициализирует — : FullBundle(0) , PartialBundle(0) , NumPartial(0)
224 Пустое тело функции.
```

<a id="sym-1189281"></a>

## LockFreeLinkAllocator_TLSCache::GetTLS

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 228 · function

```
FThreadLocalCache & LockFreeLinkAllocator_TLSCache::GetTLS()
```

Границы Ctags · строки 228–238

```
230 Вызывает checkSlow(FPlatformTLS::IsValidTlsSlot(TlsSlot))
231 Объявляет — FThreadLocalCache* TLS = (FThreadLocalCache*)FPlatformTLS::GetTlsValue(TlsSlot);
232 Если (!TLS)
234   Записывает в TLS значение new FThreadLocalCache()
235   Вызывает FPlatformTLS::SetTlsValue(TlsSlot, TLS)
237 Возвращает *TLS
```

<a id="sym-1189282"></a>

## GetLockFreeAllocator

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 247 · function

```
LockFreeLinkAllocator_TLSCache & GetLockFreeAllocator()
```

Границы Ctags · строки 247–258

```
250 Объявляет — alignas(LockFreeLinkAllocator_TLSCache) static unsigned char Data[sizeof(LockFreeLinkAllocator_TLSCache)];
251 Объявляет — static bool bIsInitialized = false;
252 Если (!bIsInitialized)
254   Операция — ::new((void*)Data)LockFreeLinkAllocator_TLSCache()
255   Записывает в bIsInitialized значение true
257 Возвращает *(LockFreeLinkAllocator_TLSCache*)Data
```

<a id="sym-1189283"></a>

## FLockFreeLinkPolicy::FreeLockFreeLink

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 260 · function

```
void FLockFreeLinkPolicy::FreeLockFreeLink(FLockFreeLinkPolicy::TLinkPtr Item)
```

AST · строки 260–263

```
262 Вызывает GetLockFreeAllocator().Push(Item)
```

<a id="sym-1189284"></a>

## FLockFreeLinkPolicy::AllocLockFreeLink

Source/Runtime/Core/Private/Containers/LockFreeList.cpp, строка 265 · function

```
FLockFreeLinkPolicy::TLinkPtr FLockFreeLinkPolicy::AllocLockFreeLink()
```

AST · строки 265–271

```
267 Объявляет — FLockFreeLinkPolicy::TLinkPtr Result = GetLockFreeAllocator().Pop();
269 Вызывает checkLockFreePointerList(Result && !FLockFreeLinkPolicy::DerefLink(Result)->DoubleNext.GetPtr() && !FLockFreeLinkPolicy::DerefLink(Result)->Payload.load(std::memory_order_relaxed) && !FLockFreeLinkPolicy::DerefLink(Result)->SingleNext.load(std::memory_order_relaxed))
270 Возвращает Result
```

<a id="sym-1189285"></a>

## IMPLEMENT_ABSTRACT_TYPE_LAYOUT

Source/Runtime/Core/Private/Containers/MemoryImageAllocator.cpp, строка 10 · prototype

```
IMPLEMENT_ABSTRACT_TYPE_LAYOUT(FResourceArrayInterface)
```

[Одноимённые определения макроса](macros.md#macro-627)

<a id="sym-1189286"></a>

## UE::Core::Private::OnInvalidMemoryImageAllocatorNum

Source/Runtime/Core/Private/Containers/MemoryImageAllocator.cpp, строка 14 · function

```
FORCENOINLINE void UE::Core::Private::OnInvalidMemoryImageAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

AST с фрагментами · строки 14–18

```
16 Вызывает UE_LOG(LogCore, Fatal, TEXT("Trying to resize TMemoryImageAllocator to an invalid size of %d with element size %" SIZE_T_FMT), NewNum, NumBytesPerElement)
17 Цикл — for (;;)
17   Операция — ;
```

<a id="sym-1189287"></a>

## FMemoryImageAllocatorBase::~FMemoryImageAllocatorBase

Source/Runtime/Core/Private/Containers/MemoryImageAllocator.cpp, строка 21 · function

```
FMemoryImageAllocatorBase::~FMemoryImageAllocatorBase()
```

AST · строки 21–31

```
23 Если (!Data.IsFrozen())
25   Объявляет — FScriptContainerElement* LocalData = Data.Get();
26   Если (LocalData)
28     Вызывает FMemory::Free(LocalData)
```

<a id="sym-1189288"></a>

## FMemoryImageAllocatorBase::MoveToEmpty

Source/Runtime/Core/Private/Containers/MemoryImageAllocator.cpp, строка 33 · function

```
void FMemoryImageAllocatorBase::MoveToEmpty(FMemoryImageAllocatorBase & Other)
```

AST · строки 33–46

```
35 Вызывает checkSlow(this != &Other)
36 Если (!Data.IsFrozen())
38   Объявляет — FScriptContainerElement* LocalData = Data.Get();
39   Если (LocalData)
41     Вызывает FMemory::Free(LocalData)
44 Записывает в Data значение Other.Data
45 Записывает в Other.Data значение nullptr
```

<a id="sym-1189289"></a>

## FMemoryImageAllocatorBase::ResizeAllocation

Source/Runtime/Core/Private/Containers/MemoryImageAllocator.cpp, строка 48 · function

```
void FMemoryImageAllocatorBase::ResizeAllocation(int32 CurrentNum,int32 NewMax,SIZE_T NumBytesPerElement,uint32 Alignment)
```

AST · строки 48–72

```
50 Объявляет — FScriptContainerElement* LocalData = Data.Get();
52 Если (Data.IsFrozen())
55   Если (UNLIKELY((uint32)NewMax > (uint32)CurrentNum))
57     Вызывает UE::Core::Private::OnInvalidMemoryImageAllocatorNum(NewMax, NumBytesPerElement)
60 Иначе
60   Если (LocalData || NewMax > 0)
62     Операция — static_assert(sizeof(int32) <= sizeof(SIZE_T), "SIZE_T is expected to be larger than int32");
65     Если (UNLIKELY(NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32))
67       Вызывает UE::Core::Private::OnInvalidMemoryImageAllocatorNum(NewMax, NumBytesPerElement)
70     Записывает в Data значение (FScriptContainerElement*)FMemory::Realloc(LocalData, NewMax*NumBytesPerElement, Alignment)
```

<a id="sym-1189290"></a>

## FMemoryImageAllocatorBase::WriteMemoryImage

Source/Runtime/Core/Private/Containers/MemoryImageAllocator.cpp, строка 74 · function

```
void FMemoryImageAllocatorBase::WriteMemoryImage(FMemoryImageWriter & Writer,const FTypeLayoutDesc & TypeDesc,int32 NumAllocatedElements,uint32 Alignment) const
```

AST · строки 74–88

```
76 Если (NumAllocatedElements > 0)
78   Объявляет — const void* RawPtr = GetAllocation();
79   Вызывает check(RawPtr)
80   Объявляет — FMemoryImageWriter ArrayWriter = Writer.WritePointer(TypeDesc);
81   Вызывает ArrayWriter.WriteAlignment(Alignment)
82   Вызывает ArrayWriter.WriteObjectArray(RawPtr, TypeDesc, NumAllocatedElements)
84 Иначе
86   Вызывает Writer.WriteNullPointer()
```

<a id="sym-1189291"></a>

## FMemoryImageAllocatorBase::CopyUnfrozen

Source/Runtime/Core/Private/Containers/MemoryImageAllocator.cpp, строка 90 · function

```
void FMemoryImageAllocatorBase::CopyUnfrozen(const FMemoryUnfreezeContent & Context,const FTypeLayoutDesc & TypeDesc,int32 NumAllocatedElements,void * OutDst) const
```

AST · строки 90–111

```
92 Если (NumAllocatedElements > 0)
94   Объявляет — const uint8* FrozenObject = (uint8*)GetAllocation();
95   Объявляет — uint8* UnfrozenDst = (uint8*)OutDst;
97   Объявляет — FTypeLayoutDesc::FUnfrozenCopyFunc* Func = TypeDesc.UnfrozenCopyFunc;
98   Объявляет — const uint32 ElementSize = TypeDesc.Size;
99   Объявляет — const uint32 ElementAlign = TypeDesc.Alignment;
100   Объявляет — const uint32 FrozenElementAlign = Freeze::GetTargetAlignment(TypeDesc, Context.FrozenLayoutParameters);
101   Объявляет — uint32 FrozenOffset = 0u;
102   Объявляет — uint32 UnfrozenOffset = 0u;
104   Цикл — for (int32 i = 0; i < NumAllocatedElements; ++i)
106     Объявляет — const uint32 FrozenElementSize = Func(Context, FrozenObject + FrozenOffset, TypeDesc, UnfrozenDst + UnfrozenOffset);
107     Записывает в FrozenOffset значение Align(FrozenOffset + FrozenElementSize, FrozenElementAlign)
108     Записывает в UnfrozenOffset значение Align(UnfrozenOffset + ElementSize, ElementAlign)
```

<a id="sym-1189292"></a>

## FMemoryImageAllocatorBase::ToString

Source/Runtime/Core/Private/Containers/MemoryImageAllocator.cpp, строка 113 · function

```
void FMemoryImageAllocatorBase::ToString(const FTypeLayoutDesc & TypeDesc,int32 NumAllocatedElements,int32 MaxAllocatedElements,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext) const
```

AST · строки 113–133

```
115 Вызывает OutContext.String->Appendf(TEXT("TArray<%s>, Num: %d, Max: %d\n"), TypeDesc.Name, NumAllocatedElements, MaxAllocatedElements)
116 Операция — ++OutContext.Indent
118 Объявляет — const void* RawPtr = GetAllocation();
119 Объявляет — FTypeLayoutDesc::FToStringFunc* Func = TypeDesc.ToStringFunc;
120 Объявляет — const uint32 ElementSize = TypeDesc.Size;
122 Цикл — for (int32 i = 0; i < NumAllocatedElements; ++i)
124   Вызывает OutContext.AppendIndent()
125   Вызывает OutContext.String->Appendf(TEXT("[%d]: "), i)
126   Вызывает Func((uint8*)RawPtr + ElementSize * i, TypeDesc, LayoutParams, OutContext)
132 Операция — --OutContext.Indent
```

<a id="sym-1189293"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStackTracker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1189294"></a>

## FStackTracker::FStackTracker

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 23 · function

```
FStackTracker::FStackTracker(StackTrackerUpdateFn InUpdateFn,StackTrackerReportFn InReportFn,StackTrackerDeleteUserDataFn InDeleteUserDataFn,bool bInIsEnabled)
```

AST · строки 23–33

```
24 Инициализирует — : bAvoidCapturing(false) , bIsEnabled(bInIsEnabled) , StartFrameCounter(0) , StopFrameCounter(0) , UpdateFn(InUpdateFn) , ReportFn(InReportFn) , DeleteUserDataFn(InDeleteUserDataFn ? InDeleteUserDataFn : &FStackTracker::DefaultDeleteUserDataFn)
31 Пустое тело функции.
```

<a id="sym-1189295"></a>

## FStackTracker::DefaultDeleteUserDataFn

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 35 · function

```
void FStackTracker::DefaultDeleteUserDataFn(void * UserData)
```

Передаёт управление FMemory::Free с аргументами UserData. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FMemory::Free(UserData)
```

<a id="sym-1189296"></a>

## FStackTracker::CaptureStackTrace

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 45 · function

```
void FStackTracker::CaptureStackTrace(int32 EntriesToIgnore,void * UserData,int32 StackLen,bool bLookupStringsForAliasRemoval)
```

AST · строки 45–147

```
48 Если ( !bAvoidCapturing && bIsEnabled )
51   Записывает в bAvoidCapturing значение true
54   Объявляет — int32 Size = (MAX_BACKTRACE_DEPTH + EntriesToIgnore) * sizeof(uint64);
55   Объявляет — uint64* FullBackTrace = static_cast<uint64*>(FMemory_Alloca(Size));
57   Вызывает FMemory::Memzero(FullBackTrace, Size)
59   Вызывает FPlatformStackWalk::CaptureStackBackTrace( FullBackTrace, MAX_BACKTRACE_DEPTH + EntriesToIgnore )
60   Вызывает CA_ASSUME(FullBackTrace)
63   Объявляет — uint64* BackTrace = &FullBackTrace[EntriesToIgnore];
64   Если (StackLen < MAX_BACKTRACE_DEPTH)
66     Вызывает FMemory::Memzero(BackTrace + StackLen, sizeof(uint64) * (MAX_BACKTRACE_DEPTH - StackLen))
68   Если (bLookupStringsForAliasRemoval)
70     Цикл — for (int32 Index = 0; Index < StackLen; Index++)
72       Если (BackTrace[Index])
74         Объявляет — uint64* Existing = AliasMap.Find(BackTrace[Index]);
75         Если (Existing)
77           Записывает в BackTrace[Index] значение *Existing
79         Иначе
81           Объявляет — ANSICHAR AddressInformation[512];
82           Записывает в AddressInformation[0] значение 0
83           Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString( 1, BackTrace[Index], AddressInformation, UE_ARRAY_COUNT(AddressInformation)-1 )
84           Объявляет — FString Symbol(AddressInformation);
85           Объявляет — int32 Spot = Symbol.Find(TEXT(" - "), ESearchCase::CaseSensitive);
86           Если (Spot != INDEX_NONE)
88             Вызывает Symbol.RightChopInline(Spot + 3, EAllowShrinking::No)
90           Записывает в Existing значение StringAliasMap.Find(Symbol)
91           Если (Existing)
93             Вызывает AliasMap.Add(BackTrace[Index], *Existing)
94             Записывает в BackTrace[Index] значение *Existing
96           Иначе
98             Вызывает AliasMap.Add(BackTrace[Index], BackTrace[Index])
99             Вызывает StringAliasMap.Add(Symbol, BackTrace[Index])
105   Объявляет — uint32 CRC = FCrc::MemCrc_DEPRECATED( BackTrace, MAX_BACKTRACE_DEPTH * sizeof(uint64) );
108   Объявляет — int32* IndexPtr = CRCToCallStackIndexMap.Find( CRC );
110   Если ( IndexPtr )
113     Операция — CallStacks[*IndexPtr].StackCount++
114     Если (UpdateFn)
116       Вызывает UpdateFn(CallStacks[*IndexPtr], UserData)
121     Если (UserData)
123       Вызывает DeleteUserDataFn(UserData)
127   Иначе
130     Объявляет — int32 Index = CallStacks.AddUninitialized();
131     Вызывает CRCToCallStackIndexMap.Add( CRC, Index )
134     Объявляет — FCallStack& CallStack = CallStacks[Index];
135     Вызывает FMemory::Memcpy( CallStack.Addresses, BackTrace, sizeof(uint64) * MAX_BACKTRACE_DEPTH )
136     Записывает в CallStack.StackCount значение 1
137     Записывает в CallStack.UserData значение UserData
141   Записывает в bAvoidCapturing значение false
143 Иначе
143   Если (UserData)
145     Вызывает DeleteUserDataFn(UserData)
```

<a id="sym-1189297"></a>

## FStackTracker::DumpStackTraces

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 152 · function

```
void FStackTracker::DumpStackTraces(int32 StackThreshold,FOutputDevice & Ar,float SampleCountCorrectionFactor)
```

AST с фрагментами · строки 152–253

```
154 Вызывает check(SampleCountCorrectionFactor > 0.0f)
156 Вызывает check( !bAvoidCapturing )
157 Записывает в bAvoidCapturing значение true
160 Объявляет — TArray<FCallStack> SortedCallStacks = CallStacks;
162 Операция — struct FCompareStackCount { FORCEINLINE bool operator()( const FCallStack& A, const FCallStack& B ) const { return B.StackCount < A.StackCount; } }
167 Вызывает SortedCallStacks.Sort( FCompareStackCount() )
170 Объявляет — uint64 TotalStackCount = 0;
171 Цикл — for( int32 CallStackIndex=0; CallStackIndex<SortedCallStacks.Num(); CallStackIndex++ )
173   Объявляет — const FCallStack& CallStack = SortedCallStacks[CallStackIndex];
174   Обновляет TotalStackCount операцией += с CallStack.StackCount
178 Объявляет — uint64 FramesCaptured = 0;
179 Если ( bIsEnabled )
181   Записывает в FramesCaptured значение GFrameCounter - StartFrameCounter
183 Иначе
185   Записывает в FramesCaptured значение StopFrameCounter - StartFrameCounter
187 Если (!FramesCaptured)
189   Записывает в FramesCaptured значение 1
193 Если (SampleCountCorrectionFactor != 1.0f)
195   Записывает в StackThreshold значение FMath::Max<int32>(1, int32(float(StackThreshold) / SampleCountCorrectionFactor))
197   Вызывает Ar.Logf(TEXT("Captured %i unique callstacks averaging %f function calls per frame"), SortedCallStacks.Num(), float(TotalStackCount) * SampleCountCorrectionFactor)
199 Иначе
201   Вызывает Ar.Logf(TEXT("Captured %i unique callstacks totalling %i function calls over %i frames, averaging %5.2f calls/frame, Avg Per Frame"), SortedCallStacks.Num(), (int32)TotalStackCount, FramesCaptured, (float)TotalStackCount / (float)FramesCaptured)
205 Цикл — for( int32 CallStackIndex=0; CallStackIndex<SortedCallStacks.Num(); CallStackIndex++ )
207   Объявляет — const FCallStack& CallStack = SortedCallStacks[CallStackIndex];
210   Если ( CallStack.StackCount > StackThreshold )
212     Объявляет — FString CallStackString;
213     Если (SampleCountCorrectionFactor != 1.0f)
216       Записывает в CallStackString значение FString::FromInt((int32)(float(CallStack.StackCount) * SampleCountCorrectionFactor))
217       Обновляет CallStackString операцией += с FString::Printf( TEXT(",%5.2f"), float(CallStack.StackCount) * SampleCountCorrectionFactor)
219     Иначе
222       Записывает в CallStackString значение FString::FromInt((int32)CallStack.StackCount)
223       Обновляет CallStackString операцией += с FString::Printf( TEXT(",%5.2f"), static_cast<float>(CallStack.StackCount)/static_cast<float>(FramesCaptured) )
228     Цикл — for( int32 AddressIndex=0; AddressIndex<UE_ARRAY_COUNT(CallStack.Addresses) && CallStack.Addresses[AddressIndex]; AddressIndex++ )
230       Объявляет — ANSICHAR AddressInformation[512];
231       Записывает в AddressInformation[0] значение 0
232       Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString( AddressIndex, CallStack.Addresses[AddressIndex], AddressInformation, UE_ARRAY_COUNT(AddressInformation)-1 )
233       Записывает в CallStackString значение CallStackString + TEXT(LINE_TERMINATOR_ANSI ",,,") + FString(AddressInformation)
237     Вызывает Ar.Logf(TEXT(",%s"),*CallStackString)
240     Если (ReportFn)
242       Вызывает ReportFn(CallStack, CallStack.StackCount, Ar)
245   Иначе
247     Выходит из ближайшего цикла или switch — break;
252 Записывает в bAvoidCapturing значение false
```

<a id="sym-1189298"></a>

## FStackTracker::DumpStackTraces::FCompareStackCount::operator ()

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 164 · function

```
bool FStackTracker::DumpStackTraces::FCompareStackCount::operator ()(const FCallStack & A,const FCallStack & B) const
```

Результат определяет оператор < для левого операнда B.StackCount и правого операнда A.StackCount.

AST · строки 164–164

```
164 Возвращает B.StackCount < A.StackCount
```

<a id="sym-1189299"></a>

## FStackTracker::ResetTracking

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 256 · function

```
void FStackTracker::ResetTracking()
```

AST · строки 256–275

```
258 Вызывает check(!bAvoidCapturing)
259 Вызывает CRCToCallStackIndexMap.Empty()
262 Цикл — for(int32 i=0; i<CallStacks.Num(); i++)
264   Если (CallStacks[i].UserData)
266     Вызывает DeleteUserDataFn(CallStacks[i].UserData)
270 Вызывает CallStacks.Empty()
273 Записывает в StartFrameCounter значение GFrameCounter
274 Записывает в StopFrameCounter значение GFrameCounter
```

<a id="sym-1189300"></a>

## FStackTracker::ToggleTracking

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 278 · function

```
void FStackTracker::ToggleTracking()
```

Передаёт управление ToggleTracking с аргументами !bIsEnabled, false. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает ToggleTracking(!bIsEnabled, false)
```

<a id="sym-1189301"></a>

## FStackTracker::ToggleTracking

Source/Runtime/Core/Private/Containers/StackTracker.cpp, строка 283 · function

```
void FStackTracker::ToggleTracking(bool bEnable,bool bSilent)
```

AST · строки 283–307

```
285 Если (bEnable != bIsEnabled)
287   Записывает в bIsEnabled значение bEnable
289   Если ( bIsEnabled )
291     Если (!bSilent)
293       Вызывает UE_LOGF(LogStackTracker, Log, "Stack tracking is now enabled.")
295     Записывает в StartFrameCounter значение GFrameCounter
298   Иначе
300     Записывает в StopFrameCounter значение GFrameCounter
301     Если (!bSilent)
303       Вызывает UE_LOGF(LogStackTracker, Log, "Stack tracking is now disabled.")
```

<a id="sym-1189302"></a>

## CHECK

Source/Runtime/Core/Private/Containers/StaticBitArrayTests.cpp, строка 33 · prototype

```
CHECK(Bits)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1189303"></a>

## WriterAr

Source/Runtime/Core/Private/Containers/StaticBitArrayTests.cpp, строка 59 · prototype

```
FMemoryWriter WriterAr(MemoryBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189304"></a>

## ReaderAr

Source/Runtime/Core/Private/Containers/StaticBitArrayTests.cpp, строка 63 · prototype

```
FMemoryReader ReaderAr(MemoryBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189305"></a>

## FTextRange::CalculateLineRangesFromString

Source/Runtime/Core/Private/Containers/String.cpp, строка 16 · function

```
void FTextRange::CalculateLineRangesFromString(const FString & Input,TArray<FTextRange> & LineRanges)
```

AST · строки 16–47

```
18 Операция — using ElementType = FString::ElementType;
20 Объявляет — int32 LineBeginIndex = 0;
23 Объявляет — const ElementType* const InputStart = *Input;
24 Цикл — for (const ElementType* CurrentChar = InputStart; CurrentChar && *CurrentChar; ++CurrentChar)
27   Объявляет — const bool bIsWindowsNewLine = (*CurrentChar == '\r' && *(CurrentChar + 1) == '\n');
28   Если (bIsWindowsNewLine || TChar<ElementType>::IsLinebreak(*CurrentChar))
30     Объявляет — const int32 LineEndIndex = UE_PTRDIFF_TO_INT32(CurrentChar - InputStart);
31     Вызывает check(LineEndIndex >= LineBeginIndex)
32     Вызывает LineRanges.Emplace(FTextRange(LineBeginIndex, LineEndIndex))
34     Если (bIsWindowsNewLine)
36       Операция — ++CurrentChar
38     Записывает в LineBeginIndex значение UE_PTRDIFF_TO_INT32(CurrentChar - InputStart) + 1
43 Если (LineBeginIndex <= Input.Len())
45   Вызывает LineRanges.Emplace(FTextRange(LineBeginIndex, Input.Len()))
```

<a id="sym-1189306"></a>

## UE::Core::Private::StripNegativeZero

Source/Runtime/Core/Private/Containers/String.cpp, строка 52 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Core::Private::StripNegativeZero(double & InFloat)
```

AST · строки 52–58

```
57 Обновляет InFloat операцией += с 0.0f
```

<a id="sym-1189307"></a>

## UE::Core::Private::MatchesWildcardRecursive

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 38 · function

```
bool UE::Core::Private::MatchesWildcardRecursive(const UE_STRING_CHARTYPE * Target,int32 TargetLength,const UE_STRING_CHARTYPE * Wildcard,int32 WildcardLength,CompareType Compare)
```

AST · строки 38–120

```
41 Цикл — for (;;)
43   Если (WildcardLength == 0)
45     Возвращает TargetLength == 0
48   Объявляет — UE_STRING_CHARTYPE WCh = *Wildcard;
49   Если (WCh == CHARTEXT(UE_STRING_CHARTYPE, '*') || WCh == CHARTEXT(UE_STRING_CHARTYPE, '?'))
51     Выходит из ближайшего цикла или switch — break;
54   Если (TargetLength == 0 || !Compare(*Target, WCh))
56     Возвращает false
59   Операция — ++Target
60   Операция — ++Wildcard
61   Операция — --TargetLength
62   Операция — --WildcardLength
67 Объявляет — const UE_STRING_CHARTYPE* TPtr = Target + TargetLength;
68 Объявляет — const UE_STRING_CHARTYPE* WPtr = Wildcard + WildcardLength;
69 Цикл — for (;;)
71   Если (TargetLength == 0)
73     Выходит из ближайшего цикла или switch — break;
76   Операция — --TPtr
77   Операция — --WPtr
81   Объявляет — UE_STRING_CHARTYPE WCh = *WPtr;
82   Если (WCh == CHARTEXT(UE_STRING_CHARTYPE, '*') || WCh == CHARTEXT(UE_STRING_CHARTYPE, '?'))
84     Выходит из ближайшего цикла или switch — break;
87   Если (!Compare(*TPtr, WCh))
89     Возвращает false
92   Операция — --TargetLength
93   Операция — --WildcardLength
97 Объявляет — UE_STRING_CHARTYPE FirstWild = *Wildcard;
98 Если (WildcardLength == 1 && (FirstWild == CHARTEXT(UE_STRING_CHARTYPE, '*') || TargetLength < 2))
100   Возвращает true
102 Операция — ++Wildcard
103 Операция — --WildcardLength
106 Объявляет — int32 MaxNum = TargetLength;
107 Если (FirstWild == CHARTEXT(UE_STRING_CHARTYPE, '?') && MaxNum > 1)
109   Записывает в MaxNum значение 1
112 Цикл — for (int32 Index = 0; Index <= MaxNum; ++Index)
114   Если (MatchesWildcardRecursive(Target + Index, TargetLength - Index, Wildcard, WildcardLength, Compare))
116     Возвращает true
119 Возвращает false
```

<a id="sym-1189308"></a>

## UE::Core::Private::AppendCharacters

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 123 · function

```
void UE::Core::Private::AppendCharacters(TArray<UE_STRING_CHARTYPE> & Out,const SrcCharType * Str,int32 Count)
```

AST · строки 123–171

```
125 Вызывает check(Count >= 0)
127 Если (!Count)
129   Завершает вызов без значения
132 Вызывает checkSlow(Str)
134 Объявляет — int32 OldEnd = Out.Num();
138 Вызывает Out.AddUninitialized(Count + (OldEnd ? 0 : 1))
139 Обновляет OldEnd операцией -= с OldEnd ? 1 : 0
141 Объявляет — UE_STRING_CHARTYPE* Dest = Out.GetData() + OldEnd;
144 Объявляет — UE_STRING_CHARTYPE* NewEnd = FPlatformString::Convert(Dest, Count, Str, Count);
145 Если (!NewEnd)
149   Объявляет — int32 Length = FPlatformString::ConvertedLength<UE_STRING_CHARTYPE>(Str, Count);
152   Вызывает Out.AddUninitialized(Length - Count)
155   Записывает в Dest значение Out.GetData() + OldEnd
157   Записывает в NewEnd значение FPlatformString::Convert(Dest, Length, Str, Count)
158   Вызывает checkSlow(NewEnd)
160 Иначе
162   Объявляет — int32 NewEndIndex = (int32)(NewEnd - Dest);
163   Если (NewEndIndex < Count)
165     Вызывает Out.SetNumUninitialized(OldEnd + NewEndIndex + 1, EAllowShrinking::No)
170 Записывает в *NewEnd значение CHARTEXT(UE_STRING_CHARTYPE, '\0')
```

<a id="sym-1189309"></a>

## UE::Core::Private::ConstructFromCString

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 174 · function

```
void UE::Core::Private::ConstructFromCString(TArray<UE_STRING_CHARTYPE> & Data,const SrcCharType * Src,int32 ExtraSlack)
```

AST · строки 174–192

```
176 Вызывает checkf(Src, TEXT("Unable to construct string from a null pointer"))
177 Вызывает checkf(ExtraSlack >= 0, TEXT("Unable to construct string with negative slack"))
179 Если (*Src)
181   Объявляет — int32 SrcLen = TCString<SrcCharType>::Strlen(Src) + 1;
182   Объявляет — int32 DestLen = FPlatformString::ConvertedLength<UE_STRING_CHARTYPE>(Src, SrcLen);
183   Вызывает Data.Reserve(DestLen + ExtraSlack)
184   Вызывает Data.AddUninitialized(DestLen)
186   Вызывает FPlatformString::Convert(Data.GetData(), DestLen, Src, SrcLen)
188 Иначе
188   Если (ExtraSlack > 0)
190     Вызывает Data.Reserve(ExtraSlack + 1)
```

<a id="sym-1189310"></a>

## UE::Core::Private::ConstructWithLength

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 195 · function

```
void UE::Core::Private::ConstructWithLength(TArray<UE_STRING_CHARTYPE> & Data,const SrcCharType * InSrc,int32 InCount,int32 ExtraSlack)
```

AST · строки 195–216

```
197 Вызывает checkf(InSrc || InCount == 0, TEXT("Unable to construct string from a null pointer"))
198 Вызывает checkf(InCount >= 0, TEXT("Unable to construct string with a negative size"))
199 Вызывает checkf(ExtraSlack >= 0, TEXT("Unable to construct string with negative slack"))
201 Объявляет — int32 DestLen = FPlatformString::ConvertedLength<UE_STRING_CHARTYPE>(InSrc, InCount);
202 Если (DestLen > 0)
204   Вызывает Data.Reserve(DestLen + ExtraSlack + 1)
205   Вызывает Data.AddUninitialized(DestLen + 1)
207   Объявляет — UE_STRING_CHARTYPE* DataPtr = Data.GetData();
209   Вызывает FPlatformString::Convert(DataPtr, DestLen, InSrc, InCount)
210   Записывает в DataPtr[DestLen] значение CHARTEXT(UE_STRING_CHARTYPE, '\0')
212 Иначе
212   Если (ExtraSlack > 0)
214     Вызывает Data.Reserve(ExtraSlack + 1)
```

<a id="sym-1189311"></a>

## UE::Core::Private::ConstructWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 219 · function

```
void UE::Core::Private::ConstructWithSlack(TArray<UE_STRING_CHARTYPE> & Data,const SrcCharType * Src,int32 ExtraSlack)
```

AST · строки 219–237

```
221 Вызывает checkf(Src, TEXT("Unable to construct string from a null pointer"))
222 Вызывает checkf(ExtraSlack >= 0, TEXT("Unable to construct string with negative slack"))
224 Если (*Src)
226   Объявляет — int32 SrcLen = TCString<SrcCharType>::Strlen(Src) + 1;
227   Объявляет — int32 DestLen = FPlatformString::ConvertedLength<UE_STRING_CHARTYPE>(Src, SrcLen);
228   Вызывает Data.Reserve(DestLen + ExtraSlack)
229   Вызывает Data.AddUninitialized(DestLen)
231   Вызывает FPlatformString::Convert(Data.GetData(), DestLen, Src, SrcLen)
233 Иначе
233   Если (ExtraSlack > 0)
235     Вызывает Data.Reserve(ExtraSlack + 1)
```

<a id="sym-1189312"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 240 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const ANSICHAR * Str)
```

AST · строки 240–240

```
240 Если (Str)
240   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, 0)
```

<a id="sym-1189313"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 241 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const WIDECHAR * Str)
```

AST · строки 241–241

```
241 Если (Str)
241   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, 0)
```

<a id="sym-1189314"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 242 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const UTF8CHAR * Str)
```

AST · строки 242–242

```
242 Если (Str)
242   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, 0)
```

<a id="sym-1189315"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 243 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const UCS2CHAR * Str)
```

AST · строки 243–243

```
243 Если (Str)
243   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, 0)
```

<a id="sym-1189316"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 244 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const UTF32CHAR * Str)
```

AST · строки 244–244

```
244 Если (Str)
244   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, 0)
```

<a id="sym-1189317"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 247 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(int32 Len,const ANSICHAR * Str)
```

AST · строки 247–247

```
247 Если (Str && *Str)
247   Вызывает UE::Core::Private::ConstructWithLength(Data, Str, Len, 0)
```

<a id="sym-1189318"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 248 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(int32 Len,const WIDECHAR * Str)
```

AST · строки 248–248

```
248 Если (Str && *Str)
248   Вызывает UE::Core::Private::ConstructWithLength(Data, Str, Len, 0)
```

<a id="sym-1189319"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 249 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(int32 Len,const UTF8CHAR * Str)
```

AST · строки 249–249

```
249 Если (Str && *Str)
249   Вызывает UE::Core::Private::ConstructWithLength(Data, Str, Len, 0)
```

<a id="sym-1189320"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 250 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(int32 Len,const UCS2CHAR * Str)
```

AST · строки 250–250

```
250 Если (Str && *Str)
250   Вызывает UE::Core::Private::ConstructWithLength(Data, Str, Len, 0)
```

<a id="sym-1189321"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 251 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const ANSICHAR * Str,int32 ExtraSlack)
```

AST · строки 251–251

```
251 Если (Str)
251   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, ExtraSlack)
251 Иначе
251   Если (ExtraSlack > 0)
251     Вызывает Data.Reserve(ExtraSlack + 1)
```

<a id="sym-1189322"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 252 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const WIDECHAR * Str,int32 ExtraSlack)
```

AST · строки 252–252

```
252 Если (Str)
252   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, ExtraSlack)
252 Иначе
252   Если (ExtraSlack > 0)
252     Вызывает Data.Reserve(ExtraSlack + 1)
```

<a id="sym-1189323"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 253 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const UTF8CHAR * Str,int32 ExtraSlack)
```

AST · строки 253–253

```
253 Если (Str)
253   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, ExtraSlack)
253 Иначе
253   Если (ExtraSlack > 0)
253     Вызывает Data.Reserve(ExtraSlack + 1)
```

<a id="sym-1189324"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 254 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const UCS2CHAR * Str,int32 ExtraSlack)
```

AST · строки 254–254

```
254 Если (Str)
254   Вызывает UE::Core::Private::ConstructFromCString(Data, Str, ExtraSlack)
254 Иначе
254   Если (ExtraSlack > 0)
254     Вызывает Data.Reserve(ExtraSlack + 1)
```

<a id="sym-1189325"></a>

## UE_STRING_CLASS::ConstructFromPtrSize

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 257 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSize(const ANSICHAR * Str,int32 Len)
```

AST · строки 257–257

```
257 Объявляет — UE_STRING_CLASS Result;
257 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, 0)
257 Возвращает Result
```

<a id="sym-1189326"></a>

## UE_STRING_CLASS::ConstructFromPtrSize

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 258 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSize(const WIDECHAR * Str,int32 Len)
```

AST · строки 258–258

```
258 Объявляет — UE_STRING_CLASS Result;
258 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, 0)
258 Возвращает Result
```

<a id="sym-1189327"></a>

## UE_STRING_CLASS::ConstructFromPtrSize

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 259 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSize(const UTF8CHAR * Str,int32 Len)
```

AST · строки 259–259

```
259 Объявляет — UE_STRING_CLASS Result;
259 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, 0)
259 Возвращает Result
```

<a id="sym-1189328"></a>

## UE_STRING_CLASS::ConstructFromPtrSize

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 260 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSize(const UCS2CHAR * Str,int32 Len)
```

AST · строки 260–260

```
260 Объявляет — UE_STRING_CLASS Result;
260 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, 0)
260 Возвращает Result
```

<a id="sym-1189329"></a>

## UE_STRING_CLASS::ConstructFromPtrSize

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 261 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSize(const UTF32CHAR * Str,int32 Len)
```

AST · строки 261–261

```
261 Объявляет — UE_STRING_CLASS Result;
261 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, 0)
261 Возвращает Result
```

<a id="sym-1189330"></a>

## UE_STRING_CLASS::ConstructWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 262 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructWithSlack(const ANSICHAR * Str,int32 ExtraSlack)
```

AST · строки 262–262

```
262 Объявляет — UE_STRING_CLASS Result;
262 Вызывает UE::Core::Private::ConstructFromCString(Result.Data, Str, ExtraSlack)
262 Возвращает Result
```

<a id="sym-1189331"></a>

## UE_STRING_CLASS::ConstructWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 263 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructWithSlack(const WIDECHAR * Str,int32 ExtraSlack)
```

AST · строки 263–263

```
263 Объявляет — UE_STRING_CLASS Result;
263 Вызывает UE::Core::Private::ConstructFromCString(Result.Data, Str, ExtraSlack)
263 Возвращает Result
```

<a id="sym-1189332"></a>

## UE_STRING_CLASS::ConstructWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 264 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructWithSlack(const UTF8CHAR * Str,int32 ExtraSlack)
```

AST · строки 264–264

```
264 Объявляет — UE_STRING_CLASS Result;
264 Вызывает UE::Core::Private::ConstructFromCString(Result.Data, Str, ExtraSlack)
264 Возвращает Result
```

<a id="sym-1189333"></a>

## UE_STRING_CLASS::ConstructWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 265 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructWithSlack(const UCS2CHAR * Str,int32 ExtraSlack)
```

AST · строки 265–265

```
265 Объявляет — UE_STRING_CLASS Result;
265 Вызывает UE::Core::Private::ConstructFromCString(Result.Data, Str, ExtraSlack)
265 Возвращает Result
```

<a id="sym-1189334"></a>

## UE_STRING_CLASS::ConstructWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 266 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructWithSlack(const UTF32CHAR * Str,int32 ExtraSlack)
```

AST · строки 266–266

```
266 Объявляет — UE_STRING_CLASS Result;
266 Вызывает UE::Core::Private::ConstructFromCString(Result.Data, Str, ExtraSlack)
266 Возвращает Result
```

<a id="sym-1189335"></a>

## UE_STRING_CLASS::ConstructFromPtrSizeWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 267 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSizeWithSlack(const ANSICHAR * Str,int32 Len,int32 ExtraSlack)
```

AST · строки 267–267

```
267 Объявляет — UE_STRING_CLASS Result;
267 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, ExtraSlack)
267 Возвращает Result
```

<a id="sym-1189336"></a>

## UE_STRING_CLASS::ConstructFromPtrSizeWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 268 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSizeWithSlack(const WIDECHAR * Str,int32 Len,int32 ExtraSlack)
```

AST · строки 268–268

```
268 Объявляет — UE_STRING_CLASS Result;
268 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, ExtraSlack)
268 Возвращает Result
```

<a id="sym-1189337"></a>

## UE_STRING_CLASS::ConstructFromPtrSizeWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 269 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSizeWithSlack(const UTF8CHAR * Str,int32 Len,int32 ExtraSlack)
```

AST · строки 269–269

```
269 Объявляет — UE_STRING_CLASS Result;
269 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, ExtraSlack)
269 Возвращает Result
```

<a id="sym-1189338"></a>

## UE_STRING_CLASS::ConstructFromPtrSizeWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 270 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSizeWithSlack(const UCS2CHAR * Str,int32 Len,int32 ExtraSlack)
```

AST · строки 270–270

```
270 Объявляет — UE_STRING_CLASS Result;
270 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, ExtraSlack)
270 Возвращает Result
```

<a id="sym-1189339"></a>

## UE_STRING_CLASS::ConstructFromPtrSizeWithSlack

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 271 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConstructFromPtrSizeWithSlack(const UTF32CHAR * Str,int32 Len,int32 ExtraSlack)
```

AST · строки 271–271

```
271 Объявляет — UE_STRING_CLASS Result;
271 Вызывает UE::Core::Private::ConstructWithLength(Result.Data, Str, Len, ExtraSlack)
271 Возвращает Result
```

<a id="sym-1189340"></a>

## UE_STRING_CLASS::operator =

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 273 · function

```
UE_STRING_CLASS & UE_STRING_CLASS::operator =(const ElementType * Other)
```

Границы Ctags · строки 273–287

```
275 Если (Data.GetData() != Other)
277   Объявляет — int32 Len = (Other && *Other) ? TCString<ElementType>::Strlen(Other) + 1 : 0;
278   Вызывает Data.Empty(Len)
279   Вызывает Data.AddUninitialized(Len)
281   Если (Len)
283     Вызывает FMemory::Memcpy(Data.GetData(), Other, Len * sizeof(ElementType))
286 Возвращает *this
```

<a id="sym-1189341"></a>

## UE_STRING_CLASS::AssignRange

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 290 · function

```
void UE_STRING_CLASS::AssignRange(const ElementType * OtherData,int32 OtherLen)
```

AST · строки 290–316

```
292 Если (OtherLen == 0)
294   Вызывает Empty()
296 Иначе
298   Объявляет — const int32 ThisLen = Len();
299   Если (OtherLen <= ThisLen)
302     Объявляет — ElementType* DataPtr = Data.GetData();
303     Вызывает FMemory::Memmove(DataPtr, OtherData, OtherLen * sizeof(ElementType))
304     Записывает в DataPtr[OtherLen] значение CHARTEXT(ElementType, '\0')
305     Вызывает Data.RemoveAt(OtherLen + 1, ThisLen - OtherLen)
307   Иначе
309     Вызывает Data.Empty(OtherLen + 1)
310     Вызывает Data.AddUninitialized(OtherLen + 1)
311     Объявляет — ElementType* DataPtr = Data.GetData();
312     Вызывает FMemory::Memcpy(DataPtr, OtherData, OtherLen * sizeof(ElementType))
313     Записывает в DataPtr[OtherLen] значение CHARTEXT(ElementType, '\0')
```

<a id="sym-1189342"></a>

## UE_STRING_CLASS::Reserve

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 318 · function

```
void UE_STRING_CLASS::Reserve(int32 CharacterCount)
```

AST · строки 318–325

```
320 Вызывает checkSlow(CharacterCount >= 0 && CharacterCount < MAX_int32)
321 Если (CharacterCount > 0)
323   Вызывает Data.Reserve(CharacterCount + 1)
```

<a id="sym-1189343"></a>

## UE_STRING_CLASS::Empty

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 327 · function

```
void UE_STRING_CLASS::Empty(int32 Slack)
```

Передаёт управление Data.Empty с аргументами Slack ? Slack + 1 : 0. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает Data.Empty(Slack ? Slack + 1 : 0)
```

<a id="sym-1189344"></a>

## UE_STRING_CLASS::Empty

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 332 · function

```
void UE_STRING_CLASS::Empty()
```

Передаёт управление Data.Empty с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Data.Empty(0)
```

<a id="sym-1189345"></a>

## UE_STRING_CLASS::Reset

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 337 · function

```
void UE_STRING_CLASS::Reset(int32 NewReservedSize)
```

AST · строки 337–345

```
339 Объявляет — const int32 NewSizeIncludingTerminator = (NewReservedSize > 0) ? (NewReservedSize + 1) : 0;
340 Вызывает Data.Reset(NewSizeIncludingTerminator)
341 Если (ElementType* DataPtr = Data.GetData())
343   Записывает в *DataPtr значение CHARTEXT(ElementType, '\0')
```

<a id="sym-1189346"></a>

## UE_STRING_CLASS::Shrink

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 347 · function

```
void UE_STRING_CLASS::Shrink()
```

Передаёт управление Data.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает Data.Shrink()
```

<a id="sym-1189347"></a>

## UE_STRING_CLASS::GetNSString

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 354 · function

```
NSString * UE_STRING_CLASS::GetNSString() const
```

AST с фрагментами · строки 354–360

```
356 Объявляет — NSString* OutString = (NSString*)GetCFString();
357 Фрагмент с неоднозначным синтаксисом — [OutString autorelease]
357 Операция — ;
359 Возвращает OutString
```

<a id="sym-1189348"></a>

## UE_STRING_CLASS::UE_STRING_CLASS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 367 · function

```
UE_STRING_CLASS::UE_STRING_CLASS(const CFStringRef In)
```

AST · строки 367–387

```
369 Объявляет — uint32_t StringLength = In ? CFStringGetLength(In) : 0;
371 Если (StringLength > 0)
375   Объявляет — const CFStringEncoding Encoding = kCFStringEncodingUTF16LE;
376   Объявляет — CFRange Range = CFRangeMake(0, StringLength);
377   Объявляет — CFIndex BytesNeeded;
378   Если (CFStringGetBytes(In, Range, Encoding, '?', false, NULL, 0, &BytesNeeded) > 0)
380     Объявляет — const size_t Length = BytesNeeded / sizeof(TCHAR);
381     Вызывает Data.Reserve(Length + 1)
382     Вызывает Data.AddUninitialized(Length + 1)
383     Вызывает CFStringGetBytes(In, Range, Encoding, '?', false, (uint8*)Data.GetData(), Length * sizeof(TCHAR) + 1, NULL)
384     Записывает в Data[Length] значение 0
```

<a id="sym-1189349"></a>

## UE_STRING_CLASS::GetCFString

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 393 · function

```
CFStringRef UE_STRING_CLASS::GetCFString() const
```

AST · строки 393–396

```
395 Возвращает CFStringCreateWithBytes(kCFAllocatorDefault, (UInt8*)Data.GetData(), Len() * sizeof(ElementType), kCFStringEncodingUTF16LE, false)
```

<a id="sym-1189350"></a>

## UE_STRING_CLASS::AppendChar

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 399 · function

```
UE_STRING_CLASS & UE_STRING_CLASS::AppendChar(ElementType InChar)
```

Границы Ctags · строки 399–418

```
401 Вызывает CheckInvariants()
403 Если (InChar != 0)
407   Объявляет — int32 InsertIndex = (Data.Num() > 0) ? Data.Num()-1 : 0;
411   Объявляет — int32 InsertCount = (Data.Num() > 0) ? 1 : 2;
413   Вызывает Data.AddUninitialized(InsertCount)
414   Записывает в Data[InsertIndex] значение InChar
415   Записывает в Data[InsertIndex+1] значение CHARTEXT(ElementType, '\0')
417 Возвращает *this
```

<a id="sym-1189351"></a>

## UE_STRING_CLASS::AppendChars

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 420 · function

```
void UE_STRING_CLASS::AppendChars(const ANSICHAR * Str,int32 Count)
```

AST · строки 420–424

```
422 Вызывает CheckInvariants()
423 Вызывает UE::Core::Private::AppendCharacters(Data, Str, Count)
```

<a id="sym-1189352"></a>

## UE_STRING_CLASS::AppendChars

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 426 · function

```
void UE_STRING_CLASS::AppendChars(const WIDECHAR * Str,int32 Count)
```

AST · строки 426–430

```
428 Вызывает CheckInvariants()
429 Вызывает UE::Core::Private::AppendCharacters(Data, Str, Count)
```

<a id="sym-1189353"></a>

## UE_STRING_CLASS::AppendChars

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 432 · function

```
void UE_STRING_CLASS::AppendChars(const UCS2CHAR * Str,int32 Count)
```

AST · строки 432–436

```
434 Вызывает CheckInvariants()
435 Вызывает UE::Core::Private::AppendCharacters(Data, Str, Count)
```

<a id="sym-1189354"></a>

## UE_STRING_CLASS::AppendChars

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 438 · function

```
void UE_STRING_CLASS::AppendChars(const UTF8CHAR * Str,int32 Count)
```

AST · строки 438–442

```
440 Вызывает CheckInvariants()
441 Вызывает UE::Core::Private::AppendCharacters(Data, Str, Count)
```

<a id="sym-1189355"></a>

## UE_STRING_CLASS::AppendChars

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 444 · function

```
void UE_STRING_CLASS::AppendChars(const UTF32CHAR * Str,int32 Count)
```

AST · строки 444–448

```
446 Вызывает CheckInvariants()
447 Вызывает UE::Core::Private::AppendCharacters(Data, Str, Count)
```

<a id="sym-1189356"></a>

## UE_STRING_CLASS::TrimToNullTerminator

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 450 · function

```
void UE_STRING_CLASS::TrimToNullTerminator()
```

AST · строки 450–461

```
452 Если (Data.Num())
454   Объявляет — int32 DataLen = TCString<ElementType>::Strlen(Data.GetData());
455   Вызывает check(DataLen == 0 || DataLen < Data.Num())
456   Объявляет — int32 Len = DataLen > 0 ? DataLen+1 : 0;
458   Вызывает check(Len <= Data.Num())
459   Вызывает Data.RemoveAt(Len, Data.Num()-Len)
```

<a id="sym-1189357"></a>

## UE_STRING_CLASS::Find

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 464 · function

```
int32 UE_STRING_CLASS::Find(const ElementType * SubStr,int32 SubStrLen,ESearchCase::Type SearchCase,ESearchDir::Type SearchDir,int32 StartPosition) const
```

AST · строки 464–520

```
466 Вызывает checkf(SubStrLen >= 0, TEXT("Invalid SubStrLen: %d"), SubStrLen)
468 Если (SearchDir == ESearchDir::FromStart)
470   Объявляет — const ElementType* Start = **this;
471   Объявляет — int32 RemainingLength = Len();
472   Если (StartPosition != INDEX_NONE && RemainingLength > 0)
474     Объявляет — const ElementType* End = Start + RemainingLength;
475     Обновляет Start операцией += с FMath::Clamp(StartPosition, 0, RemainingLength - 1)
476     Записывает в RemainingLength значение UE_PTRDIFF_TO_INT32(End - Start)
478   Объявляет — const ElementType* Tmp = SearchCase == ESearchCase::IgnoreCase ? TCString<ElementType>::Strnistr(Start, RemainingLength, SubStr, SubStrLen) : TCString<ElementType>::Strnstr(Start, RemainingLength, SubStr, SubStrLen);
482   Возвращает Tmp ? UE_PTRDIFF_TO_INT32(Tmp-**this) : INDEX_NONE
484 Иначе
488   Если (SearchCase == ESearchCase::IgnoreCase)
490     Возвращает ToUpper().Find(UE_STRING_CLASS::ConstructFromPtrSize(SubStr, SubStrLen).ToUpper(), ESearchCase::CaseSensitive, SearchDir, StartPosition)
492   Иначе
494     Объявляет — const int32 SearchStringLength=FMath::Max(1, SubStrLen);
496     Если (StartPosition == INDEX_NONE || StartPosition >= Len())
498       Записывает в StartPosition значение Len()
501     Цикл — for (int32 i = StartPosition - SearchStringLength; i >= 0; i--)
503       Объявляет — int32 j;
504       Цикл — for (j=0; j != SubStrLen; j++)
506         Если ((*this)[i+j]!=SubStr[j])
508           Выходит из ближайшего цикла или switch — break;
512       Если (j == SubStrLen)
514         Возвращает i
517     Возвращает INDEX_NONE
```

<a id="sym-1189358"></a>

## UE_STRING_CLASS::Split

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 522 · function

```
bool UE_STRING_CLASS::Split(const UE_STRING_CLASS & InStr,UE_STRING_CLASS * LeftStr,UE_STRING_CLASS * RightStr,ESearchCase::Type SearchCase,ESearchDir::Type SearchDir) const
```

AST · строки 522–559

```
524 Вызывает check(LeftStr != RightStr || LeftStr == nullptr)
526 Объявляет — int32 InPos = Find(InStr, SearchCase, SearchDir);
528 Если (InPos < 0)
530   Возвращает false
533 Если (LeftStr)
535   Если (LeftStr != this)
537     Записывает в *LeftStr значение Left(InPos)
538     Если (RightStr)
540       Записывает в *RightStr значение Mid(InPos + InStr.Len())
543   Иначе
546     Если (RightStr)
548       Записывает в *RightStr значение Mid(InPos + InStr.Len())
550     Записывает в *LeftStr значение Left(InPos)
553 Иначе
553   Если (RightStr)
555     Записывает в *RightStr значение Mid(InPos + InStr.Len())
558 Возвращает true
```

<a id="sym-1189359"></a>

## UE_STRING_CLASS::Split

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 561 · function

```
bool UE_STRING_CLASS::Split(const UE_STRING_CLASS & InStr,UE_STRING_CLASS * LeftStr,UE_STRING_CLASS * RightStr) const
```

Возвращает результат Split с аргументами InStr, LeftStr, RightStr, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает Split(InStr, LeftStr, RightStr, ESearchCase::IgnoreCase)
```

<a id="sym-1189360"></a>

## UE_STRING_CLASS::ToUpper

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 566 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ToUpper() const
```

AST · строки 566–571

```
568 Объявляет — UE_STRING_CLASS New = *this;
569 Вызывает New.ToUpperInline()
570 Возвращает New
```

<a id="sym-1189361"></a>

## UE_STRING_CLASS::ToUpper

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 573 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ToUpper()
```

AST · строки 573–577

```
575 Вызывает this->ToUpperInline()
576 Возвращает MoveTemp(*this)
```

<a id="sym-1189362"></a>

## UE_STRING_CLASS::ToUpperInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 579 · function

```
void UE_STRING_CLASS::ToUpperInline()
```

AST · строки 579–587

```
581 Объявляет — const int32 StringLength = Len();
582 Объявляет — ElementType* RawData = Data.GetData();
583 Цикл — for (int32 i = 0; i < StringLength; ++i)
585   Записывает в RawData[i] значение TChar<ElementType>::ToUpper(RawData[i])
```

<a id="sym-1189363"></a>

## UE_STRING_CLASS::ToLower

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 590 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ToLower() const
```

AST · строки 590–595

```
592 Объявляет — UE_STRING_CLASS New = *this;
593 Вызывает New.ToLowerInline()
594 Возвращает New
```

<a id="sym-1189364"></a>

## UE_STRING_CLASS::ToLower

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 597 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ToLower()
```

AST · строки 597–601

```
599 Вызывает this->ToLowerInline()
600 Возвращает MoveTemp(*this)
```

<a id="sym-1189365"></a>

## UE_STRING_CLASS::ToLowerInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 603 · function

```
void UE_STRING_CLASS::ToLowerInline()
```

AST · строки 603–611

```
605 Объявляет — const int32 StringLength = Len();
606 Объявляет — ElementType* RawData = Data.GetData();
607 Цикл — for (int32 i = 0; i < StringLength; ++i)
609   Записывает в RawData[i] значение TChar<ElementType>::ToLower(RawData[i])
```

<a id="sym-1189366"></a>

## UE_STRING_CLASS::RemoveSpacesInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 613 · function

```
void UE_STRING_CLASS::RemoveSpacesInline()
```

AST · строки 613–638

```
615 Объявляет — const int32 StringLength = Len();
616 Если (StringLength == 0)
618   Завершает вызов без значения
621 Объявляет — ElementType* RawData = Data.GetData();
622 Объявляет — int32 CopyToIndex = 0;
623 Цикл — for (int32 CopyFromIndex = 0; CopyFromIndex < StringLength; ++CopyFromIndex)
625   Если (RawData[CopyFromIndex] != ' ')
627     Записывает в RawData[CopyToIndex] значение RawData[CopyFromIndex]
628     Операция — ++CopyToIndex
633 Если (CopyToIndex <= StringLength)
635   Записывает в RawData[CopyToIndex] значение CHARTEXT(ElementType, '\0')
636   Вызывает Data.SetNum(CopyToIndex + 1, EAllowShrinking::No)
```

<a id="sym-1189367"></a>

## UE_STRING_CLASS::StartsWith

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 640 · function

```
bool UE_STRING_CLASS::StartsWith(const ElementType * InPrefix,int32 InPrefixLen,ESearchCase::Type SearchCase) const
```

AST · строки 640–650

```
642 Если (SearchCase == ESearchCase::IgnoreCase)
644   Возвращает InPrefixLen > 0 && !TCString<ElementType>::Strnicmp(**this, InPrefix, InPrefixLen)
646 Иначе
648   Возвращает InPrefixLen > 0 && !TCString<ElementType>::Strncmp(**this, InPrefix, InPrefixLen)
```

<a id="sym-1189368"></a>

## UE_STRING_CLASS::EndsWith

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 652 · function

```
bool UE_STRING_CLASS::EndsWith(const ElementType * InSuffix,int32 InSuffixLen,ESearchCase::Type SearchCase) const
```

AST · строки 652–666

```
654 Если (SearchCase == ESearchCase::IgnoreCase)
656   Возвращает InSuffixLen > 0 && Len() >= InSuffixLen && !TCString<ElementType>::Stricmp(&(*this)[ Len() - InSuffixLen ], InSuffix)
660 Иначе
662   Возвращает InSuffixLen > 0 && Len() >= InSuffixLen && !TCString<ElementType>::Strcmp(&(*this)[ Len() - InSuffixLen ], InSuffix)
```

<a id="sym-1189369"></a>

## UE_STRING_CLASS::InsertAt

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 668 · function

```
void UE_STRING_CLASS::InsertAt(int32 Index,ElementType Character)
```

AST · строки 668–681

```
670 Если (Character != 0)
672   Если (Data.Num() == 0)
674     Обновляет *this операцией += с Character
676   Иначе
678     Вызывает Data.Insert(Character, Index)
```

<a id="sym-1189370"></a>

## UE_STRING_CLASS::InsertAt

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 683 · function

```
void UE_STRING_CLASS::InsertAt(int32 Index,const UE_STRING_CLASS & Characters)
```

AST · строки 683–696

```
685 Если (Characters.Len())
687   Если (Data.Num() == 0)
689     Обновляет *this операцией += с Characters
691   Иначе
693     Вызывает Data.Insert(Characters.Data.GetData(), Characters.Len(), Index)
```

<a id="sym-1189371"></a>

## UE_STRING_CLASS::RemoveAt

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 698 · function

```
void UE_STRING_CLASS::RemoveAt(int32 Index,EAllowShrinking AllowShrinking)
```

AST · строки 698–705

```
701 Если (FMath::Clamp(1, 0, Len()-Index) == 1)
703   Вызывает Data.RemoveAt(Index, AllowShrinking)
```

<a id="sym-1189372"></a>

## UE_STRING_CLASS::RemoveAt

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 707 · function

```
void UE_STRING_CLASS::RemoveAt(int32 Index,int32 Count,EAllowShrinking AllowShrinking)
```

AST · строки 707–710

```
709 Вызывает Data.RemoveAt(Index, FMath::Clamp(Count, 0, Len()-Index), AllowShrinking)
```

<a id="sym-1189373"></a>

## UE_STRING_CLASS::RemoveFromStart

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 712 · function

```
bool UE_STRING_CLASS::RemoveFromStart(const ElementType * InPrefix,int32 InPrefixLen,ESearchCase::Type SearchCase)
```

AST · строки 712–726

```
714 Если (InPrefixLen == 0)
716   Возвращает false
719 Если (StartsWith(InPrefix, InPrefixLen, SearchCase))
721   Вызывает RemoveAt(0, InPrefixLen)
722   Возвращает true
725 Возвращает false
```

<a id="sym-1189374"></a>

## UE_STRING_CLASS::RemoveFromEnd

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 728 · function

```
bool UE_STRING_CLASS::RemoveFromEnd(const ElementType * InSuffix,int32 InSuffixLen,ESearchCase::Type SearchCase)
```

AST · строки 728–742

```
730 Если (InSuffixLen == 0)
732   Возвращает false
735 Если (EndsWith(InSuffix, InSuffixLen, SearchCase))
737   Вызывает RemoveAt(Len() - InSuffixLen, InSuffixLen)
738   Возвращает true
741 Возвращает false
```

<a id="sym-1189375"></a>

## UE::String::Private::UE_JOIN

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 748 · function

```
UE_STRING_CLASS UE::String::Private::UE_JOIN(ConcatStrings_,UE_STRING_CLASS)
```

AST · строки 748–764

```
750 Вызывает Lhs.CheckInvariants()
751 Вызывает Rhs.CheckInvariants()
753 Если (Lhs.IsEmpty())
755   Возвращает Forward<RhsType>(Rhs)
758 Объявляет — int32 RhsLen = Rhs.Len();
760 Объявляет — UE_STRING_CLASS Result(Forward<LhsType>(Lhs), /* extra slack */ RhsLen);
761 Вызывает Result.AppendChars(Rhs.GetCharArray().GetData(), RhsLen)
763 Возвращает Result
```

<a id="sym-1189376"></a>

## UE::String::Private::UE_JOIN

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 767 · function

```
UE_STRING_CLASS UE::String::Private::UE_JOIN(ConcatRangeString_,UE_STRING_CLASS)
```

AST · строки 767–793

```
769 Операция — using ElementType = UE_STRING_CLASS::ElementType;
771 Вызывает checkSlow(LhsLen >= 0)
772 Вызывает Rhs.CheckInvariants()
773 Если (LhsLen == 0)
775   Возвращает Forward<RhsType>(Rhs)
778 Объявляет — int32 RhsLen = Rhs.Len();
783 Объявляет — UE_STRING_CLASS Result;
784 Вызывает Result.GetCharArray().Reserve(LhsLen + RhsLen + 1)
785 Вызывает Result.GetCharArray().AddUninitialized(LhsLen + RhsLen + 1)
787 Объявляет — ElementType* ResultData = Result.GetCharArray().GetData();
788 Вызывает CopyAssignItems(ResultData, Lhs, LhsLen)
789 Вызывает CopyAssignItems(ResultData + LhsLen, Rhs.GetCharArray().GetData(), RhsLen)
790 Записывает в *(ResultData + LhsLen + RhsLen) значение CHARTEXT(ElementType, '\0')
792 Возвращает Result
```

<a id="sym-1189377"></a>

## UE::String::Private::UE_JOIN

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 796 · function

```
UE_STRING_CLASS UE::String::Private::UE_JOIN(ConcatStringRange_,UE_STRING_CLASS)
```

AST · строки 796–809

```
798 Вызывает Lhs.CheckInvariants()
799 Вызывает checkSlow(RhsLen >= 0)
800 Если (RhsLen == 0)
802   Возвращает Forward<LhsType>(Lhs)
805 Объявляет — UE_STRING_CLASS Result(Forward<LhsType>(Lhs), /* extra slack */ RhsLen);
806 Вызывает Result.AppendChars(Rhs, RhsLen)
808 Возвращает Result
```

<a id="sym-1189378"></a>

## UE::String::Private::UE_JOIN

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 812 · function

```
UE_STRING_CLASS UE::String::Private::UE_JOIN(ConcatPtrString_,UE_STRING_CLASS)
```

AST · строки 812–821

```
814 Вызывает checkSlow(Lhs)
815 Если (!Lhs)
817   Возвращает Forward<RhsType>(Rhs)
820 Возвращает UE_JOIN(ConcatRangeString_, UE_STRING_CLASS)(Lhs, TCString<LhsCharType>::Strlen(Lhs), Forward<RhsType>(Rhs))
```

<a id="sym-1189379"></a>

## UE::String::Private::UE_JOIN

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 824 · function

```
UE_STRING_CLASS UE::String::Private::UE_JOIN(ConcatStringPtr_,UE_STRING_CLASS)
```

AST · строки 824–832

```
826 Вызывает checkSlow(Rhs)
827 Если (!Rhs)
829   Возвращает Forward<LhsType>(Lhs)
831 Возвращает UE_JOIN(ConcatStringRange_, UE_STRING_CLASS)(Forward<LhsType>(Lhs), Rhs, TCString<RhsCharType>::Strlen(Rhs))
```

<a id="sym-1189380"></a>

## UE_STRING_CLASS::ConcatFF

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 836 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatFF(const UE_STRING_CLASS & Lhs,const UE_STRING_CLASS & Rhs)
```

AST · строки 836–836

```
836 Возвращает UE::String::Private::UE_JOIN(ConcatStrings_, UE_STRING_CLASS)(Lhs, Rhs)
```

<a id="sym-1189381"></a>

## UE_STRING_CLASS::ConcatFF

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 837 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatFF(UE_STRING_CLASS && Lhs,const UE_STRING_CLASS & Rhs)
```

AST · строки 837–837

```
837 Возвращает UE::String::Private::UE_JOIN(ConcatStrings_, UE_STRING_CLASS)(MoveTemp(Lhs), Rhs)
```

<a id="sym-1189382"></a>

## UE_STRING_CLASS::ConcatFF

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 838 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatFF(const UE_STRING_CLASS & Lhs,UE_STRING_CLASS && Rhs)
```

AST · строки 838–838

```
838 Возвращает UE::String::Private::UE_JOIN(ConcatStrings_, UE_STRING_CLASS)(Lhs, MoveTemp(Rhs))
```

<a id="sym-1189383"></a>

## UE_STRING_CLASS::ConcatFF

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 839 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatFF(UE_STRING_CLASS && Lhs,UE_STRING_CLASS && Rhs)
```

AST · строки 839–839

```
839 Возвращает UE::String::Private::UE_JOIN(ConcatStrings_, UE_STRING_CLASS)(MoveTemp(Lhs), MoveTemp(Rhs))
```

<a id="sym-1189384"></a>

## UE_STRING_CLASS::ConcatFC

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 840 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatFC(const UE_STRING_CLASS & Lhs,const ElementType * Rhs)
```

AST · строки 840–840

```
840 Возвращает UE::String::Private::UE_JOIN(ConcatStringPtr_, UE_STRING_CLASS)(Lhs, Rhs)
```

<a id="sym-1189385"></a>

## UE_STRING_CLASS::ConcatFC

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 841 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatFC(UE_STRING_CLASS && Lhs,const ElementType * Rhs)
```

AST · строки 841–841

```
841 Возвращает UE::String::Private::UE_JOIN(ConcatStringPtr_, UE_STRING_CLASS)(MoveTemp(Lhs), Rhs)
```

<a id="sym-1189386"></a>

## UE_STRING_CLASS::ConcatCF

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 842 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatCF(const ElementType * Lhs,const UE_STRING_CLASS & Rhs)
```

AST · строки 842–842

```
842 Возвращает UE::String::Private::UE_JOIN(ConcatPtrString_, UE_STRING_CLASS)(Lhs, Rhs)
```

<a id="sym-1189387"></a>

## UE_STRING_CLASS::ConcatCF

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 843 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatCF(const ElementType * Lhs,UE_STRING_CLASS && Rhs)
```

AST · строки 843–843

```
843 Возвращает UE::String::Private::UE_JOIN(ConcatPtrString_, UE_STRING_CLASS)(Lhs, MoveTemp(Rhs))
```

<a id="sym-1189388"></a>

## UE_STRING_CLASS::ConcatFR

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 844 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatFR(const UE_STRING_CLASS & Lhs,const ElementType * Rhs,int32 RhsLen)
```

AST · строки 844–844

```
844 Возвращает UE::String::Private::UE_JOIN(ConcatStringRange_, UE_STRING_CLASS)(Lhs, Rhs, RhsLen)
```

<a id="sym-1189389"></a>

## UE_STRING_CLASS::ConcatFR

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 845 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatFR(UE_STRING_CLASS && Lhs,const ElementType * Rhs,int32 RhsLen)
```

AST · строки 845–845

```
845 Возвращает UE::String::Private::UE_JOIN(ConcatStringRange_, UE_STRING_CLASS)(MoveTemp(Lhs), Rhs, RhsLen)
```

<a id="sym-1189390"></a>

## UE_STRING_CLASS::ConcatRF

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 846 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatRF(const ElementType * Lhs,int32 LhsLen,const UE_STRING_CLASS & Rhs)
```

AST · строки 846–846

```
846 Возвращает UE::String::Private::UE_JOIN(ConcatRangeString_, UE_STRING_CLASS)(Lhs, LhsLen, Rhs)
```

<a id="sym-1189391"></a>

## UE_STRING_CLASS::ConcatRF

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 847 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ConcatRF(const ElementType * Lhs,int32 LhsLen,UE_STRING_CLASS && Rhs)
```

AST · строки 847–847

```
847 Возвращает UE::String::Private::UE_JOIN(ConcatRangeString_, UE_STRING_CLASS)(Lhs, LhsLen, MoveTemp(Rhs))
```

<a id="sym-1189392"></a>

## UE_STRING_CLASS::PathAppend

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 855 · function

```
void UE_STRING_CLASS::PathAppend(const ElementType * Str,int32 StrLength)
```

AST · строки 855–885

```
857 Объявляет — int32 DataNum = Data.Num();
858 Если (StrLength == 0)
860   Если (DataNum > 1 && Data[DataNum - 2] != CHARTEXT(ElementType, '/') && Data[DataNum - 2] != CHARTEXT(ElementType, '\\'))
862     Записывает в Data[DataNum - 1] значение CHARTEXT(ElementType, '/')
863     Вызывает Data.Add(CHARTEXT(ElementType, '\0'))
866 Иначе
868   Если (DataNum > 0)
870     Если (DataNum > 1 && Data[DataNum - 2] != CHARTEXT(ElementType, '/') && Data[DataNum - 2] != CHARTEXT(ElementType, '\\') && *Str != CHARTEXT(ElementType, '/'))
872       Записывает в Data[DataNum - 1] значение CHARTEXT(ElementType, '/')
874     Иначе
876       Вызывает Data.Pop(EAllowShrinking::No)
877       Операция — --DataNum
881   Вызывает Reserve(DataNum + StrLength)
882   Вызывает Data.Append(Str, StrLength)
883   Вызывает Data.Add(CHARTEXT(ElementType, '\0'))
```

<a id="sym-1189393"></a>

## UE_STRING_CLASS::RightChop

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 887 · function

```
UE_STRING_CLASS UE_STRING_CLASS::RightChop(int32 Count) const
```

AST · строки 887–892

```
889 Объявляет — const int32 Length = Len();
890 Объявляет — const int32 Skip = FMath::Clamp(Count, 0, Length);
891 Возвращает UE_STRING_CLASS::ConstructFromPtrSize(**this + Skip, Length - Skip)
```

<a id="sym-1189394"></a>

## UE_STRING_CLASS::Mid

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 894 · function

```
UE_STRING_CLASS UE_STRING_CLASS::Mid(int32 Start,int32 Count) const
```

AST · строки 894–906

```
896 Если (Count >= 0)
898   Объявляет — const int32 Length = Len();
899   Объявляет — const int32 RequestedStart = Start;
900   Записывает в Start значение FMath::Clamp(Start, 0, Length)
901   Объявляет — const int32 End = (int32)FMath::Clamp((int64)Count + RequestedStart, (int64)Start, (int64)Length);
902   Возвращает UE_STRING_CLASS::ConstructFromPtrSize(**this + Start, End-Start)
905 Возвращает UE_STRING_CLASS()
```

<a id="sym-1189395"></a>

## UE_STRING_CLASS::Mid

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 908 · function

```
UE_STRING_CLASS UE_STRING_CLASS::Mid(int32 Start,int32 Count)
```

AST · строки 908–912

```
910 Вызывает MidInline(Start, Count, EAllowShrinking::No)
911 Возвращает MoveTemp(*this)
```

<a id="sym-1189396"></a>

## UE_STRING_CLASS::ReplaceCharInlineCaseSensitive

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 914 · function

```
void UE_STRING_CLASS::ReplaceCharInlineCaseSensitive(const ElementType From,const ElementType To)
```

AST · строки 914–920

```
916 Перебор — for (ElementType& Character : Data)
918   Записывает в Character значение Character == From ? To : Character
```

<a id="sym-1189397"></a>

## UE_STRING_CLASS::ReplaceCharInlineIgnoreCase

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 922 · function

```
void UE_STRING_CLASS::ReplaceCharInlineIgnoreCase(const ElementType From,const ElementType To)
```

AST · строки 922–927

```
924 Объявляет — ElementType OtherCaseFrom = TChar<ElementType>::IsUpper(From) ? TChar<ElementType>::ToLower(From) : TChar<ElementType>::ToUpper(From);
925 Вызывает ReplaceCharInlineCaseSensitive(OtherCaseFrom, To)
926 Вызывает ReplaceCharInlineCaseSensitive(From, To)
```

<a id="sym-1189398"></a>

## UE_STRING_CLASS::TrimStartAndEndInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 929 · function

```
void UE_STRING_CLASS::TrimStartAndEndInline()
```

AST · строки 929–933

```
931 Вызывает TrimEndInline()
932 Вызывает TrimStartInline()
```

<a id="sym-1189399"></a>

## UE_STRING_CLASS::TrimStartAndEnd

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 935 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimStartAndEnd() const
```

AST · строки 935–940

```
937 Объявляет — UE_STRING_CLASS Result(*this);
938 Вызывает Result.TrimStartAndEndInline()
939 Возвращает Result
```

<a id="sym-1189400"></a>

## UE_STRING_CLASS::TrimStartAndEnd

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 942 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimStartAndEnd()
```

AST · строки 942–946

```
944 Вызывает TrimStartAndEndInline()
945 Возвращает MoveTemp(*this)
```

<a id="sym-1189401"></a>

## UE_STRING_CLASS::TrimStartInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 948 · function

```
void UE_STRING_CLASS::TrimStartInline()
```

AST · строки 948–956

```
950 Объявляет — int32 Pos = 0;
951 Цикл с условием — while(Pos < Len() && TChar<ElementType>::IsWhitespace((*this)[Pos]))
953   Операция — Pos++
955 Вызывает RemoveAt(0, Pos)
```

<a id="sym-1189402"></a>

## UE_STRING_CLASS::TrimStart

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 958 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimStart() const
```

AST · строки 958–963

```
960 Объявляет — UE_STRING_CLASS Result(*this);
961 Вызывает Result.TrimStartInline()
962 Возвращает Result
```

<a id="sym-1189403"></a>

## UE_STRING_CLASS::TrimStart

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 965 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimStart()
```

AST · строки 965–969

```
967 Вызывает TrimStartInline()
968 Возвращает MoveTemp(*this)
```

<a id="sym-1189404"></a>

## UE_STRING_CLASS::TrimEndInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 971 · function

```
void UE_STRING_CLASS::TrimEndInline()
```

AST · строки 971–979

```
973 Объявляет — int32 End = Len();
974 Цикл с условием — while(End > 0 && TChar<ElementType>::IsWhitespace((*this)[End - 1]))
976   Операция — End--
978 Вызывает RemoveAt(End, Len() - End)
```

<a id="sym-1189405"></a>

## UE_STRING_CLASS::TrimEnd

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 981 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimEnd() const
```

AST · строки 981–986

```
983 Объявляет — UE_STRING_CLASS Result(*this);
984 Вызывает Result.TrimEndInline()
985 Возвращает Result
```

<a id="sym-1189406"></a>

## UE_STRING_CLASS::TrimEnd

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 988 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimEnd()
```

AST · строки 988–992

```
990 Вызывает TrimEndInline()
991 Возвращает MoveTemp(*this)
```

<a id="sym-1189407"></a>

## UE_STRING_CLASS::TrimCharInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 994 · function

```
void UE_STRING_CLASS::TrimCharInline(const ElementType CharacterToTrim,bool * bCharRemoved)
```

AST · строки 994–1019

```
996 Объявляет — bool bQuotesWereRemoved=false;
997 Объявляет — int32 Start = 0, Count = Len();
998 Если (Count > 0)
1000   Если ((*this)[0] == CharacterToTrim)
1002     Операция — Start++
1003     Операция — Count--
1004     Записывает в bQuotesWereRemoved значение true
1007   Если (Len() > 1 && (*this)[Len() - 1] == CharacterToTrim)
1009     Операция — Count--
1010     Записывает в bQuotesWereRemoved значение true
1014 Если (bCharRemoved != nullptr)
1016   Записывает в *bCharRemoved значение bQuotesWereRemoved
1018 Вызывает MidInline(Start, Count, EAllowShrinking::No)
```

<a id="sym-1189408"></a>

## UE_STRING_CLASS::TrimQuotesInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1021 · function

```
void UE_STRING_CLASS::TrimQuotesInline(bool * bQuotesRemoved)
```

AST · строки 1021–1024

```
1023 Вызывает TrimCharInline(ElementType('"'), bQuotesRemoved)
```

<a id="sym-1189409"></a>

## UE_STRING_CLASS::TrimQuotes

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1026 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimQuotes(bool * bQuotesRemoved) const
```

AST · строки 1026–1031

```
1028 Объявляет — UE_STRING_CLASS Result(*this);
1029 Вызывает Result.TrimQuotesInline(bQuotesRemoved)
1030 Возвращает Result
```

<a id="sym-1189410"></a>

## UE_STRING_CLASS::TrimQuotes

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1033 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimQuotes(bool * bQuotesRemoved)
```

AST · строки 1033–1037

```
1035 Вызывает TrimQuotesInline(bQuotesRemoved)
1036 Возвращает MoveTemp(*this)
```

<a id="sym-1189411"></a>

## UE_STRING_CLASS::TrimChar

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1039 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimChar(const ElementType CharacterToTrim,bool * bCharRemoved) const
```

AST · строки 1039–1044

```
1041 Объявляет — UE_STRING_CLASS Result(*this);
1042 Вызывает Result.TrimCharInline(CharacterToTrim, bCharRemoved)
1043 Возвращает Result
```

<a id="sym-1189412"></a>

## UE_STRING_CLASS::TrimChar

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1046 · function

```
UE_STRING_CLASS UE_STRING_CLASS::TrimChar(const ElementType CharacterToTrim,bool * bCharRemoved)
```

AST · строки 1046–1050

```
1048 Вызывает TrimCharInline(CharacterToTrim, bCharRemoved)
1049 Возвращает MoveTemp(*this)
```

<a id="sym-1189413"></a>

## UE_STRING_CLASS::CullArray

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1052 · function

```
int32 UE_STRING_CLASS::CullArray(TArray<UE_STRING_CLASS> * InOutArray)
```

AST · строки 1052–1058

```
1054 Вызывает check(InOutArray)
1055 Объявляет — UE_STRING_CLASS Empty;
1056 Вызывает InOutArray->Remove(Empty)
1057 Возвращает InOutArray->Num()
```

<a id="sym-1189414"></a>

## UE_STRING_CLASS::Reverse

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1060 · function

```
UE_STRING_CLASS UE_STRING_CLASS::Reverse() const
```

AST · строки 1060–1065

```
1062 Объявляет — UE_STRING_CLASS New(*this);
1063 Вызывает New.ReverseString()
1064 Возвращает New
```

<a id="sym-1189415"></a>

## UE_STRING_CLASS::Reverse

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1067 · function

```
UE_STRING_CLASS UE_STRING_CLASS::Reverse()
```

AST · строки 1067–1071

```
1069 Вызывает ReverseString()
1070 Возвращает MoveTemp(*this)
```

<a id="sym-1189416"></a>

## UE_STRING_CLASS::ReverseString

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1073 · function

```
void UE_STRING_CLASS::ReverseString()
```

AST · строки 1073–1091

```
1075 Если (Len() > 0)
1077   Объявляет — ElementType* StartChar = &(*this)[0];
1078   Объявляет — ElementType* EndChar = &(*this)[Len()-1];
1079   Объявляет — ElementType TempChar;
1080   Тело цикла — do
1082     Записывает в TempChar значение *StartChar
1083     Записывает в *StartChar значение *EndChar
1084     Записывает в *EndChar значение TempChar
1086     Операция — StartChar++
1087     Операция — EndChar--
1080   Условие продолжения — (StartChar < EndChar)
```

<a id="sym-1189417"></a>

## UE_STRING_CLASS::FormatAsNumber

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1093 · function

```
UE_STRING_CLASS UE_STRING_CLASS::FormatAsNumber(int32 InNumber)
```

AST · строки 1093–1111

```
1095 Объявляет — UE_STRING_CLASS Number = UE_STRING_CLASS::FromInt(InNumber), Result;
1097 Объявляет — int32 Dec = 0;
1098 Цикл — for (int32 x = Number.Len()-1 ; x > -1 ; --x)
1100   Обновляет Result операцией += с Number.Mid(x,1)
1102   Операция — Dec++
1103   Если (Dec == 3 && x > 0)
1105     Обновляет Result операцией += с CHARTEXT(ElementType, ',')
1106     Записывает в Dec значение 0
1110 Возвращает Result.Reverse()
```

<a id="sym-1189418"></a>

## UE_STRING_CLASS::SerializeAsANSICharArray

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1120 · function

```
void UE_STRING_CLASS::SerializeAsANSICharArray(FArchive & Ar,int32 MinCharacters) const
```

AST · строки 1120–1137

```
1122 Объявляет — int32 Length = FMath::Max(Len(), MinCharacters);
1123 Операция — Ar << Length
1125 Цикл — for (int32 CharIndex=0; CharIndex<Len(); CharIndex++)
1127   Объявляет — ANSICHAR AnsiChar = CharCast<ANSICHAR>((*this)[CharIndex]);
1128   Операция — Ar << AnsiChar
1132 Цикл — for (int32 i = Len(); i < Length; i++)
1134   Объявляет — ANSICHAR NullChar = 0;
1135   Операция — Ar << NullChar
```

<a id="sym-1189419"></a>

## UE_STRING_CLASS::AppendInt

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1139 · function

```
void UE_STRING_CLASS::AppendInt(int32 Num)
```

AST · строки 1139–1163

```
1141 Объявляет — const ElementType* DigitToChar = CHARTEXT(ElementType, "9876543210123456789");
1142 Объявляет — constexpr int32 ZeroDigitIndex = 9;
1143 Объявляет — bool bIsNumberNegative = Num < 0;
1144 Объявляет — const int32 TempBufferSize = 16;
1145 Объявляет — ElementType TempNum[TempBufferSize];
1146 Объявляет — int32 TempAt = TempBufferSize;
1149 Тело цикла — do
1151   Записывает в TempNum[--TempAt] значение DigitToChar[ZeroDigitIndex + (Num % 10)]
1152   Обновляет Num операцией /= с 10
1149 Условие продолжения — (Num)
1155 Если (bIsNumberNegative)
1157   Записывает в TempNum[--TempAt] значение CHARTEXT(ElementType, '-')
1160 Объявляет — const ElementType* CharPtr = TempNum + TempAt;
1161 Объявляет — const int32 NumChars = TempBufferSize - TempAt;
1162 Вызывает Append(CharPtr, NumChars)
```

<a id="sym-1189420"></a>

## UE_STRING_CLASS::ToBool

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1166 · function

```
bool UE_STRING_CLASS::ToBool() const
```

AST · строки 1166–1169

```
1168 Возвращает TCString<ElementType>::ToBool(**this)
```

<a id="sym-1189421"></a>

## UE_STRING_CLASS::FromBlob

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1171 · function

```
UE_STRING_CLASS UE_STRING_CLASS::FromBlob(const uint8 * SrcBuffer,const uint32 SrcSize)
```

AST · строки 1171–1181

```
1173 Объявляет — UE_STRING_CLASS Result;
1174 Вызывает Result.Reserve(SrcSize * 3)
1176 Цикл — for (uint32 Count = 0; Count < SrcSize; Count++)
1178   Обновляет Result операцией += с UE_STRING_CLASS::Printf(CHARTEXT(FmtCharType, "%03d"),(uint8)SrcBuffer[Count])
1180 Возвращает Result
```

<a id="sym-1189422"></a>

## UE_STRING_CLASS::ToBlob

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1183 · function

```
bool UE_STRING_CLASS::ToBlob(const UE_STRING_CLASS & Source,uint8 * DestBuffer,const uint32 DestSize)
```

AST · строки 1183–1204

```
1187 Если (DestSize >= (uint32)(Source.Len() / 3) && (Source.Len() % 3) == 0)
1190   Объявляет — ElementType ConvBuffer[4];
1191   Записывает в ConvBuffer[3] значение CHARTEXT(ElementType, '\0')
1192   Объявляет — int32 WriteIndex = 0;
1194   Цикл — for (int32 Index = 0; Index < Source.Len(); Index += 3, WriteIndex++)
1196     Записывает в ConvBuffer[0] значение Source[Index]
1197     Записывает в ConvBuffer[1] значение Source[Index + 1]
1198     Записывает в ConvBuffer[2] значение Source[Index + 2]
1199     Записывает в DestBuffer[WriteIndex] значение (uint8)TCString<ElementType>::Atoi(ConvBuffer)
1201   Возвращает true
1203 Возвращает false
```

<a id="sym-1189423"></a>

## UE_STRING_CLASS::FromHexBlob

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1206 · function

```
UE_STRING_CLASS UE_STRING_CLASS::FromHexBlob(const uint8 * SrcBuffer,const uint32 SrcSize)
```

AST · строки 1206–1216

```
1208 Объявляет — UE_STRING_CLASS Result;
1209 Вызывает Result.Reserve(SrcSize * 2)
1211 Цикл — for (uint32 Count = 0; Count < SrcSize; Count++)
1213   Обновляет Result операцией += с UE_STRING_CLASS::Printf(CHARTEXT(FmtCharType, "%02X"), (uint8)SrcBuffer[Count])
1215 Возвращает Result
```

<a id="sym-1189424"></a>

## UE_STRING_CLASS::ToHexBlob

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1218 · function

```
bool UE_STRING_CLASS::ToHexBlob(const UE_STRING_CLASS & Source,uint8 * DestBuffer,const uint32 DestSize)
```

AST · строки 1218–1239

```
1222 Если (DestSize >= (uint32)(Source.Len() / 2) && (Source.Len() % 2) == 0)
1225   Объявляет — ElementType ConvBuffer[3];
1226   Записывает в ConvBuffer[2] значение CHARTEXT(ElementType, '\0')
1227   Объявляет — int32 WriteIndex = 0;
1229   Объявляет — ElementType* End = nullptr;
1230   Цикл — for (int32 Index = 0; Index < Source.Len(); Index += 2, WriteIndex++)
1232     Записывает в ConvBuffer[0] значение Source[Index]
1233     Записывает в ConvBuffer[1] значение Source[Index + 1]
1234     Записывает в DestBuffer[WriteIndex] значение (uint8)TCString<ElementType>::Strtoi(ConvBuffer, &End, 16)
1236   Возвращает true
1238 Возвращает false
```

<a id="sym-1189425"></a>

## UE_STRING_CLASS::SanitizeFloat

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1241 · function

```
UE_STRING_CLASS UE_STRING_CLASS::SanitizeFloat(double InFloat,const int32 InMinFractionalDigits)
```

AST · строки 1241–1296

```
1244 Вызывает UE::Core::Private::StripNegativeZero(InFloat)
1247 Объявляет — UE_STRING_CLASS TempString = UE_STRING_CLASS::Printf(CHARTEXT(FmtCharType, "%f"), InFloat);
1248 Если (!TempString.IsNumeric())
1251   Возвращает TempString
1255 Объявляет — int32 TrimIndex = INDEX_NONE;
1256 Объявляет — int32 DecimalSeparatorIndex = INDEX_NONE;
1257 Цикл — for (int32 CharIndex = TempString.Len() - 1; CharIndex >= 0; --CharIndex)
1259   Объявляет — const ElementType Char = TempString[CharIndex];
1260   Если (Char == CHARTEXT(ElementType, '.'))
1262     Записывает в DecimalSeparatorIndex значение CharIndex
1263     Записывает в TrimIndex значение FMath::Max(TrimIndex, DecimalSeparatorIndex)
1264     Выходит из ближайшего цикла или switch — break;
1266   Если (TrimIndex == INDEX_NONE && Char != CHARTEXT(ElementType, '0'))
1268     Записывает в TrimIndex значение CharIndex + 1
1271 Вызывает check(TrimIndex != INDEX_NONE && DecimalSeparatorIndex != INDEX_NONE)
1272 Вызывает TempString.RemoveAt(TrimIndex, TempString.Len() - TrimIndex, EAllowShrinking::No)
1275 Если (InMinFractionalDigits > 0)
1277   Если (TrimIndex == DecimalSeparatorIndex)
1280     Вызывает TempString.AppendChar(CHARTEXT(ElementType, '.'))
1283   Объявляет — const int32 NumFractionalDigits = (TempString.Len() - DecimalSeparatorIndex) - 1;
1284   Объявляет — const int32 FractionalDigitsToPad = InMinFractionalDigits - NumFractionalDigits;
1285   Если (FractionalDigitsToPad > 0)
1287     Вызывает TempString.Reserve(TempString.Len() + FractionalDigitsToPad)
1288     Цикл — for (int32 Cx = 0; Cx < FractionalDigitsToPad; ++Cx)
1290       Вызывает TempString.AppendChar(CHARTEXT(ElementType, '0'))
1295 Возвращает TempString
```

<a id="sym-1189426"></a>

## UE_STRING_CLASS::Chr

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1298 · function

```
UE_STRING_CLASS UE_STRING_CLASS::Chr(ElementType Ch)
```

AST · строки 1298–1302

```
1300 Объявляет — ElementType Temp[2]= { Ch, CHARTEXT(ElementType, '\0') };
1301 Возвращает UE_STRING_CLASS(Temp)
```

<a id="sym-1189427"></a>

## UE_STRING_CLASS::ChrN

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1305 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ChrN(int32 NumCharacters,ElementType Char)
```

AST · строки 1305–1317

```
1307 Вызывает check(NumCharacters >= 0)
1309 Объявляет — UE_STRING_CLASS Temp;
1310 Вызывает Temp.Data.AddUninitialized(NumCharacters+1)
1311 Цикл — for (int32 Cx = 0; Cx < NumCharacters; ++Cx)
1313   Записывает в Temp[Cx] значение Char
1315 Записывает в Temp.Data[NumCharacters] значение CHARTEXT(ElementType, '\0')
1316 Возвращает Temp
```

<a id="sym-1189428"></a>

## UE_STRING_CLASS::LeftPad

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1319 · function

```
UE_STRING_CLASS UE_STRING_CLASS::LeftPad(int32 ChCount) const
```

AST · строки 1319–1331

```
1321 Объявляет — int32 Pad = ChCount - Len();
1323 Если (Pad > 0)
1325   Возвращает ChrN(Pad, CHARTEXT(ElementType, ' ')) + *this
1327 Иначе
1329   Возвращает *this
```

<a id="sym-1189429"></a>

## UE_STRING_CLASS::RightPad

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1332 · function

```
UE_STRING_CLASS UE_STRING_CLASS::RightPad(int32 ChCount) const
```

AST · строки 1332–1344

```
1334 Объявляет — int32 Pad = ChCount - Len();
1336 Если (Pad > 0)
1338   Возвращает *this + ChrN(Pad, CHARTEXT(ElementType, ' '))
1340 Иначе
1342   Возвращает *this
```

<a id="sym-1189430"></a>

## UE_STRING_CLASS::IsNumeric

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1346 · function

```
bool UE_STRING_CLASS::IsNumeric() const
```

AST · строки 1346–1354

```
1348 Если (IsEmpty())
1350   Возвращает 0
1353 Возвращает TCString<ElementType>::IsNumeric(Data.GetData())
```

<a id="sym-1189431"></a>

## UE_STRING_CLASS::ParseIntoArray

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1356 · function

```
int32 UE_STRING_CLASS::ParseIntoArray(TArray<UE_STRING_CLASS> & OutArray,const ElementType * pchDelim,const bool bInCullEmpty) const
```

AST · строки 1356–1370

```
1358 Вызывает check(pchDelim)
1359 Вызывает OutArray.Reset()
1361 Если (pchDelim[0] != '\0')
1363   Объявляет — UE::String::EParseTokensOptions ParseOptions = UE::String::EParseTokensOptions::IgnoreCase | (bInCullEmpty ? UE::String::EParseTokensOptions::SkipEmpty : UE::String::EParseTokensOptions::None);
1365   Вызывает UE::String::ParseTokens(TStringView<ElementType>(*this), TStringView<ElementType>(pchDelim), [&OutArray](TStringView<ElementType> Token) { OutArray.Emplace(Token); }, ParseOptions)
1369 Возвращает OutArray.Num()
```

<a id="sym-1189432"></a>

## UE_STRING_CLASS::ParseIntoArray::__anona32129380102

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1366 · function

```
UE_STRING_CLASS::ParseIntoArray::__anona32129380102(TStringView<ElementType> Token)
```

Лямбда AST · строки 1366–1366

```
1366 Захват лямбды — [&OutArray]
1366 Вызывает OutArray.Emplace(Token)
```

<a id="sym-1189433"></a>

## UE_STRING_CLASS::MatchesWildcard

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1372 · function

```
bool UE_STRING_CLASS::MatchesWildcard(const ElementType * InWildcard,int32 InWildcardLen,ESearchCase::Type SearchCase) const
```

AST · строки 1372–1403

```
1374 Объявляет — const ElementType* Target = **this;
1375 Объявляет — int32 TargetLength = Len();
1377 Если (SearchCase == ESearchCase::CaseSensitive)
1379   Возвращает UE::Core::Private::MatchesWildcardRecursive( Target, TargetLength, InWildcard, InWildcardLen, [](UE_STRING_CHARTYPE Lhs, UE_STRING_CHARTYPE Rhs) { return Lhs == Rhs; } )
1390 Иначе
1392   Возвращает UE::Core::Private::MatchesWildcardRecursive( Target, TargetLength, InWildcard, InWildcardLen, [](UE_STRING_CHARTYPE Lhs, UE_STRING_CHARTYPE Rhs) { return TChar<UE_STRING_CHARTYPE>::ToLower(Lhs) == TChar<UE_STRING_CHARTYPE>::ToLower(Rhs); } )
```

<a id="sym-1189434"></a>

## UE_STRING_CLASS::MatchesWildcard::__anona32129380202

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1385 · function

```
UE_STRING_CLASS::MatchesWildcard::__anona32129380202(UE_STRING_CHARTYPE Lhs, UE_STRING_CHARTYPE Rhs)
```

Лямбда AST · строки 1385–1387

```
1384 Захват лямбды — []
1386 Возвращает Lhs == Rhs
```

<a id="sym-1189435"></a>

## UE_STRING_CLASS::MatchesWildcard::__anona32129380302

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1398 · function

```
UE_STRING_CLASS::MatchesWildcard::__anona32129380302(UE_STRING_CHARTYPE Lhs, UE_STRING_CHARTYPE Rhs)
```

Лямбда AST · строки 1398–1400

```
1397 Захват лямбды — []
1399 Возвращает TChar<UE_STRING_CHARTYPE>::ToLower(Lhs) == TChar<UE_STRING_CHARTYPE>::ToLower(Rhs)
```

<a id="sym-1189436"></a>

## UE_STRING_CLASS::ParseIntoArrayWS

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1407 · function

```
int32 UE_STRING_CLASS::ParseIntoArrayWS(TArray<UE_STRING_CLASS> & OutArray,const ElementType * pchExtraDelim,bool bInCullEmpty) const
```

AST · строки 1407–1429

```
1411 Объявляет — const ElementType* WhiteSpace[] = { CHARTEXT(ElementType, " "), CHARTEXT(ElementType, "\t"), CHARTEXT(ElementType, "\r"), CHARTEXT(ElementType, "\n"), CHARTEXT(ElementType, ""), };
1421 Объявляет — int32 NumWhiteSpaces = UE_ARRAY_COUNT(WhiteSpace) - 1;
1423 Если (pchExtraDelim && *pchExtraDelim)
1425   Записывает в WhiteSpace[NumWhiteSpaces++] значение pchExtraDelim
1428 Возвращает ParseIntoArray(OutArray, WhiteSpace, NumWhiteSpaces, bInCullEmpty)
```

<a id="sym-1189437"></a>

## UE_STRING_CLASS::ParseIntoArrayLines

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1431 · function

```
int32 UE_STRING_CLASS::ParseIntoArrayLines(TArray<UE_STRING_CLASS> & OutArray,bool bInCullEmpty) const
```

AST · строки 1431–1444

```
1434 Объявляет — static const ElementType* LineEndings[] = { CHARTEXT(ElementType, "\r\n"), CHARTEXT(ElementType, "\r"), CHARTEXT(ElementType, "\n"), };
1442 Объявляет — int32 NumLineEndings = UE_ARRAY_COUNT(LineEndings);
1443 Возвращает ParseIntoArray(OutArray, LineEndings, NumLineEndings, bInCullEmpty)
```

<a id="sym-1189438"></a>

## UE_STRING_CLASS::ParseIntoArray

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1446 · function

```
int32 UE_STRING_CLASS::ParseIntoArray(TArray<UE_STRING_CLASS> & OutArray,const ElementType * const * DelimArray,int32 NumDelims,bool bInCullEmpty) const
```

AST · строки 1446–1504

```
1449 Вызывает check(DelimArray)
1450 Вызывает OutArray.Reset()
1451 Объявляет — const ElementType* Start = Data.GetData();
1452 Объявляет — const int32 Length = Len();
1453 Объявляет — int32 SubstringBeginIndex = 0;
1456 Цикл — for(int32 i = 0; i < Length;)
1458   Объявляет — int32 SubstringEndIndex = INDEX_NONE;
1459   Объявляет — int32 DelimiterLength = 0;
1462   Цикл — for(int32 DelimIndex = 0; DelimIndex < NumDelims; ++DelimIndex)
1464     Записывает в DelimiterLength значение TCString<ElementType>::Strlen(DelimArray[DelimIndex])
1467     Если (TCString<ElementType>::Strncmp(Start + i, DelimArray[DelimIndex], DelimiterLength) == 0)
1470       Записывает в SubstringEndIndex значение i
1471       Выходит из ближайшего цикла или switch — break;
1475   Если (SubstringEndIndex != INDEX_NONE)
1477     Объявляет — const int32 SubstringLength = SubstringEndIndex - SubstringBeginIndex;
1479     Если (!bInCullEmpty || SubstringLength != 0)
1482       Вызывает OutArray.Add(UE_STRING_CLASS::ConstructFromPtrSize(Start + SubstringBeginIndex, SubstringEndIndex - SubstringBeginIndex))
1485     Записывает в SubstringBeginIndex значение SubstringEndIndex + DelimiterLength
1486     Записывает в i значение SubstringBeginIndex
1488   Иначе
1490     Операция — ++i
1495 Объявляет — const int32 SubstringLength = Length - SubstringBeginIndex;
1497 Если (!bInCullEmpty || SubstringLength != 0)
1500   Вызывает OutArray.Emplace(TStringView<ElementType>(Start + SubstringBeginIndex, SubstringLength))
1503 Возвращает OutArray.Num()
```

<a id="sym-1189439"></a>

## UE_STRING_CLASS::Replace

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1506 · function

```
UE_STRING_CLASS UE_STRING_CLASS::Replace(const ElementType * From,const ElementType * To,ESearchCase::Type SearchCase) const
```

AST · строки 1506–1546

```
1509 Вызывает check(To)
1511 Если (IsEmpty() || !From || !*From)
1513   Возвращает *this
1517 Объявляет — const ElementType* Travel = Data.GetData();
1520 Объявляет — int32 FromLength = TCString<ElementType>::Strlen(From);
1521 Объявляет — int32 ToLength = TCString<ElementType>::Strlen(To);
1523 Объявляет — UE_STRING_CLASS Result;
1524 Цикл с условием — while (true)
1527   Объявляет — const ElementType* FromLocation = SearchCase == ESearchCase::IgnoreCase ? TCString<ElementType>::Stristr(Travel, From) : TCString<ElementType>::Strstr(Travel, From);
1528   Если (!FromLocation)
1530     Выходит из ближайшего цикла или switch — break;
1534   Вызывает Result.AppendChars(Travel, UE_PTRDIFF_TO_INT32(FromLocation - Travel))
1537   Вызывает Result.AppendChars(To, ToLength)
1539   Записывает в Travel значение FromLocation + FromLength
1543 Обновляет Result операцией += с Travel
1545 Возвращает Result
```

<a id="sym-1189440"></a>

## UE_STRING_CLASS::Replace

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1548 · function

```
UE_STRING_CLASS UE_STRING_CLASS::Replace(const ElementType * From,const ElementType * To,ESearchCase::Type SearchCase)
```

AST · строки 1548–1552

```
1550 Вызывает ReplaceInline(From, To, SearchCase)
1551 Возвращает MoveTemp(*this)
```

<a id="sym-1189441"></a>

## UE_STRING_CLASS::ReplaceInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1554 · function

```
int32 UE_STRING_CLASS::ReplaceInline(const ElementType * From,const ElementType * To,ESearchCase::Type SearchCase)
```

AST · строки 1554–1622

```
1556 Объявляет — int32 ReplacementCount = 0;
1558 Если (Len() > 0 && From != nullptr && *From != 0 && To != nullptr && (SearchCase == ESearchCase::IgnoreCase || TCString<ElementType>::Strcmp(From, To) != 0))
1562   Объявляет — const int32 NumCharsToReplace = TCString<ElementType>::Strlen(From);
1563   Объявляет — const int32 NumCharsToInsert = TCString<ElementType>::Strlen(To);
1565   Если (NumCharsToInsert == NumCharsToReplace)
1567     Объявляет — ElementType* Pos = SearchCase == ESearchCase::IgnoreCase ? TCString<ElementType>::Stristr(&(*this)[0], From) : TCString<ElementType>::Strstr(&(*this)[0], From);
1568     Цикл с условием — while (Pos != nullptr)
1570       Операция — ReplacementCount++
1573       Цикл — for (int32 i = 0; i < NumCharsToInsert; i++)
1575         Записывает в Pos[i] значение To[i]
1578       Если (Pos + NumCharsToReplace - **this < Len())
1580         Записывает в Pos значение SearchCase == ESearchCase::IgnoreCase ? TCString<ElementType>::Stristr(Pos + NumCharsToReplace, From) : TCString<ElementType>::Strstr(Pos + NumCharsToReplace, From)
1582       Иначе
1584         Выходит из ближайшего цикла или switch — break;
1588   Иначе
1588     Если (Contains(From, SearchCase))
1590       Объявляет — UE_STRING_CLASS Copy(MoveTemp(*this));
1593       Объявляет — ElementType* WritePosition = (ElementType*)Copy.Data.GetData();
1595       Объявляет — ElementType* SearchPosition = SearchCase == ESearchCase::IgnoreCase ? TCString<ElementType>::Stristr(WritePosition, From) : TCString<ElementType>::Strstr(WritePosition, From);
1596       Цикл с условием — while (SearchPosition != nullptr)
1598         Операция — ReplacementCount++
1601         Записывает в *SearchPosition значение CHARTEXT(ElementType, '\0')
1604         Обновляет (*this) операцией += с WritePosition
1607         Обновляет (*this) операцией += с To
1610         Записывает в *SearchPosition значение *From
1612         Записывает в WritePosition значение SearchPosition + NumCharsToReplace
1613         Записывает в SearchPosition значение SearchCase == ESearchCase::IgnoreCase ? TCString<ElementType>::Stristr(WritePosition, From) : TCString<ElementType>::Strstr(WritePosition, From)
1617       Обновляет (*this) операцией += с WritePosition
1621 Возвращает ReplacementCount
```

<a id="sym-1189442"></a>

## UE_STRING_CLASS::ReplaceQuotesWithEscapedQuotes

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1628 · function

```
UE_STRING_CLASS UE_STRING_CLASS::ReplaceQuotesWithEscapedQuotes()
```

AST · строки 1628–1657

```
1630 Если (Contains(CHARTEXT(ElementType, "\""), ESearchCase::CaseSensitive))
1632   Объявляет — UE_STRING_CLASS Copy(MoveTemp(*this));
1634   Объявляет — const ElementType* pChar = *Copy;
1636   Объявляет — bool bEscaped = false;
1637   Цикл с условием — while (*pChar != 0)
1639     Если (bEscaped)
1641       Записывает в bEscaped значение false
1643     Иначе
1643       Если (*pChar == ElementType('\\'))
1645         Записывает в bEscaped значение true
1647       Иначе
1647         Если (*pChar == ElementType('"'))
1649           Обновляет *this операцией += с ElementType('\\')
1652     Обновляет *this операцией += с *pChar++
1656 Возвращает MoveTemp(*this)
```

<a id="sym-1189443"></a>

## UE_JOIN

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1659 · prototype

```
const UE_STRING_CHARTYPE * UE_JOIN(CharToEscapeSeqMap_,UE_STRING_CLASS)
```

[Одноимённые определения макроса](macros.md#macro-1945)

<a id="sym-1189444"></a>

## UE_STRING_CLASS::ReplaceCharWithEscapedCharInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1670 · function

```
void UE_STRING_CLASS::ReplaceCharWithEscapedCharInline(const TArray<ElementType> * Chars)
```

AST · строки 1670–1685

```
1672 Если (Len() > 0 && (Chars == nullptr || Chars->Num() > 0))
1674   Объявляет — const auto& CharToEscapeSeqMap = UE_JOIN(CharToEscapeSeqMap_, UE_STRING_CLASS);
1676   Цикл — for (uint32 ChIdx = 0; ChIdx < UE_ARRAY_COUNT(CharToEscapeSeqMap); ChIdx++)
1678     Если (Chars == nullptr || Chars->Contains(*(CharToEscapeSeqMap[ChIdx][0])))
1681       Вызывает ReplaceInline(CharToEscapeSeqMap[ChIdx][0], CharToEscapeSeqMap[ChIdx][1])
```

<a id="sym-1189445"></a>

## UE_STRING_CLASS::ReplaceEscapedCharWithCharInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1687 · function

```
void UE_STRING_CLASS::ReplaceEscapedCharWithCharInline(const TArray<ElementType> * Chars)
```

AST · строки 1687–1705

```
1689 Если (Len() > 0 && (Chars == nullptr || Chars->Num() > 0))
1691   Объявляет — const auto& CharToEscapeSeqMap = UE_JOIN(CharToEscapeSeqMap_, UE_STRING_CLASS);
1694   Цикл — for (int32 ChIdx = UE_ARRAY_COUNT(CharToEscapeSeqMap); ChIdx > 0; )
1696     Операция — --ChIdx
1698     Если (Chars == nullptr || Chars->Contains(*(CharToEscapeSeqMap[ChIdx][0])))
1701       Вызывает ReplaceInline(CharToEscapeSeqMap[ChIdx][1], CharToEscapeSeqMap[ChIdx][0])
```

<a id="sym-1189446"></a>

## UE_STRING_CLASS::ConvertTabsToSpacesInline

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1711 · function

```
void UE_STRING_CLASS::ConvertTabsToSpacesInline(const int32 InSpacesPerTab)
```

AST · строки 1711–1737

```
1714 Вызывает check(InSpacesPerTab > 0)
1716 Объявляет — int32 TabIndex = 0;
1717 Цикл с условием — while ((TabIndex = Find(CHARTEXT(ElementType, "\t"), ESearchCase::CaseSensitive)) != INDEX_NONE)
1719   Объявляет — UE_STRING_CLASS RightSide = Mid(TabIndex+1);
1720   Вызывает LeftInline(TabIndex, EAllowShrinking::No)
1723   Объявляет — int32 LineBegin = Find(CHARTEXT(ElementType, "\n"), ESearchCase::CaseSensitive, ESearchDir::FromEnd, TabIndex);
1724   Если (LineBegin == INDEX_NONE)
1726     Записывает в LineBegin значение 0
1728   Объявляет — const int32 CharactersOnLine = (Len()-LineBegin);
1730   Объявляет — int32 NumSpacesForTab = InSpacesPerTab - (CharactersOnLine % InSpacesPerTab);
1731   Цикл — for (int32 i = 0; i < NumSpacesForTab; ++i)
1733     Вызывает AppendChar(CHARTEXT(ElementType, ' '))
1735   Вызывает Append(RightSide)
```

<a id="sym-1189447"></a>

## UE_STRING_CLASS::PrintfImpl

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1742 · function

```
UE_STRING_CLASS UE_STRING_CLASS::PrintfImpl(const ElementType * Fmt,...)
```

AST · строки 1742–1774

```
1744 Объявляет — int32 BufferSize = STARTING_BUFFER_SIZE;
1745 Объявляет — ElementType StartingBuffer[STARTING_BUFFER_SIZE];
1746 Объявляет — ElementType* Buffer = StartingBuffer;
1747 Объявляет — int32 Result = -1;
1750 Вызывает GET_TYPED_VARARGS_RESULT(ElementType, Buffer, BufferSize, BufferSize-1, Fmt, Fmt, Result)
1753 Если (Result == -1)
1755   Записывает в Buffer значение nullptr
1756   Цикл с условием — while(Result == -1)
1758     Обновляет BufferSize операцией *= с 2
1759     Записывает в Buffer значение (ElementType*) FMemory::Realloc(Buffer, BufferSize * sizeof(ElementType))
1760     Вызывает GET_TYPED_VARARGS_RESULT(ElementType, Buffer, BufferSize, BufferSize-1, Fmt, Fmt, Result)
1761   Операция — ;
1764 Записывает в Buffer[Result] значение CHARTEXT(ElementType, '\0')
1766 Объявляет — UE_STRING_CLASS ResultString(Buffer);
1768 Если (BufferSize != STARTING_BUFFER_SIZE)
1770   Вызывает FMemory::Free(Buffer)
1773 Возвращает ResultString
```

<a id="sym-1189448"></a>

## UE_STRING_CLASS::AppendfImpl

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1776 · function

```
void UE_STRING_CLASS::AppendfImpl(UE_STRING_CLASS & AppendToMe,const ElementType * Fmt,...)
```

AST · строки 1776–1806

```
1778 Объявляет — int32 BufferSize = STARTING_BUFFER_SIZE;
1779 Объявляет — ElementType StartingBuffer[STARTING_BUFFER_SIZE];
1780 Объявляет — ElementType* Buffer = StartingBuffer;
1781 Объявляет — int32 Result = -1;
1784 Вызывает GET_TYPED_VARARGS_RESULT(ElementType, Buffer, BufferSize, BufferSize - 1, Fmt, Fmt, Result)
1787 Если (Result == -1)
1789   Записывает в Buffer значение nullptr
1790   Цикл с условием — while (Result == -1)
1792     Обновляет BufferSize операцией *= с 2
1793     Записывает в Buffer значение (ElementType*)FMemory::Realloc(Buffer, BufferSize * sizeof(ElementType))
1794     Вызывает GET_TYPED_VARARGS_RESULT(ElementType, Buffer, BufferSize, BufferSize - 1, Fmt, Fmt, Result)
1795   Операция — ;
1798 Записывает в Buffer[Result] значение CHARTEXT(ElementType, '\0')
1800 Обновляет AppendToMe операцией += с Buffer
1802 Если (BufferSize != STARTING_BUFFER_SIZE)
1804   Вызывает FMemory::Free(Buffer)
```

<a id="sym-1189449"></a>

## operator <<

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1810 · function

```
FArchive & operator <<(FArchive & Ar,UE_STRING_CLASS & Str)
```

Границы Ctags с фрагментами · строки 1810–1981

```
1812 Операция — using ElementType = UE_STRING_CLASS::ElementType;
1814 Ветка препроцессора — #if UE_STRING_CHARTYPE_IS_TCHAR
1816   Операция — static_assert(sizeof(UTF16CHAR) == sizeof(UCS2CHAR), "UTF16CHAR and UCS2CHAR are assumed to be the same size!");
1819 Если (Ar.IsLoading())
1821   Объявляет — int32 SaveNum = 0;
1822   Операция — Ar << SaveNum
1825   Ветка препроцессора — #if UE_STRING_CHARTYPE_IS_TCHAR
1826     Объявляет — bool bLoadUnicodeChar = SaveNum < 0;
1827     Если (bLoadUnicodeChar)
1830       Если (SaveNum == MIN_int32)
1832         Вызывает Ar.SetCriticalError()
1833         Вызывает UE_LOGF(LogCore, Error, "Archive is corrupted")
1834         Возвращает Ar
1837       Записывает в SaveNum значение -SaveNum
1839     Ветка препроцессора — #else
1840       Если (SaveNum < 0)
1842         Вызывает Ar.SetCriticalError()
1843         Вызывает UE_LOGF(LogCore, Error, "Archive is corrupted")
1844         Возвращает Ar
1848   Объявляет — int64 MaxSerializeSize = Ar.GetMaxSerializeSize();
1850   Если ((MaxSerializeSize > 0) && (SaveNum > MaxSerializeSize))
1852     Вызывает Ar.SetCriticalError()
1853     Вызывает UE_LOG(LogCore, Error, TEXT("String is too large (Size: %i, Max: %" INT64_FMT ")"), SaveNum, MaxSerializeSize)
1854     Возвращает Ar
1857   Ветка препроцессора — #if UE_STRING_CHARTYPE_IS_TCHAR
1859     Вызывает Str.Data.Empty(SaveNum)
1860     Вызывает Str.Data.AddUninitialized(SaveNum)
1862     Если (SaveNum)
1864       Если (bLoadUnicodeChar)
1867         Объявляет — auto Passthru = StringMemoryPassthru<UCS2CHAR>(Str.Data.GetData(), SaveNum, SaveNum);
1868         Вызывает Ar.Serialize(Passthru.Get(), SaveNum * sizeof(UCS2CHAR))
1869         Если (Ar.IsByteSwapping())
1871           Цикл — for (int32 CharIndex = 0; CharIndex < SaveNum; ++CharIndex)
1873             Записывает в Passthru.Get()[CharIndex] значение ByteSwap(Passthru.Get()[CharIndex])
1877         Записывает в Passthru.Get()[SaveNum - 1] значение '\0'
1878         Вызывает Passthru.Apply()
1883         Объявляет — int Index = 0;
1884         Если (Str.FindChar(0xffff, Index))
1886           Записывает в Str[Index] значение CHARTEXT(ElementType, '\0')
1887           Вызывает Str.TrimToNullTerminator()
1890       Иначе
1892         Объявляет — auto Passthru = StringMemoryPassthru<ANSICHAR>(Str.Data.GetData(), SaveNum, SaveNum);
1893         Вызывает Ar.Serialize(Passthru.Get(), SaveNum * sizeof(ANSICHAR))
1895         Записывает в Passthru.Get()[SaveNum - 1] значение '\0'
1896         Вызывает Passthru.Apply()
1900       Если (SaveNum == 1)
1902         Вызывает Str.Data.Empty()
1905     Ветка препроцессора — #else
1906       Если (SaveNum)
1908         Вызывает Str.Data.Empty(SaveNum + 1)
1909         Вызывает Str.Data.AddUninitialized(SaveNum + 1)
1911         Объявляет — auto Passthru = StringMemoryPassthru<ElementType>(Str.Data.GetData(), SaveNum, SaveNum);
1912         Вызывает Ar.Serialize(Passthru.Get(), SaveNum * sizeof(ElementType))
1914         Записывает в Passthru.Get()[SaveNum] значение UTF8TEXT('\0')
1915         Вызывает Passthru.Apply()
1919       Иначе
1921         Вызывает Str.Empty()
1925 Иначе
1927   Вызывает Str.Data.CountBytes(Ar)
1929   Ветка препроцессора — #if UE_STRING_CHARTYPE_IS_TCHAR
1930     Объявляет — const bool bSaveUnicodeChar = Ar.IsForcingUnicode() || !TCString<ElementType>::IsPureAnsi(*Str);
1931     Если (bSaveUnicodeChar)
1934       Объявляет — FTCHARToUTF16 UTF16String(*Str, Str.Len() + 1);
1935       Объявляет — int32 Num = UTF16String.Length() + 1;
1937       Объявляет — int32 SaveNum = -Num;
1938       Операция — Ar << SaveNum
1940       Если (Num)
1942         Если (!Ar.IsByteSwapping())
1944           Вызывает Ar.Serialize((void*)UTF16String.Get(), sizeof(UTF16CHAR) * Num)
1946         Иначе
1948           Объявляет — TArray<UTF16CHAR> Swapped(UTF16String.Get(), Num);
1949           Цикл — for (int32 CharIndex = 0; CharIndex < Num; ++CharIndex)
1951             Записывает в Swapped[CharIndex] значение ByteSwap(Swapped[CharIndex])
1953           Вызывает Ar.Serialize((void*)Swapped.GetData(), sizeof(UTF16CHAR) * Num)
1957     Иначе
1959       Объявляет — int32 Num = Str.Data.Num();
1960       Операция — Ar << Num
1962       Если (Num)
1964         Вызывает Ar.Serialize((void*)StrCast<ANSICHAR>(Str.Data.GetData(), Num).Get(), sizeof(ANSICHAR) * Num)
1967     Ветка препроцессора — #else
1969       Объявляет — int32 SaveNum = Str.Len();
1970       Операция — Ar << SaveNum
1972       Если (SaveNum)
1974         Объявляет — auto CompactString = StrCast<UTF8CHAR>(Str.Data.GetData(), SaveNum);
1975         Вызывает Ar.Serialize((void*)CompactString.Get(), sizeof(UTF8CHAR) * CompactString.Length())
1980 Возвращает Ar
```

<a id="sym-1189450"></a>

## HexToBytes

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1983 · function

```
int32 HexToBytes(const UE_STRING_CLASS & HexString,uint8 * OutBytes)
```

Возвращает результат UE::String::HexToBytes с аргументами HexString, OutBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1983–1986

```
1985 Возвращает UE::String::HexToBytes(HexString, OutBytes)
```

<a id="sym-1189451"></a>

## FindMatchingClosingParenthesis

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 1988 · function

```
int32 FindMatchingClosingParenthesis(const UE_STRING_CLASS & TargetString,const int32 StartSearch)
```

AST · строки 1988–2031

```
1990 Операция — using ElementType = UE_STRING_CLASS::ElementType;
1992 Вызывает check(StartSearch >= 0 && StartSearch <= TargetString.Len())
1994 Объявляет — const ElementType* const StartPosition = (*TargetString) + StartSearch;
1995 Объявляет — const ElementType* CurrPosition = StartPosition;
1996 Объявляет — int32 ParenthesisCount = 0;
1999 Цикл с условием — while (*CurrPosition != 0 && *CurrPosition != CHARTEXT(ElementType, '('))
2001   Операция — ++CurrPosition
2005 Если (*CurrPosition == CHARTEXT(ElementType, '('))
2007   Операция — ++ParenthesisCount
2008   Операция — ++CurrPosition
2010   Цикл с условием — while (*CurrPosition != 0 && ParenthesisCount > 0)
2012     Если (*CurrPosition == CHARTEXT(ElementType, '('))
2014       Операция — ++ParenthesisCount
2016     Иначе
2016       Если (*CurrPosition == CHARTEXT(ElementType, ')'))
2018         Операция — --ParenthesisCount
2020     Операция — ++CurrPosition
2024   Если (ParenthesisCount == 0 && *(CurrPosition - 1) == CHARTEXT(ElementType, ')'))
2026     Возвращает StartSearch + UE_PTRDIFF_TO_INT32((CurrPosition - 1) - StartPosition)
2030 Возвращает INDEX_NONE
```

<a id="sym-1189452"></a>

## SlugStringForValidName

Source/Runtime/Core/Private/Containers/String.cpp.inl, строка 2033 · function

```
UE_STRING_CLASS SlugStringForValidName(const UE_STRING_CLASS & DisplayString,const UE_STRING_CLASS::ElementType * ReplaceWith)
```

AST · строки 2033–2050

```
2035 Операция — using ElementType = UE_STRING_CLASS::ElementType;
2037 Объявляет — UE_STRING_CLASS GeneratedName = DisplayString;
2042 Цикл — for (int32 BadCharacterIndex = 0; BadCharacterIndex < UE_ARRAY_COUNT(INVALID_OBJECTNAME_CHARACTERS) - 1; ++BadCharacterIndex)
2044   Объявляет — const ElementType TestChar[2] = { (ElementType)INVALID_OBJECTNAME_CHARACTERS[BadCharacterIndex], CHARTEXT(ElementType, '\0') };
2045   Объявляет — const int32 NumReplacedChars = GeneratedName.ReplaceInline(TestChar, ReplaceWith);
2049 Возвращает GeneratedName
```

<a id="sym-1189453"></a>

## FStringSanitizeFloatTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringSanitizeFloatTest,"System.Core.String.SanitizeFloat",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringSanitizeFloatTest::RunTest(const FString & Parameters)
```

AST · строки 16–52

```
18 Объявляет — auto DoTest = [this](const double InVal, const int32 InMinFractionalDigits, const FString& InExpected) { const FString Result = FString::SanitizeFloat(InVal, InMinFractionalDigits); if (!Result.Equals(InExpected, ESearchCase::CaseSensitive)) { AddError(FString::Printf(TEXT("%f (%d digits) failure: result '%s' (expected '%s')"), InVal, InMinFractionalDigits, *Result, *InExpected)); } };
27 Вызывает DoTest(+0.0, 0, TEXT("0"))
28 Вызывает DoTest(-0.0, 0, TEXT("0"))
30 Вызывает DoTest(+100.0000, 0, TEXT("100"))
31 Вызывает DoTest(+100.1000, 0, TEXT("100.1"))
32 Вызывает DoTest(+100.1010, 0, TEXT("100.101"))
33 Вызывает DoTest(-100.0000, 0, TEXT("-100"))
34 Вызывает DoTest(-100.1000, 0, TEXT("-100.1"))
35 Вызывает DoTest(-100.1010, 0, TEXT("-100.101"))
37 Вызывает DoTest(+100.0000, 1, TEXT("100.0"))
38 Вызывает DoTest(+100.1000, 1, TEXT("100.1"))
39 Вызывает DoTest(+100.1010, 1, TEXT("100.101"))
40 Вызывает DoTest(-100.0000, 1, TEXT("-100.0"))
41 Вызывает DoTest(-100.1000, 1, TEXT("-100.1"))
42 Вызывает DoTest(-100.1010, 1, TEXT("-100.101"))
44 Вызывает DoTest(+100.0000, 4, TEXT("100.0000"))
45 Вызывает DoTest(+100.1000, 4, TEXT("100.1000"))
46 Вызывает DoTest(+100.1010, 4, TEXT("100.1010"))
47 Вызывает DoTest(-100.0000, 4, TEXT("-100.0000"))
48 Вызывает DoTest(-100.1000, 4, TEXT("-100.1000"))
49 Вызывает DoTest(-100.1010, 4, TEXT("-100.1010"))
51 Возвращает true
```

<a id="sym-1189454"></a>

## FStringSanitizeFloatTest::RunTest::__anon5622fec70102

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 19 · function

```
FStringSanitizeFloatTest::RunTest::__anon5622fec70102(const double InVal, const int32 InMinFractionalDigits, const FString& InExpected)
```

Лямбда AST · строки 19–25

```
18 Захват лямбды — [this]
20 Объявляет — const FString Result = FString::SanitizeFloat(InVal, InMinFractionalDigits);
21 Если (!Result.Equals(InExpected, ESearchCase::CaseSensitive))
23   Вызывает AddError(FString::Printf(TEXT("%f (%d digits) failure: result '%s' (expected '%s')"), InVal, InMinFractionalDigits, *Result, *InExpected))
```

<a id="sym-1189455"></a>

## FStringAppendIntTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 55 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringAppendIntTest,"System.Core.String.AppendInt",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringAppendIntTest::RunTest(const FString & Parameters)
```

AST · строки 55–92

```
57 Объявляет — auto DoTest = [this](const TCHAR* Call, const FString& Result, const TCHAR* InExpected) { if (!Result.Equals(InExpected, ESearchCase::CaseSensitive)) { AddError(FString::Printf(TEXT("'%s' failure: result '%s' (expected '%s')"), Call, *Result, InExpected)); } };
66 Объявляет — FString Zero;
67 Вызывает Zero.AppendInt(0)
68 Вызывает DoTest(TEXT("AppendInt(0)"), Zero, TEXT("0"))
72 Объявляет — FString IntMin;
73 Вызывает IntMin.AppendInt(MIN_int32)
74 Вызывает DoTest(TEXT("AppendInt(MIN_int32)"), IntMin, TEXT("-2147483648"))
78 Объявляет — FString IntMin;
79 Вызывает IntMin.AppendInt(MAX_int32)
80 Вызывает DoTest(TEXT("AppendInt(MAX_int32)"), IntMin, TEXT("2147483647"))
84 Объявляет — FString AppendMultipleInts;
85 Вызывает AppendMultipleInts.AppendInt(1)
86 Вызывает AppendMultipleInts.AppendInt(-2)
87 Вызывает AppendMultipleInts.AppendInt(3)
88 Вызывает DoTest(TEXT("AppendInt(1);AppendInt(-2);AppendInt(3)"), AppendMultipleInts, TEXT("1-23"))
91 Возвращает true
```

<a id="sym-1189456"></a>

## FStringAppendIntTest::RunTest::__anon5622fec70202

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 58 · function

```
FStringAppendIntTest::RunTest::__anon5622fec70202(const TCHAR* Call, const FString& Result, const TCHAR* InExpected)
```

Лямбда AST · строки 58–63

```
57 Захват лямбды — [this]
59 Если (!Result.Equals(InExpected, ESearchCase::CaseSensitive))
61   Вызывает AddError(FString::Printf(TEXT("'%s' failure: result '%s' (expected '%s')"), Call, *Result, InExpected))
```

<a id="sym-1189457"></a>

## FStringUnicodeTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 95 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringUnicodeTest,"System.Core.String.Unicode",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringUnicodeTest::RunTest(const FString & Parameters)
```

AST · строки 95–138

```
97 Объявляет — auto DoTest = [this](const TCHAR* Call, const FString& Result, const TCHAR* InExpected) { if (!Result.Equals(InExpected, ESearchCase::CaseSensitive)) { AddError(FString::Printf(TEXT("'%s' failure: result '%s' (expected '%s')"), Call, *Result, InExpected)); } };
106 Объявляет — FString TestStr;
107 Если (FTextChar::ConvertCodepointToString(128512, TestStr))
111   Объявляет — TArray<uint8> StringData;
112   Объявляет — FString FromArchive = TestStr;
114   Объявляет — FMemoryWriter Writer(StringData);
115   Операция — Writer << FromArchive
117   Вызывает FromArchive.Reset()
118   Объявляет — FMemoryReader Reader(StringData);
119   Операция — Reader << FromArchive
121   Вызывает DoTest(TEXT("FromArchive"), FromArchive, *TestStr)
126   Объявляет — const FString FromUtf8 = UTF8_TO_TCHAR(TCHAR_TO_UTF8(*TestStr));
127   Вызывает DoTest(TEXT("FromUtf8"), FromUtf8, *TestStr)
132   Объявляет — const FString FromUtf16 = UTF16_TO_TCHAR(TCHAR_TO_UTF16(*TestStr));
133   Вызывает DoTest(TEXT("FromUtf16"), FromUtf16, *TestStr)
137 Возвращает true
```

<a id="sym-1189458"></a>

## FStringUnicodeTest::RunTest::__anon5622fec70302

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 98 · function

```
FStringUnicodeTest::RunTest::__anon5622fec70302(const TCHAR* Call, const FString& Result, const TCHAR* InExpected)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [this]
99 Если (!Result.Equals(InExpected, ESearchCase::CaseSensitive))
101   Вызывает AddError(FString::Printf(TEXT("'%s' failure: result '%s' (expected '%s')"), Call, *Result, InExpected))
```

<a id="sym-1189459"></a>

## FLexTryParseStringTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 142 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLexTryParseStringTest,"System.Core.Misc.LexTryParseString",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FLexTryParseStringTest::RunTest(const FString & Parameters)
```

AST · строки 142–241

```
148 Объявляет — float Value;
151 Вызывает TestTrue(TEXT("(float conversion from string) basic numbers"), LexTryParseString(Value, (TEXT("1"))) && Value == 1)
152 Вызывает TestTrue(TEXT("(float conversion from string) basic numbers"), LexTryParseString(Value, (TEXT("1.0"))) && Value == 1)
153 Вызывает TestTrue(TEXT("(float conversion from string) basic numbers"), LexTryParseString(Value, (TEXT(".5"))) && Value == 0.5)
154 Вызывает TestTrue(TEXT("(float conversion from string) basic numbers"), LexTryParseString(Value, (TEXT("1."))) && Value == 1)
157 Вызывает TestTrue(TEXT("(float conversion from string) variations of 0"), LexTryParseString(Value, (TEXT("0"))) && Value == 0)
158 Вызывает TestTrue(TEXT("(float conversion from string) variations of 0"), LexTryParseString(Value, (TEXT("-0"))) && Value == 0)
159 Вызывает TestTrue(TEXT("(float conversion from string) variations of 0"), LexTryParseString(Value, (TEXT("0.0"))) && Value == 0)
160 Вызывает TestTrue(TEXT("(float conversion from string) variations of 0"), LexTryParseString(Value, (TEXT(".0"))) && Value == 0)
161 Вызывает TestTrue(TEXT("(float conversion from string) variations of 0"), LexTryParseString(Value, (TEXT("0."))) && Value == 0)
162 Вызывает TestTrue(TEXT("(float conversion from string) variations of 0"), LexTryParseString(Value, (TEXT("0. 111"))) && Value == 0)
165 Вызывает TestTrue(TEXT("(float conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("1.0e+10"))) && Value == 1.0e+10f)
166 Вызывает TestTrue(TEXT("(float conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("1.99999999e-11"))) && Value == 1.99999999e-11f)
167 Вызывает TestTrue(TEXT("(float conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("1e+10"))) && Value == 1e+10f)
170 Вызывает TestTrue(TEXT("(float conversion from string) inf"), LexTryParseString(Value, (TEXT("inf"))))
171 Вызывает TestTrue(TEXT("(float conversion from string) nan"), LexTryParseString(Value, (TEXT("nan"))))
172 Вызывает TestTrue(TEXT("(float conversion from string) nan(ind)"), LexTryParseString(Value, (TEXT("nan(ind)"))))
175 Вызывает TestTrue(TEXT("(float conversion from string) nananananananana"), LexTryParseString(Value, (TEXT("nananananananana"))))
176 Вызывает TestTrue(TEXT("(float conversion from string) nan(ind)!"), LexTryParseString(Value, (TEXT("nan(ind)!"))))
177 Вызывает TestTrue(TEXT("(float conversion from string) infinity"), LexTryParseString(Value, (TEXT("infinity"))))
180 Вызывает TestTrue(TEXT("(float conversion from string) whitespace"), LexTryParseString(Value, (TEXT("   2.5   "))) && Value == 2.5)
181 Вызывает TestTrue(TEXT("(float conversion from string) whitespace"), LexTryParseString(Value, (TEXT("\t3.0\t"))) && Value == 3.0)
182 Вызывает TestTrue(TEXT("(float conversion from string) whitespace"), LexTryParseString(Value, (TEXT("4.0   \t"))) && Value == 4.0)
183 Вызывает TestTrue(TEXT("(float conversion from string) whitespace"), LexTryParseString(Value, (TEXT("\r\n5.25"))) && Value == 5.25)
184 Вызывает TestTrue(TEXT("(float conversion from string) whitespace"), LexTryParseString(Value, (TEXT(" 6 . 2 "))) && Value == 6.0)
185 Вызывает TestTrue(TEXT("(float conversion from string) whitespace"), LexTryParseString(Value, (TEXT(" 56 . 2 "))) && Value == 56.0)
186 Вызывает TestTrue(TEXT("(float conversion from string) whitespace"), LexTryParseString(Value, (TEXT(" 5 6 . 2 "))) && Value == 5.0)
189 Вызывает TestFalse(TEXT("(float no conversion from string) not a number"), LexTryParseString(Value, (TEXT("not a number"))))
190 Вызывает TestFalse(TEXT("(float no conversion from string) <empty string>"), LexTryParseString(Value, (TEXT(""))))
191 Вызывает TestFalse(TEXT("(float conversion from string) ."), LexTryParseString(Value, (TEXT("."))))
197 Объявляет — int32 Value;
200 Вызывает TestTrue(TEXT("(int32 conversion from string) basic numbers"), LexTryParseString(Value, (TEXT("1"))) && Value == 1)
201 Вызывает TestTrue(TEXT("(int32 conversion from string) basic numbers"), LexTryParseString(Value, (TEXT("1.0"))) && Value == 1)
202 Вызывает TestTrue(TEXT("(int32 conversion from string) basic numbers"), LexTryParseString(Value, (TEXT("3.1"))) && Value == 3)
203 Вызывает TestTrue(TEXT("(int32 conversion from string) basic numbers"), LexTryParseString(Value, (TEXT("0.5"))) && Value == 0)
204 Вызывает TestTrue(TEXT("(int32 conversion from string) basic numbers"), LexTryParseString(Value, (TEXT("1."))) && Value == 1)
207 Вызывает TestTrue(TEXT("(int32 conversion from string) variations of 0"), LexTryParseString(Value, (TEXT("0"))) && Value == 0)
208 Вызывает TestTrue(TEXT("(int32 conversion from string) variations of 0"), LexTryParseString(Value, (TEXT("0.0"))) && Value == 0)
209 Вызывает TestFalse(TEXT("(int32 conversion from string) variations of 0"), LexTryParseString(Value, (TEXT(".0"))) && Value == 0)
210 Вызывает TestTrue(TEXT("(int32 conversion from string) variations of 0"), LexTryParseString(Value, (TEXT("0."))) && Value == 0)
213 Вызывает TestTrue(TEXT("(int32 conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("1.0e+10"))) && Value == 1)
214 Вызывает TestTrue(TEXT("(int32 conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("6.0e-10"))) && Value == 6)
215 Вызывает TestTrue(TEXT("(int32 conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("0.0e+10"))) && Value == 0)
216 Вызывает TestTrue(TEXT("(int32 conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("0.0e-10"))) && Value == 0)
217 Вызывает TestTrue(TEXT("(int32 conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("3e+10"))) && Value == 3)
218 Вызывает TestTrue(TEXT("(int32 conversion from string) scientific notation"), LexTryParseString(Value, (TEXT("4e-10"))) && Value == 4)
221 Вызывает TestTrue(TEXT("(int32 conversion from string) whitespace"), LexTryParseString(Value, (TEXT("   2.5   "))) && Value == 2)
222 Вызывает TestTrue(TEXT("(int32 conversion from string) whitespace"), LexTryParseString(Value, (TEXT("\t3.0\t"))) && Value == 3)
223 Вызывает TestTrue(TEXT("(int32 conversion from string) whitespace"), LexTryParseString(Value, (TEXT("4.0   \t"))) && Value == 4)
224 Вызывает TestTrue(TEXT("(int32 conversion from string) whitespace"), LexTryParseString(Value, (TEXT("\r\n5.25"))) && Value == 5)
225 Вызывает TestTrue(TEXT("(int32 conversion from string) whitespace"), LexTryParseString(Value, (TEXT(" 6 . 2 "))) && Value == 6)
226 Вызывает TestTrue(TEXT("(int32 conversion from string) whitespace"), LexTryParseString(Value, (TEXT(" 56 . 2 "))) && Value == 56)
227 Вызывает TestTrue(TEXT("(int32 conversion from string) whitespace"), LexTryParseString(Value, (TEXT(" 5 6 . 2 "))) && Value == 5)
230 Вызывает TestFalse(TEXT("(int32 no conversion from string) inf"), LexTryParseString(Value, (TEXT("inf"))))
231 Вызывает TestFalse(TEXT("(int32 no conversion from string) nan"), LexTryParseString(Value, (TEXT("nan"))))
232 Вызывает TestFalse(TEXT("(int32 no conversion from string) nan(ind)"), LexTryParseString(Value, (TEXT("nan(ind)"))))
233 Вызывает TestFalse(TEXT("(int32 no conversion from string) nananananananana"), LexTryParseString(Value, (TEXT("nananananananana"))))
234 Вызывает TestFalse(TEXT("(int32 no conversion from string) nan(ind)!"), LexTryParseString(Value, (TEXT("nan(ind)!"))))
235 Вызывает TestFalse(TEXT("(int32 no conversion from string) infinity"), LexTryParseString(Value, (TEXT("infinity"))))
236 Вызывает TestFalse(TEXT("(float no conversion from string) ."), LexTryParseString(Value, (TEXT("."))))
237 Вызывает TestFalse(TEXT("(float no conversion from string) <empyty string>"), LexTryParseString(Value, (TEXT(""))))
240 Возвращает true
```

<a id="sym-1189460"></a>

## FStringParseIntoArrayTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 245 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringParseIntoArrayTest,"System.Core.String.ParseIntoArray",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringParseIntoArrayTest::RunTest(const FString & Parameters)
```

AST · строки 245–284

```
247 Объявляет — FString Empty;
248 Объявляет — FString EmptyButAllocated = "This|is|a|long|string";
249 Вызывает EmptyButAllocated.GetCharArray().Reset()
251 Объявляет — const TCHAR* Delim[] = { TEXT("|") };
255 Объявляет — TArray<FString> Parsed;
257 Вызывает Parsed.Reset()
257 Вызывает FString("|") .ParseIntoArray(Parsed, Delim[0], /*cull = */true)
257 Вызывает TestTrue(TEXT("parse a single delimiter character with a single delimiter, culling empties"), Parsed == TArray<FString>{})
258 Вызывает Parsed.Reset()
258 Вызывает FString("|") .ParseIntoArray(Parsed, Delim, 1, /*cull = */true)
258 Вызывает TestTrue(TEXT("parse a single delimiter character with an array of 1 delimiter, culling empties"), Parsed == TArray<FString>{})
259 Вызывает Parsed.Reset()
259 Вызывает FString{} .ParseIntoArray(Parsed, Delim[0], /*cull = */true)
259 Вызывает TestTrue(TEXT("parse an unallocated string with a single delimiter, culling empties"), Parsed == TArray<FString>{})
260 Вызывает Parsed.Reset()
260 Вызывает FString{} .ParseIntoArray(Parsed, Delim, 1, /*cull = */true)
260 Вызывает TestTrue(TEXT("parse an unallocated string with an array of 1 delimiter, culling empties"), Parsed == TArray<FString>{})
261 Вызывает Parsed.Reset()
261 Вызывает EmptyButAllocated.ParseIntoArray(Parsed, Delim[0], /*cull = */true)
261 Вызывает TestTrue(TEXT("parse an allocated empty string with a single delimiter, culling empties"), Parsed == TArray<FString>{})
262 Вызывает Parsed.Reset()
262 Вызывает EmptyButAllocated.ParseIntoArray(Parsed, Delim, 1, /*cull = */true)
262 Вызывает TestTrue(TEXT("parse an allocated empty string with an array of 1 delimiter, culling empties"), Parsed == TArray<FString>{})
263 Вызывает Parsed.Reset()
263 Вызывает FString("a|") .ParseIntoArray(Parsed, Delim[0], /*cull = */true)
263 Вызывает TestTrue(TEXT("parse a string with a trailing delimiter with a single delimiter, culling empties"), Parsed == TArray<FString>{TEXT("a")})
264 Вызывает Parsed.Reset()
264 Вызывает FString("a|") .ParseIntoArray(Parsed, Delim, 1, /*cull = */true)
264 Вызывает TestTrue(TEXT("parse a string with a trailing delimiter with an array of 1 delimiter, culling empties"), Parsed == TArray<FString>{TEXT("a")})
265 Вызывает Parsed.Reset()
265 Вызывает FString("|b") .ParseIntoArray(Parsed, Delim[0], /*cull = */true)
265 Вызывает TestTrue(TEXT("parse a string with a leading delimiter with a single delimiter, culling empties"), Parsed == TArray<FString>{TEXT("b")})
266 Вызывает Parsed.Reset()
266 Вызывает FString("|b") .ParseIntoArray(Parsed, Delim, 1, /*cull = */true)
266 Вызывает TestTrue(TEXT("parse a string with a leading delimiter with an array of 1 delimiter, culling empties"), Parsed == TArray<FString>{TEXT("b")})
267 Вызывает Parsed.Reset()
267 Вызывает FString("a|b") .ParseIntoArray(Parsed, Delim[0], /*cull = */true)
267 Вызывает TestTrue(TEXT("parse a string with a middle delimiter with a single delimiter, culling empties"), Parsed == TArray<FString>{TEXT("a"), TEXT("b")})
268 Вызывает Parsed.Reset()
268 Вызывает FString("a|b") .ParseIntoArray(Parsed, Delim, 1, /*cull = */true)
268 Вызывает TestTrue(TEXT("parse a string with a middle delimiter with an array of 1 delimiter, culling empties"), Parsed == TArray<FString>{TEXT("a"), TEXT("b")})
269 Вызывает Parsed.Reset()
269 Вызывает FString("|") .ParseIntoArray(Parsed, Delim[0], /*cull = */false)
269 Вызывает TestTrue(TEXT("parse a single delimiter character with a single delimiter, keeping empties"), Parsed == TArray<FString>{TEXT(""), TEXT("")})
270 Вызывает Parsed.Reset()
270 Вызывает FString("|") .ParseIntoArray(Parsed, Delim, 1, /*cull = */false)
270 Вызывает TestTrue(TEXT("parse a single delimiter character with an array of 1 delimiter, keeping empties"), Parsed == TArray<FString>{TEXT(""), TEXT("")})
271 Вызывает Parsed.Reset()
271 Вызывает FString{} .ParseIntoArray(Parsed, Delim[0], /*cull = */false)
271 Вызывает TestTrue(TEXT("parse an unallocated string with a single delimiter, keeping empties"), Parsed == TArray<FString>{TEXT("")})
272 Вызывает Parsed.Reset()
272 Вызывает FString{} .ParseIntoArray(Parsed, Delim, 1, /*cull = */false)
272 Вызывает TestTrue(TEXT("parse an unallocated string with an array of 1 delimiter, keeping empties"), Parsed == TArray<FString>{TEXT("")})
273 Вызывает Parsed.Reset()
273 Вызывает EmptyButAllocated.ParseIntoArray(Parsed, Delim[0], /*cull = */false)
273 Вызывает TestTrue(TEXT("parse an allocated empty string with a single delimiter, keeping empties"), Parsed == TArray<FString>{TEXT("")})
274 Вызывает Parsed.Reset()
274 Вызывает EmptyButAllocated.ParseIntoArray(Parsed, Delim, 1, /*cull = */false)
274 Вызывает TestTrue(TEXT("parse an allocated empty string with an array of 1 delimiter, keeping empties"), Parsed == TArray<FString>{TEXT("")})
275 Вызывает Parsed.Reset()
275 Вызывает FString("a|") .ParseIntoArray(Parsed, Delim[0], /*cull = */false)
275 Вызывает TestTrue(TEXT("parse a string with a trailing delimiter with a single delimiter, keeping empties"), Parsed == TArray<FString>{TEXT("a"), TEXT("")})
276 Вызывает Parsed.Reset()
276 Вызывает FString("a|") .ParseIntoArray(Parsed, Delim, 1, /*cull = */false)
276 Вызывает TestTrue(TEXT("parse a string with a trailing delimiter with an array of 1 delimiter, keeping empties"), Parsed == TArray<FString>{TEXT("a"), TEXT("")})
277 Вызывает Parsed.Reset()
277 Вызывает FString("|b") .ParseIntoArray(Parsed, Delim[0], /*cull = */false)
277 Вызывает TestTrue(TEXT("parse a string with a leading delimiter with a single delimiter, keeping empties"), Parsed == TArray<FString>{TEXT(""), TEXT("b")})
278 Вызывает Parsed.Reset()
278 Вызывает FString("|b") .ParseIntoArray(Parsed, Delim, 1, /*cull = */false)
278 Вызывает TestTrue(TEXT("parse a string with a leading delimiter with an array of 1 delimiter, keeping empties"), Parsed == TArray<FString>{TEXT(""), TEXT("b")})
279 Вызывает Parsed.Reset()
279 Вызывает FString("a|b") .ParseIntoArray(Parsed, Delim[0], /*cull = */false)
279 Вызывает TestTrue(TEXT("parse a string with a middle delimiter with a single delimiter, keeping empties"), Parsed == TArray<FString>{TEXT("a"), TEXT("b")})
280 Вызывает Parsed.Reset()
280 Вызывает FString("a|b") .ParseIntoArray(Parsed, Delim, 1, /*cull = */false)
280 Вызывает TestTrue(TEXT("parse a string with a middle delimiter with an array of 1 delimiter, keeping empties"), Parsed == TArray<FString>{TEXT("a"), TEXT("b")})
283 Возвращает true
```

<a id="sym-1189461"></a>

## FStringSubstringTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 287 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringSubstringTest,"System.Core.String.Substring",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringSubstringTest::RunTest(const FString & Parameters)
```

AST · строки 287–350

```
289 Объявляет — auto DoTest = [this](const TCHAR* Call, const FString& Result, const TCHAR* InExpected) { if (!Result.Equals(InExpected, ESearchCase::CaseSensitive)) { AddError(FString::Printf(TEXT("'%s' failure: result '%s' (expected '%s')"), Call, *Result, InExpected)); } };
297 Объявляет — const FString TestString("0123456789");
299 Операция — #define SUBSTRINGTEST(TestName, ExpectedResult, Operation, ...) \ FString TestName = TestString.Operation(__VA_ARGS__); \ DoTest(TEXT(#TestName), TestName, ExpectedResult); \ \ FString Inline##TestName = TestString; \ Inline##TestName.Operation##Inline(__VA_ARGS__); \ DoTest(TEXT("Inline" #TestName), Inline##TestName, ExpectedResult);
308 Вызывает SUBSTRINGTEST(Left, TEXT("0123"), Left, 4)
309 Вызывает SUBSTRINGTEST(ExactLengthLeft, *TestString, Left, 10)
310 Вызывает SUBSTRINGTEST(LongerThanLeft, *TestString, Left, 20)
311 Вызывает SUBSTRINGTEST(ZeroLeft, TEXT(""), Left, 0)
312 Вызывает SUBSTRINGTEST(NegativeLeft, TEXT(""), Left, -1)
315 Вызывает SUBSTRINGTEST(LeftChop, TEXT("012345"), LeftChop, 4)
316 Вызывает SUBSTRINGTEST(ExactLengthLeftChop, TEXT(""), LeftChop, 10)
317 Вызывает SUBSTRINGTEST(LongerThanLeftChop, TEXT(""), LeftChop, 20)
318 Вызывает SUBSTRINGTEST(ZeroLeftChop, *TestString, LeftChop, 0)
319 Вызывает SUBSTRINGTEST(NegativeLeftChop, *TestString, LeftChop, -1)
322 Вызывает SUBSTRINGTEST(Right, TEXT("6789"), Right, 4)
323 Вызывает SUBSTRINGTEST(ExactLengthRight, *TestString, Right, 10)
324 Вызывает SUBSTRINGTEST(LongerThanRight, *TestString, Right, 20)
325 Вызывает SUBSTRINGTEST(ZeroRight, TEXT(""), Right, 0)
326 Вызывает SUBSTRINGTEST(NegativeRight, TEXT(""), Right, -1)
329 Вызывает SUBSTRINGTEST(RightChop, TEXT("456789"), RightChop, 4)
330 Вызывает SUBSTRINGTEST(ExactLengthRightChop, TEXT(""), RightChop, 10)
331 Вызывает SUBSTRINGTEST(LongerThanRightChop, TEXT(""), RightChop, 20)
332 Вызывает SUBSTRINGTEST(ZeroRightChop, *TestString, RightChop, 0)
333 Вызывает SUBSTRINGTEST(NegativeRightChop, *TestString, RightChop, -1)
336 Вызывает SUBSTRINGTEST(Mid, TEXT("456789"), Mid, 4)
337 Вызывает SUBSTRINGTEST(MidCount, TEXT("4567"), Mid, 4, 4)
338 Вызывает SUBSTRINGTEST(MidCountFullLength, *TestString, Mid, 0, 10)
339 Вызывает SUBSTRINGTEST(MidCountOffEnd, TEXT("89"), Mid, 8, 4)
340 Вызывает SUBSTRINGTEST(MidStartAfterEnd, TEXT(""), Mid, 20)
341 Вызывает SUBSTRINGTEST(MidZeroCount, TEXT(""), Mid, 5, 0)
342 Вызывает SUBSTRINGTEST(MidNegativeCount, TEXT(""), Mid, 5, -1)
343 Вызывает SUBSTRINGTEST(MidNegativeStartNegativeEnd, TEXT(""), Mid, -5, 1)
344 Вызывает SUBSTRINGTEST(MidNegativeStartPositiveEnd, TEXT("012"), Mid, -1, 4)
345 Вызывает SUBSTRINGTEST(MidNegativeStartBeyondEnd, *TestString, Mid, -1, 15)
347 Операция — #undef SUBSTRINGTEST
349 Возвращает true
```

<a id="sym-1189462"></a>

## FStringSubstringTest::RunTest::__anon5622fec70402

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 290 · function

```
FStringSubstringTest::RunTest::__anon5622fec70402(const TCHAR* Call, const FString& Result, const TCHAR* InExpected)
```

Лямбда AST · строки 290–295

```
289 Захват лямбды — [this]
291 Если (!Result.Equals(InExpected, ESearchCase::CaseSensitive))
293   Вызывает AddError(FString::Printf(TEXT("'%s' failure: result '%s' (expected '%s')"), Call, *Result, InExpected))
```

<a id="sym-1189463"></a>

## FStringFromStringViewTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 353 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringFromStringViewTest,"System.Core.String.FromStringView",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringFromStringViewTest::RunTest(const FString & Parameters)
```

AST · строки 353–425

```
357 Объявляет — const TCHAR* Literal = TEXT("Literal");
358 Объявляет — const ANSICHAR* AnsiLiteral = "Literal";
359 Вызывает TestEqual(TEXT("String(StringView)"), FString(FStringView(Literal)), Literal)
360 Вызывает TestEqual(TEXT("String(AnsiStringView)"), FString(FAnsiStringView(AnsiLiteral)), Literal)
361 Вызывает TestEqual(TEXT("String = StringView"), FString("Temp") = FStringView(Literal), Literal)
363 Объявляет — FStringView EmptyStringView;
364 Объявляет — FString EmptyString(EmptyStringView);
365 Вызывает TestTrue(TEXT("String(EmptyStringView)"), EmptyString.IsEmpty())
366 Вызывает TestTrue(TEXT("String(EmptyStringView) (No Allocation)"), EmptyString.GetAllocatedSize() == 0)
368 Записывает в EmptyString значение TEXT("Temp")
369 Записывает в EmptyString значение EmptyStringView
370 Вызывает TestTrue(TEXT("String = EmptyStringView"), EmptyString.IsEmpty())
371 Вызывает TestTrue(TEXT("String = EmptyStringView (No Allocation)"), EmptyString.GetAllocatedSize() == 0)
376 Объявляет — FString AssignEntireString("AssignEntireString");
377 Записывает в AssignEntireString значение FStringView(AssignEntireString)
378 Вызывает TestEqual(TEXT("String = StringView(String)"), AssignEntireString, TEXT("AssignEntireString"))
380 Объявляет — FString AssignStartOfString("AssignStartOfString");
381 Записывает в AssignStartOfString значение FStringView(AssignStartOfString).Left(11)
382 Вызывает TestEqual(TEXT("String = StringView(String).Left"), AssignStartOfString, TEXT("AssignStart"))
384 Объявляет — FString AssignEndOfString("AssignEndOfString");
385 Записывает в AssignEndOfString значение FStringView(AssignEndOfString).Right(11)
386 Вызывает TestEqual(TEXT("String = StringView(String).Right"), AssignEndOfString, TEXT("EndOfString"))
388 Объявляет — FString AssignMiddleOfString("AssignMiddleOfString");
389 Записывает в AssignMiddleOfString значение FStringView(AssignMiddleOfString).Mid(6, 6)
390 Вызывает TestEqual(TEXT("String = StringView(String).Mid"), AssignMiddleOfString, TEXT("Middle"))
395 Объявляет — FStringView RhsStringView = FStringView(TEXT("RhsNotSZ"), 3);
396 Объявляет — FString MovePlusSVResult = FString("Lhs") + RhsStringView;
397 Вызывает TestEqual(TEXT("Move String + StringView"), MovePlusSVResult, TEXT("LhsRhs"))
399 Объявляет — FString CopyLhs("Lhs");
400 Объявляет — FString CopyPlusSVResult = CopyLhs + RhsStringView;
401 Вызывает TestEqual(TEXT("Copy String + StringView"), CopyPlusSVResult, TEXT("LhsRhs"))
403 Объявляет — FString MovePlusTCHARsResult = FString("Lhs") + TEXT("Rhs");
404 Вызывает TestEqual(TEXT("Move String + TCHAR*"), MovePlusTCHARsResult, TEXT("LhsRhs"))
406 Объявляет — FString CopyPlusTCHARsResult = CopyLhs + TEXT("Rhs");
407 Вызывает TestEqual(TEXT("Copy String + TCHAR*"), CopyPlusTCHARsResult, TEXT("LhsRhs"))
409 Объявляет — FStringView LhsStringView = FStringView(TEXT("LhsNotSZ"), 3);
410 Объявляет — FString SVPlusMoveResult = LhsStringView + FString("Rhs");
411 Вызывает TestEqual(TEXT("StringView + Move String"), SVPlusMoveResult, TEXT("LhsRhs"))
413 Объявляет — FString CopyRhs("Rhs");
414 Объявляет — FString SVPlusCopyResult = LhsStringView + CopyRhs;
415 Вызывает TestEqual(TEXT("StringView + Copy String"), SVPlusCopyResult, TEXT("LhsRhs"))
417 Объявляет — FString TCHARsPlusMoveResult = TEXT("Lhs") + FString("Rhs");
418 Вызывает TestEqual(TEXT("TCHAR* + Move String"), TCHARsPlusMoveResult, TEXT("LhsRhs"))
420 Объявляет — FString TCHARsPlusCopyResult = TEXT("Lhs") + CopyRhs;
421 Вызывает TestEqual(TEXT("TCHAR* + Copy String"), TCHARsPlusCopyResult, TEXT("LhsRhs"))
424 Возвращает true
```

<a id="sym-1189464"></a>

## FStringConstructorWithSlackTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 428 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringConstructorWithSlackTest,"System.Core.String.ConstructorWithSlack",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringConstructorWithSlackTest::RunTest(const FString & Parameters)
```

AST · строки 428–524

```
435 Объявляет — const TCHAR* TestString = TEXT("FooBar");
436 Объявляет — const char* TestAsciiString = "FooBar";
437 Объявляет — const int32 LengthOfString = TCString<TCHAR>::Strlen(TestString);
438 Объявляет — const int32 ExtraSlack = 32;
439 Объявляет — const int32 NumElements = LengthOfString + ExtraSlack + 1;
441 Объявляет — const SIZE_T ExpectedCapacity = FMemory::QuantizeSize(NumElements * sizeof(TCHAR));
443 Объявляет — FString StringFromTChar = FString::ConstructWithSlack(TestString, ExtraSlack);
444 Вызывает TestEqual(TEXT("(TCHAR: Valid string with valid slack) resulting capacity"), StringFromTChar.GetAllocatedSize(), ExpectedCapacity)
446 Объявляет — FString StringFromAscii = FString::ConstructWithSlack(TestAsciiString, ExtraSlack);
447 Вызывает TestEqual(TEXT("(ASCII: Valid string with valid slack) resulting capacity"), StringFromAscii.GetAllocatedSize(), ExpectedCapacity)
449 Объявляет — FString StringFromFStringView(FStringView(TestString), ExtraSlack);
450 Вызывает TestEqual(TEXT("(FStringView: Valid string with valid slack) resulting capacity"), StringFromFStringView.GetAllocatedSize(), ExpectedCapacity)
452 Объявляет — FString StringFromFString(FString(TestString), ExtraSlack);
453 Вызывает TestEqual(TEXT("(FString: Valid string with valid slack"), StringFromFString.GetAllocatedSize(), ExpectedCapacity)
458 Объявляет — const TCHAR* TestString = TEXT("FooBar");
459 Объявляет — const char* TestAsciiString = "FooBar";
460 Объявляет — const int32 LengthOfString = TCString<TCHAR>::Strlen(TestString);
461 Объявляет — const int32 ExtraSlack = 0;
462 Объявляет — const int32 NumElements = LengthOfString + ExtraSlack + 1;
464 Объявляет — const SIZE_T ExpectedCapacity = FMemory::QuantizeSize(NumElements * sizeof(TCHAR));
466 Объявляет — FString StringFromTChar = FString::ConstructWithSlack(TestString, ExtraSlack);
467 Вызывает TestEqual(TEXT("(TCHAR: Valid string with zero slack) resulting capacity"), StringFromTChar.GetAllocatedSize(), ExpectedCapacity)
469 Объявляет — FString StringFromAscii = FString::ConstructWithSlack(TestAsciiString, ExtraSlack);
470 Вызывает TestEqual(TEXT("(ASCII: Valid string with zero slack) resulting capacity"), StringFromAscii.GetAllocatedSize(), ExpectedCapacity)
472 Объявляет — FString StringFromFStringView(FStringView(TestString), ExtraSlack);
473 Вызывает TestEqual(TEXT("(FStringView: Valid string with zero slack) resulting capacity"), StringFromFStringView.GetAllocatedSize(), ExpectedCapacity)
475 Объявляет — FString StringFromFString(FString(TestString), ExtraSlack);
476 Вызывает TestEqual(TEXT("(FString: Valid string with zero slack"), StringFromFString.GetAllocatedSize(), ExpectedCapacity)
481 Объявляет — const TCHAR* TestString = TEXT("");
482 Объявляет — const char* TestAsciiString = "";
483 Объявляет — const int32 LengthOfString = TCString<TCHAR>::Strlen(TestString);
484 Объявляет — const int32 ExtraSlack = 32;
485 Объявляет — const int32 NumElements = LengthOfString + ExtraSlack + 1;
487 Объявляет — const SIZE_T ExpectedCapacity = FMemory::QuantizeSize(NumElements * sizeof(TCHAR));
489 Объявляет — FString StringFromTChar = FString::ConstructWithSlack(TestString, ExtraSlack);
490 Вызывает TestEqual(TEXT("(TCHAR: Empty string with slack) resulting capacity"), StringFromTChar.GetAllocatedSize(), ExpectedCapacity)
492 Объявляет — FString StringFromAscii = FString::ConstructWithSlack(TestAsciiString, ExtraSlack);
493 Вызывает TestEqual(TEXT("(ASCII: Empty string with slack) resulting capacity"), StringFromAscii.GetAllocatedSize(), ExpectedCapacity)
495 Объявляет — FString StringFromFStringView(FStringView(TestString), ExtraSlack);
496 Вызывает TestEqual(TEXT("(FStringView: Empty string with slack) resulting capacity"), StringFromFStringView.GetAllocatedSize(), ExpectedCapacity)
498 Объявляет — FString StringFromFString(FString(TestString), ExtraSlack);
499 Вызывает TestEqual(TEXT("(FString: Empty string with slack) resulting capacity"), StringFromFString.GetAllocatedSize(), ExpectedCapacity)
504 Объявляет — const TCHAR* TestString = TEXT("");
505 Объявляет — const char* TestAsciiString = "";
506 Объявляет — const int32 ExtraSlack = 0;
508 Объявляет — const SIZE_T ExpectedCapacity = 0u;
510 Объявляет — FString StringFromTChar = FString::ConstructWithSlack(TestString, ExtraSlack);
511 Вызывает TestEqual(TEXT("(TCHAR: Empty string with zero slack) resulting capacity"), StringFromTChar.GetAllocatedSize(), ExpectedCapacity)
513 Объявляет — FString StringFromAscii = FString::ConstructWithSlack(TestAsciiString, ExtraSlack);
514 Вызывает TestEqual(TEXT("(ASCII: Empty string with zero slack) resulting capacity"), StringFromAscii.GetAllocatedSize(), ExpectedCapacity)
516 Объявляет — FString StringFromFStringView(FStringView(TestString), ExtraSlack);
517 Вызывает TestEqual(TEXT("(FStringView: Empty string with zero slack) resulting capacity"), StringFromFStringView.GetAllocatedSize(), ExpectedCapacity)
519 Объявляет — FString StringFromFString(FString(TestString), ExtraSlack);
520 Вызывает TestEqual(TEXT("(FString: Empty string with zero slack) resulting capacity"), StringFromFString.GetAllocatedSize(), ExpectedCapacity)
523 Возвращает true
```

<a id="sym-1189465"></a>

## FStringEqualityTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 527 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringEqualityTest,"System.Core.String.Equality",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringEqualityTest::RunTest(const FString & Parameters)
```

AST · строки 527–563

```
529 Объявляет — auto TestSelfEquality = [this](const TCHAR* A) { TestTrue(TEXT("Self Equality C string"), FString(A) == A); TestTrue(TEXT("Self Equality C string"), A == FString(A)); TestTrue(TEXT("Self Equality CaseSensitive"), FString(A).Equals(FString(A), ESearchCase::CaseSensitive)); TestTrue(TEXT("Self Equality IgnoreCase"), FString(A).Equals(FString(A), ESearchCase::IgnoreCase)); FString Slacker(A); Slacker.Reserve(100); TestTrue(TEXT("Self Equality slack"), Slacker == FString(A)); };
541 Объявляет — auto TestPairEquality = [this](const TCHAR* A, const TCHAR* B) { TestEqual(TEXT("Equals CaseSensitive"), FCString::Strcmp(A, B) == 0, FString(A).Equals(FString(B), ESearchCase::CaseSensitive)); TestEqual(TEXT("Equals CaseSensitive"), FCString::Strcmp(B, A) == 0, FString(B).Equals(FString(A), ESearchCase::CaseSensitive)); TestEqual(TEXT("Equals IgnoreCase"), FCString::Stricmp(A, B) == 0, FString(A).Equals(FString(B), ESearchCase::IgnoreCase)); TestEqual(TEXT("Equals IgnoreCase"), FCString::Stricmp(B, A) == 0, FString(B).Equals(FString(A), ESearchCase::IgnoreCase)); };
549 Объявляет — const TCHAR* Pairs[][2] = { {TEXT(""), TEXT(" ")} , {TEXT("a"), TEXT("A")} , {TEXT("aa"), TEXT("aA")} , {TEXT("az"), TEXT("AZ")} , {TEXT("@["), TEXT("@]")} };
555 Перебор — for (const TCHAR** Pair : Pairs)
557   Вызывает TestSelfEquality(Pair[0])
558   Вызывает TestSelfEquality(Pair[1])
559   Вызывает TestPairEquality(Pair[0], Pair[1])
562 Возвращает true
```

<a id="sym-1189466"></a>

## FStringEqualityTest::RunTest::__anon5622fec70502

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 530 · function

```
FStringEqualityTest::RunTest::__anon5622fec70502(const TCHAR* A)
```

Лямбда AST · строки 530–539

```
529 Захват лямбды — [this]
531 Вызывает TestTrue(TEXT("Self Equality C string"), FString(A) == A)
532 Вызывает TestTrue(TEXT("Self Equality C string"), A == FString(A))
533 Вызывает TestTrue(TEXT("Self Equality CaseSensitive"), FString(A).Equals(FString(A), ESearchCase::CaseSensitive))
534 Вызывает TestTrue(TEXT("Self Equality IgnoreCase"), FString(A).Equals(FString(A), ESearchCase::IgnoreCase))
536 Объявляет — FString Slacker(A);
537 Вызывает Slacker.Reserve(100)
538 Вызывает TestTrue(TEXT("Self Equality slack"), Slacker == FString(A))
```

<a id="sym-1189467"></a>

## FStringEqualityTest::RunTest::__anon5622fec70602

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 542 · function

```
FStringEqualityTest::RunTest::__anon5622fec70602(const TCHAR* A, const TCHAR* B)
```

Лямбда AST · строки 542–547

```
541 Захват лямбды — [this]
543 Вызывает TestEqual(TEXT("Equals CaseSensitive"), FCString::Strcmp(A, B) == 0, FString(A).Equals(FString(B), ESearchCase::CaseSensitive))
544 Вызывает TestEqual(TEXT("Equals CaseSensitive"), FCString::Strcmp(B, A) == 0, FString(B).Equals(FString(A), ESearchCase::CaseSensitive))
545 Вызывает TestEqual(TEXT("Equals IgnoreCase"), FCString::Stricmp(A, B) == 0, FString(A).Equals(FString(B), ESearchCase::IgnoreCase))
546 Вызывает TestEqual(TEXT("Equals IgnoreCase"), FCString::Stricmp(B, A) == 0, FString(B).Equals(FString(A), ESearchCase::IgnoreCase))
```

<a id="sym-1189468"></a>

## FStringPathConcatCompoundOperatorTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 566 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringPathConcatCompoundOperatorTest,"System.Core.String.PathConcatCompoundOperator",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringPathConcatCompoundOperatorTest::RunTest(const FString & Parameters)
```

AST · строки 566–654

```
571 Объявляет — const TCHAR* Path = TEXT("../Path");
572 Объявляет — const TCHAR* PathWithTrailingSlash = TEXT("../Path/");
573 Объявляет — const TCHAR* Filename = TEXT("File.txt");
574 Объявляет — const TCHAR* FilenameWithLeadingSlash = TEXT("/File.txt");
575 Объявляет — const TCHAR* CombinedPath = TEXT("../Path/File.txt");
576 Объявляет — const TCHAR* CombinedPathWithDoubleSeparator = TEXT("../Path//File.txt");
579 Объявляет — const ANSICHAR* AnsiFilename = "File.txt";
580 Объявляет — const ANSICHAR* AnsiFilenameWithLeadingSlash = "/File.txt";
583 Объявляет — TStringBuilder<128> EmptyStringBuilder;
584 Объявляет — TStringBuilder<128> FilenameStringBuilder;
584 Операция — FilenameStringBuilder << Filename
585 Объявляет — TStringBuilder<128> FilenameWithLeadingSlashStringBuilder;
585 Операция — FilenameWithLeadingSlashStringBuilder << FilenameWithLeadingSlash
587 Операция — #define TEST_EMPTYPATH_EMPTYFILE(Type, Input) { FString EmptyPathString; EmptyPathString /= Input; TestTrue(TEXT(Type ": EmptyPath/EmptyFilename to be empty"), EmptyPathString.IsEmpty()); }
588 Операция — #define TEST_VALIDPATH_EMPTYFILE(Type, Input) { FString Result(Path); Result /= Input; TestEqual(TEXT(Type ": ValidPath/EmptyFilename result to be"), Result, PathWithTrailingSlash); } \ { FString Result(PathWithTrailingSlash); Result /= Input; TestEqual(TEXT(Type " (with extra /): ValidPath/EmptyFilename result to be"), Result, PathWithTrailingSlash); }
590 Операция — #define TEST_EMPTYPATH_VALIDFILE(Type, Input) { FString Result; Result /= Input; TestEqual(TEXT(Type ": EmptyPath/ValidFilename"), Result, Filename); }
591 Операция — #define TEST_VALIDPATH_VALIDFILE(Type, Path, File) { FString Result(Path); Result /= File; TestEqual(TEXT(Type ": ValidPath/ValidFilename"), Result, CombinedPath); }
592 Операция — #define TEST_VALIDPATH_VALIDFILE_DOUBLE_SEPARATOR(Type, Path, File) { FString Result(Path); Result /= File; TestEqual(TEXT(Type ": ValidPath//ValidFilename"), Result, CombinedPathWithDoubleSeparator); }
595 Вызывает TEST_EMPTYPATH_EMPTYFILE("NullString", FString())
596 Вызывает TEST_EMPTYPATH_EMPTYFILE("EmptyString", FString())
597 Вызывает TEST_EMPTYPATH_EMPTYFILE("EmptyAnsiLiteralString", "")
598 Вызывает TEST_EMPTYPATH_EMPTYFILE("EmptyLiteralString", TEXT(""))
599 Вызывает TEST_EMPTYPATH_EMPTYFILE("NullStringView", FStringView())
600 Вызывает TEST_EMPTYPATH_EMPTYFILE("EmptyStringView", FStringView(TEXT("")))
601 Вызывает TEST_EMPTYPATH_EMPTYFILE("EmptyStringBuilder", EmptyStringBuilder)
604 Вызывает TEST_VALIDPATH_EMPTYFILE("NullString", FString())
605 Вызывает TEST_VALIDPATH_EMPTYFILE("EmptyString", FString())
606 Вызывает TEST_VALIDPATH_EMPTYFILE("EmptyAnsiLiteralString", "")
607 Вызывает TEST_VALIDPATH_EMPTYFILE("EmptyLiteralString", TEXT(""))
608 Вызывает TEST_VALIDPATH_EMPTYFILE("NullStringView", FStringView())
609 Вызывает TEST_VALIDPATH_EMPTYFILE("EmptyStringView", FStringView(TEXT("")))
610 Вызывает TEST_VALIDPATH_EMPTYFILE("EmptyStringBuilder", EmptyStringBuilder)
613 Вызывает TEST_EMPTYPATH_VALIDFILE("String", FString(Filename))
614 Вызывает TEST_EMPTYPATH_VALIDFILE("LiteralString", Filename)
615 Вызывает TEST_EMPTYPATH_VALIDFILE("LiteralAnsiString", AnsiFilename)
616 Вызывает TEST_EMPTYPATH_VALIDFILE("StringView", FStringView(Filename))
619 Вызывает TEST_VALIDPATH_VALIDFILE("String", Path, FString(Filename))
620 Вызывает TEST_VALIDPATH_VALIDFILE("LiteralString", Path, Filename)
621 Вызывает TEST_VALIDPATH_VALIDFILE("LiteralAnsiString", Path, AnsiFilename)
622 Вызывает TEST_VALIDPATH_VALIDFILE("StringView", Path, FStringView(Filename))
623 Вызывает TEST_VALIDPATH_VALIDFILE("StringBuilder", Path, FilenameStringBuilder)
626 Вызывает TEST_VALIDPATH_VALIDFILE("String (path with extra /)", PathWithTrailingSlash, FString(Filename))
627 Вызывает TEST_VALIDPATH_VALIDFILE("LiteralString (path with extra /)", PathWithTrailingSlash, Filename)
628 Вызывает TEST_VALIDPATH_VALIDFILE("LiteralAnsiString (path with extra /)", PathWithTrailingSlash, AnsiFilename)
629 Вызывает TEST_VALIDPATH_VALIDFILE("StringView (path with extra /)", PathWithTrailingSlash, FStringView(Filename))
630 Вызывает TEST_VALIDPATH_VALIDFILE("StringBuilder (path with extra /)", PathWithTrailingSlash, FilenameStringBuilder)
633 Вызывает TEST_VALIDPATH_VALIDFILE("String (filename with extra /)", Path, FString(FilenameWithLeadingSlash))
634 Вызывает TEST_VALIDPATH_VALIDFILE("LiteralString (filename with extra /)", Path, FilenameWithLeadingSlash)
635 Вызывает TEST_VALIDPATH_VALIDFILE("LiteralAnsiString (filename with extra /)", Path, AnsiFilenameWithLeadingSlash)
636 Вызывает TEST_VALIDPATH_VALIDFILE("StringView (filename with extra /)", Path, FStringView(FilenameWithLeadingSlash))
637 Вызывает TEST_VALIDPATH_VALIDFILE("StringBuilder (filename with extra /)", Path, FilenameWithLeadingSlashStringBuilder)
642 Вызывает TEST_VALIDPATH_VALIDFILE_DOUBLE_SEPARATOR("String (path and filename with extra /)", PathWithTrailingSlash, FString(FilenameWithLeadingSlash))
643 Вызывает TEST_VALIDPATH_VALIDFILE_DOUBLE_SEPARATOR("LiteralString (path and filename with extra /)", PathWithTrailingSlash, FilenameWithLeadingSlash)
644 Вызывает TEST_VALIDPATH_VALIDFILE_DOUBLE_SEPARATOR("LiteralAnsiString (path and filename with extra /)", PathWithTrailingSlash, AnsiFilenameWithLeadingSlash)
645 Вызывает TEST_VALIDPATH_VALIDFILE_DOUBLE_SEPARATOR("StringView (path and filename with extra /)", PathWithTrailingSlash, FStringView(FilenameWithLeadingSlash))
646 Вызывает TEST_VALIDPATH_VALIDFILE_DOUBLE_SEPARATOR("StringBuilder (path and filename with extra /)", PathWithTrailingSlash, FilenameWithLeadingSlashStringBuilder)
648 Операция — #undef TEST_EMPTYPATH_EMPTYFILE
649 Операция — #undef TEST_VALIDPATH_EMPTYFILE
650 Операция — #undef TEST_VALIDPATH_EMPTYFILE
651 Операция — #undef TEST_VALIDPATH_VALIDFILE
653 Возвращает true
```

<a id="sym-1189469"></a>

## FStringFindAndContainsTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 657 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringFindAndContainsTest,"System.Core.String.FindAndContains",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FStringFindAndContainsTest::RunTest(const FString & Parameters)
```

AST · строки 657–834

```
659 Объявляет — auto RunTest = [this](FStringView Search, FStringView Find, ESearchCase::Type SearchCase, ESearchDir::Type SearchDir, int32 StartPosition, int32 Expected) { FString SearchStr(Search); FString FindStr(Find); bool bRunContainsTest = (SearchDir == ESearchDir::FromStart && StartPosition == 0) || (SearchDir == ESearchDir::FromEnd && StartPosition >= SearchStr.Len()); // TCHAR*, int32 { int32 Actual = SearchStr.Find(Find.GetData(), Find.Len(), SearchCase, SearchDir, StartPosition); if (Actual != Expected) { AddError(FString::Printf(TEXT("FString(\"%s\").Find(\"%s\", %d, %d, %d, %d) returned Actual %d not equal to Expected %d"), *SearchStr, *FindStr, FindStr.Len(), (int32)SearchCase, (int32)SearchDir, StartPosition, Actual, Expected)); } if (bRunContainsTest) { bool ContainsExpected = Expected != INDEX_NONE; bool ContainsActual = SearchStr.Contains(Find.GetData(), Find.Len(), SearchCase, SearchDir); if (ContainsActual != ContainsExpected) { AddError(FString::Printf(TEXT("FString(\"%s\").Contains(\"%s\", %d, %d, %d) returned Actual %s not equal to Expected %s"), *SearchStr, *FindStr, FindStr.Len(), (int32)SearchCase, (int32)SearchDir, *LexToString(ContainsActual), *LexToString(ContainsExpected))); } } } // FStringView { int32 Actual = SearchStr.Find(Find, SearchCase, SearchDir, StartPosition); if (Actual != Expected) { AddError(FString::Printf(TEXT("FString(\"%s\").Find(FStringView(\"%s\", %d), %d, %d, %d) returned Actual %d not equal to Expected %d"), *SearchStr, *FindStr, FindStr.Len(), (int32)SearchCase, (int32)SearchDir, StartPosition, Actual, Expected)); } if (bRunContainsTest) { bool ContainsExpected = Expected != INDEX_NONE; bool ContainsActual = ContainsExpected; if (ContainsActual != ContainsExpected) { AddError(FString::Printf(TEXT("FString(\"%s\").Contains(FStringView(\"%s\", %d), %d, %d) returned Actual %s not equal to Expected %s"), *SearchStr, *FindStr, FindStr.Len(), (int32)SearchCase, (int32)SearchDir, *LexToString(ContainsActual), *LexToString(ContainsExpected))); } } } // TCHAR*, nullterminated { int32 Actual = SearchStr.Find(*FindStr, SearchCase, SearchDir, StartPosition); if (Actual != Expected) { AddError(FString::Printf(TEXT("FString(\"%s\").Find(TEXT(\"%s\"), %d, %d, %d) returned Actual %d not equal to Expected %d"), *SearchStr, *FindStr, (int32)SearchCase, (int32)SearchDir, StartPosition, Actual, Expected)); } if (bRunContainsTest) { bool ContainsExpected = Expected != INDEX_NONE; bool ContainsActual = SearchStr.Contains(*FindStr, SearchCase, SearchDir); if (ContainsActual != ContainsExpected) { AddError(FString::Printf(TEXT("FString(\"%s\").Contains(TEXT(\"%s\"), %d, %d) returned Actual %s not equal to Expected %s"), *SearchStr, *FindStr, (int32)SearchCase, (int32)SearchDir, *LexToString(ContainsActual), *LexToString(ContainsExpected))); } } } // FString { int32 Actual = SearchStr.Find(FindStr, SearchCase, SearchDir, StartPosition); if (Actual != Expected) { AddError(FString::Printf(TEXT("FString(\"%s\").Find(FString(%d, \"%s\"), %d, %d, %d) returned Actual %d not equal to Expected %d"), *SearchStr, FindStr.Len(), *FindStr, (int32)SearchCase, (int32)SearchDir, StartPosition, Actual, Expected)); } if (bRunContainsTest) { bool ContainsExpected = Expected != INDEX_NONE; bool ContainsActual = SearchStr.Contains(FindStr, SearchCase, SearchDir); if (ContainsActual != ContainsExpected) { AddError(FString::Printf(TEXT("FString(\"%s\").Contains(FString(%d, \"%s\"), %d, %d) returned Actual %s not equal to Expected %s"), *SearchStr, FindStr.Len(), *FindStr, (int32)SearchCase, (int32)SearchDir, *LexToString(ContainsActual), *LexToString(ContainsExpected))); } } } };
745 Объявляет — FStringView ABACADAB(TEXTVIEW("ABACADAB"));
746 Объявляет — FStringView A(TEXTVIEW("A"));
747 Объявляет — FStringView B(TEXTVIEW("B"));
748 Объявляет — FStringView CAD(TEXTVIEW("CAD"));
749 Объявляет — FStringView a(TEXTVIEW("a"));
750 Объявляет — FStringView EmptyString;
751 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromStart, 0, 0)
752 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromStart, 1, 2)
753 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromStart, 7, INDEX_NONE)
754 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromStart, 8, INDEX_NONE)
755 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromStart, 80, INDEX_NONE)
756 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 80, 6)
757 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 8, 6)
758 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 7, 6)
759 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 6, 4)
760 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 1, 0)
761 Вызывает RunTest(ABACADAB, A, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 0, INDEX_NONE)
763 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromStart, 0, 1)
764 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromStart, 1, 1)
765 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromStart, 2, 7)
766 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromStart, 7, 7)
767 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromStart, 8, 7)
768 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 80, 7)
769 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 8, 7)
770 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 7, 1)
771 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 1, INDEX_NONE)
772 Вызывает RunTest(ABACADAB, B, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 0, INDEX_NONE)
774 Вызывает RunTest(ABACADAB, a, ESearchCase::IgnoreCase, ESearchDir::FromStart, 0, 0)
775 Вызывает RunTest(ABACADAB, a, ESearchCase::IgnoreCase, ESearchDir::FromStart, 1, 2)
776 Вызывает RunTest(ABACADAB, a, ESearchCase::IgnoreCase, ESearchDir::FromStart, 7, INDEX_NONE)
777 Вызывает RunTest(ABACADAB, a, ESearchCase::IgnoreCase, ESearchDir::FromEnd, 8, 6)
778 Вызывает RunTest(ABACADAB, a, ESearchCase::IgnoreCase, ESearchDir::FromEnd, 1, 0)
779 Вызывает RunTest(ABACADAB, a, ESearchCase::IgnoreCase, ESearchDir::FromEnd, 0, INDEX_NONE)
781 Вызывает RunTest(ABACADAB, a, ESearchCase::CaseSensitive, ESearchDir::FromStart, 0, INDEX_NONE)
782 Вызывает RunTest(ABACADAB, a, ESearchCase::CaseSensitive, ESearchDir::FromStart, 1, INDEX_NONE)
783 Вызывает RunTest(ABACADAB, a, ESearchCase::CaseSensitive, ESearchDir::FromStart, 7, INDEX_NONE)
784 Вызывает RunTest(ABACADAB, a, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 8, INDEX_NONE)
785 Вызывает RunTest(ABACADAB, a, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 1, INDEX_NONE)
786 Вызывает RunTest(ABACADAB, a, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 0, INDEX_NONE)
788 Вызывает RunTest(ABACADAB, CAD, ESearchCase::CaseSensitive, ESearchDir::FromStart, 0, 3)
789 Вызывает RunTest(ABACADAB, CAD, ESearchCase::CaseSensitive, ESearchDir::FromStart, 3, 3)
790 Вызывает RunTest(ABACADAB, CAD, ESearchCase::CaseSensitive, ESearchDir::FromStart, 4, INDEX_NONE)
792 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::CaseSensitive, ESearchDir::FromStart, 0, 0)
793 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::CaseSensitive, ESearchDir::FromStart, 4, 4)
794 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 8, 7)
795 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 2, 1)
796 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 0, INDEX_NONE)
798 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::IgnoreCase, ESearchDir::FromStart, 0, 0)
799 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::IgnoreCase, ESearchDir::FromStart, 4, 4)
800 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::IgnoreCase, ESearchDir::FromEnd, 8, 7)
801 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::IgnoreCase, ESearchDir::FromEnd, 2, 1)
802 Вызывает RunTest(ABACADAB, EmptyString, ESearchCase::IgnoreCase, ESearchDir::FromEnd, 0, INDEX_NONE)
805 Объявляет — int32 Actual = FString(ABACADAB).Find(nullptr, ESearchCase::CaseSensitive, ESearchDir::FromStart, 0);
806 Если (Actual != INDEX_NONE)
808   Вызывает AddError(FString::Printf(TEXT("FString(\"ABACADAB\").Find(nullptr, 0, %d, %d, %d) returned Actual %d not equal to Expected -1"), (int32)ESearchCase::CaseSensitive, (int32)ESearchDir::FromStart, 0, Actual))
811 Записывает в Actual значение FString(ABACADAB).Find(nullptr, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 0)
812 Если (Actual != INDEX_NONE)
814   Вызывает AddError(FString::Printf(TEXT("FString(\"ABACADAB\").Find(nullptr, 0, %d, %d, %d) returned Actual %d not equal to Expected -1"), (int32)ESearchCase::CaseSensitive, (int32)ESearchDir::FromEnd, 0, Actual))
819 Записывает в Actual значение FString(ABACADAB).Find(nullptr, 0, ESearchCase::CaseSensitive, ESearchDir::FromStart, 0)
820 Если (Actual != 0)
822   Вызывает AddError(FString::Printf(TEXT("FString(\"ABACADAB\").Find(nullptr, 0, %d, %d, %d) returned Actual %d not equal to Expected 0"), (int32)ESearchCase::CaseSensitive, (int32)ESearchDir::FromStart, 0, Actual))
825 Записывает в Actual значение FString(ABACADAB).Find(nullptr, 0, ESearchCase::CaseSensitive, ESearchDir::FromEnd, 8)
826 Если (Actual != 7)
828   Вызывает AddError(FString::Printf(TEXT("FString(\"ABACADAB\").Find(nullptr, 0, %d, %d, %d) returned Actual %d not equal to Expected 7"), (int32)ESearchCase::CaseSensitive, (int32)ESearchDir::FromEnd, 0, Actual))
833 Возвращает true
```

<a id="sym-1189470"></a>

## FStringFindAndContainsTest::RunTest::__anon5622fec70702

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 661 · function

```
FStringFindAndContainsTest::RunTest::__anon5622fec70702(FStringView Search, FStringView Find, ESearchCase::Type SearchCase, ESearchDir::Type SearchDir, int32 StartPosition, int32 Expected)
```

Лямбда AST · строки 661–744

```
659 Захват лямбды — [this]
662 Объявляет — FString SearchStr(Search);
663 Объявляет — FString FindStr(Find);
664 Объявляет — bool bRunContainsTest = (SearchDir == ESearchDir::FromStart && StartPosition == 0) || (SearchDir == ESearchDir::FromEnd && StartPosition >= SearchStr.Len());
668 Объявляет — int32 Actual = SearchStr.Find(Find.GetData(), Find.Len(), SearchCase, SearchDir, StartPosition);
669 Если (Actual != Expected)
671   Вызывает AddError(FString::Printf(TEXT("FString(\"%s\").Find(\"%s\", %d, %d, %d, %d) returned Actual %d not equal to Expected %d"), *SearchStr, *FindStr, FindStr.Len(), (int32)SearchCase, (int32)SearchDir, StartPosition, Actual, Expected))
674 Если (bRunContainsTest)
676   Объявляет — bool ContainsExpected = Expected != INDEX_NONE;
677   Объявляет — bool ContainsActual = SearchStr.Contains(Find.GetData(), Find.Len(), SearchCase, SearchDir);
678   Если (ContainsActual != ContainsExpected)
680     Вызывает AddError(FString::Printf(TEXT("FString(\"%s\").Contains(\"%s\", %d, %d, %d) returned Actual %s not equal to Expected %s"), *SearchStr, *FindStr, FindStr.Len(), (int32)SearchCase, (int32)SearchDir, *LexToString(ContainsActual), *LexToString(ContainsExpected)))
687 Объявляет — int32 Actual = SearchStr.Find(Find, SearchCase, SearchDir, StartPosition);
688 Если (Actual != Expected)
690   Вызывает AddError(FString::Printf(TEXT("FString(\"%s\").Find(FStringView(\"%s\", %d), %d, %d, %d) returned Actual %d not equal to Expected %d"), *SearchStr, *FindStr, FindStr.Len(), (int32)SearchCase, (int32)SearchDir, StartPosition, Actual, Expected))
693 Если (bRunContainsTest)
695   Объявляет — bool ContainsExpected = Expected != INDEX_NONE;
696   Объявляет — bool ContainsActual = ContainsExpected;
697   Если (ContainsActual != ContainsExpected)
699     Вызывает AddError(FString::Printf(TEXT("FString(\"%s\").Contains(FStringView(\"%s\", %d), %d, %d) returned Actual %s not equal to Expected %s"), *SearchStr, *FindStr, FindStr.Len(), (int32)SearchCase, (int32)SearchDir, *LexToString(ContainsActual), *LexToString(ContainsExpected)))
707 Объявляет — int32 Actual = SearchStr.Find(*FindStr, SearchCase, SearchDir, StartPosition);
708 Если (Actual != Expected)
710   Вызывает AddError(FString::Printf(TEXT("FString(\"%s\").Find(TEXT(\"%s\"), %d, %d, %d) returned Actual %d not equal to Expected %d"), *SearchStr, *FindStr, (int32)SearchCase, (int32)SearchDir, StartPosition, Actual, Expected))
713 Если (bRunContainsTest)
715   Объявляет — bool ContainsExpected = Expected != INDEX_NONE;
716   Объявляет — bool ContainsActual = SearchStr.Contains(*FindStr, SearchCase, SearchDir);
717   Если (ContainsActual != ContainsExpected)
719     Вызывает AddError(FString::Printf(TEXT("FString(\"%s\").Contains(TEXT(\"%s\"), %d, %d) returned Actual %s not equal to Expected %s"), *SearchStr, *FindStr, (int32)SearchCase, (int32)SearchDir, *LexToString(ContainsActual), *LexToString(ContainsExpected)))
727 Объявляет — int32 Actual = SearchStr.Find(FindStr, SearchCase, SearchDir, StartPosition);
728 Если (Actual != Expected)
730   Вызывает AddError(FString::Printf(TEXT("FString(\"%s\").Find(FString(%d, \"%s\"), %d, %d, %d) returned Actual %d not equal to Expected %d"), *SearchStr, FindStr.Len(), *FindStr, (int32)SearchCase, (int32)SearchDir, StartPosition, Actual, Expected))
733 Если (bRunContainsTest)
735   Объявляет — bool ContainsExpected = Expected != INDEX_NONE;
736   Объявляет — bool ContainsActual = SearchStr.Contains(FindStr, SearchCase, SearchDir);
737   Если (ContainsActual != ContainsExpected)
739     Вызывает AddError(FString::Printf(TEXT("FString(\"%s\").Contains(FString(%d, \"%s\"), %d, %d) returned Actual %s not equal to Expected %s"), *SearchStr, FindStr.Len(), *FindStr, (int32)SearchCase, (int32)SearchDir, *LexToString(ContainsActual), *LexToString(ContainsExpected)))
```

<a id="sym-1189471"></a>

## FStringConstructWithSlackTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 837 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringConstructWithSlackTest,"System.Core.String.ConstructWithSlack",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringConstructWithSlackTest::RunTest(const FString & Parameters)
```

AST · строки 837–869

```
839 Объявляет — auto DoTest = [this](const TCHAR* Ptr, int32 ExtraSlack, const TArray<TCHAR>& Expected) { FString Str = FString::ConstructWithSlack(Ptr, ExtraSlack); const TArray<TCHAR>& StrArr = Str.GetCharArray(); int32 ActualSlack = StrArr.Max() - StrArr.Num(); bool bValidSlack = (ExtraSlack == 0 && *Ptr == TEXT('\0')) ? (ActualSlack == 0) : (ActualSlack >= ExtraSlack); if (StrArr != Expected || !bValidSlack) { AddError( FString::Printf( TEXT("FString::ConstructWithSlack(TEXT(\"%s\"), %d) failure: result '%s' (expected '%.*s'), slack '%d' (expected '%d')"), Ptr, ExtraSlack, *Str, Expected.Num(), Expected.GetData(), ActualSlack, ExtraSlack ) ); } };
863 Вызывает DoTest(TEXT("\0abc"), 0, {})
864 Вызывает DoTest(TEXT("\0abc"), 47, {})
865 Вызывает DoTest(TEXT("abc"), 0, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0') })
866 Вызывает DoTest(TEXT("abc"), 47, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0') })
868 Возвращает true
```

<a id="sym-1189472"></a>

## FStringConstructWithSlackTest::RunTest::__anon5622fec70802

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 840 · function

```
FStringConstructWithSlackTest::RunTest::__anon5622fec70802(const TCHAR* Ptr, int32 ExtraSlack, const TArray<TCHAR>& Expected)
```

Лямбда AST · строки 840–861

```
839 Захват лямбды — [this]
841 Объявляет — FString Str = FString::ConstructWithSlack(Ptr, ExtraSlack);
843 Объявляет — const TArray<TCHAR>& StrArr = Str.GetCharArray();
844 Объявляет — int32 ActualSlack = StrArr.Max() - StrArr.Num();
845 Объявляет — bool bValidSlack = (ExtraSlack == 0 && *Ptr == TEXT('\0')) ? (ActualSlack == 0) : (ActualSlack >= ExtraSlack);
846 Если (StrArr != Expected || !bValidSlack)
848   Вызывает AddError( FString::Printf( TEXT("FString::ConstructWithSlack(TEXT(\"%s\"), %d) failure: result '%s' (expected '%.*s'), slack '%d' (expected '%d')"), Ptr, ExtraSlack, *Str, Expected.Num(), Expected.GetData(), ActualSlack, ExtraSlack ) )
```

<a id="sym-1189473"></a>

## FStringConstructFromPtrSizeTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 872 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringConstructFromPtrSizeTest,"System.Core.String.ConstructFromPtrSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringConstructFromPtrSizeTest::RunTest(const FString & Parameters)
```

AST · строки 872–900

```
874 Объявляет — auto DoTest = [this](const TCHAR* Ptr, int32 Size, const TArray<TCHAR>& Expected) { FString Str = FString::ConstructFromPtrSize(Ptr, Size); const TArray<TCHAR>& StrArr = Str.GetCharArray(); if (StrArr != Expected) { AddError( FString::Printf( TEXT("FString::ConstructFromPtrSize(TEXT(\"%s\"), %d) failure: result '%s' (expected '%.*s')"), Ptr, Size, *Str, Expected.Num(), Expected.GetData()) ); } };
893 Вызывает DoTest(TEXT("\0abc"), 4, { TEXT('\0'), TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0') })
894 Вызывает DoTest(TEXT("abc\0def"), 3, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0') })
895 Вызывает DoTest(TEXT("abc\0def"), 4, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('\0') })
896 Вызывает DoTest(TEXT("abc\0def"), 7, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('d'), TEXT('e'), TEXT('f'), TEXT('\0') })
897 Вызывает DoTest(TEXT("abc\0def"), 8, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('d'), TEXT('e'), TEXT('f'), TEXT('\0'), TEXT('\0') })
899 Возвращает true
```

<a id="sym-1189474"></a>

## FStringConstructFromPtrSizeTest::RunTest::__anon5622fec70902

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 875 · function

```
FStringConstructFromPtrSizeTest::RunTest::__anon5622fec70902(const TCHAR* Ptr, int32 Size, const TArray<TCHAR>& Expected)
```

Лямбда AST · строки 875–891

```
874 Захват лямбды — [this]
876 Объявляет — FString Str = FString::ConstructFromPtrSize(Ptr, Size);
878 Объявляет — const TArray<TCHAR>& StrArr = Str.GetCharArray();
879 Если (StrArr != Expected)
881   Вызывает AddError( FString::Printf( TEXT("FString::ConstructFromPtrSize(TEXT(\"%s\"), %d) failure: result '%s' (expected '%.*s')"), Ptr, Size, *Str, Expected.Num(), Expected.GetData()) )
```

<a id="sym-1189475"></a>

## FStringConstructFromPtrSizeWithSlackTest::RunTest

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 903 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FStringConstructFromPtrSizeWithSlackTest,"System.Core.String.ConstructFromPtrSizeWithSlack",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FStringConstructFromPtrSizeWithSlackTest::RunTest(const FString & Parameters)
```

AST · строки 903–941

```
905 Объявляет — auto DoTest = [this](const TCHAR* Ptr, int32 Size, int32 ExtraSlack, const TArray<TCHAR>& Expected) { FString Str = FString::ConstructFromPtrSizeWithSlack(Ptr, Size, ExtraSlack); const TArray<TCHAR>& StrArr = Str.GetCharArray(); int32 ActualSlack = StrArr.Max() - StrArr.Num(); bool bValidSlack = (ActualSlack >= ExtraSlack); if (StrArr != Expected || !bValidSlack) { AddError( FString::Printf( TEXT("FString::ConstructFromPtrSizeWithSlack(TEXT(\"%s\"), %d) failure: result '%s' (expected '%.*s'), slack '%d' (expected '%d')"), Ptr, Size, *Str, Expected.Num(), Expected.GetData(), ActualSlack, ExtraSlack ) ); } };
929 Вызывает DoTest(TEXT("\0abc"), 4, 0, { TEXT('\0'), TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0') })
930 Вызывает DoTest(TEXT("\0abc"), 4, 47, { TEXT('\0'), TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0') })
931 Вызывает DoTest(TEXT("abc\0def"), 3, 0, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0') })
932 Вызывает DoTest(TEXT("abc\0def"), 3, 47, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0') })
933 Вызывает DoTest(TEXT("abc\0def"), 4, 0, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('\0') })
934 Вызывает DoTest(TEXT("abc\0def"), 4, 47, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('\0') })
935 Вызывает DoTest(TEXT("abc\0def"), 7, 0, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('d'), TEXT('e'), TEXT('f'), TEXT('\0') })
936 Вызывает DoTest(TEXT("abc\0def"), 7, 47, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('d'), TEXT('e'), TEXT('f'), TEXT('\0') })
937 Вызывает DoTest(TEXT("abc\0def"), 8, 0, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('d'), TEXT('e'), TEXT('f'), TEXT('\0'), TEXT('\0') })
938 Вызывает DoTest(TEXT("abc\0def"), 8, 47, { TEXT('a'), TEXT('b'), TEXT('c'), TEXT('\0'), TEXT('d'), TEXT('e'), TEXT('f'), TEXT('\0'), TEXT('\0') })
940 Возвращает true
```

<a id="sym-1189476"></a>

## FStringConstructFromPtrSizeWithSlackTest::RunTest::__anon5622fec70a02

Source/Runtime/Core/Private/Containers/StringTest.cpp, строка 906 · function

```
FStringConstructFromPtrSizeWithSlackTest::RunTest::__anon5622fec70a02(const TCHAR* Ptr, int32 Size, int32 ExtraSlack, const TArray<TCHAR>& Expected)
```

Лямбда AST · строки 906–927

```
905 Захват лямбды — [this]
907 Объявляет — FString Str = FString::ConstructFromPtrSizeWithSlack(Ptr, Size, ExtraSlack);
909 Объявляет — const TArray<TCHAR>& StrArr = Str.GetCharArray();
910 Объявляет — int32 ActualSlack = StrArr.Max() - StrArr.Num();
911 Объявляет — bool bValidSlack = (ActualSlack >= ExtraSlack);
912 Если (StrArr != Expected || !bValidSlack)
914   Вызывает AddError( FString::Printf( TEXT("FString::ConstructFromPtrSizeWithSlack(TEXT(\"%s\"), %d) failure: result '%s' (expected '%.*s'), slack '%d' (expected '%d')"), Ptr, Size, *Str, Expected.Num(), Expected.GetData(), ActualSlack, ExtraSlack ) )
```

<a id="sym-1189477"></a>

## FTSTicker::GetCoreTicker

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 8 · function

```
FTSTicker & FTSTicker::GetCoreTicker()
```

Границы Ctags · строки 8–12

```
10 Объявляет — static FTSTicker CoreTicker;
11 Возвращает CoreTicker
```

<a id="sym-1189478"></a>

## FTSTicker::AddTicker

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 14 · function

```
FTSTicker::FDelegateHandle FTSTicker::AddTicker(const FTickerDelegate & InDelegate,float InDelay)
```

AST · строки 14–22

```
16 Объявляет — FElementPtr NewElement{ new FElement{ CurrentTime.load(std::memory_order_relaxed) + InDelay, InDelay, InDelegate } };
17 Вызывает AutoRTFM::OnCommit([this, NewElement] { AddedElements.Enqueue(NewElement); })
21 Возвращает NewElement
```

<a id="sym-1189479"></a>

## FTSTicker::AddTicker::__anone3f74d520102

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 18 · function

```
FTSTicker::AddTicker::__anone3f74d520102
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [this, NewElement]
19 Вызывает AddedElements.Enqueue(NewElement)
```

<a id="sym-1189480"></a>

## FTSTicker::AddTicker

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 24 · function

```
FTSTicker::FDelegateHandle FTSTicker::AddTicker(const TCHAR * InName,float InDelay,TUniqueFunction<bool (float)> && InFunction)
```

AST · строки 24–32

```
26 Объявляет — FElementPtr NewElement{ new FElement{ CurrentTime.load(std::memory_order_relaxed) + InDelay, InDelay, MoveTemp(InFunction) } };
27 Вызывает AutoRTFM::OnCommit([this, NewElement] { AddedElements.Enqueue(NewElement); })
31 Возвращает NewElement
```

<a id="sym-1189481"></a>

## FTSTicker::AddTicker::__anone3f74d520202

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 28 · function

```
FTSTicker::AddTicker::__anone3f74d520202
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this, NewElement]
29 Вызывает AddedElements.Enqueue(NewElement)
```

<a id="sym-1189482"></a>

## GetThreadId

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 34 · function

```
uint32 GetThreadId(uint64 State)
```

AST · строки 34–37

```
36 Возвращает (uint32)(State >> 32)
```

<a id="sym-1189483"></a>

## FTSTicker::RemoveTicker

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 39 · function

```
void FTSTicker::RemoveTicker(FDelegateHandle Handle)
```

AST · строки 39–58

```
41 Вызывает AutoRTFM::OnCommit([Handle] { if (FElementPtr Element = Handle.Pin()) { // mark the element as removed and if it's being ticked atm, spin-wait until its execution is finished uint64 PrevState = Element->State.fetch_or(FElement::RemovedState, std::memory_order_acquire); // "acquire" to prevent potential // resource release after RemoveTicker() to be reordered before it uint32 ExecutingThreadId = GetThreadId(PrevState); while (ExecutingThreadId != 0 && // is being executed right now FPlatformTLS::GetCurrentThreadId() != ExecutingThreadId) // and is not removed from inside its execution { FPlatformProcess::Yield(); ExecutingThreadId = GetThreadId(Element->State.load(std::memory_order_relaxed)); } } })
```

<a id="sym-1189484"></a>

## FTSTicker::RemoveTicker::__anone3f74d520302

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 42 · function

```
FTSTicker::RemoveTicker::__anone3f74d520302
```

Лямбда AST · строки 42–57

```
41 Захват лямбды — [Handle]
43 Если (FElementPtr Element = Handle.Pin())
46   Объявляет — uint64 PrevState = Element->State.fetch_or(FElement::RemovedState, std::memory_order_acquire);
48   Объявляет — uint32 ExecutingThreadId = GetThreadId(PrevState);
50   Цикл с условием — while (ExecutingThreadId != 0 && // is being executed right now FPlatformTLS::GetCurrentThreadId() != ExecutingThreadId) // and is not removed from inside its execution
53     Вызывает FPlatformProcess::Yield()
54     Записывает в ExecutingThreadId значение GetThreadId(Element->State.load(std::memory_order_relaxed))
```

<a id="sym-1189485"></a>

## FTSTicker::Tick

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 60 · function

```
void FTSTicker::Tick(float DeltaTime)
```

AST с фрагментами · строки 60–144

```
62 Вызывает SCOPE_TIME_GUARD(TEXT("FTSTicker::Tick"))
64 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTicker_Tick)
66 Объявляет — const uint64 CurrentThreadId = ((uint64)FPlatformTLS::GetCurrentThreadId()) << 32;
69 Объявляет — auto PumpAddedElementsQueue = [this]() { while (TOptional<FElementPtr> AddedElement = AddedElements.Dequeue()) { uint64 State = AddedElement.GetValue()->State.load(std::memory_order_relaxed); checkf(GetThreadId(State) == 0, TEXT("Invalid state %" UINT64_FMT), State); if (State == FElement::DefaultState) { Elements.Add(MoveTemp(AddedElement.GetValue())); } } };
81 Вызывает PumpAddedElementsQueue()
83 Если (!Elements.Num())
85   Завершает вызов без значения
89 Вызывает CurrentTime.store(CurrentTime.load(std::memory_order_relaxed) + DeltaTime, std::memory_order_relaxed)
91 Объявляет — TArray<FElementPtr> TickedElements;
92 Объявляет — int32 ElementIdx = 0;
95 Тело цикла — do
97   Цикл — for (; ElementIdx < Elements.Num(); ++ElementIdx)
99     Объявляет — FElementPtr& Element = Elements[ElementIdx];
101     Объявляет — uint64 PrevState = Element->State.fetch_add(CurrentThreadId, std::memory_order_acquire);
102     Вызывает checkf(GetThreadId(PrevState) == 0, TEXT("Invalid state %" UINT64_FMT), PrevState)
103     Объявляет — auto ClearExecutionFlag = [CurrentThreadId](FElementPtr& Element) { return (uint8)(Element->State.fetch_sub(CurrentThreadId, std::memory_order_release) - CurrentThreadId); };
108     Если (PrevState == FElement::RemovedState)
110       Вызывает ClearExecutionFlag(Element)
111       Переходит к следующей итерации — continue;
114     Если (Element->FireTime > CurrentTime.load(std::memory_order_relaxed))
116       Вызывает ClearExecutionFlag(Element)
117       Вызывает TickedElements.Add(MoveTemp(Element))
118       Переходит к следующей итерации — continue;
121     Если (Element->Fire(DeltaTime))
123       Записывает в PrevState значение ClearExecutionFlag(Element)
124       Если (PrevState != FElement::RemovedState)
126         Вызывает checkf(PrevState == FElement::DefaultState, TEXT("Invalid state %" UINT64_FMT), PrevState)
127         Записывает в Element->FireTime значение CurrentTime.load(std::memory_order_relaxed) + Element->DelayTime
128         Вызывает TickedElements.Add(MoveTemp(Element))
131     Иначе
133       Записывает в PrevState значение ClearExecutionFlag(Element)
134       Вызывает checkf(PrevState == FElement::DefaultState || PrevState == FElement::RemovedState, TEXT("Invalid state %" UINT64_FMT), PrevState)
139   Вызывает PumpAddedElementsQueue()
95 Условие продолжения — (ElementIdx < Elements.Num())
142 Вызывает Elements.Reset()
143 Вызывает Exchange(TickedElements, Elements)
```

<a id="sym-1189486"></a>

## FTSTicker::Tick::__anone3f74d520402

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 69 · function

```
FTSTicker::Tick::__anone3f74d520402()
```

Лямбда AST с фрагментами · строки 69–79

```
69 Захват лямбды — [this]
70 Цикл с условием — while (TOptional<FElementPtr> AddedElement = AddedElements.Dequeue())
72   Объявляет — uint64 State = AddedElement.GetValue()->State.load(std::memory_order_relaxed);
73   Вызывает checkf(GetThreadId(State) == 0, TEXT("Invalid state %" UINT64_FMT), State)
74   Если (State == FElement::DefaultState)
76     Вызывает Elements.Add(MoveTemp(AddedElement.GetValue()))
```

<a id="sym-1189487"></a>

## FTSTicker::Tick::__anone3f74d520502

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 104 · function

```
FTSTicker::Tick::__anone3f74d520502(FElementPtr& Element)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [CurrentThreadId]
105 Возвращает (uint8)(Element->State.fetch_sub(CurrentThreadId, std::memory_order_release) - CurrentThreadId)
```

<a id="sym-1189488"></a>

## FTSTicker::Reset

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 146 · function

```
void FTSTicker::Reset()
```

AST · строки 146–153

```
148 Цикл с условием — while (AddedElements.Dequeue())
151 Записывает в CurrentTime значение 0.0
152 Вызывает Elements.Reset()
```

<a id="sym-1189489"></a>

## FTSTicker::FElement::FElement

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 155 · function

```
FTSTicker::FElement::FElement()
```

Границы Ctags · строки 155–158

```
158 Пустое тело функции.
```

<a id="sym-1189490"></a>

## __anone3f74d520602

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 165 · function

```
__anone3f74d520602(float DeltaTime)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [InDelegate]
166 Возвращает InDelegate.IsBound() && InDelegate.Execute(DeltaTime)
```

<a id="sym-1189491"></a>

## FTSTicker::FElement::FElement

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 160 · function

```
FTSTicker::FElement::FElement(double InFireTime,float InDelayTime,const FTickerDelegate & InDelegate)
```

Границы Ctags · строки 160–169

```
169 Пустое тело функции.
```

<a id="sym-1189492"></a>

## FTSTicker::FElement::FElement

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 171 · function

```
FTSTicker::FElement::FElement(double InFireTime,float InDelayTime,TUniqueFunction<bool (float)> && InFunction)
```

Границы Ctags · строки 171–175

```
175 Пустое тело функции.
```

<a id="sym-1189493"></a>

## FTSTicker::FElement::Fire

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 177 · function

```
bool FTSTicker::FElement::Fire(float DeltaTime)
```

Возвращает результат Function с аргументами DeltaTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177–180

```
179 Возвращает Function(DeltaTime)
```

<a id="sym-1189494"></a>

## FTSTickerObjectBase::FTSTickerObjectBase

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 182 · function

```
FTSTickerObjectBase::FTSTickerObjectBase(float InDelay,FTSTicker & InTicker)
```

AST · строки 182–187

```
185 Объявляет — FTickerDelegate TickDelegate = FTickerDelegate::CreateRaw(this, &FTSTickerObjectBase::Tick);
186 Записывает в TickHandle значение InTicker.AddTicker(TickDelegate, InDelay)
```

<a id="sym-1189495"></a>

## FTSTickerObjectBase::~FTSTickerObjectBase

Source/Runtime/Core/Private/Containers/Ticker.cpp, строка 189 · function

```
FTSTickerObjectBase::~FTSTickerObjectBase()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickHandle. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает FTSTicker::RemoveTicker(TickHandle)
```

<a id="sym-1189496"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Containers/Union.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogUnion)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1189497"></a>

## UE::VersePath::Private::FNullTerminal::FNullTerminal

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 14 · prototype

```
UE::VersePath::Private::FNullTerminal::FNullTerminal()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1189498"></a>

## UE::VersePath::Private::operator ==

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 17 · function

```
bool UE::VersePath::Private::operator ==(const TCHAR * Ch,FNullTerminal)
```

AST · строки 17–17

```
17 Возвращает *Ch == TEXT('\0')
```

<a id="sym-1189499"></a>

## UE::VersePath::Private::operator !=

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 18 · function

```
bool UE::VersePath::Private::operator !=(const TCHAR * Ch,FNullTerminal)
```

AST · строки 18–18

```
18 Возвращает *Ch != TEXT('\0')
```

<a id="sym-1189500"></a>

## UE::VersePath::Private::IsAlpha

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 20 · function

```
bool UE::VersePath::Private::IsAlpha(TCHAR Ch)
```

AST · строки 20–23

```
22 Возвращает Ch == '_' || (Ch >= 'A' && Ch <= 'Z') || (Ch >= 'a' && Ch <= 'z')
```

<a id="sym-1189501"></a>

## UE::VersePath::Private::IsNum

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 25 · function

```
bool UE::VersePath::Private::IsNum(TCHAR Ch)
```

AST · строки 25–28

```
27 Возвращает (Ch >= '0' && Ch <= '9')
```

<a id="sym-1189502"></a>

## UE::VersePath::Private::IsAlphaNum

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 30 · function

```
bool UE::VersePath::Private::IsAlphaNum(TCHAR Ch)
```

AST · строки 30–33

```
32 Возвращает IsAlpha(Ch) || IsNum(Ch)
```

<a id="sym-1189503"></a>

## UE::VersePath::Private::GetPathSection

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 36 · function

```
FStringView UE::VersePath::Private::GetPathSection(const TCHAR * Start,EndType End)
```

AST · строки 36–45

```
38 Объявляет — const TCHAR* Ptr = Start;
39 Цикл с условием — while ((Ptr != End) && (*Ptr != TEXT('/')))
41   Операция — ++Ptr
43 Объявляет — const int32 Len = int32(Ptr - Start);
44 Возвращает FStringView(Start, Len)
```

<a id="sym-1189504"></a>

## UE::VersePath::Private::MakeInvalidCharsMessage

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 47 · function

```
FText UE::VersePath::Private::MakeInvalidCharsMessage(const TSet<TCHAR> & InvalidChars,const FText & Owner)
```

AST · строки 47–92

```
49 Если (InvalidChars.IsEmpty())
51   Возвращает FText::GetEmpty()
54 Объявляет — bool bContainsWhitespace = false;
55 Объявляет — FString InvalidCharsNoWhitespace;
56 Вызывает InvalidCharsNoWhitespace.Reserve(InvalidChars.Num() * 2)
57 Перебор — for (TCHAR InvalidChar : InvalidChars)
59   Если (FChar::IsWhitespace(InvalidChar))
61     Записывает в bContainsWhitespace значение true
63   Иначе
65     Если (!InvalidCharsNoWhitespace.IsEmpty())
67       Вызывает InvalidCharsNoWhitespace.AppendChar(TEXT(' '))
69     Вызывает InvalidCharsNoWhitespace.AppendChar(InvalidChar)
73 Если (bContainsWhitespace && !InvalidCharsNoWhitespace.IsEmpty())
75   Возвращает FText::Format( LOCTEXT("ForbiddenWhitescapeAndChars", "{0} cannot contain whitespace characters or the following characters: {1}"), Owner, FText::AsCultureInvariant(MoveTemp(InvalidCharsNoWhitespace)))
81 Иначе
81   Если (bContainsWhitespace)
83     Возвращает FText::Format(LOCTEXT("ForbiddenWhitescape", "{0} cannot contain whitespace characters"), Owner)
85   Иначе
87     Возвращает FText::Format( LOCTEXT("ForbiddenChars", "{0} cannot contain the following characters: {1}"), Owner, FText::AsCultureInvariant(MoveTemp(InvalidCharsNoWhitespace)))
```

<a id="sym-1189505"></a>

## UE::VersePath::Private::ParseChar

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 95 · function

```
bool UE::VersePath::Private::ParseChar(TCHAR Ch,const TCHAR * & Ptr,EndType End)
```

AST · строки 95–105

```
97 Объявляет — const TCHAR* LocalPtr = Ptr;
98 Если (LocalPtr == End || *LocalPtr != Ch)
100   Возвращает false
103 Записывает в Ptr значение LocalPtr + 1
104 Возвращает true
```

<a id="sym-1189506"></a>

## UE::VersePath::Private::IsValidDomainLabelChar

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 107 · function

```
bool UE::VersePath::Private::IsValidDomainLabelChar(TCHAR Ch)
```

AST · строки 107–110

```
109 Возвращает Ch == TEXT('-') || Ch == TEXT('.') || IsAlphaNum(Ch)
```

<a id="sym-1189507"></a>

## UE::VersePath::Private::GetDomainLabelInvalidChars

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 113 · function

```
TSet<TCHAR> UE::VersePath::Private::GetDomainLabelInvalidChars(const TCHAR * Ptr,EndType End)
```

AST · строки 113–126

```
115 Объявляет — TSet<TCHAR> InvalidChars;
116 Цикл с условием — while (Ptr != End)
118   Объявляет — TCHAR Ch = *Ptr;
119   Если (!IsValidDomainLabelChar(Ch))
121     Вызывает InvalidChars.Add(Ch)
123   Операция — ++Ptr
125 Возвращает InvalidChars
```

<a id="sym-1189508"></a>

## UE::VersePath::Private::MakeDomainLabelInvalidCharsMessage

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 129 · function

```
FText UE::VersePath::Private::MakeDomainLabelInvalidCharsMessage(const TCHAR * Ptr,EndType End)
```

AST · строки 129–133

```
131 Объявляет — const TSet<TCHAR> InvalidChars = GetDomainLabelInvalidChars(Ptr, End);
132 Возвращает MakeInvalidCharsMessage(InvalidChars, LOCTEXT("DomainLabel", "Domain label"))
```

<a id="sym-1189509"></a>

## UE::VersePath::Private::ParseDomainLabel

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 136 · function

```
bool UE::VersePath::Private::ParseDomainLabel(const TCHAR * & Ptr,EndType End,FText * OutErrorMessage=nullptr)
```

AST · строки 136–194

```
138 Объявляет — const TCHAR* LocalPtr = Ptr;
139 Если (LocalPtr == End)
141   Если (OutErrorMessage)
143     Записывает в *OutErrorMessage значение LOCTEXT("LabelEmpty", "Domain label cannot be empty")
145   Возвращает false
148 Если (!IsAlphaNum(*LocalPtr))
150   Если (OutErrorMessage)
152     Объявляет — TCHAR Ch = *LocalPtr;
153     Если (Ch == TEXT('-'))
155       Записывает в *OutErrorMessage значение LOCTEXT("LabelStartWithDash", "Domain label cannot start with a dash")
157     Иначе
157       Если (Ch == TEXT('.'))
159         Записывает в *OutErrorMessage значение LOCTEXT("LabelStartWithDot", "Domain label cannot start with a dot")
161       Иначе
163         Записывает в *OutErrorMessage значение MakeDomainLabelInvalidCharsMessage(LocalPtr, End)
166   Возвращает false
169 Операция — ++LocalPtr
170 Цикл — for (;;)
172   Если (LocalPtr == End)
174     Выходит из ближайшего цикла или switch — break;
177   Объявляет — TCHAR Ch = *LocalPtr;
178   Если (IsValidDomainLabelChar(Ch))
180     Операция — ++LocalPtr
182   Иначе
184     Если (OutErrorMessage)
186       Записывает в *OutErrorMessage значение MakeDomainLabelInvalidCharsMessage(LocalPtr, End)
188     Возвращает false
192 Записывает в Ptr значение LocalPtr
193 Возвращает true
```

<a id="sym-1189510"></a>

## UE::VersePath::Private::GetIdentInvalidChars

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 197 · function

```
TSet<TCHAR> UE::VersePath::Private::GetIdentInvalidChars(const TCHAR * Ptr,EndType End)
```

AST · строки 197–210

```
199 Объявляет — TSet<TCHAR> InvalidChars;
200 Цикл с условием — while (Ptr != End)
202   Объявляет — TCHAR Ch = *Ptr;
203   Если (!IsAlphaNum(Ch))
205     Вызывает InvalidChars.Add(Ch)
207   Операция — ++Ptr
209 Возвращает InvalidChars
```

<a id="sym-1189511"></a>

## UE::VersePath::Private::MakeIdentInvalidCharsMessage

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 213 · function

```
FText UE::VersePath::Private::MakeIdentInvalidCharsMessage(const TCHAR * Ptr,EndType End,const FText & IdentTerm)
```

AST · строки 213–217

```
215 Объявляет — const TSet<TCHAR> InvalidChars = GetIdentInvalidChars(Ptr, End);
216 Возвращает MakeInvalidCharsMessage(InvalidChars, IdentTerm)
```

<a id="sym-1189512"></a>

## UE::VersePath::Private::ParseIdent

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 220 · function

```
bool UE::VersePath::Private::ParseIdent(const TCHAR * & Ptr,EndType End,FText * OutErrorMessage=nullptr,const FText * IdentTermReplacement=nullptr)
```

AST · строки 220–280

```
222 Объявляет — const FText& IdentTermToUse = IdentTermReplacement ? *IdentTermReplacement : IdentDefaultTerm;
224 Объявляет — auto EndReached = [End](const TCHAR* Ptr) { return Ptr == End; };
230 Объявляет — const TCHAR* LocalPtr = Ptr;
231 Если (EndReached(LocalPtr))
233   Если (OutErrorMessage)
235     Записывает в *OutErrorMessage значение FText::Format(LOCTEXT("IdentEmpty", "{0} cannot be empty"), IdentTermToUse)
237   Возвращает false
240 Если (!IsAlpha(*LocalPtr))
242   Если (OutErrorMessage)
244     Если (IsNum(*LocalPtr))
246       Записывает в *OutErrorMessage значение FText::Format(LOCTEXT("IdentStartWithNumber", "{0} cannot start with a number"), IdentTermToUse)
248     Иначе
250       Записывает в *OutErrorMessage значение MakeIdentInvalidCharsMessage(LocalPtr, End, IdentTermToUse)
253   Возвращает false
256 Операция — ++LocalPtr
257 Цикл — for (;;)
259   Если (EndReached(LocalPtr))
261     Выходит из ближайшего цикла или switch — break;
264   Если (IsAlphaNum(*LocalPtr))
266     Операция — ++LocalPtr
268   Иначе
270     Если (OutErrorMessage)
272       Записывает в *OutErrorMessage значение MakeIdentInvalidCharsMessage(LocalPtr, End, IdentTermToUse)
274     Возвращает false
278 Записывает в Ptr значение LocalPtr
279 Возвращает true
```

<a id="sym-1189513"></a>

## UE::VersePath::Private::ParseIdent::__anon86c12fa20102

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 226 · function

```
UE::VersePath::Private::ParseIdent::__anon86c12fa20102(const TCHAR* Ptr)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [End]
227 Возвращает Ptr == End
```

<a id="sym-1189514"></a>

## UE::VersePath::Private::MakeInvalidDomainErrorMessage

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 282 · function

```
void UE::VersePath::Private::MakeInvalidDomainErrorMessage(const FStringView Domain,FText & OutErrorMessage)
```

AST · строки 282–285

```
284 Записывает в OutErrorMessage значение FText::Format(LOCTEXT("InvalidDomain", "Invalid Verse domain \"{0}\" : {1}"), FText::FromStringView(Domain), OutErrorMessage)
```

<a id="sym-1189515"></a>

## UE::VersePath::Private::ParseDomain

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 288 · function

```
bool UE::VersePath::Private::ParseDomain(const TCHAR * & Ptr,EndType End,FText * OutErrorMessage=nullptr)
```

AST · строки 288–334

```
290 Объявляет — const TCHAR* DomainStart = Ptr;
293 Объявляет — const TCHAR* FirstLabelEnd = Ptr;
294 Цикл с условием — while (FirstLabelEnd != End && *FirstLabelEnd != TEXT('@'))
296   Операция — ++FirstLabelEnd
299 Если (!ParseDomainLabel(Ptr, FirstLabelEnd, OutErrorMessage))
301   Если (OutErrorMessage)
303     Объявляет — const FStringView Domain = GetPathSection(DomainStart, End);
304     Если (!Domain.IsEmpty())
306       Вызывает MakeInvalidDomainErrorMessage(Domain, *OutErrorMessage)
308     Иначе
310       Записывает в *OutErrorMessage значение LOCTEXT("EmptyDomain", "Verse domain cannot be empty")
313   Возвращает false
317 Если (ParseChar('@', Ptr, End))
319   Если (!ParseDomainLabel(Ptr, End, OutErrorMessage))
321     Если (OutErrorMessage)
323       Объявляет — const FStringView Domain = GetPathSection(DomainStart, End);
324       Если (ensure(!Domain.IsEmpty()))
326         Вызывает MakeInvalidDomainErrorMessage(Domain, *OutErrorMessage)
329     Возвращает false
333 Возвращает true
```

<a id="sym-1189516"></a>

## UE::VersePath::Private::ParseSubpath

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 337 · function

```
bool UE::VersePath::Private::ParseSubpath(const TCHAR * & Ptr,EndType End,FText * OutErrorMessage=nullptr)
```

AST · строки 337–368

```
339 Цикл — for (;;)
341   Объявляет — const TCHAR* IdentStart = Ptr;
342   Объявляет — const FStringView PathSection = GetPathSection(IdentStart, End);
343   Если (!ParseIdent(Ptr, IdentStart + PathSection.Len(), OutErrorMessage))
345     Если (OutErrorMessage)
347       Если (!PathSection.IsEmpty())
349         Записывает в *OutErrorMessage значение FText::Format(LOCTEXT("InvalidIdentifierInSubPath", "Invalid subpath \"{0}\" : {1}"), FText::FromStringView(PathSection), *OutErrorMessage)
351       Иначе
351         Если (IdentStart == End)
353           Записывает в *OutErrorMessage значение LOCTEXT("EndWithSlash", "Verse path cannot end with a slash")
355         Иначе
357           Записывает в *OutErrorMessage значение LOCTEXT("ConsecutiveSlashes", "Verse path cannot have consecutive slashes")
360     Возвращает false
363   Если (!ParseChar('/', Ptr, End))
365     Возвращает true
```

<a id="sym-1189517"></a>

## UE::VersePath::Private::ParsePath

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 371 · function

```
bool UE::VersePath::Private::ParsePath(const TCHAR * & Ptr,EndType End,FText * OutErrorMessage=nullptr)
```

AST · строки 371–397

```
373 Если (!ParseChar('/', Ptr, End))
375   Если (OutErrorMessage)
377     Записывает в *OutErrorMessage значение LOCTEXT("StartWithSlash", "Verse path must start with a slash")
379   Возвращает false
382 Объявляет — const FStringView Domain = GetPathSection(Ptr, End);
383 Если (!ParseDomain(Ptr, Ptr + Domain.Len(), OutErrorMessage))
385   Возвращает false
388 Если (ParseChar('/', Ptr, End))
390   Если (!ParseSubpath(Ptr, End, OutErrorMessage))
392     Возвращает false
396 Возвращает true
```

<a id="sym-1189518"></a>

## UE::VersePath::Private::IsValidVersePath

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 400 · function

```
bool UE::VersePath::Private::IsValidVersePath(const TCHAR * Ptr,EndType End,FText * OutErrorMessage=nullptr)
```

AST · строки 400–405

```
402 Объявляет — const bool bResult = UE::VersePath::Private::ParsePath(Ptr, End, OutErrorMessage);
404 Возвращает bResult && Ptr == End
```

<a id="sym-1189519"></a>

## UE::VersePath::Private::IsValidDomain

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 408 · function

```
bool UE::VersePath::Private::IsValidDomain(const TCHAR * Ptr,EndType End,FText * OutErrorMessage=nullptr)
```

AST · строки 408–413

```
410 Объявляет — const bool bResult = UE::VersePath::Private::ParseDomain(Ptr, End, OutErrorMessage);
412 Возвращает bResult && Ptr == End
```

<a id="sym-1189520"></a>

## UE::VersePath::Private::IsValidSubpath

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 416 · function

```
bool UE::VersePath::Private::IsValidSubpath(const TCHAR * Ptr,EndType End,FText * OutErrorMessage=nullptr)
```

AST · строки 416–421

```
418 Объявляет — const bool bResult = UE::VersePath::Private::ParseSubpath(Ptr, End, OutErrorMessage);
420 Возвращает bResult && Ptr == End
```

<a id="sym-1189521"></a>

## UE::VersePath::Private::IsValidIdent

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 424 · function

```
bool UE::VersePath::Private::IsValidIdent(const TCHAR * Ptr,EndType End,FText * OutErrorMessage=nullptr,const FText * IdentTermReplacement=nullptr)
```

AST · строки 424–429

```
426 Объявляет — const bool bResult = UE::VersePath::Private::ParseIdent(Ptr, End, OutErrorMessage, IdentTermReplacement);
428 Возвращает bResult && Ptr == End
```

<a id="sym-1189522"></a>

## UE::VersePath::Private::NormalizeDomainCase

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 432 · function

```
void UE::VersePath::Private::NormalizeDomainCase(TCHAR * Path,EndType End)
```

AST · строки 432–453

```
434 Вызывает checkSlow(IsValidVersePath(Path, End))
435 Операция — ++Path
438 Цикл — for (;;)
440   Если (Path == End)
442     Завершает вызов без значения
445   Объявляет — TCHAR Ch = *Path;
446   Если (Ch == '/')
448     Завершает вызов без значения
451   Записывает в *Path++ значение FChar::ToLower(Ch)
```

<a id="sym-1189523"></a>

## UE::Core::FVersePath::IsBaseOf

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 456 · function

```
bool UE::Core::FVersePath::IsBaseOf(const FVersePath & Other,FStringView * OutLeafPath) const
```

Границы Ctags · строки 456–475

```
458 Если (!PathString.IsEmpty() && Other.PathString.StartsWith(PathString, ESearchCase::CaseSensitive))
460   Если (PathString.Len() == Other.PathString.Len() || Other.PathString[PathString.Len()] == TEXT('/'))
462     Если (OutLeafPath != nullptr)
464       Записывает в *OutLeafPath значение FStringView(Other.PathString).RightChop(PathString.Len() + 1)
466     Возвращает true
470 Если (OutLeafPath != nullptr)
472   Вызывает OutLeafPath->Reset()
474 Возвращает false
```

<a id="sym-1189524"></a>

## UE::Core::FVersePath::IsValidFullPath

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 477 · function

```
bool UE::Core::FVersePath::IsValidFullPath(const TCHAR * String,FText * OutErrorMessage)
```

Возвращает результат UE::VersePath::Private::IsValidVersePath с аргументами String, UE::VersePath::Private::FNullTerminal{}, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 477–480

```
479 Возвращает UE::VersePath::Private::IsValidVersePath(String, UE::VersePath::Private::FNullTerminal{}, OutErrorMessage)
```

<a id="sym-1189525"></a>

## UE::Core::FVersePath::IsValidFullPath

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 482 · function

```
bool UE::Core::FVersePath::IsValidFullPath(const TCHAR * String,int32 Len,FText * OutErrorMessage)
```

Возвращает результат UE::VersePath::Private::IsValidVersePath с аргументами String, String + Len, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 482–485

```
484 Возвращает UE::VersePath::Private::IsValidVersePath(String, String + Len, OutErrorMessage)
```

<a id="sym-1189526"></a>

## UE::Core::FVersePath::IsValidDomain

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 487 · function

```
bool UE::Core::FVersePath::IsValidDomain(const TCHAR * String,FText * OutErrorMessage)
```

Возвращает результат UE::VersePath::Private::IsValidDomain с аргументами String, UE::VersePath::Private::FNullTerminal{}, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 487–490

```
489 Возвращает UE::VersePath::Private::IsValidDomain(String, UE::VersePath::Private::FNullTerminal{}, OutErrorMessage)
```

<a id="sym-1189527"></a>

## UE::Core::FVersePath::IsValidDomain

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 492 · function

```
bool UE::Core::FVersePath::IsValidDomain(const TCHAR * String,int32 Len,FText * OutErrorMessage)
```

Возвращает результат UE::VersePath::Private::IsValidDomain с аргументами String, String + Len, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 492–495

```
494 Возвращает UE::VersePath::Private::IsValidDomain(String, String + Len, OutErrorMessage)
```

<a id="sym-1189528"></a>

## UE::Core::FVersePath::IsValidSubpath

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 497 · function

```
bool UE::Core::FVersePath::IsValidSubpath(const TCHAR * String,FText * OutErrorMessage)
```

Возвращает результат UE::VersePath::Private::IsValidSubpath с аргументами String, UE::VersePath::Private::FNullTerminal{}, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 497–500

```
499 Возвращает UE::VersePath::Private::IsValidSubpath(String, UE::VersePath::Private::FNullTerminal{}, OutErrorMessage)
```

<a id="sym-1189529"></a>

## UE::Core::FVersePath::IsValidSubpath

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 502 · function

```
bool UE::Core::FVersePath::IsValidSubpath(const TCHAR * String,int32 Len,FText * OutErrorMessage)
```

Возвращает результат UE::VersePath::Private::IsValidSubpath с аргументами String, String + Len, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 502–505

```
504 Возвращает UE::VersePath::Private::IsValidSubpath(String, String + Len, OutErrorMessage)
```

<a id="sym-1189530"></a>

## UE::Core::FVersePath::IsValidIdent

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 507 · function

```
bool UE::Core::FVersePath::IsValidIdent(const TCHAR * String,FText * OutErrorMessage,const FText * IdentTermReplacement)
```

Возвращает результат UE::VersePath::Private::IsValidIdent с аргументами String, UE::VersePath::Private::FNullTerminal{}, OutErrorMessage, IdentTermReplacement. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 507–510

```
509 Возвращает UE::VersePath::Private::IsValidIdent(String, UE::VersePath::Private::FNullTerminal{}, OutErrorMessage, IdentTermReplacement)
```

<a id="sym-1189531"></a>

## UE::Core::FVersePath::IsValidIdent

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 512 · function

```
bool UE::Core::FVersePath::IsValidIdent(const TCHAR * String,int32 Len,FText * OutErrorMessage,const FText * IdentTermReplacement)
```

Границы Ctags · строки 512–519

```
514 Если (OutErrorMessage)
516   Записывает в *OutErrorMessage значение FText::GetEmpty()
518 Возвращает UE::VersePath::Private::IsValidIdent(String, String + Len, OutErrorMessage, IdentTermReplacement)
```

<a id="sym-1189532"></a>

## UE::Core::FVersePath::TryMake

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 521 · function

```
bool UE::Core::FVersePath::TryMake(FVersePath & OutPath,const FString & Path,FText * OutErrorMessage)
```

Границы Ctags · строки 521–532

```
523 Если (!IsValidFullPath(*Path, OutErrorMessage))
525   Возвращает false
528 Записывает в OutPath.PathString значение Path
529 Объявляет — TCHAR* OutPathPtr = OutPath.PathString.GetCharArray().GetData();
530 Вызывает UE::VersePath::Private::NormalizeDomainCase(OutPathPtr, OutPathPtr + OutPath.PathString.Len())
531 Возвращает true
```

<a id="sym-1189533"></a>

## UE::Core::FVersePath::TryMake

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 534 · function

```
bool UE::Core::FVersePath::TryMake(FVersePath & OutPath,FString && Path,FText * OutErrorMessage)
```

Границы Ctags · строки 534–545

```
536 Если (!IsValidFullPath(*Path, OutErrorMessage))
538   Возвращает false
541 Записывает в OutPath.PathString значение MoveTemp(Path)
542 Объявляет — TCHAR* OutPathPtr = OutPath.PathString.GetCharArray().GetData();
543 Вызывает UE::VersePath::Private::NormalizeDomainCase(OutPathPtr, OutPathPtr + OutPath.PathString.Len())
544 Возвращает true
```

<a id="sym-1189534"></a>

## UE::Core::MakeValidVerseIdentifier

Source/Runtime/Core/Private/Containers/VersePath.cpp, строка 547 · function

```
FString UE::Core::MakeValidVerseIdentifier(FStringView Str)
```

Границы Ctags · строки 547–581

```
549 Объявляет — FString Ident;
550 Вызывает Ident.Reserve(Str.Len() + 1)
552 Объявляет — bool bIsLastCharWhitespace = false;
553 Перебор — for (TCHAR Char : Str)
555   Если (UE::VersePath::Private::IsAlphaNum(Char))
557     Если (Ident.IsEmpty() && UE::VersePath::Private::IsNum(Char))
559       Вызывает Ident.AppendChar(TEXT('_'))
561     Вызывает Ident.AppendChar(Char)
562     Записывает в bIsLastCharWhitespace значение false
564   Иначе
564     Если (FChar::IsWhitespace(Char) && !Ident.IsEmpty() && Ident[Ident.Len() - 1] != TEXT('_'))
566       Вызывает Ident.AppendChar(TEXT('_'))
567       Записывает в bIsLastCharWhitespace значение true
571 Если (Ident.IsEmpty())
573   Вызывает Ident.AppendChar(TEXT('_'))
575 Иначе
575   Если (bIsLastCharWhitespace && Ident.Len() > 1)
577     Вызывает Ident.RemoveFromEnd(TEXT("_"))
580 Возвращает Ident
```

<a id="sym-1189535"></a>

## GetTypeHash

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 19 · prototype

```
CHECK (==GetTypeHash (B)) GetTypeHash(A)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 710](symbols-1236.md#sym-1235085)

<a id="sym-1189536"></a>

## GetTypeHash

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 24 · prototype

```
CHECK (!=GetTypeHash (B)) GetTypeHash(A)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 710](symbols-1236.md#sym-1235085)

<a id="sym-1189537"></a>

## GetTypeHash

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 29 · prototype

```
CHECK (==GetTypeHash (B)) GetTypeHash(A)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 710](symbols-1236.md#sym-1235085)

<a id="sym-1189538"></a>

## GetTypeHash

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 34 · prototype

```
CHECK (==GetTypeHash (B)) GetTypeHash(A)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 710](symbols-1236.md#sym-1235085)

<a id="sym-1189539"></a>

## GetTypeHash

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 39 · prototype

```
CHECK (!=GetTypeHash (B)) GetTypeHash(A)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 710](symbols-1236.md#sym-1235085)

<a id="sym-1189540"></a>

## GetTypeHash

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 44 · prototype

```
CHECK (!=GetTypeHash (B)) GetTypeHash(A)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 710](symbols-1236.md#sym-1235085)

<a id="sym-1189541"></a>

## __anon1f35fcf50102

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 93 · function

```
__anon1f35fcf50102(const TCHAR* S, const TCHAR* Contains = nullptr)
```

Лямбда AST · строки 93–102

```
92 Захват лямбды — []
94 Объявляет — FText Err;
95 Объявляет — bool bOk = FVersePath::TryMake(*new UE::Core::FVersePath(), S, &Err);
96 Вызывает CHECK_FALSE(bOk)
97 Вызывает CHECK(!Err.IsEmpty())
98 Если (Contains)
100   Вызывает CHECK(Err.BuildSourceString().Contains(Contains))
```

<a id="sym-1189542"></a>

## __anon1f35fcf50202

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 105 · function

```
__anon1f35fcf50202(const TCHAR* S)
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — []
106 Объявляет — FText Err;
107 Объявляет — UE::Core::FVersePath P;
108 Вызывает CHECK(FVersePath::TryMake(P, S, &Err))
109 Вызывает CHECK(Err.IsEmpty())
```

<a id="sym-1189543"></a>

## CHECK

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 153 · prototype

```
CHECK(FVersePath::IsValidDomain (TEXT ("user@domain.com"),& Err))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1189544"></a>

## CHECK_FALSE

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 156 · prototype

```
CHECK_FALSE(FVersePath::IsValidDomain (TEXT ("-bad"),& Err))
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1189545"></a>

## CHECK

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 173 · prototype

```
CHECK(FVersePath::IsValidSubpath (TEXT ("Foo/Bar"),& Err))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1189546"></a>

## CHECK_FALSE

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 176 · prototype

```
CHECK_FALSE(FVersePath::IsValidSubpath (TEXT (""),& Err))
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1189547"></a>

## CHECK_FALSE

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 177 · prototype

```
CHECK_FALSE(FVersePath::IsValidSubpath (TEXT ("Foo/"),& Err))
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1189548"></a>

## CHECK_FALSE

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 178 · prototype

```
CHECK_FALSE(FVersePath::IsValidSubpath (TEXT ("Foo//Bar"),& Err))
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1189549"></a>

## CHECK

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 184 · prototype

```
CHECK(FVersePath::IsValidIdent (TEXT ("_Good1"),& Err))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1189550"></a>

## CHECK_FALSE

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 187 · prototype

```
CHECK_FALSE(FVersePath::IsValidIdent (TEXT ("1Bad"),& Err))
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1189551"></a>

## CHECK_FALSE

Source/Runtime/Core/Private/Containers/VersePathTests.cpp, строка 188 · prototype

```
CHECK_FALSE(FVersePath::IsValidIdent (TEXT ("Bad-Char"),& Err))
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1189552"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Delegates/DelegateBase.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDelegates,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1189553"></a>

## GMulticastDelegateTrackerData

Source/Runtime/Core/Private/Delegates/DelegateBase.cpp, строка 23 · function

```
FMulticastDelegateTrackerData & GMulticastDelegateTrackerData()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static FMulticastDelegateTrackerData StaticData;
26 Возвращает StaticData
```

<a id="sym-1189554"></a>

## FMulticastDelegateTracker::RegisterDelegateInstance

Source/Runtime/Core/Private/Delegates/DelegateBase.cpp, строка 36 · function

```
void FMulticastDelegateTracker::RegisterDelegateInstance(FDelegateHandle DelegateHandle,FName ModuleName,FName CallingFunctionName)
```

AST · строки 36–48

```
38 Если (ModuleName != NAME_None && GEnableDelegateLifetimeChecks)
40   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RegisterDelegateInstance)
42   Объявляет — FMulticastDelegateTrackerData& TrackerData = GMulticastDelegateTrackerData();
44   Объявляет — UE::TScopeLock Lock(TrackerData.LiveRegistrationsPerModuleLock);
45   Объявляет — FDelegatesRegistrationsToCallingFunctions& MulticastRegistrations = TrackerData.LiveRegistrationsPerModule.FindOrAdd(ModuleName);
46   Вызывает MulticastRegistrations.Add(DelegateHandle, CallingFunctionName)
```

<a id="sym-1189555"></a>

## FMulticastDelegateTracker::UnregisterDelegateInstance

Source/Runtime/Core/Private/Delegates/DelegateBase.cpp, строка 50 · function

```
void FMulticastDelegateTracker::UnregisterDelegateInstance(FDelegateHandle DelegateHandle)
```

AST · строки 50–58

```
52 Если (GEnableDelegateLifetimeChecks)
54   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnregisterDelegateInstance)
56   Вызывает GMulticastDelegateTrackerData().UnregisteredDelegates.Enqueue(DelegateHandle)
```

<a id="sym-1189556"></a>

## RemoveDestroyedMulticastsFromLiveSet

Source/Runtime/Core/Private/Delegates/DelegateBase.cpp, строка 60 · function

```
void RemoveDestroyedMulticastsFromLiveSet()
```

AST · строки 60–80

```
62 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveDestroyedMulticastsFromLiveSet)
64 Объявляет — FMulticastDelegateTrackerData& TrackerData = GMulticastDelegateTrackerData();
65 Объявляет — UE::TScopeLock Lock(TrackerData.LiveRegistrationsPerModuleLock);
67 Объявляет — FDelegateHandle DelegateRegistrationToRemove;
68 Цикл с условием — while (TrackerData.UnregisteredDelegates.Dequeue(DelegateRegistrationToRemove))
70   Перебор — for (TPair<FName, FDelegatesRegistrationsToCallingFunctions>& ModuleAndRegistrations : TrackerData.LiveRegistrationsPerModule)
72     Если (FName* FoundFunctionName = ModuleAndRegistrations.Value.Find(DelegateRegistrationToRemove))
74       Вызывает UE_LOGF(LogDelegates, Verbose, "unregistered from %ls: %ls", *ModuleAndRegistrations.Key.ToString(), *FoundFunctionName->ToString())
75       Вызывает ModuleAndRegistrations.Value.Remove(DelegateRegistrationToRemove)
76       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1189557"></a>

## FMulticastDelegateTracker::CheckForStaleDelegatesInModules

Source/Runtime/Core/Private/Delegates/DelegateBase.cpp, строка 82 · function

```
void FMulticastDelegateTracker::CheckForStaleDelegatesInModules(TConstArrayView<FName> ModuleNames)
```

AST · строки 82–128

```
84 Если (GEnableDelegateLifetimeChecks)
86   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CheckForStaleDelegatesInModules)
88   Вызывает RemoveDestroyedMulticastsFromLiveSet()
90   Объявляет — FMulticastDelegateTrackerData& TrackerData = GMulticastDelegateTrackerData();
91   Объявляет — UE::TScopeLock Lock(TrackerData.LiveRegistrationsPerModuleLock);
94   Перебор — for (FName ModuleName : ModuleNames)
96     Если (FDelegatesRegistrationsToCallingFunctions* Registrations = TrackerData.LiveRegistrationsPerModule.Find(ModuleName))
98       Перебор — for (const TPair<FDelegateHandle, FName>& DelegateRegistration : *Registrations)
100         Объявляет — const FString ReportedMessage = FString::Printf(TEXT("stale delegate in %s: %s"), *ModuleName.ToString(), *DelegateRegistration.Value.ToString());
101         Вызывает UE_LOGF(LogDelegates, Error, "%ls", *ReportedMessage)
102         Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *ReportedMessage)
108   Перебор — for (FName ModuleName : ModuleNames)
110     Вызывает TrackerData.LiveRegistrationsPerModule.Remove(ModuleName)
113   Ветка препроцессора — #if !UE_BUILD_SHIPPING
115     Объявляет — int32 TrackedDelegateInstances = 0;
116     Объявляет — size_t AllocatedSize = TrackerData.LiveRegistrationsPerModule.GetAllocatedSize();
117     Перебор — for (const TPair<FName, FDelegatesRegistrationsToCallingFunctions>& ModuleAndRegistrations : TrackerData.LiveRegistrationsPerModule)
119       Обновляет AllocatedSize операцией += с ModuleAndRegistrations.Value.GetAllocatedSize()
120       Обновляет TrackedDelegateInstances операцией += с ModuleAndRegistrations.Value.Num()
123     Вызывает UE_LOGF(LogDelegates, Verbose, "CheckForStaleDelegatesInModules: %d modules, %d tracked registrations, %dKB used for tracking", TrackerData.LiveRegistrationsPerModule.Num(), TrackedDelegateInstances, AllocatedSize / 1024)
```

<a id="sym-1189558"></a>

## UE::Core::Private::DelegateAllocate

Source/Runtime/Core/Private/Delegates/DelegateBase.cpp, строка 132 · function

```
void * UE::Core::Private::DelegateAllocate(size_t Size,FDelegateAllocation & Allocation)
```

Границы Ctags · строки 132–142

```
134 Объявляет — int32 NewDelegateSize = FMath::DivideAndRoundUp((int32)Size, (int32)sizeof(FAlignedInlineDelegateType));
135 Если (Allocation.DelegateSize != NewDelegateSize)
137   Вызывает Allocation.DelegateAllocator.ResizeAllocation(0, NewDelegateSize, sizeof(FAlignedInlineDelegateType))
138   Записывает в Allocation.DelegateSize значение NewDelegateSize
141 Возвращает Allocation.DelegateAllocator.GetAllocation()
```

<a id="sym-1189559"></a>

## FDelegateHandle::GenerateNewID

Source/Runtime/Core/Private/Delegates/DelegateHandle.cpp, строка 13 · function

```
uint64 FDelegateHandle::GenerateNewID()
```

AST с фрагментами · строки 13–31

```
16 Объявляет — uint64 Result = 0;
18 Операция — UE_AUTORTFM_OPEN { Result = ++UE::Delegates::Private::GNextID
23 Если (Result == 0)
26   Записывает в Result значение ++UE::Delegates::Private::GNextID
```

<a id="sym-1189560"></a>

## UE::Core::Private::OnInvalidConcurrentLinearArrayAllocatorNum

Source/Runtime/Core/Private/Experimental/ConcurrentLinearAllocator.cpp, строка 6 · function

```
FORCENOINLINE void UE::Core::Private::OnInvalidConcurrentLinearArrayAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Границы Ctags с фрагментами · строки 6–10

```
8 Вызывает UE_LOG(LogCore, Fatal, TEXT("Trying to resize TConcurrentLinearArrayAllocator to an invalid size of %d with element size %" SIZE_T_FMT), NewNum, NumBytesPerElement)
9 Цикл — for (;;)
9   Операция — ;
```

<a id="sym-1189561"></a>

## FHazardPointerCollection::~FHazardPointerCollection

Source/Runtime/Core/Private/Experimental/Containers/HazardPointer.cpp, строка 9 · function

```
FHazardPointerCollection::~FHazardPointerCollection()
```

AST · строки 9–21

```
11 Перебор — for (FTlsData* Deleters : AllTlsVariables)
13   Операция — delete Deleters
15 Вызывает FPlatformTLS::FreeTlsSlot(CollectablesTlsSlot)
17 Перебор — for (FHazardRecordChunk* Block : HazardRecordBlocks)
19   Операция — delete Block
```

<a id="sym-1189562"></a>

## FHazardPointerCollection::Grow

Source/Runtime/Core/Private/Experimental/Containers/HazardPointer.cpp, строка 24 · function

```
FHazardPointerCollection::FHazardRecord * FHazardPointerCollection::Grow()
```

AST с фрагментами · строки 24–48

```
26 Объявляет — uint32 TotalNumBeforeLock = TotalNumHazardRecords;
28 Объявляет — UE::TUniqueLock Lock(HazardRecordBlocksCS);
29 Если (TotalNumHazardRecords != TotalNumBeforeLock)
31   Возвращает Acquire<Cached>()
34 Объявляет — FHazardRecordChunk* lst = &Head;
35 Цикл с условием — while (lst->Next.load(std::memory_order_relaxed) != nullptr)
37   Записывает в lst значение lst->Next
39 Объявляет — FHazardRecordChunk* p = new FHazardRecordChunk();
40 Вызывает p->Records[0].Retire()
41 Вызывает check(lst->Next.load(std::memory_order_acquire) == nullptr) lst->Next.store(p, std::memory_order_release)
43 Обновляет TotalNumHazardRecords операцией += с HazardChunkSize
45 Вызывает HazardRecordBlocks.Add(p)
46 Вызывает checkSlow(p->Records[0].GetHazard() == nullptr)
47 Возвращает &p->Records[0]
```

<a id="sym-1189563"></a>

## FHazardPointerCollection::Grow

Source/Runtime/Core/Private/Experimental/Containers/HazardPointer.cpp, строка 49 · prototype

```
FHazardPointerCollection::FHazardRecord * FHazardPointerCollection::Grow()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189562)

<a id="sym-1189564"></a>

## FHazardPointerCollection::Grow

Source/Runtime/Core/Private/Experimental/Containers/HazardPointer.cpp, строка 50 · prototype

```
FHazardPointerCollection::FHazardRecord * FHazardPointerCollection::Grow()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189562)

<a id="sym-1189565"></a>

## FHazardPointerCollection::Delete

Source/Runtime/Core/Private/Experimental/Containers/HazardPointer.cpp, строка 52 · function

```
void FHazardPointerCollection::Delete(const HazardPointer_Impl::FHazardDeleter & Ptr,int32 CollectLimit)
```

AST · строки 52–76

```
54 Объявляет — FTlsData* Collectables = (FTlsData*)FPlatformTLS::GetTlsValue(CollectablesTlsSlot);
55 Если (Collectables == nullptr)
57   Объявляет — UE::TUniqueLock Lock(AllTlsVariablesCS);
58   Записывает в Collectables значение new FTlsData()
59   Вызывает AllTlsVariables.Add(Collectables)
60   Вызывает FPlatformTLS::SetTlsValue(CollectablesTlsSlot, Collectables)
62 Вызывает checkSlow(!Collectables->ReclamationList.Contains(Ptr))
65 Вызывает Collectables->ReclamationList.Add(Ptr)
68 Объявляет — const double CurrentTime = FAppTime::GetApproximateCurrentTime();
69 Объявляет — const bool TimeLimit = (CurrentTime - Collectables->TimeOfLastCollection) > 1.0;
70 Объявляет — const int32 DeleteMetric = CollectLimit <= 0 ? ((5 * TotalNumHazardRecords) / 4) : CollectLimit;
71 Если (TimeLimit || Collectables->ReclamationList.Num() >= DeleteMetric)
73   Записывает в Collectables->TimeOfLastCollection значение CurrentTime
74   Вызывает Collect(Collectables->ReclamationList)
```

<a id="sym-1189566"></a>

## BinarySearch

Source/Runtime/Core/Private/Experimental/Containers/HazardPointer.cpp, строка 78 · function

```
uint32 BinarySearch(const TArray<void *,TInlineAllocator<64>> & Hazards,void * Pointer)
```

AST · строки 78–107

```
80 Объявляет — int32 Index = 0;
81 Объявляет — int32 Size = Hazards.Num();
84 Цикл с условием — while (Size > 32)
86   Объявляет — const int32 LeftoverSize = Size % 2;
87   Записывает в Size значение Size / 2
89   Объявляет — const int32 CheckIndex = Index + Size;
90   Объявляет — const int32 IndexIfLess = CheckIndex + LeftoverSize;
92   Записывает в Index значение Hazards[CheckIndex] < Pointer ? IndexIfLess : Index
96 Объявляет — int32 ArrayEnd = FMath::Min(Index + Size + 1, Hazards.Num());
97 Цикл с условием — while (Index < ArrayEnd)
99   Если (Hazards[Index] == Pointer)
101     Возвращает Index
103   Операция — Index++
106 Возвращает ~0u
```

<a id="sym-1189567"></a>

## FHazardPointerCollection::Collect

Source/Runtime/Core/Private/Experimental/Containers/HazardPointer.cpp, строка 109 · function

```
void FHazardPointerCollection::Collect(TArray<HazardPointer_Impl::FHazardDeleter> & Collectables)
```

AST · строки 109–156

```
111 Объявляет — TArray<void*, TInlineAllocator<64>> Hazards;
114 Объявляет — FHazardRecordChunk* p = &Head;
115 Тело цикла — do
117   Цикл — for (uint32 i = 0; i < HazardChunkSize; i++)
119     Объявляет — void* h = p->Records[i].GetHazard();
120     Если (h && h != reinterpret_cast<void*>(FHazardRecord::FreeHazardEntry))
122       Вызывает Hazards.Add(h)
123     Операция — ;
125   Записывает в p значение p->Next
115 Условие продолжения — (p)
129 Если (Hazards.Num() > 1)
131   Объявляет — TArrayRange<void*> ArrayRange(&Hazards[0], Hazards.Num());
132   Вызывает Algo::Sort(ArrayRange, TLess<void*>())
135 Объявляет — TArray<HazardPointer_Impl::FHazardDeleter, TInlineAllocator<64>> DeletedCollectables;
137 Цикл — for (int32 c = 0; c < Collectables.Num(); c++)
139   Объявляет — const HazardPointer_Impl::FHazardDeleter& Collectable = Collectables[c];
140   Объявляет — uint32 Index = BinarySearch(Hazards, Collectable.Pointer);
143   Если (Index == ~0u)
145     Вызывает DeletedCollectables.Add(Collectable)
146     Записывает в Collectables[c] значение Collectables.Last()
147     Вызывает Collectables.Pop(EAllowShrinking::No)
148     Операция — c--
152 Перебор — for (HazardPointer_Impl::FHazardDeleter& DeletedCollectable : DeletedCollectables)
154   Вызывает DeletedCollectable.Delete()
```

<a id="sym-1189568"></a>

## UE::Graph::ConstructTransposeGraph

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 14 · function

```
FGraph UE::Graph::ConstructTransposeGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,EConvertToGraphOptions Options)
```

AST · строки 14–65

```
18 Объявляет — int32 NumVertices = Graph.Num();
20 Объявляет — TArray<TArray<FVertex>> TransposeGraph;
21 Вызывает TransposeGraph.SetNum(NumVertices)
23 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
25   Перебор — for (FVertex Edge : Graph[Vertex])
28     Если (Edge == Vertex)
30       Переходит к следующей итерации — continue;
33     Вызывает TransposeGraph[Edge].Add(Vertex)
39 Объявляет — int32 NumTotalEdges = 0;
40 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
42   Объявляет — TArray<FVertex>& Edges = TransposeGraph[Vertex];
44   Вызывает Algo::Sort(Edges)
46   Вызывает Edges.SetNum(Algo::Unique(Edges), EAllowShrinking::No)
47   Обновляет NumTotalEdges операцией += с Edges.Num()
50 Объявляет — FGraph OutTransposeGraph;
52 Вызывает OutTransposeGraph.Buffer.Empty(NumTotalEdges)
53 Вызывает OutTransposeGraph.EdgeLists.Empty(NumVertices)
55 Объявляет — FVertex* BufferData = OutTransposeGraph.Buffer.GetData();
56 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
58   Объявляет — TArray<FVertex>& Edges = TransposeGraph[Vertex];
59   Вызывает OutTransposeGraph.EdgeLists.Emplace(BufferData + OutTransposeGraph.Buffer.Num(), Edges.Num())
60   Вызывает OutTransposeGraph.Buffer.Append(Edges)
62 Вызывает check(OutTransposeGraph.Buffer.Num() == NumTotalEdges)
63 Вызывает check(BufferData == OutTransposeGraph.Buffer.GetData())
64 Возвращает OutTransposeGraph
```

<a id="sym-1189569"></a>

## UE::Graph::TryConstructCondensationGraph

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 67 · function

```
bool UE::Graph::TryConstructCondensationGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,FGraph & OutGraph,FMappingOneToMany * OutCondensationVertexToInputVertex,FMappingManyToOne * OutInputVertexToCondensedVertex,EConvertToGraphOptions Options)
```

AST · строки 67–357

```
79 Объявляет — TArray64<FVertex> LocalBufferOutVertexToInVerticesBuffer;
80 Объявляет — TArray<TConstArrayView<FVertex>> LocalBufferOutVertexToInVertices;
81 Объявляет — TArray<FVertex> LocalBufferInVertexToOutVertex;
83 Операция — TArray64<FVertex>& OutVertsBuffer(OutCondensationVertexToInputVertex ? OutCondensationVertexToInputVertex->Buffer : LocalBufferOutVertexToInVerticesBuffer)
84 Операция — TArray<TConstArrayView<FVertex>>& OutVertexToInVertices(OutCondensationVertexToInputVertex ? OutCondensationVertexToInputVertex->Mapping : LocalBufferOutVertexToInVertices)
85 Операция — TArray<FVertex>& InVertexToOutVertex(OutInputVertexToCondensedVertex ? OutInputVertexToCondensedVertex->Mapping : LocalBufferInVertexToOutVertex)
87 Объявляет — int32 NumVertices = Graph.Num();
88 Операция — enum class EVisitStatus : uint8 { NotVisited, InProgress, Visited, }
94 Операция — struct FVisitData { FVertex Vertex; int32 NextEdge; }
100 Объявляет — TArray<FVertex> DFSOutFirstToLast;
101 Объявляет — bool bHasCycle = false;
102 Объявляет — TArray<FVisitData> Stack;
103 Вызывает Stack.Reserve(NumVertices)
104 Объявляет — int32 NumEdges = 0;
109 Объявляет — TArray<EVisitStatus> VisitStatus;
110 Вызывает Stack.Reset()
111 Вызывает VisitStatus.SetNumUninitialized(NumVertices)
112 Вызывает DFSOutFirstToLast.Reserve(NumVertices)
114 Цикл — for (FVertex Vertex = 0; Vertex < NumVertices; ++Vertex)
116   Записывает в VisitStatus[Vertex] значение EVisitStatus::NotVisited
118 Цикл — for (FVertex Root = 0; Root < NumVertices; ++Root)
120   Если (VisitStatus[Root] != EVisitStatus::NotVisited)
122     Переходит к следующей итерации — continue;
124   Записывает в VisitStatus[Root] значение EVisitStatus::InProgress
125   Вызывает Stack.Add({ Root, 0 })
126   Цикл с условием — while (!Stack.IsEmpty())
128     Объявляет — FVisitData& VisitData = Stack.Last();
129     Объявляет — FVertex Vertex = VisitData.Vertex;
130     Объявляет — TConstArrayView<FVertex> Edges = Graph[Vertex];
131     Объявляет — bool bPushed = false;
132     Цикл с условием — while (VisitData.NextEdge < Edges.Num())
134       Объявляет — FVertex EdgeVertex = Edges[VisitData.NextEdge++];
135       Объявляет — EVisitStatus& EdgeVisitStatus = VisitStatus[EdgeVertex];
136       Если (EdgeVisitStatus == EVisitStatus::Visited)
139       Иначе
139         Если (EdgeVisitStatus == EVisitStatus::NotVisited)
141           Записывает в EdgeVisitStatus значение EVisitStatus::InProgress
142           Вызывает Stack.Add({ EdgeVertex, 0 })
143           Записывает в bPushed значение true
144           Выходит из ближайшего цикла или switch — break;
146         Иначе
149           Если (EdgeVertex != Vertex)
151             Записывает в bHasCycle значение true
155     Если (!bPushed)
157       Обновляет NumEdges операцией += с Edges.Num()
158       Вызывает DFSOutFirstToLast.Add(Vertex)
159       Записывает в VisitStatus[Vertex] значение EVisitStatus::Visited
160       Вызывает Stack.Pop()
167 Объявляет — bool bShrink = EnumHasAnyFlags(Options, EConvertToGraphOptions::Shrink);
168 Если (bHasCycle || OutCondensationVertexToInputVertex || OutInputVertexToCondensedVertex)
170   Если (bShrink)
172     Вызывает OutVertexToInVertices.Empty(NumVertices)
173     Вызывает OutVertsBuffer.Empty(NumVertices)
175   Иначе
177     Вызывает OutVertexToInVertices.Reset(NumVertices)
178     Вызывает OutVertsBuffer.Reset(NumVertices)
183 Если (!bHasCycle)
185   Вызывает OutGraph.Buffer.Reset()
186   Вызывает OutGraph.EdgeLists.Reset()
187   Если (OutCondensationVertexToInputVertex || OutInputVertexToCondensedVertex)
189     Если (bShrink)
191       Вызывает InVertexToOutVertex.Empty(NumVertices)
193     Иначе
195       Вызывает InVertexToOutVertex.Reset(NumVertices)
199     Вызывает OutVertexToInVertices.SetNum(NumVertices, EAllowShrinking::No)
200     Вызывает OutVertsBuffer.SetNum(NumVertices, EAllowShrinking::No)
201     Вызывает InVertexToOutVertex.SetNum(NumVertices, EAllowShrinking::No)
202     Цикл — for (FVertex OutVertex = 0; OutVertex < NumVertices; ++OutVertex)
204       Объявляет — FVertex InVertex = DFSOutFirstToLast[NumVertices - 1 - OutVertex];
205       Записывает в OutVertsBuffer[OutVertex] значение InVertex
206       Записывает в OutVertexToInVertices[OutVertex] значение TConstArrayView<FVertex>(OutVertsBuffer.GetData() + OutVertex, 1)
207       Записывает в InVertexToOutVertex[InVertex] значение OutVertex
210   Возвращает false
214 Объявляет — FGraph ReferenceGraph = ConstructTransposeGraph(Graph);
216 Объявляет — TBitArray<> Assigned;
223 Вызывает Stack.Reset()
224 Вызывает Assigned.Init(false, NumVertices)
225 Объявляет — FVertex* OutVertsData = OutVertsBuffer.GetData();
227 Цикл — for (int32 IndexOfRoot = NumVertices - 1; IndexOfRoot >= 0; --IndexOfRoot)
229   Объявляет — FVertex Root = DFSOutFirstToLast[IndexOfRoot];
230   Если (Assigned[Root])
232     Переходит к следующей итерации — continue;
234   Записывает в Assigned[Root] значение true
235   Объявляет — int64 InitialOffset = OutVertsBuffer.Num();
236   Вызывает OutVertsBuffer.Add(Root)
237   Вызывает Stack.Add({ Root, 0 })
238   Цикл с условием — while (!Stack.IsEmpty())
240     Объявляет — FVisitData& VisitData = Stack.Last();
241     Объявляет — TConstArrayView<FVertex> Edges = ReferenceGraph.EdgeLists[VisitData.Vertex];
242     Объявляет — bool bPushed = false;
243     Цикл с условием — while (VisitData.NextEdge < Edges.Num())
245       Объявляет — FVertex EdgeVertex = Edges[VisitData.NextEdge++];
246       Если (Assigned[EdgeVertex])
249       Иначе
251         Записывает в Assigned[EdgeVertex] значение true
252         Вызывает OutVertsBuffer.Add(EdgeVertex)
253         Вызывает Stack.Add({ EdgeVertex, 0 })
254         Записывает в bPushed значение true
255         Выходит из ближайшего цикла или switch — break;
258     Если (!bPushed)
260       Вызывает Stack.Pop()
264   Вызывает OutVertexToInVertices.Emplace(OutVertsData + InitialOffset, static_cast<int32>(OutVertsBuffer.Num() - InitialOffset))
267 Вызывает check(OutVertsBuffer.GetData() == OutVertsData)
269 Объявляет — int32 NumOutVertices = OutVertexToInVertices.Num();
272 Если (bShrink)
275   Если (OutCondensationVertexToInputVertex)
277     Объявляет — TArray64<FVertex> CopyBuffer = OutVertsBuffer;
278     Объявляет — FVertex* OutVertsData = OutVertsBuffer.GetData();
279     Объявляет — FVertex* CopyData = CopyBuffer.GetData();
280     Вызывает OutVertexToInVertices.Shrink()
281     Перебор — for (TConstArrayView<FVertex>& InVertices : OutVertexToInVertices)
283       Записывает в InVertices значение TConstArrayView<FVertex>(CopyData + (InVertices.GetData() - OutVertsData), InVertices.Num())
285     Записывает в OutVertsBuffer значение MoveTemp(CopyBuffer)
287   Вызывает InVertexToOutVertex.Empty(NumVertices)
288   Вызывает OutGraph.EdgeLists.Empty(NumOutVertices)
290 Иначе
292   Вызывает InVertexToOutVertex.Reset(NumVertices)
293   Вызывает OutGraph.EdgeLists.Reset(NumOutVertices)
296 Вызывает OutGraph.Buffer.Reset(NumEdges)
299 Вызывает InVertexToOutVertex.SetNumUninitialized(NumVertices)
300 Цикл — for (FVertex OutVertex = 0; OutVertex < NumOutVertices; ++OutVertex)
302   Перебор — for (FVertex InVertex : OutVertexToInVertices[OutVertex])
304     Записывает в InVertexToOutVertex[InVertex] значение OutVertex
311 Вызывает Assigned.SetRange(0, NumVertices, false)
312 Объявляет — FVertex* OutGraphData = OutGraph.Buffer.GetData();
313 Цикл — for (FVertex OutVertex = 0; OutVertex < NumOutVertices; ++OutVertex)
316   Объявляет — int64 InitialOffset = OutGraph.Buffer.Num();
317   Перебор — for (FVertex InVertex : OutVertexToInVertices[OutVertex])
319     Перебор — for (FVertex SourceEdgeVertex : Graph[InVertex])
321       Объявляет — FVertex OutEdgeVertex = InVertexToOutVertex[SourceEdgeVertex];
322       Если (!Assigned[OutEdgeVertex])
324         Записывает в Assigned[OutEdgeVertex] значение true
325         Вызывает OutGraph.Buffer.Add(OutEdgeVertex)
331   Объявляет — TConstArrayView<FVertex>& OutEdges = OutGraph.EdgeLists.Emplace_GetRef(OutGraphData + InitialOffset, static_cast<int32>(OutGraph.Buffer.Num() - InitialOffset));
335   Перебор — for (FVertex OutEdgeVertex : OutEdges)
337     Записывает в Assigned[OutEdgeVertex] значение false
341 Вызывает check(OutGraph.Buffer.GetData() == OutGraphData)
344 Если (bShrink)
346   Объявляет — TArray64<FVertex> CopyBuffer = OutGraph.Buffer;
347   Объявляет — FVertex* CopyData = CopyBuffer.GetData();
348   Перебор — for (TConstArrayView<FVertex>& Edges : OutGraph.EdgeLists)
350     Записывает в Edges значение TConstArrayView<FVertex>(CopyData + (Edges.GetData() - OutGraphData), Edges.Num())
352   Записывает в OutGraph.Buffer значение MoveTemp(CopyBuffer)
353   Вызывает check(OutGraph.Buffer.GetData() == CopyData)
356 Возвращает true
```

<a id="sym-1189570"></a>

## UE::Graph::ConstructPartialTransposeGraph

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 359 · function

```
FGraph UE::Graph::ConstructPartialTransposeGraph(TConstArrayView<TConstArrayView<FVertex>> Graph,TArrayView<FVertex> InVertices,int64 MaxOutGraphEdges,TArray<FVertex> & OutInputVerticesPresentInOutputGraph)
```

AST · строки 359–392

```
365 Вызывает OutInputVerticesPresentInOutputGraph.Reset(InVertices.Num())
366 Вызывает Algo::Sort(InVertices, [Graph](FVertex A, FVertex B)\ { int32 NumA = Graph[A].Num(); int32 NumB = Graph[B].Num() ; return NumA > NumB || (NumA == NumB && A < B); })
373 Объявляет — int32 NumVertices = Graph.Num();
374 Объявляет — TArray<TArray<FVertex>> TransposeGraph;
375 Вызывает TransposeGraph.SetNum(NumVertices)
376 Объявляет — int32 NumEdges = 0;
377 Перебор — for (FVertex InVertex : InVertices)
379   Обновляет NumEdges операцией += с Graph[InVertex].Num()
380   Если (NumEdges > MaxOutGraphEdges)
382     Обновляет NumEdges операцией -= с Graph[InVertex].Num()
383     Выходит из ближайшего цикла или switch — break;
385   Вызывает OutInputVerticesPresentInOutputGraph.Add(InVertex)
386   Перебор — for (FVertex TargetVertex : Graph[InVertex])
388     Вызывает TransposeGraph[TargetVertex].Add(InVertex)
391 Возвращает ConvertToSingleBufferGraph(TransposeGraph)
```

<a id="sym-1189571"></a>

## UE::Graph::ConstructPartialTransposeGraph::__anon69366efc0102

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 367 · function

```
UE::Graph::ConstructPartialTransposeGraph::__anon69366efc0102(FVertex A, FVertex B)
```

Лямбда AST · строки 367–371

```
366 Захват лямбды — [Graph]
368 Объявляет — int32 NumA = Graph[A].Num();
369 Объявляет — int32 NumB = Graph[B].Num() ;
370 Возвращает NumA > NumB || (NumA == NumB && A < B)
```

<a id="sym-1189572"></a>

## FConvertToGraphTest::RunTest

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 399 · function

```
bool FConvertToGraphTest::RunTest(const FString & Parameters)
```

AST · строки 399–469

```
401 Объявляет — using namespace UE::Graph;
403 Объявляет — TArray<int32> Vertices = { 0, 1, 2, 3, 5, 6, 8, 12 };
404 Объявляет — TArray<TArray<int32>> EdgeLists, ExpectedEdgeLists;
405 Вызывает EdgeLists.AddZeroed(Vertices.Last()+1)
406 Вызывает ExpectedEdgeLists.AddZeroed(Vertices.Num())
407 Записывает в EdgeLists[0] значение { 2, 8, 3 }
407 Записывает в ExpectedEdgeLists[0] значение { 2, 3, 6 }
408 Записывает в EdgeLists[1] значение { 7, 11, 9 }
408 Записывает в ExpectedEdgeLists[1] значение { }
409 Записывает в EdgeLists[2] значение { 12, 4, 9 }
409 Записывает в ExpectedEdgeLists[2] значение { 7 }
410 Записывает в EdgeLists[3] значение { 0, 3, 7, 12 }
410 Записывает в ExpectedEdgeLists[3] значение { 0, 7 }
411 Записывает в EdgeLists[4] значение { 2, 1, 7 }
412 Записывает в EdgeLists[5] значение { 4, 6, 11, 12 }
412 Записывает в ExpectedEdgeLists[4] значение { 5, 7 }
413 Записывает в EdgeLists[6] значение { 0, 1, 5, 2 }
413 Записывает в ExpectedEdgeLists[5] значение { 0, 1, 2, 4 }
414 Записывает в EdgeLists[8] значение { 4 }
414 Записывает в ExpectedEdgeLists[6] значение { }
415 Записывает в EdgeLists[12] значение { 0, 4, 8 }
415 Записывает в ExpectedEdgeLists[7] значение { 0, 6 }
417 Объявляет — FGraph Graph = ConvertToGraph(TConstArrayView<int32>(Vertices), [&](int32 i) { return TConstArrayView<int32>(EdgeLists[i]); }, EConvertToGraphOptions::Shrink);
421 Объявляет — auto TestGraph = [this, &ExpectedEdgeLists, &Vertices](FGraph& Graph) { if (Graph.EdgeLists.Num() != ExpectedEdgeLists.Num()) { AddError(FString::Printf(TEXT("Wrong number of edge lists. Expected %d, got %d"), ExpectedEdgeLists.Num(), Graph.EdgeLists.Num())); return false; } for (int32 Vertex = 0; Vertex < Vertices.Num(); ++Vertex) { TConstArrayView<int32> ActualList = Graph.EdgeLists[Vertex]; TConstArrayView<int32> ExpectedList = ExpectedEdgeLists[Vertex]; if (ActualList.Num() != ExpectedList.Num()) { AddError(FString::Printf(TEXT("Wrong size edge list for vertex %d. Expected %d, got %d"), Vertex, ExpectedList.Num(), ActualList.Num())); continue; } for (int32 i = 0; i < ActualList.Num(); ++i) { int32 ExpectedVertex = ExpectedList[i]; int32 ActualVertex = ActualList[i]; if (ActualVertex != ExpectedVertex) { AddError(FString::Printf(TEXT("Wrong vertex for edge %d from vertex %d. Expected %d, got %d"), i, Vertex, ExpectedVertex, ActualVertex)); } } } return true; };
450 Если (!TestGraph(Graph))
452   Возвращает false
456 Объявляет — FGraph DestGraph = MoveTemp(Graph);
457 Если (Graph.Buffer.Num() != 0)
459   Вызывает AddError(FString::Printf(TEXT("Moving from graph did not empty buffer")))
460   Возвращает false
462 Если (Graph.EdgeLists.Num() != 0)
464   Вызывает AddError(FString::Printf(TEXT("Moving from graph did not empty edge lists")))
465   Возвращает false
468 Возвращает TestGraph(DestGraph)
```

<a id="sym-1189573"></a>

## FConvertToGraphTest::RunTest::__anon69366efc0202

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 417 · function

```
FConvertToGraphTest::RunTest::__anon69366efc0202(int32 i)
```

Лямбда AST · строки 417–419

```
417 Захват лямбды — [&]
418 Возвращает TConstArrayView<int32>(EdgeLists[i])
```

<a id="sym-1189574"></a>

## FConvertToGraphTest::RunTest::__anon69366efc0302

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 421 · function

```
FConvertToGraphTest::RunTest::__anon69366efc0302(FGraph& Graph)
```

Лямбда AST · строки 421–448

```
421 Захват лямбды — [this, &ExpectedEdgeLists, &Vertices]
422 Если (Graph.EdgeLists.Num() != ExpectedEdgeLists.Num())
424   Вызывает AddError(FString::Printf(TEXT("Wrong number of edge lists. Expected %d, got %d"), ExpectedEdgeLists.Num(), Graph.EdgeLists.Num()))
425   Возвращает false
427 Цикл — for (int32 Vertex = 0; Vertex < Vertices.Num(); ++Vertex)
429   Объявляет — TConstArrayView<int32> ActualList = Graph.EdgeLists[Vertex];
430   Объявляет — TConstArrayView<int32> ExpectedList = ExpectedEdgeLists[Vertex];
431   Если (ActualList.Num() != ExpectedList.Num())
433     Вызывает AddError(FString::Printf(TEXT("Wrong size edge list for vertex %d. Expected %d, got %d"), Vertex, ExpectedList.Num(), ActualList.Num()))
434     Переходит к следующей итерации — continue;
437   Цикл — for (int32 i = 0; i < ActualList.Num(); ++i)
439     Объявляет — int32 ExpectedVertex = ExpectedList[i];
440     Объявляет — int32 ActualVertex = ActualList[i];
441     Если (ActualVertex != ExpectedVertex)
443       Вызывает AddError(FString::Printf(TEXT("Wrong vertex for edge %d from vertex %d. Expected %d, got %d"), i, Vertex, ExpectedVertex, ActualVertex))
447 Возвращает true
```

<a id="sym-1189575"></a>

## FConvertToSingleBufferGraphTest::RunTest

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 472 · function

```
bool FConvertToSingleBufferGraphTest::RunTest(const FString & Parameters)
```

AST · строки 472–513

```
474 Объявляет — using namespace UE::Graph;
476 Объявляет — TArray<TArray<int32>> Input = { { 1, 2, 3 }, { 0, 17 }, // Out of bounds ref { 2 }, // Self ref { 0, 2, 2 }, // Duplicate { 1, 0, 3 }, };
483 Объявляет — FGraph Graph = ConvertToSingleBufferGraph(Input, [](const TArray<int32>& Arr) { return TConstArrayView<int32>(Arr); });
485 Если (Graph.EdgeLists.Num() != Input.Num())
487   Вызывает AddError(FString::Printf(TEXT("Wrong number of edge lists. Expected %d, got %d"), Input.Num(), Graph.EdgeLists.Num()))
488   Возвращает false
491 Цикл — for (int32 Vertex = 0; Vertex < Input.Num(); ++Vertex)
493   Объявляет — TConstArrayView<int32> ActualList = Graph.EdgeLists[Vertex];
494   Объявляет — TConstArrayView<int32> ExpectedList = Input[Vertex];
495   Если (ActualList.Num() != ExpectedList.Num())
497     Вызывает AddError(FString::Printf(TEXT("Wrong size edge list for vertex %d. Expected %d, got %d"), Vertex, ExpectedList.Num(), ActualList.Num()))
498     Переходит к следующей итерации — continue;
501   Цикл — for (int32 i=0; i < ActualList.Num(); ++i)
503     Объявляет — int32 ExpectedVertex = ExpectedList[i];
504     Объявляет — int32 ActualVertex = ActualList[i];
505     Если (ActualVertex != ExpectedVertex)
507       Вызывает AddError(FString::Printf(TEXT("Wrong vertex for edge %d from vertex %d. Expected %d, got %d"), i, Vertex, ExpectedVertex, ActualVertex))
512 Возвращает true
```

<a id="sym-1189576"></a>

## FConvertToSingleBufferGraphTest::RunTest::__anon69366efc0402

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 483 · function

```
FConvertToSingleBufferGraphTest::RunTest::__anon69366efc0402(const TArray<int32>& Arr)
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — []
483 Возвращает TConstArrayView<int32>(Arr)
```

<a id="sym-1189577"></a>

## FCondensationGraphTest_Core::RunTest

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 517 · function

```
bool FCondensationGraphTest_Core::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 517–983

```
519 Объявляет — using namespace UE::Graph;
521 Объявляет — TArray<TArray<FVertex>> Buffer;
522 Объявляет — TArray<TConstArrayView<FVertex>> Graph;
523 Объявляет — FGraph CondensationGraph;
524 Объявляет — FMappingOneToMany CondensedToInputVertex;
525 Объявляет — FMappingManyToOne InputVertexToCondensedVertex;
526 Объявляет — TArray64<TArray<FVertex>> ExpectedOutVertexToInVertices;
527 Объявляет — TArray<FVertex> ExpectedInVertexToOutVertex;
528 Объявляет — TArray<FVertex> ActualInVertexToOutVertex;
529 Объявляет — TArray<FVertex> ExpectedComponentVerticesScratch;
530 Объявляет — TArray<FVertex> ActualComponentVerticesScratch;
531 Объявляет — TArray<FVertex> ExpectedOutEdges;
532 Объявляет — TArray<FVertex> ActualOutEdges;
533 Объявляет — TArray<FVertex> Reachable;
534 Объявляет — TBitArray<> Assigned;
536 Объявляет — auto AddVertex = [&Buffer, &Graph](FVertex Vertex, TConstArrayView<FVertex> Edges) { if (Graph.Num() <= Vertex) { Graph.SetNum(Vertex + 1); Buffer.SetNum(Vertex + 1); } Buffer[Vertex] = Edges; Graph[Vertex] = Buffer[Vertex]; };
546 Объявляет — auto AddExpectedComponent = [&ExpectedOutVertexToInVertices](TConstArrayView<FVertex> InputVertices) { ExpectedOutVertexToInVertices.Emplace_GetRef().Append(InputVertices); };
550 Объявляет — auto Clear = [&Buffer, &Graph, &ExpectedOutVertexToInVertices]() { Buffer.Reset(); Graph.Reset(); ExpectedOutVertexToInVertices.Reset(); };
556 Объявляет — auto WriteArrayToString = [](TConstArrayView<FVertex> A) { TStringBuilder<256> Writer; Writer << TEXT("["); Writer.Join(A, TEXT(',')); Writer << TEXT("]"); return FString(Writer); };
564 Объявляет — auto ConfirmResults = [this, &Graph, &CondensationGraph, &CondensedToInputVertex, &InputVertexToCondensedVertex , &ExpectedOutVertexToInVertices, &ExpectedInVertexToOutVertex, &Assigned, &ActualInVertexToOutVertex, &ExpectedComponentVerticesScratch, &ActualComponentVerticesScratch, &WriteArrayToString, &ExpectedOutEdges, &ActualOutEdges, &Reachable] (const TCHAR* TestCaseName) { bool bResult = TryConstructCondensationGraph(Graph, CondensationGraph, &CondensedToInputVertex, &InputVertexToCondensedVertex, EConvertToGraphOptions::Shrink); bool bExpectedResult = !ExpectedOutVertexToInVertices.IsEmpty(); if (bResult != bExpectedResult) { AddError(FString::Printf(TEXT("Failed for case \"%s\": expected ConstructCondensationGraph to return %s but it returned %s."), TestCaseName, bExpectedResult ? TEXT("true") : TEXT("false"), bResult ? TEXT("true") : TEXT("false"))); return; } int32 NumVertices = Graph.Num(); int32 NumOutVertices = CondensationGraph.EdgeLists.Num(); Assigned.SetNumUninitialized(NumVertices); // Verify InVertexToOutVertex and OutVertexToInVertices match, cover all vertices, and do not put the same // invertex into two outvertices ActualInVertexToOutVertex.SetNumUninitialized(NumVertices, EAllowShrinking::No); Assigned.SetRange(0, NumVertices, false); int32 ComponentIndex = 0; for (TConstArrayView<FVertex> ActualComponentVertices : CondensedToInputVertex.Mapping) { for (FVertex InVertex : ActualComponentVertices) { if (Assigned[InVertex]) { AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices has the same invertex %d in both outvertex %d and outvertex %d."), TestCaseName, (int32)InVertex, (int32)ActualInVertexToOutVertex[InVertex], (int32)ComponentIndex)); return; } Assigned[InVertex] = true; ActualInVertexToOutVertex[InVertex] = ComponentIndex; } ++ComponentIndex; } for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex) { if (!Assigned[InVertex]) { AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices is missing invertex %d; it did not assign that vertex to any outvertex."), TestCaseName, (int32) InVertex)); return; } if (ActualInVertexToOutVertex[InVertex] != InputVertexToCondensedVertex.Mapping[InVertex]) { AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices has outvertex %d <- invertex %d, but InVertexToOutVertex has invertex %d -> outvertex %d."), TestCaseName, (int32)ActualInVertexToOutVertex[InVertex], (int32)InVertex, (int32)InVertex, (int32)InputVertexToCondensedVertex.Mapping[InVertex])); } } // Finish the construction of ExpectedOutVertexToInVertices; it has the contract that any unmentioned vertex is in a // component by itself. Also construct its inverse - ExpectedInVertexToOutVertex. ExpectedInVertexToOutVertex.SetNumUninitialized(NumVertices, EAllowShrinking::No); Assigned.SetRange(0, NumVertices, false); ComponentIndex = 0; for (TArray<FVertex>& ExpectedComponentVertices : ExpectedOutVertexToInVertices) { for (FVertex InVertex : ExpectedComponentVertices) { Assigned[InVertex] = true; ExpectedInVertexToOutVertex[InVertex] = ComponentIndex; } ++ComponentIndex; } for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex) { if (!Assigned[InVertex]) { ExpectedInVertexToOutVertex[InVertex] = ComponentIndex++; ExpectedOutVertexToInVertices.Add({ InVertex }); } } // Verify that the actual components place every InVertex in a component with the same list of Inputvertices // as the expected components Assigned.SetRange(0, NumVertices, false); for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex) { if (Assigned[InVertex]) { continue; } FVertex ExpectedOutVertex = ExpectedInVertexToOutVertex[InVertex]; FVertex ActualOutVertex = ActualInVertexToOutVertex[InVertex]; ExpectedComponentVerticesScratch.Reset(); ExpectedComponentVerticesScratch.Append(ExpectedOutVertexToInVertices[ExpectedOutVertex]); ActualComponentVerticesScratch.Reset(); ActualComponentVerticesScratch.Append(CondensedToInputVertex.Mapping[ActualOutVertex]); Algo::Sort(ExpectedComponentVerticesScratch); Algo::Sort(ActualComponentVerticesScratch); if (!Algo::Compare(ExpectedComponentVerticesScratch, ActualComponentVerticesScratch)) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Input vertex %d was placed into a component with invertices %s, but it was expected in a component with invertices %s."), TestCaseName, (int32)InVertex, *WriteArrayToString(ActualComponentVerticesScratch), *WriteArrayToString(ExpectedComponentVerticesScratch))); return; } } // Verify that every edge in the input graph is a component edge in the output graph, or is inside the component if (bResult) { for (FVertex InSourceVertex = 0; InSourceVertex < NumVertices; ++InSourceVertex) { FVertex OutSourceVertex = ActualInVertexToOutVertex[InSourceVertex]; for (FVertex InEdgeVertex : Graph[InSourceVertex]) { FVertex ExpectedOutEdgeVertex = ActualInVertexToOutVertex[InEdgeVertex]; if (ExpectedOutEdgeVertex == OutSourceVertex) { continue; } if (!CondensationGraph.EdgeLists[OutSourceVertex].Contains(ExpectedOutEdgeVertex)) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Missing edge in the condensation graph: ") TEXT("expected edge from vertex %d in component %d to vertex %d in component %d, but this edge is missing."), TestCaseName, (int32)InSourceVertex, (int32)OutSourceVertex, (int32)InEdgeVertex, (int32)ExpectedOutEdgeVertex)); return; } } } // Verify that no component edge exists in the output graph unless there is a witness edge for it in the input graph // Create the expected edges of the condensationgraph by converting each source vertex edge vertex into the condensation // edge vertex and unioning all transformed edge vertices of all source vertices for the condensation root vertex for (FVertex OutVertex = 0; OutVertex < NumOutVertices; ++OutVertex) { Assigned.SetRange(0, NumOutVertices, false); ExpectedOutEdges.Reset(); for (FVertex InVertex : CondensedToInputVertex.Mapping[OutVertex]) { for (FVertex SourceEdgeVertex : Graph[InVertex]) { FVertex OutEdgeVertex = ActualInVertexToOutVertex[SourceEdgeVertex]; if (!Assigned[OutEdgeVertex]) { Assigned[OutEdgeVertex] = true; ExpectedOutEdges.Add(OutEdgeVertex); } } } ActualOutEdges.Reset(); ActualOutEdges.Append(CondensationGraph.EdgeLists[OutVertex]); Algo::Sort(ExpectedOutEdges); Algo::Sort(ActualOutEdges); if (!Algo::Compare(ActualOutEdges, ExpectedOutEdges)) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected component %d to have edges %s, but it had %s."), TestCaseName, (int32)OutVertex, *WriteArrayToString(ActualOutEdges), *WriteArrayToString(ExpectedOutEdges))); return; } } // Verify the output is sorted from root to leaf for (FVertex Root = 0; Root < NumOutVertices; ++Root) { Assigned.SetRange(0, NumOutVertices, false); Reachable.Reset(NumOutVertices); Assigned[Root] = true; Reachable.Add(Root); int32 NextIndex = 0; while (NextIndex < Reachable.Num()) { FVertex Vertex = Reachable.Pop(EAllowShrinking::No); for (FVertex EdgeVertex : CondensationGraph.EdgeLists[Vertex]) { if (!Assigned[EdgeVertex]) { Assigned[EdgeVertex] = true; Reachable.Add(EdgeVertex); } } } for (FVertex ReachableVertex : Reachable) //-V1078 { if (ReachableVertex < Root) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected outgraph to be topologically sorted from root to leaf, but vertex %d is reachable from vertex %d."), TestCaseName, (int32)ReachableVertex, (int32)Root)); return; } } } } else // !if (bResult) { // Should have cleared the graph arguments if (!CondensationGraph.EdgeLists.IsEmpty() || !CondensationGraph.Buffer.IsEmpty()) { AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected outgraph to be cleared since result was false, but it is non-empty."), TestCaseName)); return; } } };
771 Вызывает Clear()
772 Вызывает AddVertex(0, { })
773 Вызывает AddVertex(1, { 0 })
774 Вызывает AddVertex(2, { 1 })
775 Вызывает ConfirmResults(TEXT("Each node depends on the previous one"))
778 Вызывает Clear()
779 Вызывает AddVertex(0, { 1 })
780 Вызывает AddVertex(1, { 2 })
781 Вызывает AddVertex(2, { })
782 Вызывает ConfirmResults(TEXT("Each node depends on the next one"))
785 Вызывает Clear()
786 Вызывает AddVertex(0, { 0 })
787 Вызывает AddVertex(1, { 0,1 })
788 Вызывает AddVertex(2, { 1,2 })
789 Вызывает ConfirmResults(TEXT("SelfReferences"))
803 Вызывает Clear()
804 Вызывает AddVertex(6, { 5,7 })
805 Вызывает AddVertex(5, { 0,1 })
806 Вызывает AddVertex(7, { 8 })
807 Вызывает AddVertex(0, { 3 })
808 Вызывает AddVertex(1, { 3,4 })
809 Вызывает AddVertex(8, { 9 })
810 Вызывает AddVertex(3, { 2 })
811 Вызывает AddVertex(4, { 9 })
812 Вызывает AddVertex(9, { 2 })
813 Вызывает AddVertex(2, { })
814 Вызывает ConfirmResults(TEXT("SketchedOutExample1"))
817 Вызывает Clear()
818 Вызывает AddVertex(0, { 0,1 })
819 Вызывает AddVertex(1, { 0,1 })
820 Вызывает AddExpectedComponent({ 0, 1 })
821 Вызывает ConfirmResults(TEXT("Simple cycle"))
824 Вызывает Clear()
825 Вызывает AddVertex(0, { 1 })
826 Вызывает AddVertex(1, { 0,1,2 })
827 Вызывает AddVertex(2, { 2,0 })
828 Вызывает AddExpectedComponent({ 0, 1, 2 })
829 Вызывает ConfirmResults(TEXT("Short cycle in a long cycle"))
832 Вызывает Clear()
833 Вызывает AddVertex(0, { 1 })
834 Вызывает AddVertex(1, { 0,2 })
835 Вызывает AddVertex(2, { 3 })
836 Вызывает AddVertex(3, { })
837 Вызывает AddExpectedComponent({ 0, 1 })
838 Вызывает ConfirmResults(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts"))
841 Вызывает Clear()
842 Вызывает AddVertex(0, { })
843 Вызывает AddVertex(1, { 0 })
844 Вызывает AddVertex(2, { 1,3 })
845 Вызывает AddVertex(3, { 2 })
846 Вызывает AddExpectedComponent({ 2, 3 })
847 Вызывает ConfirmResults(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts, submitted in reverse"))
850 Вызывает Clear()
851 Вызывает AddVertex(0, { 1 })
852 Вызывает AddVertex(1, { 2 })
853 Вызывает AddVertex(2, { 3 })
854 Вызывает AddVertex(3, { 2 })
855 Вызывает AddExpectedComponent({ 2,3 })
856 Вызывает ConfirmResults(TEXT("Cycle at a leaf and a chain from the root depending on that cycle"))
859 Вызывает Clear()
860 Вызывает AddVertex(0, { 1 })
861 Вызывает AddVertex(1, { 0 })
862 Вызывает AddVertex(2, { 1 })
863 Вызывает AddVertex(3, { 2 })
864 Вызывает AddExpectedComponent({ 0, 1 })
865 Вызывает ConfirmResults(TEXT("Cycle in the root and with the root cycle depending on a chain of non-cycle verts"))
868 Вызывает Clear()
869 Вызывает AddVertex(0, { 1 })
870 Вызывает AddVertex(1, { 2,3 })
871 Вызывает AddVertex(2, { 1,3 })
872 Вызывает AddVertex(3, { 1,2 })
873 Вызывает AddExpectedComponent({ 1,2,3 })
874 Вызывает ConfirmResults(TEXT("Vertex dependent upon a cycle"))
881 Вызывает Clear()
882 Вызывает AddVertex(0, { 1 })
883 Вызывает AddVertex(1, { 2 })
884 Вызывает AddVertex(2, { 3,5 })
885 Вызывает AddVertex(3, { 1 })
886 Вызывает AddVertex(4, { 5 })
887 Вызывает AddVertex(5, { 6 })
888 Вызывает AddVertex(6, { 4 })
889 Вызывает AddExpectedComponent({ 1,2,3 })
890 Вызывает AddExpectedComponent({ 4,5,6 })
891 Вызывает ConfirmResults(TEXT("One cycle dependent upon another"))
900 Вызывает Clear()
901 Вызывает AddVertex(0, { 1,3 })
902 Вызывает AddVertex(1, { 2 })
903 Вызывает AddVertex(2, { 1,5 })
904 Вызывает AddVertex(3, { 4 })
905 Вызывает AddVertex(4, { 3 })
906 Вызывает AddVertex(5, { 0 })
907 Вызывает AddExpectedComponent({ 0,1,2,5 })
908 Вызывает AddExpectedComponent({ 3,4 })
909 Вызывает ConfirmResults(TEXT("MutuallyReachableSet Problem1"))
912 Вызывает Clear()
913 Объявляет — TArray<FVertex> AllButItself;
914 Объявляет — TArray<FVertex> All;
915 Цикл — for (FVertex Vertex = 0; Vertex < 6; ++Vertex)
917   Вызывает AllButItself.Add(Vertex)
918   Вызывает All.Add(Vertex)
920 Цикл — for (FVertex Vertex = 0; Vertex < 6; ++Vertex)
922   Вызывает AllButItself.Remove(Vertex)
923   Вызывает AddVertex(Vertex, AllButItself)
924   Вызывает AllButItself.Add(Vertex)
926 Вызывает AddExpectedComponent(All)
927 Вызывает ConfirmResults(TEXT("FullyConnectedGraph"))
930 Вызывает Clear()
938 Вызывает AddVertex(0, { 1,3 })
939 Вызывает AddVertex(1, { 2 })
940 Вызывает AddVertex(2, { 0 })
941 Вызывает AddVertex(3, { 4 })
942 Вызывает AddVertex(4, { 5 })
943 Вызывает AddVertex(5, { 3,8 })
944 Вызывает AddVertex(6, { 7 })
945 Вызывает AddVertex(7, { 1,8 })
946 Вызывает AddVertex(8, { 6 })
947 Вызывает AddExpectedComponent({ 0,1,2,3,4,5,6,7,8 })
948 Вызывает ConfirmResults(TEXT("Cycle of cycles"))
951 Вызывает Clear()
963 Вызывает AddVertex(0, { 1,5 })
964 Вызывает AddVertex(1, { 0,2 })
965 Вызывает AddVertex(2, { 0,6 })
966 Вызывает AddVertex(3, { 5 })
967 Вызывает AddVertex(4, { 3,5,8 })
968 Вызывает AddVertex(5, { 4 })
969 Вызывает AddVertex(6, { 7 })
970 Вызывает AddVertex(7, { 6,11 })
971 Вызывает AddVertex(8, { 9,10 })
972 Вызывает AddVertex(9, { 8,10 })
973 Вызывает AddVertex(10, { 8,9 })
974 Вызывает AddVertex(11, { })
975 Вызывает AddExpectedComponent({ 0,1,2 })
976 Вызывает AddExpectedComponent({ 3,4,5 })
977 Вызывает AddExpectedComponent({ 6,7 })
978 Вызывает AddExpectedComponent({ 8,9,10 })
979 Вызывает ConfirmResults(TEXT("Tree of cycles"))
982 Возвращает true
```

<a id="sym-1189578"></a>

## FCondensationGraphTest_Core::RunTest::__anon69366efc0502

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 537 · function

```
FCondensationGraphTest_Core::RunTest::__anon69366efc0502(FVertex Vertex, TConstArrayView<FVertex> Edges)
```

Лямбда AST · строки 537–545

```
536 Захват лямбды — [&Buffer, &Graph]
538 Если (Graph.Num() <= Vertex)
540   Вызывает Graph.SetNum(Vertex + 1)
541   Вызывает Buffer.SetNum(Vertex + 1)
543 Записывает в Buffer[Vertex] значение Edges
544 Записывает в Graph[Vertex] значение Buffer[Vertex]
```

<a id="sym-1189579"></a>

## FCondensationGraphTest_Core::RunTest::__anon69366efc0602

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 547 · function

```
FCondensationGraphTest_Core::RunTest::__anon69366efc0602(TConstArrayView<FVertex> InputVertices)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — [&ExpectedOutVertexToInVertices]
548 Вызывает ExpectedOutVertexToInVertices.Emplace_GetRef().Append(InputVertices)
```

<a id="sym-1189580"></a>

## FCondensationGraphTest_Core::RunTest::__anon69366efc0702

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 551 · function

```
FCondensationGraphTest_Core::RunTest::__anon69366efc0702()
```

Лямбда AST · строки 551–555

```
550 Захват лямбды — [&Buffer, &Graph, &ExpectedOutVertexToInVertices]
552 Вызывает Buffer.Reset()
553 Вызывает Graph.Reset()
554 Вызывает ExpectedOutVertexToInVertices.Reset()
```

<a id="sym-1189581"></a>

## FCondensationGraphTest_Core::RunTest::__anon69366efc0802

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 557 · function

```
FCondensationGraphTest_Core::RunTest::__anon69366efc0802(TConstArrayView<FVertex> A)
```

Лямбда AST · строки 557–563

```
556 Захват лямбды — []
558 Объявляет — TStringBuilder<256> Writer;
559 Операция — Writer << TEXT("[")
560 Вызывает Writer.Join(A, TEXT(','))
561 Операция — Writer << TEXT("]")
562 Возвращает FString(Writer)
```

<a id="sym-1189582"></a>

## FCondensationGraphTest_Core::RunTest::__anon69366efc0902

Source/Runtime/Core/Private/Experimental/Graph/GraphConvert.cpp, строка 570 · function

```
FCondensationGraphTest_Core::RunTest::__anon69366efc0902(const TCHAR* TestCaseName)
```

Лямбда AST с фрагментами · строки 570–768

```
565 Захват лямбды — [this, &Graph, &CondensationGraph, &CondensedToInputVertex, &InputVertexToCondensedVertex , &ExpectedOutVertexToInVertices, &ExpectedInVertexToOutVertex, &Assigned, &ActualInVertexToOutVertex, &ExpectedComponentVerticesScratch, &ActualComponentVerticesScratch, &WriteArrayToString, &ExpectedOutEdges, &ActualOutEdges, &Reachable]
571 Объявляет — bool bResult = TryConstructCondensationGraph(Graph, CondensationGraph, &CondensedToInputVertex, &InputVertexToCondensedVertex, EConvertToGraphOptions::Shrink);
572 Объявляет — bool bExpectedResult = !ExpectedOutVertexToInVertices.IsEmpty();
573 Если (bResult != bExpectedResult)
575   Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": expected ConstructCondensationGraph to return %s but it returned %s."), TestCaseName, bExpectedResult ? TEXT("true") : TEXT("false"), bResult ? TEXT("true") : TEXT("false")))
577   Завершает вызов без значения
580 Объявляет — int32 NumVertices = Graph.Num();
581 Объявляет — int32 NumOutVertices = CondensationGraph.EdgeLists.Num();
582 Вызывает Assigned.SetNumUninitialized(NumVertices)
586 Вызывает ActualInVertexToOutVertex.SetNumUninitialized(NumVertices, EAllowShrinking::No)
587 Вызывает Assigned.SetRange(0, NumVertices, false)
588 Объявляет — int32 ComponentIndex = 0;
589 Перебор — for (TConstArrayView<FVertex> ActualComponentVertices : CondensedToInputVertex.Mapping)
591   Перебор — for (FVertex InVertex : ActualComponentVertices)
593     Если (Assigned[InVertex])
595       Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices has the same invertex %d in both outvertex %d and outvertex %d."), TestCaseName, (int32)InVertex, (int32)ActualInVertexToOutVertex[InVertex], (int32)ComponentIndex))
597       Завершает вызов без значения
599     Записывает в Assigned[InVertex] значение true
600     Записывает в ActualInVertexToOutVertex[InVertex] значение ComponentIndex
602   Операция — ++ComponentIndex
604 Цикл — for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex)
606   Если (!Assigned[InVertex])
608     Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices is missing invertex %d; it did not assign that vertex to any outvertex."), TestCaseName, (int32) InVertex))
610     Завершает вызов без значения
612   Если (ActualInVertexToOutVertex[InVertex] != InputVertexToCondensedVertex.Mapping[InVertex])
614     Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": OutVertexToInVertices has outvertex %d <- invertex %d, but InVertexToOutVertex has invertex %d -> outvertex %d."), TestCaseName, (int32)ActualInVertexToOutVertex[InVertex], (int32)InVertex, (int32)InVertex, (int32)InputVertexToCondensedVertex.Mapping[InVertex]))
622 Вызывает ExpectedInVertexToOutVertex.SetNumUninitialized(NumVertices, EAllowShrinking::No)
623 Вызывает Assigned.SetRange(0, NumVertices, false)
624 Записывает в ComponentIndex значение 0
625 Перебор — for (TArray<FVertex>& ExpectedComponentVertices : ExpectedOutVertexToInVertices)
627   Перебор — for (FVertex InVertex : ExpectedComponentVertices)
629     Записывает в Assigned[InVertex] значение true
630     Записывает в ExpectedInVertexToOutVertex[InVertex] значение ComponentIndex
632   Операция — ++ComponentIndex
634 Цикл — for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex)
636   Если (!Assigned[InVertex])
638     Записывает в ExpectedInVertexToOutVertex[InVertex] значение ComponentIndex++
639     Вызывает ExpectedOutVertexToInVertices.Add({ InVertex })
645 Вызывает Assigned.SetRange(0, NumVertices, false)
646 Цикл — for (FVertex InVertex = 0; InVertex < NumVertices; ++InVertex)
648   Если (Assigned[InVertex])
650     Переходит к следующей итерации — continue;
652   Объявляет — FVertex ExpectedOutVertex = ExpectedInVertexToOutVertex[InVertex];
653   Объявляет — FVertex ActualOutVertex = ActualInVertexToOutVertex[InVertex];
654   Вызывает ExpectedComponentVerticesScratch.Reset()
655   Вызывает ExpectedComponentVerticesScratch.Append(ExpectedOutVertexToInVertices[ExpectedOutVertex])
656   Вызывает ActualComponentVerticesScratch.Reset()
657   Вызывает ActualComponentVerticesScratch.Append(CondensedToInputVertex.Mapping[ActualOutVertex])
658   Вызывает Algo::Sort(ExpectedComponentVerticesScratch)
659   Вызывает Algo::Sort(ActualComponentVerticesScratch)
660   Если (!Algo::Compare(ExpectedComponentVerticesScratch, ActualComponentVerticesScratch))
662     Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Input vertex %d was placed into a component with invertices %s, but it was expected in a component with invertices %s."), TestCaseName, (int32)InVertex, *WriteArrayToString(ActualComponentVerticesScratch), *WriteArrayToString(ExpectedComponentVerticesScratch)))
665     Завершает вызов без значения
670 Если (bResult)
672   Цикл — for (FVertex InSourceVertex = 0; InSourceVertex < NumVertices; ++InSourceVertex)
674     Объявляет — FVertex OutSourceVertex = ActualInVertexToOutVertex[InSourceVertex];
675     Перебор — for (FVertex InEdgeVertex : Graph[InSourceVertex])
677       Объявляет — FVertex ExpectedOutEdgeVertex = ActualInVertexToOutVertex[InEdgeVertex];
678       Если (ExpectedOutEdgeVertex == OutSourceVertex)
680         Переходит к следующей итерации — continue;
682       Если (!CondensationGraph.EdgeLists[OutSourceVertex].Contains(ExpectedOutEdgeVertex))
684         Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Missing edge in the condensation graph: ") TEXT("expected edge from vertex %d in component %d to vertex %d in component %d, but this edge is missing."), TestCaseName, (int32)InSourceVertex, (int32)OutSourceVertex, (int32)InEdgeVertex, (int32)ExpectedOutEdgeVertex))
688         Завершает вызов без значения
696   Цикл — for (FVertex OutVertex = 0; OutVertex < NumOutVertices; ++OutVertex)
698     Вызывает Assigned.SetRange(0, NumOutVertices, false)
699     Вызывает ExpectedOutEdges.Reset()
701     Перебор — for (FVertex InVertex : CondensedToInputVertex.Mapping[OutVertex])
703       Перебор — for (FVertex SourceEdgeVertex : Graph[InVertex])
705         Объявляет — FVertex OutEdgeVertex = ActualInVertexToOutVertex[SourceEdgeVertex];
706         Если (!Assigned[OutEdgeVertex])
708           Записывает в Assigned[OutEdgeVertex] значение true
709           Вызывает ExpectedOutEdges.Add(OutEdgeVertex)
714     Вызывает ActualOutEdges.Reset()
715     Вызывает ActualOutEdges.Append(CondensationGraph.EdgeLists[OutVertex])
716     Вызывает Algo::Sort(ExpectedOutEdges)
717     Вызывает Algo::Sort(ActualOutEdges)
718     Если (!Algo::Compare(ActualOutEdges, ExpectedOutEdges))
720       Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected component %d to have edges %s, but it had %s."), TestCaseName, (int32)OutVertex, *WriteArrayToString(ActualOutEdges), *WriteArrayToString(ExpectedOutEdges)))
723       Завершает вызов без значения
728   Цикл — for (FVertex Root = 0; Root < NumOutVertices; ++Root)
730     Вызывает Assigned.SetRange(0, NumOutVertices, false)
731     Вызывает Reachable.Reset(NumOutVertices)
732     Записывает в Assigned[Root] значение true
733     Вызывает Reachable.Add(Root)
734     Объявляет — int32 NextIndex = 0;
735     Цикл с условием — while (NextIndex < Reachable.Num())
737       Объявляет — FVertex Vertex = Reachable.Pop(EAllowShrinking::No);
738       Перебор — for (FVertex EdgeVertex : CondensationGraph.EdgeLists[Vertex])
740         Если (!Assigned[EdgeVertex])
742           Записывает в Assigned[EdgeVertex] значение true
743           Вызывает Reachable.Add(EdgeVertex)
747     Перебор — for (FVertex ReachableVertex : Reachable) //-V1078
749       Если (ReachableVertex < Root)
751         Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected outgraph to be topologically sorted from root to leaf, but vertex %d is reachable from vertex %d."), TestCaseName, (int32)ReachableVertex, (int32)Root))
753         Завершает вызов без значения
758 Иначе
761   Если (!CondensationGraph.EdgeLists.IsEmpty() || !CondensationGraph.Buffer.IsEmpty())
763     Вызывает AddError(FString::Printf(TEXT("Failed for case \"%s\": Expected outgraph to be cleared since result was false, but it is non-empty."), TestCaseName))
765     Завершает вызов без значения
```

<a id="sym-1189583"></a>

## UE_DEFINE_ERROR_MODULE

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 9 · prototype

```
UE_DEFINE_ERROR_MODULE(UE::IoStore)
```

[Одноимённые определения макроса](macros.md#macro-1932)

<a id="sym-1189584"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 11 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,Unknown)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189585"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 12 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,InvalidCode)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189586"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 13 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,Cancelled)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189587"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 14 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,FileOpenFailed)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189588"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 15 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,FileNotOpen)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189589"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 16 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,ReadError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189590"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 17 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,WriteError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189591"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 18 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,NotFound)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189592"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 19 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,CorruptToc)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189593"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 20 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,UnknownChunkID)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189594"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 21 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,InvalidParameter)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189595"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 22 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,SignatureError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189596"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 23 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,InvalidEncryptionKey)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189597"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 24 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,CompressionError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189598"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 25 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,PendingFork)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189599"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 26 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,PendingEncryptionKey)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189600"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 27 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,Disabled)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189601"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 28 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,NotInstalled)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189602"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 29 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,PendingHostGroup)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189603"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 30 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,Timeout)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189604"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 31 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,DeleteError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189605"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 32 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,OutOfDiskSpace)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189606"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 33 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,FileSeekFailed)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189607"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 34 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,FileFlushFailed)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189608"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 35 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,FileMoveFailed)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189609"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 36 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,FileCloseFailed)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189610"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 37 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,FileCorrupt)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189611"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 38 · prototype

```
UE_DEFINE_ERROR(UE::IoStore,HttpReadError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189612"></a>

## UE::IoStore::ConvertError

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 42 · function

```
UE::UnifiedError::FError UE::IoStore::ConvertError(const FIoStatus & Status)
```

AST · строки 42–106

```
44 Выбор ветви — switch (Status.GetErrorCode())
46   Ветка default
47     Вызывает ensureMsgf(false, TEXT("Unhandled IoStatus code %d: Make sure all status codes have a matching UE_DECLARE_ERROR declaration"), (int32)Status.GetErrorCode())
48   Ветка EIoErrorCode::Ok
49   Ветка EIoErrorCode::Unknown
50     Возвращает UE::IoStore::Unknown(Status.GetErrorMessage())
51   Ветка EIoErrorCode::InvalidCode
52     Возвращает UE::IoStore::InvalidCode(Status.GetErrorMessage())
53   Ветка EIoErrorCode::Cancelled
54     Возвращает UE::IoStore::Cancelled(Status.GetErrorMessage())
55   Ветка EIoErrorCode::FileOpenFailed
56     Возвращает UE::IoStore::FileOpenFailed(Status.GetErrorMessage())
57   Ветка EIoErrorCode::FileNotOpen
58     Возвращает UE::IoStore::FileNotOpen(Status.GetErrorMessage())
59   Ветка EIoErrorCode::ReadError
60     Возвращает UE::IoStore::ReadError(Status.GetErrorMessage())
61   Ветка EIoErrorCode::WriteError
62     Возвращает UE::IoStore::WriteError(Status.GetErrorMessage())
63   Ветка EIoErrorCode::NotFound
64     Возвращает UE::IoStore::NotFound(Status.GetErrorMessage())
65   Ветка EIoErrorCode::CorruptToc
66     Возвращает UE::IoStore::CorruptToc(Status.GetErrorMessage())
67   Ветка EIoErrorCode::UnknownChunkID
68     Возвращает UE::IoStore::UnknownChunkID(Status.GetErrorMessage())
69   Ветка EIoErrorCode::InvalidParameter
70     Возвращает UE::IoStore::InvalidParameter(Status.GetErrorMessage())
71   Ветка EIoErrorCode::SignatureError
72     Возвращает UE::IoStore::SignatureError(Status.GetErrorMessage())
73   Ветка EIoErrorCode::InvalidEncryptionKey
74     Возвращает UE::IoStore::InvalidEncryptionKey( Status.GetErrorMessage())
75   Ветка EIoErrorCode::CompressionError
76     Возвращает UE::IoStore::CompressionError(Status.GetErrorMessage())
77   Ветка EIoErrorCode::PendingFork
78     Возвращает UE::IoStore::PendingFork(Status.GetErrorMessage())
79   Ветка EIoErrorCode::PendingEncryptionKey
80     Возвращает UE::IoStore::PendingEncryptionKey( Status.GetErrorMessage())
81   Ветка EIoErrorCode::Disabled
82     Возвращает UE::IoStore::Disabled(Status.GetErrorMessage())
83   Ветка EIoErrorCode::NotInstalled
84     Возвращает UE::IoStore::NotInstalled(Status.GetErrorMessage())
85   Ветка EIoErrorCode::PendingHostGroup
86     Возвращает UE::IoStore::PendingHostGroup(Status.GetErrorMessage())
87   Ветка EIoErrorCode::Timeout
88     Возвращает UE::IoStore::Timeout(Status.GetErrorMessage())
89   Ветка EIoErrorCode::DeleteError
90     Возвращает UE::IoStore::DeleteError(Status.GetErrorMessage())
91   Ветка EIoErrorCode::OutOfDiskSpace
92     Возвращает UE::IoStore::OutOfDiskSpace(Status.GetErrorMessage())
93   Ветка EIoErrorCode::FileSeekFailed
94     Возвращает UE::IoStore::FileSeekFailed(Status.GetErrorMessage())
95   Ветка EIoErrorCode::FileFlushFailed
96     Возвращает UE::IoStore::FileFlushFailed(Status.GetErrorMessage())
97   Ветка EIoErrorCode::FileMoveFailed
98     Возвращает UE::IoStore::FileMoveFailed(Status.GetErrorMessage())
99   Ветка EIoErrorCode::FileCloseFailed
100     Возвращает UE::IoStore::FileCloseFailed(Status.GetErrorMessage())
101   Ветка EIoErrorCode::FileCorrupt
102     Возвращает UE::IoStore::FileCorrupt(Status.GetErrorMessage())
103   Ветка EIoErrorCode::HttpReadError
104     Возвращает UE::IoStore::HttpReadError(Status.GetErrorMessage())
```

<a id="sym-1189613"></a>

## UE::IoStore::StripInvalidErrorCodeCharacters

Source/Runtime/Core/Private/Experimental/IO/IoStatusError.cpp, строка 108 · function

```
void UE::IoStore::StripInvalidErrorCodeCharacters(FUtf8String & ErrorCode)
```

AST · строки 108–111

```
110 Вызывает ErrorCode.ReplaceCharInline(UTF8TEXT(' '), UTF8TEXT('_'))
```

<a id="sym-1189614"></a>

## ExecutionResourceImpl::FState::Push

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 15 · function

```
void ExecutionResourceImpl::FState::Push(const LowLevelTasks::FTask * ActiveTask,TRefCountPtr<IExecutionResource> ExecutionResource)
```

AST · строки 15–26

```
17 Если (MainTask == INVALID_TASK || MainTask == UPTRINT(ActiveTask))
19   Записывает в MainTask значение UPTRINT(ActiveTask)
20   Вызывает MainStack.Push(MoveTemp(ExecutionResource))
22 Иначе
24   Вызывает AdditionalStacks.FindOrAdd(ActiveTask).Push(MoveTemp(ExecutionResource))
```

<a id="sym-1189615"></a>

## ExecutionResourceImpl::FState::Pop

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 28 · function

```
void ExecutionResourceImpl::FState::Pop(const LowLevelTasks::FTask * ActiveTask)
```

AST · строки 28–48

```
30 Если (MainTask == UPTRINT(ActiveTask))
32   Вызывает MainStack.Pop(EAllowShrinking::No)
33   Если (MainStack.IsEmpty())
35     Записывает в MainTask значение INVALID_TASK
36     Вызывает MainStack.Shrink()
39 Иначе
41   Объявляет — TArray<TRefCountPtr<IExecutionResource>>& Stack = AdditionalStacks.FindChecked(ActiveTask);
42   Вызывает Stack.Pop()
43   Если (Stack.IsEmpty())
45     Вызывает AdditionalStacks.Remove(ActiveTask)
```

<a id="sym-1189616"></a>

## ExecutionResourceImpl::FState::Get

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 50 · function

```
TArray<TRefCountPtr<IExecutionResource>> * ExecutionResourceImpl::FState::Get(const LowLevelTasks::FTask * ActiveTask)
```

AST · строки 50–60

```
52 Если (MainTask == UPTRINT(ActiveTask))
54   Возвращает &MainStack
56 Иначе
58   Возвращает AdditionalStacks.Find(ActiveTask)
```

<a id="sym-1189617"></a>

## FExecutionResourceContextScope::FExecutionResourceContextScope

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 78 · function

```
FExecutionResourceContextScope::FExecutionResourceContextScope(TRefCountPtr<IExecutionResource> ExecutionResource)
```

AST · строки 78–81

```
80 Вызывает ExecutionResourceImpl::State.Push(LowLevelTasks::FTask::GetActiveTask(), MoveTemp(ExecutionResource))
```

<a id="sym-1189618"></a>

## FExecutionResourceContextScope::~FExecutionResourceContextScope

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 83 · function

```
FExecutionResourceContextScope::~FExecutionResourceContextScope()
```

AST · строки 83–86

```
85 Вызывает ExecutionResourceImpl::State.Pop(LowLevelTasks::FTask::GetActiveTask())
```

<a id="sym-1189619"></a>

## FCompositeExecutionResource::FCompositeExecutionResource

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 91 · function

```
FCompositeExecutionResource::FCompositeExecutionResource(const TArray<TRefCountPtr<IExecutionResource>> & InExecutionResources)
```

AST · строки 91–94

```
92 Инициализирует — : ExecutionResources(InExecutionResources)
93 Пустое тело функции.
```

<a id="sym-1189620"></a>

## FCompositeExecutionResource::AddRef

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 96 · function

```
void FCompositeExecutionResource::AddRef() const
```

Возвращает результат FRefCountedObject::AddRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FRefCountedObject::AddRef()
```

<a id="sym-1189621"></a>

## FCompositeExecutionResource::Release

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 101 · function

```
FReturnedRefCountValue FCompositeExecutionResource::Release() const
```

Возвращает результат FRefCountedObject::Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FRefCountedObject::Release()
```

<a id="sym-1189622"></a>

## FCompositeExecutionResource::GetRefCount

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 106 · function

```
FReturnedRefCountValue FCompositeExecutionResource::GetRefCount() const
```

Возвращает результат FRefCountedObject::GetRefCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FRefCountedObject::GetRefCount()
```

<a id="sym-1189623"></a>

## FExecutionResourceContext::Get

Source/Runtime/Core/Private/Experimental/Misc/ExecutionResource.cpp, строка 115 · function

```
TRefCountPtr<IExecutionResource> FExecutionResourceContext::Get()
```

AST · строки 115–125

```
117 Объявляет — TArray<TRefCountPtr<IExecutionResource>>* Stack = ExecutionResourceImpl::State.Get(LowLevelTasks::FTask::GetActiveTask());
119 Если (Stack == nullptr || Stack->IsEmpty())
121   Возвращает nullptr
124 Возвращает new FCompositeExecutionResource(*Stack)
```

<a id="sym-1189624"></a>

## UE_DEFINE_ERROR_MODULE

Source/Runtime/Core/Private/Experimental/UnifiedError/CoreErrorTypes.cpp, строка 5 · prototype

```
UE_DEFINE_ERROR_MODULE(UE::Core)
```

[Одноимённые определения макроса](macros.md#macro-1932)

<a id="sym-1189625"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/UnifiedError/CoreErrorTypes.cpp, строка 6 · prototype

```
UE_DEFINE_ERROR(UE::Core,ArgumentError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189626"></a>

## UE_DEFINE_ERROR

Source/Runtime/Core/Private/Experimental/UnifiedError/CoreErrorTypes.cpp, строка 7 · prototype

```
UE_DEFINE_ERROR(UE::Core,CancellationError)
```

[Одноимённые определения макроса](macros.md#macro-1930)

<a id="sym-1189627"></a>

## UE::Core::IsCancellationError

Source/Runtime/Core/Private/Experimental/UnifiedError/CoreErrorTypes.cpp, строка 12 · function

```
bool UE::Core::IsCancellationError(const UE::UnifiedError::FError & Error)
```

Результат определяет оператор == для левого операнда Error и правого операнда UE::Core::CancellationError.

AST · строки 12–15

```
14 Возвращает Error == UE::Core::CancellationError
```

<a id="sym-1189628"></a>

## UE::UnifiedError::FError::Invalidate

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 19 · function

```
void UE::UnifiedError::FError::Invalidate()
```

AST · строки 19–25

```
23 Записывает в ErrorCode значение -ErrorCode
24 Записывает в ErrorDetails значение nullptr
```

<a id="sym-1189629"></a>

## UE::UnifiedError::FError::GetMandatoryErrorDetails

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 27 · function

```
const FMandatoryErrorDetails * UE::UnifiedError::FError::GetMandatoryErrorDetails() const
```

AST · строки 27–46

```
29 Объявляет — TRefCountPtr<const IErrorDetails> CurrentIt = ErrorDetails;
30 Цикл с условием — while (CurrentIt != nullptr)
32   Объявляет — TRefCountPtr<const IErrorDetails> Next = CurrentIt->GetInnerErrorDetails();
33   Если (Next == nullptr)
35     Выходит из ближайшего цикла или switch — break;
37   Записывает в CurrentIt значение Next
40 Если (!ensureMsgf(CurrentIt.GetReference() != nullptr, TEXT("Attempting to read mandatory error details from an invalid FError, ModuleId:%d ErrorCode:%d"), ModuleId, ErrorCode))
42   Возвращает nullptr
44 Возвращает (const FMandatoryErrorDetails*)(CurrentIt.GetReference())
```

<a id="sym-1189630"></a>

## UE::UnifiedError::FError::GetModuleIdAndErrorCodeString

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 48 · function

```
FUtf8StringView UE::UnifiedError::FError::GetModuleIdAndErrorCodeString() const
```

AST · строки 48–57

```
50 Объявляет — const FMandatoryErrorDetails* MandatoryErrorDetails = GetMandatoryErrorDetails();
51 Если (!MandatoryErrorDetails)
54   Возвращает FUtf8StringView("Invalid")
56 Возвращает MandatoryErrorDetails->GetModuleIdAndErrorCodeString(*this)
```

<a id="sym-1189631"></a>

## UE::UnifiedError::FError::GetErrorCodeString

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 60 · function

```
FUtf8StringView UE::UnifiedError::FError::GetErrorCodeString() const
```

AST · строки 60–69

```
62 Объявляет — const FMandatoryErrorDetails* MandatoryErrorDetails = GetMandatoryErrorDetails();
63 Если (!MandatoryErrorDetails)
66   Возвращает FUtf8StringView("Invalid")
68 Возвращает MandatoryErrorDetails->GetErrorCodeString(*this)
```

<a id="sym-1189632"></a>

## UE::UnifiedError::FError::GetModuleIdString

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 71 · function

```
FUtf8StringView UE::UnifiedError::FError::GetModuleIdString() const
```

AST · строки 71–80

```
73 Объявляет — const FMandatoryErrorDetails* MandatoryErrorDetails = GetMandatoryErrorDetails();
74 Если (!MandatoryErrorDetails)
77   Возвращает FUtf8StringView("Invalid")
79 Возвращает MandatoryErrorDetails->GetModuleIdString(*this)
```

<a id="sym-1189633"></a>

## UE::UnifiedError::FError::CreateErrorMessage

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 90 · function

```
FText UE::UnifiedError::FError::CreateErrorMessage(bool bIncludeContext) const
```

AST · строки 90–126

```
92 Если (!ErrorDetails)
94   Возвращает FText::FormatNamed(ErrorText_MovedFrom, TEXT("ModuleId"), ModuleId, TEXT("NegatedErrorCode"), ErrorCode)
97 Объявляет — EDetailFilter LogDetailFilter = EDetailFilter::IncludeInLogMessage;
98 Если (bIncludeContext)
100   Обновляет LogDetailFilter операцией |= с EDetailFilter::IncludeInContextLogMessage
103 Объявляет — FCbWriter Writer;
104 Вызывает SerializeToCompactBinary(Writer, LogDetailFilter)
106 Объявляет — TArray<char, TInlineAllocator<1024>> ScratchBuffer;
107 Вызывает ScratchBuffer.AddUninitialized((int32)Writer.GetSaveSize())
108 Объявляет — FCbFieldViewIterator AsCb = Writer.Save(MakeMemoryView(ScratchBuffer));
110 Объявляет — FText FormatText = bIncludeContext ? UE::UnifiedError::DefaultLogFormat_WithContexts : UE::UnifiedError::DefaultLogFormat_NoContexts;
112 Ветка препроцессора — #if USE_LOCALIZED_STRUCTURED_LOG_FOR_FERRORMESSAGE
113   Объявляет — UE::FLogTemplateOptions TemplateOptions;
114   Записывает в TemplateOptions.bAllowSubObjectReferences значение true
116   Объявляет — FInlineLogTemplate Template(FormatText, TemplateOptions);
117   Ветка препроцессора — #else
118     Объявляет — FString FormatString = FormatText.ToString();
119     Объявляет — UE::FLogTemplateOptions TemplateOptions;
120     Записывает в TemplateOptions.bAllowSubObjectReferences значение true
121     Объявляет — FInlineLogTemplate Template(*FormatString, TemplateOptions);
125 Возвращает Template.FormatToText(AsCb)
```

<a id="sym-1189634"></a>

## UE::UnifiedError::FError::SerializeToCompactBinary

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 128 · function

```
void UE::UnifiedError::FError::SerializeToCompactBinary(FCbWriter & Writer,const EDetailFilter DetailFilter) const
```

AST · строки 128–137

```
130 Вызывает Writer.AddString(UTF8TEXTVIEW("$type"), UTF8TEXTVIEW("UE::UnifiedError::FError"))
131 Объявляет — const FMandatoryErrorDetails* MandatoryDetails = SerializeDetails(Writer, DetailFilter, /* bIncludeRoot */ true);
132 Вызывает SerializeLogFormat(Writer, DefaultLogFormat_WithContexts)
133 Вызывает Writer.AddString(UTF8TEXTVIEW("ErrorCodeString"), MandatoryDetails ? MandatoryDetails->GetErrorCodeString(*this) : UTF8TEXTVIEW(""))
134 Вызывает Writer.AddString(UTF8TEXTVIEW("ModuleIdString"), MandatoryDetails ? MandatoryDetails->GetModuleIdString(*this) : UTF8TEXTVIEW(""))
135 Вызывает Writer.AddInteger(UTF8TEXTVIEW("ErrorCode"), ErrorCode)
136 Вызывает Writer.AddInteger(UTF8TEXTVIEW("ModuleId"), ModuleId)
```

<a id="sym-1189635"></a>

## UE::UnifiedError::FError::SerializeDetails

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 139 · function

```
const FMandatoryErrorDetails * UE::UnifiedError::FError::SerializeDetails(FCbWriter & Writer,const EDetailFilter DetailFilter,bool bIncludeRoot) const
```

AST · строки 139–160

```
141 Объявляет — const IErrorDetails* Root = nullptr;
143 Объявляет — TArray<const IErrorDetails*> Details;
144 Цикл — for (const IErrorDetails* DetailsIt = ErrorDetails.GetReference(); DetailsIt != nullptr; DetailsIt = DetailsIt->GetInnerErrorDetails())
146   Если (DetailsIt->ShouldInclude(DetailFilter))
148     Вызывает Details.Add(DetailsIt)
151 Вызывает Algo::Reverse(Details)
152 Вызывает Writer.BeginArray(ANSITEXTVIEW("Details"))
153 Перебор — for (const IErrorDetails* DetailsIt : Details)
155   Вызывает DetailsIt->SerializeToCompactBinary(Writer)
157 Вызывает Writer.EndArray()
159 Возвращает static_cast<const FMandatoryErrorDetails*>(Details.Num() ? Details[0] : nullptr)
```

<a id="sym-1189636"></a>

## UE::UnifiedError::FError::SerializeToJsonString

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 162 · function

```
FString UE::UnifiedError::FError::SerializeToJsonString(const EDetailFilter DetailFilter) const
```

AST · строки 162–174

```
164 Объявляет — FCbWriter Writer;
165 Вызывает Writer.BeginObject()
166 Вызывает SerializeToCompactBinary(Writer, DetailFilter)
167 Вызывает Writer.EndObject()
168 Объявляет — TArray<char, TInlineAllocator<1024>> ScratchBuffer;
169 Вызывает ScratchBuffer.AddUninitialized((int32)Writer.GetSaveSize())
170 Объявляет — FCbFieldViewIterator AsCb = Writer.Save(MakeMemoryView(ScratchBuffer));
171 Объявляет — TStringBuilder<1024> Text;
172 Вызывает CompactBinaryToCompactJson(AsCb, Text)
173 Возвращает Text.ToString()
```

<a id="sym-1189637"></a>

## UE::UnifiedError::FError::SerializeToJsonForAnalytics

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 176 · function

```
FString UE::UnifiedError::FError::SerializeToJsonForAnalytics() const
```

Возвращает результат SerializeToJsonString с аргументами EDetailFilter::IncludeInAnalytics. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает SerializeToJsonString(EDetailFilter::IncludeInAnalytics)
```

<a id="sym-1189638"></a>

## UE::UnifiedError::FError::GetErrorDetails

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 181 · function

```
TRefCountPtr<const IErrorDetails> UE::UnifiedError::FError::GetErrorDetails(uint64 DeclarationHash) const
```

AST · строки 181–192

```
183 Цикл — for (const IErrorDetails* CurrentIt = ErrorDetails; CurrentIt != nullptr; CurrentIt = CurrentIt->GetInnerErrorDetails())
185   Если (CurrentIt->GetErrorDetailsTypeId() == DeclarationHash)
188     Возвращает { CurrentIt }
191 Возвращает nullptr
```

<a id="sym-1189639"></a>

## UE::UnifiedError::SerializeForLog

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 194 · function

```
void UE::UnifiedError::SerializeForLog(FCbWriter & Writer,const FError & Error)
```

AST · строки 194–199

```
196 Вызывает Writer.BeginObject()
197 Вызывает Error.SerializeToCompactBinary(Writer, EDetailFilter::IncludeInLogMessage)
198 Вызывает Writer.EndObject()
```

<a id="sym-1189640"></a>

## SerializeForError

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 203 · function

```
void SerializeForError(FCbWriter & Writer,const FText & Value)
```

AST · строки 203–206

```
205 Вызывает Writer.AddString(Value.ToString())
```

<a id="sym-1189641"></a>

## UE::UnifiedError::FErrorDetailsRegistry::RegisterDetails

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 212 · function

```
void UE::UnifiedError::FErrorDetailsRegistry::RegisterDetails(uint64 DeclarationHash,FUtf8StringView ErrorDetailsName,TFunction<IErrorDetails * ()> CreationFunction)
```

Передаёт управление CreateFunctions.Add с аргументами DeclarationHash, FRegisteredDetails{ .Name = ErrorDetailsName, .CreateFunction = CreationFunction }. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает CreateFunctions.Add(DeclarationHash, FRegisteredDetails{ .Name = ErrorDetailsName, .CreateFunction = CreationFunction })
```

<a id="sym-1189642"></a>

## UE::UnifiedError::ErrorRegistry::FErrorRegistry::FErrorRegistry

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 224 · function

```
UE::UnifiedError::ErrorRegistry::FErrorRegistry::FErrorRegistry()
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1189643"></a>

## UE::UnifiedError::ErrorRegistry::FErrorRegistry::RegisterModule

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 227 · prototype

```
uint32 UE::UnifiedError::ErrorRegistry::FErrorRegistry::RegisterModule(const FAnsiStringView ModuleName)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189645)

<a id="sym-1189644"></a>

## UE::UnifiedError::ErrorRegistry::FErrorRegistry::RegisterErrorCode

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 229 · prototype

```
int32 UE::UnifiedError::ErrorRegistry::FErrorRegistry::RegisterErrorCode(const FAnsiStringView ErrorName,int32 ModuleId,int32 ErrorCode)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189646)

<a id="sym-1189645"></a>

## UE::UnifiedError::ErrorRegistry::FErrorRegistry::RegisterModule

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 237 · function

```
uint32 UE::UnifiedError::ErrorRegistry::FErrorRegistry::RegisterModule(const FAnsiStringView ModuleName)
```

AST · строки 237–244

```
240 Объявляет — uint32 ModuleId = GetTypeHash(ModuleName);
241 Вызывает checkf(ModuleNameMap.Contains(ModuleId) == false, TEXT("Module %s and %s are trying to register under module id %d"), ANSI_TO_TCHAR(ModuleName.GetData()), ANSI_TO_TCHAR(*ModuleNameMap.FindRef(ModuleId)), ModuleId)
242 Вызывает ModuleNameMap.Add(ModuleId, ModuleName.GetData())
243 Возвращает ModuleId
```

<a id="sym-1189646"></a>

## UE::UnifiedError::ErrorRegistry::FErrorRegistry::RegisterErrorCode

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 246 · function

```
int32 UE::UnifiedError::ErrorRegistry::FErrorRegistry::RegisterErrorCode(const FAnsiStringView ErrorName,int32 ModuleId,int32 ErrorCode)
```

AST · строки 246–252

```
248 Объявляет — TPair<int32, int32> CombinedErrorId(ModuleId, ErrorCode);
249 Вызывает checkf(ErrorCodeNameMap.Contains(CombinedErrorId) == false, TEXT("Error %s and %s are trying to register under same error code moduleid:%d errorcode:%d"), ANSI_TO_TCHAR(ErrorName.GetData()), ANSI_TO_TCHAR(*ErrorCodeNameMap.FindRef(CombinedErrorId)), ModuleId, ErrorCode)
250 Вызывает ErrorCodeNameMap.Add(CombinedErrorId, ErrorName.GetData())
251 Возвращает ErrorCode
```

<a id="sym-1189647"></a>

## UE::UnifiedError::ErrorRegistry::RegisterModule

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 256 · function

```
uint32 UE::UnifiedError::ErrorRegistry::RegisterModule(const FUtf8StringView ModuleName)
```

Возвращает результат GetTypeHash с аргументами ModuleName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–260

```
258 Возвращает GetTypeHash(ModuleName)
```

<a id="sym-1189648"></a>

## UE::UnifiedError::ErrorRegistry::RegisterErrorCode

Source/Runtime/Core/Private/Experimental/UnifiedError/UnifiedError.cpp, строка 262 · function

```
int32 UE::UnifiedError::ErrorRegistry::RegisterErrorCode(const FUtf8StringView ErrorName,int32 ModuleId,int32 ErrorCode)
```

AST · строки 262–266

```
264 Возвращает ErrorCode
```

<a id="sym-1189649"></a>

## IModularFeatures::Get

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 9 · function

```
IModularFeatures & IModularFeatures::Get()
```

Границы Ctags · строки 9–14

```
12 Объявляет — static FModularFeatures ModularFeatures;
13 Возвращает ModularFeatures
```

<a id="sym-1189650"></a>

## FModularFeatures::LockModularFeatureList

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 16 · function

```
void FModularFeatures::LockModularFeatureList()
```

Передаёт управление ModularFeaturesMapCriticalSection.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает ModularFeaturesMapCriticalSection.Lock()
```

<a id="sym-1189651"></a>

## FModularFeatures::UnlockModularFeatureList

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 21 · function

```
void FModularFeatures::UnlockModularFeatureList()
```

Передаёт управление ModularFeaturesMapCriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает ModularFeaturesMapCriticalSection.Unlock()
```

<a id="sym-1189652"></a>

## FModularFeatures::GetModularFeatureImplementationCount

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 26 · function

```
int32 FModularFeatures::GetModularFeatureImplementationCount(const FName Type)
```

Возвращает результат ModularFeaturesMap.Num с аргументами  Type . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–31

```
30 Возвращает ModularFeaturesMap.Num( Type )
```

<a id="sym-1189653"></a>

## FModularFeatures::GetModularFeatureImplementation

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 33 · function

```
IModularFeature * FModularFeatures::GetModularFeatureImplementation(const FName Type,const int32 Index)
```

AST · строки 33–52

```
37 Объявляет — IModularFeature* ModularFeature = nullptr;
39 Объявляет — int32 CurrentIndex = 0;
40 Цикл — for( TMultiMap< FName, class IModularFeature* >::TConstKeyIterator It( ModularFeaturesMap, Type ); It; ++It )
42   Если ( Index == CurrentIndex )
44     Записывает в ModularFeature значение It.Value()
45     Выходит из ближайшего цикла или switch — break;
48   Операция — ++CurrentIndex
51 Возвращает ModularFeature
```

<a id="sym-1189654"></a>

## FModularFeatures::RegisterModularFeature

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 55 · function

```
void FModularFeatures::RegisterModularFeature(const FName Type,IModularFeature * ModularFeature)
```

AST · строки 55–64

```
57 Вызывает check(ModularFeature != nullptr)
58 Вызывает check(Type.IsValid())
60 Объявляет — UE::TScopeLock ScopeLock(ModularFeaturesMapCriticalSection);
62 Вызывает ModularFeaturesMap.AddUnique( Type, ModularFeature )
63 Вызывает ModularFeatureRegisteredEvent.Broadcast( Type, ModularFeature )
```

<a id="sym-1189655"></a>

## FModularFeatures::UnregisterModularFeature

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 67 · function

```
void FModularFeatures::UnregisterModularFeature(const FName Type,IModularFeature * ModularFeature)
```

AST · строки 67–80

```
69 Если (ModularFeature == nullptr)
71   Завершает вызов без значения
74 Вызывает check(Type.IsValid())
76 Объявляет — UE::TScopeLock ScopeLock(ModularFeaturesMapCriticalSection);
78 Вызывает ModularFeaturesMap.RemoveSingle( Type, ModularFeature )
79 Вызывает ModularFeatureUnregisteredEvent.Broadcast( Type, ModularFeature )
```

<a id="sym-1189656"></a>

## FModularFeatures::OnModularFeatureRegistered

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 82 · function

```
IModularFeatures::FOnModularFeatureRegistered & FModularFeatures::OnModularFeatureRegistered()
```

Границы Ctags · строки 82–85

```
84 Возвращает ModularFeatureRegisteredEvent
```

<a id="sym-1189657"></a>

## FModularFeatures::OnModularFeatureUnregistered

Source/Runtime/Core/Private/Features/ModularFeatures.cpp, строка 87 · function

```
IModularFeatures::FOnModularFeatureUnregistered & FModularFeatures::OnModularFeatureUnregistered()
```

Границы Ctags · строки 87–90

```
89 Возвращает ModularFeatureUnregisteredEvent
```

<a id="sym-1189658"></a>

## FModularFeatures::GetModularFeatureImplementationCount

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 22 · prototype

```
int32 FModularFeatures::GetModularFeatureImplementationCount(const FName Type)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189652)

Комментарий исходника

```
IModularFeatures interface
```

<a id="sym-1189659"></a>

## FModularFeatures::GetModularFeatureImplementation

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 23 · prototype

```
IModularFeature * FModularFeatures::GetModularFeatureImplementation(const FName Type,const int32 Index)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189653)

<a id="sym-1189660"></a>

## FModularFeatures::RegisterModularFeature

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 24 · prototype

```
void FModularFeatures::RegisterModularFeature(const FName Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189654)

<a id="sym-1189661"></a>

## FModularFeatures::UnregisterModularFeature

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 25 · prototype

```
void FModularFeatures::UnregisterModularFeature(const FName Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189655)

<a id="sym-1189662"></a>

## FModularFeatures::DECLARE_DERIVED_EVENT

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 26 · prototype

```
FModularFeatures::DECLARE_DERIVED_EVENT(FModularFeatures,IModularFeatures::FOnModularFeatureRegistered,FOnModularFeatureRegistered)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1189663"></a>

## FModularFeatures::OnModularFeatureRegistered

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 27 · prototype

```
IModularFeatures::FOnModularFeatureRegistered & FModularFeatures::OnModularFeatureRegistered()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189656)

<a id="sym-1189664"></a>

## FModularFeatures::DECLARE_DERIVED_EVENT

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 28 · prototype

```
FModularFeatures::DECLARE_DERIVED_EVENT(FModularFeatures,IModularFeatures::FOnModularFeatureUnregistered,FOnModularFeatureUnregistered)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1189665"></a>

## FModularFeatures::OnModularFeatureUnregistered

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 29 · prototype

```
IModularFeatures::FOnModularFeatureUnregistered & FModularFeatures::OnModularFeatureUnregistered()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189657)

<a id="sym-1189666"></a>

## FModularFeatures::LockModularFeatureList

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 30 · prototype

```
void FModularFeatures::LockModularFeatureList()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189650)

<a id="sym-1189667"></a>

## FModularFeatures::UnlockModularFeatureList

Source/Runtime/Core/Private/Features/ModularFeatures.h, строка 31 · prototype

```
void FModularFeatures::UnlockModularFeatureList()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189651)

<a id="sym-1189668"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 27 · prototype

```
CSV_DEFINE_CATEGORY(FileCache,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1189669"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStreamingFileCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1189670"></a>

## StrongBlockIdentifier::StrongBlockIdentifier

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 56 · function

```
StrongBlockIdentifier::StrongBlockIdentifier()
```

AST · строки 56–56

```
56 Инициализирует — : Id(InvalidHandle)
56 Пустое тело функции.
```

<a id="sym-1189671"></a>

## StrongBlockIdentifier::StrongBlockIdentifier

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 57 · function

```
StrongBlockIdentifier::StrongBlockIdentifier(int32 SetId)
```

AST · строки 57–57

```
57 Инициализирует — : Id(SetId)
57 Пустое тело функции.
```

<a id="sym-1189672"></a>

## StrongBlockIdentifier::IsValid

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 59 · function

```
bool StrongBlockIdentifier::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда InvalidHandle.

AST · строки 59–59

```
59 Возвращает Id != InvalidHandle
```

<a id="sym-1189673"></a>

## StrongBlockIdentifier::Get

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 60 · function

```
int32 StrongBlockIdentifier::Get() const
```

AST · строки 60–60

```
60 Вызывает checkSlow(IsValid())
60 Возвращает Id
```

<a id="sym-1189674"></a>

## StrongBlockIdentifier::operator ++

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 62 · function

```
StrongBlockIdentifier & StrongBlockIdentifier::operator ++()
```

Границы Ctags · строки 62–62

```
62 Записывает в Id значение Id + 1
62 Возвращает *this
```

<a id="sym-1189675"></a>

## StrongBlockIdentifier::operator --

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 63 · function

```
StrongBlockIdentifier & StrongBlockIdentifier::operator --()
```

Границы Ctags · строки 63–63

```
63 Записывает в Id значение Id - 1
63 Возвращает *this
```

<a id="sym-1189676"></a>

## StrongBlockIdentifier::operator ++

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 64 · function

```
StrongBlockIdentifier StrongBlockIdentifier::operator ++(int)
```

AST с фрагментами · строки 64–64

```
64 Объявляет — StrongBlockIdentifier Temp(*this);
64 Фрагмент с неоднозначным синтаксисом — operator++()
64 Операция — ;
64 Возвращает Temp
```

<a id="sym-1189677"></a>

## StrongBlockIdentifier::operator --

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 65 · function

```
StrongBlockIdentifier StrongBlockIdentifier::operator --(int)
```

AST с фрагментами · строки 65–65

```
65 Объявляет — StrongBlockIdentifier Temp(*this);
65 Фрагмент с неоднозначным синтаксисом — operator--()
65 Операция — ;
65 Возвращает Temp
```

<a id="sym-1189678"></a>

## StrongBlockIdentifier::GetSize

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 68 · function

```
int64 StrongBlockIdentifier::GetSize()
```

AST · строки 68–68

```
68 Возвращает ((int64)GFileCacheBlockSizeKB * 1024)
```

<a id="sym-1189679"></a>

## StrongBlockIdentifier::GetOffset

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 69 · function

```
int64 StrongBlockIdentifier::GetOffset() const
```

AST · строки 69–69

```
69 Вызывает checkSlow(IsValid())
69 Возвращает (int64)Id * GetSize()
```

<a id="sym-1189680"></a>

## StrongBlockIdentifier::GetSize

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 73 · function

```
int64 StrongBlockIdentifier::GetSize(int64 FileSize) const
```

AST · строки 73–73

```
73 Вызывает checkSlow(IsValid())
73 Возвращает FMath::Min(GetSize(), FileSize - GetOffset())
```

<a id="sym-1189681"></a>

## GetTypeHash

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 75 · function

```
uint32 GetTypeHash(const StrongBlockIdentifier<Parameter> & Info)
```

Возвращает результат GetTypeHash с аргументами Info.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает GetTypeHash(Info.Id)
```

<a id="sym-1189682"></a>

## StrongBlockIdentifier::operator ==

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 77 · function

```
bool StrongBlockIdentifier::operator ==(const StrongBlockIdentifier<Parameter> & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 77–77

```
77 Возвращает Id == Other.Id
```

<a id="sym-1189683"></a>

## StrongBlockIdentifier::operator !=

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 78 · function

```
bool StrongBlockIdentifier::operator !=(const StrongBlockIdentifier<Parameter> & Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 78–78

```
78 Возвращает Id != Other.Id
```

<a id="sym-1189684"></a>

## FFileCache::FFileCache

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 98 · prototype

```
FFileCache::FFileCache(int32 NumSlots)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189714)

<a id="sym-1189685"></a>

## FFileCache::~FFileCache

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 100 · function

```
FFileCache::~FFileCache()
```

Передаёт управление FMemory::Free с аргументами Memory. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает FMemory::Free(Memory)
```

<a id="sym-1189686"></a>

## FFileCache::GetSlotMemory

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 105 · function

```
uint8 * FFileCache::GetSlotMemory(CacheSlotID SlotID)
```

AST · строки 105–110

```
107 Вызывает check(SlotID.Get() < SlotInfo.Num() - 1)
108 Вызывает check(IsSlotLocked(SlotID))
109 Возвращает Memory + SlotID.Get() * CacheSlotID::GetSize()
```

<a id="sym-1189687"></a>

## FFileCache::AcquireAndLockSlot

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 112 · prototype

```
CacheSlotID FFileCache::AcquireAndLockSlot(FFileCacheHandle * InHandle,CacheLineID InLineID)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189716)

<a id="sym-1189688"></a>

## FFileCache::IsSlotLocked

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 113 · prototype

```
bool FFileCache::IsSlotLocked(CacheSlotID InSlotID) const
```

[Разбор связанной реализации](symbols-1190.md#sym-1189717)

<a id="sym-1189689"></a>

## FFileCache::LockSlot

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 114 · prototype

```
void FFileCache::LockSlot(CacheSlotID InSlotID)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189718)

<a id="sym-1189690"></a>

## FFileCache::UnlockSlot

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 115 · prototype

```
void FFileCache::UnlockSlot(CacheSlotID InSlotID)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189719)

<a id="sym-1189691"></a>

## FFileCache::EvictAll

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 118 · prototype

```
bool FFileCache::EvictAll(FFileCacheHandle * InFile=nullptr)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189720)

Комментарий исходника

```
if InFile is null, will evict all slots
```

<a id="sym-1189692"></a>

## FFileCache::FlushCompletedRequests

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 120 · prototype

```
void FFileCache::FlushCompletedRequests()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189721)

<a id="sym-1189693"></a>

## FFileCache::EvictFileCacheFromConsole

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 131 · function

```
void FFileCache::EvictFileCacheFromConsole()
```

Передаёт управление EvictAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает EvictAll()
```

<a id="sym-1189694"></a>

## FFileCache::PushCompletedRequest

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 136 · function

```
void FFileCache::PushCompletedRequest(IAsyncReadRequest * Request)
```

AST · строки 136–153

```
138 Вызывает check(Request)
139 Вызывает CompletedRequests.Push(Request)
140 Если (((uint32)CompletedRequestsCounter.Increment() % 32u) == 0u)
142   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this]() { while (IAsyncReadRequest* CompletedRequest = this->CompletedRequests.Pop()) { // Requests are added to this list from the completed callback, but the final completion flag is not set until after callback is finished // This means that there's a narrow window where the request is not technically considered to be complete yet verify(CompletedRequest->WaitCompletion()); delete CompletedRequest; } }, TStatId())
```

<a id="sym-1189695"></a>

## FFileCache::PushCompletedRequest::__anon504f6da20102

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 143 · function

```
FFileCache::PushCompletedRequest::__anon504f6da20102()
```

Лямбда AST · строки 143–151

```
142 Захват лямбды — [this]
144 Цикл с условием — while (IAsyncReadRequest* CompletedRequest = this->CompletedRequests.Pop())
148   Вызывает verify(CompletedRequest->WaitCompletion())
149   Операция — delete CompletedRequest
```

<a id="sym-1189696"></a>

## FFileCache::UnlinkSlot

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 155 · function

```
void FFileCache::UnlinkSlot(int32 SlotIndex)
```

AST · строки 155–162

```
157 Вызывает check(SlotIndex != 0)
158 Объявляет — FSlotInfo& Info = SlotInfo[SlotIndex];
159 Записывает в SlotInfo[Info.PrevSlotIndex].NextSlotIndex значение Info.NextSlotIndex
160 Записывает в SlotInfo[Info.NextSlotIndex].PrevSlotIndex значение Info.PrevSlotIndex
161 Записывает в Info.NextSlotIndex значение Info.PrevSlotIndex = SlotIndex
```

<a id="sym-1189697"></a>

## FFileCache::LinkSlotTail

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 164 · function

```
void FFileCache::LinkSlotTail(int32 SlotIndex)
```

AST · строки 164–176

```
166 Вызывает check(SlotIndex != 0)
167 Объявляет — FSlotInfo& HeadInfo = SlotInfo[0];
168 Объявляет — FSlotInfo& Info = SlotInfo[SlotIndex];
169 Вызывает check(Info.NextSlotIndex == SlotIndex)
170 Вызывает check(Info.PrevSlotIndex == SlotIndex)
172 Записывает в Info.NextSlotIndex значение 0
173 Записывает в Info.PrevSlotIndex значение HeadInfo.PrevSlotIndex
174 Записывает в SlotInfo[HeadInfo.PrevSlotIndex].NextSlotIndex значение SlotIndex
175 Записывает в HeadInfo.PrevSlotIndex значение SlotIndex
```

<a id="sym-1189698"></a>

## FFileCache::LinkSlotHead

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 178 · function

```
void FFileCache::LinkSlotHead(int32 SlotIndex)
```

AST · строки 178–190

```
180 Вызывает check(SlotIndex != 0)
181 Объявляет — FSlotInfo& HeadInfo = SlotInfo[0];
182 Объявляет — FSlotInfo& Info = SlotInfo[SlotIndex];
183 Вызывает check(Info.NextSlotIndex == SlotIndex)
184 Вызывает check(Info.PrevSlotIndex == SlotIndex)
186 Записывает в Info.NextSlotIndex значение HeadInfo.NextSlotIndex
187 Записывает в Info.PrevSlotIndex значение 0
188 Записывает в SlotInfo[HeadInfo.NextSlotIndex].PrevSlotIndex значение SlotIndex
189 Записывает в HeadInfo.NextSlotIndex значение SlotIndex
```

<a id="sym-1189699"></a>

## GetCache

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 207 · function

```
FFileCache & GetCache()
```

Границы Ctags · строки 207–211

```
209 Объявляет — static FFileCache TheCache(GNumFileCacheBlocks);
210 Возвращает TheCache
```

<a id="sym-1189700"></a>

## FFileCacheHandle::FFileCacheHandle

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 219 · prototype

```
FFileCacheHandle::FFileCacheHandle(IAsyncReadFileHandle * InHandle,int64 InBaseOffset)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189723)

<a id="sym-1189701"></a>

## FFileCacheHandle::GetBlock

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 231 · function

```
PRAGMA_DISABLE_UNSAFE_TYPECAST_WARNINGS BlockIDType FFileCacheHandle::GetBlock(int64 Offset)
```

AST · строки 231–234

```
233 Возвращает BlockIDType(FMath::DivideAndRoundDown(Offset, BlockIDType::GetSize()))
```

<a id="sym-1189702"></a>

## FFileCacheHandle::GetNumBlocks

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 237 · function

```
PRAGMA_RESTORE_UNSAFE_TYPECAST_WARNINGS int32 FFileCacheHandle::GetNumBlocks(int64 Offset,int64 Size)
```

AST · строки 237–242

```
239 Объявляет — BlockIDType FirstBlock = GetBlock<BlockIDType>(Offset);
240 Объявляет — BlockIDType LastBlock = GetBlock<BlockIDType>(Offset + Size - 1);
241 Возвращает (LastBlock.Get() - FirstBlock.Get()) + 1
```

<a id="sym-1189703"></a>

## FFileCacheHandle::GetBlockOffset

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 245 · function

```
int64 FFileCacheHandle::GetBlockOffset(int64 Offset)
```

AST · строки 245–248

```
247 Возвращает Offset - FMath::DivideAndRoundDown(Offset, BlockIDType::GetSize()) * BlockIDType::GetSize()
```

<a id="sym-1189704"></a>

## FFileCacheHandle::GetBlockSize

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 251 · function

```
int64 FFileCacheHandle::GetBlockSize(int64 Offset,int64 Size)
```

AST · строки 251–255

```
253 Объявляет — int64 OffsetInBlock = GetBlockOffset<BlockIDType>(Offset);
254 Возвращает FMath::Min((int64)(BlockIDType::BlockSize - OffsetInBlock), Size - Offset)
```

<a id="sym-1189705"></a>

## FFileCacheHandle::ReadData

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 257 · prototype

```
IMemoryReadStreamRef FFileCacheHandle::ReadData(FGraphEventArray & OutCompletionEvents,int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags Priority)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189742)

<a id="sym-1189706"></a>

## FFileCacheHandle::PreloadData

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 258 · prototype

```
FGraphEventRef FFileCacheHandle::PreloadData(const FFileCachePreloadEntry * PreloadEntries,int32 NumEntries,EAsyncIOPriorityAndFlags Priority)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189748)

<a id="sym-1189707"></a>

## FFileCacheHandle::ReadDataUncached

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 260 · prototype

```
IMemoryReadStreamRef FFileCacheHandle::ReadDataUncached(FGraphEventArray & OutCompletionEvents,int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags Priority)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189731)

<a id="sym-1189708"></a>

## FFileCacheHandle::WaitAll

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 262 · prototype

```
void FFileCacheHandle::WaitAll()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189750)

<a id="sym-1189709"></a>

## FFileCacheHandle::Evict

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 264 · prototype

```
void FFileCacheHandle::Evict(CacheLineID Line)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189749)

<a id="sym-1189710"></a>

## FFileCacheHandle::CheckForSizeRequestComplete

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 283 · prototype

```
void FFileCacheHandle::CheckForSizeRequestComplete()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189737)

<a id="sym-1189711"></a>

## FFileCacheHandle::AcquireSlotAndReadLine

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 285 · prototype

```
FValidLineInfo FFileCacheHandle::AcquireSlotAndReadLine(FFileCache & Cache,CacheLineID LineID,EAsyncIOPriorityAndFlags Priority)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189740)

<a id="sym-1189712"></a>

## FFileCacheHandle::ReadLine

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 286 · prototype

```
void FFileCacheHandle::ReadLine(FFileCache & Cache,CacheSlotID SlotID,CacheLineID LineID,EAsyncIOPriorityAndFlags Priority,const FGraphEventRef & CompletionEvent)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189738)

<a id="sym-1189713"></a>

## FileCache_PostIoStoreCompressionBlockSize

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 318 · function

```
void FileCache_PostIoStoreCompressionBlockSize(uint32 InCompressionBlockSize,FString const & InContainerFilePath)
```

AST с фрагментами · строки 318–340

```
320 Если (bFileCacheInitialized.load())
323   Если (InCompressionBlockSize != CacheSlotID::GetSize())
325     Вызывает UE_LOG(LogStreamingFileCache, Warning, TEXT("IoStore container %s has a different block sizes than FileCache (%d vs %" INT64_FMT ")!"), *InContainerFilePath, InCompressionBlockSize, CacheSlotID::GetSize())
326     Вызывает UE_LOGF(LogStreamingFileCache, Warning, "	Check your IoStore compression block size (Project Settings -> 'Package Compression Commandline Options'")
327     Вызывает UE_LOGF(LogStreamingFileCache, Warning, "	and your File Cache block size (fc.BlockSize cvar). They should match!")
329   Завершает вызов без значения
333 Объявляет — uint32 LastBlockSize = GIoStoreCompressionBlockSize.exchange(InCompressionBlockSize);
334 Если (LastBlockSize && // we had a value LastBlockSize != InCompressionBlockSize)
338   Вызывает bIoStoreCompressionBlockSizeMultiple.store(true)
```

<a id="sym-1189714"></a>

## FFileCache::FFileCache

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 344 · function

```
FFileCache::FFileCache(int32 NumSlots)
```

AST с фрагментами · строки 344–399

```
345 Инициализирует — : EvictFileCacheCommand(TEXT("r.VT.EvictFileCache"), TEXT("Evict all the file caches in the VT system."), FConsoleCommandDelegate::CreateRaw(this, &FFileCache::EvictFileCacheFromConsole)) , SizeInBytes(NumSlots * CacheSlotID::GetSize()) , NumFreeSlots(NumSlots) , MinNumFreeSlots(NumSlots)
351 Вызывает LLM_SCOPE(ELLMTag::FileSystem)
353 Ветка препроцессора — #if !UE_BUILD_SHIPPING
358   Объявляет — uint32 IoStoreCompressionBlockSize = GIoStoreCompressionBlockSize.load();
359   Если (bIoStoreCompressionBlockSizeMultiple.load())
361     Вызывает UE_LOGF(LogStreamingFileCache, Warning, "IoStore containers have multiple compression block sizes! This means the FileCache block size must be misaligned with at least one!")
362     Вызывает UE_LOGF(LogStreamingFileCache, Warning, "	Check your IoStore compression block size (Project Settings -> 'Package Compression Commandline Options'")
363     Вызывает UE_LOGF(LogStreamingFileCache, Warning, "	and your File Cache block size (fc.BlockSize cvar). They should match!")
365   Иначе
365     Если (IoStoreCompressionBlockSize && // If we load without any iostore containers (i.e. editor) we don't need to warn. IoStoreCompressionBlockSize != CacheSlotID::GetSize())
368       Вызывает UE_LOG(LogStreamingFileCache, Warning, TEXT("IoStore containers have a different block sizes than FileCache (%d vs %" INT64_FMT ")!"), IoStoreCompressionBlockSize, CacheSlotID::GetSize())
369       Вызывает UE_LOGF(LogStreamingFileCache, Warning, "	Check your IoStore compression block size (Project Settings -> 'Package Compression Commandline Options'")
370       Вызывает UE_LOGF(LogStreamingFileCache, Warning, "	and your File Cache block size (fc.BlockSize cvar). They should match!")
374 Записывает в Memory значение (uint8*)FMemory::Malloc(SizeInBytes)
376 Вызывает SlotInfo.AddUninitialized(NumSlots + 1)
377 Цикл — for (int i = 0; i <= NumSlots; ++i)
379   Объявляет — FSlotInfo& Info = SlotInfo[i];
380   Записывает в Info.Handle значение nullptr
381   Записывает в Info.LineID значение CacheLineID()
382   Записывает в Info.LockCount значение 0
383   Записывает в Info.NextSlotIndex значение i + 1
384   Записывает в Info.PrevSlotIndex значение i - 1
388 Записывает в SlotInfo[0].PrevSlotIndex значение NumSlots
389 Записывает в SlotInfo[NumSlots].NextSlotIndex значение 0
391 Ветка препроцессора — #if !UE_BUILD_SHIPPING
392   Вызывает bFileCacheInitialized.store(true)
395 Вызывает FCoreDelegates::OnBeginFrameRT.AddLambda([this]() { CSV_CUSTOM_STAT(FileCache, NumFreeSlots, NumFreeSlots, ECsvCustomStatOp::Set); CSV_CUSTOM_STAT(FileCache, MinNumFreeSlots, MinNumFreeSlots, ECsvCustomStatOp::Set); })
```

<a id="sym-1189715"></a>

## FFileCache::FFileCache::__anon504f6da20202

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 395 · function

```
FFileCache::FFileCache::__anon504f6da20202()
```

Лямбда AST · строки 395–398

```
395 Захват лямбды — [this]
396 Вызывает CSV_CUSTOM_STAT(FileCache, NumFreeSlots, NumFreeSlots, ECsvCustomStatOp::Set)
397 Вызывает CSV_CUSTOM_STAT(FileCache, MinNumFreeSlots, MinNumFreeSlots, ECsvCustomStatOp::Set)
```

<a id="sym-1189716"></a>

## FFileCache::AcquireAndLockSlot

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 401 · function

```
CacheSlotID FFileCache::AcquireAndLockSlot(FFileCacheHandle * InHandle,CacheLineID InLineID)
```

AST · строки 401–423

```
403 Вызывает check(NumFreeSlots > 0)
404 Операция — --NumFreeSlots
405 Записывает в MinNumFreeSlots значение FMath::Min(MinNumFreeSlots, NumFreeSlots)
407 Объявляет — const int32 SlotIndex = SlotInfo[0].NextSlotIndex;
408 Вызывает check(SlotIndex != 0)
410 Объявляет — FSlotInfo& Info = SlotInfo[SlotIndex];
411 Вызывает check(Info.LockCount == 0)
412 Если (Info.Handle)
414   Вызывает Info.Handle->Evict(Info.LineID)
417 Записывает в Info.LockCount значение 1
418 Записывает в Info.Handle значение InHandle
419 Записывает в Info.LineID значение InLineID
420 Вызывает UnlinkSlot(SlotIndex)
422 Возвращает CacheSlotID(SlotIndex - 1)
```

<a id="sym-1189717"></a>

## FFileCache::IsSlotLocked

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 425 · function

```
bool FFileCache::IsSlotLocked(CacheSlotID InSlotID) const
```

AST · строки 425–430

```
427 Объявляет — const int32 SlotIndex = InSlotID.Get() + 1;
428 Объявляет — const FSlotInfo& Info = SlotInfo[SlotIndex];
429 Возвращает Info.LockCount > 0
```

<a id="sym-1189718"></a>

## FFileCache::LockSlot

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 432 · function

```
void FFileCache::LockSlot(CacheSlotID InSlotID)
```

AST · строки 432–445

```
434 Объявляет — const int32 SlotIndex = InSlotID.Get() + 1;
435 Объявляет — FSlotInfo& Info = SlotInfo[SlotIndex];
436 Объявляет — const int32 PrevLockCount = Info.LockCount;
437 Если (PrevLockCount == 0)
439   Вызывает check(NumFreeSlots > 0)
440   Операция — --NumFreeSlots
441   Записывает в MinNumFreeSlots значение FMath::Min(MinNumFreeSlots, NumFreeSlots)
442   Вызывает UnlinkSlot(SlotIndex)
444 Записывает в Info.LockCount значение PrevLockCount + 1
```

<a id="sym-1189719"></a>

## FFileCache::UnlockSlot

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 447 · function

```
void FFileCache::UnlockSlot(CacheSlotID InSlotID)
```

AST · строки 447–460

```
449 Объявляет — const int32 SlotIndex = InSlotID.Get() + 1;
450 Объявляет — const int32 PrevLockCount = SlotInfo[SlotIndex].LockCount;
451 Вызывает check(PrevLockCount > 0)
452 Если (PrevLockCount == 1)
455   Вызывает LinkSlotTail(SlotIndex)
456   Операция — ++NumFreeSlots
457   Вызывает check(NumFreeSlots < SlotInfo.Num())
459 Записывает в SlotInfo[SlotIndex].LockCount значение PrevLockCount - 1
```

<a id="sym-1189720"></a>

## FFileCache::EvictAll

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 462 · function

```
bool FFileCache::EvictAll(FFileCacheHandle * InFile)
```

AST · строки 462–492

```
464 Вызывает SCOPE_CYCLE_COUNTER(STAT_SFC_EvictAll)
466 Объявляет — FScopeLock Lock(&CriticalSection);
468 Объявляет — bool bAllOK = true;
469 Цикл — for (int SlotIndex = 1; SlotIndex < SlotInfo.Num(); ++SlotIndex)
471   Объявляет — FSlotInfo& Info = SlotInfo[SlotIndex];
472   Если (Info.Handle && ((Info.Handle == InFile) || InFile == nullptr))
474     Если (Info.LockCount == 0)
476       Вызывает Info.Handle->Evict(Info.LineID)
477       Записывает в Info.Handle значение nullptr
478       Записывает в Info.LineID значение CacheLineID()
481       Вызывает UnlinkSlot(SlotIndex)
482       Вызывает LinkSlotHead(SlotIndex)
484     Иначе
486       Записывает в bAllOK значение false
491 Возвращает bAllOK
```

<a id="sym-1189721"></a>

## FFileCache::FlushCompletedRequests

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 494 · function

```
void FFileCache::FlushCompletedRequests()
```

AST · строки 494–501

```
496 Цикл с условием — while (IAsyncReadRequest* Request = CompletedRequests.Pop())
498   Вызывает Request->WaitCompletion()
499   Операция — delete Request
```

<a id="sym-1189722"></a>

## FFileCacheHandle::~FFileCacheHandle

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 503 · function

```
FFileCacheHandle::~FFileCacheHandle()
```

AST · строки 503–523

```
505 Если (SizeRequestEvent)
507   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(SizeRequestEvent)
508   Вызывает SizeRequestEvent.SafeRelease()
511 Если (InnerHandle)
513   Вызывает WaitAll()
515   Объявляет — const bool result = GetCache().EvictAll(this);
516   Вызывает check(result)
519   Вызывает GetCache().FlushCompletedRequests()
521   Операция — delete InnerHandle
```

<a id="sym-1189723"></a>

## FFileCacheHandle::FFileCacheHandle

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 525 · function

```
FFileCacheHandle::FFileCacheHandle(IAsyncReadFileHandle * InHandle,int64 InBaseOffset)
```

AST · строки 525–543

```
526 Инициализирует — : BaseOffset(InBaseOffset) , FileSize(-1) , InnerHandle(InHandle)
530 Объявляет — FGraphEventRef CompletionEvent = FGraphEvent::CreateGraphEvent();
531 Объявляет — FAsyncFileCallBack SizeCallbackFunction = [this, CompletionEvent](bool bWasCancelled, IAsyncReadRequest* Request) { this->FileSize = Request->GetSizeResults(); check(this->FileSize > 0); CompletionEvent->DispatchSubsequents(); GetCache().PushCompletedRequest(Request); };
540 Записывает в SizeRequestEvent значение CompletionEvent
541 Объявляет — IAsyncReadRequest* SizeRequest = InHandle->SizeRequest(&SizeCallbackFunction);
542 Вызывает check(SizeRequest)
```

<a id="sym-1189724"></a>

## FFileCacheHandle::FFileCacheHandle::__anon504f6da20302

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 532 · function

```
FFileCacheHandle::FFileCacheHandle::__anon504f6da20302(bool bWasCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 532–538

```
531 Захват лямбды — [this, CompletionEvent]
533 Записывает в this->FileSize значение Request->GetSizeResults()
534 Вызывает check(this->FileSize > 0)
536 Вызывает CompletionEvent->DispatchSubsequents()
537 Вызывает GetCache().PushCompletedRequest(Request)
```

<a id="sym-1189725"></a>

## FMemoryReadStreamAsyncRequest::FMemoryReadStreamAsyncRequest

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 548 · function

```
FMemoryReadStreamAsyncRequest::FMemoryReadStreamAsyncRequest(IAsyncReadRequest * InRequest,int64 InSize)
```

AST · строки 548–551

```
549 Инициализирует — : Memory(nullptr), Request(InRequest), Size(InSize)
550 Пустое тело функции.
```

<a id="sym-1189726"></a>

## FMemoryReadStreamAsyncRequest::GetReadResults

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 553 · function

```
uint8 * FMemoryReadStreamAsyncRequest::GetReadResults()
```

AST · строки 553–566

```
555 Если (Request)
559   Вызывает check(!Memory)
560   Вызывает Request->WaitCompletion()
561   Записывает в Memory значение Request->GetReadResults()
562   Операция — delete Request
563   Записывает в Request значение nullptr
565 Возвращает Memory
```

<a id="sym-1189727"></a>

## FMemoryReadStreamAsyncRequest::Read

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 568 · function

```
const void * FMemoryReadStreamAsyncRequest::Read(int64 & OutSize,int64 InOffset,int64 InSize)
```

AST · строки 568–574

```
570 Объявляет — const uint8* ResultData = GetReadResults();
571 Вызывает check(InOffset < Size)
572 Записывает в OutSize значение FMath::Min(InSize, Size - InOffset)
573 Возвращает ResultData + InOffset
```

<a id="sym-1189728"></a>

## FMemoryReadStreamAsyncRequest::EnsureReadNonBlocking

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 576 · function

```
void FMemoryReadStreamAsyncRequest::EnsureReadNonBlocking()
```

AST · строки 576–583

```
578 Если (Request)
580   Вызывает check(!Memory)
581   Вызывает Request->EnsureCompletion()
```

<a id="sym-1189729"></a>

## FMemoryReadStreamAsyncRequest::GetSize

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 585 · function

```
int64 FMemoryReadStreamAsyncRequest::GetSize()
```

AST · строки 585–588

```
587 Возвращает Size
```

<a id="sym-1189730"></a>

## FMemoryReadStreamAsyncRequest::~FMemoryReadStreamAsyncRequest

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 590 · function

```
FMemoryReadStreamAsyncRequest::~FMemoryReadStreamAsyncRequest()
```

AST · строки 590–598

```
592 Объявляет — uint8* ResultData = GetReadResults();
593 Если (ResultData)
595   Вызывает FMemory::Free(ResultData)
597 Вызывает check(!Request)
```

<a id="sym-1189731"></a>

## FFileCacheHandle::ReadDataUncached

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 605 · function

```
IMemoryReadStreamRef FFileCacheHandle::ReadDataUncached(FGraphEventArray & OutCompletionEvents,int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags Priority)
```

AST · строки 605–617

```
607 Объявляет — FGraphEventRef CompletionEvent = FGraphEvent::CreateGraphEvent();
609 Объявляет — FAsyncFileCallBack ReadCallbackFunction = [CompletionEvent](bool bWasCancelled, IAsyncReadRequest* Request) { CompletionEvent->DispatchSubsequents(); };
614 Вызывает OutCompletionEvents.Add(CompletionEvent)
615 Объявляет — IAsyncReadRequest* AsyncRequest = InnerHandle->ReadRequest(Offset, BytesToRead, Priority, &ReadCallbackFunction);
616 Возвращает new FMemoryReadStreamAsyncRequest(AsyncRequest, BytesToRead)
```

<a id="sym-1189732"></a>

## FFileCacheHandle::ReadDataUncached::__anon504f6da20402

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 610 · function

```
FFileCacheHandle::ReadDataUncached::__anon504f6da20402(bool bWasCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 610–612

```
609 Захват лямбды — [CompletionEvent]
611 Вызывает CompletionEvent->DispatchSubsequents()
```

<a id="sym-1189733"></a>

## FMemoryReadStreamCache::Read

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 622 · function

```
const void * FMemoryReadStreamCache::Read(int64 & OutSize,int64 InOffset,int64 InSize)
```

AST · строки 622–635

```
624 Объявляет — FFileCache& Cache = GetCache();
626 Объявляет — const int64 Offset = InitialSlotOffset + InOffset;
627 Объявляет — const int64 BlockSize = CacheSlotID::GetSize();
628 Объявляет — const int32 SlotIndex = (int32)FMath::DivideAndRoundDown(Offset, BlockSize);
629 Объявляет — const int32 OffsetInSlot = (int32)(Offset - SlotIndex * BlockSize);
630 Вызывает check(SlotIndex >= 0 && SlotIndex < NumCacheSlots)
631 Объявляет — const void* SlotMemory = Cache.GetSlotMemory(CacheSlots[SlotIndex]);
633 Записывает в OutSize значение FMath::Min(InSize, BlockSize - OffsetInSlot)
634 Возвращает (uint8*)SlotMemory + OffsetInSlot
```

<a id="sym-1189734"></a>

## FMemoryReadStreamCache::GetSize

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 637 · function

```
int64 FMemoryReadStreamCache::GetSize()
```

AST · строки 637–640

```
639 Возвращает Size
```

<a id="sym-1189735"></a>

## FMemoryReadStreamCache::~FMemoryReadStreamCache

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 642 · function

```
FMemoryReadStreamCache::~FMemoryReadStreamCache()
```

AST · строки 642–652

```
644 Объявляет — FFileCache& Cache = GetCache();
645 Объявляет — FScopeLock CacheLock(&Cache.CriticalSection);
646 Цикл — for (int i = 0; i < NumCacheSlots; ++i)
648   Объявляет — const CacheSlotID& SlotID = CacheSlots[i];
649   Вызывает check(SlotID.IsValid())
650   Вызывает Cache.UnlockSlot(SlotID)
```

<a id="sym-1189736"></a>

## FMemoryReadStreamCache::operator delete

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 654 · function

```
void FMemoryReadStreamCache::operator delete(void * InMem)
```

Передаёт управление FMemory::Free с аргументами InMem. Сам вызов записан как отдельная инструкция.

AST · строки 654–657

```
656 Вызывает FMemory::Free(InMem)
```

<a id="sym-1189737"></a>

## FFileCacheHandle::CheckForSizeRequestComplete

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 665 · function

```
void FFileCacheHandle::CheckForSizeRequestComplete()
```

AST · строки 665–677

```
667 Если (SizeRequestEvent && SizeRequestEvent->IsComplete())
669   Вызывает SizeRequestEvent.SafeRelease()
671   Вызывает check(FileSize > 0)
674   Объявляет — const int64 TotalNumSlots = FMath::DivideAndRoundUp(FileSize, (int64)GFileCacheBlockSizeKB * 1024);
675   Вызывает check(TotalNumSlots < MAX_int32)
```

<a id="sym-1189738"></a>

## FFileCacheHandle::ReadLine

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 679 · function

```
void FFileCacheHandle::ReadLine(FFileCache & Cache,CacheSlotID SlotID,CacheLineID LineID,EAsyncIOPriorityAndFlags Priority,const FGraphEventRef & CompletionEvent)
```

AST с фрагментами · строки 679–711

```
681 Вызывает check(FileSize >= 0)
682 Объявляет — const int64 LineSizeInFile = LineID.GetSize(FileSize);
683 Объявляет — const int64 LineOffsetInFile = LineID.GetOffset();
684 Объявляет — uint8* CacheSlotMemory = Cache.GetSlotMemory(SlotID);
686 Если (LineSizeInFile <= 0)
690   Вызывает UE_LOGF(LogStreamingFileCache, Warning, "Cache line %d at file offset %" INT64_FMT " lies beyond the end of the file (%" INT64_FMT " bytes), returning zeroed data", LineID.Get(), LineOffsetInFile, FileSize)
692   Вызывает FMemory::Memzero(CacheSlotMemory, CacheSlotID::GetSize())
693   Вызывает CompletionEvent->DispatchSubsequents()
694   Завершает вызов без значения
697 Если (LineSizeInFile < CacheSlotID::GetSize())
700   Вызывает FMemory::Memzero(CacheSlotMemory + LineSizeInFile, CacheSlotID::GetSize() - LineSizeInFile)
704 Объявляет — FAsyncFileCallBack ReadCallbackFunction = [CompletionEvent](bool bWasCancelled, IAsyncReadRequest* Request) { CompletionEvent->DispatchSubsequents(); GetCache().PushCompletedRequest(Request); };
710 Вызывает InnerHandle->ReadRequest(LineOffsetInFile, LineSizeInFile, Priority, &ReadCallbackFunction, CacheSlotMemory)
```

<a id="sym-1189739"></a>

## FFileCacheHandle::ReadLine::__anon504f6da20502

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 705 · function

```
FFileCacheHandle::ReadLine::__anon504f6da20502(bool bWasCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 705–708

```
704 Захват лямбды — [CompletionEvent]
706 Вызывает CompletionEvent->DispatchSubsequents()
707 Вызывает GetCache().PushCompletedRequest(Request)
```

<a id="sym-1189740"></a>

## FFileCacheHandle::AcquireSlotAndReadLine

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 713 · function

```
FFileCacheHandle::FValidLineInfo FFileCacheHandle::AcquireSlotAndReadLine(FFileCache & Cache,CacheLineID LineID,EAsyncIOPriorityAndFlags Priority)
```

AST · строки 713–756

```
715 Вызывает SCOPED_LOADTIMER(FFileCacheHandle_AcquireSlotAndReadLine)
719 Объявляет — FLineInfo& LineInfo = LineInfos.FindOrAdd(LineID.Get());
720 Если (LineInfo.SlotID.IsValid())
722   Возвращает { LineInfo, true }
727 Объявляет — CacheSlotID SlotID = Cache.AcquireAndLockSlot(this, LineID);
729 Объявляет — FLineInfo& LineInfo = LineInfos.FindOrAdd(LineID.Get());
730 Записывает в LineInfo.SlotID значение SlotID
731 Если (LineInfo.PendingRequest.Event)
734   Вызывает check(LineInfo.PendingRequest.Event->IsComplete())
737 Объявляет — FGraphEventRef CompletionEvent = FGraphEvent::CreateGraphEvent();
738 Записывает в LineInfo.PendingRequest.Event значение CompletionEvent
739 Если (FileSize >= 0)
742   Вызывает ReadLine(Cache, SlotID, LineID, Priority, CompletionEvent)
744 Иначе
748   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this, SlotID, LineID, Priority, CompletionEvent] { this->ReadLine(GetCache(), SlotID, LineID, Priority, CompletionEvent); }, TStatId(), SizeRequestEvent)
755 Возвращает { LineInfo, false }
```

<a id="sym-1189741"></a>

## FFileCacheHandle::AcquireSlotAndReadLine::__anon504f6da20602

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 749 · function

```
FFileCacheHandle::AcquireSlotAndReadLine::__anon504f6da20602
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — [this, SlotID, LineID, Priority, CompletionEvent]
750 Вызывает this->ReadLine(GetCache(), SlotID, LineID, Priority, CompletionEvent)
```

<a id="sym-1189742"></a>

## FFileCacheHandle::ReadData

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 758 · function

```
IMemoryReadStreamRef FFileCacheHandle::ReadData(FGraphEventArray & OutCompletionEvents,int64 InOffset,int64 BytesToRead,EAsyncIOPriorityAndFlags Priority)
```

AST с фрагментами · строки 758–823

```
760 Вызывает SCOPE_CYCLE_COUNTER(STAT_SFC_ReadData)
761 Вызывает SCOPED_LOADTIMER(FFileCacheHandle_ReadData)
763 Объявляет — const int64 Offset = BaseOffset + InOffset;
764 Объявляет — const CacheLineID StartLine = GetBlock<CacheLineID>(Offset);
765 Объявляет — const CacheLineID EndLine = GetBlock<CacheLineID>(Offset + BytesToRead - 1);
766 Вызывает check(EndLine.Get() + 1 < MAX_int32)
768 Объявляет — const int32 NumSlotsNeeded = EndLine.Get() + 1 - StartLine.Get();
770 Объявляет — FFileCache& Cache = GetCache();
772 Объявляет — FScopeLock CacheLock(&Cache.CriticalSection);
774 Вызывает CheckForSizeRequestComplete()
776 Если (NumSlotsNeeded > Cache.NumFreeSlots)
779   Вызывает CacheLock.Unlock()
781   Вызывает UE_LOG(LogStreamingFileCache, Verbose, TEXT("ReadData(%" INT64_FMT ", %" INT64_FMT ") is skipping cache, cache is full"), Offset, BytesToRead)
782   Возвращает ReadDataUncached(OutCompletionEvents, Offset, BytesToRead, Priority)
785 Объявляет — const int32 NumCacheSlots = EndLine.Get() + 1 - StartLine.Get();
786 Вызывает check(NumCacheSlots > 0)
787 Объявляет — const uint32 AllocSize = sizeof(FMemoryReadStreamCache) + sizeof(CacheSlotID) * (NumCacheSlots - 1);
788 Объявляет — void* ResultMemory = FMemory::Malloc(AllocSize, alignof(FMemoryReadStreamCache));
789 Объявляет — FMemoryReadStreamCache* Result = new(ResultMemory) FMemoryReadStreamCache();
790 Записывает в Result->NumCacheSlots значение NumCacheSlots
791 Записывает в Result->InitialSlotOffset значение GetBlockOffset<CacheLineID>(Offset)
792 Записывает в Result->Size значение BytesToRead
794 Объявляет — bool bHasPendingSlot = false;
795 Цикл — for (CacheLineID LineID = StartLine; LineID.Get() <= EndLine.Get(); ++LineID)
797   Объявляет — FValidLineInfo ValidLineInfo = AcquireSlotAndReadLine(Cache, LineID, Priority);
799   Объявляет — FLineInfo& LineInfo = ValidLineInfo.LineInfo;
800   Если (ValidLineInfo.bWasValid)
803     Вызывает Cache.LockSlot(LineInfo.SlotID)
806   Вызывает check(LineInfo.SlotID.IsValid())
807   Записывает в Result->CacheSlots[LineID.Get() - StartLine.Get()] значение LineInfo.SlotID
809   Если (LineInfo.PendingRequest.Event && !LineInfo.PendingRequest.Event->IsComplete())
813     Вызывает OutCompletionEvents.Add(LineInfo.PendingRequest.Event)
814     Записывает в bHasPendingSlot значение true
816   Иначе
818     Вызывает LineInfo.PendingRequest.Event.SafeRelease()
822 Возвращает Result
```

<a id="sym-1189743"></a>

## FFileCachePreloadTask::FFileCachePreloadTask

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 827 · function

```
FFileCachePreloadTask::FFileCachePreloadTask(TArray<CacheSlotID> && InLockedSlots)
```

AST · строки 827–827

```
827 Инициализирует — : LockedSlots(InLockedSlots)
827 Пустое тело функции.
```

<a id="sym-1189744"></a>

## FFileCachePreloadTask::DoTask

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 830 · function

```
void FFileCachePreloadTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 830–840

```
832 Объявляет — FFileCache& Cache = GetCache();
833 Объявляет — FScopeLock CacheLock(&Cache.CriticalSection);
834 Цикл — for (int i = 0; i < LockedSlots.Num(); ++i)
836   Объявляет — const CacheSlotID& SlotID = LockedSlots[i];
837   Вызывает check(SlotID.IsValid())
838   Вызывает Cache.UnlockSlot(SlotID)
```

<a id="sym-1189745"></a>

## FFileCachePreloadTask::GetSubsequentsMode

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 842 · function

```
ESubsequentsMode::Type FFileCachePreloadTask::GetSubsequentsMode()
```

Границы Ctags · строки 842–842

```
842 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1189746"></a>

## FFileCachePreloadTask::GetDesiredThread

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 843 · function

```
ENamedThreads::Type FFileCachePreloadTask::GetDesiredThread()
```

Границы Ctags · строки 843–843

```
843 Возвращает ENamedThreads::AnyNormalThreadNormalTask
```

<a id="sym-1189747"></a>

## FFileCachePreloadTask::GetStatId

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 844 · function

```
TStatId FFileCachePreloadTask::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–844

```
844 Возвращает TStatId()
```

<a id="sym-1189748"></a>

## FFileCacheHandle::PreloadData

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 847 · function

```
FGraphEventRef FFileCacheHandle::PreloadData(const FFileCachePreloadEntry * PreloadEntries,int32 NumEntries,EAsyncIOPriorityAndFlags Priority)
```

AST · строки 847–920

```
849 Вызывает SCOPED_LOADTIMER(FFileCacheHandle_PreloadData)
851 Вызывает check(NumEntries > 0)
853 Объявляет — FFileCache& Cache = GetCache();
855 Объявляет — FScopeLock CacheLock(&Cache.CriticalSection);
857 Вызывает CheckForSizeRequestComplete()
859 Объявляет — FGraphEventArray CompletionEvents;
860 Объявляет — TArray<CacheSlotID> LockedSlots;
861 Вызывает LockedSlots.Empty(NumEntries)
863 Объявляет — CacheLineID CurrentLine(0);
864 Объявляет — int64 PrevOffset = -1;
865 Цикл — for (int32 EntryIndex = 0; EntryIndex < NumEntries && Cache.NumFreeSlots > 0; ++EntryIndex)
867   Объявляет — const FFileCachePreloadEntry& Entry = PreloadEntries[EntryIndex];
868   Объявляет — const int64 EntryOffset = BaseOffset + Entry.Offset;
869   Объявляет — const CacheLineID StartLine = GetBlock<CacheLineID>(EntryOffset);
870   Объявляет — const CacheLineID EndLine = GetBlock<CacheLineID>(EntryOffset + Entry.Size - 1);
872   Вызывает check(EndLine.Get() + 1 < MAX_int32)
873   Вызывает checkf(Entry.Offset > PrevOffset, TEXT("Preload entries must be sorted by Offset [%lld, %lld), %lld"), Entry.Offset, Entry.Offset + Entry.Size, PrevOffset)
875   Записывает в PrevOffset значение Entry.Offset
877   Записывает в CurrentLine значение CacheLineID(FMath::Max(CurrentLine.Get(), StartLine.Get()))
878   Цикл с условием — while (CurrentLine.Get() <= EndLine.Get() && Cache.NumFreeSlots > 0)
880     Объявляет — FValidLineInfo ValidLineInfo = AcquireSlotAndReadLine(Cache, CurrentLine, Priority);
882     Объявляет — FLineInfo& LineInfo = ValidLineInfo.LineInfo;
885     Если (!ValidLineInfo.bWasValid)
887       Вызывает LockedSlots.Add(LineInfo.SlotID)
890     Если (LineInfo.PendingRequest.Event && !LineInfo.PendingRequest.Event->IsComplete())
894       Вызывает CompletionEvents.Add(LineInfo.PendingRequest.Event)
896     Иначе
898       Вызывает LineInfo.PendingRequest.Event.SafeRelease()
901     Операция — ++CurrentLine
905 Объявляет — FGraphEventRef CompletionEvent;
906 Если (CompletionEvents.Num() > 0)
908   Записывает в CompletionEvent значение TGraphTask<FFileCachePreloadTask>::CreateTask(&CompletionEvents).ConstructAndDispatchWhenReady(MoveTemp(LockedSlots))
910 Иначе
910   Если (LockedSlots.Num() > 0)
913     Перебор — for (const CacheSlotID& SlotID : LockedSlots)
915       Вызывает Cache.UnlockSlot(SlotID)
919 Возвращает CompletionEvent
```

<a id="sym-1189749"></a>

## FFileCacheHandle::Evict

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 922 · function

```
void FFileCacheHandle::Evict(CacheLineID LineID)
```

AST · строки 922–935

```
924 Объявляет — FLineInfo* LineInfo = LineInfos.Find(LineID.Get());
925 Если (LineInfo != nullptr)
927   Если (LineInfo->PendingRequest.Event)
929     Вызывает check(LineInfo->PendingRequest.Event->IsComplete())
930     Вызывает LineInfo->PendingRequest.Event.SafeRelease()
933   Вызывает LineInfos.Remove(LineID.Get())
```

<a id="sym-1189750"></a>

## FFileCacheHandle::WaitAll

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 937 · function

```
void FFileCacheHandle::WaitAll()
```

AST · строки 937–948

```
939 Перебор — for (TPair<int32, FLineInfo>& Pair : LineInfos)
941   Объявляет — FLineInfo& LineInfo = Pair.Value;
942   Если (LineInfo.PendingRequest.Event)
944     Вызывает check(LineInfo.PendingRequest.Event->IsComplete())
945     Вызывает LineInfo.PendingRequest.Event.SafeRelease()
```

<a id="sym-1189751"></a>

## IFileCacheHandle::EvictAll

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 950 · function

```
void IFileCacheHandle::EvictAll()
```

AST · строки 950–953

```
952 Вызывает GetCache().EvictAll()
```

<a id="sym-1189752"></a>

## IFileCacheHandle::CreateFileCacheHandle

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 955 · function

```
IFileCacheHandle * IFileCacheHandle::CreateFileCacheHandle(const TCHAR * InFileName,int64 InBaseOffset)
```

AST · строки 955–966

```
957 Вызывает SCOPE_CYCLE_COUNTER(STAT_SFC_CreateHandle)
959 Объявляет — IAsyncReadFileHandle* FileHandle = FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(InFileName);
960 Если (!FileHandle)
962   Возвращает nullptr
965 Возвращает new FFileCacheHandle(FileHandle, InBaseOffset)
```

<a id="sym-1189753"></a>

## IFileCacheHandle::CreateFileCacheHandle

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 968 · function

```
IFileCacheHandle * IFileCacheHandle::CreateFileCacheHandle(IAsyncReadFileHandle * FileHandle,int64 InBaseOffset)
```

AST · строки 968–980

```
970 Вызывает SCOPE_CYCLE_COUNTER(STAT_SFC_CreateHandle)
972 Если (FileHandle != nullptr)
974   Возвращает new FFileCacheHandle(FileHandle, InBaseOffset)
976 Иначе
978   Возвращает nullptr
```

<a id="sym-1189754"></a>

## IFileCacheHandle::GetFileCacheSize

Source/Runtime/Core/Private/FileCache/FileCache.cpp, строка 982 · function

```
int64 IFileCacheHandle::GetFileCacheSize()
```

AST · строки 982–985

```
984 Возвращает GetCache().SizeInBytes
```

<a id="sym-1189755"></a>

## FramePro::DebugWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 48 · prototype

```
void FramePro::DebugWrite(const char * p_str,...)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190243)

Комментарий исходника

```
------------------------------------------------------------------------
```

<a id="sym-1189756"></a>

## FramePro::CheckedAllocator::CheckedAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 54 · function

```
FramePro::CheckedAllocator::CheckedAllocator()
```

AST · строки 54–57

```
55 Инициализирует — : mp_Allocator(NULL)
56 Пустое тело функции.
```

<a id="sym-1189757"></a>

## FramePro::CheckedAllocator::HasAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 59 · function

```
bool FramePro::CheckedAllocator::HasAllocator() const
```

Результат определяет оператор != для левого операнда mp_Allocator и правого операнда NULL.

AST · строки 59–62

```
61 Возвращает mp_Allocator != NULL
```

<a id="sym-1189758"></a>

## FramePro::CheckedAllocator::SetAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 64 · function

```
void FramePro::CheckedAllocator::SetAllocator(Allocator * p_allocator)
```

Выполняет присваивание mp_Allocator из p_allocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в mp_Allocator значение p_allocator
```

<a id="sym-1189759"></a>

## FramePro::CheckedAllocator::Alloc

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 69 · function

```
void * FramePro::CheckedAllocator::Alloc(size_t size)
```

AST · строки 69–79

```
71 Если (!mp_Allocator)
72   Возвращает NULL
74 Объявляет — void* p = mp_Allocator->Alloc(size);
75 Если (!p)
76   Вызывает HandleOOM()
78 Возвращает p
```

<a id="sym-1189760"></a>

## FramePro::CheckedAllocator::Free

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 81 · function

```
void FramePro::CheckedAllocator::Free(void * p)
```

AST · строки 81–85

```
83 Если (mp_Allocator)
84   Вызывает mp_Allocator->Free(p)
```

<a id="sym-1189761"></a>

## FramePro::CheckedAllocator::HandleOOM

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 88 · function

```
void FramePro::CheckedAllocator::HandleOOM()
```

AST · строки 88–95

```
90 Вызывает DebugWrite("*******************************\n")
91 Вызывает DebugWrite("FramePro: ERROR. Out of memory!\n")
92 Вызывает DebugWrite("*******************************\n")
94 Вызывает DebugBreak()
```

<a id="sym-1189762"></a>

## FramePro::New

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 105 · function

```
T * FramePro::New(Allocator * p_allocator)
```

AST · строки 105–111

```
107 Объявляет — T* p = (T*)p_allocator->Alloc(sizeof(T));
108 Если (p)
109   Операция — new (p)T()
110 Возвращает p
```

<a id="sym-1189763"></a>

## FramePro::New

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 115 · function

```
T * FramePro::New(Allocator * p_allocator,Targ1 arg1)
```

AST · строки 115–121

```
117 Объявляет — T* p = (T*)p_allocator->Alloc(sizeof(T));
118 Если (p)
119   Операция — new (p)T(arg1)
120 Возвращает p
```

<a id="sym-1189764"></a>

## FramePro::New

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 125 · function

```
T * FramePro::New(Allocator * p_allocator,Targ1 arg1,Targ2 arg2,TArg3 arg3)
```

AST · строки 125–131

```
127 Объявляет — T* p = (T*)p_allocator->Alloc(sizeof(T));
128 Если (p)
129   Операция — new (p)T(arg1, arg2, arg3)
130 Возвращает p
```

<a id="sym-1189765"></a>

## FramePro::Delete

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 135 · function

```
void FramePro::Delete(Allocator * p_allocator,T * p)
```

AST · строки 135–139

```
137 Вызывает p->~T()
138 Вызывает p_allocator->Free(p)
```

<a id="sym-1189766"></a>

## FramePro::CreateFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 159 · prototype

```
FRAMEPRO_NO_INLINE FrameProTLS * FramePro::CreateFrameProTLS()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190153)

Комментарий исходника

```
------------------------------------------------------------------------
```

<a id="sym-1189767"></a>

## FramePro::DestroyFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 160 · prototype

```
FRAMEPRO_NO_INLINE void FramePro::DestroyFrameProTLS(FrameProTLS * p_framepro_tls)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190154)

<a id="sym-1189768"></a>

## FramePro::GetFrameProTLSSlot

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 163 · prototype

```
FRAMEPRO_NO_INLINE uint FramePro::GetFrameProTLSSlot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1189769"></a>

## FramePro::GetFrameProTLSSlot

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 165 · function

```
uint FramePro::GetFrameProTLSSlot()
```

AST · строки 165–165

```
165 Возвращает 0
```

<a id="sym-1189770"></a>

## FramePro::GetFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 169 · function

```
FRAMEPRO_FORCE_INLINE FrameProTLS * FramePro::GetFrameProTLS()
```

Границы Ctags · строки 169–173

```
171 Объявляет — FrameProTLS* p_framepro_tls = (FrameProTLS*)Platform::GetTLSValue(GetFrameProTLSSlot());
172 Возвращает p_framepro_tls ? p_framepro_tls : CreateFrameProTLS()
```

<a id="sym-1189771"></a>

## FramePro::TryGetFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 176 · function

```
FRAMEPRO_FORCE_INLINE FrameProTLS * FramePro::TryGetFrameProTLS()
```

Границы Ctags · строки 176–179

```
178 Возвращает (FrameProTLS*)Platform::GetTLSValue(GetFrameProTLSSlot())
```

<a id="sym-1189772"></a>

## FramePro::ClearFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 182 · function

```
FRAMEPRO_FORCE_INLINE void FramePro::ClearFrameProTLS()
```

AST · строки 182–185

```
184 Вызывает Platform::SetTLSValue(GetFrameProTLSSlot(), NULL)
```

<a id="sym-1189773"></a>

## FramePro::IsPow2

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 188 · function

```
bool FramePro::IsPow2(int value)
```

AST · строки 188–191

```
190 Возвращает (value & (value-1)) == 0
```

<a id="sym-1189774"></a>

## FramePro::AlignUpPow2

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 194 · function

```
int FramePro::AlignUpPow2(int value,int alignment)
```

AST · строки 194–199

```
196 Вызывает FRAMEPRO_ASSERT(IsPow2(alignment))
197 Объявляет — int mask = alignment - 1;
198 Возвращает (value + mask) & ~mask
```

<a id="sym-1189775"></a>

## FramePro::FramePro_Min

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 203 · function

```
T FramePro::FramePro_Min(T a,T b)
```

AST · строки 203–206

```
205 Возвращает a < b ? a : b
```

<a id="sym-1189776"></a>

## FramePro::FramePro_Max

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 210 · function

```
T FramePro::FramePro_Max(T a,T b)
```

AST · строки 210–213

```
212 Возвращает a > b ? a : b
```

<a id="sym-1189777"></a>

## FramePro::Swap

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 217 · function

```
void FramePro::Swap(T & a,T & b)
```

AST · строки 217–222

```
219 Объявляет — T temp = a;
220 Записывает в a значение b
221 Записывает в b значение temp
```

<a id="sym-1189778"></a>

## FramePro::SPrintf

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 225 · prototype

```
void FramePro::SPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,...)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190242)

Комментарий исходника

```
------------------------------------------------------------------------
```

<a id="sym-1189779"></a>

## FramePro::EventTraceWin32::EventTraceWin32

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 255 · prototype

```
FramePro::EventTraceWin32::EventTraceWin32(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189872)

<a id="sym-1189780"></a>

## FramePro::EventTraceWin32::~EventTraceWin32

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 257 · prototype

```
FramePro::EventTraceWin32::~EventTraceWin32()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189873)

<a id="sym-1189781"></a>

## FramePro::EventTraceWin32::Start

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 259 · prototype

```
bool FramePro::EventTraceWin32::Start(ContextSwitchCallback p_context_switch_callback,void * p_context_switch_callback_param,DynamicString & error)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189874)

<a id="sym-1189782"></a>

## FramePro::EventTraceWin32::Stop

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 261 · prototype

```
void FramePro::EventTraceWin32::Stop()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189875)

<a id="sym-1189783"></a>

## FramePro::EventTraceWin32::Flush

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 263 · prototype

```
void FramePro::EventTraceWin32::Flush()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189876)

<a id="sym-1189784"></a>

## FramePro::EventTraceWin32::Create

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 265 · prototype

```
void * FramePro::EventTraceWin32::Create(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189877)

<a id="sym-1189785"></a>

## FramePro::EventTraceWin32::Destroy

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 267 · prototype

```
void FramePro::EventTraceWin32::Destroy(void * p_context_switch_recorder,Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189878)

<a id="sym-1189786"></a>

## FramePro::EventTraceWin32::Start

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 269 · prototype

```
bool FramePro::EventTraceWin32::Start(void * p_context_switch_recorder,Platform::ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189879)

<a id="sym-1189787"></a>

## FramePro::EventTraceWin32::Stop

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 271 · prototype

```
void FramePro::EventTraceWin32::Stop(void * p_context_switch_recorder)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189880)

<a id="sym-1189788"></a>

## FramePro::EventTraceWin32::Flush

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 273 · prototype

```
void FramePro::EventTraceWin32::Flush(void * p_context_switch_recorder)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189881)

<a id="sym-1189789"></a>

## FramePro::CriticalSection::CriticalSection

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 303 · function

```
FramePro::CriticalSection::CriticalSection()
```

AST · строки 303–311

```
305 Вызывает Platform::CreateLock(m_OSLockMem, sizeof(m_OSLockMem))
307 Ветка препроцессора — #if FRAMEPRO_DEBUG
308   Записывает в m_Locked значение false
309   Записывает в m_LockedOnThread значение 0xffffffffffffffffULL
```

<a id="sym-1189790"></a>

## FramePro::CriticalSection::~CriticalSection

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 314 · function

```
FramePro::CriticalSection::~CriticalSection()
```

Передаёт управление Platform::DestroyLock с аргументами m_OSLockMem. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает Platform::DestroyLock(m_OSLockMem)
```

<a id="sym-1189791"></a>

## FramePro::CriticalSection::Enter

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 320 · function

```
void FramePro::CriticalSection::Enter()
```

AST · строки 320–330

```
322 Вызывает FRAMEPRO_ASSERT((uint64)Platform::GetCurrentThreadId() != m_LockedOnThread)
324 Вызывает Platform::TakeLock(m_OSLockMem)
326 Ветка препроцессора — #if FRAMEPRO_DEBUG
327   Записывает в m_Locked значение true
328   Записывает в m_LockedOnThread значение Platform::GetCurrentThreadId()
```

<a id="sym-1189792"></a>

## FramePro::CriticalSection::Leave

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 333 · function

```
void FramePro::CriticalSection::Leave()
```

AST · строки 333–341

```
335 Ветка препроцессора — #if FRAMEPRO_DEBUG
336   Записывает в m_Locked значение false
337   Записывает в m_LockedOnThread значение 0xffffffffffffffffULL
340 Вызывает Platform::ReleaseLock(m_OSLockMem)
```

<a id="sym-1189793"></a>

## FramePro::CriticalSection::Locked

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 345 · function

```
bool FramePro::CriticalSection::Locked() const
```

AST · строки 345–348

```
347 Возвращает m_Locked
```

<a id="sym-1189794"></a>

## FramePro::CriticalSectionScope::CriticalSectionScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 368 · function

```
FramePro::CriticalSectionScope::CriticalSectionScope(CriticalSection & in_cs)
```

AST · строки 368–368

```
368 Инициализирует — : cs(in_cs)
368 Вызывает cs.Enter()
```

<a id="sym-1189795"></a>

## FramePro::CriticalSectionScope::~CriticalSectionScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 369 · function

```
FramePro::CriticalSectionScope::~CriticalSectionScope()
```

Передаёт управление cs.Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 369–369

```
369 Вызывает cs.Leave()
```

<a id="sym-1189796"></a>

## FramePro::CriticalSectionScope::CriticalSectionScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 371 · prototype

```
FramePro::CriticalSectionScope::CriticalSectionScope(const CriticalSectionScope &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189797"></a>

## FramePro::CriticalSectionScope::operator =

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 372 · prototype

```
CriticalSectionScope & FramePro::CriticalSectionScope::operator =(const CriticalSectionScope &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189798"></a>

## FramePro::HashMap::HashMap

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 412 · function

```
FramePro::HashMap::HashMap(Allocator * p_allocator)
```

AST · строки 412–425

```
413 Инициализирует — : m_Capacity(0), mp_Table(NULL), m_Count(0), mp_ItemPool(NULL), mp_FreePair(NULL), mp_Allocator(p_allocator) #if FRAMEPRO_PROFILE_HASHMAP ,m_IterAcc(0) ,m_IterCount(0)
424 Вызывает AllocTable(GetNextPow2((256 * m_DefaultCapacity) / m_Margin))
```

<a id="sym-1189799"></a>

## FramePro::HashMap::~HashMap

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 428 · function

```
FramePro::HashMap::~HashMap()
```

AST · строки 428–434

```
430 Вызывает Clear()
432 Вызывает mp_Allocator->Free(mp_Table)
433 Вызывает FreePools()
```

<a id="sym-1189800"></a>

## FramePro::HashMap::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 437 · function

```
void FramePro::HashMap::Clear()
```

Передаёт управление RemoveAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает RemoveAll()
```

<a id="sym-1189801"></a>

## FramePro::HashMap::RemoveAll

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 443 · function

```
void FramePro::HashMap::RemoveAll()
```

AST · строки 443–455

```
445 Цикл — for(int i=0; i<m_Capacity; ++i)
447   Объявляет — Pair* p_pair = mp_Table[i];
448   Если (p_pair)
450     Вызывает FreePair(p_pair)
451     Записывает в mp_Table[i] значение NULL
454 Записывает в m_Count значение 0
```

<a id="sym-1189802"></a>

## FramePro::HashMap::Add

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 460 · function

```
bool FramePro::HashMap::Add(const TKey & key,const TValue & value)
```

AST · строки 460–493

```
462 Объявляет — int index = GetItemIndex(key);
464 Если (IsItemInUse(index))
466   Записывает в mp_Table[index]->m_Value значение value
468 Иначе
470   Если (m_Capacity == 0 || m_Count == (m_Margin * m_Capacity) / 256)
472     Если (!Resize(2 * m_Capacity))
473       Возвращает false
475     Записывает в index значение GetItemIndex(key)
479   Объявляет — Pair* p_pair = AllocPair();
480   Если (!p_pair)
481     Возвращает false
483   Записывает в p_pair->m_Key значение key
484   Записывает в p_pair->m_Value значение value
487   Записывает в mp_Table[index] значение p_pair
489   Операция — ++m_Count
492 Возвращает true
```

<a id="sym-1189803"></a>

## FramePro::HashMap::TryGetValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 498 · function

```
bool FramePro::HashMap::TryGetValue(const TKey & key,TValue & value) const
```

AST · строки 498–513

```
500 Если (!mp_Table)
501   Возвращает false
503 Объявляет — const int index = GetItemIndex(key);
504 Если (IsItemInUse(index))
506   Записывает в value значение mp_Table[index]->m_Value
507   Возвращает true
509 Иначе
511   Возвращает false
```

<a id="sym-1189804"></a>

## FramePro::HashMap::GetCount

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 516 · function

```
int FramePro::HashMap::GetCount() const
```

AST · строки 516–519

```
518 Возвращает m_Count
```

<a id="sym-1189805"></a>

## FramePro::HashMap::Resize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 522 · function

```
bool FramePro::HashMap::Resize(int new_capacity)
```

AST · строки 522–549

```
524 Записывает в new_capacity значение GetNextPow2(new_capacity)
527 Объявляет — Pair** const p_old_table = mp_Table;
528 Объявляет — const int old_capacity = m_Capacity;
531 Если (!AllocTable(new_capacity))
532   Возвращает false
535 Объявляет — Pair** p_old_pair = p_old_table;
536 Цикл — for(int i=0; i<old_capacity; ++i, ++p_old_pair)
538   Объявляет — Pair* p_pair = *p_old_pair;
539   Если (p_pair)
541     Объявляет — const int index = GetItemIndex(p_pair->m_Key);
542     Записывает в mp_Table[index] значение p_pair
546 Вызывает mp_Allocator->Free(p_old_table)
548 Возвращает true
```

<a id="sym-1189806"></a>

## FramePro::HashMap::GetMemorySize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 552 · function

```
size_t FramePro::HashMap::GetMemorySize() const
```

AST · строки 552–565

```
554 Объявляет — size_t table_memory = m_Capacity * sizeof(Pair*);
556 Объявляет — size_t item_memory = 0;
557 Объявляет — byte* p_pool = mp_ItemPool;
558 Цикл с условием — while(p_pool)
560   Записывает в p_pool значение *(byte**)p_pool
561   Обновляет item_memory операцией += с m_ItemBlockSize
564 Возвращает table_memory + item_memory
```

<a id="sym-1189807"></a>

## FramePro::HashMap::GetNextPow2

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 569 · function

```
int FramePro::HashMap::GetNextPow2(int value)
```

AST · строки 569–575

```
571 Объявляет — int p = 2;
572 Цикл с условием — while(p < value)
573   Обновляет p операцией *= с 2
574 Возвращает p
```

<a id="sym-1189808"></a>

## FramePro::HashMap::AllocTable

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 578 · function

```
bool FramePro::HashMap::AllocTable(const int capacity)
```

AST · строки 578–595

```
580 Вызывает FRAMEPRO_ASSERT(capacity < m_MaxCapacity)
581 Записывает в m_Capacity значение capacity
584 Если (capacity > 0)
586   Объявляет — const int size = capacity * sizeof(Pair*);
587   Записывает в mp_Table значение (Pair**)mp_Allocator->Alloc(size)
588   Если (!mp_Table)
589     Возвращает false
591   Вызывает memset(mp_Table, 0, size)
594 Возвращает true
```

<a id="sym-1189809"></a>

## FramePro::HashMap::IsItemInUse

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 598 · function

```
bool FramePro::HashMap::IsItemInUse(const int index) const
```

AST · строки 598–601

```
600 Возвращает mp_Table[index] != NULL
```

<a id="sym-1189810"></a>

## FramePro::HashMap::GetItemIndex

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 604 · function

```
int FramePro::HashMap::GetItemIndex(const TKey & key) const
```

AST · строки 604–637

```
606 Вызывает FRAMEPRO_ASSERT(mp_Table)
607 Объявляет — const uint hash = key.GetHashCode();
608 Объявляет — int srch_index = hash & (m_Capacity-1);
609 Цикл с условием — while(IsItemInUse(srch_index) && !(mp_Table[srch_index]->m_Key == key))
611   Записывает в srch_index значение (srch_index + 1) & (m_Capacity-1)
612   Ветка препроцессора — #if FRAMEPRO_PROFILE_HASHMAP
613     Операция — ++m_IterAcc
617 Ветка препроцессора — #if FRAMEPRO_PROFILE_HASHMAP
618   Операция — ++m_IterCount
619   Объявляет — double average = m_IterAcc / (double)m_IterCount;
620   Если (average > 2.0)
622     Объявляет — static int64 last_write_time = 0;
623     Объявляет — int64 now = 0;
624     Вызывает FRAMEPRO_GET_CLOCK_COUNT(now)
625     Объявляет — static int64 timer_freq = Platform::GetTimerFrequency();
626     Если (now - last_write_time > timer_freq)
628       Записывает в last_write_time значение now
629       Объявляет — char temp[64];
630       Вызывает SPrintf(temp, sizeof(temp), "WARNING: HashMap average: %f\n", (float)average)
631       Вызывает Platform::DebugWrite(temp)
636 Возвращает srch_index
```

<a id="sym-1189811"></a>

## FramePro::HashMap::InRange

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 640 · function

```
bool FramePro::HashMap::InRange(const int index,const int start_index,const int end_index)
```

AST · строки 640–648

```
645 Возвращает (start_index <= end_index) ? index >= start_index && index <= end_index : index >= start_index || index <= end_index
```

<a id="sym-1189812"></a>

## FramePro::HashMap::FreePools

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 651 · function

```
void FramePro::HashMap::FreePools()
```

AST · строки 651–662

```
653 Объявляет — byte* p_pool = mp_ItemPool;
654 Цикл с условием — while(p_pool)
656   Объявляет — byte* p_next_pool = *(byte**)p_pool;
657   Вызывает mp_Allocator->Free(p_pool)
658   Записывает в p_pool значение p_next_pool
660 Записывает в mp_ItemPool значение NULL
661 Записывает в mp_FreePair значение NULL
```

<a id="sym-1189813"></a>

## FramePro::HashMap::AllocPair

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 665 · function

```
Pair * FramePro::HashMap::AllocPair()
```

AST · строки 665–697

```
667 Если (!mp_FreePair)
670   Объявляет — byte* p_new_pool = (byte*)mp_Allocator->Alloc(m_ItemBlockSize);
671   Если (!p_new_pool)
672     Возвращает NULL
674   Записывает в *(byte**)p_new_pool значение mp_ItemPool
675   Записывает в mp_ItemPool значение p_new_pool
678   Записывает в mp_FreePair значение p_new_pool + sizeof(Pair)
679   Объявляет — byte* p = (byte*)mp_FreePair;
680   Объявляет — int item_count = m_ItemBlockSize / sizeof(Pair) - 2;
681   Вызывает FRAMEPRO_ASSERT(item_count)
682   Цикл — for(int i=0; i<item_count; ++i, p+=sizeof(Pair))
684     Записывает в *(byte**)p значение p + sizeof(Pair)
686   Записывает в *(byte**)p значение NULL
690 Объявляет — Pair* p_pair = (Pair*)mp_FreePair;
691 Записывает в mp_FreePair значение *(byte**)mp_FreePair
694 Операция — new (p_pair)Pair
696 Возвращает p_pair
```

<a id="sym-1189814"></a>

## FramePro::HashMap::FreePair

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 700 · function

```
void FramePro::HashMap::FreePair(Pair * p_pair)
```

AST · строки 700–706

```
702 Вызывает p_pair->~Pair()
704 Записывает в *(byte**)p_pair значение mp_FreePair
705 Записывает в mp_FreePair значение (byte*)p_pair
```

<a id="sym-1189815"></a>

## FramePro::IncrementingBlockAllocator::IncrementingBlockAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 759 · prototype

```
FramePro::IncrementingBlockAllocator::IncrementingBlockAllocator(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190375)

<a id="sym-1189816"></a>

## FramePro::IncrementingBlockAllocator::~IncrementingBlockAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 761 · prototype

```
FramePro::IncrementingBlockAllocator::~IncrementingBlockAllocator()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190376)

<a id="sym-1189817"></a>

## FramePro::IncrementingBlockAllocator::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 763 · prototype

```
void FramePro::IncrementingBlockAllocator::Clear()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190377)

<a id="sym-1189818"></a>

## FramePro::IncrementingBlockAllocator::Alloc

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 765 · prototype

```
void * FramePro::IncrementingBlockAllocator::Alloc(size_t size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190378)

<a id="sym-1189819"></a>

## FramePro::IncrementingBlockAllocator::GetMemorySize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 767 · function

```
size_t FramePro::IncrementingBlockAllocator::GetMemorySize() const
```

AST · строки 767–767

```
767 Возвращает m_MemorySize
```

<a id="sym-1189820"></a>

## FramePro::IncrementingBlockAllocator::AllocateBlock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 770 · prototype

```
bool FramePro::IncrementingBlockAllocator::AllocateBlock()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190379)

<a id="sym-1189821"></a>

## FramePro::MurmurHash2

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 800 · function

```
unsigned int FramePro::MurmurHash2(const void * key,int len,unsigned int seed)
```

AST · строки 800–849

```
805 Объявляет — const unsigned int m = 0x5bd1e995;
806 Объявляет — const int r = 24;
810 Объявляет — unsigned int h = seed ^ len;
814 Объявляет — const unsigned char * data = (const unsigned char *)key;
816 Цикл с условием — while(len >= 4)
818   Объявляет — unsigned int k = *(unsigned int *)data;
820   Обновляет k операцией *= с m
821   Обновляет k операцией ^= с k >> r
822   Обновляет k операцией *= с m
824   Обновляет h операцией *= с m
825   Обновляет h операцией ^= с k
827   Обновляет data операцией += с 4
828   Обновляет len операцией -= с 4
833 Выбор ветви — switch(len)
835   Ветка 3
835     Обновляет h операцией ^= с data[2] << 16
836   Ветка 2
836     Обновляет h операцией ^= с data[1] << 8
837   Ветка 1
837     Обновляет h операцией ^= с data[0]
838     Обновляет h операцией *= с m
839 Операция — ;
844 Обновляет h операцией ^= с h >> 13
845 Обновляет h операцией *= с m
846 Обновляет h операцией ^= с h >> 15
848 Возвращает h
```

<a id="sym-1189822"></a>

## FramePro::MurmurHash2

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 852 · function

```
FRAMEPRO_FORCE_INLINE unsigned int FramePro::MurmurHash2(const char * p_str)
```

AST · строки 852–856

```
854 Объявляет — const unsigned int prime = 0x1000193;
855 Возвращает MurmurHash2(p_str, (int)strlen(p_str), prime)
```

<a id="sym-1189823"></a>

## FramePro::MurmurHash2

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 859 · function

```
FRAMEPRO_FORCE_INLINE unsigned int FramePro::MurmurHash2(const wchar_t * p_str)
```

AST · строки 859–863

```
861 Объявляет — const unsigned int prime = 0x1000193;
862 Возвращает MurmurHash2(p_str, (int)wcslen(p_str) * sizeof(wchar_t), prime)
```

<a id="sym-1189824"></a>

## FramePro::StringCopy

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 866 · function

```
void FramePro::StringCopy(char * p_dest,size_t dest_size,const char * p_source)
```

AST · строки 866–872

```
868 Объявляет — size_t length = strlen(p_source) + 1;
869 Вызывает FRAMEPRO_ASSERT(length <= dest_size)
870 Вызывает FRAMEPRO_UNREFERENCED(dest_size)
871 Вызывает memcpy(p_dest, p_source, length)
```

<a id="sym-1189825"></a>

## FramePro::StringCopy

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 875 · function

```
void FramePro::StringCopy(char * p_dest,size_t dest_size,const char * p_source,size_t source_length)
```

AST · строки 875–883

```
877 Объявляет — size_t length = strlen(p_source) + 1;
878 Вызывает FRAMEPRO_ASSERT(length <= dest_size && source_length < length)
879 Вызывает FRAMEPRO_UNREFERENCED(length)
880 Вызывает FRAMEPRO_UNREFERENCED(dest_size)
881 Вызывает memcpy(p_dest, p_source, source_length)
882 Записывает в p_dest[source_length] значение '\0'
```

<a id="sym-1189826"></a>

## FramePro::String::String

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 892 · function

```
FramePro::String::String()
```

AST · строки 892–894

```
893 Пустое тело функции.
```

<a id="sym-1189827"></a>

## FramePro::String::String

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 898 · function

```
FramePro::String::String(const char * p_value)
```

Границы Ctags · строки 898–905

```
904 Пустое тело функции.
```

<a id="sym-1189828"></a>

## FramePro::String::TakeCopy

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 909 · function

```
void FramePro::String::TakeCopy(IncrementingBlockAllocator & allocator)
```

AST · строки 909–920

```
911 Ветка препроцессора — #if FRAMEPRO_DETECT_HASH_COLLISIONS
912   Объявляет — const char* p_old_value = mp_Value;
913   Объявляет — size_t len = strlen(p_old_value);
914   Объявляет — char* p_new_value = (char*)allocator.Alloc(len+1);
915   Вызывает StringCopy(p_new_value, len+1, mp_Value, len)
916   Записывает в mp_Value значение p_new_value
917   Ветка препроцессора — #else
918     Вызывает FRAMEPRO_UNREFERENCED(allocator)
```

<a id="sym-1189829"></a>

## FramePro::String::GetHashCode

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 923 · function

```
FRAMEPRO_FORCE_INLINE unsigned int FramePro::String::GetHashCode() const
```

AST · строки 923–926

```
925 Возвращает m_HashCode
```

<a id="sym-1189830"></a>

## FramePro::String::operator ==

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 929 · function

```
FRAMEPRO_FORCE_INLINE bool FramePro::String::operator ==(const String & other) const
```

AST с фрагментами · строки 929–937

```
931 Возвращает m_HashCode == other.m_HashCode
933 Ветка препроцессора — #if FRAMEPRO_DETECT_HASH_COLLISIONS
934   Фрагмент с неоднозначным синтаксисом — && strcmp(mp_Value, other.mp_Value) == 0
936 Операция — ;
```

<a id="sym-1189831"></a>

## FramePro::WString::WString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 955 · function

```
FramePro::WString::WString()
```

AST · строки 955–957

```
956 Пустое тело функции.
```

<a id="sym-1189832"></a>

## FramePro::WString::WString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 961 · function

```
FramePro::WString::WString(const wchar_t * p_value)
```

Границы Ctags · строки 961–968

```
967 Пустое тело функции.
```

<a id="sym-1189833"></a>

## FramePro::WString::TakeCopy

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 972 · function

```
void FramePro::WString::TakeCopy(IncrementingBlockAllocator & allocator)
```

AST · строки 972–983

```
974 Ветка препроцессора — #if FRAMEPRO_DETECT_HASH_COLLISIONS
975   Объявляет — const wchar_t* p_old_value = mp_Value;
976   Объявляет — size_t len = wcslen(p_old_value);
977   Объявляет — wchar_t* p_new_value = (wchar_t*)allocator.Alloc((len+1)*sizeof(wchar_t));
978   Вызывает StringCopy(p_new_value, len+1, mp_Value, len)
979   Записывает в mp_Value значение p_new_value
980   Ветка препроцессора — #else
981     Вызывает FRAMEPRO_UNREFERENCED(allocator)
```

<a id="sym-1189834"></a>

## FramePro::WString::GetHashCode

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 986 · function

```
FRAMEPRO_FORCE_INLINE unsigned int FramePro::WString::GetHashCode() const
```

AST · строки 986–989

```
988 Возвращает m_HashCode
```

<a id="sym-1189835"></a>

## FramePro::WString::operator ==

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 992 · function

```
FRAMEPRO_FORCE_INLINE bool FramePro::WString::operator ==(const WString & other) const
```

AST с фрагментами · строки 992–999

```
994 Возвращает m_HashCode == other.m_HashCode
995 Ветка препроцессора — #if FRAMEPRO_DETECT_HASH_COLLISIONS
996   Фрагмент с неоднозначным синтаксисом — && wcscmp(mp_Value, other.mp_Value) == 0
998 Операция — ;
```

<a id="sym-1189836"></a>

## FramePro::DynamicString::DynamicString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1015 · function

```
FramePro::DynamicString::DynamicString(Allocator * p_allocator)
```

AST · строки 1015–1019

```
1016 Инициализирует — : mp_Value(NULL), mp_Allocator(p_allocator)
1018 Пустое тело функции.
```

<a id="sym-1189837"></a>

## FramePro::DynamicString::operator =

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1022 · function

```
void FramePro::DynamicString::operator =(const char * p_value)
```

AST · строки 1022–1029

```
1024 Вызывает FRAMEPRO_ASSERT(!mp_Value)
1025 Объявляет — size_t len = strlen(p_value);
1026 Записывает в mp_Value значение (char*)mp_Allocator->Alloc(len + 1)
1027 Если (mp_Value)
1028   Вызывает StringCopy(mp_Value, len + 1, p_value, len)
```

<a id="sym-1189838"></a>

## FramePro::DynamicString::~DynamicString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1032 · function

```
FramePro::DynamicString::~DynamicString()
```

AST · строки 1032–1036

```
1034 Если (mp_Value)
1035   Вызывает mp_Allocator->Free(mp_Value)
```

<a id="sym-1189839"></a>

## FramePro::DynamicString::CopyTo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1039 · function

```
void FramePro::DynamicString::CopyTo(char * p_dest,size_t max_length)
```

AST · строки 1039–1051

```
1041 Если (mp_Value)
1043   Объявляет — size_t len = strlen(mp_Value);
1044   Записывает в len значение FramePro_Min(len, max_length - 1)
1045   Вызывает StringCopy(p_dest, max_length, mp_Value, len)
1047 Иначе
1049   Вызывает StringCopy(p_dest, max_length, "")
```

<a id="sym-1189840"></a>

## FramePro::DynamicWString::DynamicWString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1065 · function

```
FramePro::DynamicWString::DynamicWString()
```

AST · строки 1065–1069

```
1066 Инициализирует — : mp_Value(NULL), mp_Allocator(NULL)
1068 Пустое тело функции.
```

<a id="sym-1189841"></a>

## FramePro::DynamicWString::~DynamicWString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1072 · function

```
FramePro::DynamicWString::~DynamicWString()
```

AST · строки 1072–1079

```
1074 Если (mp_Value)
1076   Вызывает FRAMEPRO_ASSERT(mp_Allocator)
1077   Вызывает mp_Allocator->Free(mp_Value)
```

<a id="sym-1189842"></a>

## FramePro::DynamicWString::SetAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1081 · function

```
void FramePro::DynamicWString::SetAllocator(Allocator * p_allocator)
```

AST · строки 1081–1087

```
1083 Вызывает FRAMEPRO_ASSERT(!mp_Allocator)
1084 Вызывает FRAMEPRO_ASSERT(p_allocator)
1086 Записывает в mp_Allocator значение p_allocator
```

<a id="sym-1189843"></a>

## FramePro::DynamicWString::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1090 · function

```
void FramePro::DynamicWString::Clear()
```

AST · строки 1090–1098

```
1092 Если (mp_Value)
1094   Вызывает FRAMEPRO_ASSERT(mp_Allocator)
1095   Вызывает mp_Allocator->Free(mp_Value)
1096   Записывает в mp_Value значение NULL
```

<a id="sym-1189844"></a>

## FramePro::DynamicWString::operator =

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1101 · function

```
void FramePro::DynamicWString::operator =(const char * p_value)
```

AST · строки 1101–1116

```
1103 Вызывает FRAMEPRO_ASSERT(!mp_Value)
1104 Вызывает FRAMEPRO_ASSERT(mp_Allocator)
1106 Объявляет — int len = (int)strlen(p_value);
1108 Записывает в mp_Value значение (wchar_t*)mp_Allocator->Alloc((len + 1) * sizeof(wchar_t))
1109 Если (!mp_Value)
1110   Завершает вызов без значения
1112 Цикл — for(int i = 0; i < len; ++i)
1113   Записывает в mp_Value[i] значение p_value[i]
1115 Записывает в mp_Value[len] значение L'\0'
```

<a id="sym-1189845"></a>

## FramePro::DynamicWString::operator =

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1119 · function

```
void FramePro::DynamicWString::operator =(const wchar_t * p_value)
```

AST · строки 1119–1133

```
1121 Вызывает FRAMEPRO_ASSERT(!mp_Value)
1122 Вызывает FRAMEPRO_ASSERT(mp_Allocator)
1124 Объявляет — int len = (int)wcslen(p_value);
1126 Записывает в mp_Value значение (wchar_t*)mp_Allocator->Alloc((len + 1) * sizeof(wchar_t))
1127 Если (!mp_Value)
1128   Завершает вызов без значения
1130 Цикл — for(int i = 0; i < len; ++i)
1131   Записывает в mp_Value[i] значение p_value[i]
1132 Записывает в mp_Value[len] значение L'\0'
```

<a id="sym-1189846"></a>

## FramePro::DynamicWString::c_str

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1136 · function

```
const wchar_t * FramePro::DynamicWString::c_str() const
```

AST · строки 1136–1139

```
1138 Возвращает mp_Value ? mp_Value : L""
```

<a id="sym-1189847"></a>

## FramePro::ThreadIdKey::ThreadIdKey

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1193 · function

```
FramePro::ThreadIdKey::ThreadIdKey()
```

AST · строки 1193–1193

```
1193 Инициализирует — : m_ThreadId(0)
1193 Пустое тело функции.
```

<a id="sym-1189848"></a>

## FramePro::ThreadIdKey::ThreadIdKey

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1195 · function

```
FramePro::ThreadIdKey::ThreadIdKey(int thread_id)
```

AST · строки 1195–1195

```
1195 Инициализирует — : m_ThreadId(thread_id)
1195 Пустое тело функции.
```

<a id="sym-1189849"></a>

## FramePro::ThreadIdKey::GetHashCode

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1197 · function

```
uint FramePro::ThreadIdKey::GetHashCode() const
```

AST · строки 1197–1201

```
1199 Объявляет — const unsigned int prime = 0x1000193;
1200 Возвращает (uint)(m_ThreadId * prime)
```

<a id="sym-1189850"></a>

## FramePro::ThreadIdKey::operator ==

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1203 · function

```
bool FramePro::ThreadIdKey::operator ==(const ThreadIdKey & other) const
```

Результат определяет оператор == для левого операнда m_ThreadId и правого операнда other.m_ThreadId.

AST · строки 1203–1206

```
1205 Возвращает m_ThreadId == other.m_ThreadId
```

<a id="sym-1189851"></a>

## FramePro::EventTraceWin32Imp::EventTraceWin32Imp

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1218 · prototype

```
FramePro::EventTraceWin32Imp::EventTraceWin32Imp(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189861)

<a id="sym-1189852"></a>

## FramePro::EventTraceWin32Imp::~EventTraceWin32Imp

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1220 · prototype

```
FramePro::EventTraceWin32Imp::~EventTraceWin32Imp()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189862)

<a id="sym-1189853"></a>

## FramePro::EventTraceWin32Imp::Start

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1222 · prototype

```
bool FramePro::EventTraceWin32Imp::Start(ContextSwitchCallback p_context_switch_callback,void * p_context_switch_callback_param,DynamicString & error)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189869)

<a id="sym-1189854"></a>

## FramePro::EventTraceWin32Imp::Stop

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1224 · prototype

```
void FramePro::EventTraceWin32Imp::Stop()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189870)

<a id="sym-1189855"></a>

## FramePro::EventTraceWin32Imp::Flush

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1226 · prototype

```
void FramePro::EventTraceWin32Imp::Flush()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189871)

<a id="sym-1189856"></a>

## FramePro::EventTraceWin32Imp::TracingThread_Static

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1229 · prototype

```
unsigned long __stdcall FramePro::EventTraceWin32Imp::TracingThread_Static(LPVOID)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189866)

<a id="sym-1189857"></a>

## FramePro::EventTraceWin32Imp::TracingThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1231 · prototype

```
void FramePro::EventTraceWin32Imp::TracingThread()
```

[Разбор связанной реализации](symbols-1190.md#sym-1189867)

<a id="sym-1189858"></a>

## FramePro::EventTraceWin32Imp::GetEventInformation

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1233 · prototype

```
unsigned long FramePro::EventTraceWin32Imp::GetEventInformation(PEVENT_RECORD p_event,PTRACE_EVENT_INFO & p_info)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189863)

<a id="sym-1189859"></a>

## FramePro::EventTraceWin32Imp::EventCallback_Static

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1235 · prototype

```
VOID WINAPI FramePro::EventTraceWin32Imp::EventCallback_Static(_In_ PEVENT_RECORD p_event)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189864)

<a id="sym-1189860"></a>

## FramePro::EventTraceWin32Imp::EventCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1237 · prototype

```
void FramePro::EventTraceWin32Imp::EventCallback(PEVENT_RECORD p_event)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189865)

<a id="sym-1189861"></a>

## FramePro::EventTraceWin32Imp::EventTraceWin32Imp

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1260 · function

```
FramePro::EventTraceWin32Imp::EventTraceWin32Imp(Allocator * p_allocator)
```

AST · строки 1260–1271

```
1261 Инициализирует — : mp_Allocator(p_allocator), m_Session(0), m_Consumer(0), m_Callback(NULL), m_CallbackParam(NULL), m_ThreadProcessHashMap(p_allocator), mp_EventInfoBuffer(NULL), m_EventInfoBufferSize(0)
1270 Записывает в g_ShuttingDown значение false
```

<a id="sym-1189862"></a>

## FramePro::EventTraceWin32Imp::~EventTraceWin32Imp

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1274 · function

```
FramePro::EventTraceWin32Imp::~EventTraceWin32Imp()
```

AST · строки 1274–1278

```
1276 Если (mp_EventInfoBuffer)
1277   Вызывает mp_Allocator->Free(mp_EventInfoBuffer)
```

<a id="sym-1189863"></a>

## FramePro::EventTraceWin32Imp::GetEventInformation

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1281 · function

```
unsigned long FramePro::EventTraceWin32Imp::GetEventInformation(PEVENT_RECORD p_event,PTRACE_EVENT_INFO & p_info)
```

AST · строки 1281–1305

```
1283 Объявляет — unsigned long buffer_size = 0;
1284 Объявляет — unsigned long status = TdhGetEventInformation(p_event, 0, NULL, p_info, &buffer_size);
1286 Если (status == ERROR_INSUFFICIENT_BUFFER)
1288   Если ((int)buffer_size > m_EventInfoBufferSize)
1290     Вызывает mp_Allocator->Free(mp_EventInfoBuffer)
1291     Записывает в mp_EventInfoBuffer значение mp_Allocator->Alloc(buffer_size)
1292     Если (!mp_EventInfoBuffer)
1293       Возвращает 1
1295     Вызывает FRAMEPRO_ASSERT(mp_EventInfoBuffer)
1296     Записывает в m_EventInfoBufferSize значение buffer_size
1299   Записывает в p_info значение (TRACE_EVENT_INFO*)mp_EventInfoBuffer
1301   Записывает в status значение TdhGetEventInformation(p_event, 0, NULL, p_info, &buffer_size)
1304 Возвращает status
```

<a id="sym-1189864"></a>

## FramePro::EventTraceWin32Imp::EventCallback_Static

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1308 · function

```
VOID WINAPI FramePro::EventTraceWin32Imp::EventCallback_Static(_In_ PEVENT_RECORD p_event)
```

AST · строки 1308–1315

```
1310 Если (g_ShuttingDown)
1311   Завершает вызов без значения
1313 Объявляет — EventTraceWin32Imp* p_this = (EventTraceWin32Imp*)p_event->UserContext;
1314 Вызывает p_this->EventCallback(p_event)
```

<a id="sym-1189865"></a>

## FramePro::EventTraceWin32Imp::EventCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1318 · function

```
void FramePro::EventTraceWin32Imp::EventCallback(PEVENT_RECORD p_event)
```

AST · строки 1318–1390

```
1320 Объявляет — CriticalSectionScope lock(m_CriticalSection);
1322 Если (!m_Callback)
1323   Завершает вызов без значения
1325 Объявляет — PTRACE_EVENT_INFO p_info = NULL;
1326 Объявляет — unsigned long status = GetEventInformation(p_event, p_info);
1329 Если (status == ERROR_SUCCESS && DecodingSourceWbem == p_info->DecodingSource && p_event->EventHeader.EventDescriptor.Opcode == 36)
1331   Объявляет — PROPERTY_DATA_DESCRIPTOR desc = {0};
1332   Записывает в desc.ArrayIndex значение ULONG_MAX
1334   Объявляет — unsigned long result = 0;
1336   Записывает в desc.PropertyName значение (ULONGLONG)L"OldThreadId"
1337   Объявляет — int old_thread_id = 0;
1338   Записывает в result значение TdhGetProperty(p_event, 0, NULL, 1, &desc, sizeof(old_thread_id), (PBYTE)&old_thread_id)
1339   Вызывает FRAMEPRO_ASSERT(result == ERROR_SUCCESS)
1341   Записывает в desc.PropertyName значение (ULONGLONG)L"NewThreadId"
1342   Объявляет — int new_thread_id = 0;
1343   Записывает в result значение TdhGetProperty(p_event, 0, NULL, 1, &desc, sizeof(new_thread_id), (PBYTE)&new_thread_id)
1344   Вызывает FRAMEPRO_ASSERT(result == ERROR_SUCCESS)
1346   Записывает в desc.PropertyName значение (ULONGLONG)L"OldThreadState"
1347   Объявляет — char old_thread_state = 0;
1348   Записывает в result значение TdhGetProperty(p_event, 0, NULL, 1, &desc, sizeof(old_thread_state), (PBYTE)&old_thread_state)
1349   Вызывает FRAMEPRO_ASSERT(result == ERROR_SUCCESS)
1351   Записывает в desc.PropertyName значение (ULONGLONG)L"OldThreadWaitReason"
1352   Объявляет — char old_thread_wait_reason = 0;
1353   Записывает в result значение TdhGetProperty(p_event, 0, NULL, 1, &desc, sizeof(old_thread_wait_reason), (PBYTE)&old_thread_wait_reason)
1354   Вызывает FRAMEPRO_ASSERT(result == ERROR_SUCCESS)
1357   Объявляет — int process_id = -1;
1358   Объявляет — int process_thread_id = new_thread_id ? new_thread_id : old_thread_id;
1359   Если (process_thread_id)
1361     Если (!m_ThreadProcessHashMap.TryGetValue(process_thread_id, process_id))
1363       Объявляет — HANDLE thread = OpenThread(THREAD_QUERY_INFORMATION, false, process_thread_id);
1364       Если (thread)
1366         Записывает в process_id значение GetProcessIdOfThread(thread)
1367         Вызывает CloseHandle(thread)
1370       Если (!m_ThreadProcessHashMap.Add(process_thread_id, process_id))
1371         Завершает вызов без значения
1375   Объявляет — ContextSwitch context_switch;
1376   Записывает в context_switch.m_Timestamp значение p_event->EventHeader.TimeStamp.QuadPart
1377   Записывает в context_switch.m_ProcessId значение process_id
1378   Ветка препроцессора — #if _MSC_VER > 1600
1379     Записывает в context_switch.m_CPUId значение p_event->BufferContext.ProcessorIndex
1380     Ветка препроцессора — #else
1381       Записывает в context_switch.m_CPUId значение p_event->BufferContext.ProcessorNumber
1383   Записывает в context_switch.m_OldThreadId значение old_thread_id
1384   Записывает в context_switch.m_NewThreadId значение new_thread_id
1385   Записывает в context_switch.m_OldThreadState значение (ThreadState::Enum)old_thread_state
1386   Записывает в context_switch.m_OldThreadWaitReason значение (ThreadWaitReason::Enum)old_thread_wait_reason
1388   Вызывает m_Callback(context_switch, m_CallbackParam)
```

<a id="sym-1189866"></a>

## FramePro::EventTraceWin32Imp::TracingThread_Static

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1393 · function

```
unsigned long __stdcall FramePro::EventTraceWin32Imp::TracingThread_Static(LPVOID p_param)
```

AST · строки 1393–1398

```
1395 Объявляет — EventTraceWin32Imp* p_this = (EventTraceWin32Imp*)p_param;
1396 Вызывает p_this->TracingThread()
1397 Возвращает 0
```

<a id="sym-1189867"></a>

## FramePro::EventTraceWin32Imp::TracingThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1401 · function

```
void FramePro::EventTraceWin32Imp::TracingThread()
```

AST · строки 1401–1406

```
1403 Вызывает FRAMEPRO_SET_THREAD_NAME("FramePro ETW Processing Thread")
1405 Вызывает ProcessTrace(&m_Consumer, 1, 0, 0)
```

<a id="sym-1189868"></a>

## FramePro::ErrorCodeToString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1409 · function

```
void FramePro::ErrorCodeToString(ULONG error_code,DynamicString & error_string)
```

AST · строки 1409–1444

```
1411 Выбор ветви — switch (error_code)
1413   Ветка ERROR_BAD_LENGTH
1414     Записывает в error_string значение "ERROR_BAD_LENGTH"
1415     Выходит из ближайшего цикла или switch — break;
1417   Ветка ERROR_INVALID_PARAMETER
1418     Записывает в error_string значение "ERROR_INVALID_PARAMETER"
1419     Выходит из ближайшего цикла или switch — break;
1421   Ветка ERROR_ALREADY_EXISTS
1422     Записывает в error_string значение "ERROR_ALREADY_EXISTS. Please check that there isn't another application running which is tracing context switches"
1423     Выходит из ближайшего цикла или switch — break;
1425   Ветка ERROR_BAD_PATHNAME
1426     Записывает в error_string значение "ERROR_BAD_PATHNAME"
1427     Выходит из ближайшего цикла или switch — break;
1429   Ветка ERROR_DISK_FULL
1430     Записывает в error_string значение "ERROR_DISK_FULL"
1431     Выходит из ближайшего цикла или switch — break;
1433   Ветка ERROR_ACCESS_DENIED
1434     Записывает в error_string значение "ERROR_ACCESS_DENIED. Please make sure you are running your application with administrator privileges"
1435     Выходит из ближайшего цикла или switch — break;
1437   Ветка default
1439     Объявляет — char temp[128];
1440     Вызывает sprintf_s(temp, "Error code: %lu", error_code)
1441     Записывает в error_string значение temp
```

<a id="sym-1189869"></a>

## FramePro::EventTraceWin32Imp::Start

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1447 · function

```
bool FramePro::EventTraceWin32Imp::Start(ContextSwitchCallback p_context_switch_callback,void * p_context_switch_callback_param,DynamicString & error)
```

AST · строки 1447–1507

```
1450 Вызывает Stop()
1453 Объявляет — CriticalSectionScope lock(m_CriticalSection);
1454 Записывает в m_Callback значение p_context_switch_callback
1455 Записывает в m_CallbackParam значение p_context_switch_callback_param
1459 Объявляет — size_t properties_buffer_size = sizeof(m_PropertiesBuffer);
1460 Объявляет — char* p_properties_mem = m_PropertiesBuffer;
1461 Вызывает memset(p_properties_mem, 0, properties_buffer_size)
1464 Объявляет — EVENT_TRACE_PROPERTIES* p_properties = (EVENT_TRACE_PROPERTIES*)p_properties_mem;
1466 Записывает в p_properties->Wnode.BufferSize значение (ULONG)properties_buffer_size
1467 Записывает в p_properties->Wnode.Flags значение WNODE_FLAG_TRACED_GUID
1468 Записывает в p_properties->Wnode.Guid значение SystemTraceControlGuid
1469 Записывает в p_properties->Wnode.ClientContext значение 1
1471 Записывает в p_properties->EnableFlags значение EVENT_TRACE_FLAG_CSWITCH
1472 Записывает в p_properties->LogFileMode значение EVENT_TRACE_REAL_TIME_MODE
1473 Записывает в p_properties->LoggerNameOffset значение sizeof(EVENT_TRACE_PROPERTIES)
1476 Объявляет — ULONG result = StartTrace(&m_Session, KERNEL_LOGGER_NAME, p_properties);
1477 Если (result != ERROR_SUCCESS)
1479   Вызывает ErrorCodeToString(result, error)
1480   Возвращает false
1484 Объявляет — EVENT_TRACE_LOGFILE log_file = {0};
1485 Записывает в log_file.LoggerName значение (FRAMEPRO_TCHAR*)KERNEL_LOGGER_NAME
1486 Записывает в log_file.ProcessTraceMode значение PROCESS_TRACE_MODE_EVENT_RECORD | PROCESS_TRACE_MODE_RAW_TIMESTAMP | PROCESS_TRACE_MODE_REAL_TIME
1487 Записывает в log_file.EventRecordCallback значение EventCallback_Static
1488 Записывает в log_file.Context значение this
1490 Записывает в m_Consumer значение OpenTrace(&log_file)
1491 Если (m_Consumer == INVALID_PROCESSTRACE_HANDLE)
1493   Записывает в error значение "OpenTrace() failed"
1494   Возвращает false
1498 Объявляет — HANDLE thread = CreateThread(0, 0, TracingThread_Static, this, 0, NULL);
1499 Если (thread == NULL)
1501   Записывает в error значение "CreateThread returned NULL"
1502   Возвращает false
1504 Вызывает CloseHandle(thread)
1506 Возвращает true
```

<a id="sym-1189870"></a>

## FramePro::EventTraceWin32Imp::Stop

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1510 · function

```
void FramePro::EventTraceWin32Imp::Stop()
```

AST · строки 1510–1540

```
1512 Объявляет — size_t properties_buffer_size = sizeof(m_PropertiesBuffer);
1513 Объявляет — char* p_properties_mem = m_PropertiesBuffer;
1514 Вызывает memset(p_properties_mem, 0, properties_buffer_size)
1516 Объявляет — EVENT_TRACE_PROPERTIES* p_properties = (EVENT_TRACE_PROPERTIES*)p_properties_mem;
1518 Записывает в p_properties->Wnode.BufferSize значение (ULONG)properties_buffer_size
1519 Записывает в p_properties->Wnode.Guid значение SystemTraceControlGuid
1520 Записывает в p_properties->LoggerNameOffset значение sizeof(EVENT_TRACE_PROPERTIES)
1522 Вызывает _tcscpy_s((FRAMEPRO_TCHAR*)((char*)p_properties + p_properties->LoggerNameOffset), sizeof(KERNEL_LOGGER_NAME)/sizeof(FRAMEPRO_TCHAR), KERNEL_LOGGER_NAME)
1525 Вызывает ControlTrace(0, KERNEL_LOGGER_NAME, p_properties, EVENT_TRACE_CONTROL_STOP)
1527 Записывает в m_Session значение 0
1529 Если (m_Consumer)
1531   Вызывает CloseTrace(m_Consumer)
1532   Записывает в m_Consumer значение 0
1536 Объявляет — CriticalSectionScope lock(m_CriticalSection);
1537 Записывает в m_Callback значение NULL
1538 Записывает в m_CallbackParam значение NULL
```

<a id="sym-1189871"></a>

## FramePro::EventTraceWin32Imp::Flush

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1543 · function

```
void FramePro::EventTraceWin32Imp::Flush()
```

AST · строки 1543–1566

```
1545 Если (!m_Session)
1546   Завершает вызов без значения
1548 Объявляет — size_t properties_buffer_size = sizeof(m_PropertiesBuffer);
1549 Объявляет — char* p_properties_mem = m_PropertiesBuffer;
1550 Вызывает memset(p_properties_mem, 0, properties_buffer_size)
1552 Объявляет — EVENT_TRACE_PROPERTIES* p_properties = (EVENT_TRACE_PROPERTIES*)p_properties_mem;
1554 Записывает в p_properties->Wnode.BufferSize значение (ULONG)properties_buffer_size
1555 Записывает в p_properties->Wnode.Guid значение SystemTraceControlGuid
1556 Записывает в p_properties->LoggerNameOffset значение sizeof(EVENT_TRACE_PROPERTIES)
1558 Вызывает _tcscpy_s((FRAMEPRO_TCHAR*)((char*)p_properties + p_properties->LoggerNameOffset), sizeof(KERNEL_LOGGER_NAME)/sizeof(FRAMEPRO_TCHAR), KERNEL_LOGGER_NAME)
1560 Ветка препроцессора — #if FRAMEPRO_DEBUG
1561   Объявляет — ULONG result = ControlTrace(m_Session, NULL, p_properties, EVENT_TRACE_CONTROL_FLUSH);
1562   Вызывает FRAMEPRO_ASSERT(result == ERROR_SUCCESS)
1563   Ветка препроцессора — #else
1564     Вызывает ControlTrace(m_Session, NULL, p_properties, EVENT_TRACE_CONTROL_FLUSH)
```

<a id="sym-1189872"></a>

## FramePro::EventTraceWin32::EventTraceWin32

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1573 · function

```
FramePro::EventTraceWin32::EventTraceWin32(Allocator * p_allocator)
```

AST · строки 1573–1577

```
1574 Инициализирует — : mp_Imp(New<EventTraceWin32Imp>(p_allocator, p_allocator)), mp_Allocator(p_allocator)
1576 Пустое тело функции.
```

<a id="sym-1189873"></a>

## FramePro::EventTraceWin32::~EventTraceWin32

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1580 · function

```
FramePro::EventTraceWin32::~EventTraceWin32()
```

AST · строки 1580–1585

```
1582 Записывает в g_ShuttingDown значение true
1584 Вызывает Delete(mp_Allocator, mp_Imp)
```

<a id="sym-1189874"></a>

## FramePro::EventTraceWin32::Start

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1588 · function

```
bool FramePro::EventTraceWin32::Start(ContextSwitchCallback p_context_switch_callback,void * p_context_switch_callback_param,DynamicString & error)
```

Возвращает результат mp_Imp->Start с аргументами p_context_switch_callback, p_context_switch_callback_param, error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1588–1591

```
1590 Возвращает mp_Imp->Start(p_context_switch_callback, p_context_switch_callback_param, error)
```

<a id="sym-1189875"></a>

## FramePro::EventTraceWin32::Stop

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1594 · function

```
void FramePro::EventTraceWin32::Stop()
```

Передаёт управление mp_Imp->Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1594–1597

```
1596 Вызывает mp_Imp->Stop()
```

<a id="sym-1189876"></a>

## FramePro::EventTraceWin32::Flush

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1600 · function

```
void FramePro::EventTraceWin32::Flush()
```

Передаёт управление mp_Imp->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1600–1603

```
1602 Вызывает mp_Imp->Flush()
```

<a id="sym-1189877"></a>

## FramePro::EventTraceWin32::Create

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1606 · function

```
void * FramePro::EventTraceWin32::Create(Allocator * p_allocator)
```

AST · строки 1606–1609

```
1608 Возвращает New<EventTraceWin32>(p_allocator, p_allocator)
```

<a id="sym-1189878"></a>

## FramePro::EventTraceWin32::Destroy

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1612 · function

```
void FramePro::EventTraceWin32::Destroy(void * p_context_switch_recorder,Allocator * p_allocator)
```

AST · строки 1612–1619

```
1614 Если (p_context_switch_recorder)
1616   Объявляет — EventTraceWin32* p_event_trace_win32 = (EventTraceWin32*)p_context_switch_recorder;
1617   Вызывает Delete(p_allocator, p_event_trace_win32)
```

<a id="sym-1189879"></a>

## FramePro::EventTraceWin32::Start

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1622 · function

```
bool FramePro::EventTraceWin32::Start(void * p_context_switch_recorder,Platform::ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error)
```

AST · строки 1622–1639

```
1628 Если (!p_context_switch_recorder)
1629   Возвращает false
1631 Объявляет — EventTraceWin32* p_event_trace_win32 = (EventTraceWin32*)p_context_switch_recorder;
1633 Объявляет — bool started = p_event_trace_win32->Start(p_callback, p_context, error);
1635 Если (!started)
1636   Вызывает FramePro::DebugWrite("FramePro Warning: Failed to start recording context switches. Please make sure that you are running with administrator privileges.\n")
1638 Возвращает started
```

<a id="sym-1189880"></a>

## FramePro::EventTraceWin32::Stop

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1642 · function

```
void FramePro::EventTraceWin32::Stop(void * p_context_switch_recorder)
```

AST · строки 1642–1649

```
1644 Если (p_context_switch_recorder)
1646   Объявляет — EventTraceWin32* p_event_trace_win32 = (EventTraceWin32*)p_context_switch_recorder;
1647   Вызывает p_event_trace_win32->Stop()
```

<a id="sym-1189881"></a>

## FramePro::EventTraceWin32::Flush

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1652 · function

```
void FramePro::EventTraceWin32::Flush(void * p_context_switch_recorder)
```

AST · строки 1652–1659

```
1654 Если (p_context_switch_recorder)
1656   Объявляет — EventTraceWin32* p_event_trace_win32 = (EventTraceWin32*)p_context_switch_recorder;
1657   Вызывает p_event_trace_win32->Flush()
```

<a id="sym-1189882"></a>

## FramePro::Socket::Socket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1694 · prototype

```
FramePro::Socket::Socket()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190389)

<a id="sym-1189883"></a>

## FramePro::Socket::~Socket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1696 · prototype

```
FramePro::Socket::~Socket()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190390)

<a id="sym-1189884"></a>

## FramePro::Socket::Disconnect

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1698 · prototype

```
void FramePro::Socket::Disconnect()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190391)

<a id="sym-1189885"></a>

## FramePro::Socket::Bind

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1700 · prototype

```
bool FramePro::Socket::Bind(const char * p_port)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190393)

<a id="sym-1189886"></a>

## FramePro::Socket::StartListening

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1702 · prototype

```
bool FramePro::Socket::StartListening()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190392)

<a id="sym-1189887"></a>

## FramePro::Socket::Accept

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1704 · prototype

```
bool FramePro::Socket::Accept(Socket & client_socket)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190394)

<a id="sym-1189888"></a>

## FramePro::Socket::Receive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1706 · prototype

```
int FramePro::Socket::Receive(void * p_buffer,int size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190396)

<a id="sym-1189889"></a>

## FramePro::Socket::Send

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1708 · prototype

```
bool FramePro::Socket::Send(const void * p_buffer,size_t size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190395)

<a id="sym-1189890"></a>

## FramePro::Socket::IsValid

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1710 · prototype

```
bool FramePro::Socket::IsValid() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190397)

<a id="sym-1189891"></a>

## FramePro::ConnectPacket::ConnectPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1757 · function

```
FramePro::ConnectPacket::ConnectPacket(int64 clock_frequency,int process_id,Platform::Enum platform)
```

AST · строки 1757–1764

```
1758 Инициализирует — : m_PacketType(PacketType::Connect), m_Version(g_FrameProLibVersion), m_ClockFrequency(clock_frequency), m_ProcessId(process_id), m_Platform(platform)
1763 Пустое тело функции.
```

<a id="sym-1189892"></a>

## FramePro::SessionInfoPacket::SessionInfoPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1777 · function

```
FramePro::SessionInfoPacket::SessionInfoPacket(StringId name,StringId value)
```

AST · строки 1777–1783

```
1778 Инициализирует — : m_PacketType(PacketType::SessionInfoPacket), m_Padding(0), m_Name(name), m_Value(value)
1782 Пустое тело функции.
```

<a id="sym-1189893"></a>

## FramePro::FrameStartPacket::FrameStartPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1829 · function

```
FramePro::FrameStartPacket::FrameStartPacket(int64 frame_start_time,int64 wait_for_send_complete_time)
```

AST · строки 1829–1838

```
1830 Инициализирует — : m_PacketType(PacketType::FrameStart), m_Legacy1(0), m_Legacy2(0), m_Padding(0xffffffff), m_FrameStartTime(frame_start_time), m_WaitForSendCompleteTime(wait_for_send_complete_time), m_Legacy4(0)
1837 Пустое тело функции.
```

<a id="sym-1189894"></a>

## FramePro::ThreadNamePacket::ThreadNamePacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1854 · function

```
FramePro::ThreadNamePacket::ThreadNamePacket(int thread_id,int64 name)
```

AST · строки 1854–1859

```
1855 Инициализирует — : m_PacketType(PacketType::ThreadName), m_ThreadID(thread_id), m_Name(name)
1858 Пустое тело функции.
```

<a id="sym-1189895"></a>

## FramePro::ThreadOrderPacket::ThreadOrderPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1871 · function

```
FramePro::ThreadOrderPacket::ThreadOrderPacket(StringId thread_name)
```

AST · строки 1871–1876

```
1872 Инициализирует — : m_PacketType(PacketType::ThreadOrder), m_Padding(0xffffffff), m_ThreadName(thread_name)
1875 Пустое тело функции.
```

<a id="sym-1189896"></a>

## FramePro::MainThreadPacket::MainThreadPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1896 · function

```
FramePro::MainThreadPacket::MainThreadPacket(int thread_id)
```

AST · строки 1896–1900

```
1897 Инициализирует — : m_PacketType(PacketType::MainThreadPacket), m_ThreadId(thread_id)
1899 Пустое тело функции.
```

<a id="sym-1189897"></a>

## FramePro::SessionStatsPacket::SessionStatsPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1910 · function

```
FramePro::SessionStatsPacket::SessionStatsPacket()
```

AST · строки 1910–1918

```
1911 Инициализирует — : m_PacketType(PacketType::SessionStatsPacket), m_Padding(0xffffffff), m_SendBufferSize(0), m_StringMemorySize(0), m_MiscMemorySize(0), m_RecordingFileSize(0)
1917 Пустое тело функции.
```

<a id="sym-1189898"></a>

## FramePro::ProcessNamePacket::ProcessNamePacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 1953 · function

```
FramePro::ProcessNamePacket::ProcessNamePacket(int process_id,int64 name_id)
```

AST · строки 1953–1958

```
1954 Инициализирует — : m_PacketType(PacketType::ProcessNamePacket), m_ProcessId(process_id), m_NameId(name_id)
1957 Пустое тело функции.
```

<a id="sym-1189899"></a>

## FramePro::PointerSet::PointerSet

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2135 · prototype

```
FramePro::PointerSet::PointerSet(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190380)

<a id="sym-1189900"></a>

## FramePro::PointerSet::~PointerSet

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2137 · prototype

```
FramePro::PointerSet::~PointerSet()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190381)

<a id="sym-1189901"></a>

## FramePro::PointerSet::GetMemorySize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2139 · function

```
size_t FramePro::PointerSet::GetMemorySize() const
```

AST · строки 2139–2139

```
2139 Возвращает m_Capacity * sizeof(const void*)
```

<a id="sym-1189902"></a>

## FramePro::PointerSet::Add

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2143 · function

```
FRAMEPRO_FORCE_INLINE bool FramePro::PointerSet::Add(const void * p)
```

AST · строки 2143–2158

```
2145 Ветка препроцессора — #if FRAMEPRO_X64
2146   Объявляет — unsigned int hash = (unsigned int)((unsigned long long)p * 18446744073709551557UL);
2147   Ветка препроцессора — #else
2148     Объявляет — unsigned int hash = (unsigned int)p * 4294967291;
2150 Объявляет — int index = hash & m_CapacityMask;
2153 Объявляет — const void* p_existing = mp_Data[index];
2154 Если (p_existing == p)
2155   Возвращает false
2157 Возвращает AddInternal(p, hash, index)
```

<a id="sym-1189903"></a>

## FramePro::PointerSet::Grow

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2161 · prototype

```
bool FramePro::PointerSet::Grow()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190382)

<a id="sym-1189904"></a>

## FramePro::PointerSet::AddInternal

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2163 · prototype

```
bool FramePro::PointerSet::AddInternal(const void * p,int64 hash,int index)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190383)

<a id="sym-1189905"></a>

## FramePro::SendBuffer::SendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2194 · prototype

```
FramePro::SendBuffer::SendBuffer(Allocator * p_allocator,int capacity,FrameProTLS * p_owner)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190384)

<a id="sym-1189906"></a>

## FramePro::SendBuffer::~SendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2196 · prototype

```
FramePro::SendBuffer::~SendBuffer()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190385)

<a id="sym-1189907"></a>

## FramePro::SendBuffer::GetBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2198 · function

```
const void * FramePro::SendBuffer::GetBuffer() const
```

AST · строки 2198–2198

```
2198 Возвращает mp_Buffer
```

<a id="sym-1189908"></a>

## FramePro::SendBuffer::AllocateBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2200 · prototype

```
bool FramePro::SendBuffer::AllocateBuffer(int capacity)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190386)

<a id="sym-1189909"></a>

## FramePro::SendBuffer::ClearBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2202 · prototype

```
void FramePro::SendBuffer::ClearBuffer()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190387)

<a id="sym-1189910"></a>

## FramePro::SendBuffer::ClearSize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2204 · function

```
void FramePro::SendBuffer::ClearSize()
```

Выполняет присваивание m_Size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2204–2204

```
2204 Записывает в m_Size значение 0
```

<a id="sym-1189911"></a>

## FramePro::SendBuffer::GetSize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2206 · function

```
int FramePro::SendBuffer::GetSize() const
```

AST · строки 2206–2206

```
2206 Возвращает m_Size
```

<a id="sym-1189912"></a>

## FramePro::SendBuffer::GetCapacity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2208 · function

```
int FramePro::SendBuffer::GetCapacity() const
```

AST · строки 2208–2208

```
2208 Возвращает m_Capacity
```

<a id="sym-1189913"></a>

## FramePro::SendBuffer::GetNext

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2210 · function

```
SendBuffer * FramePro::SendBuffer::GetNext() const
```

AST · строки 2210–2210

```
2210 Возвращает mp_Next
```

<a id="sym-1189914"></a>

## FramePro::SendBuffer::SetNext

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2212 · function

```
void FramePro::SendBuffer::SetNext(SendBuffer * p_next)
```

Выполняет присваивание mp_Next из p_next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2212–2212

```
2212 Записывает в mp_Next значение p_next
```

<a id="sym-1189915"></a>

## FramePro::SendBuffer::Swap

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2214 · function

```
void FramePro::SendBuffer::Swap(void * & p_buffer,int & size,int capacity)
```

AST · строки 2214–2219

```
2216 Вызывает FramePro::Swap(mp_Buffer, p_buffer)
2217 Вызывает FramePro::Swap(m_Size, size)
2218 Записывает в m_Capacity значение capacity
```

<a id="sym-1189916"></a>

## FramePro::SendBuffer::Swap

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2221 · function

```
void FramePro::SendBuffer::Swap(SendBuffer * p_send_buffer)
```

AST · строки 2221–2226

```
2223 Вызывает FramePro::Swap(mp_Buffer, p_send_buffer->mp_Buffer)
2224 Вызывает FramePro::Swap(m_Size, p_send_buffer->m_Size)
2225 Вызывает FramePro::Swap(m_Capacity, p_send_buffer->m_Capacity)
```

<a id="sym-1189917"></a>

## FramePro::SendBuffer::GetOwner

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2228 · function

```
FrameProTLS * FramePro::SendBuffer::GetOwner()
```

AST · строки 2228–2228

```
2228 Возвращает mp_Owner
```

<a id="sym-1189918"></a>

## FramePro::SendBuffer::GetCreationTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2230 · function

```
int64 FramePro::SendBuffer::GetCreationTime() const
```

AST · строки 2230–2230

```
2230 Возвращает m_CreationTime
```

<a id="sym-1189919"></a>

## FramePro::SendBuffer::SetCreationTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2232 · prototype

```
void FramePro::SendBuffer::SetCreationTime()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190388)

<a id="sym-1189920"></a>

## FramePro::Buffer::Buffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2265 · function

```
FramePro::Buffer::Buffer()
```

AST · строки 2265–2271

```
2266 Инициализирует — : mp_Buffer(NULL), m_Size(0), m_Capacity(0), mp_Allocator(NULL)
2270 Пустое тело функции.
```

<a id="sym-1189921"></a>

## FramePro::Buffer::Buffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2273 · function

```
FramePro::Buffer::Buffer(Allocator * p_allocator)
```

AST · строки 2273–2279

```
2274 Инициализирует — : mp_Buffer(NULL), m_Size(0), m_Capacity(0), mp_Allocator(p_allocator)
2278 Пустое тело функции.
```

<a id="sym-1189922"></a>

## FramePro::Buffer::~Buffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2281 · function

```
FramePro::Buffer::~Buffer()
```

AST · строки 2281–2285

```
2283 Если (mp_Buffer)
2284   Вызывает mp_Allocator->Free(mp_Buffer)
```

<a id="sym-1189923"></a>

## FramePro::Buffer::SetAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2287 · function

```
void FramePro::Buffer::SetAllocator(Allocator * p_allocator)
```

Выполняет присваивание mp_Allocator из p_allocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2287–2287

```
2287 Записывает в mp_Allocator значение p_allocator
```

<a id="sym-1189924"></a>

## FramePro::Buffer::GetBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2289 · function

```
void * FramePro::Buffer::GetBuffer() const
```

AST · строки 2289–2289

```
2289 Возвращает mp_Buffer
```

<a id="sym-1189925"></a>

## FramePro::Buffer::GetSize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2291 · function

```
int FramePro::Buffer::GetSize() const
```

AST · строки 2291–2291

```
2291 Возвращает m_Size
```

<a id="sym-1189926"></a>

## FramePro::Buffer::GetMemorySize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2293 · function

```
int FramePro::Buffer::GetMemorySize() const
```

AST · строки 2293–2293

```
2293 Возвращает m_Capacity
```

<a id="sym-1189927"></a>

## FramePro::Buffer::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2295 · function

```
void FramePro::Buffer::Clear()
```

Выполняет присваивание m_Size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2295–2298

```
2297 Записывает в m_Size значение 0
```

<a id="sym-1189928"></a>

## FramePro::Buffer::ClearAndFree

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2300 · function

```
void FramePro::Buffer::ClearAndFree()
```

AST · строки 2300–2309

```
2302 Вызывает Clear()
2304 Если (mp_Buffer)
2306   Вызывает mp_Allocator->Free(mp_Buffer)
2307   Записывает в mp_Buffer значение NULL
```

<a id="sym-1189929"></a>

## FramePro::Buffer::Allocate

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2311 · function

```
void * FramePro::Buffer::Allocate(int size)
```

AST · строки 2311–2325

```
2313 Объявляет — int old_size = m_Size;
2314 Объявляет — int new_size = old_size + size;
2315 Если (new_size > m_Capacity)
2317   Объявляет — int double_capacity = 2*m_Capacity;
2318   Если (!Resize(double_capacity > new_size ? double_capacity : new_size))
2319     Возвращает NULL
2321 Объявляет — void* p = (char*)mp_Buffer + old_size;
2322 Записывает в m_Size значение new_size
2324 Возвращает p
```

<a id="sym-1189930"></a>

## FramePro::Buffer::Resize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2328 · function

```
bool FramePro::Buffer::Resize(int new_capacity)
```

AST · строки 2328–2347

```
2330 Объявляет — void* p_new_buffer = mp_Allocator->Alloc(new_capacity);
2331 Если (!p_new_buffer)
2333   Записывает в mp_Buffer значение NULL
2334   Возвращает false
2337 Объявляет — int current_size = m_Size;
2338 Если (current_size)
2339   Вызывает memcpy(p_new_buffer, mp_Buffer, current_size)
2341 Вызывает mp_Allocator->Free(mp_Buffer)
2342 Записывает в mp_Buffer значение p_new_buffer
2344 Записывает в m_Capacity значение new_capacity
2346 Возвращает true
```

<a id="sym-1189931"></a>

## FramePro::List::List

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2376 · function

```
FramePro::List::List()
```

AST · строки 2376–2380

```
2377 Инициализирует — : mp_Head(NULL), mp_Tail(NULL)
2379 Пустое тело функции.
```

<a id="sym-1189932"></a>

## FramePro::List::IsEmpty

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2383 · function

```
bool FramePro::List::IsEmpty() const
```

Результат определяет оператор == для левого операнда mp_Head и правого операнда NULL.

AST · строки 2383–2386

```
2385 Возвращает mp_Head == NULL
```

<a id="sym-1189933"></a>

## FramePro::List::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2389 · function

```
void FramePro::List::Clear()
```

AST · строки 2389–2393

```
2391 Записывает в mp_Head значение mp_Tail = NULL
2392 Вызывает CheckState()
```

<a id="sym-1189934"></a>

## FramePro::List::GetHead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2396 · function

```
T * FramePro::List::GetHead()
```

AST · строки 2396–2399

```
2398 Возвращает mp_Head
```

<a id="sym-1189935"></a>

## FramePro::List::GetHead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2402 · function

```
const T * FramePro::List::GetHead() const
```

AST · строки 2402–2405

```
2404 Возвращает mp_Head
```

<a id="sym-1189936"></a>

## FramePro::List::AddHead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2408 · function

```
void FramePro::List::AddHead(T * p_item)
```

AST · строки 2408–2417

```
2410 Вызывает FRAMEPRO_ASSERT(!p_item->GetNext())
2411 Вызывает p_item->SetNext(mp_Head)
2412 Записывает в mp_Head значение p_item
2413 Если (!mp_Tail)
2414   Записывает в mp_Tail значение p_item
2416 Вызывает CheckState()
```

<a id="sym-1189937"></a>

## FramePro::List::RemoveHead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2420 · function

```
T * FramePro::List::RemoveHead()
```

AST · строки 2420–2430

```
2422 Объявляет — T* p_item = mp_Head;
2423 Объявляет — T* p_new_head = p_item->GetNext();
2424 Записывает в mp_Head значение p_new_head
2425 Вызывает p_item->SetNext(NULL)
2426 Если (!p_new_head)
2427   Записывает в mp_Tail значение NULL
2428 Вызывает CheckState()
2429 Возвращает p_item
```

<a id="sym-1189938"></a>

## FramePro::List::AddTail

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2433 · function

```
void FramePro::List::AddTail(T * p_item)
```

AST · строки 2433–2450

```
2435 Вызывает FRAMEPRO_ASSERT(!p_item->GetNext())
2437 Если (mp_Tail)
2439   Вызывает FRAMEPRO_ASSERT(mp_Head)
2440   Вызывает mp_Tail->SetNext(p_item)
2442 Иначе
2444   Записывает в mp_Head значение p_item
2447 Записывает в mp_Tail значение p_item
2449 Вызывает CheckState()
```

<a id="sym-1189939"></a>

## FramePro::List::MoveAppend

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2453 · function

```
void FramePro::List::MoveAppend(List<T> & list)
```

AST · строки 2453–2471

```
2455 Если (list.IsEmpty())
2456   Завершает вызов без значения
2458 Объявляет — T* p_head = list.GetHead();
2460 Если (mp_Tail)
2461   Вызывает mp_Tail->SetNext(p_head)
2462 Иначе
2463   Записывает в mp_Head значение p_head
2465 Записывает в mp_Tail значение list.mp_Tail
2467 Вызывает list.Clear()
2468 Вызывает list.CheckState()
2470 Вызывает CheckState()
```

<a id="sym-1189940"></a>

## FramePro::List::Remove

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2474 · function

```
void FramePro::List::Remove(T * p_item)
```

AST · строки 2474–2493

```
2476 Объявляет — T* p_prev = NULL;
2477 Цикл — for(T* p_iter=mp_Head; p_iter && p_iter!=p_item; p_iter=p_iter->GetNext())
2478   Записывает в p_prev значение p_iter
2479 Вызывает FRAMEPRO_ASSERT(!p_prev || p_prev->GetNext())
2481 Объявляет — T* p_next = p_item->GetNext();
2482 Если (p_prev)
2483   Вызывает p_prev->SetNext(p_item->GetNext())
2484 Иначе
2485   Записывает в mp_Head значение p_next
2487 Если (mp_Tail == p_item)
2488   Записывает в mp_Tail значение p_prev
2490 Вызывает p_item->SetNext(NULL)
2492 Вызывает CheckState()
```

<a id="sym-1189941"></a>

## FramePro::List::CheckState

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2496 · function

```
void FramePro::List::CheckState()
```

AST · строки 2496–2506

```
2498 Вызывает FRAMEPRO_ASSERT((!mp_Head && !mp_Tail) || (mp_Head && mp_Tail))
2500 Ветка препроцессора — #if FRAMEPRO_DEBUG
2501   Объявляет — T* p_tail = mp_Head;
2502   Цикл с условием — while (p_tail && p_tail->GetNext())
2503     Записывает в p_tail значение p_tail->GetNext()
2504   Вызывает FRAMEPRO_ASSERT(mp_Tail == p_tail)
```

<a id="sym-1189942"></a>

## FramePro::ConditionalParentScope::ConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2529 · function

```
FramePro::ConditionalParentScope::ConditionalParentScope(const char * p_name)
```

AST · строки 2529–2537

```
2530 Инициализирует — : mp_Name(p_name), m_PreDuration(0), m_PostDuration(0), mp_SendBuffer(NULL), mp_Next(NULL), m_LastPopConditionalChildrenTime(0)
2536 Пустое тело функции.
```

<a id="sym-1189943"></a>

## FramePro::ConditionalParentScope::GetNext

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2539 · function

```
ConditionalParentScope * FramePro::ConditionalParentScope::GetNext() const
```

AST · строки 2539–2539

```
2539 Возвращает mp_Next
```

<a id="sym-1189944"></a>

## FramePro::ConditionalParentScope::SetNext

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2541 · function

```
void FramePro::ConditionalParentScope::SetNext(ConditionalParentScope * p_next)
```

Выполняет присваивание mp_Next из p_next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2541–2541

```
2541 Записывает в mp_Next значение p_next
```

<a id="sym-1189945"></a>

## FramePro::CallstackSet::CallstackSet

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2580 · prototype

```
FramePro::CallstackSet::CallstackSet(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190235)

<a id="sym-1189946"></a>

## FramePro::CallstackSet::~CallstackSet

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2582 · prototype

```
FramePro::CallstackSet::~CallstackSet()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190236)

<a id="sym-1189947"></a>

## FramePro::CallstackSet::Get

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2584 · prototype

```
Callstack * FramePro::CallstackSet::Get(uint64 * p_stack,int stack_size,unsigned int hash)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190238)

<a id="sym-1189948"></a>

## FramePro::CallstackSet::Add

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2586 · prototype

```
Callstack * FramePro::CallstackSet::Add(uint64 * p_stack,int stack_size,unsigned int hash)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190239)

<a id="sym-1189949"></a>

## FramePro::CallstackSet::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2588 · prototype

```
void FramePro::CallstackSet::Clear()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190241)

<a id="sym-1189950"></a>

## FramePro::CallstackSet::Grow

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2591 · prototype

```
void FramePro::CallstackSet::Grow()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190237)

<a id="sym-1189951"></a>

## FramePro::CallstackSet::Add

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2593 · prototype

```
void FramePro::CallstackSet::Add(Callstack * p_callstack)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190240)

<a id="sym-1189952"></a>

## FramePro::CallstackResult::CallstackResult

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2625 · function

```
FramePro::CallstackResult::CallstackResult()
```

AST · строки 2625–2629

```
2626 Инициализирует — : mp_Callstack(NULL), m_IsNew(false)
2628 Пустое тело функции.
```

<a id="sym-1189953"></a>

## FramePro::StackTrace::StackTrace

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2639 · prototype

```
FramePro::StackTrace::StackTrace(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190318)

<a id="sym-1189954"></a>

## FramePro::StackTrace::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2641 · prototype

```
void FramePro::StackTrace::Clear()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190319)

<a id="sym-1189955"></a>

## FramePro::StackTrace::Capture

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2643 · prototype

```
CallstackResult FramePro::StackTrace::Capture()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190320)

<a id="sym-1189956"></a>

## FramePro::FrameProTLS::HiResTimerList::GetPrev

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2681 · function

```
HiResTimerList * FramePro::FrameProTLS::HiResTimerList::GetPrev()
```

AST · строки 2681–2681

```
2681 Возвращает mp_Prev
```

<a id="sym-1189957"></a>

## FramePro::FrameProTLS::HiResTimerList::GetNext

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2682 · function

```
HiResTimerList * FramePro::FrameProTLS::HiResTimerList::GetNext()
```

AST · строки 2682–2682

```
2682 Возвращает mp_Next
```

<a id="sym-1189958"></a>

## FramePro::FrameProTLS::HiResTimerList::SetPrev

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2683 · function

```
void FramePro::FrameProTLS::HiResTimerList::SetPrev(HiResTimerList * p_prev)
```

Выполняет присваивание mp_Prev из p_prev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2683–2683

```
2683 Записывает в mp_Prev значение p_prev
```

<a id="sym-1189959"></a>

## FramePro::FrameProTLS::HiResTimerList::SetNext

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2684 · function

```
void FramePro::FrameProTLS::HiResTimerList::SetNext(HiResTimerList * p_next)
```

Выполняет присваивание mp_Next из p_next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2684–2684

```
2684 Записывает в mp_Next значение p_next
```

<a id="sym-1189960"></a>

## FramePro::FrameProTLS::FrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2688 · prototype

```
FramePro::FrameProTLS::FrameProTLS(Allocator * p_allocator,int64 clock_frequency)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190321)

<a id="sym-1189961"></a>

## FramePro::FrameProTLS::~FrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2690 · prototype

```
FramePro::FrameProTLS::~FrameProTLS()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190322)

<a id="sym-1189962"></a>

## FramePro::FrameProTLS::OnConnected

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2695 · prototype

```
bool FramePro::FrameProTLS::OnConnected(bool recording_to_file)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190326)

<a id="sym-1189963"></a>

## FramePro::FrameProTLS::OnDisconnected

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2697 · prototype

```
void FramePro::FrameProTLS::OnDisconnected()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190323)

<a id="sym-1189964"></a>

## FramePro::FrameProTLS::SendSessionInfoBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2699 · prototype

```
void FramePro::FrameProTLS::SendSessionInfoBuffer()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190329)

<a id="sym-1189965"></a>

## FramePro::FrameProTLS::OnFrameStart

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2701 · prototype

```
bool FramePro::FrameProTLS::OnFrameStart()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190332)

<a id="sym-1189966"></a>

## FramePro::FrameProTLS::FlushSendBuffers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2703 · prototype

```
void FramePro::FrameProTLS::FlushSendBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1189967"></a>

## FramePro::FrameProTLS::LockSessionInfoBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2705 · function

```
void FramePro::FrameProTLS::LockSessionInfoBuffer()
```

Передаёт управление m_SessionInfoBufferLock.Enter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2705–2705

```
2705 Вызывает m_SessionInfoBufferLock.Enter()
```

<a id="sym-1189968"></a>

## FramePro::FrameProTLS::UnlockSessionInfoBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2707 · function

```
void FramePro::FrameProTLS::UnlockSessionInfoBuffer()
```

Передаёт управление m_SessionInfoBufferLock.Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2707–2707

```
2707 Вызывает m_SessionInfoBufferLock.Leave()
```

<a id="sym-1189969"></a>

## FramePro::FrameProTLS::SetInteractive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2709 · function

```
void FramePro::FrameProTLS::SetInteractive(bool value)
```

AST · строки 2709–2713

```
2711 Записывает в m_Interactive значение value
2712 Вызывает UpdateSendStringsImmediatelyFlag()
```

<a id="sym-1189970"></a>

## FramePro::FrameProTLS::GetNext

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2715 · function

```
FrameProTLS * FramePro::FrameProTLS::GetNext() const
```

AST · строки 2715–2715

```
2715 Возвращает mp_Next
```

<a id="sym-1189971"></a>

## FramePro::FrameProTLS::SetNext

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2717 · function

```
void FramePro::FrameProTLS::SetNext(FrameProTLS * p_next)
```

Выполняет присваивание mp_Next из p_next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2717–2717

```
2717 Записывает в mp_Next значение p_next
```

<a id="sym-1189972"></a>

## FramePro::FrameProTLS::GetStringMemorySize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2719 · function

```
size_t FramePro::FrameProTLS::GetStringMemorySize() const
```

AST · строки 2719–2719

```
2719 Возвращает m_StringMemorySize + m_LiteralStringSetMemorySize
```

<a id="sym-1189973"></a>

## FramePro::FrameProTLS::GetSendBufferMemorySize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2721 · function

```
size_t FramePro::FrameProTLS::GetSendBufferMemorySize() const
```

AST · строки 2721–2721

```
2721 Возвращает m_SendBufferMemorySize + m_SessionInfoBufferMemorySize
```

<a id="sym-1189974"></a>

## FramePro::FrameProTLS::GetThreadId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2726 · function

```
FRAMEPRO_FORCE_INLINE int FramePro::FrameProTLS::GetThreadId() const
```

AST · строки 2726–2726

```
2726 Возвращает m_ThreadId
```

<a id="sym-1189975"></a>

## FramePro::FrameProTLS::IsInteractive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2728 · function

```
FRAMEPRO_FORCE_INLINE bool FramePro::FrameProTLS::IsInteractive() const
```

AST · строки 2728–2728

```
2728 Возвращает m_Interactive
```

<a id="sym-1189976"></a>

## FramePro::FrameProTLS::AllocateSpaceInBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2730 · function

```
FRAMEPRO_FORCE_INLINE void * FramePro::FrameProTLS::AllocateSpaceInBuffer(int size)
```

AST · строки 2730–2742

```
2732 Вызывает FRAMEPRO_ASSERT(m_CurrentSendBufferCriticalSection.Locked())
2733 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread() || !g_Connected)
2734 Вызывает FRAMEPRO_ASSERT(size <= m_SendBufferCapacity)
2736 Если (m_CurrentSendBufferSize + size >= m_SendBufferCapacity)
2737   Вызывает FlushCurrentSendBuffer_no_lock()
2739 Объявляет — void* p = (char*)mp_CurrentSendBuffer + m_CurrentSendBufferSize;
2740 Обновляет m_CurrentSendBufferSize операцией += с size
2741 Возвращает p
```

<a id="sym-1189977"></a>

## FramePro::FrameProTLS::AllocateSpaceInBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2745 · function

```
FRAMEPRO_FORCE_INLINE T * FramePro::FrameProTLS::AllocateSpaceInBuffer()
```

AST · строки 2745–2748

```
2747 Возвращает (T*)AllocateSpaceInBuffer(sizeof(T))
```

<a id="sym-1189978"></a>

## FramePro::FrameProTLS::SetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2750 · prototype

```
void FramePro::FrameProTLS::SetThreadName(int thread_id,const char * p_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190334)

<a id="sym-1189979"></a>

## FramePro::FrameProTLS::SetThreadOrder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2752 · prototype

```
void FramePro::FrameProTLS::SetThreadOrder(StringId thread_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190335)

<a id="sym-1189980"></a>

## FramePro::FrameProTLS::SetMainThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2754 · prototype

```
void FramePro::FrameProTLS::SetMainThread(int main_thread_id)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190336)

<a id="sym-1189981"></a>

## FramePro::FrameProTLS::RegisterString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2756 · prototype

```
StringId FramePro::FrameProTLS::RegisterString(const char * p_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189982"></a>

## FramePro::FrameProTLS::RegisterString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2758 · prototype

```
StringId FramePro::FrameProTLS::RegisterString(const wchar_t * p_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1189983"></a>

## FramePro::FrameProTLS::SendString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2760 · prototype

```
FRAMEPRO_NO_INLINE void FramePro::FrameProTLS::SendString(const char * p_string,PacketType::Enum packet_type)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 7218](symbols-1191.md#sym-1190337) · [строка 7242](symbols-1191.md#sym-1190338) · [строка 7396](symbols-1191.md#sym-1190343) · [строка 7492](symbols-1191.md#sym-1190350)

<a id="sym-1189984"></a>

## FramePro::FrameProTLS::SendString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2762 · prototype

```
FRAMEPRO_NO_INLINE void FramePro::FrameProTLS::SendString(const wchar_t * p_string,PacketType::Enum packet_type)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 7218](symbols-1191.md#sym-1190337) · [строка 7242](symbols-1191.md#sym-1190338) · [строка 7396](symbols-1191.md#sym-1190343) · [строка 7492](symbols-1191.md#sym-1190350)

<a id="sym-1189985"></a>

## FramePro::FrameProTLS::SendConnectPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2764 · prototype

```
void FramePro::FrameProTLS::SendConnectPacket(int64 clock_frequency,int process_id,Platform::Enum platform)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190330)

<a id="sym-1189986"></a>

## FramePro::FrameProTLS::SendStringLiteral

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2766 · prototype

```
void FramePro::FrameProTLS::SendStringLiteral(StringLiteralType::Enum string_literal_type,StringId string_id)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190350)

<a id="sym-1189987"></a>

## FramePro::FrameProTLS::Send

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2768 · prototype

```
void FramePro::FrameProTLS::Send(const void * p_data,int size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190331)

<a id="sym-1189988"></a>

## FramePro::FrameProTLS::SendStringsImmediately

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2770 · function

```
bool FramePro::FrameProTLS::SendStringsImmediately() const
```

AST · строки 2770–2770

```
2770 Возвращает m_SendStringsImmediately
```

<a id="sym-1189989"></a>

## FramePro::FrameProTLS::CollectSendBuffers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2772 · prototype

```
void FramePro::FrameProTLS::CollectSendBuffers(List<SendBuffer> & list)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190354)

<a id="sym-1189990"></a>

## FramePro::FrameProTLS::AddEmptySendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2774 · prototype

```
void FramePro::FrameProTLS::AddEmptySendBuffer(SendBuffer * p_send_buffer)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190333)

<a id="sym-1189991"></a>

## FramePro::FrameProTLS::SendSessionInfoPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2777 · function

```
void FramePro::FrameProTLS::SendSessionInfoPacket(const PacketT & packet)
```

AST · строки 2777–2780

```
2779 Вызывает SendSessionInfo(&packet, sizeof(packet))
```

<a id="sym-1189992"></a>

## FramePro::FrameProTLS::SendPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2782 · function

```
FRAMEPRO_FORCE_INLINE void FramePro::FrameProTLS::SendPacket(const T & packet)
```

AST · строки 2782–2782

```
2782 Вызывает Send(&packet, sizeof(packet))
```

<a id="sym-1189993"></a>

## FramePro::FrameProTLS::GetCurrentSendBufferCriticalSection

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2784 · function

```
CriticalSection & FramePro::FrameProTLS::GetCurrentSendBufferCriticalSection()
```

Границы Ctags · строки 2784–2784

```
2784 Возвращает m_CurrentSendBufferCriticalSection
```

<a id="sym-1189994"></a>

## FramePro::FrameProTLS::Shutdown

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2786 · function

```
void FramePro::FrameProTLS::Shutdown()
```

Выполняет присваивание m_ShuttingDown из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2786–2786

```
2786 Записывает в m_ShuttingDown значение true
```

<a id="sym-1189995"></a>

## FramePro::FrameProTLS::ShuttingDown

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2788 · function

```
bool FramePro::FrameProTLS::ShuttingDown() const
```

AST · строки 2788–2788

```
2788 Возвращает m_ShuttingDown
```

<a id="sym-1189996"></a>

## FramePro::FrameProTLS::FlushCurrentSendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2790 · prototype

```
FRAMEPRO_NO_INLINE bool FramePro::FrameProTLS::FlushCurrentSendBuffer()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 7081](symbols-1191.md#sym-1190330)

<a id="sym-1189997"></a>

## FramePro::FrameProTLS::PushConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2792 · prototype

```
void FramePro::FrameProTLS::PushConditionalParentScope(const char * p_name,int64 pre_duration,int64 post_duration)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190357)

<a id="sym-1189998"></a>

## FramePro::FrameProTLS::PopConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2794 · prototype

```
void FramePro::FrameProTLS::PopConditionalParentScope(bool add_children)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190358)

<a id="sym-1189999"></a>

## FramePro::FrameProTLS::SendLogPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2796 · prototype

```
void FramePro::FrameProTLS::SendLogPacket(const char * p_message)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190342)

<a id="sym-1190000"></a>

## FramePro::FrameProTLS::SendEventPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2798 · prototype

```
void FramePro::FrameProTLS::SendEventPacket(const char * p_name,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190343)

