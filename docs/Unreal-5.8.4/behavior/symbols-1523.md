# Записи 1522001–1523000

[По модулям](README.md) · [Предыдущий том](symbols-1522.md) · [Следующий том](symbols-1524.md)

<a id="sym-1522001"></a>

## FShaderCodeArchiveProcessor::BuildShaderToShadermapsArray

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2132 · function

```
void FShaderCodeArchiveProcessor::BuildShaderToShadermapsArray()
```

AST · строки 2132–2189

```
2134 Вызывает ShaderToShadermapsArray.AddDefaulted(OutHeader.ShaderEntries.Num())
2137 Объявляет — FCriticalSection ShaderLocks[1024];
2139 Вызывает ParallelFor(OutHeader.ShaderMapEntries.Num(), [this, &ShaderLocks](int32 ShaderMapIndex) { const FIoStoreShaderMapEntry& ShaderMapEntry = OutHeader.ShaderMapEntries[ShaderMapIndex]; const int32 ShaderIndicesRange[2] = { ShaderMapEntry.ShaderIndicesOffset, ShaderMapEntry.ShaderIndicesOffset + ShaderMapEntry.NumShaders }; for (int32 ShaderIndicesEntryIndex = ShaderIndicesRange[0]; ShaderIndicesEntryIndex < ShaderIndicesRange[1]; ++ShaderIndicesEntryIndex) { // add this shadermap as a dependency. const int32 ShaderIndex = OutHeader.ShaderIndices[ShaderIndicesEntryIndex]; const int32 ShaderLockNumber = ShaderIndex % UE_ARRAY_COUNT(ShaderLocks); FScopeLock Locker(&ShaderLocks[ShaderLockNumber]); ShaderToShadermapsArray[ShaderIndex].ShaderMapIndices.Add(ShaderMapIndex); } } )
2162 Объявляет — constexpr int32 kShaderSortedPerThread = 1024;
2163 Объявляет — const int32 NumThreads = (ShaderToShadermapsArray.Num() / kShaderSortedPerThread) + 1;
2164 Вызывает ParallelFor(NumThreads, [this, kShaderSortedPerThread](int32 ThreadIndex) { const int32 ShaderIndexStart = ThreadIndex * kShaderSortedPerThread; const int32 ShaderIndexEnd = FMath::Min(ShaderIndexStart + kShaderSortedPerThread, ShaderToShadermapsArray.Num()); for (int32 ShaderIndex = ShaderIndexStart; ShaderIndex < ShaderIndexEnd; ++ShaderIndex) { ShaderToShadermapsArray[ShaderIndex].ShaderMapIndices.Sort(); } }, EParallelForFlags::Unbalanced )
2179 Цикл — for (int32 ShaderIndex = 0, Num = ShaderToShadermapsArray.Num(); ShaderIndex < Num; ++ShaderIndex)
2182   Вызывает checkf(!ShaderToShadermapsArray[ShaderIndex].ShaderMapIndices.IsEmpty(), TEXT("Error converting to IoStore archive: shader (index=%d) is not referenced by any of the shadermaps!"), ShaderIndex)
2184   Записывает в ShaderToShadermapsArray[ShaderIndex].ShaderIndex значение ShaderIndex
2188 Вызывает Algo::Sort(ShaderToShadermapsArray, FShaderIndexToShaderMapIndicesPair::Sort)
```

<a id="sym-1522002"></a>

## FShaderCodeArchiveProcessor::BuildShaderToShadermapsArray::__anon49926b5a0902

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2141 · function

```
FShaderCodeArchiveProcessor::BuildShaderToShadermapsArray::__anon49926b5a0902(int32 ShaderMapIndex)
```

Лямбда AST · строки 2141–2156

```
2140 Захват лямбды — [this, &ShaderLocks]
2142 Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = OutHeader.ShaderMapEntries[ShaderMapIndex];
2143 Объявляет — const int32 ShaderIndicesRange[2] = { ShaderMapEntry.ShaderIndicesOffset, ShaderMapEntry.ShaderIndicesOffset + ShaderMapEntry.NumShaders };
2148 Цикл — for (int32 ShaderIndicesEntryIndex = ShaderIndicesRange[0]; ShaderIndicesEntryIndex < ShaderIndicesRange[1]; ++ShaderIndicesEntryIndex)
2151   Объявляет — const int32 ShaderIndex = OutHeader.ShaderIndices[ShaderIndicesEntryIndex];
2152   Объявляет — const int32 ShaderLockNumber = ShaderIndex % UE_ARRAY_COUNT(ShaderLocks);
2153   Объявляет — FScopeLock Locker(&ShaderLocks[ShaderLockNumber]);
2154   Вызывает ShaderToShadermapsArray[ShaderIndex].ShaderMapIndices.Add(ShaderMapIndex)
```

<a id="sym-1522003"></a>

## FShaderCodeArchiveProcessor::BuildShaderToShadermapsArray::__anon49926b5a0a02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2166 · function

```
FShaderCodeArchiveProcessor::BuildShaderToShadermapsArray::__anon49926b5a0a02(int32 ThreadIndex)
```

Лямбда AST · строки 2166–2173

```
2165 Захват лямбды — [this, kShaderSortedPerThread]
2167 Объявляет — const int32 ShaderIndexStart = ThreadIndex * kShaderSortedPerThread;
2168 Объявляет — const int32 ShaderIndexEnd = FMath::Min(ShaderIndexStart + kShaderSortedPerThread, ShaderToShadermapsArray.Num());
2169 Цикл — for (int32 ShaderIndex = ShaderIndexStart; ShaderIndex < ShaderIndexEnd; ++ShaderIndex)
2171   Вызывает ShaderToShadermapsArray[ShaderIndex].ShaderMapIndices.Sort()
```

<a id="sym-1522004"></a>

## FShaderCodeArchiveProcessor::SplitShaderGroupForRaytracing

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2191 · function

```
void FShaderCodeArchiveProcessor::SplitShaderGroupForRaytracing(TArray<uint32> & CurrentShaderGroup)
```

AST · строки 2191–2225

```
2193 Если (!bSeparateRaytracingShaders)
2195   Вызывает SplitShaderGroupBySize(CurrentShaderGroup)
2197 Иначе
2201   Объявляет — TArray<uint32> RaytracingShaders;
2202   Объявляет — TArray<uint32> NonraytracingShaders;
2203   Перебор — for (int32 ShaderIndex : CurrentShaderGroup)
2205     Если (LIKELY(!IsRayTracingShaderFrequency(static_cast<EShaderFrequency>(OutHeader.ShaderEntries[ShaderIndex].Frequency))))
2207       Вызывает NonraytracingShaders.Add(ShaderIndex)
2209     Иначе
2211       Вызывает RaytracingShaders.Add(ShaderIndex)
2214   Вызывает check(CurrentShaderGroup.Num() == NonraytracingShaders.Num() + RaytracingShaders.Num())
2216   Если (LIKELY(!NonraytracingShaders.IsEmpty()))
2218     Вызывает SplitShaderGroupBySize(NonraytracingShaders)
2220   Если (UNLIKELY(!RaytracingShaders.IsEmpty()))
2222     Вызывает SplitShaderGroupBySize(RaytracingShaders)
```

<a id="sym-1522005"></a>

## FShaderCodeArchiveProcessor::SplitShaderGroupBySize

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2227 · function

```
void FShaderCodeArchiveProcessor::SplitShaderGroupBySize(TArray<uint32> & CurrentShaderGroup)
```

AST · строки 2227–2318

```
2230 Объявляет — uint32 GroupSize = 0;
2231 Объявляет — const TArrayView<const FShaderCodeEntry> ShaderEntries = SerializedShaders->GetShaderEntries();
2232 Перебор — for (uint32 ShaderIdx : CurrentShaderGroup)
2234   Обновляет GroupSize операцией += с ShaderEntries[ShaderIdx].GetUncompressedSize()
2237 Если (LIKELY(GroupSize <= MaxUncompressedShaderGroupSize || CurrentShaderGroup.Num() == 1))
2239   Вызывает AddNewShaderGroup(CurrentShaderGroup)
2241 Иначе
2244   Объявляет — int32 NumNewGroups = FMath::Min(static_cast<int32>(GroupSize / MaxUncompressedShaderGroupSize + 1), CurrentShaderGroup.Num());
2245   Вызывает checkf(NumNewGroups > 1, TEXT("Off by one error in group count calculation? NumNewGroups=%d, GroupSize=%u, MaxUncompressedShaderGroupSize=%u, CurrentShaderGroup.Num()=%d"), NumNewGroups, GroupSize, MaxUncompressedShaderGroupSize, CurrentShaderGroup.Num())
2247   Объявляет — TArray<TArray<uint32>> NewGroups;
2248   Объявляет — TArray<uint32> NewGroupSizes;
2249   Вызывает NewGroups.AddDefaulted(NumNewGroups)
2250   Вызывает NewGroupSizes.AddZeroed(NumNewGroups)
2253   Вызывает CurrentShaderGroup.Sort( [this](const int32 ShaderIndexA, const int32 ShaderIndexB) { const TArrayView<const FShaderCodeEntry> ShaderEntries = SerializedShaders->GetShaderEntries(); const FShaderCodeEntry& ShaderEntryA = ShaderEntries[ShaderIndexA]; const FShaderCodeEntry& ShaderEntryB = ShaderEntries[ShaderIndexB]; uint32 UncompressedSizeA = ShaderEntryA.GetUncompressedSize(); uint32 UncompressedSizeB = ShaderEntryB.GetUncompressedSize(); if (UncompressedSizeA != UncompressedSizeB) { return UncompressedSizeA > UncompressedSizeB; } if (ShaderEntryA.Size != ShaderEntryB.Size) { return ShaderEntryA.Size > ShaderEntryB.Size; } EShaderFrequency FrequencyA = ShaderEntryA.GetFrequency(); EShaderFrequency FrequencyB = ShaderEntryB.GetFrequency(); if (FrequencyA != FrequencyB) { return FrequencyA > FrequencyB; } return ShaderEntryA.Offset > ShaderEntryB.Offset; } )
2279   Перебор — for (int32 ShaderIdx : CurrentShaderGroup)
2282     Объявляет — int32 SmallestNewGroupIdx = 0;
2283     Цикл — for (int32 IdxNewGroup = 1; IdxNewGroup < NumNewGroups; ++IdxNewGroup)
2285       Если (NewGroupSizes[IdxNewGroup] < NewGroupSizes[SmallestNewGroupIdx])
2287         Записывает в SmallestNewGroupIdx значение IdxNewGroup
2291     Вызывает NewGroups[SmallestNewGroupIdx].Add(ShaderIdx)
2292     Обновляет NewGroupSizes[SmallestNewGroupIdx] операцией += с ShaderEntries[ShaderIdx].GetUncompressedSize()
2295   Ветка препроцессора — #if DO_CHECK // sanity checks
2296     Объявляет — uint32 NewGroupTotalSize = 0;
2297     Перебор — for (uint32 NewGroupSize : NewGroupSizes)
2299       Обновляет NewGroupTotalSize операцией += с NewGroupSize
2301     Вызывает checkf(NewGroupTotalSize == GroupSize, TEXT("Original shader group was of size %u bytes, which was larger than limit %u, but it was split into %d group of total size %u, which is not %u - sizes must agree"), GroupSize, MaxUncompressedShaderGroupSize, NumNewGroups, NewGroupTotalSize, GroupSize )
2309   Перебор — for (TArray<uint32>& NewGroup : NewGroups)
2312     Если (!NewGroup.IsEmpty())
2314       Вызывает AddNewShaderGroup(NewGroup)
```

<a id="sym-1522006"></a>

## FShaderCodeArchiveProcessor::SplitShaderGroupBySize::__anon49926b5a0b02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2255 · function

```
FShaderCodeArchiveProcessor::SplitShaderGroupBySize::__anon49926b5a0b02(const int32 ShaderIndexA, const int32 ShaderIndexB)
```

Лямбда AST · строки 2255–2276

```
2254 Захват лямбды — [this]
2256 Объявляет — const TArrayView<const FShaderCodeEntry> ShaderEntries = SerializedShaders->GetShaderEntries();
2257 Объявляет — const FShaderCodeEntry& ShaderEntryA = ShaderEntries[ShaderIndexA];
2258 Объявляет — const FShaderCodeEntry& ShaderEntryB = ShaderEntries[ShaderIndexB];
2259 Объявляет — uint32 UncompressedSizeA = ShaderEntryA.GetUncompressedSize();
2260 Объявляет — uint32 UncompressedSizeB = ShaderEntryB.GetUncompressedSize();
2261 Если (UncompressedSizeA != UncompressedSizeB)
2263   Возвращает UncompressedSizeA > UncompressedSizeB
2265 Если (ShaderEntryA.Size != ShaderEntryB.Size)
2267   Возвращает ShaderEntryA.Size > ShaderEntryB.Size
2269 Объявляет — EShaderFrequency FrequencyA = ShaderEntryA.GetFrequency();
2270 Объявляет — EShaderFrequency FrequencyB = ShaderEntryB.GetFrequency();
2271 Если (FrequencyA != FrequencyB)
2273   Возвращает FrequencyA > FrequencyB
2275 Возвращает ShaderEntryA.Offset > ShaderEntryB.Offset
```

<a id="sym-1522007"></a>

## FShaderCodeArchiveProcessor::AddNewShaderGroup

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2320 · function

```
void FShaderCodeArchiveProcessor::AddNewShaderGroup(TArray<uint32> & ShaderIndicesInGroup)
```

AST · строки 2320–2392

```
2323 Вызывает ShaderIndicesInGroup.Sort( [this](const int32 ShaderIndexA, const int32 ShaderIndexB) { const FShaderCodeEntry& ShaderEntryA = SerializedShaders->GetShaderEntries()[ShaderIndexA]; const FShaderCodeEntry& ShaderEntryB = SerializedShaders->GetShaderEntries()[ShaderIndexB]; uint32 UncompressedSizeA = ShaderEntryA.GetUncompressedSize(); uint32 UncompressedSizeB = ShaderEntryB.GetUncompressedSize(); if (UncompressedSizeA != UncompressedSizeB) { return UncompressedSizeA < UncompressedSizeB; } if (ShaderEntryA.Size != ShaderEntryB.Size) { return ShaderEntryA.Size < ShaderEntryB.Size; } EShaderFrequency FrequencyA = ShaderEntryA.GetFrequency(); EShaderFrequency FrequencyB = ShaderEntryB.GetFrequency(); if (FrequencyA != FrequencyB) { return FrequencyA < FrequencyB; } return ShaderEntryA.Offset < ShaderEntryB.Offset; } )
2349 Объявляет — const int32 CurrentGroupIdx = OutHeader.ShaderGroupEntries.Num();
2350 Объявляет — FIoStoreShaderGroupEntry& GroupEntry = OutHeader.ShaderGroupEntries.AddDefaulted_GetRef();
2351 Вызывает StoredGroupShaderIndices.Add(ShaderIndicesInGroup)
2352 Записывает в GroupEntry.NumShaders значение ShaderIndicesInGroup.Num()
2355 Объявляет — const TArrayView<const FShaderHash> ShaderHashes = SerializedShaders->GetShaderHashes();
2356 Объявляет — const TArrayView<const FShaderCodeEntry> ShaderEntries = SerializedShaders->GetShaderEntries();
2360 Объявляет — FXxHash128Builder GroupHasher;
2361 Объявляет — uint32 CurrentGroupSize = 0;
2362 Цикл — for (int32 ShaderIdxIdx = 0, NumIdxIdx = ShaderIndicesInGroup.Num(); ShaderIdxIdx < NumIdxIdx; ++ShaderIdxIdx)
2364   Объявляет — int32 ShaderIndex = ShaderIndicesInGroup[ShaderIdxIdx];
2365   Объявляет — FIoStoreShaderCodeEntry& IoStoreShaderEntry = OutHeader.ShaderEntries[ShaderIndex];
2366   Записывает в IoStoreShaderEntry.ShaderGroupIndex значение CurrentGroupIdx
2367   Записывает в IoStoreShaderEntry.UncompressedOffsetInGroup значение CurrentGroupSize
2370   Вызывает GroupHasher.Update(reinterpret_cast<const uint8*>(&ShaderHashes[ShaderIndex].Hash), sizeof(FShaderHash))
2372   Объявляет — uint32 UncompressedSize = ShaderEntries[ShaderIndex].GetUncompressedSize();
2373   Вызывает GroupHasher.Update(reinterpret_cast<const uint8*>(&UncompressedSize), sizeof(UncompressedSize))
2375   Обновляет CurrentGroupSize операцией += с UncompressedSize
2380 Вызывает GroupHasher.Update(reinterpret_cast<const uint8*>(Utf8FormatName.Get()), Utf8FormatName.Length())
2381 Операция — static_assert(sizeof(uint8) == sizeof(UTF8CHAR), "Unexpected UTF-8 char size.");
2383 Записывает в GroupEntry.UncompressedSize значение CurrentGroupSize
2384 Объявляет — FXxHash128 Hash = GroupHasher.Finalize();
2385 Объявляет — uint8 HashBytes[16];
2386 Вызывает Hash.ToByteArray(HashBytes)
2387 Вызывает OutHeader.ShaderGroupIoHashes.Add(ShaderCodeArchive::GetShaderCodeChunkId(HashBytes))
2389 Обновляет Stats.TotalUncompressedMemory операцией += с CurrentGroupSize
2390 Записывает в Stats.MinGroupSize значение FMath::Min(Stats.MinGroupSize, CurrentGroupSize)
2391 Записывает в Stats.MaxGroupSize значение FMath::Max(Stats.MaxGroupSize, CurrentGroupSize)
```

<a id="sym-1522008"></a>

## FShaderCodeArchiveProcessor::AddNewShaderGroup::__anon49926b5a0c02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2325 · function

```
FShaderCodeArchiveProcessor::AddNewShaderGroup::__anon49926b5a0c02(const int32 ShaderIndexA, const int32 ShaderIndexB)
```

Лямбда AST · строки 2325–2345

```
2324 Захват лямбды — [this]
2326 Объявляет — const FShaderCodeEntry& ShaderEntryA = SerializedShaders->GetShaderEntries()[ShaderIndexA];
2327 Объявляет — const FShaderCodeEntry& ShaderEntryB = SerializedShaders->GetShaderEntries()[ShaderIndexB];
2328 Объявляет — uint32 UncompressedSizeA = ShaderEntryA.GetUncompressedSize();
2329 Объявляет — uint32 UncompressedSizeB = ShaderEntryB.GetUncompressedSize();
2330 Если (UncompressedSizeA != UncompressedSizeB)
2332   Возвращает UncompressedSizeA < UncompressedSizeB
2334 Если (ShaderEntryA.Size != ShaderEntryB.Size)
2336   Возвращает ShaderEntryA.Size < ShaderEntryB.Size
2338 Объявляет — EShaderFrequency FrequencyA = ShaderEntryA.GetFrequency();
2339 Объявляет — EShaderFrequency FrequencyB = ShaderEntryB.GetFrequency();
2340 Если (FrequencyA != FrequencyB)
2342   Возвращает FrequencyA < FrequencyB
2344 Возвращает ShaderEntryA.Offset < ShaderEntryB.Offset
```

<a id="sym-1522009"></a>

## FIoStoreShaderCodeArchive::CreateIoStoreShaderCodeArchiveHeader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2394 · function

```
void FIoStoreShaderCodeArchive::CreateIoStoreShaderCodeArchiveHeader(const FName & Format,const FSerializedShaderArchive & SerializedShaders,FIoStoreShaderCodeArchiveHeader & OutHeader)
```

AST · строки 2394–2406

```
2404 Объявляет — FShaderCodeArchiveProcessor ArchiveProcessor(Format, OutHeader);
2405 Вызывает ArchiveProcessor.ProcessSerializedShaders(SerializedShaders)
```

<a id="sym-1522010"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2408 · function

```
FArchive & operator <<(FArchive & Ar,FIoStoreShaderCodeArchiveHeader & Ref)
```

Границы Ctags · строки 2408–2418

```
2410 Операция — Ar << Ref.ShaderMapHashes
2411 Операция — Ar << Ref.ShaderHashes
2412 Операция — Ar << Ref.ShaderGroupIoHashes
2413 Операция — Ar << Ref.ShaderMapEntries
2414 Операция — Ar << Ref.ShaderEntries
2415 Операция — Ar << Ref.ShaderGroupEntries
2416 Операция — Ar << Ref.ShaderIndices
2417 Возвращает Ar
```

<a id="sym-1522011"></a>

## FIoStoreShaderCodeArchive::SaveIoStoreShaderCodeArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2420 · function

```
void FIoStoreShaderCodeArchive::SaveIoStoreShaderCodeArchive(const FIoStoreShaderCodeArchiveHeader & Header,FArchive & OutLibraryAr)
```

AST · строки 2420–2425

```
2422 Объявляет — uint32 Version = CurrentVersion;
2423 Операция — OutLibraryAr << Version
2424 Операция — OutLibraryAr << const_cast<FIoStoreShaderCodeArchiveHeader &>(Header)
```

<a id="sym-1522012"></a>

## DumpShaderCodeArchiveHashes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2428 · function

```
void DumpShaderCodeArchiveHashes(const FIoStoreShaderCodeArchiveHeader & InLibraryHeader,FArchive & Ar)
```

AST · строки 2428–2500

```
2430 Объявляет — FString DebugOutput;
2433 Объявляет — TMap<FShaderHash, TSet<FShaderHash>> ShaderToShaderMaps;
2434 Цикл — for (int32 ShaderMapIndex = 0; ShaderMapIndex < InLibraryHeader.ShaderMapEntries.Num(); ++ShaderMapIndex)
2436   Объявляет — const FShaderHash& ShaderMapHash = InLibraryHeader.ShaderMapHashes[ShaderMapIndex];
2437   Вызывает InLibraryHeader.ForEachShaderInShaderMap(ShaderMapIndex, [&](int32 ShaderIndex) { TSet<FShaderHash>& ShaderMapHahses = ShaderToShaderMaps.FindOrAdd(InLibraryHeader.ShaderHashes[ShaderIndex]); ShaderMapHahses.Add(ShaderMapHash); })
2445 Вызывает DebugOutput.Appendf(TEXT("--------------- ShaderGroupIoHashes: ---------------\n"))
2446 Цикл — for (int32 GroupIndex = 0; GroupIndex < InLibraryHeader.ShaderGroupIoHashes.Num(); ++GroupIndex)
2448   Объявляет — const FIoChunkId& ShaderGroupChunkId = InLibraryHeader.ShaderGroupIoHashes[GroupIndex];
2449   Объявляет — const FIoStoreShaderGroupEntry& GroupEntry = InLibraryHeader.ShaderGroupEntries[GroupIndex];
2450   Вызывает DebugOutput.Appendf(TEXT("IoChunk %s (%d shaders)\n"), *LexToString(ShaderGroupChunkId), GroupEntry.NumShaders)
2452   Вызывает InLibraryHeader.ForEachShaderInGroup(GroupIndex, [&](int32 ShaderIndex) { const FShaderHash& ShaderHash = InLibraryHeader.ShaderHashes[ShaderIndex]; DebugOutput.Appendf(TEXT("  %s"), *LexToString(ShaderHash)); // Append all shadermaps that reference this shader if (const TSet<FShaderHash>* FoundShaderMaps = ShaderToShaderMaps.Find(ShaderHash)) { DebugOutput.Append(TEXT(" (Referenced By Shadermaps: ")); bool bIsFirstEntry = true; for (const FShaderHash& ShaderMapHash : *FoundShaderMaps) { if (!bIsFirstEntry) { DebugOutput.Append(TEXT(", ")); } DebugOutput.Append(LexToString(ShaderMapHash)); bIsFirstEntry = false; } DebugOutput.Append(TEXT(")")); } else { DebugOutput.Append(TEXT(" (No Shadermap References)")); } DebugOutput.Append(TEXT("\n")); })
2480   Вызывает DebugOutput.Append(TEXT("\n"))
2482 Вызывает DebugOutput.Append(TEXT("\n\n\n"))
2485 Вызывает DebugOutput.Appendf(TEXT("--------------- ShaderMapHashes: ---------------\n"))
2486 Цикл — for (int32 ShaderMapIndex = 0; ShaderMapIndex < InLibraryHeader.ShaderMapEntries.Num(); ++ShaderMapIndex)
2488   Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = InLibraryHeader.ShaderMapEntries[ShaderMapIndex];
2489   Вызывает DebugOutput.Appendf(TEXT("ShaderMap %s (%d shaders)\n"), *LexToString(InLibraryHeader.ShaderMapHashes[ShaderMapIndex]), ShaderMapEntry.NumShaders)
2490   Вызывает InLibraryHeader.ForEachShaderInShaderMap(ShaderMapIndex, [&](int32 ShaderIndex) { const FShaderHash& ShaderHash = InLibraryHeader.ShaderHashes[ShaderIndex]; DebugOutput.Appendf(TEXT("  %s\n"), *LexToString(ShaderHash)); })
2495   Вызывает DebugOutput.Append(TEXT("\n"))
2498 Объявляет — FTCHARToUTF8 DebugOutputUtf8Converter(*DebugOutput);
2499 Вызывает Ar.Serialize(const_cast<UTF8CHAR*>(reinterpret_cast<const UTF8CHAR*>(DebugOutputUtf8Converter.Get())), DebugOutputUtf8Converter.Length())
```

<a id="sym-1522013"></a>

## DumpShaderCodeArchiveHashes::__anon49926b5a0d02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2438 · function

```
DumpShaderCodeArchiveHashes::__anon49926b5a0d02(int32 ShaderIndex)
```

Лямбда AST · строки 2438–2441

```
2437 Захват лямбды — [&]
2439 Объявляет — TSet<FShaderHash>& ShaderMapHahses = ShaderToShaderMaps.FindOrAdd(InLibraryHeader.ShaderHashes[ShaderIndex]);
2440 Вызывает ShaderMapHahses.Add(ShaderMapHash)
```

<a id="sym-1522014"></a>

## DumpShaderCodeArchiveHashes::__anon49926b5a0e02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2453 · function

```
DumpShaderCodeArchiveHashes::__anon49926b5a0e02(int32 ShaderIndex)
```

Лямбда AST · строки 2453–2479

```
2452 Захват лямбды — [&]
2454 Объявляет — const FShaderHash& ShaderHash = InLibraryHeader.ShaderHashes[ShaderIndex];
2455 Вызывает DebugOutput.Appendf(TEXT("  %s"), *LexToString(ShaderHash))
2458 Если (const TSet<FShaderHash>* FoundShaderMaps = ShaderToShaderMaps.Find(ShaderHash))
2460   Вызывает DebugOutput.Append(TEXT(" (Referenced By Shadermaps: "))
2461   Объявляет — bool bIsFirstEntry = true;
2462   Перебор — for (const FShaderHash& ShaderMapHash : *FoundShaderMaps)
2464     Если (!bIsFirstEntry)
2466       Вызывает DebugOutput.Append(TEXT(", "))
2468     Вызывает DebugOutput.Append(LexToString(ShaderMapHash))
2469     Записывает в bIsFirstEntry значение false
2471   Вызывает DebugOutput.Append(TEXT(")"))
2473 Иначе
2475   Вызывает DebugOutput.Append(TEXT(" (No Shadermap References)"))
2478 Вызывает DebugOutput.Append(TEXT("\n"))
```

<a id="sym-1522015"></a>

## DumpShaderCodeArchiveHashes::__anon49926b5a0f02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2491 · function

```
DumpShaderCodeArchiveHashes::__anon49926b5a0f02(int32 ShaderIndex)
```

Лямбда AST · строки 2491–2494

```
2490 Захват лямбды — [&]
2492 Объявляет — const FShaderHash& ShaderHash = InLibraryHeader.ShaderHashes[ShaderIndex];
2493 Вызывает DebugOutput.Appendf(TEXT("  %s\n"), *LexToString(ShaderHash))
```

<a id="sym-1522016"></a>

## FIoStoreShaderCodeArchive::Create

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2502 · function

```
FIoStoreShaderCodeArchive * FIoStoreShaderCodeArchive::Create(EShaderPlatform InPlatform,const FString & InLibraryName,FIoDispatcher & InIoDispatcher)
```

AST · строки 2502–2580

```
2504 Объявляет — const FName PlatformName = FName(FDataDrivenShaderPlatformInfo::GetShaderFormat(InPlatform).ToString() + TEXT("-") + FDataDrivenShaderPlatformInfo::GetName(InPlatform).ToString());
2505 Объявляет — FIoChunkId ChunkId = ShaderCodeArchive::GetShaderCodeArchiveChunkId(InLibraryName, PlatformName);
2506 Если (InIoDispatcher.DoesChunkExist(ChunkId))
2508   Объявляет — FIoBatch IoBatch = InIoDispatcher.NewBatch();
2509   Объявляет — FIoRequest IoRequest = IoBatch.Read(ChunkId, FIoReadOptions(), IoDispatcherPriority_Max);
2510   Объявляет — FEvent* Event = FPlatformProcess::GetSynchEventFromPool();
2511   Вызывает IoBatch.IssueAndTriggerEvent(Event)
2512   Вызывает Event->Wait()
2513   Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
2514   Объявляет — const FIoBuffer& IoBuffer = IoRequest.GetResultOrDie();
2515   Объявляет — FMemoryReaderView Ar(MakeArrayView(IoBuffer.Data(), IoBuffer.DataSize()));
2516   Объявляет — uint32 Version = 0;
2517   Операция — Ar << Version
2518   Если (Version == CurrentVersion)
2520     Объявляет — FIoStoreShaderCodeArchive* Library;
2521     Если (IoStoreShaderCodeArchiveFactory)
2523       Записывает в Library значение IoStoreShaderCodeArchiveFactory(InPlatform, InLibraryName, InIoDispatcher)
2525     Иначе
2527       Записывает в Library значение new FIoStoreShaderCodeArchive(InPlatform, InLibraryName, InIoDispatcher)
2529     Операция — Ar << Library->Header
2531     Объявляет — const uint32 HashSize = FMath::Min<uint32>(0x10000, 1u << FMath::CeilLogTwo(Library->Header.ShaderMapHashes.Num()));
2532     Вызывает Library->ShaderMapHashTable.Clear(HashSize, Library->Header.ShaderMapHashes.Num())
2533     Цикл — for (int32 Index = 0, Num = Library->Header.ShaderMapHashes.Num(); Index < Num; ++Index)
2535       Объявляет — const uint32 Key = GetTypeHash(Library->Header.ShaderMapHashes[Index]);
2536       Вызывает Library->ShaderMapHashTable.Add(Key, Index)
2540     Объявляет — const uint32 HashSize = FMath::Min<uint32>(0x10000, 1u << FMath::CeilLogTwo(Library->Header.ShaderHashes.Num()));
2541     Вызывает Library->ShaderHashTable.Clear(HashSize, Library->Header.ShaderHashes.Num())
2542     Цикл — for (int32 Index = 0, Num = Library->Header.ShaderHashes.Num(); Index < Num; ++Index)
2544       Объявляет — const uint32 Key = GetTypeHash(Library->Header.ShaderHashes[Index]);
2545       Вызывает Library->ShaderHashTable.Add(Key, Index)
2549     Вызывает Library->DebugVisualizer.Initialize(Library->Header.ShaderEntries.Num())
2552     Если (FParse::Param(FCommandLine::Get(), TEXT("DumpShaderLibraryHashes")))
2554       Если (!Library->Header.ShaderGroupIoHashes.IsEmpty() || !Library->Header.ShaderHashes.IsEmpty() || !Library->Header.ShaderMapHashes.IsEmpty())
2558         Объявляет — const FString DumpPath = GetShaderDebugInfoPath();
2559         Если (!FPaths::DirectoryExists(DumpPath))
2561           Вызывает MakeDebugDirectoryTreeGuarded(*DumpPath)
2563         Объявляет — const FString DumpFilename = FPaths::Combine(DumpPath, FString::Printf(TEXT("ShaderHashes-%s-%s.txt"), *InLibraryName, *PlatformName.ToString()));
2564         Вызывает UE_LOGF(LogShaderLibrary, Display, "Dump IoStoreShaderCodeArchive '%ls-%ls' header to file '%ls'", *InLibraryName, *PlatformName.ToString(), *DumpFilename)
2567         Если (TUniquePtr<FArchive> DumpFile = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*DumpFilename)))
2569           Вызывает DumpShaderCodeArchiveHashes(Library->Header, *DumpFile)
2574     Вызывает UE_LOGF(LogShaderLibrary, Display, "Using IoDispatcher for shader code library %ls. Total %d unique shaders.", *InLibraryName, Library->Header.ShaderEntries.Num())
2575     Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, Library->GetSizeBytes())
2576     Возвращает Library
2579 Возвращает nullptr
```

<a id="sym-1522017"></a>

## FIoStoreShaderCodeArchive::RegisterIoStoreShaderCodeArchiveFactory

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2584 · function

```
void FIoStoreShaderCodeArchive::RegisterIoStoreShaderCodeArchiveFactory(FCreateIoStoreShaderCodeArchiveDelegate InFactory)
```

AST · строки 2584–2587

```
2586 Записывает в IoStoreShaderCodeArchiveFactory значение MoveTemp(InFactory)
```

<a id="sym-1522018"></a>

## FIoStoreShaderCodeArchive::FIoStoreShaderCodeArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2589 · function

```
FIoStoreShaderCodeArchive::FIoStoreShaderCodeArchive(EShaderPlatform InPlatform,const FString & InLibraryName,FIoDispatcher & InIoDispatcher)
```

AST · строки 2589–2593

```
2590 Инициализирует — : FRHIShaderLibrary(InPlatform, InLibraryName) , IoDispatcher(InIoDispatcher)
2592 Пустое тело функции.
```

<a id="sym-1522019"></a>

## FIoStoreShaderCodeArchive::~FIoStoreShaderCodeArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2595 · function

```
FIoStoreShaderCodeArchive::~FIoStoreShaderCodeArchive()
```

AST · строки 2595–2599

```
2597 Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, GetSizeBytes())
2598 Вызывает Teardown()
```

<a id="sym-1522020"></a>

## FIoStoreShaderCodeArchive::OnCloseShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2601 · function

```
void FIoStoreShaderCodeArchive::OnCloseShaderCode()
```

AST · строки 2601–2610

```
2605 Объявляет — FWriteScopeLock Lock(PreloadedShaderGroupsLock);
2606 Цикл — for (TMap<int32, FShaderGroupPreloadEntry*>::TIterator Iter(PreloadedShaderGroups); Iter; ++Iter)
2608   Вызывает Iter.Value()->ShaderGroupData.Reset()
```

<a id="sym-1522021"></a>

## FIoStoreShaderCodeArchive::Teardown

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2612 · function

```
void FIoStoreShaderCodeArchive::Teardown()
```

AST · строки 2612–2641

```
2614 Вызывает DebugVisualizer.SaveShaderUsageBitmap(GetName(), GetPlatform())
2615 Объявляет — uint32 DeletedPreloadEntryBytes = 0;
2616 Объявляет — FWriteScopeLock Lock(PreloadedShaderGroupsLock);
2617 Цикл — for (TMap<int32, FShaderGroupPreloadEntry*>::TIterator Iter(PreloadedShaderGroups); Iter; ++Iter)
2619   Объявляет — FShaderGroupPreloadEntry* PreloadEntry = Iter.Value();
2621   Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
2622     Вызывает checkf(PreloadEntry->NumRefs == 0, TEXT("Group %d has still %d references on deletion. Group extended debug info: \n%s"), Iter.Key(), PreloadEntry->NumRefs, *PreloadEntry->DebugInfo)
2624     Ветка препроцессора — #else
2625       Вызывает checkf(PreloadEntry->NumRefs == 0, TEXT("Group %d has still %d references on deletion. Group extended debug info: \n%s"), Iter.Key(), PreloadEntry->NumRefs, TEXT("Not compiled in (set UE_SCA_DEBUG_PRELOADING to 1 in ShaderCodeArchive.h and recompile the game binary)"))
2629   Объявляет — const FIoStoreShaderGroupEntry& GroupEntry = Header.ShaderGroupEntries[Iter.Key()];
2630   Обновляет DeletedPreloadEntryBytes операцией += с (GroupEntry.CompressedSize + sizeof(FShaderGroupPreloadEntry))
2632   Операция — delete PreloadEntry
2634 Вызывает PreloadedShaderGroups.Empty()
2636 Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderPreloadMemory, DeletedPreloadEntryBytes)
2637 Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
2638   Объявляет — TCsvPersistentCustomStat<float>* CsvStatPreloadedShaderMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PreloadedShaderMB"), CSV_CATEGORY_INDEX(Shaders));
2639   Вызывает CsvStatPreloadedShaderMB->Sub((float)DeletedPreloadEntryBytes / (1024.0f * 1024.0f))
```

<a id="sym-1522022"></a>

## FIoStoreShaderCodeArchive::SetupPreloadEntryForLoading

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2643 · function

```
void FIoStoreShaderCodeArchive::SetupPreloadEntryForLoading(int32 ShaderGroupIndex,FShaderGroupPreloadEntry & PreloadEntry)
```

AST · строки 2643–2656

```
2645 Записывает в PreloadEntry.FramePreloadStarted значение GFrameNumber
2646 Вызывает check(!PreloadEntry.PreloadEvent)
2647 Записывает в PreloadEntry.PreloadEvent значение FGraphEvent::CreateGraphEvent()
2649 Ветка препроцессора — #if UE_SCA_VISUALIZE_SHADER_USAGE
2650   Объявляет — const FIoStoreShaderGroupEntry& GroupEntry = Header.ShaderGroupEntries[ShaderGroupIndex];
2651   Цикл — for (uint32 ShaderIdxIdx = GroupEntry.ShaderIndicesOffset, StopBeforeIdxIdx = GroupEntry.ShaderIndicesOffset + GroupEntry.NumShaders; ShaderIdxIdx < StopBeforeIdxIdx; ++ShaderIdxIdx)
2653     Вызывает DebugVisualizer.MarkPreloadedForVisualization(Header.ShaderIndices[ShaderIdxIdx])
```

<a id="sym-1522023"></a>

## FIoStoreShaderCodeArchive::PreloadShaderGroup

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2658 · function

```
bool FIoStoreShaderCodeArchive::PreloadShaderGroup(int32 ShaderGroupIndex,FGraphEventArray & OutCompletionEvents,const FString & CallsiteInfo,FCoreDelegates::FAttachShaderReadRequestFunc * AttachShaderReadRequestFuncPtr)
```

AST с фрагментами · строки 2658–2746

```
2665 Объявляет — FWriteScopeLock Lock(PreloadedShaderGroupsLock);
2666 Объявляет — FShaderGroupPreloadEntry& PreloadEntry = *FindOrAddPreloadEntry(ShaderGroupIndex);
2667 Вызывает checkf(!PreloadEntry.bNeverToBePreloaded, TEXT("We are preloading a shader group (index=%d) that shouldn't be preloaded in this run (e.g. raytracing shaders on D3D11)."), ShaderGroupIndex)
2669 Объявляет — const uint32 NumRefs = PreloadEntry.NumRefs++;
2670 Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
2671   Объявляет — FString AppendInfo = FString::Printf(TEXT("PreloadShaderGroup: NumRefs %d -> %d    CallsiteInfo: %s\n"), NumRefs, PreloadEntry.NumRefs, *CallsiteInfo );
2674   Вызывает PreloadEntry.DebugInfo.Append(AppendInfo)
2677 Объявляет — auto KickOffIoRequest = [this, AttachShaderReadRequestFuncPtr, &PreloadEntry, ShaderGroupIndex]() { SetupPreloadEntryForLoading(ShaderGroupIndex, PreloadEntry); // only global shaders and retries of asset shaders are going to hit this path, regular asset shaders will be preloaded with the package if (UNLIKELY(AttachShaderReadRequestFuncPtr == nullptr)) { #if USE_MMAPPED_SHADERARCHIVE PreloadEntry.ShaderGroupData->MappedRegionStatus = IoDispatcher.OpenMapped(Header.ShaderGroupIoHashes[ShaderGroupIndex], FIoReadOptions()); if (PreloadEntry.ShaderGroupData->MappedRegionStatus.IsOk()) { PreloadEntry.PreloadEvent->DispatchSubsequents(); PreloadEntry.PreloadEvent.SafeRelease(); } else #endif { FIoBatch IoBatch = IoDispatcher.NewBatch(); PreloadEntry.ShaderGroupData->IoRequest = IoBatch.Read(Header.ShaderGroupIoHashes[ShaderGroupIndex], FIoReadOptions(), GetShaderCodeArchivePriority()); IoBatch.IssueAndDispatchSubsequents(PreloadEntry.PreloadEvent); } } else { FCoreDelegates::FShaderReadRequestResult Result = (*AttachShaderReadRequestFuncPtr)(Header.ShaderGroupIoHashes[ShaderGroupIndex], PreloadEntry.PreloadEvent); #if USE_MMAPPED_SHADERARCHIVE PreloadEntry.ShaderGroupData->IoRequest = Result.Key; PreloadEntry.ShaderGroupData->MappedRegionStatus = Result.Value; #else PreloadEntry.ShaderGroupData->IoRequest = Result; #endif } };
2711 Если (PreloadEntry.ShaderGroupData->IoRequest.Status() == FIoStatus::Invalid #if USE_MMAPPED_SHADERARCHIVE && !PreloadEntry.ShaderGroupData->MappedRegionStatus.IsOk() #endif )
2717   Вызывает KickOffIoRequest()
2719   Объявляет — uint32 ShaderGroupSize = Header.ShaderGroupEntries[ShaderGroupIndex].CompressedSize + sizeof(FShaderGroupPreloadEntry);
2721   Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderPreloadMemory, ShaderGroupSize)
2722   Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
2723     Объявляет — TCsvPersistentCustomStat<float>* CsvStatPreloadedShaderMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PreloadedShaderMB"), CSV_CATEGORY_INDEX(Shaders));
2724     Вызывает CsvStatPreloadedShaderMB->Add((float)ShaderGroupSize / (1024.0f * 1024.0f))
2727 Иначе
2727   Если (PreloadEntry.PreloadEvent.IsValid() && PreloadEntry.PreloadEvent->IsCompleted() && PreloadEntry.ShaderGroupData->IoRequest.GetResult() == nullptr #if USE_MMAPPED_SHADERARCHIVE && !PreloadEntry.ShaderGroupData->MappedRegionStatus.IsOk() #endif )
2734     Вызывает PreloadEntry.ShaderGroupData->IoRequest.Cancel()
2735     Записывает в PreloadEntry.ShaderGroupData->IoRequest значение FIoRequest()
2736     Вызывает PreloadEntry.PreloadEvent.SafeRelease()
2738     Вызывает KickOffIoRequest()
2741 Если (AttachShaderReadRequestFuncPtr == nullptr && PreloadEntry.PreloadEvent && !PreloadEntry.PreloadEvent->IsComplete())
2743   Вызывает OutCompletionEvents.Add(PreloadEntry.PreloadEvent)
2745 Возвращает true
```

<a id="sym-1522024"></a>

## FIoStoreShaderCodeArchive::PreloadShaderGroup::__anon49926b5a1002

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2678 · function

```
FIoStoreShaderCodeArchive::PreloadShaderGroup::__anon49926b5a1002()
```

Лямбда AST с фрагментами · строки 2678–2709

```
2677 Захват лямбды — [this, AttachShaderReadRequestFuncPtr, &PreloadEntry, ShaderGroupIndex]
2679 Вызывает SetupPreloadEntryForLoading(ShaderGroupIndex, PreloadEntry)
2682 Если (UNLIKELY(AttachShaderReadRequestFuncPtr == nullptr))
2684   Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
2685     Записывает в PreloadEntry.ShaderGroupData->MappedRegionStatus значение IoDispatcher.OpenMapped(Header.ShaderGroupIoHashes[ShaderGroupIndex], FIoReadOptions())
2686     Если (PreloadEntry.ShaderGroupData->MappedRegionStatus.IsOk())
2688       Вызывает PreloadEntry.PreloadEvent->DispatchSubsequents()
2689       Вызывает PreloadEntry.PreloadEvent.SafeRelease()
2691     Фрагмент с неоднозначным синтаксисом — else
2694   Объявляет — FIoBatch IoBatch = IoDispatcher.NewBatch();
2695   Записывает в PreloadEntry.ShaderGroupData->IoRequest значение IoBatch.Read(Header.ShaderGroupIoHashes[ShaderGroupIndex], FIoReadOptions(), GetShaderCodeArchivePriority())
2696   Вызывает IoBatch.IssueAndDispatchSubsequents(PreloadEntry.PreloadEvent)
2699 Иначе
2701   Объявляет — FCoreDelegates::FShaderReadRequestResult Result = (*AttachShaderReadRequestFuncPtr)(Header.ShaderGroupIoHashes[ShaderGroupIndex], PreloadEntry.PreloadEvent);
2702   Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
2703     Записывает в PreloadEntry.ShaderGroupData->IoRequest значение Result.Key
2704     Записывает в PreloadEntry.ShaderGroupData->MappedRegionStatus значение Result.Value
2705     Ветка препроцессора — #else
2706       Записывает в PreloadEntry.ShaderGroupData->IoRequest значение Result
```

<a id="sym-1522025"></a>

## FIoStoreShaderCodeArchive::MarkPreloadEntrySkipped

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2748 · function

```
void FIoStoreShaderCodeArchive::MarkPreloadEntrySkipped(int32 ShaderGroupIndex,const FString & CallsiteInfo)
```

AST · строки 2748–2775

```
2755 Объявляет — FWriteScopeLock Lock(PreloadedShaderGroupsLock);
2756 Объявляет — FShaderGroupPreloadEntry& PreloadEntry = *FindOrAddPreloadEntry(ShaderGroupIndex);
2757 Объявляет — const uint32 NumRefs = PreloadEntry.NumRefs++;
2758 Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
2759   Объявляет — FString AppendInfo = FString::Printf(TEXT("MarkPreloadEntrySkipped: NumRefs %d -> %d    CallsiteInfo: %s\n"), NumRefs, PreloadEntry.NumRefs, *CallsiteInfo );
2762   Вызывает PreloadEntry.DebugInfo.Append(AppendInfo)
2764 Если (NumRefs == 0u)
2766   Записывает в PreloadEntry.bNeverToBePreloaded значение 1
2767   Объявляет — uint32 ShaderGroupSize = sizeof(FShaderGroupPreloadEntry);
2769   Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderPreloadMemory, ShaderGroupSize)
2770   Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
2771     Объявляет — TCsvPersistentCustomStat<float>* CsvStatPreloadedShaderMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PreloadedShaderMB"), CSV_CATEGORY_INDEX(Shaders));
2772     Вызывает CsvStatPreloadedShaderMB->Add((float)ShaderGroupSize / (1024.0f * 1024.0f))
```

<a id="sym-1522026"></a>

## FIoStoreShaderCodeArchive::GetShaderSizeBytes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2777 · function

```
uint32 FIoStoreShaderCodeArchive::GetShaderSizeBytes(int32 ShaderIndex) const
```

Возвращает результат Header.GetShaderUncompressedSize с аргументами ShaderIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2777–2780

```
2779 Возвращает Header.GetShaderUncompressedSize(ShaderIndex)
```

<a id="sym-1522027"></a>

## FIoStoreShaderCodeArchive::AddRefPreloadedShaderGroup

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2782 · function

```
void FIoStoreShaderCodeArchive::AddRefPreloadedShaderGroup(int32 ShaderGroupIndex)
```

AST · строки 2782–2787

```
2784 Объявляет — FWriteScopeLock Lock(PreloadedShaderGroupsLock);
2785 Объявляет — FShaderGroupPreloadEntry& PreloadEntry = *FindOrAddPreloadEntry(ShaderGroupIndex);
2786 Операция — PreloadEntry.NumRefs++
```

<a id="sym-1522028"></a>

## FIoStoreShaderCodeArchive::ReleasePreloadedShaderGroup

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2789 · function

```
void FIoStoreShaderCodeArchive::ReleasePreloadedShaderGroup(int32 ShaderGroupIndex)
```

AST с фрагментами · строки 2789–2796

```
2791 Вызывает ReleasePreloadEntry(ShaderGroupIndex #if UE_SCA_DEBUG_PRELOADING , FString::Printf(TEXT("ReleasePreloadedShaderGroup %d"), ShaderGroupIndex) #endif )
```

<a id="sym-1522029"></a>

## FIoStoreShaderCodeArchive::IsPreloading

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2798 · function

```
bool FIoStoreShaderCodeArchive::IsPreloading(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

AST · строки 2798–2815

```
2800 Вызывает LLM_SCOPE(ELLMTag::Shaders)
2801 Объявляет — int32 ShaderGroupIndex = GetGroupIndexForShader(ShaderIndex);
2803 Объявляет — FReadScopeLock Lock(PreloadedShaderGroupsLock);
2804 Объявляет — FShaderGroupPreloadEntry** EntryPtrPtr = PreloadedShaderGroups.Find(ShaderGroupIndex);
2805 Если (EntryPtrPtr)
2807   Объявляет — FShaderGroupPreloadEntry& Entry = **EntryPtrPtr;
2808   Если (Entry.PreloadEvent && !Entry.PreloadEvent->IsComplete())
2810     Вызывает OutCompletionEvents.Add(Entry.PreloadEvent)
2811     Возвращает true
2814 Возвращает false
```

<a id="sym-1522030"></a>

## FIoStoreShaderCodeArchive::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2817 · function

```
bool FIoStoreShaderCodeArchive::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

AST с фрагментами · строки 2817–2826

```
2819 Вызывает LLM_SCOPE(ELLMTag::Shaders)
2820 Вызывает DebugVisualizer.MarkExplicitlyPreloadedForVisualization(ShaderIndex)
2821 Возвращает PreloadShaderGroup(GetGroupIndexForShader(ShaderIndex), OutCompletionEvents #if UE_SCA_DEBUG_PRELOADING , FString::Printf(TEXT("PreloadShader %d"), ShaderIndex) #endif )
```

<a id="sym-1522031"></a>

## FIoStoreShaderCodeArchive::GroupOnlyContainsRaytracingShaders

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2828 · function

```
bool FIoStoreShaderCodeArchive::GroupOnlyContainsRaytracingShaders(int32 ShaderGroupIndex) const
```

AST · строки 2828–2841

```
2830 Объявляет — const FIoStoreShaderGroupEntry& GroupEntry = Header.ShaderGroupEntries[ShaderGroupIndex];
2831 Цикл — for (uint32 ShaderIdxIdx = GroupEntry.ShaderIndicesOffset, StopIdxIdx = GroupEntry.ShaderIndicesOffset + GroupEntry.NumShaders; ShaderIdxIdx < StopIdxIdx; ++ShaderIdxIdx)
2833   Объявляет — int32 ShaderIndex = Header.ShaderIndices[ShaderIdxIdx];
2834   Если (!IsRayTracingShaderFrequency(static_cast<EShaderFrequency>(Header.ShaderEntries[ShaderIndex].Frequency)))
2836     Возвращает false
2840 Возвращает true
```

<a id="sym-1522032"></a>

## FIoStoreShaderCodeArchive::PreloadShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2843 · function

```
bool FIoStoreShaderCodeArchive::PreloadShaderMap(int32 ShaderMapIndex,FGraphEventArray & OutCompletionEvents)
```

AST с фрагментами · строки 2843–2879

```
2845 Вызывает LLM_SCOPE(ELLMTag::Shaders)
2846 Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG(*LibraryName)
2847 Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = Header.ShaderMapEntries[ShaderMapIndex];
2849 Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
2850   Объявляет — FString Callsite = FString::Printf(TEXT("PreloadShaderMap %d"), ShaderMapIndex);
2852 Цикл — for (uint32 i = 0u; i < ShaderMapEntry.NumShaders; ++i)
2854   Объявляет — const int32 ShaderIndex = Header.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i];
2855   Объявляет — const int32 ShaderGroupIndex = GetGroupIndexForShader(ShaderIndex);
2857   Ветка препроцессора — #if RHI_RAYTRACING
2858     Если (!IsRayTracingAllowed() && !IsCreateShadersOnLoadEnabled() && GroupOnlyContainsRaytracingShaders(ShaderGroupIndex))
2860       Вызывает MarkPreloadEntrySkipped(ShaderGroupIndex #if UE_SCA_DEBUG_PRELOADING , Callsite #endif )
2865       Переходит к следующей итерации — continue;
2870   Вызывает DebugVisualizer.MarkExplicitlyPreloadedForVisualization(ShaderIndex)
2871   Вызывает PreloadShaderGroup(ShaderGroupIndex, OutCompletionEvents #if UE_SCA_DEBUG_PRELOADING , Callsite #endif )
2878 Возвращает true
```

<a id="sym-1522033"></a>

## FIoStoreShaderCodeArchive::ResolveShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2881 · function

```
bool FIoStoreShaderCodeArchive::ResolveShaderMap(int32 ShaderMapIndex,FCoreDelegates::FIoChunkIdResolvedFunc IoChunkIdResolvedFunc) const
```

AST · строки 2881–2901

```
2884 Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = Header.ShaderMapEntries[ShaderMapIndex];
2885 Цикл — for (uint32 Index = 0u; Index < ShaderMapEntry.NumShaders; ++Index)
2887   Объявляет — const int32 ShaderIndex = Header.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + Index];
2888   Объявляет — const int32 ShaderGroupIndex = GetGroupIndexForShader(ShaderIndex);
2890   Ветка препроцессора — #if RHI_RAYTRACING
2891     Если (!IsRayTracingAllowed() && !IsCreateShadersOnLoadEnabled() && GroupOnlyContainsRaytracingShaders(ShaderGroupIndex))
2893       Переходит к следующей итерации — continue;
2897   Объявляет — const FIoChunkId& ShaderGroupChunkId = Header.ShaderGroupIoHashes[ShaderGroupIndex];
2898   Вызывает IoChunkIdResolvedFunc(ShaderGroupChunkId)
2900 Возвращает true
```

<a id="sym-1522034"></a>

## FIoStoreShaderCodeArchive::PreloadShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2903 · function

```
bool FIoStoreShaderCodeArchive::PreloadShaderMap(int32 ShaderMapIndex,FCoreDelegates::FAttachShaderReadRequestFunc AttachShaderReadRequestFunc)
```

AST с фрагментами · строки 2903–2940

```
2905 Вызывает LLM_SCOPE(ELLMTag::Shaders)
2906 Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG(*LibraryName)
2907 Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = Header.ShaderMapEntries[ShaderMapIndex];
2909 Объявляет — FGraphEventArray Dummy;
2910 Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
2911   Объявляет — FString Callsite = FString::Printf(TEXT("PreloadShaderMap(AttachShaderReadRequestFunc) %d"), ShaderMapIndex);
2913 Цикл — for (uint32 i = 0u; i < ShaderMapEntry.NumShaders; ++i)
2915   Объявляет — const int32 ShaderIndex = Header.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + i];
2916   Объявляет — const int32 ShaderGroupIndex = GetGroupIndexForShader(ShaderIndex);
2918   Ветка препроцессора — #if RHI_RAYTRACING
2919     Если (!IsRayTracingAllowed() && !IsCreateShadersOnLoadEnabled() && GroupOnlyContainsRaytracingShaders(ShaderGroupIndex))
2921       Вызывает MarkPreloadEntrySkipped(ShaderGroupIndex #if UE_SCA_DEBUG_PRELOADING , Callsite #endif )
2926       Переходит к следующей итерации — continue;
2931   Вызывает DebugVisualizer.MarkExplicitlyPreloadedForVisualization(ShaderIndex)
2932   Вызывает PreloadShaderGroup(ShaderGroupIndex, Dummy, #if UE_SCA_DEBUG_PRELOADING Callsite, #endif &AttachShaderReadRequestFunc)
2939 Возвращает true
```

<a id="sym-1522035"></a>

## FIoStoreShaderCodeArchive::ReleasePreloadEntry

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 2942 · function

```
void FIoStoreShaderCodeArchive::ReleasePreloadEntry(int32 ShaderGroupIndex,const FString & CallsiteInfo)
```

AST · строки 2942–2998

```
2948 Объявляет — FWriteScopeLock Lock(PreloadedShaderGroupsLock);
2949 Объявляет — FShaderGroupPreloadEntry** ExistingEntry = PreloadedShaderGroups.Find(ShaderGroupIndex);
2950 Вызывает ensureMsgf(ExistingEntry, TEXT("Preload entry for shader group %d should exist if we're asked to release it"), ShaderGroupIndex)
2951 Если (ExistingEntry)
2953   Объявляет — FShaderGroupPreloadEntry* PreloadEntry = *ExistingEntry;
2955   Объявляет — const uint32 ShaderNumRefs = PreloadEntry->NumRefs--;
2956   Вызывает check(ShaderNumRefs > 0u)
2958   Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
2959     Объявляет — FString AppendInfo = FString::Printf(TEXT("ReleasePreloadEntry: NumRefs %d -> %d    CallsiteInfo: %s\n"), ShaderNumRefs, PreloadEntry->NumRefs, *CallsiteInfo );
2962     Вызывает PreloadEntry->DebugInfo.Append(AppendInfo)
2965   Если (ShaderNumRefs == 1u)
2967     Объявляет — uint32 ShaderGroupLoadBytes = 0;
2968     Если (!PreloadEntry->bNeverToBePreloaded)
2970       Вызывает PreloadEntry->ShaderGroupData.Reset()
2971       Вызывает PreloadEntry->PreloadEvent.SafeRelease()
2972       Объявляет — const FIoStoreShaderGroupEntry& GroupEntry = Header.ShaderGroupEntries[ShaderGroupIndex];
2973       Записывает в ShaderGroupLoadBytes значение GroupEntry.CompressedSize + sizeof(FShaderGroupPreloadEntry)
2975     Иначе
2977       Записывает в ShaderGroupLoadBytes значение sizeof(FShaderGroupPreloadEntry)
2980     Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
2981       Если (0)
2983         Вызывает UE_LOGF(LogInit, Log, "Group %d has still %d references on deletion. Group extended debug info: \n%ls", ShaderGroupIndex, PreloadEntry->NumRefs, *PreloadEntry->DebugInfo)
2988     Операция — delete PreloadEntry
2989     Вызывает PreloadedShaderGroups.Remove(ShaderGroupIndex)
2991     Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderPreloadMemory, ShaderGroupLoadBytes)
2992     Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
2993       Объявляет — TCsvPersistentCustomStat<float>* CsvStatPreloadedShaderMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("PreloadedShaderMB"), CSV_CATEGORY_INDEX(Shaders));
2994       Вызывает CsvStatPreloadedShaderMB->Sub((float)ShaderGroupLoadBytes / (1024.0f * 1024.0f))
```

<a id="sym-1522036"></a>

## FIoStoreShaderCodeArchive::ReleasePreloadedShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 3000 · function

```
void FIoStoreShaderCodeArchive::ReleasePreloadedShader(int32 ShaderIndex)
```

AST с фрагментами · строки 3000–3007

```
3002 Вызывает ReleasePreloadEntry(GetGroupIndexForShader(ShaderIndex) #if UE_SCA_DEBUG_PRELOADING , FString::Printf(TEXT("ReleasePreloadedShader %d"), ShaderIndex) #endif )
```

<a id="sym-1522037"></a>

## FIoStoreShaderCodeArchive::IsShaderMapResolved

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 3009 · function

```
bool FIoStoreShaderCodeArchive::IsShaderMapResolved(int32 ShaderMapIndex) const
```

AST · строки 3009–3027

```
3012 Объявляет — const FIoStoreShaderMapEntry& ShaderMapEntry = Header.ShaderMapEntries[ShaderMapIndex];
3013 Цикл — for (uint32 ShaderIndex = 0; ShaderIndex < ShaderMapEntry.NumShaders; ++ShaderIndex)
3015   Объявляет — const uint32 MappedShaderIndex = Header.ShaderIndices[ShaderMapEntry.ShaderIndicesOffset + ShaderIndex];
3016   Объявляет — const int32 GroupIndex = GetGroupIndexForShader(static_cast<int32>(MappedShaderIndex));
3017   Объявляет — const FIoChunkId& GroupChunkId = Header.ShaderGroupIoHashes[GroupIndex];
3019   Если (!IoDispatcher.GetSizeForChunk(GroupChunkId).IsOk())
3021     Вызывает UE_LOGF(LogShaderLibrary, Warning, "Shadermap '%ls' (%d) not resolved in library %ls because IoChunk '%ls' is not available", *LexToString(Header.ShaderMapHashes[ShaderMapIndex]), ShaderMapIndex, *GetName(), *LexToString(GroupChunkId))
3023     Возвращает false
3026 Возвращает true
```

<a id="sym-1522038"></a>

## FIoStoreShaderCodeArchive::FindShaderMapIndex

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 3029 · function

```
int32 FIoStoreShaderCodeArchive::FindShaderMapIndex(const FShaderHash & Hash)
```

AST · строки 3029–3040

```
3031 Объявляет — const uint32 Key = GetTypeHash(Hash);
3032 Цикл — for (uint32 Index = ShaderMapHashTable.First(Key); ShaderMapHashTable.IsValid(Index); Index = ShaderMapHashTable.Next(Index))
3034   Если (Header.ShaderMapHashes[Index] == Hash)
3036     Возвращает Index
3039 Возвращает INDEX_NONE
```

<a id="sym-1522039"></a>

## FIoStoreShaderCodeArchive::FindShaderIndex

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 3042 · function

```
int32 FIoStoreShaderCodeArchive::FindShaderIndex(const FShaderHash & Hash)
```

AST · строки 3042–3053

```
3044 Объявляет — const uint32 Key = GetTypeHash(Hash);
3045 Цикл — for (uint32 Index = ShaderHashTable.First(Key); ShaderHashTable.IsValid(Index); Index = ShaderHashTable.Next(Index))
3047   Если (Header.ShaderHashes[Index] == Hash)
3049     Возвращает Index
3052 Возвращает INDEX_NONE
```

<a id="sym-1522040"></a>

## GetIoRequestBackendName

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 3055 · function

```
const TCHAR * GetIoRequestBackendName(const FIoRequest & IoRequest)
```

AST · строки 3055–3060

```
3057 Объявляет — FIoRequestDebugInfo DebugInfo;
3058 Вызывает FIoDispatcherInternal::GetDebugInfo(IoRequest, DebugInfo)
3059 Возвращает DebugInfo.BackendName ? DebugInfo.BackendName : TEXT("<None>")
```

<a id="sym-1522041"></a>

## FIoStoreShaderCodeArchive::CreateShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 3062 · function

```
TRefCountPtr<FRHIShader> FIoStoreShaderCodeArchive::CreateShader(int32 ShaderIndex,bool bRequired)
```

AST с фрагментами · строки 3062–3267

```
3064 Вызывает LLM_SCOPE(ELLMTag::Shaders)
3066 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FIoStoreShaderCodeArchive::CreateShader)
3068 Объявляет — TRefCountPtr<FRHIShader> Shader;
3070 Объявляет — const FIoStoreShaderCodeEntry& ShaderEntry = Header.ShaderEntries[ShaderIndex];
3071 Объявляет — const int32 GroupIndex = GetGroupIndexForShader(ShaderIndex);
3074 Объявляет — FGraphEventArray Dummy;
3075 Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
3076   Объявляет — FString Callsite = FString::Printf(TEXT("CreateShader %d"), ShaderIndex);
3078 Вызывает PreloadShaderGroup(GroupIndex, Dummy #if UE_SCA_DEBUG_PRELOADING , Callsite #endif )
3084 Объявляет — FShaderGroupPreloadEntry* PreloadEntryPtr;
3086 Объявляет — FReadScopeLock Lock(PreloadedShaderGroupsLock);
3087 Записывает в PreloadEntryPtr значение FindExistingPreloadEntry(GroupIndex)
3089 Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
3090   Если (!PreloadEntryPtr->ShaderGroupData->MappedRegionStatus.IsOk())
3094     Если (!PreloadEntryPtr->ShaderGroupData->IoRequest.Status().IsCompleted())
3096       Вызывает PreloadEntryPtr->ShaderGroupData->IoRequest.UpdatePriority(IoDispatcherPriority_Max)
3098     Объявляет — FGraphEventRef Event = PreloadEntryPtr->PreloadEvent;
3100     Объявляет — bool bMissedPreLoaded = false;
3101     Объявляет — const bool bNeededToWait = Event.IsValid() && !Event->IsComplete();
3102     Если (bNeededToWait)
3104       Если (!bRequired)
3106         Записывает в PreloadEntryPtr значение nullptr
3107         Фрагмент с неоднозначным синтаксисом — ReleasePreloadEntry(GroupIndex
3108         Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
3109           Фрагмент с неоднозначным синтаксисом — , Callsite
3111         Фрагмент с неоднозначным синтаксисом — )
3111         Операция — ;
3112         Возвращает Shader
3115       Записывает в bMissedPreLoaded значение true
3116       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlockingShaderLoad)
3118       Объявляет — const double TimeStarted = FPlatformTime::Seconds();
3119       Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(Event)
3120       Объявляет — const double WaitDuration = FPlatformTime::Seconds() - TimeStarted;
3123       Если (WaitDuration > GShaderCodeLibraryMaxShaderPreloadWaitTime)
3125         Вызывает UE_LOGF(LogShaderLibrary, Warning, "Spent %.2f ms in a blocking wait for shader preload, NumRefs: %d, FramePreloadStarted: %d, CurrentFrame: %d", WaitDuration * 1000.0, PreloadEntryPtr->NumRefs, PreloadEntryPtr->FramePreloadStarted, GFrameNumber)
3127       Вызывает CSV_CUSTOM_STAT(Shaders, PreloadShaderMiss, 1, ECsvCustomStatOp::Accumulate)
3128       Вызывает CSV_CUSTOM_STAT(Shaders, PreloadShaderWaitTime, WaitDuration * 1000.0f, ECsvCustomStatOp::Accumulate)
3131     Ветка препроцессора — #if !UE_BUILD_SHIPPING
3132       Объявляет — const bool bSimulateFailure = !bRequired && GShaderCodeLibraryOptionalShaderFailChance > 0.0f && FMath::FRand() < GShaderCodeLibraryOptionalShaderFailChance;
3133       Ветка препроцессора — #else
3134         Объявляет — const bool bSimulateFailure = false;
3138     Если (bSimulateFailure || UNLIKELY(PreloadEntryPtr->ShaderGroupData->IoRequest.GetResult() == nullptr))
3140       Вызывает UE_LOGF(LogShaderLibrary, Warning, "IoRequest backing buffer is not there %s. Library '%ls', shader hash '%ls' (freq=%lld), group %d IoChunkId '%ls', started preloading at frame %d, current frame is %d, preloading %ls", bRequired ? "when we need it, about to crash" : "and not required", *GetName(), *Header.ShaderHashes[ShaderIndex].ToString(), ShaderEntry.Frequency, GroupIndex, *LexToString(Header.ShaderGroupIoHashes[GroupIndex]), PreloadEntryPtr->FramePreloadStarted, GFrameNumber, PreloadEntryPtr->PreloadEvent.IsValid() ? (PreloadEntryPtr->PreloadEvent->IsComplete() ? TEXT("is complete") : TEXT("is NOT complete!")) : TEXT("event is NOT VALID!") )
3151       Если (!bRequired)
3153         Вызывает ReleasePreloadEntry(GroupIndex #if UE_SCA_DEBUG_PRELOADING , Callsite #endif )
3158         Возвращает Shader
3163   Объявляет — const uint8* ShaderCode = nullptr;
3164   Объявляет — uint32 DataSize = 0;
3165   Ветка препроцессора — #if USE_MMAPPED_SHADERARCHIVE
3166     Если (PreloadEntryPtr->ShaderGroupData->MappedRegionStatus.IsOk())
3168       Объявляет — IMappedFileRegion* MappedFileRegion = PreloadEntryPtr->ShaderGroupData->MappedRegionStatus.ValueOrDie().MappedFileRegion;
3169       Записывает в ShaderCode значение MappedFileRegion->GetMappedPtr()
3170       Записывает в DataSize значение MappedFileRegion->GetMappedSize()
3172     Фрагмент с неоднозначным синтаксисом — else
3175   Объявляет — const FIoBuffer& IoBuffer = PreloadEntryPtr->ShaderGroupData->IoRequest.GetResultOrDie();
3176   Записывает в ShaderCode значение IoBuffer.Data()
3177   Записывает в DataSize значение IoBuffer.DataSize()
3180   Вызывает UE_LOGF(LogShaderLibrary, VeryVerbose, "Received shader chunk '%ls' in library '%ls' from '%ls'", *LexToString(Header.ShaderGroupIoHashes[GroupIndex]), *GetName(), GetIoRequestBackendName(PreloadEntryPtr->ShaderGroupData->IoRequest))
3184   Объявляет — FMemStackBase& MemStack = FMemStack::Get();
3185   Объявляет — FMemMark Mark(MemStack);
3186   Объявляет — FIoStoreShaderGroupEntry& GroupEntry = Header.ShaderGroupEntries[GroupIndex];
3187   Объявляет — const bool IsGroupCompressed = GroupEntry.IsGroupCompressed();
3188   Если (IsGroupCompressed)
3190     Объявляет — uint8* UncompressedCode = reinterpret_cast<uint8*>(MemStack.Alloc(GroupEntry.UncompressedSize, 16));
3191     Вызывает DecompressShadergroupWithOodleAndExtraLogging(GroupIndex, Header.ShaderGroupIoHashes[GroupIndex], GroupEntry, ShaderIndex, ShaderEntry.ShaderGroupIndex, Header.ShaderHashes[ShaderIndex], UncompressedCode, GroupEntry.UncompressedSize, ShaderCode, DataSize)
3192     Записывает в ShaderCode значение reinterpret_cast<uint8*>(UncompressedCode) + ShaderEntry.UncompressedOffsetInGroup
3194     Ветка препроцессора — #if UE_SCA_VISUALIZE_SHADER_USAGE
3195       Цикл — for (uint32 ShaderIdxIdx = GroupEntry.ShaderIndicesOffset, StopBeforeIdxIdx = GroupEntry.ShaderIndicesOffset + GroupEntry.NumShaders; ShaderIdxIdx < StopBeforeIdxIdx; ++ShaderIdxIdx)
3197         Вызывает DebugVisualizer.MarkDecompressedForVisualization(Header.ShaderIndices[ShaderIdxIdx])
3201   Иначе
3203     Обновляет ShaderCode операцией += с ShaderEntry.UncompressedOffsetInGroup
3205   Объявляет — auto MakeCreateShaderDesc = [this, IsGroupCompressed, ShaderCode, ShaderIndex, PreloadEntryPtr]() -> FRHICreateShaderDesc { if (IsGroupCompressed) { return FRHICreateShaderDesc(MakeArrayView(ShaderCode, Header.GetShaderUncompressedSize(ShaderIndex)), this); } OnShaderGroupDataOwnerCreated(); return FRHICreateShaderDesc( MakeArrayView(ShaderCode, Header.GetShaderUncompressedSize(ShaderIndex)), [this, ShaderGroupDataSharedPtr = PreloadEntryPtr->ShaderGroupData](void*) { // ShaderGroupDataSharedPtr will be released when this lambda is destroyed OnShaderGroupDataOwnerReleased(); }, this); };
3221   Объявляет — FRHICreateShaderDesc CreateShaderDesc = MakeCreateShaderDesc();
3223   Выбор ветви — switch (ShaderEntry.Frequency)
3225     Ветка SF_Vertex
3225       Записывает в Shader значение RHICreateVertexShader(CreateShaderDesc)
3225       Выходит из ближайшего цикла или switch — break;
3226     Ветка SF_Mesh
3226       Записывает в Shader значение RHICreateMeshShader(CreateShaderDesc)
3226       Выходит из ближайшего цикла или switch — break;
3227     Ветка SF_Amplification
3227       Записывает в Shader значение RHICreateAmplificationShader(CreateShaderDesc)
3227       Выходит из ближайшего цикла или switch — break;
3228     Ветка SF_Pixel
3228       Записывает в Shader значение RHICreatePixelShader(CreateShaderDesc)
3228       Выходит из ближайшего цикла или switch — break;
3229     Ветка SF_Geometry
3229       Записывает в Shader значение RHICreateGeometryShader(CreateShaderDesc)
3229       Выходит из ближайшего цикла или switch — break;
3230     Ветка SF_Compute
3230       Записывает в Shader значение RHICreateComputeShader(CreateShaderDesc)
3230       Выходит из ближайшего цикла или switch — break;
3231     Ветка SF_WorkGraphRoot
3231       Записывает в Shader значение RHICreateWorkGraphShader(CreateShaderDesc, SF_WorkGraphRoot)
3231       Выходит из ближайшего цикла или switch — break;
3232     Ветка SF_WorkGraphComputeNode
3232       Записывает в Shader значение RHICreateWorkGraphShader(CreateShaderDesc, SF_WorkGraphComputeNode)
3232       Выходит из ближайшего цикла или switch — break;
3233     Ветка SF_RayGen
3233     Ветка SF_RayMiss
3233     Ветка SF_RayHitGroup
3233     Ветка SF_RayCallable
3234     Ветка препроцессора — #if RHI_RAYTRACING
3235       Если (GRHISupportsRayTracing && GRHISupportsRayTracingShaders)
3237         Записывает в Shader значение RHICreateRayTracingShader(CreateShaderDesc, ShaderEntry.GetFrequency())
3240     Выходит из ближайшего цикла или switch — break;
3241     Ветка default
3241       Вызывает checkNoEntry()
3241       Выходит из ближайшего цикла или switch — break;
3243   Вызывает DebugVisualizer.MarkCreatedForVisualization(ShaderIndex)
3245   Записывает в PreloadEntryPtr значение nullptr
3247   Фрагмент с неоднозначным синтаксисом — ReleasePreloadEntry(GroupIndex
3248   Ветка препроцессора — #if UE_SCA_DEBUG_PRELOADING
3249     Фрагмент с неоднозначным синтаксисом — , Callsite
3251   Фрагмент с неоднозначным синтаксисом — )
3251   Операция — ;
3254   Если (Shader)
3256     Вызывает INC_DWORD_STAT(STAT_Shaders_NumShadersCreated)
3258     Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
3259       Объявляет — TCsvPersistentCustomStat<int>* CsvStatNumShadersCreated = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersCreated"), CSV_CATEGORY_INDEX(Shaders));
3260       Вызывает CsvStatNumShadersCreated->Add(1)
3263     Вызывает Shader->SetHash(Header.ShaderHashes[ShaderIndex])
3266   Возвращает Shader
```

<a id="sym-1522042"></a>

## FIoStoreShaderCodeArchive::CreateShader::__anon49926b5a1102

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 3206 · function

```
FRHICreateShaderDesc FIoStoreShaderCodeArchive::CreateShader::__anon49926b5a1102()
```

Лямбда AST · строки 3206–3220

```
3205 Захват лямбды — [this, IsGroupCompressed, ShaderCode, ShaderIndex, PreloadEntryPtr]
3207 Если (IsGroupCompressed)
3209   Возвращает FRHICreateShaderDesc(MakeArrayView(ShaderCode, Header.GetShaderUncompressedSize(ShaderIndex)), this)
3211 Вызывает OnShaderGroupDataOwnerCreated()
3212 Возвращает FRHICreateShaderDesc( MakeArrayView(ShaderCode, Header.GetShaderUncompressedSize(ShaderIndex)), [this, ShaderGroupDataSharedPtr = PreloadEntryPtr->ShaderGroupData](void*) { // ShaderGroupDataSharedPtr will be released when this lambda is destroyed OnShaderGroupDataOwnerReleased(); }, this)
```

<a id="sym-1522043"></a>

## FIoStoreShaderCodeArchive::CreateShader::__anon49926b5a1102::__anon49926b5a1202

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeArchive.cpp, строка 3215 · function

```
FIoStoreShaderCodeArchive::CreateShader::__anon49926b5a1102::__anon49926b5a1202(void*)
```

Лямбда AST · строки 3215–3218

```
3214 Захват лямбды — [this, ShaderGroupDataSharedPtr = PreloadEntryPtr->ShaderGroupData]
3217 Вызывает OnShaderGroupDataOwnerReleased()
```

<a id="sym-1522044"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 75 · prototype

```
DEFINE_LOG_CATEGORY(LogShaderLibrary)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1522045"></a>

## UE::ShaderLibrary::Private::FMountedPakFileInfo::FMountedPakFileInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 105 · function

```
UE::ShaderLibrary::Private::FMountedPakFileInfo::FMountedPakFileInfo(int32 InChunkId)
```

AST · строки 105–109

```
106 Инициализирует — : PakFilename(TEXT("Fake")), ChunkId(InChunkId)
108 Пустое тело функции.
```

<a id="sym-1522046"></a>

## UE::ShaderLibrary::Private::FMountedPakFileInfo::FMountedPakFileInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 112 · function

```
UE::ShaderLibrary::Private::FMountedPakFileInfo::FMountedPakFileInfo(const FString & InMountPoint,int32 InChunkId)
```

AST · строки 112–117

```
113 Инициализирует — : PakFilename(TEXT("Fake")), MountPoint(InMountPoint), ChunkId(InChunkId)
116 Пустое тело функции.
```

<a id="sym-1522047"></a>

## UE::ShaderLibrary::Private::FMountedPakFileInfo::FMountedPakFileInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 120 · function

```
UE::ShaderLibrary::Private::FMountedPakFileInfo::FMountedPakFileInfo(const IPakFile & PakFile)
```

AST · строки 120–125

```
121 Инициализирует — : PakFilename(PakFile.PakGetPakFilename()), MountPoint(PakFile.PakGetMountPoint()), ChunkId(PakFile.PakGetPakchunkIndex())
124 Пустое тело функции.
```

<a id="sym-1522048"></a>

## UE::ShaderLibrary::Private::FMountedPakFileInfo::ToString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 127 · function

```
FString UE::ShaderLibrary::Private::FMountedPakFileInfo::ToString() const
```

AST · строки 127–130

```
129 Возвращает FString::Printf(TEXT("ChunkID:%d Root:%s File:%s"), ChunkId, *MountPoint, *PakFilename)
```

<a id="sym-1522049"></a>

## UE::ShaderLibrary::Private::GetTypeHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 132 · function

```
uint32 UE::ShaderLibrary::Private::GetTypeHash(const FMountedPakFileInfo & InData)
```

AST · строки 132–135

```
134 Возвращает HashCombine(HashCombine(GetTypeHash(InData.PakFilename), GetTypeHash(InData.MountPoint)), ::GetTypeHash(InData.ChunkId))
```

<a id="sym-1522050"></a>

## UE::ShaderLibrary::Private::operator ==

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 137 · function

```
bool UE::ShaderLibrary::Private::operator ==(const FMountedPakFileInfo & A,const FMountedPakFileInfo & B)
```

AST · строки 137–140

```
139 Возвращает A.PakFilename == B.PakFilename && A.MountPoint == B.MountPoint && A.ChunkId == B.ChunkId
```

<a id="sym-1522051"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::FNamedShaderLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 167 · function

```
UE::ShaderLibrary::Private::FNamedShaderLibrary::FNamedShaderLibrary(const FString & InLogicalName,const EShaderPlatform InShaderPlatform,const FString & InBaseDirectory)
```

AST · строки 167–172

```
168 Инициализирует — : LogicalName(InLogicalName) , ShaderPlatform(InShaderPlatform) , BaseDirectory(InBaseDirectory)
171 Пустое тело функции.
```

<a id="sym-1522052"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::GetNumComponents

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 174 · function

```
int32 UE::ShaderLibrary::Private::FNamedShaderLibrary::GetNumComponents() const
```

Возвращает результат Components.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает Components.Num()
```

<a id="sym-1522053"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::GetPresentChunks

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 182 · function

```
TSet<int32> UE::ShaderLibrary::Private::FNamedShaderLibrary::GetPresentChunks()
```

AST · строки 182–197

```
184 Объявляет — FRWScopeLock ReadLock(ComponentsMutex, SLT_ReadOnly);
185 Объявляет — TSet<int32> PresentChunks;
187 Перебор — for (const FShaderLibraryInstancePriorityPair& Component : Components)
189   Объявляет — int32 ChunkId = Component.Value->GetChunkId();
190   Если (LIKELY(ChunkId != INDEX_NONE))
192     Вызывает PresentChunks.Add(ChunkId)
196 Возвращает MoveTemp(PresentChunks)
```

<a id="sym-1522054"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::GetLibraryChunkInfo

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 209 · function

```
FShaderLibraryChunkInfo UE::ShaderLibrary::Private::FNamedShaderLibrary::GetLibraryChunkInfo(const FMountedPakFileInfo & MountInfo) const
```

AST · строки 209–233

```
211 Объявляет — constexpr int32 kChunkIdSuffixOffsetRange = 100000;
212 Объявляет — constexpr int32 kChunkIdSuffixBitmask = 0xFF;
214 Объявляет — FShaderLibraryChunkInfo ChunkInfo;
215 Записывает в ChunkInfo.ChunkLibraryName значение GetShaderLibraryNameForChunk(LogicalName, MountInfo.ChunkId)
216 Записывает в ChunkInfo.ChunkId значение MountInfo.ChunkId
219 Объявляет — FString ChunkIdSuffix;
220 Объявляет — uint64 ChunkIdSuffixHash = 0;
221 Если (FShaderLibraryNameInfo::ParsePakChunkId(FPaths::GetBaseFilename(MountInfo.PakFilename), ChunkInfo.ChunkId, ChunkIdSuffix) && !ChunkIdSuffix.IsEmpty())
224   Вызывает ChunkInfo.ChunkLibraryName.Append(ChunkIdSuffix)
225   Записывает в ChunkIdSuffixHash значение CityHash64(reinterpret_cast<const char*>(*ChunkIdSuffix), ChunkIdSuffix.Len() * sizeof(TCHAR))
226   Обновляет ChunkInfo.ChunkId операцией += с (ChunkIdSuffixHash & kChunkIdSuffixBitmask) * kChunkIdSuffixOffsetRange
229   Записывает в ChunkInfo.Priority значение -1
232 Возвращает MoveTemp(ChunkInfo)
```

<a id="sym-1522055"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::OnPakFileMounted

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 235 · function

```
void UE::ShaderLibrary::Private::FNamedShaderLibrary::OnPakFileMounted(const FMountedPakFileInfo & MountInfo,const FString & Directory)
```

AST · строки 235–243

```
237 Объявляет — FShaderLibraryChunkInfo ChunkInfo = GetLibraryChunkInfo(MountInfo);
238 Если (!GetPresentChunks().Contains(ChunkInfo.ChunkId))
241   Вызывает OpenShaderCode(Directory, ChunkInfo.ChunkLibraryName, ChunkInfo.ChunkId, ChunkInfo.Priority)
```

<a id="sym-1522056"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::OnPakFileUnmounting

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 245 · function

```
void UE::ShaderLibrary::Private::FNamedShaderLibrary::OnPakFileUnmounting(const FMountedPakFileInfo & MountInfo,const FString & Directory)
```

AST · строки 245–252

```
247 Объявляет — FShaderLibraryChunkInfo ChunkInfo = GetLibraryChunkInfo(MountInfo);
248 Если (GetPresentChunks().Contains(ChunkInfo.ChunkId))
250   Вызывает CloseShaderCode(Directory, ChunkInfo.ChunkLibraryName, ChunkInfo.ChunkId)
```

<a id="sym-1522057"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::OpenShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 254 · prototype

```
bool UE::ShaderLibrary::Private::FNamedShaderLibrary::OpenShaderCode(const FString & ShaderCodeDir,FString const & Library,int32 ChunkId,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522211)

<a id="sym-1522058"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::CloseShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 255 · prototype

```
void UE::ShaderLibrary::Private::FNamedShaderLibrary::CloseShaderCode(const FString & ShaderCodeDir,FString const & Library,int32 ChunkId)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522213)

<a id="sym-1522059"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::ForEachShaderLibraryWithShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 256 · prototype

```
void UE::ShaderLibrary::Private::FNamedShaderLibrary::ForEachShaderLibraryWithShaderMap(const FShaderHash & Hash,TFunctionRef<void (FShaderLibraryInstance * InLibraryInstance,int32 InShaderMapIndex)> InPerShaderMapCallback)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522214)

<a id="sym-1522060"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::FindShaderLibraryForShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 257 · prototype

```
FShaderLibraryInstance * UE::ShaderLibrary::Private::FNamedShaderLibrary::FindShaderLibraryForShaderMap(const FShaderHash & Hash,int32 & OutShaderMapIndex,const FShaderLibraryInstance * SkipLibraryInstance=nullptr)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522215)

<a id="sym-1522061"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::FindShaderLibraryForShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 258 · prototype

```
FShaderLibraryInstance * UE::ShaderLibrary::Private::FNamedShaderLibrary::FindShaderLibraryForShader(const FShaderHash & Hash,int32 & OutShaderIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522216)

<a id="sym-1522062"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::GetShaderCount

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 259 · prototype

```
uint32 UE::ShaderLibrary::Private::FNamedShaderLibrary::GetShaderCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1522063"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::DumpLibraryContents

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 261 · prototype

```
void UE::ShaderLibrary::Private::FNamedShaderLibrary::DumpLibraryContents(const FString & Prefix)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522218)

<a id="sym-1522064"></a>

## ParseFNameCached

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 280 · function

```
FName ParseFNameCached(const FStringView & Src,TMap<uint32,FName> & NameCache)
```

AST · строки 280–291

```
282 Объявляет — uint32 SrcHash = CityHash32(reinterpret_cast<const char*>(Src.GetData()), Src.Len() * sizeof(TCHAR));
283 Если (FName* Name = NameCache.Find(SrcHash))
285   Возвращает *Name
287 Иначе
289   Возвращает NameCache.Emplace(SrcHash, FName(Src.Len(), Src.GetData()))
```

<a id="sym-1522065"></a>

## AppendFNameAsUTF8

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 293 · function

```
void AppendFNameAsUTF8(FAnsiStringBuilderBase & Out,const FName & InName)
```

AST · строки 293–301

```
295 Если (!InName.TryAppendAnsiString(Out))
297   Объявляет — TStringBuilder<128> WideName;
298   Вызывает InName.AppendString(WideName)
299   Операция — Out << TCHAR_TO_UTF8(WideName.ToString())
```

<a id="sym-1522066"></a>

## AppendSanitizedFNameAsUTF8

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 303 · function

```
void AppendSanitizedFNameAsUTF8(FAnsiStringBuilderBase & Out,const FName & InName,ANSICHAR Delim)
```

AST · строки 303–308

```
305 Объявляет — const int32 Offset = Out.Len();
306 Вызывает AppendFNameAsUTF8(Out, InName)
307 Вызывает Algo::Replace(MakeArrayView(Out).Slice(Offset, Out.Len() - Offset), Delim, ' ')
```

<a id="sym-1522067"></a>

## AppendSanitizedFName

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 310 · function

```
void AppendSanitizedFName(FStringBuilderBase & Out,const FName & InName,TCHAR Delim)
```

AST · строки 310–315

```
312 Объявляет — const int32 Offset = Out.Len();
313 Вызывает InName.AppendString(Out)
314 Вызывает Algo::Replace(MakeArrayView(Out).Slice(Offset, Out.Len() - Offset), Delim, TEXT(' '))
```

<a id="sym-1522068"></a>

## FCompactFullName::ToString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 317 · function

```
FString FCompactFullName::ToString() const
```

AST · строки 317–322

```
319 Объявляет — TStringBuilder<256> RetString;
320 Вызывает AppendString(RetString)
321 Возвращает FString(FStringView(RetString))
```

<a id="sym-1522069"></a>

## FCompactFullName::ToStringPathOnly

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 324 · function

```
FString FCompactFullName::ToStringPathOnly() const
```

AST · строки 324–343

```
326 Объявляет — const int32 ObjectClassAndPathCount = ObjectClassAndPath.Num();
327 Если (!ObjectClassAndPathCount)
329   Возвращает FString()
332 Объявляет — TStringBuilder<256> RetString;
334 Цикл — for (int32 NameIdx = 1; NameIdx < ObjectClassAndPathCount - 1; NameIdx++)
336   Операция — RetString << ObjectClassAndPath[NameIdx]
337   Если (NameIdx < ObjectClassAndPathCount - 2)
339     Операция — RetString << TEXT('/')
342 Возвращает FString(FStringView(RetString))
```

<a id="sym-1522070"></a>

## FCompactFullName::AppendString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 345 · function

```
void FCompactFullName::AppendString(FStringBuilderBase & Out) const
```

AST · строки 345–374

```
347 Объявляет — const int32 ObjectClassAndPathCount = ObjectClassAndPath.Num();
348 Если (!ObjectClassAndPathCount)
350   Операция — Out << TEXT("empty")
352 Иначе
354   Цикл — for (int32 NameIdx = 0; NameIdx < ObjectClassAndPathCount; NameIdx++)
356     Операция — Out << ObjectClassAndPath[NameIdx]
357     Если (NameIdx == 0)
359       Операция — Out << TEXT(' ')
361     Иначе
361       Если (NameIdx < ObjectClassAndPathCount - 1)
363         Если (NameIdx == ObjectClassAndPathCount - 2)
365           Операция — Out << TEXT('.')
367         Иначе
369           Операция — Out << TEXT('/')
```

<a id="sym-1522071"></a>

## FCompactFullName::AppendString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 376 · function

```
void FCompactFullName::AppendString(FAnsiStringBuilderBase & Out) const
```

AST · строки 376–405

```
378 Объявляет — const int32 ObjectClassAndPathCount = ObjectClassAndPath.Num();
379 Если (!ObjectClassAndPathCount)
381   Операция — Out << "empty"
383 Иначе
385   Цикл — for (int32 NameIdx = 0; NameIdx < ObjectClassAndPathCount; NameIdx++)
387     Вызывает AppendFNameAsUTF8(Out, ObjectClassAndPath[NameIdx])
388     Если (NameIdx == 0)
390       Операция — Out << ' '
392     Иначе
392       Если (NameIdx < ObjectClassAndPathCount - 1)
394         Если (NameIdx == ObjectClassAndPathCount - 2)
396           Операция — Out << '.'
398         Иначе
400           Операция — Out << '/'
```

<a id="sym-1522072"></a>

## FCompactFullName::ParseFromString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 407 · function

```
void FCompactFullName::ParseFromString(const FStringView & InSrc)
```

AST · строки 407–435

```
409 Объявляет — TArray<FStringView, TInlineAllocator<64>> Fields;
411 Вызывает UE::String::ParseTokensMultiple(InSrc.TrimStartAndEnd(), {TEXT(' '), TEXT('.'), /*TEXT('/'),*/ TEXT('\t')}, [&Fields](FStringView Field) { if (!Field.IsEmpty()) { Fields.Add(Field); } })
413 Если (Fields.Num() == 1 && Fields[0] == TEXTVIEW("empty"))
415   Вызывает ObjectClassAndPath.Empty()
418 Иначе
418   Если (Fields.Num() == 3 && Fields[1][0] != TEXT('/'))
420     Вызывает ObjectClassAndPath.Empty(3)
421     Вызывает ObjectClassAndPath.Emplace(Fields[0])
422     Объявляет — FString Fixup("/");
423     Обновляет Fixup операцией += с Fields[1]
424     Вызывает ObjectClassAndPath.Emplace(Fixup)
425     Вызывает ObjectClassAndPath.Emplace(Fields[2])
427   Иначе
429     Вызывает ObjectClassAndPath.Empty(Fields.Num())
430     Перебор — for (const FStringView& Item : Fields)
432       Вызывает ObjectClassAndPath.Emplace(Item)
```

<a id="sym-1522073"></a>

## FCompactFullName::ParseFromString::__anon36885c4d0102

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 412 · function

```
FCompactFullName::ParseFromString::__anon36885c4d0102(FStringView Field)
```

Лямбда AST · строки 412–412

```
412 Захват лямбды — [&Fields]
412 Если (!Field.IsEmpty())
412   Вызывает Fields.Add(Field)
```

<a id="sym-1522074"></a>

## FCompactFullName::SetCompactFullNameFromObject

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 438 · function

```
void FCompactFullName::SetCompactFullNameFromObject(UObject * InDepObject)
```

AST · строки 438–456

```
440 Вызывает ObjectClassAndPath.Empty()
442 Объявляет — UObject* DepObject = InDepObject;
443 Если (DepObject)
445   Вызывает ObjectClassAndPath.Add(DepObject->GetClass()->GetFName())
446   Цикл с условием — while (DepObject)
448     Вызывает ObjectClassAndPath.Insert(DepObject->GetFName(), 1)
449     Записывает в DepObject значение DepObject->GetOuter()
452 Иначе
454   Вызывает ObjectClassAndPath.Add(FName("null"))
```

<a id="sym-1522075"></a>

## FCompactFullName::GetPackageNameOnly

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 458 · function

```
FString FCompactFullName::GetPackageNameOnly() const
```

AST · строки 458–461

```
460 Возвращает ObjectClassAndPath.Num() >= 2 ? ObjectClassAndPath[1].ToString() : ToStringPathOnly()
```

<a id="sym-1522076"></a>

## GetTypeHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 464 · function

```
uint32 GetTypeHash(const FCompactFullName & A)
```

AST · строки 464–472

```
466 Объявляет — uint32 Hash = 0;
467 Перебор — for (const FName& Name : A.ObjectClassAndPath)
469   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Name))
471 Возвращает Hash
```

<a id="sym-1522077"></a>

## FixupUnsanitizedNames

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 474 · function

```
void FixupUnsanitizedNames(const FString & Src,TArray<FString> & OutFields)
```

AST · строки 474–495

```
476 Объявляет — FString NewSrc(Src);
478 Объявляет — int32 ParenOpen = -1;
479 Объявляет — int32 ParenClose = -1;
481 Если (NewSrc.FindChar(TCHAR('('), ParenOpen) && NewSrc.FindChar(TCHAR(')'), ParenClose) && ParenOpen < ParenClose && ParenOpen >= 0 && ParenClose >= 0)
483   Цикл — for (int32 Index = ParenOpen + 1; Index < ParenClose; Index++)
485     Если (NewSrc[Index] == TCHAR(','))
487       Записывает в NewSrc[Index] значение ' '
490   Вызывает OutFields.Empty()
491   Вызывает NewSrc.TrimStartAndEnd().ParseIntoArray(OutFields, TEXT(","), false)
493   Вызывает check(OutFields.Num() == 11 || OutFields.Num() == 12)
```

<a id="sym-1522078"></a>

## FStableShaderKeyAndValue::ComputeKeyHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 497 · function

```
void FStableShaderKeyAndValue::ComputeKeyHash()
```

AST · строки 497–513

```
499 Записывает в KeyHash значение GetTypeHash(ClassNameAndObjectPath)
501 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(ShaderType))
502 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(ShaderClass))
503 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(MaterialDomain))
504 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(FeatureLevel))
506 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(QualityLevel))
507 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(TargetFrequency))
508 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(TargetPlatform))
510 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(VFType))
511 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(PermutationId))
512 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(PipelineHash))
```

<a id="sym-1522079"></a>

## FStableShaderKeyAndValue::ParseFromString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 515 · function

```
void FStableShaderKeyAndValue::ParseFromString(const FStringView & Src)
```

AST · строки 515–560

```
517 Объявляет — TArray<FStringView, TInlineAllocator<12>> Fields;
518 Вызывает UE::String::ParseTokens(Src.TrimStartAndEnd(), TEXT(','), [&Fields](FStringView Field) { Fields.Add(Field); })
529 Вызывает check(Fields.Num() == 11 || Fields.Num() == 12)
531 Объявляет — int32 Index = 0;
532 Вызывает ClassNameAndObjectPath.ParseFromString(Fields[Index++])
534 Записывает в ShaderType значение FName(Fields[Index++])
535 Записывает в ShaderClass значение FName(Fields[Index++])
536 Записывает в MaterialDomain значение FName(Fields[Index++])
537 Записывает в FeatureLevel значение FName(Fields[Index++])
539 Записывает в QualityLevel значение FName(Fields[Index++])
540 Записывает в TargetFrequency значение FName(Fields[Index++])
541 Записывает в TargetPlatform значение FName(Fields[Index++])
543 Записывает в VFType значение FName(Fields[Index++])
544 Записывает в PermutationId значение FName(Fields[Index++])
546 Вызывает OutputHash.FromString(Fields[Index++])
548 Вызывает check(Index == 11)
550 Если (Fields.Num() == 12)
552   Вызывает PipelineHash.FromString(Fields[Index++])
554 Иначе
556   Записывает в PipelineHash значение FShaderHash()
559 Вызывает ComputeKeyHash()
```

<a id="sym-1522080"></a>

## FStableShaderKeyAndValue::ParseFromString::__anon36885c4d0202

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 518 · function

```
FStableShaderKeyAndValue::ParseFromString::__anon36885c4d0202(FStringView Field)
```

Лямбда AST · строки 518–518

```
518 Захват лямбды — [&Fields]
518 Вызывает Fields.Add(Field)
```

<a id="sym-1522081"></a>

## FStableShaderKeyAndValue::ParseFromStringCached

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 563 · function

```
void FStableShaderKeyAndValue::ParseFromStringCached(const FStringView & Src,TMap<uint32,FName> & NameCache)
```

AST · строки 563–610

```
565 Объявляет — TArray<FStringView, TInlineAllocator<12>> Fields;
566 Вызывает UE::String::ParseTokens(Src.TrimStartAndEnd(), TEXT(','), [&Fields](FStringView Field) { Fields.Add(Field); })
577 Вызывает check(Fields.Num() == 11 || Fields.Num() == 12)
579 Объявляет — int32 Index = 0;
580 Вызывает ClassNameAndObjectPath.ParseFromString(Fields[Index++])
584 Записывает в ShaderType значение ParseFNameCached(Fields[Index++], NameCache)
585 Записывает в ShaderClass значение ParseFNameCached(Fields[Index++], NameCache)
586 Записывает в MaterialDomain значение ParseFNameCached(Fields[Index++], NameCache)
587 Записывает в FeatureLevel значение ParseFNameCached(Fields[Index++], NameCache)
589 Записывает в QualityLevel значение ParseFNameCached(Fields[Index++], NameCache)
590 Записывает в TargetFrequency значение ParseFNameCached(Fields[Index++], NameCache)
591 Записывает в TargetPlatform значение ParseFNameCached(Fields[Index++], NameCache)
593 Записывает в VFType значение ParseFNameCached(Fields[Index++], NameCache)
594 Записывает в PermutationId значение ParseFNameCached(Fields[Index++], NameCache)
596 Вызывает OutputHash.FromString(Fields[Index++])
598 Вызывает check(Index == 11)
600 Если (Fields.Num() == 12)
602   Вызывает PipelineHash.FromString(Fields[Index++])
604 Иначе
606   Записывает в PipelineHash значение FShaderHash()
609 Вызывает ComputeKeyHash()
```

<a id="sym-1522082"></a>

## FStableShaderKeyAndValue::ParseFromStringCached::__anon36885c4d0302

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 566 · function

```
FStableShaderKeyAndValue::ParseFromStringCached::__anon36885c4d0302(FStringView Field)
```

Лямбда AST · строки 566–566

```
566 Захват лямбды — [&Fields]
566 Вызывает Fields.Add(Field)
```

<a id="sym-1522083"></a>

## FStableShaderKeyAndValue::ToString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 612 · function

```
FString FStableShaderKeyAndValue::ToString() const
```

AST · строки 612–617

```
614 Объявляет — FString Result;
615 Вызывает ToString(Result)
616 Возвращает Result
```

<a id="sym-1522084"></a>

## FStableShaderKeyAndValue::ToString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 619 · function

```
void FStableShaderKeyAndValue::ToString(FString & OutResult) const
```

AST · строки 619–646

```
621 Объявляет — TStringBuilder<384> Out;
622 Объявляет — const TCHAR Delim = TEXT(',');
624 Объявляет — const int32 ClassNameAndObjectPathOffset = Out.Len();
625 Вызывает ClassNameAndObjectPath.AppendString(Out)
626 Вызывает Algo::Replace(MakeArrayView(Out).Slice(ClassNameAndObjectPathOffset, Out.Len() - ClassNameAndObjectPathOffset), Delim, TEXT(' '))
627 Операция — Out << Delim
629 Вызывает AppendSanitizedFName(Out, ShaderType, Delim)
630 Операция — Out << Delim
631 Вызывает AppendSanitizedFName(Out, ShaderClass, Delim)
632 Операция — Out << Delim
634 Операция — Out << MaterialDomain << Delim
635 Операция — Out << FeatureLevel << Delim
636 Операция — Out << QualityLevel << Delim
637 Операция — Out << TargetFrequency << Delim
638 Операция — Out << TargetPlatform << Delim
639 Операция — Out << VFType << Delim
640 Операция — Out << PermutationId << Delim
642 Операция — Out << OutputHash << Delim
643 Операция — Out << PipelineHash
645 Записывает в OutResult значение FStringView(Out)
```

<a id="sym-1522085"></a>

## FStableShaderKeyAndValue::AppendString

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 648 · function

```
void FStableShaderKeyAndValue::AppendString(FAnsiStringBuilderBase & Out) const
```

AST · строки 648–680

```
650 Объявляет — const ANSICHAR Delim = ',';
652 Объявляет — const int32 ClassNameAndObjectPathOffset = Out.Len();
653 Вызывает ClassNameAndObjectPath.AppendString(Out)
654 Вызывает Algo::Replace(MakeArrayView(Out).Slice(ClassNameAndObjectPathOffset, Out.Len() - ClassNameAndObjectPathOffset), Delim, ' ')
655 Операция — Out << Delim
657 Вызывает AppendSanitizedFNameAsUTF8(Out, ShaderType, Delim)
658 Операция — Out << Delim
659 Вызывает AppendSanitizedFNameAsUTF8(Out, ShaderClass, Delim)
660 Операция — Out << Delim
662 Вызывает AppendFNameAsUTF8(Out, MaterialDomain)
663 Операция — Out << Delim
664 Вызывает AppendFNameAsUTF8(Out, FeatureLevel)
665 Операция — Out << Delim
666 Вызывает AppendFNameAsUTF8(Out, QualityLevel)
667 Операция — Out << Delim
668 Вызывает AppendFNameAsUTF8(Out, TargetFrequency)
669 Операция — Out << Delim
670 Вызывает AppendFNameAsUTF8(Out, TargetPlatform)
671 Операция — Out << Delim
672 Вызывает AppendFNameAsUTF8(Out, VFType)
673 Операция — Out << Delim
674 Вызывает AppendFNameAsUTF8(Out, PermutationId)
675 Операция — Out << Delim
677 Операция — Out << OutputHash
678 Операция — Out << Delim
679 Операция — Out << PipelineHash
```

<a id="sym-1522086"></a>

## FStableShaderKeyAndValue::HeaderLine

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 682 · function

```
FString FStableShaderKeyAndValue::HeaderLine()
```

AST · строки 682–718

```
684 Объявляет — FString Result;
686 Объявляет — const FString Delim(",");
688 Обновляет Result операцией += с TEXT("ClassNameAndObjectPath")
689 Обновляет Result операцией += с Delim
691 Обновляет Result операцией += с TEXT("ShaderType")
692 Обновляет Result операцией += с Delim
693 Обновляет Result операцией += с TEXT("ShaderClass")
694 Обновляет Result операцией += с Delim
695 Обновляет Result операцией += с TEXT("MaterialDomain")
696 Обновляет Result операцией += с Delim
697 Обновляет Result операцией += с TEXT("FeatureLevel")
698 Обновляет Result операцией += с Delim
700 Обновляет Result операцией += с TEXT("QualityLevel")
701 Обновляет Result операцией += с Delim
702 Обновляет Result операцией += с TEXT("TargetFrequency")
703 Обновляет Result операцией += с Delim
704 Обновляет Result операцией += с TEXT("TargetPlatform")
705 Обновляет Result операцией += с Delim
707 Обновляет Result операцией += с TEXT("VFType")
708 Обновляет Result операцией += с Delim
709 Обновляет Result операцией += с TEXT("Permutation")
710 Обновляет Result операцией += с Delim
712 Обновляет Result операцией += с TEXT("OutputHash")
713 Обновляет Result операцией += с Delim
715 Обновляет Result операцией += с TEXT("PipelineHash")
717 Возвращает Result
```

<a id="sym-1522087"></a>

## FStableShaderKeyAndValue::SetPipelineHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 720 · function

```
void FStableShaderKeyAndValue::SetPipelineHash(const FShaderPipeline * Pipeline)
```

AST · строки 720–733

```
722 Если (LIKELY(Pipeline))
725   Объявляет — FShaderCodeLibraryPipeline LibraryPipeline;
726   Вызывает LibraryPipeline.Initialize(Pipeline)
727   Вызывает LibraryPipeline.GetPipelineHash(PipelineHash)
729 Иначе
731   Записывает в PipelineHash значение FShaderHash()
```

<a id="sym-1522088"></a>

## WriteToCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 736 · function

```
void WriteToCompactBinary(FCbWriter & Writer,const FStableShaderKeyAndValue & Key,const TMap<FShaderHash,int32> & HashToIndex)
```

AST · строки 736–757

```
739 Вызывает Writer.BeginArray()
741 Объявляет — TStringBuilder<128> ClassNameAndObjectPathStr;
742 Вызывает Key.ClassNameAndObjectPath.AppendString(ClassNameAndObjectPathStr)
743 Операция — Writer << ClassNameAndObjectPathStr
745 Операция — Writer << Key.ShaderType
746 Операция — Writer << Key.ShaderClass
747 Операция — Writer << Key.MaterialDomain
748 Операция — Writer << Key.FeatureLevel
749 Операция — Writer << Key.QualityLevel
750 Операция — Writer << Key.TargetFrequency
751 Операция — Writer << Key.TargetPlatform
752 Операция — Writer << Key.VFType
753 Операция — Writer << Key.PermutationId
754 Операция — Writer << HashToIndex[Key.OutputHash]
755 Операция — Writer << HashToIndex[Key.PipelineHash]
756 Вызывает Writer.EndArray()
```

<a id="sym-1522089"></a>

## LoadFromCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 759 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FStableShaderKeyAndValue & Key,const TArray<FShaderHash> & IndexToHash)
```

AST · строки 759–808

```
762 Объявляет — int32 NumFields = Field.AsArrayView().Num();
763 Если (NumFields != 12)
765   Записывает в Key значение FStableShaderKeyAndValue()
766   Возвращает false
768 Объявляет — FCbFieldViewIterator It = Field.CreateViewIterator();
769 Объявляет — bool bOk = true;
772 Объявляет — TStringBuilder<128> ClassNameAndObjectPathStr;
773 Записывает в bOk значение LoadFromCompactBinary(*It++, ClassNameAndObjectPathStr) && bOk
774 Вызывает Key.ClassNameAndObjectPath.ParseFromString(ClassNameAndObjectPathStr.ToView())
777 Объявляет — auto LoadIndexedHashFromCompactBinary = [&IndexToHash](FCbFieldView HashField, FShaderHash& OutHash) { int32 Index; if (!LoadFromCompactBinary(HashField, Index)) { OutHash = FShaderHash(); return false; } if (!IndexToHash.IsValidIndex(Index)) { OutHash = FShaderHash(); return false; } OutHash = IndexToHash.GetData()[Index]; return true; };
794 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.ShaderType) && bOk
795 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.ShaderClass) && bOk
796 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.MaterialDomain) && bOk
797 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.FeatureLevel) && bOk
798 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.QualityLevel) && bOk
799 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.TargetFrequency) && bOk
800 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.TargetPlatform) && bOk
801 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.VFType) && bOk
802 Записывает в bOk значение LoadFromCompactBinary(*It++, Key.PermutationId) && bOk
803 Записывает в bOk значение LoadIndexedHashFromCompactBinary(*It++, Key.OutputHash) && bOk
804 Записывает в bOk значение LoadIndexedHashFromCompactBinary(*It++, Key.PipelineHash) && bOk
806 Вызывает Key.ComputeKeyHash()
807 Возвращает bOk
```

<a id="sym-1522090"></a>

## LoadFromCompactBinary::__anon36885c4d0402

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 778 · function

```
LoadFromCompactBinary::__anon36885c4d0402(FCbFieldView HashField, FShaderHash& OutHash)
```

Лямбда AST · строки 778–792

```
777 Захват лямбды — [&IndexToHash]
779 Объявляет — int32 Index;
780 Если (!LoadFromCompactBinary(HashField, Index))
782   Записывает в OutHash значение FShaderHash()
783   Возвращает false
785 Если (!IndexToHash.IsValidIndex(Index))
787   Записывает в OutHash значение FShaderHash()
788   Возвращает false
790 Записывает в OutHash значение IndexToHash.GetData()[Index]
791 Возвращает true
```

<a id="sym-1522091"></a>

## FShaderCodeLibraryPipeline::Initialize

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 812 · function

```
void FShaderCodeLibraryPipeline::Initialize(const FShaderPipeline * Pipeline)
```

AST · строки 812–822

```
814 Вызывает check(Pipeline != nullptr)
815 Цикл — for (uint32 Frequency = 0u; Frequency < SF_NumGraphicsFrequencies; ++Frequency)
817   Если (Pipeline->Shaders[Frequency].IsValid())
819     Записывает в Shaders[Frequency] значение Pipeline->Shaders[Frequency]->GetOutputHash()
```

<a id="sym-1522092"></a>

## FShaderCodeLibraryPipeline::GetPipelineHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 824 · function

```
void FShaderCodeLibraryPipeline::GetPipelineHash(FShaderHash & Output)
```

AST · строки 824–832

```
826 Объявляет — uint64 Combined = 0;
827 Цикл — for (int32 Frequency = 0; Frequency < SF_NumGraphicsFrequencies; Frequency++)
829   Обновляет Combined операцией += с Shaders[Frequency].Hash
831 Записывает в Output.Hash значение Combined
```

<a id="sym-1522093"></a>

## FShaderLibrariesCollection::IsLibraryInitializedForRuntime

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 873 · function

```
bool FShaderLibrariesCollection::IsLibraryInitializedForRuntime() const
```

AST · строки 873–882

```
875 Ветка препроцессора — #if WITH_EDITOR
876   Возвращает ShaderPlatform != SP_NumPlatforms
877   Ветка препроцессора — #else
879     Вызывает checkf(ShaderPlatform != SP_NumPlatforms, TEXT("Shader library has not been properly initialized for a cooked game"))
880     Возвращает true
```

<a id="sym-1522094"></a>

## FShaderLibrariesCollection::PrintResolvedShaderMapIoChunks

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 886 · function

```
FString FShaderLibrariesCollection::PrintResolvedShaderMapIoChunks(const FShaderHash & ShaderMapHash)
```

AST · строки 886–915

```
888 Объявляет — TSet<FIoChunkId> ShaderMapIoChunks;
890 Вызывает ForEachShaderLibraryWithShaderMap(ShaderMapHash, [&ShaderMapIoChunks](FShaderLibraryInstance* LibraryInstance, int32 ShaderMapIndex) { LibraryInstance->ResolvePackageShaderMap(ShaderMapIndex, [&ShaderMapIoChunks](const FIoChunkId& IoChunk) { ShaderMapIoChunks.Add(IoChunk); }); })
897 Объявляет — TStringBuilder<1024> IoChunksString;
898 Если (ShaderMapIoChunks.IsEmpty())
900   Вызывает IoChunksString.Append(TEXT("None"))
902 Иначе
904   Перебор — for (const FIoChunkId& IoChunk : ShaderMapIoChunks)
906     Если (IoChunksString.Len() > 0)
908       Вызывает IoChunksString.Append(TEXT(", "))
910     Вызывает IoChunksString.Append(LexToString(IoChunk))
914 Возвращает FString(IoChunksString)
```

<a id="sym-1522095"></a>

## FShaderLibrariesCollection::PrintResolvedShaderMapIoChunks::__anon36885c4d0502

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 890 · function

```
FShaderLibrariesCollection::PrintResolvedShaderMapIoChunks::__anon36885c4d0502(FShaderLibraryInstance* LibraryInstance, int32 ShaderMapIndex)
```

Лямбда AST · строки 890–894

```
890 Захват лямбды — [&ShaderMapIoChunks]
891 Вызывает LibraryInstance->ResolvePackageShaderMap(ShaderMapIndex, [&ShaderMapIoChunks](const FIoChunkId& IoChunk) { ShaderMapIoChunks.Add(IoChunk); })
```

<a id="sym-1522096"></a>

## FShaderLibrariesCollection::PrintResolvedShaderMapIoChunks::__anon36885c4d0502::__anon36885c4d0602

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 891 · function

```
FShaderLibrariesCollection::PrintResolvedShaderMapIoChunks::__anon36885c4d0502::__anon36885c4d0602(const FIoChunkId& IoChunk)
```

Лямбда AST · строки 891–893

```
891 Захват лямбды — [&ShaderMapIoChunks]
892 Вызывает ShaderMapIoChunks.Add(IoChunk)
```

<a id="sym-1522097"></a>

## FShaderLibrariesCollection::FShaderLibrariesCollection

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 920 · function

```
FShaderLibrariesCollection::FShaderLibrariesCollection(EShaderPlatform InShaderPlatform,bool bInNativeFormat)
```

AST · строки 920–952

```
921 Инициализирует — : ShaderPlatform(InShaderPlatform) #if UE_SHADERLIB_WITH_INTROSPECTION , DumpLibraryContentsCmd(nullptr) #endif , bSupportsPipelines(false) , bNativeFormat(bInNativeFormat)
928 Ветка препроцессора — #if WITH_EDITOR
929   Вызывает ShaderFormatsThatNeedStableKeys.Init(false, EShaderPlatform::SP_NumPlatforms)
930   Вызывает FMemory::Memzero(EditorShaderCodeArchive)
931   Вызывает FMemory::Memzero(EditorShaderStableInfo)
932   Вызывает FMemory::Memzero(EditorShaderCodeStats)
933   Вызывает FMemory::Memzero(EditorArchivePipelines)
934   Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(ChunksSaved); ++Idx)
936     Вызывает ChunksSaved[Idx].Empty()
940 Ветка препроцессора — #if UE_SHADERLIB_WITH_INTROSPECTION
941   Записывает в DumpLibraryContentsCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("r.ShaderLibrary.Dump"), TEXT("Dumps shader library map."), FConsoleCommandDelegate::CreateStatic(DumpLibraryContentsStatic), ECVF_Default )
949 Вызывает FCoreDelegates::ResolvePackageShaderMaps.BindRaw(this, &FShaderLibrariesCollection::ResolvePackageShaderMapsDelegate)
950 Вызывает FCoreDelegates::PreloadPackageShaderMaps.BindRaw(this, &FShaderLibrariesCollection::PreloadPackageShaderMapsDelegate)
951 Вызывает FCoreDelegates::ReleasePreloadedPackageShaderMaps.BindRaw(this, &FShaderLibrariesCollection::ReleasePreloadedPackageShaderMapsDelegate)
```

<a id="sym-1522098"></a>

## FShaderLibrariesCollection::~FShaderLibrariesCollection

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 954 · function

```
FShaderLibrariesCollection::~FShaderLibrariesCollection()
```

AST · строки 954–997

```
956 Вызывает FCoreDelegates::ResolvePackageShaderMaps.Unbind()
957 Вызывает FCoreDelegates::PreloadPackageShaderMaps.Unbind()
958 Вызывает FCoreDelegates::ReleasePreloadedPackageShaderMaps.Unbind()
960 Ветка препроцессора — #if WITH_EDITOR
961   Цикл — for (uint32 i = 0; i < EShaderPlatform::SP_NumPlatforms; i++)
963     Если (EditorShaderCodeArchive[i])
965       Операция — delete EditorShaderCodeArchive[i]
967     Если (EditorShaderStableInfo[i])
969       Операция — delete EditorShaderStableInfo[i]
972   Вызывает FMemory::Memzero(EditorShaderCodeArchive)
973   Вызывает FMemory::Memzero(EditorShaderStableInfo)
976 Ветка препроцессора — #if UE_SHADERLIB_WITH_INTROSPECTION
977   Если (DumpLibraryContentsCmd)
979     Вызывает IConsoleManager::Get().UnregisterConsoleObject(DumpLibraryContentsCmd)
983 Объявляет — TArray<FString> LibraryNames;
985 Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
986 Вызывает LibraryNames.Reserve(NamedLibrariesStack.Num())
987 Перебор — for (TTuple<FString, TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary>>& NamedLibraryPair : NamedLibrariesStack)
989   Вызывает LibraryNames.Add(NamedLibraryPair.Key)
993 Перебор — for (const FString& LibraryName : LibraryNames)
995   Вызывает CloseLibrary(LibraryName)
```

<a id="sym-1522099"></a>

## FShaderLibrariesCollection::GatherShaderMapResourceReferences

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 999 · function

```
void FShaderLibrariesCollection::GatherShaderMapResourceReferences(const FShaderMapResource_SharedCode * InResource,TArray<FString> & OutLibrariesWithRefToResource)
```

AST · строки 999–1019

```
1001 Объявляет — using namespace UE::ShaderLibrary::Private;
1003 Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
1005 Перебор — for (const TTuple<FString, TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary>>& NamedLibraryPair : NamedLibrariesStack)
1007   Объявляет — const FNamedShaderLibrary* Library = NamedLibraryPair.Value.Get();
1008   Перебор — for (const FShaderLibraryInstancePriorityPair& LibraryInstance : Library->Components)
1010     Цикл — for (int32 LibraryResourceIndex = 0; LibraryResourceIndex < LibraryInstance.Value->GetNumResources(); ++LibraryResourceIndex)
1012       Если (LibraryInstance.Value->GetResource(LibraryResourceIndex).GetReference() == InResource)
1014         Вызывает OutLibrariesWithRefToResource.Add(NamedLibraryPair.Value->LogicalName)
```

<a id="sym-1522100"></a>

## FShaderLibrariesCollection::OpenLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1021 · function

```
bool FShaderLibrariesCollection::OpenLibrary(FString const & Name,FString const & Directory,const bool bMonolithicOnly=false)
```

AST · строки 1021–1226

```
1023 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(OpenShaderLibrary)
1025 Объявляет — using namespace UE::ShaderLibrary::Private;
1027 Объявляет — bool bResult = false;
1029 Объявляет — TSet<int32> NewComponentIDs;
1030 Если (IsLibraryInitializedForRuntime())
1032   Вызывает LLM_SCOPE(ELLMTag::Shaders)
1033   Объявляет — bool bAddNewNamedLibrary = false;
1034   Объявляет — FNamedShaderLibrary* Library = nullptr;
1037   Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
1040   Объявляет — TUniquePtr<FNamedShaderLibrary>* LibraryPtr = NamedLibrariesStack.Find(Name);
1041   Если (LIKELY(LibraryPtr))
1043     Записывает в Library значение LibraryPtr->Get()
1045   Иначе
1047     Записывает в bAddNewNamedLibrary значение true
1048     Записывает в Library значение new FNamedShaderLibrary(Name, ShaderPlatform, Directory)
1051   Вызывает check(Library)
1058   Объявляет — bool bOpenedAsMonolithic = false;
1061   Если (Library->OpenShaderCode(Directory, Name, INDEX_NONE))
1063     Записывает в bResult значение true
1064     Записывает в bOpenedAsMonolithic значение true
1066   Иначе
1066     Если (!bMonolithicOnly)
1068       Объявляет — TSet<int32> PrevComponentSet = Library->GetPresentChunks();
1074       Объявляет — TSet<FMountedPakFileInfo> KnownPakFilesCopy;
1076       Объявляет — FScopeLock KnownPakFilesLocker(&FMountedPakFileInfo::KnownPakFilesAccessLock);
1077       Записывает в KnownPakFilesCopy значение FMountedPakFileInfo::KnownPakFiles
1079       Цикл — for (TSet<FMountedPakFileInfo>::TConstIterator Iter(KnownPakFilesCopy); Iter; ++Iter)
1081         Вызывает Library->OnPakFileMounted(*Iter, Directory)
1084       Записывает в NewComponentIDs значение Library->GetPresentChunks().Difference(PrevComponentSet)
1085       Записывает в bResult значение !NewComponentIDs.IsEmpty()
1087       Ветка препроцессора — #if UE_SHADERLIB_SUPPORT_CHUNK_DISCOVERY
1088         Если (!bResult)
1092           Если (!IsRunningWithPakFile() && ShouldLookForLooseCookedChunks())
1094             Вызывает UE_LOGF(LogShaderLibrary, Display, "Running without a pakfile/IoStore and did not find a monolithic library '%ls' - attempting disk search for its chunks", *Name)
1096             Объявляет — TArray<FString> UshaderbytecodeFiles;
1097             Объявляет — FString SearchMask = Directory / FString::Printf(TEXT("ShaderArchive-*%s*.ushaderbytecode"), *Name);
1098             Вызывает ShaderFindFiles(UshaderbytecodeFiles, *SearchMask, true, false)
1099             Ветка препроцессора — #if PLATFORM_APPLE
1101               Если (UshaderbytecodeFiles.Num() == 0)
1103                 Записывает в SearchMask значение Directory / FString::Printf(TEXT("%s*.metallib"), *Name)
1104                 Вызывает ShaderFindFiles(UshaderbytecodeFiles, *SearchMask, true, false)
1108             Если (UshaderbytecodeFiles.Num() > 0)
1110               Вызывает UE_LOGF(LogShaderLibrary, Display, "   ....  found %d files", UshaderbytecodeFiles.Num())
1111               Перебор — for (const FString& Filename : UshaderbytecodeFiles)
1113                 Объявляет — const TCHAR* ChunkSubstring = TEXT("_Chunk");
1114                 Объявляет — const int kChunkSubstringSize = 6;
1115                 Объявляет — int32 ChunkSuffix = Filename.Find(ChunkSubstring, ESearchCase::IgnoreCase, ESearchDir::FromEnd);
1116                 Если (ChunkSuffix != INDEX_NONE && ChunkSuffix + kChunkSubstringSize < Filename.Len())
1118                   Объявляет — const TCHAR* ChunkIDString = &Filename[ChunkSuffix + kChunkSubstringSize];
1119                   Объявляет — int32 ChunkID = FCString::Atoi(ChunkIDString);
1120                   Если (ChunkID >= 0)
1123                     Объявляет — FMountedPakFileInfo PakFileInfo(Directory, ChunkID);
1124                     Вызывает Library->OnPakFileMounted(PakFileInfo, Directory)
1129               Записывает в NewComponentIDs значение Library->GetPresentChunks().Difference(PrevComponentSet)
1130               Записывает в bResult значение !NewComponentIDs.IsEmpty()
1132             Иначе
1134               Вызывает UE_LOGF(LogShaderLibrary, Display, "   ....  not found")
1141   Если (bResult)
1143     Если (bAddNewNamedLibrary)
1146       Объявляет — FRWScopeLock WriteLock(NamedLibrariesMutex, SLT_Write);
1147       Объявляет — TUniquePtr<FNamedShaderLibrary>* LibraryPtr = NamedLibrariesStack.Find(Name);
1148       Если (LibraryPtr == nullptr)
1150         Если (bOpenedAsMonolithic)
1152           Вызывает UE_LOGF(LogShaderLibrary, Display, "Logical shader library '%ls' has been created as a monolithic library, components %d", *Name, Library->GetNumComponents())
1154         Иначе
1156           Вызывает UE_LOGF(LogShaderLibrary, Display, "Logical shader library '%ls' has been created, components %d", *Name, Library->GetNumComponents())
1158         Вызывает NamedLibrariesStack.Emplace(Name, Library)
1160       Иначе
1163         Операция — delete Library
1164         Записывает в Library значение nullptr
1167     Иначе
1169       Вызывает UE_LOGF(LogShaderLibrary, Display, "Discovered new %d components for logical shader library '%ls' (total number of components is now %d)", NewComponentIDs.Num(), *Name, Library->GetNumComponents())
1173     Если (Library != nullptr)
1175       Вызывает FShaderPipelineCache::ShaderLibraryStateChanged(FShaderPipelineCache::Opened, ShaderPlatform, Name, INDEX_NONE)
1176       Перебор — for (int32 ComponentID : NewComponentIDs)
1178         Вызывает FShaderPipelineCache::ShaderLibraryStateChanged(FShaderPipelineCache::OpenedComponent, ShaderPlatform, Name, ComponentID)
1182   Иначе
1184     Если (bAddNewNamedLibrary)
1186       Вызывает UE_LOGF(LogShaderLibrary, Verbose, "Tried to open shader library '%ls', but could not find it%ls", *Name, bMonolithicOnly ? TEXT(" (only tried to open it as a monolithic library).") : TEXT(" neither as a monolithic library nor as a chunked one."))
1189       Вызывает check(Library->GetNumComponents() == 0)
1190       Операция — delete Library
1191       Записывает в Library значение nullptr
1193     Иначе
1195       Вызывает UE_LOGF(LogShaderLibrary, Display, "Tried to open again shader library '%ls', but could not find new components for it (existing components: %d).", *Name, Library->GetNumComponents())
1200 Ветка препроцессора — #if WITH_EDITOR
1201   Если (!bIsEditorShaderCodeArchiveEmpty)
1203     Цикл — for (uint32 i = 0; i < EShaderPlatform::SP_NumPlatforms; i++)
1205       Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[i];
1206       Если (CodeArchive)
1208         Вызывает CodeArchive->OpenLibrary(Name)
1212   Если (!bIsEditorShaderStableInfoEmpty)
1214     Цикл — for (uint32 i = 0; i < EShaderPlatform::SP_NumPlatforms; i++)
1216       Объявляет — FEditorShaderStableInfo* StableArchive = EditorShaderStableInfo[i];
1217       Если (StableArchive)
1219         Вызывает StableArchive->OpenLibrary(Name)
1225 Возвращает bResult
```

<a id="sym-1522101"></a>

## FShaderLibrariesCollection::CloseLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1228 · function

```
void FShaderLibrariesCollection::CloseLibrary(FString const & Name)
```

AST · строки 1228–1263

```
1230 Если (IsLibraryInitializedForRuntime())
1232   Объявляет — TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary> RemovedLibrary = nullptr;
1235   Объявляет — FRWScopeLock WriteLock(NamedLibrariesMutex, SLT_Write);
1236   Вызывает NamedLibrariesStack.RemoveAndCopyValue(Name, RemovedLibrary)
1239   Если (RemovedLibrary)
1241     Вызывает UE_LOGF(LogShaderLibrary, Display, "Closing logical shader library '%ls' with %d components", *Name, RemovedLibrary->GetNumComponents())
1242     Записывает в RemovedLibrary значение nullptr
1247 Вызывает FShaderPipelineCache::ShaderLibraryStateChanged(FShaderPipelineCache::Closed, ShaderPlatform, Name, -1)
1249 Ветка препроцессора — #if WITH_EDITOR
1250   Цикл — for (uint32 i = 0; i < EShaderPlatform::SP_NumPlatforms; i++)
1252     Если (EditorShaderCodeArchive[i])
1254       Вызывает EditorShaderCodeArchive[i]->CloseLibrary(Name)
1256     Если (EditorShaderStableInfo[i])
1258       Вызывает EditorShaderStableInfo[i]->CloseLibrary(Name)
1260     Вызывает ChunksSaved[i].Empty()
```

<a id="sym-1522102"></a>

## FShaderLibrariesCollection::PakFileStateChangeInternal

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1265 · function

```
void FShaderLibrariesCollection::PakFileStateChangeInternal(FShaderPipelineCache::ELibraryState InStateChange,TFunctionRef<void (UE::ShaderLibrary::Private::FNamedShaderLibrary * InNamedShaderLibrary)> InStateChangeCallback)
```

AST · строки 1265–1306

```
1267 Если (IsLibraryInitializedForRuntime())
1269   Вызывает LLM_SCOPE(ELLMTag::Shaders)
1275   Объявляет — TArray<UE::ShaderLibrary::Private::FNamedShaderLibrary*> Libraries;
1277   Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
1278   Вызывает Libraries.Reserve(NamedLibrariesStack.Num())
1279   Перебор — for (TTuple<FString, TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary>>& NamedLibraryPair : NamedLibrariesStack)
1281     Вызывает Libraries.Add(NamedLibraryPair.Value.Get())
1285   Объявляет — TArray<TUniqueFunction<void()>> ShaderLibraryStateChanges;
1286   Перебор — for (UE::ShaderLibrary::Private::FNamedShaderLibrary* NamedShaderLibrary : Libraries)
1288     Объявляет — const TSet<int32> PrevComponentSet = NamedShaderLibrary->GetPresentChunks();
1289     Вызывает InStateChangeCallback(NamedShaderLibrary)
1290     Объявляет — const TSet<int32> NewComponentSet = NamedShaderLibrary->GetPresentChunks();
1291     Объявляет — const TSet<int32> ChangedComponentSet = NewComponentSet.Num() > PrevComponentSet.Num() ? NewComponentSet.Difference(PrevComponentSet) : PrevComponentSet.Difference(NewComponentSet);
1294     Перебор — for (int32 ComponentID : ChangedComponentSet)
1296       Вызывает ShaderLibraryStateChanges.Add([StateChange = InStateChange, ShaderPlatform = NamedShaderLibrary->ShaderPlatform, LogicalName = NamedShaderLibrary->LogicalName, ComponentID]() { FShaderPipelineCache::ShaderLibraryStateChanged(StateChange, ShaderPlatform, LogicalName, ComponentID); })
1301   Перебор — for (TUniqueFunction<void()>& OnShaderLibraryStateChange : ShaderLibraryStateChanges)
1303     Вызывает OnShaderLibraryStateChange()
```

<a id="sym-1522103"></a>

## FShaderLibrariesCollection::PakFileStateChangeInternal::__anon36885c4d0702

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1296 · function

```
FShaderLibrariesCollection::PakFileStateChangeInternal::__anon36885c4d0702()
```

Лямбда AST · строки 1296–1298

```
1296 Захват лямбды — [StateChange = InStateChange, ShaderPlatform = NamedShaderLibrary->ShaderPlatform, LogicalName = NamedShaderLibrary->LogicalName, ComponentID]
1297 Вызывает FShaderPipelineCache::ShaderLibraryStateChanged(StateChange, ShaderPlatform, LogicalName, ComponentID)
```

<a id="sym-1522104"></a>

## FShaderLibrariesCollection::OnPakFileMounted

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1308 · function

```
void FShaderLibrariesCollection::OnPakFileMounted(const UE::ShaderLibrary::Private::FMountedPakFileInfo & MountInfo)
```

AST · строки 1308–1313

```
1310 Вызывает PakFileStateChangeInternal(FShaderPipelineCache::OpenedComponent, [&MountInfo](UE::ShaderLibrary::Private::FNamedShaderLibrary* InNamedShaderLibrary) { InNamedShaderLibrary->OnPakFileMounted(MountInfo, InNamedShaderLibrary->BaseDirectory); })
```

<a id="sym-1522105"></a>

## FShaderLibrariesCollection::OnPakFileMounted::__anon36885c4d0802

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1310 · function

```
FShaderLibrariesCollection::OnPakFileMounted::__anon36885c4d0802(UE::ShaderLibrary::Private::FNamedShaderLibrary* InNamedShaderLibrary)
```

Лямбда AST · строки 1310–1312

```
1310 Захват лямбды — [&MountInfo]
1311 Вызывает InNamedShaderLibrary->OnPakFileMounted(MountInfo, InNamedShaderLibrary->BaseDirectory)
```

<a id="sym-1522106"></a>

## FShaderLibrariesCollection::OnPakFileUnmounting

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1315 · function

```
void FShaderLibrariesCollection::OnPakFileUnmounting(const UE::ShaderLibrary::Private::FMountedPakFileInfo & MountInfo)
```

AST · строки 1315–1320

```
1317 Вызывает PakFileStateChangeInternal(FShaderPipelineCache::Closed, [&MountInfo](UE::ShaderLibrary::Private::FNamedShaderLibrary* InNamedShaderLibrary) { InNamedShaderLibrary->OnPakFileUnmounting(MountInfo, InNamedShaderLibrary->BaseDirectory); })
```

<a id="sym-1522107"></a>

## FShaderLibrariesCollection::OnPakFileUnmounting::__anon36885c4d0902

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1317 · function

```
FShaderLibrariesCollection::OnPakFileUnmounting::__anon36885c4d0902(UE::ShaderLibrary::Private::FNamedShaderLibrary* InNamedShaderLibrary)
```

Лямбда AST · строки 1317–1319

```
1317 Захват лямбды — [&MountInfo]
1318 Вызывает InNamedShaderLibrary->OnPakFileUnmounting(MountInfo, InNamedShaderLibrary->BaseDirectory)
```

<a id="sym-1522108"></a>

## FShaderLibrariesCollection::GetShaderCount

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1322 · function

```
uint32 FShaderLibrariesCollection::GetShaderCount(void)
```

AST · строки 1322–1332

```
1324 Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
1326 Объявляет — int32 ShaderCount = 0;
1327 Перебор — for (TTuple<FString, TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary>>& NamedLibraryPair : NamedLibrariesStack)
1329   Обновляет ShaderCount операцией += с NamedLibraryPair.Value->GetShaderCount()
1331 Возвращает ShaderCount
```

<a id="sym-1522109"></a>

## FShaderLibrariesCollection::DumpLibraryContentsStatic

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1335 · function

```
void FShaderLibrariesCollection::DumpLibraryContentsStatic()
```

AST · строки 1335–1341

```
1337 Если (FShaderLibrariesCollection::Impl)
1339   Вызывает FShaderLibrariesCollection::Impl->DumpLibraryContents()
```

<a id="sym-1522110"></a>

## FShaderLibrariesCollection::DumpLibraryContents

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1343 · function

```
void FShaderLibrariesCollection::DumpLibraryContents()
```

AST · строки 1343–1361

```
1345 Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
1347 Вызывает UE_LOGF(LogShaderLibrary, Display, "==== Dumping shader library contents ====")
1348 Вызывает UE_LOGF(LogShaderLibrary, Display, "Shader platform (EShaderPlatform) is %d", static_cast<int32>(ShaderPlatform))
1349 Вызывает UE_LOGF(LogShaderLibrary, Display, "%d named libraries open with %d shaders total", NamedLibrariesStack.Num(), GetShaderCount())
1350 Объявляет — int32 LibraryIdx = 0;
1351 Перебор — for (TTuple<FString, TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary>>& NamedLibraryPair : NamedLibrariesStack)
1353   Вызывает UE_LOGF(LogShaderLibrary, Display, "%d: Name='%ls' Shaders %d Components %d", LibraryIdx, *NamedLibraryPair.Key, NamedLibraryPair.Value->GetShaderCount(), NamedLibraryPair.Value->GetNumComponents())
1356   Вызывает NamedLibraryPair.Value->DumpLibraryContents(TEXT("  "))
1358   Операция — ++LibraryIdx
1360 Вызывает UE_LOGF(LogShaderLibrary, Display, "==== End of shader library dump ====")
```

<a id="sym-1522111"></a>

## FShaderLibrariesCollection::GetRuntimeShaderPlatform

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1364 · function

```
EShaderPlatform FShaderLibrariesCollection::GetRuntimeShaderPlatform(void)
```

AST · строки 1364–1367

```
1366 Возвращает ShaderPlatform
```

<a id="sym-1522112"></a>

## FShaderLibrariesCollection::ForEachShaderLibraryWithShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1369 · function

```
void FShaderLibrariesCollection::ForEachShaderLibraryWithShaderMap(const FShaderHash & Hash,TFunctionRef<void (FShaderLibraryInstance * InLibraryInstance,int32 InShaderMapIndex)> InPerShaderMapCallback)
```

AST · строки 1369–1376

```
1371 Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
1372 Перебор — for (TTuple<FString, TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary>>& NamedLibraryPair : NamedLibrariesStack)
1374   Вызывает NamedLibraryPair.Value->ForEachShaderLibraryWithShaderMap(Hash, InPerShaderMapCallback)
```

<a id="sym-1522113"></a>

## FShaderLibrariesCollection::FindShaderLibraryForShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1378 · function

```
FShaderLibraryInstance * FShaderLibrariesCollection::FindShaderLibraryForShaderMap(const FShaderHash & Hash,int32 & OutShaderMapIndex,const FShaderLibraryInstance * SkipLibraryInstance=nullptr)
```

AST · строки 1378–1391

```
1380 Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
1382 Перебор — for (TTuple<FString, TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary>>& NamedLibraryPair : NamedLibrariesStack)
1384   Объявляет — FShaderLibraryInstance* Instance = NamedLibraryPair.Value->FindShaderLibraryForShaderMap(Hash, OutShaderMapIndex, SkipLibraryInstance);
1385   Если (Instance)
1387     Возвращает Instance
1390 Возвращает nullptr
```

<a id="sym-1522114"></a>

## FShaderLibrariesCollection::FindShaderLibraryForShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1393 · function

```
FShaderLibraryInstance * FShaderLibrariesCollection::FindShaderLibraryForShader(const FShaderHash & Hash,int32 & OutShaderIndex)
```

AST · строки 1393–1406

```
1395 Объявляет — FRWScopeLock ReadLock(NamedLibrariesMutex, SLT_ReadOnly);
1397 Перебор — for (TTuple<FString, TUniquePtr<UE::ShaderLibrary::Private::FNamedShaderLibrary>>& NamedLibraryPair : NamedLibrariesStack)
1399   Объявляет — FShaderLibraryInstance* Instance = NamedLibraryPair.Value->FindShaderLibraryForShader(Hash, OutShaderIndex);
1400   Если (Instance)
1402     Возвращает Instance
1405 Возвращает nullptr
```

<a id="sym-1522115"></a>

## FShaderLibrariesCollection::LoadResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1408 · function

```
TRefCountPtr<FShaderMapResource_SharedCode> FShaderLibrariesCollection::LoadResource(const FShaderHash & Hash,FArchive * Ar)
```

AST · строки 1408–1427

```
1410 Объявляет — int32 ShaderMapIndex = INDEX_NONE;
1411 Объявляет — FShaderLibraryInstance* LibraryInstance = FindShaderLibraryForShaderMap(Hash, ShaderMapIndex);
1412 Если (LibraryInstance)
1414   Вызывает SCOPED_LOADTIMER(LoadShaderResource_Internal)
1416   Объявляет — TRefCountPtr<FShaderMapResource_SharedCode> Resource = LibraryInstance->GetResource(ShaderMapIndex);
1417   Если (!Resource)
1419     Вызывает SCOPED_LOADTIMER(LoadShaderResource_AddResource)
1420     Записывает в Resource значение LibraryInstance->AddResource(ShaderMapIndex, Ar)
1423   Возвращает Resource
1426 Возвращает TRefCountPtr<FShaderMapResource_SharedCode>()
```

<a id="sym-1522116"></a>

## FShaderLibrariesCollection::CreateShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1429 · function

```
TRefCountPtr<FRHIShader> FShaderLibrariesCollection::CreateShader(EShaderFrequency Frequency,const FShaderHash & Hash)
```

AST · строки 1429–1440

```
1431 Объявляет — int32 ShaderIndex = INDEX_NONE;
1432 Объявляет — FShaderLibraryInstance* LibraryInstance = FindShaderLibraryForShader(Hash, ShaderIndex);
1433 Если (LibraryInstance)
1435   Объявляет — TRefCountPtr<FRHIShader> Shader = LibraryInstance->GetOrCreateShader(ShaderIndex);
1436   Вызывает check(Shader->GetFrequency() == Frequency)
1437   Возвращает Shader
1439 Возвращает TRefCountPtr<FRHIShader>()
```

<a id="sym-1522117"></a>

## FShaderLibrariesCollection::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1442 · function

```
bool FShaderLibrariesCollection::PreloadShader(const FShaderHash & Hash,FArchive * Ar)
```

AST · строки 1442–1452

```
1444 Объявляет — int32 ShaderIndex = INDEX_NONE;
1445 Объявляет — FShaderLibraryInstance* LibraryInstance = FindShaderLibraryForShader(Hash, ShaderIndex);
1446 Если (LibraryInstance)
1448   Вызывает LibraryInstance->PreloadShader(ShaderIndex, Ar)
1449   Возвращает true
1451 Возвращает false
```

<a id="sym-1522118"></a>

## FShaderLibrariesCollection::ReleasePreloadedShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1454 · function

```
bool FShaderLibrariesCollection::ReleasePreloadedShader(const FShaderHash & Hash)
```

AST · строки 1454–1464

```
1456 Объявляет — int32 ShaderIndex = INDEX_NONE;
1457 Объявляет — FShaderLibraryInstance* LibraryInstance = FindShaderLibraryForShader(Hash, ShaderIndex);
1458 Если (LibraryInstance)
1460   Вызывает LibraryInstance->ReleasePreloadedShader(ShaderIndex)
1461   Возвращает true
1463 Возвращает false
```

<a id="sym-1522119"></a>

## FShaderLibrariesCollection::ContainsShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1466 · function

```
bool FShaderLibrariesCollection::ContainsShaderCode(const FShaderHash & Hash)
```

AST · строки 1466–1471

```
1468 Объявляет — int32 ShaderIndex = INDEX_NONE;
1469 Объявляет — FShaderLibraryInstance* LibraryInstance = FindShaderLibraryForShader(Hash, ShaderIndex);
1470 Возвращает LibraryInstance != nullptr
```

<a id="sym-1522120"></a>

## FShaderLibrariesCollection::ContainsShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1473 · function

```
bool FShaderLibrariesCollection::ContainsShaderCode(const FShaderHash & Hash,const FString & LogicalLibraryName)
```

AST · строки 1473–1478

```
1475 Объявляет — int32 ShaderIndex = INDEX_NONE;
1476 Объявляет — FShaderLibraryInstance* LibraryInstance = FindShaderLibraryForShader(Hash, ShaderIndex);
1477 Возвращает LibraryInstance != nullptr && LibraryInstance->Library->GetName() == LogicalLibraryName
```

<a id="sym-1522121"></a>

## FShaderLibrariesCollection::GetFormatAndPlatformName

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1482 · function

```
FString FShaderLibrariesCollection::GetFormatAndPlatformName(const FName & Format)
```

AST · строки 1482–1488

```
1484 Объявляет — EShaderPlatform Platform = ShaderFormatToLegacyShaderPlatform(Format);
1485 Объявляет — FName PossiblyAdjustedFormat = LegacyShaderPlatformToShaderFormat(Platform);
1487 Возвращает PossiblyAdjustedFormat.ToString() + TEXT("-") + FDataDrivenShaderPlatformInfo::GetName(Platform).ToString()
```

<a id="sym-1522122"></a>

## FShaderLibrariesCollection::CleanDirectories

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1490 · function

```
void FShaderLibrariesCollection::CleanDirectories(TArray<FName> const & ShaderFormats)
```

AST · строки 1490–1500

```
1492 Объявляет — const FString IntermediatePathBase = GetShaderCodeIntermediatePath();
1493 Перебор — for (FName const& Format : ShaderFormats)
1495   Объявляет — FString ShaderIntermediateLocation = IntermediatePathBase / Format.ToString();
1496   Объявляет — FString ShaderPlatformIntermediateLocation = IntermediatePathBase / GetFormatAndPlatformName(Format);
1497   Вызывает IFileManager::Get().DeleteDirectory(*ShaderIntermediateLocation, false, true)
1498   Вызывает IFileManager::Get().DeleteDirectory(*ShaderPlatformIntermediateLocation, false, true)
```

<a id="sym-1522123"></a>

## FShaderLibrariesCollection::CookShaderFormats

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1502 · function

```
void FShaderLibrariesCollection::CookShaderFormats(TArray<FShaderLibraryCooker::FShaderFormatDescriptor> const & ShaderFormats)
```

AST · строки 1502–1536

```
1504 Перебор — for (const FShaderLibraryCooker::FShaderFormatDescriptor& Descriptor : ShaderFormats)
1506   Объявляет — FName const& Format = Descriptor.ShaderFormat;
1508   Объявляет — EShaderPlatform Platform = ShaderFormatToLegacyShaderPlatform(Format);
1509   Объявляет — FString FormatAndPlatformName = GetFormatAndPlatformName(Format);
1510   Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[Platform];
1511   Если (!CodeArchive)
1513     Записывает в bIsEditorShaderCodeArchiveEmpty значение false
1514     Записывает в CodeArchive значение new FEditorShaderCodeArchive(FName(FormatAndPlatformName))
1515     Записывает в EditorShaderCodeArchive[Platform] значение CodeArchive
1516     Записывает в EditorArchivePipelines[Platform] значение !bNativeFormat
1518   Вызывает check(CodeArchive)
1520 Перебор — for (const FShaderLibraryCooker::FShaderFormatDescriptor& Descriptor : ShaderFormats)
1522   Объявляет — FName const& Format = Descriptor.ShaderFormat;
1523   Объявляет — bool bUseStableKeys = Descriptor.bNeedsStableKeys;
1525   Объявляет — EShaderPlatform Platform = ShaderFormatToLegacyShaderPlatform(Format);
1526   Объявляет — FName PossiblyAdjustedFormat = LegacyShaderPlatformToShaderFormat(Platform);
1527   Объявляет — FEditorShaderStableInfo* StableArchive = EditorShaderStableInfo[Platform];
1528   Если (!StableArchive && bUseStableKeys)
1530     Записывает в bIsEditorShaderStableInfoEmpty значение false
1531     Записывает в StableArchive значение new FEditorShaderStableInfo(PossiblyAdjustedFormat)
1532     Записывает в EditorShaderStableInfo[Platform] значение StableArchive
1533     Записывает в ShaderFormatsThatNeedStableKeys[(int)Platform] значение true
```

<a id="sym-1522124"></a>

## FShaderLibrariesCollection::NeedsShaderStableKeys

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1538 · function

```
bool FShaderLibrariesCollection::NeedsShaderStableKeys(EShaderPlatform Platform)
```

AST · строки 1538–1545

```
1540 Если (Platform == EShaderPlatform::SP_NumPlatforms)
1542   Возвращает ShaderFormatsThatNeedStableKeys.Find(true) != INDEX_NONE
1544 Возвращает (ShaderFormatsThatNeedStableKeys[(int)Platform]) != 0
```

<a id="sym-1522125"></a>

## FShaderLibrariesCollection::AddShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1547 · function

```
void FShaderLibrariesCollection::AddShaderCode(EShaderPlatform Platform,const FShaderMapResourceCode * Code,const FShaderMapAssetPaths & AssociatedAssets)
```

AST · строки 1547–1559

```
1549 Объявляет — FScopeLock ScopeLock(&ShaderCodeCS);
1550 Вызывает checkf(Platform < UE_ARRAY_COUNT(EditorShaderCodeStats), TEXT("FShaderCodeLibrary::AddShaderCode can only be called with a valid shader platform (expected no more than %d, passed: %d)"), static_cast<int32>(UE_ARRAY_COUNT(EditorShaderCodeStats)), static_cast<int32>(Platform))
1552 Операция — static_assert(UE_ARRAY_COUNT(EditorShaderCodeStats) == UE_ARRAY_COUNT(EditorShaderCodeArchive), "Size of EditorShaderCodeStats must match size of EditorShaderCodeArchive");
1554 Объявляет — FShaderCodeStats& CodeStats = EditorShaderCodeStats[Platform];
1555 Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[Platform];
1556 Вызывает checkf(CodeArchive, TEXT("EditorShaderCodeArchive for (EShaderPlatform)%d is null!"), (int32)Platform)
1558 Вызывает CodeArchive->AddShaderCode(Code, AssociatedAssets, ShaderCodeArchive::ECookShaderLibrarySource::CurrentCook, &CodeStats)
```

<a id="sym-1522126"></a>

## FShaderLibrariesCollection::CopyToCompactBinaryAndClear

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1561 · function

```
void FShaderLibrariesCollection::CopyToCompactBinaryAndClear(FCbWriter & Writer,bool & bOutHasData,bool & bOutRanOutOfRoom,int64 MaxShaderSize)
```

AST с фрагментами · строки 1561–1642

```
1563 Записывает в bOutRanOutOfRoom значение false
1565 Объявляет — TArray<EShaderPlatform, TInlineAllocator<10>> PlatformsToCopy;
1566 Объявляет — FScopeLock ScopeLock(&ShaderCodeCS);
1567 Цикл — for (EShaderPlatform Platform = (EShaderPlatform)0; Platform < (EShaderPlatform)UE_ARRAY_COUNT(EditorShaderCodeStats); Platform = (EShaderPlatform)((int)Platform + 1))
1570   Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[Platform];
1571   Объявляет — FEditorShaderStableInfo* StableInfo = EditorShaderStableInfo[Platform];
1572   Если ((CodeArchive && CodeArchive->HasDataToCopy()) || (StableInfo && StableInfo->HasDataToCopy()))
1574     Вызывает PlatformsToCopy.Add(Platform)
1578 Если (PlatformsToCopy.IsEmpty())
1580   Записывает в bOutHasData значение false
1581   Завершает вызов без значения
1583 Записывает в bOutHasData значение true
1584 Объявляет — int64 RemainingSize = MaxShaderSize;
1585 Вызывает Writer.BeginArray()
1586 Перебор — for (EShaderPlatform Platform : PlatformsToCopy)
1588   Если (bOutRanOutOfRoom)
1590     Выходит из ближайшего цикла или switch — break;
1592   Вызывает Writer.BeginObject()
1594   Операция — Writer << "Platform" << (uint32)Platform
1595   Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[Platform];
1596   Объявляет — FEditorShaderStableInfo* StableInfo = EditorShaderStableInfo[Platform];
1598   Если ((CodeArchive && CodeArchive->HasDataToCopy()))
1600     Объявляет — FSerializedShaderArchive TransferArchive;
1601     Объявляет — TArray<uint8> TransferCode;
1602     Объявляет — int64 MaxShaderSizeThisCall = RemainingSize;
1603     Объявляет — int64 MaxShaderCount = -1;
1604     Объявляет — bool bRanOutOfRoom;
1605     Вызывает CodeArchive->CopyToArchiveAndClear(TransferArchive, TransferCode, bRanOutOfRoom, MaxShaderSizeThisCall, MaxShaderCount, ShaderCodeArchive::ECookShaderLibrarySource::CurrentCook)
1607     Обновляет bOutRanOutOfRoom операцией |= с bRanOutOfRoom
1608     Если (bRanOutOfRoom && TransferCode.IsEmpty() && RemainingSize == MaxShaderSize)
1610       Вызывает UE_LOG(LogShaderLibrary, Error, TEXT("MaxShaderSize %" INT64_FMT " is too small to read even a single shader. We will ignore it and allow uncapped size, which will possibly cause an overflow in the caller."), MaxShaderSize)
1613       Записывает в MaxShaderSizeThisCall значение -1
1614       Записывает в MaxShaderCount значение 1
1615       Вызывает TransferArchive.Empty()
1616       Вызывает CodeArchive->CopyToArchiveAndClear(TransferArchive, TransferCode, bRanOutOfRoom, MaxShaderSizeThisCall, MaxShaderCount, ShaderCodeArchive::ECookShaderLibrarySource::CurrentCook)
1619     Если (!TransferArchive.IsEmpty())
1621       Обновляет RemainingSize операцией -= с TransferCode.Num()
1622       Вызывает Writer.SetName("EditorShaderCodeArchive")
1623       Вызывает CodeArchive->CopyToCompactBinary(Writer, TransferArchive, TransferCode)
1627   Если (!bOutRanOutOfRoom && StableInfo && StableInfo->HasDataToCopy())
1629     Вызывает Writer.SetName("EditorShaderStableInfo")
1630     Вызывает StableInfo->CopyToCompactBinary(Writer)
1639   Вызывает Writer.EndObject()
1641 Вызывает Writer.EndArray()
```

<a id="sym-1522127"></a>

## FShaderLibrariesCollection::AppendFromCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1644 · function

```
bool FShaderLibrariesCollection::AppendFromCompactBinary(FCbFieldView Field)
```

AST · строки 1644–1689

```
1646 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1647 Объявляет — bool bOk = true;
1648 Перебор — for (FCbFieldView PlatformField : Field)
1650   Объявляет — uint32 PlatformInt;
1651   Если (!LoadFromCompactBinary(PlatformField["Platform"], PlatformInt) || PlatformInt >= UE_ARRAY_COUNT(EditorShaderCodeStats))
1654     Записывает в bOk значение false
1655     Переходит к следующей итерации — continue;
1657   Объявляет — EShaderPlatform Platform = (EShaderPlatform)PlatformInt;
1659   Объявляет — FCbFieldView CodeArchiveField = PlatformField["EditorShaderCodeArchive"];
1660   Если (CodeArchiveField.HasValue())
1662     Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[Platform];
1663     Если (CodeArchive)
1665       Объявляет — FShaderCodeStats& CodeStats = EditorShaderCodeStats[Platform];
1666       Записывает в bOk значение CodeArchive->AppendFromCompactBinary(CodeArchiveField, ShaderCodeArchive::ECookShaderLibrarySource::CurrentCook, &CodeStats) && bOk
1669     Иначе
1671       Вызывает UE_LOGF(LogShaderLibrary, Error, "ShaderMapLibrary transfer received from a remote machine includes data for Platform %d, but the ShaderMapLibrary has not been initialized for that platform in the local process. " "The information will be ignored.", (int32)Platform)
1674       Записывает в bOk значение false
1678   Объявляет — FCbFieldView StableArchiveField = PlatformField["EditorShaderStableInfo"];
1679   Если (StableArchiveField.HasValue())
1681     Объявляет — FEditorShaderStableInfo* StableArchive = EditorShaderStableInfo[Platform];
1682     Если (StableArchive)
1684       Записывает в bOk значение StableArchive->AppendFromCompactBinary(StableArchiveField) && bOk
1688 Возвращает bOk
```

<a id="sym-1522128"></a>

## FShaderLibrariesCollection::AddShaderStableKeyValue

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1691 · function

```
void FShaderLibrariesCollection::AddShaderStableKeyValue(EShaderPlatform InShaderPlatform,FStableShaderKeyAndValue & StableKeyValue)
```

AST · строки 1691–1703

```
1693 Объявляет — FEditorShaderStableInfo* StableArchive = EditorShaderStableInfo[InShaderPlatform];
1694 Если (!StableArchive)
1696   Завершает вызов без значения
1699 Объявляет — FScopeLock ScopeLock(&ShaderCodeCS);
1701 Вызывает StableKeyValue.ComputeKeyHash()
1702 Вызывает StableArchive->AddShader(StableKeyValue, FEditorShaderStableInfo::EMergeRule::OverwriteUnmodifiedWarnModified)
```

<a id="sym-1522129"></a>

## FShaderLibrariesCollection::FinishPopulateShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1705 · function

```
void FShaderLibrariesCollection::FinishPopulateShaderCode(const FString & ShaderCodeDir,const FString & MetaOutputDir,const TArray<FName> & ShaderFormats,bool bInitializeReferenceTracking)
```

AST · строки 1705–1731

```
1708 Перебор — for (FName ShaderFormatName : ShaderFormats)
1710   Объявляет — EShaderPlatform SPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormatName);
1712   Объявляет — FShaderCodeStats& CodeStats = EditorShaderCodeStats[SPlatform];
1714   Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[SPlatform];
1715   Если (CodeArchive)
1717     Вызывает CodeArchive->FinishPopulate(ShaderCodeDir, ShaderCodeArchive::ECookShaderLibrarySource::PreviousIncremental, &CodeStats)
1719     Если (bInitializeReferenceTracking)
1721       Вызывает CodeArchive->InitializeReferenceTracking()
1725   Объявляет — FEditorShaderStableInfo* StableArchive = EditorShaderStableInfo[SPlatform];
1726   Если (StableArchive)
1728     Вызывает StableArchive->FinishPopulate(MetaOutputDir)
```

<a id="sym-1522130"></a>

## FShaderLibrariesCollection::UpdateOplogPackages

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1733 · function

```
void FShaderLibrariesCollection::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context,const TArray<FName> & ShaderFormats)
```

AST · строки 1733–1745

```
1735 Перебор — for (FName ShaderFormatName : ShaderFormats)
1737   Объявляет — EShaderPlatform SPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormatName);
1739   Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[SPlatform];
1740   Если (CodeArchive)
1742     Вызывает CodeArchive->UpdateOplogPackages(Context)
```

<a id="sym-1522131"></a>

## FShaderLibrariesCollection::PruneShaderLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1747 · function

```
void FShaderLibrariesCollection::PruneShaderLibrary(const TArray<FName> & ShaderFormats)
```

AST · строки 1747–1759

```
1749 Перебор — for (FName ShaderFormatName : ShaderFormats)
1751   Объявляет — EShaderPlatform SPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormatName);
1753   Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[SPlatform];
1754   Если (CodeArchive)
1756     Вызывает CodeArchive->Prune()
```

<a id="sym-1522132"></a>

## FShaderLibrariesCollection::SaveShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1761 · function

```
bool FShaderLibrariesCollection::SaveShaderCode(const FString & ShaderCodeDir,const FString & MetaOutputDir,const TArray<FName> & ShaderFormats,TArray<FString> & OutSCLCSVPath,ESaveToDiskSortOrder SortOrder)
```

AST · строки 1761–1826

```
1764 Объявляет — using namespace UE::ShaderLibrary::Private;
1765 Объявляет — bool bAllOk = ShaderFormats.Num() > 0;
1767 Объявляет — FScopeLock ScopeLock(&ShaderCodeCS);
1769 Перебор — for (const FName ShaderFormatName : ShaderFormats)
1771   Объявляет — EShaderPlatform SPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormatName);
1773   Объявляет — FEditorShaderCodeArchive* CodeArchive = EditorShaderCodeArchive[SPlatform];
1774   Если (CodeArchive)
1779     Если (ChunksSaved[SPlatform].Num() == 0)
1781       Объявляет — TUniquePtr<FEditorShaderCodeArchive> ReferencedAssetsArchive(CodeArchive->CreateArchiveFromAssetsReferencedByStaging());
1782       Если (!ReferencedAssetsArchive->IsEmpty())
1786         Объявляет — bool bOk = ReferencedAssetsArchive->SaveToDisk(ShaderCodeDir, MetaOutputDir, ESaveToDiskTarget::Staging, SortOrder);
1789         Объявляет — bool bShouldWriteInNativeFormat = bOk && bNativeFormat && ReferencedAssetsArchive->SupportsShaderArchives();
1790         Если (bShouldWriteInNativeFormat)
1792           Записывает в bOk значение ReferencedAssetsArchive->PackageNativeShaderLibrary(ShaderCodeDir) && bOk
1795         Если (bOk)
1797           Вызывает ReferencedAssetsArchive->DumpStatsAndDebugInfo()
1799         Записывает в bAllOk значение bAllOk && bOk
1803     Объявляет — TUniquePtr<FEditorShaderCodeArchive> UnreferencedAssetsArchive(CodeArchive->CreateArchiveFromAssetsOnlyReferencedByOplog());
1804     Если (!UnreferencedAssetsArchive->IsEmpty())
1806       Записывает в bAllOk значение UnreferencedAssetsArchive->SaveToDisk(ShaderCodeDir, MetaOutputDir, ESaveToDiskTarget::CookCache, ESaveToDiskSortOrder::ShaderHash) && bAllOk
1810   Объявляет — FEditorShaderStableInfo* StableArchive = EditorShaderStableInfo[SPlatform];
1811   Если (StableArchive)
1814     Объявляет — FString SCLCSVPath;
1815     Записывает в bAllOk значение StableArchive->SaveToDisk(MetaOutputDir, SCLCSVPath) && bAllOk
1818     Если (!SCLCSVPath.IsEmpty())
1820       Вызывает OutSCLCSVPath.Add(SCLCSVPath)
1825 Возвращает bAllOk
```

<a id="sym-1522133"></a>

## FShaderLibrariesCollection::SaveShaderCodeChunk

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1828 · function

```
bool FShaderLibrariesCollection::SaveShaderCodeChunk(int32 ChunkId,const TSet<FName> & InPackagesInChunk,const TArray<FName> & ShaderFormats,const FString & SandboxDestinationPath,const FString & SandboxMetadataPath,ShaderCodeArchive::ESaveToDiskSortOrder SortOrder,TArray<FString> & OutChunkFilenames)
```

AST · строки 1828–1886

```
1832 Объявляет — using namespace UE::ShaderLibrary::Private;
1834 Объявляет — bool bOk = ShaderFormats.Num() > 0;
1836 Объявляет — FScopeLock ScopeLock(&ShaderCodeCS);
1838 Перебор — for (const FName ShaderFormatName : ShaderFormats)
1840   Объявляет — EShaderPlatform SPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormatName);
1843   Если (ChunksSaved[SPlatform].Contains(ChunkId))
1845     Переходит к следующей итерации — continue;
1848   Объявляет — FEditorShaderCodeArchive* OrginalCodeArchive = EditorShaderCodeArchive[SPlatform];
1849   Если (!OrginalCodeArchive)
1851     Записывает в bOk значение false
1852     Выходит из ближайшего цикла или switch — break;
1855   Объявляет — TUniquePtr<FEditorShaderCodeArchive> PerChunkArchive = OrginalCodeArchive->CreateChunk(ChunkId, InPackagesInChunk);
1856   Если (!PerChunkArchive)
1858     Записывает в bOk значение false
1859     Выходит из ближайшего цикла или switch — break;
1863   Если (!PerChunkArchive->IsEmpty())
1868     Записывает в bOk значение PerChunkArchive->SaveToDisk(SandboxDestinationPath, SandboxMetadataPath, ESaveToDiskTarget::Staging, SortOrder, &OutChunkFilenames) && bOk
1871     Объявляет — bool bShouldWriteInNativeFormat = bOk && bNativeFormat && PerChunkArchive->SupportsShaderArchives();
1872     Если (bShouldWriteInNativeFormat)
1874       Записывает в bOk значение PerChunkArchive->PackageNativeShaderLibrary(SandboxDestinationPath, &OutChunkFilenames) && bOk
1877     Если (bOk)
1879       Вызывает PerChunkArchive->DumpStatsAndDebugInfo()
1880       Вызывает ChunksSaved[SPlatform].Add(ChunkId)
1885 Возвращает bOk
```

<a id="sym-1522134"></a>

## FShaderLibrariesCollection::DeleteShaderCodeChunks

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1888 · function

```
void FShaderLibrariesCollection::DeleteShaderCodeChunks(const FString & SandboxDestinationPath,const FString & SandboxMetadataPath)
```

AST · строки 1888–1926

```
1890 Объявляет — TArray<FString> ExistingFiles;
1891 Вызывает IFileManager::Get().FindFiles(ExistingFiles, *SandboxDestinationPath)
1892 Перебор — for (FString& FileName : ExistingFiles)
1894   Записывает в FileName значение FPaths::Combine(SandboxDestinationPath, FileName)
1896 Если (SandboxMetadataPath.Len() > 0)
1898   Объявляет — FString MetadataShaderPath = SandboxMetadataPath / TEXT("../ShaderLibrarySource");
1899   Объявляет — TArray<FString> ExistingFilesMetadata;
1900   Вызывает IFileManager::Get().FindFiles(ExistingFilesMetadata, *MetadataShaderPath)
1901   Перебор — for (FString& FileName : ExistingFilesMetadata)
1903     Записывает в FileName значение FPaths::Combine(MetadataShaderPath, FileName)
1905   Вызывает ExistingFiles.Append(ExistingFilesMetadata)
1907 Если (ExistingFiles.IsEmpty())
1909   Завершает вызов без значения
1912 Объявляет — FRegexPattern ShaderFileForChunkPattern(ShaderFileForChunkPatternStr);
1913 Перебор — for (FString& ExistingFileName : ExistingFiles)
1918   Объявляет — FString LeafName(FPathViews::GetPathLeaf(ExistingFileName));
1919   Объявляет — FRegexMatcher ChunkFileMatcher(ShaderFileForChunkPattern, LeafName);
1920   Если (ChunkFileMatcher.FindNext())
1922     Вызывает IFileManager::Get().Delete(*ExistingFileName, true /* RequireExists */, false /* EvenReadOnly */, true /* Quiet */)
```

<a id="sym-1522135"></a>

## FShaderLibrariesCollection::IsShaderTypeReferencedByStaging

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1932 · function

```
bool FShaderLibrariesCollection::IsShaderTypeReferencedByStaging(int32 PlatformId,uint64 InShaderTypeHash,TArray<FName> * OutAssetNames=nullptr,int32 MaxNumAssetNames=1)
```

AST · строки 1932–1968

```
1935 Объявляет — bool bOutIsReferencedByStaging = false;
1936 Если (OutAssetNames)
1938   Вызывает OutAssetNames->Empty()
1940 Если (FEditorShaderCodeArchive* ShaderArchive = this->EditorShaderCodeArchive[PlatformId])
1942   Вызывает ShaderArchive->ForEachAssetReferencingShaderType( InShaderTypeHash, [&bOutIsReferencedByStaging, OutAssetNames, MaxNumAssetNames] (FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData) -> bool { if (AssetData.bReferencedByStaging) { bOutIsReferencedByStaging = true; if (OutAssetNames) { OutAssetNames->Add(AssetName); if (MaxNumAssetNames >= 1 && OutAssetNames->Num() >= MaxNumAssetNames) { return false; // stop iterating } } else { return false; // stop iterating } } return true; // keep iterating } )
1967 Возвращает bOutIsReferencedByStaging
```

<a id="sym-1522136"></a>

## FShaderLibrariesCollection::IsShaderTypeReferencedByStaging::__anon36885c4d0a02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1946 · function

```
bool FShaderLibrariesCollection::IsShaderTypeReferencedByStaging::__anon36885c4d0a02(FName AssetName, const FShaderMapAssetAssociations::FAssociatedAssetData& AssetData)
```

Лямбда AST · строки 1946–1964

```
1944 Захват лямбды — [&bOutIsReferencedByStaging, OutAssetNames, MaxNumAssetNames]
1947 Если (AssetData.bReferencedByStaging)
1949   Записывает в bOutIsReferencedByStaging значение true
1950   Если (OutAssetNames)
1952     Вызывает OutAssetNames->Add(AssetName)
1953     Если (MaxNumAssetNames >= 1 && OutAssetNames->Num() >= MaxNumAssetNames)
1955       Возвращает false
1958   Иначе
1960     Возвращает false
1963 Возвращает true
```

<a id="sym-1522137"></a>

## FShaderLibrariesCollection::DumpShaderTypeStats

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 1970 · function

```
void FShaderLibrariesCollection::DumpShaderTypeStats(const FString & DebugInfoDir,const FString & MetaDataDir,TFunctionRef<void (FName AssetName,bool & bImplemented,bool & bOutReferenced,bool & bOutRecooked)> GetCookStatus)
```

AST с фрагментами · строки 1970–2088

```
1973 Цикл — for (int32 PlatformId = 0; PlatformId < EShaderPlatform::SP_NumPlatforms; ++PlatformId)
1975   Объявляет — const FShaderCodeStats& PlatformCodeStats = EditorShaderCodeStats[PlatformId];
1976   Если (PlatformCodeStats.NumShaderMaps > 0)
1978     Объявляет — const FName PlatformFName = FGenericDataDrivenShaderPlatformInfo::GetName((EShaderPlatform)PlatformId);
1979     Объявляет — FString PlatformName = PlatformFName.ToString();
1980     Объявляет — FString Filename = FPaths::Combine(*DebugInfoDir, *PlatformName, TEXT("ShaderTypeStats.csv"));
1981     Объявляет — TMap<const FShaderType*, FShaderCodeStats::FPerTypeStats> CountersByTypeName;
1982     Перебор — for (const TPair<uint64, FShaderCodeStats::FPerTypeStats>& Pair : PlatformCodeStats.ShaderTypeStats)
1984       Если (const FShaderType* ShaderType = FindShaderTypeByName(FHashedName(Pair.Key)))
1986         Вызывает CountersByTypeName.Add(ShaderType, Pair.Value)
1988       Иначе
1992         Объявляет — TArray<FName> AssetNames;
1993         Объявляет — bool bReferencedbyStaging = IsShaderTypeReferencedByStaging(PlatformId, Pair.Key, &AssetNames, 1 /* MaxNumAssetNames */);
1995         Если (bReferencedbyStaging)
1997           Объявляет — FString CookStatus = TEXT("It is unknown whether this asset was incrementally skipped in the current cook.");
1998           Если (!AssetNames.IsEmpty())
2000             Объявляет — bool bImplemented = false;
2001             Объявляет — bool bReferenced = false;
2002             Объявляет — bool bRecooked = false;
2003             Вызывает GetCookStatus(AssetNames[0], bImplemented, bReferenced, bRecooked)
2004             Если (bImplemented)
2006               Если (!bReferenced)
2008                 Записывает в CookStatus значение TEXT("This asset was not referenced in the current cook; ")
2009                 Вызывает TEXT("there is a Cooker bug that reported it to the ShaderCodeLibrary as referenced by staging.")
2011               Иначе
2011                 Если (bRecooked)
2013                   Записывает в CookStatus значение TEXT("This asset was referenced and recooked in the current cook; ")
2014                   Вызывает TEXT("there is a Cooker or ShaderCodeLibrary bug that failed to remove its now-stale previously cooked shader that uses the removed or renamed ShaderType.")
2016                 Иначе
2018                   Записывает в CookStatus значение TEXT("This asset was referenced but was incrementally skipped in the current cook; ")
2019                   Вызывает TEXT("the change that removed or renamed the ShaderType is missing a version bump that triggers the recook of the asset.")
2024           Вызывает checkf(false, TEXT("Shader library contains a reference to an FShaderType with hash %" UINT64_FMT " which does not exist.\n") TEXT("Removed or renamed ShaderTypes are supposed to be impossible to stage; recooks should not be able ") TEXT("to reference them and incremental cooks are supposed to recook assets that use them.\n") TEXT("This shadertype however is referenced by an asset which is being staged: \"%s\". %s"), Pair.Key, AssetNames.IsEmpty() ? TEXT("<Unknown>") : *AssetNames[0].ToString(), *CookStatus)
2035     Операция — struct FShaderTypeSort { bool operator()(const FShaderType& A, const FShaderType& B) const { if (A.GetTypeForDynamicCast() == B.GetTypeForDynamicCast()) { return FCString::Strcmp(A.GetName(), B.GetName()) < 0; } return A.GetTypeForDynamicCast() < B.GetTypeForDynamicCast(); } }
2046     Вызывает CountersByTypeName.KeySort(FShaderTypeSort())
2049     Объявляет — TUniquePtr<FArchive> ShaderTypeStatsCsv(IFileManager::Get().CreateFileWriter(*Filename));
2050     Если (ShaderTypeStatsCsv)
2052       Объявляет — FDiagnosticTableWriterCSV StatWriter(ShaderTypeStatsCsv.Get());
2053       Вызывает StatWriter.AddColumn(TEXT("ShaderTypeName"))
2054       Вызывает StatWriter.AddColumn(TEXT("ShaderType"))
2055       Вызывает StatWriter.AddColumn(TEXT("Frequency"))
2056       Вызывает StatWriter.AddColumn(TEXT("NumShaders"))
2057       Вызывает StatWriter.AddColumn(TEXT("ShadersSize"))
2058       Вызывает StatWriter.CycleRow()
2060       Перебор — for (const TPair<const FShaderType*, FShaderCodeStats::FPerTypeStats>& Pair : CountersByTypeName)
2062         Вызывает StatWriter.AddColumn(Pair.Key->GetName())
2063         Вызывает StatWriter.AddColumn(*LexToString(Pair.Key->GetTypeForDynamicCast()))
2064         Вызывает StatWriter.AddColumn(GetShaderFrequencyString(Pair.Key->GetFrequency()))
2065         Вызывает StatWriter.AddColumn(TEXT("%d"), Pair.Value.NumShaders)
2066         Вызывает StatWriter.AddColumn(TEXT("%lld"), Pair.Value.ShadersSize)
2067         Вызывает StatWriter.CycleRow()
2070     Иначе
2072       Вызывает UE_LOGF(LogShaderLibrary, Warning, "Failed to create shader type stats file '%ls'", *Filename)
2077     Объявляет — const FName ShaderFormat = FDataDrivenShaderPlatformInfo::GetShaderFormat((EShaderPlatform)PlatformId);
2078     Объявляет — FString StatsFileName = FString::Printf(TEXT("ShaderTypeStats-%s"), *PlatformName);
2079     Вызывает GetShaderFileNameOverride(StatsFileName, TEXT("r.Shaders.ShaderTypeStatsFileNameOverride"), ShaderFormat, PlatformFName)
2080     Объявляет — FString MetaPath = FString::Printf(TEXT("%s/%s.csv"), *MetaDataDir, *StatsFileName);
2082     Если (IFileManager::Get().Copy(*MetaPath, *Filename) != COPY_OK)
2084       Вызывает UE_LOGF(LogShaderLibrary, Warning, "Failed to copy from '%ls' to '%ls'", *Filename, *MetaPath)
```

<a id="sym-1522138"></a>

## FShaderLibrariesCollection::DumpShaderTypeStats::FShaderTypeSort::operator ()

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2037 · function

```
bool FShaderLibrariesCollection::DumpShaderTypeStats::FShaderTypeSort::operator ()(const FShaderType & A,const FShaderType & B) const
```

AST · строки 2037–2044

```
2039 Если (A.GetTypeForDynamicCast() == B.GetTypeForDynamicCast())
2041   Возвращает FCString::Strcmp(A.GetName(), B.GetName()) < 0
2043 Возвращает A.GetTypeForDynamicCast() < B.GetTypeForDynamicCast()
```

<a id="sym-1522139"></a>

## FShaderLibrariesCollection::ResolvePackageShaderMapsDelegate

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2091 · function

```
void FShaderLibrariesCollection::ResolvePackageShaderMapsDelegate(TArrayView<const FShaderHash> ShaderMapHashes,FCoreDelegates::FIoChunkIdResolvedFunc IoChunkIdResolvedFunc)
```

AST · строки 2091–2103

```
2093 Перебор — for (const FShaderHash& ShaderMapHash : ShaderMapHashes)
2097   Вызывает ForEachShaderLibraryWithShaderMap(ShaderMapHash, [&IoChunkIdResolvedFunc](FShaderLibraryInstance* LibraryInstance, int32 ShaderMapIndex) { LibraryInstance->ResolvePackageShaderMap(ShaderMapIndex, IoChunkIdResolvedFunc); })
2101   Вызывает UE_LOGF(LogShaderLibrary, VeryVerbose, "Shadermap '%ls' resolved to IoChunks: %ls", *LexToString(ShaderMapHash), *PrintResolvedShaderMapIoChunks(ShaderMapHash))
```

<a id="sym-1522140"></a>

## FShaderLibrariesCollection::ResolvePackageShaderMapsDelegate::__anon36885c4d0b02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2097 · function

```
FShaderLibrariesCollection::ResolvePackageShaderMapsDelegate::__anon36885c4d0b02(FShaderLibraryInstance* LibraryInstance, int32 ShaderMapIndex)
```

Лямбда AST · строки 2097–2099

```
2097 Захват лямбды — [&IoChunkIdResolvedFunc]
2098 Вызывает LibraryInstance->ResolvePackageShaderMap(ShaderMapIndex, IoChunkIdResolvedFunc)
```

<a id="sym-1522141"></a>

## FShaderLibrariesCollection::PreloadPackageShaderMapsDelegate

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2105 · function

```
void FShaderLibrariesCollection::PreloadPackageShaderMapsDelegate(TArrayView<const FShaderHash> ShaderMapHashes,FCoreDelegates::FAttachShaderReadRequestFunc AttachShaderReadRequestFunc)
```

AST · строки 2105–2117

```
2107 Вызывает LLM_SCOPE(ELLMTag::Shaders)
2108 Перебор — for (const FShaderHash& ShaderMapHash : ShaderMapHashes)
2110   Объявляет — int32 ShaderMapIndex;
2111   Объявляет — FShaderLibraryInstance* LibraryInstance = FindShaderLibraryForShaderMap(ShaderMapHash, ShaderMapIndex);
2112   Если (LibraryInstance)
2114     Вызывает LibraryInstance->PreloadPackageShaderMap(ShaderMapIndex, AttachShaderReadRequestFunc)
```

<a id="sym-1522142"></a>

## FShaderLibrariesCollection::ReleasePreloadedPackageShaderMapsDelegate

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2119 · function

```
void FShaderLibrariesCollection::ReleasePreloadedPackageShaderMapsDelegate(TArrayView<const FShaderHash> ShaderMapHashes)
```

AST · строки 2119–2130

```
2121 Перебор — for (const FShaderHash& ShaderMapHash : ShaderMapHashes)
2123   Объявляет — int32 ShaderMapIndex;
2124   Объявляет — FShaderLibraryInstance* LibraryInstance = FindShaderLibraryForShaderMap(ShaderMapHash, ShaderMapIndex);
2125   Если (LibraryInstance)
2127     Вызывает LibraryInstance->ReleasePreloadedPackageShaderMap(ShaderMapIndex)
```

<a id="sym-1522143"></a>

## FShaderLibrariesCollection::IterateNamedShaderLibrariesSafe

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2133 · function

```
void FShaderLibrariesCollection::IterateNamedShaderLibrariesSafe(F && Func)
```

AST · строки 2133–2140

```
2135 Объявляет — FRWScopeLock NamedReadLock(NamedLibrariesMutex, SLT_ReadOnly);
2136 Перебор — for (auto& [LogicalName, NamedShaderLibrary] : NamedLibrariesStack)
2138   Вызывает Invoke(Forward<F>(Func), LogicalName, *NamedShaderLibrary)
```

<a id="sym-1522144"></a>

## FShaderLibrariesCollection::MoveShaderMapResourceOwnership

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2142 · function

```
bool FShaderLibrariesCollection::MoveShaderMapResourceOwnership(FShaderMapResource_SharedCode * Resource)
```

AST · строки 2142–2154

```
2144 Вызывает check(Resource)
2147 Объявляет — int32 NewShaderMapIndex = INDEX_NONE;
2148 Если (FShaderLibraryInstance* NewLibraryInstance = FindShaderLibraryForShaderMap(Resource->GetShaderMapHash(), NewShaderMapIndex, Resource->LibraryInstance))
2150   Вызывает Resource->AssignToNewShaderLibrary(NewLibraryInstance, NewShaderMapIndex)
2151   Возвращает true
2153 Возвращает false
```

<a id="sym-1522145"></a>

## FShaderCodeLibraryPluginMountedCallback

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2161 · function

```
void FShaderCodeLibraryPluginMountedCallback(IPlugin & Plugin)
```

AST · строки 2161–2168

```
2163 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FShaderCodeLibraryPluginMountedCallback")
2164 Если (FApp::CanEverRender() && UE::ShaderLibrary::Private::PluginsToIgnoreOnMount.Remove(Plugin.GetName()) == 0)
2166   Вызывает FShaderCodeLibrary::OpenPluginShaderLibrary(Plugin)
```

<a id="sym-1522146"></a>

## FShaderCodeLibraryPluginUnmountedCallback

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2170 · function

```
void FShaderCodeLibraryPluginUnmountedCallback(IPlugin & Plugin)
```

AST · строки 2170–2194

```
2172 Операция — class FShaderCodeLibraryCleanup : public FDeferredCleanupInterface { public: FShaderCodeLibraryCleanup(const FString& Name) : Name(Name) { } virtual ~FShaderCodeLibraryCleanup() { FShaderCodeLibrary::CloseLibrary(Name); } private: FString Name; }
2189 Если (Plugin.CanContainContent() && Plugin.IsEnabled())
2192   Вызывает BeginCleanup(new FShaderCodeLibraryCleanup(Plugin.GetName()))
```

<a id="sym-1522147"></a>

## FShaderCodeLibraryPluginUnmountedCallback::FShaderCodeLibraryCleanup::FShaderCodeLibraryCleanup

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2175 · function

```
FShaderCodeLibraryPluginUnmountedCallback::FShaderCodeLibraryCleanup::FShaderCodeLibraryCleanup(const FString & Name)
```

AST · строки 2175–2178

```
2176 Инициализирует — : Name(Name)
2177 Пустое тело функции.
```

<a id="sym-1522148"></a>

## FShaderCodeLibraryPluginUnmountedCallback::FShaderCodeLibraryCleanup::~FShaderCodeLibraryCleanup

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2180 · function

```
FShaderCodeLibraryPluginUnmountedCallback::FShaderCodeLibraryCleanup::~FShaderCodeLibraryCleanup()
```

Передаёт управление FShaderCodeLibrary::CloseLibrary с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 2180–2183

```
2182 Вызывает FShaderCodeLibrary::CloseLibrary(Name)
```

<a id="sym-1522149"></a>

## FShaderLibraryPakFileMountedCallback

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2196 · function

```
void FShaderLibraryPakFileMountedCallback(const IPakFile & PakFile)
```

AST · строки 2196–2217

```
2198 Объявляет — using namespace UE::ShaderLibrary::Private;
2200 Вызывает UE_LOGF(LogShaderLibrary, Verbose, "ShaderCodeLibraryPakFileMountedCallback: PakFile '%ls' (chunk index %d, root '%ls') mounted", *PakFile.PakGetPakFilename(), PakFile.PakGetPakchunkIndex(), *PakFile.PakGetMountPoint())
2202 Объявляет — FMountedPakFileInfo PakFileInfo(PakFile);
2204 Объявляет — FScopeLock PakFilesLocker(&FMountedPakFileInfo::KnownPakFilesAccessLock);
2205 Вызывает FMountedPakFileInfo::KnownPakFiles.Add(PakFileInfo)
2209 Если (FShaderLibrariesCollection::Impl)
2211   Вызывает FShaderLibrariesCollection::Impl->OnPakFileMounted(PakFileInfo)
2213 Иначе
2215   Вызывает UE_LOGF(LogShaderLibrary, Verbose, "ShaderCodeLibraryPakFileMountedCallback: pending pak file info (%ls)", *PakFileInfo.ToString())
```

<a id="sym-1522150"></a>

## FShaderLibraryPakFileUnmountingCallback

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2219 · function

```
void FShaderLibraryPakFileUnmountingCallback(const IPakFile & PakFile)
```

AST · строки 2219–2240

```
2221 Объявляет — using namespace UE::ShaderLibrary::Private;
2223 Вызывает UE_LOGF(LogShaderLibrary, Verbose, "ShaderCodeLibraryPakFileUnmountingCallback: PakFile '%ls' (chunk index %d, root '%ls') unmounting", *PakFile.PakGetPakFilename(), PakFile.PakGetPakchunkIndex(), *PakFile.PakGetMountPoint())
2225 Объявляет — FMountedPakFileInfo PakFileInfo(PakFile);
2227 Объявляет — FScopeLock PakFilesLocker(&FMountedPakFileInfo::KnownPakFilesAccessLock);
2228 Вызывает FMountedPakFileInfo::KnownPakFiles.Remove(PakFileInfo)
2232 Если (FShaderLibrariesCollection::Impl)
2234   Вызывает FShaderLibrariesCollection::Impl->OnPakFileUnmounting(PakFileInfo)
2236 Иначе
2238   Вызывает UE_LOGF(LogShaderLibrary, Verbose, "ShaderCodeLibraryPakFileUnmountedCallback: pending pak file info (%ls)", *PakFileInfo.ToString())
```

<a id="sym-1522151"></a>

## FShaderCodeLibrary::PreInit

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2242 · function

```
void FShaderCodeLibrary::PreInit()
```

AST · строки 2242–2247

```
2245 Записывает в UE::ShaderLibrary::Private::OnPakFileMountedDelegateHandle значение FCoreDelegates::GetOnPakFileMounted2().AddStatic(&FShaderLibraryPakFileMountedCallback)
2246 Записывает в UE::ShaderLibrary::Private::OnPakFileUnmountingDelegateHandle значение FCoreDelegates::GetOnPakFileUnmounting().AddStatic(&FShaderLibraryPakFileUnmountingCallback)
```

<a id="sym-1522152"></a>

## FShaderCodeLibrary::InitForRuntime

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2249 · function

```
void FShaderCodeLibrary::InitForRuntime(EShaderPlatform ShaderPlatform)
```

AST · строки 2249–2311

```
2251 Если (FShaderLibrariesCollection::Impl != nullptr)
2254   Вызывает check(FShaderLibrariesCollection::Impl->GetRuntimeShaderPlatform() == ShaderPlatform)
2255   Завершает вызов без значения
2259 Объявляет — bool bArchive = false;
2260 Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("bShareMaterialShaderCode"), bArchive, GGameIni)
2263 Объявляет — bool bEnable = !FPlatformProperties::IsServerOnly() && FApp::CanEverRender() && bArchive;
2264 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2265   Объявляет — const bool bCookOnTheFly = IsRunningCookOnTheFly();
2266   Обновляет bEnable операцией &= с !bCookOnTheFly
2269 Если (bEnable)
2271   Записывает в FShaderLibrariesCollection::Impl значение new FShaderLibrariesCollection(ShaderPlatform, false)
2272   Если (FShaderLibrariesCollection::Impl->OpenLibrary(TEXT("Global"), FPaths::ProjectContentDir()))
2274     Записывает в UE::ShaderLibrary::Private::OnPluginMountedDelegateHandle значение IPluginManager::Get().OnNewPluginMounted().AddStatic(&FShaderCodeLibraryPluginMountedCallback)
2275     Записывает в UE::ShaderLibrary::Private::OnPluginUnmountedDelegateHandle значение IPluginManager::Get().OnPluginUnmounted().AddStatic(&FShaderCodeLibraryPluginUnmountedCallback)
2277     Ветка препроцессора — #if (!UE_BUILD_SHIPPING && !UE_BUILD_TEST) // test builds are supposed to be closer to Shipping than to Development, and as such not have development features
2279       Вызывает FShaderLibrariesCollection::Impl->OpenLibrary(TEXT("Global_SC"), FPaths::ProjectContentDir())
2283     Объявляет — auto Plugins = IPluginManager::Get().GetEnabledPluginsWithContent();
2284     Вызывает ParallelFor(Plugins.Num(), [&](int32 Index) { FShaderCodeLibrary::OpenPluginShaderLibrary(*Plugins[Index]); })
2289   Иначе
2291     Вызывает Shutdown()
2292     Ветка препроцессора — #if !WITH_EDITOR
2293       Если (FPlatformProperties::SupportsWindowedMode())
2295         Вызывает FPlatformSplash::Hide()
2297         Вызывает UE_LOGF(LogShaderLibrary, Error, "Failed to initialize ShaderCodeLibrary required by the project because part of the Global shader library is missing from %ls.", *FPaths::ProjectContentDir())
2299         Объявляет — FText LocalizedMsg = FText::Format(NSLOCTEXT("MessageDialog", "MissingGlobalShaderLibraryFiles_Body", "Game files required to initialize the global shader library are missing from:\n\n{0}\n\nPlease make sure the game is installed correctly."), FText::FromString(FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir())));
2300         Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *LocalizedMsg.ToString(), *NSLOCTEXT("MessageDialog", "MissingGlobalShaderLibraryFiles_Title", "Missing game files").ToString())
2302       Иначе
2304         Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("MessageDialog", "MissingGlobalShaderLibraryFilesClient_Body", "Game files required to initialize the global shader and cooked content are most likely missing. Refer to Engine log for details."))
2305         Вызывает UE_LOGF(LogShaderLibrary, Fatal, "Failed to initialize ShaderCodeLibrary required by the project because part of the Global shader library is missing from %ls.", *FPaths::ProjectContentDir())
2307       Вызывает FPlatformMisc::RequestExit(true, TEXT("FShaderCodeLibrary::InitForRuntime"))
```

<a id="sym-1522153"></a>

## FShaderCodeLibrary::InitForRuntime::__anon36885c4d0c02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2285 · function

```
FShaderCodeLibrary::InitForRuntime::__anon36885c4d0c02(int32 Index)
```

Лямбда AST · строки 2285–2287

```
2284 Захват лямбды — [&]
2286 Вызывает FShaderCodeLibrary::OpenPluginShaderLibrary(*Plugins[Index])
```

<a id="sym-1522154"></a>

## FShaderCodeLibrary::Shutdown

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2313 · function

```
void FShaderCodeLibrary::Shutdown()
```

AST · строки 2313–2346

```
2315 Если (UE::ShaderLibrary::Private::OnPakFileMountedDelegateHandle.IsValid())
2317   Вызывает FCoreDelegates::GetOnPakFileMounted2().Remove(UE::ShaderLibrary::Private::OnPakFileMountedDelegateHandle)
2318   Вызывает UE::ShaderLibrary::Private::OnPakFileMountedDelegateHandle.Reset()
2320 Если (UE::ShaderLibrary::Private::OnPakFileUnmountingDelegateHandle.IsValid())
2322   Вызывает FCoreDelegates::GetOnPakFileUnmounting().Remove(UE::ShaderLibrary::Private::OnPakFileUnmountingDelegateHandle)
2323   Вызывает UE::ShaderLibrary::Private::OnPakFileUnmountingDelegateHandle.Reset()
2325 Если (UE::ShaderLibrary::Private::OnPluginMountedDelegateHandle.IsValid())
2327   Вызывает IPluginManager::Get().OnNewPluginMounted().Remove(UE::ShaderLibrary::Private::OnPluginMountedDelegateHandle)
2328   Вызывает UE::ShaderLibrary::Private::OnPluginMountedDelegateHandle.Reset()
2330 Если (UE::ShaderLibrary::Private::OnPluginUnmountedDelegateHandle.IsValid())
2332   Вызывает IPluginManager::Get().OnPluginUnmounted().Remove(UE::ShaderLibrary::Private::OnPluginUnmountedDelegateHandle)
2333   Вызывает UE::ShaderLibrary::Private::OnPluginUnmountedDelegateHandle.Reset()
2336 Вызывает UE::ShaderLibrary::Private::PluginsToIgnoreOnMount.Empty()
2338 Если (FShaderLibrariesCollection::Impl)
2340   Операция — delete FShaderLibrariesCollection::Impl
2341   Записывает в FShaderLibrariesCollection::Impl значение nullptr
2344 Объявляет — FScopeLock PakFilesLocker(&UE::ShaderLibrary::Private::FMountedPakFileInfo::KnownPakFilesAccessLock);
2345 Вызывает UE::ShaderLibrary::Private::FMountedPakFileInfo::KnownPakFiles.Empty()
```

<a id="sym-1522155"></a>

## FShaderCodeLibrary::IsEnabled

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2348 · function

```
bool FShaderCodeLibrary::IsEnabled()
```

Результат определяет оператор != для левого операнда FShaderLibrariesCollection::Impl и правого операнда nullptr.

AST · строки 2348–2351

```
2350 Возвращает FShaderLibrariesCollection::Impl != nullptr
```

<a id="sym-1522156"></a>

## FShaderCodeLibrary::AreShaderMapsPreloadedAtLoadTime

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2353 · function

```
bool FShaderCodeLibrary::AreShaderMapsPreloadedAtLoadTime()
```

Результат определяет оператор > для левого операнда GPreloadShaderMaps и правого операнда 0.

AST · строки 2353–2356

```
2355 Возвращает GPreloadShaderMaps > 0
```

<a id="sym-1522157"></a>

## FShaderCodeLibrary::ContainsShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2358 · function

```
bool FShaderCodeLibrary::ContainsShaderCode(const FShaderHash & Hash)
```

AST · строки 2358–2365

```
2360 Если (FShaderLibrariesCollection::Impl)
2362   Возвращает FShaderLibrariesCollection::Impl->ContainsShaderCode(Hash)
2364 Возвращает false
```

<a id="sym-1522158"></a>

## FShaderCodeLibrary::ContainsShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2367 · function

```
bool FShaderCodeLibrary::ContainsShaderCode(const FShaderHash & Hash,const FString & LogicalLibraryName)
```

AST · строки 2367–2374

```
2369 Если (FShaderLibrariesCollection::Impl)
2371   Возвращает FShaderLibrariesCollection::Impl->ContainsShaderCode(Hash, LogicalLibraryName)
2373 Возвращает false
```

<a id="sym-1522159"></a>

## FShaderCodeLibrary::LoadResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2376 · function

```
TRefCountPtr<FShaderMapResource> FShaderCodeLibrary::LoadResource(const FShaderHash & Hash,FArchive * Ar)
```

AST · строки 2376–2385

```
2378 Если (FShaderLibrariesCollection::Impl)
2380   Вызывает SCOPED_LOADTIMER(FShaderCodeLibrary_LoadResource)
2381   Вызывает OnSharedShaderCodeRequest.Broadcast(Hash, Ar)
2382   Возвращает TRefCountPtr<FShaderMapResource>(FShaderLibrariesCollection::Impl->LoadResource(Hash, Ar))
2384 Возвращает TRefCountPtr<FShaderMapResource>()
```

<a id="sym-1522160"></a>

## FShaderCodeLibrary::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2387 · function

```
bool FShaderCodeLibrary::PreloadShader(const FShaderHash & Hash,FArchive * Ar)
```

AST · строки 2387–2395

```
2389 Если (FShaderLibrariesCollection::Impl)
2391   Вызывает OnSharedShaderCodeRequest.Broadcast(Hash, Ar)
2392   Возвращает FShaderLibrariesCollection::Impl->PreloadShader(Hash, Ar)
2394 Возвращает false
```

<a id="sym-1522161"></a>

## FShaderCodeLibrary::ReleasePreloadedShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2397 · function

```
bool FShaderCodeLibrary::ReleasePreloadedShader(const FShaderHash & Hash)
```

AST · строки 2397–2404

```
2399 Если (FShaderLibrariesCollection::Impl)
2401   Возвращает FShaderLibrariesCollection::Impl->ReleasePreloadedShader(Hash)
2403 Возвращает false
```

<a id="sym-1522162"></a>

## FShaderCodeLibrary::CreateVertexShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2406 · function

```
FVertexShaderRHIRef FShaderCodeLibrary::CreateVertexShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

AST · строки 2406–2413

```
2408 Если (FShaderLibrariesCollection::Impl)
2410   Возвращает FVertexShaderRHIRef(FShaderLibrariesCollection::Impl->CreateShader(SF_Vertex, Hash))
2412 Возвращает nullptr
```

<a id="sym-1522163"></a>

## FShaderCodeLibrary::CreatePixelShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2415 · function

```
FPixelShaderRHIRef FShaderCodeLibrary::CreatePixelShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

AST · строки 2415–2422

```
2417 Если (FShaderLibrariesCollection::Impl)
2419   Возвращает FPixelShaderRHIRef(FShaderLibrariesCollection::Impl->CreateShader(SF_Pixel, Hash))
2421 Возвращает nullptr
```

<a id="sym-1522164"></a>

## FShaderCodeLibrary::CreateGeometryShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2424 · function

```
FGeometryShaderRHIRef FShaderCodeLibrary::CreateGeometryShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

AST · строки 2424–2431

```
2426 Если (FShaderLibrariesCollection::Impl)
2428   Возвращает FGeometryShaderRHIRef(FShaderLibrariesCollection::Impl->CreateShader(SF_Geometry, Hash))
2430 Возвращает nullptr
```

<a id="sym-1522165"></a>

## FShaderCodeLibrary::CreateComputeShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2433 · function

```
FComputeShaderRHIRef FShaderCodeLibrary::CreateComputeShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

AST · строки 2433–2440

```
2435 Если (FShaderLibrariesCollection::Impl)
2437   Возвращает FComputeShaderRHIRef(FShaderLibrariesCollection::Impl->CreateShader(SF_Compute, Hash))
2439 Возвращает nullptr
```

<a id="sym-1522166"></a>

## FShaderCodeLibrary::CreateMeshShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2442 · function

```
FMeshShaderRHIRef FShaderCodeLibrary::CreateMeshShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

AST · строки 2442–2449

```
2444 Если (FShaderLibrariesCollection::Impl)
2446   Возвращает FMeshShaderRHIRef(FShaderLibrariesCollection::Impl->CreateShader(SF_Mesh, Hash))
2448 Возвращает nullptr
```

<a id="sym-1522167"></a>

## FShaderCodeLibrary::CreateAmplificationShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2451 · function

```
FAmplificationShaderRHIRef FShaderCodeLibrary::CreateAmplificationShader(EShaderPlatform Platform,const FShaderHash & Hash)
```

AST · строки 2451–2458

```
2453 Если (FShaderLibrariesCollection::Impl)
2455   Возвращает FAmplificationShaderRHIRef(FShaderLibrariesCollection::Impl->CreateShader(SF_Amplification, Hash))
2457 Возвращает nullptr
```

<a id="sym-1522168"></a>

## FShaderCodeLibrary::CreateRayTracingShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2460 · function

```
FRayTracingShaderRHIRef FShaderCodeLibrary::CreateRayTracingShader(EShaderPlatform Platform,const FShaderHash & Hash,EShaderFrequency Frequency)
```

AST · строки 2460–2468

```
2462 Если (FShaderLibrariesCollection::Impl)
2464   Вызывает check(Frequency >= SF_RayGen && Frequency <= SF_RayCallable)
2465   Возвращает FRayTracingShaderRHIRef(FShaderLibrariesCollection::Impl->CreateShader(Frequency, Hash))
2467 Возвращает nullptr
```

<a id="sym-1522169"></a>

## FShaderCodeLibrary::GetShaderCount

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2470 · function

```
uint32 FShaderCodeLibrary::GetShaderCount(void)
```

AST · строки 2470–2478

```
2472 Объявляет — uint32 Num = 0;
2473 Если (FShaderLibrariesCollection::Impl)
2475   Записывает в Num значение FShaderLibrariesCollection::Impl->GetShaderCount()
2477 Возвращает Num
```

<a id="sym-1522170"></a>

## FShaderCodeLibrary::GetRuntimeShaderPlatform

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2480 · function

```
EShaderPlatform FShaderCodeLibrary::GetRuntimeShaderPlatform(void)
```

AST · строки 2480–2488

```
2482 Объявляет — EShaderPlatform Platform = SP_NumPlatforms;
2483 Если (FShaderLibrariesCollection::Impl)
2485   Записывает в Platform значение FShaderLibrariesCollection::Impl->GetRuntimeShaderPlatform()
2487 Возвращает Platform
```

<a id="sym-1522171"></a>

## FShaderCodeLibrary::AddKnownChunkIDs

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2490 · function

```
void FShaderCodeLibrary::AddKnownChunkIDs(const int32 * IDs,const int32 NumChunkIDs)
```

AST · строки 2490–2515

```
2492 Объявляет — using namespace UE::ShaderLibrary::Private;
2494 Вызывает checkf(IDs, TEXT("Invalid pointer to chunk IDs passed"))
2495 Вызывает UE_LOGF(LogShaderLibrary, Display, "AddKnownChunkIDs: adding %d chunk IDs", NumChunkIDs)
2497 Цикл — for (int32 IdxChunkId = 0; IdxChunkId < NumChunkIDs; ++IdxChunkId)
2499   Объявляет — FMountedPakFileInfo PakFileInfo(IDs[IdxChunkId]);
2501   Объявляет — FScopeLock PakFilesLocker(&FMountedPakFileInfo::KnownPakFilesAccessLock);
2502   Вызывает FMountedPakFileInfo::KnownPakFiles.Add(PakFileInfo)
2506   Если (FShaderLibrariesCollection::Impl)
2508     Вызывает FShaderLibrariesCollection::Impl->OnPakFileMounted(PakFileInfo)
2510   Иначе
2512     Вызывает UE_LOGF(LogShaderLibrary, Display, "AddKnownChunkIDs: pending pak file info (%ls)", *PakFileInfo.ToString())
```

<a id="sym-1522172"></a>

## FShaderCodeLibrary::OpenLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2517 · function

```
bool FShaderCodeLibrary::OpenLibrary(FString const & Name,FString const & Directory,bool bMonolithicOnly)
```

AST · строки 2517–2525

```
2519 Объявляет — bool bResult = false;
2520 Если (FShaderLibrariesCollection::Impl)
2522   Записывает в bResult значение FShaderLibrariesCollection::Impl->OpenLibrary(Name, Directory, bMonolithicOnly)
2524 Возвращает bResult
```

<a id="sym-1522173"></a>

## FShaderCodeLibrary::CloseLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2527 · function

```
void FShaderCodeLibrary::CloseLibrary(FString const & Name)
```

AST · строки 2527–2533

```
2529 Если (FShaderLibrariesCollection::Impl)
2531   Вызывает FShaderLibrariesCollection::Impl->CloseLibrary(Name)
```

<a id="sym-1522174"></a>

## FShaderLibraryCooker::InitForCooking

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2537 · function

```
void FShaderLibraryCooker::InitForCooking(bool bNativeFormat,UE::Cook::ICookArtifactReader * InCookArtifactReader)
```

AST · строки 2537–2541

```
2539 Записывает в CookArtifactReader значение InCookArtifactReader
2540 Записывает в FShaderLibrariesCollection::Impl значение new FShaderLibrariesCollection(SP_NumPlatforms, bNativeFormat)
```

<a id="sym-1522175"></a>

## FShaderLibraryCooker::Shutdown

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2543 · function

```
void FShaderLibraryCooker::Shutdown()
```

AST · строки 2543–2550

```
2545 Если (FShaderLibrariesCollection::Impl)
2547   Операция — delete FShaderLibrariesCollection::Impl
2548   Записывает в FShaderLibrariesCollection::Impl значение nullptr
```

<a id="sym-1522176"></a>

## FShaderLibraryCooker::CleanDirectories

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2552 · function

```
void FShaderLibraryCooker::CleanDirectories(TArray<FName> const & ShaderFormats)
```

AST · строки 2552–2558

```
2554 Если (FShaderLibrariesCollection::Impl)
2556   Вызывает FShaderLibrariesCollection::Impl->CleanDirectories(ShaderFormats)
```

<a id="sym-1522177"></a>

## FShaderLibraryCooker::BeginCookingLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2560 · function

```
bool FShaderLibraryCooker::BeginCookingLibrary(FString const & Name)
```

AST · строки 2560–2569

```
2563 Объявляет — bool bResult = false;
2564 Если (FShaderLibrariesCollection::Impl)
2566   Записывает в bResult значение FShaderLibrariesCollection::Impl->OpenLibrary(Name, TEXT(""))
2568 Возвращает bResult
```

<a id="sym-1522178"></a>

## FShaderLibraryCooker::EndCookingLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2571 · function

```
void FShaderLibraryCooker::EndCookingLibrary(FString const & Name)
```

AST · строки 2571–2578

```
2574 Если (FShaderLibrariesCollection::Impl)
2576   Вызывает FShaderLibrariesCollection::Impl->CloseLibrary(Name)
```

<a id="sym-1522179"></a>

## FShaderLibraryCooker::IsShaderLibraryEnabled

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2580 · function

```
bool FShaderLibraryCooker::IsShaderLibraryEnabled()
```

Результат определяет оператор != для левого операнда FShaderLibrariesCollection::Impl и правого операнда nullptr.

AST · строки 2580–2583

```
2582 Возвращает FShaderLibrariesCollection::Impl != nullptr
```

<a id="sym-1522180"></a>

## FShaderLibraryCooker::CookShaderFormats

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2585 · function

```
void FShaderLibraryCooker::CookShaderFormats(TArray<FShaderFormatDescriptor> const & ShaderFormats)
```

AST · строки 2585–2591

```
2587 Если (FShaderLibrariesCollection::Impl)
2589   Вызывает FShaderLibrariesCollection::Impl->CookShaderFormats(ShaderFormats)
```

<a id="sym-1522181"></a>

## FShaderLibraryCooker::AddShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2593 · function

```
bool FShaderLibraryCooker::AddShaderCode(EShaderPlatform ShaderPlatform,const FShaderMapResourceCode * Code,const FShaderMapAssetPaths & AssociatedAssets)
```

AST · строки 2593–2601

```
2595 Если (FShaderLibrariesCollection::Impl)
2597   Вызывает FShaderLibrariesCollection::Impl->AddShaderCode(ShaderPlatform, Code, AssociatedAssets)
2598   Возвращает true
2600 Возвращает false
```

<a id="sym-1522182"></a>

## FShaderLibraryCooker::CopyToCompactBinaryAndClear

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2603 · function

```
void FShaderLibraryCooker::CopyToCompactBinaryAndClear(FCbWriter & Writer,bool & bOutHasData,bool & bOutRanOutOfRoom,int64 MaxShaderSize)
```

AST · строки 2603–2611

```
2606 Если (FShaderLibrariesCollection::Impl)
2608   Вызывает FShaderLibrariesCollection::Impl->CopyToCompactBinaryAndClear(Writer, bOutHasData, bOutRanOutOfRoom, MaxShaderSize)
```

<a id="sym-1522183"></a>

## FShaderLibraryCooker::AppendFromCompactBinary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2613 · function

```
bool FShaderLibraryCooker::AppendFromCompactBinary(FCbFieldView Field)
```

AST · строки 2613–2620

```
2615 Если (FShaderLibrariesCollection::Impl)
2617   Возвращает FShaderLibrariesCollection::Impl->AppendFromCompactBinary(Field)
2619 Возвращает false
```

<a id="sym-1522184"></a>

## FShaderLibraryCooker::NeedsShaderStableKeys

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2622 · function

```
bool FShaderLibraryCooker::NeedsShaderStableKeys(EShaderPlatform ShaderPlatform)
```

AST · строки 2622–2629

```
2624 Если (FShaderLibrariesCollection::Impl)
2626   Возвращает FShaderLibrariesCollection::Impl->NeedsShaderStableKeys(ShaderPlatform)
2628 Возвращает false
```

<a id="sym-1522185"></a>

## FShaderLibraryCooker::AddShaderStableKeyValue

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2631 · function

```
void FShaderLibraryCooker::AddShaderStableKeyValue(EShaderPlatform ShaderPlatform,FStableShaderKeyAndValue & StableKeyValue)
```

AST · строки 2631–2637

```
2633 Если (FShaderLibrariesCollection::Impl)
2635   Вызывает FShaderLibrariesCollection::Impl->AddShaderStableKeyValue(ShaderPlatform, StableKeyValue)
```

<a id="sym-1522186"></a>

## FShaderLibraryCooker::DumpShaderTypeStats

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2639 · function

```
void FShaderLibraryCooker::DumpShaderTypeStats(const FString & DebugInfoDir,const FString & MetaDataDir,TFunctionRef<void (FName AssetName,bool & bImplemented,bool & bOutReferenced,bool & bOutRecooked)> GetCookStatus)
```

AST · строки 2639–2646

```
2642 Если (FShaderLibrariesCollection::Impl)
2644   Вызывает FShaderLibrariesCollection::Impl->DumpShaderTypeStats(DebugInfoDir, MetaDataDir, GetCookStatus)
```

<a id="sym-1522187"></a>

## FShaderLibraryCooker::CreatePatchLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2648 · function

```
bool FShaderLibraryCooker::CreatePatchLibrary(TArray<FString> const & OldMetaDataDirs,FString const & NewMetaDataDir,FString const & OutDir,bool bNativeFormat,bool)
```

AST · строки 2648–2681

```
2650 Объявляет — TMap<FName, TSet<FString>> FormatLibraryMap;
2651 Объявляет — TArray<FString> LibraryFiles;
2652 Вызывает ShaderFindFiles(LibraryFiles, *(NewMetaDataDir / TEXT("ShaderLibrarySource")), *ShaderExtension)
2654 Перебор — for (FString const& Path : LibraryFiles)
2656   Объявляет — FString Name = FPaths::GetBaseFilename(Path);
2657   Если (Name.RemoveFromStart(TEXT("ShaderArchive-")))
2659     Объявляет — TArray<FString> Components;
2660     Если (Name.ParseIntoArray(Components, TEXT("-")) == 3)
2662       Объявляет — FName Format(*Components[1]);
2663       Объявляет — FName Platform(*Components[2]);
2664       Объявляет — FString FormatAndPlatform = Format.ToString() + TEXT("-") + Platform.ToString();
2666       Объявляет — TSet<FString>& Libraries = FormatLibraryMap.FindOrAdd(FName(FormatAndPlatform));
2667       Вызывает Libraries.Add(Components[0])
2672 Объявляет — bool bOK = true;
2673 Перебор — for (auto const& Entry : FormatLibraryMap)
2675   Перебор — for (auto const& Library : Entry.Value)
2677     Обновляет bOK операцией |= с FEditorShaderCodeArchive::CreatePatchLibrary(Entry.Key, Library, OldMetaDataDirs, NewMetaDataDir, OutDir, bNativeFormat)
2680 Возвращает bOK
```

<a id="sym-1522188"></a>

## FShaderLibraryCooker::FinishPopulateShaderLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2683 · function

```
void FShaderLibraryCooker::FinishPopulateShaderLibrary(const ITargetPlatform * TargetPlatform,FString const & Name,FString const & SandboxDestinationPath,FString const & SandboxMetadataPath,bool bInitializeReferenceTracking)
```

AST · строки 2683–2699

```
2686 Объявляет — const FString& ShaderCodeDir = SandboxDestinationPath;
2687 Объявляет — const FString& MetaDataPath = SandboxMetadataPath;
2689 Вызывает checkf(FShaderLibrariesCollection::Impl != nullptr, TEXT("FShaderLibraryCooker was not initialized properly"))
2690 Вызывает checkf(TargetPlatform, TEXT("A valid TargetPlatform is expected"))
2693 Объявляет — TArray<FName> ShaderFormats;
2694 Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
2695 Если (ShaderFormats.Num() > 0)
2697   Вызывает FShaderLibrariesCollection::Impl->FinishPopulateShaderCode(ShaderCodeDir, MetaDataPath, ShaderFormats, bInitializeReferenceTracking)
```

<a id="sym-1522189"></a>

## FShaderLibraryCooker::UpdateOplogPackages

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2701 · function

```
void FShaderLibraryCooker::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

AST · строки 2701–2709

```
2703 Объявляет — TArray<FName> ShaderFormats;
2704 Вызывает Context.GetTargetPlatform()->GetAllTargetedShaderFormats(ShaderFormats)
2705 Если (ShaderFormats.Num() > 0)
2707   Вызывает FShaderLibrariesCollection::Impl->UpdateOplogPackages(Context, ShaderFormats)
```

<a id="sym-1522190"></a>

## FShaderLibraryCooker::PruneShaderLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2711 · function

```
void FShaderLibraryCooker::PruneShaderLibrary(const ITargetPlatform * TargetPlatform,const FString & Name)
```

AST · строки 2711–2719

```
2713 Объявляет — TArray<FName> ShaderFormats;
2714 Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
2715 Если (ShaderFormats.Num() > 0)
2717   Вызывает FShaderLibrariesCollection::Impl->PruneShaderLibrary(ShaderFormats)
```

<a id="sym-1522191"></a>

## FShaderLibraryCooker::MergeShaderCodeArchive

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2721 · function

```
bool FShaderLibraryCooker::MergeShaderCodeArchive(const TArray<FString> & CookedMetadataDirs,const FString & OutputDir,TArray<FString> & OutWrittenFiles)
```

AST · строки 2721–2837

```
2723 Объявляет — using namespace UE::ShaderLibrary::Private;
2725 Вызывает OutWrittenFiles.Empty()
2727 Объявляет — static const FRegexPattern ShaderArchivePattern(ShaderArchivePatternStr);
2728 Объявляет — static const FRegexPattern StableInfoPattern(StableInfoPatternStr);
2731 Объявляет — TMap<FString, TPair<FEditorShaderCodeArchive, FShaderCodeStats>> ShaderCodeArchives;
2732 Объявляет — TMap<FString, FEditorShaderStableInfo> ShaderStableInfos;
2734 Перебор — for (const FString& MetadataDir : CookedMetadataDirs)
2736   Объявляет — const FString ShaderCodeDir = MetadataDir / TEXT("ShaderLibrarySource");
2737   Объявляет — const FString ShaderStableInfoDir = MetadataDir / TEXT("PipelineCaches");
2739   Объявляет — TArray<FString> ShaderBytecodeFiles;
2740   Вызывает ShaderFindFiles(ShaderBytecodeFiles, *ShaderCodeDir, *ShaderExtension)
2741   Перебор — for (const FString& ByteCodeFile : ShaderBytecodeFiles)
2743     Если (ShaderCodeArchives.Contains(ByteCodeFile))
2745       Вызывает ShaderCodeArchives[ByteCodeFile].Key.AddShaderCodeLibraryFromDirectory(ShaderCodeDir, ShaderCodeArchive::ECookShaderLibrarySource::CurrentCook, &ShaderCodeArchives[ByteCodeFile].Value)
2748     Иначе
2750       Объявляет — FRegexMatcher FindShaderFormat(ShaderArchivePattern, ByteCodeFile);
2751       Если (ensureMsgf(FindShaderFormat.FindNext(), TEXT("Unable to parse out shader format from %s"), *ByteCodeFile))
2753         Объявляет — const FName ShaderFormat(*FindShaderFormat.GetCaptureGroup(2));
2754         Объявляет — FEditorShaderCodeArchive NewCodeArchive(ShaderFormat);
2755         Объявляет — FShaderCodeStats NewCodeStats;
2756         Вызывает NewCodeArchive.OpenLibrary(FindShaderFormat.GetCaptureGroup(1))
2757         Вызывает NewCodeArchive.AddShaderCodeLibraryFromDirectory(ShaderCodeDir, ShaderCodeArchive::ECookShaderLibrarySource::CurrentCook, &NewCodeStats)
2760         Вызывает ShaderCodeArchives.FindOrAdd(ByteCodeFile, { MoveTemp(NewCodeArchive), MoveTemp(NewCodeStats) })
2765   Объявляет — TArray<FString> StableInfoFiles;
2766   Вызывает ShaderFindFiles(StableInfoFiles, *ShaderStableInfoDir, *StableExtension)
2767   Перебор — for (const FString& StableInfoFile : StableInfoFiles)
2769     Если (ShaderStableInfos.Contains(StableInfoFile))
2771       Вызывает ShaderStableInfos[StableInfoFile].AddShaderCodeLibraryFromDirectory(ShaderStableInfoDir, FEditorShaderStableInfo::EMergeRule::OverwriteUnmodifiedWarnModified)
2774     Иначе
2776       Объявляет — FRegexMatcher FindShaderInfo(StableInfoPattern, StableInfoFile);
2777       Если (ensureMsgf(FindShaderInfo.FindNext(), TEXT("Unable to parse out shader format from %s"), *StableInfoFile))
2779         Объявляет — const FName ShaderFormat(*FindShaderInfo.GetCaptureGroup(2));
2780         Объявляет — FEditorShaderStableInfo NewStableInfo(ShaderFormat);
2781         Вызывает NewStableInfo.OpenLibrary(FindShaderInfo.GetCaptureGroup(1))
2782         Вызывает NewStableInfo.AddShaderCodeLibraryFromDirectory(ShaderStableInfoDir, FEditorShaderStableInfo::EMergeRule::OverwriteUnmodifiedWarnModified)
2785         Вызывает ShaderStableInfos.FindOrAdd(StableInfoFile, MoveTemp(NewStableInfo))
2791 Объявляет — const FString OutShaderCodeDir = OutputDir / TEXT("ShaderLibrarySource");
2792 Объявляет — const FString OutContentDir = OutputDir / TEXT("../Content");
2793 Объявляет — const FString OutShaderStableInfoDir = OutputDir / TEXT("PipelineCaches");
2795 Объявляет — bool bSuccess = true;
2796 Перебор — for (TPair<FString, TPair<FEditorShaderCodeArchive, FShaderCodeStats>>& ShaderCodeArchivePair : ShaderCodeArchives)
2798   Объявляет — TArray<FString> CreatedFiles;
2799   Если (ShaderCodeArchivePair.Value.Key.SaveToDisk(OutShaderCodeDir, TEXT(""), ESaveToDiskTarget::Staging, ESaveToDiskSortOrder::PackageLoad, &CreatedFiles))
2802     Вызывает OutWrittenFiles.Append(MoveTemp(CreatedFiles))
2804   Иначе
2806     Вызывает UE_LOGF(LogShaderLibrary, Error, "Failed to save %ls", *ShaderCodeArchivePair.Key)
2807     Записывает в bSuccess значение false
2809   Вызывает CreatedFiles.Reset()
2810   Если (ShaderCodeArchivePair.Value.Key.SaveToDisk(OutContentDir, TEXT(""), ESaveToDiskTarget::Staging, ESaveToDiskSortOrder::PackageLoad, &CreatedFiles))
2813     Вызывает OutWrittenFiles.Append(MoveTemp(CreatedFiles))
2815   Иначе
2817     Вызывает UE_LOGF(LogShaderLibrary, Error, "Failed to save to Content Dir %ls", *ShaderCodeArchivePair.Key)
2818     Записывает в bSuccess значение false
2822 Перебор — for (TPair<FString, FEditorShaderStableInfo>& ShaderStableInfoPair : ShaderStableInfos)
2824   Объявляет — FString WrittenFile;
2825   Если (ShaderStableInfoPair.Value.SaveToDisk(OutShaderStableInfoDir, WrittenFile))
2827     Вызывает OutWrittenFiles.Add(MoveTemp(WrittenFile))
2829   Иначе
2831     Вызывает UE_LOGF(LogShaderLibrary, Error, "Failed to save %ls", *ShaderStableInfoPair.Key)
2832     Записывает в bSuccess значение false
2836 Возвращает bSuccess
```

<a id="sym-1522192"></a>

## GetSortOrderForPackagingSystem

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2839 · function

```
ShaderCodeArchive::ESaveToDiskSortOrder GetSortOrderForPackagingSystem(UE::Cook::EPackagingSystem PackagingSystem)
```

AST · строки 2839–2847

```
2841 Объявляет — using namespace ShaderCodeArchive;
2845 Возвращает PackagingSystem != UE::Cook::EPackagingSystem::Loose ? ESaveToDiskSortOrder::ShaderHash : ESaveToDiskSortOrder::PackageLoad
```

<a id="sym-1522193"></a>

## FShaderLibraryCooker::SaveShaderLibraryWithoutChunking

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2849 · function

```
bool FShaderLibraryCooker::SaveShaderLibraryWithoutChunking(const ITargetPlatform * TargetPlatform,FString const & Name,FString const & SandboxDestinationPath,FString const & SandboxMetadataPath,TArray<FString> & PlatformSCLCSVPaths,UE::Cook::EPackagingSystem PackagingSystem,FString & OutErrorMessage,bool & bOutHasData)
```

AST · строки 2849–2882

```
2853 Вызывает checkf(TargetPlatform, TEXT("A valid TargetPlatform is expected"))
2856 Объявляет — TArray<FName> ShaderFormats;
2857 Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
2858 Если (ShaderFormats.IsEmpty())
2860   Записывает в bOutHasData значение false
2861   Возвращает true
2863 Записывает в bOutHasData значение true
2865 Объявляет — ShaderCodeArchive::ESaveToDiskSortOrder SortOrder = GetSortOrderForPackagingSystem(PackagingSystem);
2867 Объявляет — const FString& ShaderCodeDir = SandboxDestinationPath;
2868 Объявляет — const FString& MetaDataPath = SandboxMetadataPath;
2870 Вызывает checkf(FShaderLibrariesCollection::Impl != nullptr, TEXT("FShaderLibraryCooker was not initialized properly"))
2872 Объявляет — const bool bSaved = FShaderLibrariesCollection::Impl->SaveShaderCode(ShaderCodeDir, MetaDataPath, ShaderFormats, PlatformSCLCSVPaths, SortOrder);
2874 Если (UNLIKELY(!bSaved))
2876   Записывает в OutErrorMessage значение FString::Printf(TEXT("Saving shared material shader code library failed for %s."), *TargetPlatform->PlatformName())
2878   Возвращает false
2881 Возвращает true
```

<a id="sym-1522194"></a>

## FShaderLibraryCooker::SaveShaderLibraryChunk

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2884 · function

```
bool FShaderLibraryCooker::SaveShaderLibraryChunk(int32 ChunkId,const TSet<FName> & InPackagesInChunk,const ITargetPlatform * TargetPlatform,const FString & SandboxDestinationPath,const FString & SandboxMetadataPath,UE::Cook::EPackagingSystem PackagingSystem,TArray<FString> & OutChunkFilenames,bool & bOutHasData)
```

AST · строки 2884–2904

```
2888 Вызывает checkf(TargetPlatform, TEXT("A valid TargetPlatform is expected"))
2890 Объявляет — TArray<FName> ShaderFormats;
2891 Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
2892 Если (ShaderFormats.IsEmpty())
2894   Записывает в bOutHasData значение false
2895   Возвращает true
2897 Записывает в bOutHasData значение true
2899 Объявляет — ShaderCodeArchive::ESaveToDiskSortOrder SortOrder = GetSortOrderForPackagingSystem(PackagingSystem);
2901 Вызывает checkf(FShaderLibrariesCollection::Impl != nullptr, TEXT("FShaderLibraryCooker was not initialized properly"))
2902 Возвращает FShaderLibrariesCollection::Impl->SaveShaderCodeChunk(ChunkId, InPackagesInChunk, ShaderFormats, SandboxDestinationPath, SandboxMetadataPath, SortOrder, OutChunkFilenames)
```

<a id="sym-1522195"></a>

## FShaderLibraryCooker::DeleteShaderLibraryChunks

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2906 · function

```
void FShaderLibraryCooker::DeleteShaderLibraryChunks(const ITargetPlatform * TargetPlatform,const FString & SandboxDestinationPath,const FString & SandboxMetadataPath)
```

Передаёт управление FShaderLibrariesCollection::Impl->DeleteShaderCodeChunks с аргументами SandboxDestinationPath, SandboxMetadataPath. Сам вызов записан как отдельная инструкция.

AST · строки 2906–2912

```
2911 Вызывает FShaderLibrariesCollection::Impl->DeleteShaderCodeChunks(SandboxDestinationPath, SandboxMetadataPath)
```

<a id="sym-1522196"></a>

## FShaderCodeLibrary::SafeAssignHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2916 · function

```
void FShaderCodeLibrary::SafeAssignHash(FRHIShader * InShader,const FShaderHash & Hash)
```

AST · строки 2916–2922

```
2918 Если (InShader)
2920   Вызывает InShader->SetHash(Hash)
```

<a id="sym-1522197"></a>

## FShaderCodeLibrary::RegisterSharedShaderCodeRequestDelegate_Handle

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2924 · function

```
FDelegateHandle FShaderCodeLibrary::RegisterSharedShaderCodeRequestDelegate_Handle(const FSharedShaderCodeRequest::FDelegate & Delegate)
```

Возвращает результат OnSharedShaderCodeRequest.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2924–2927

```
2926 Возвращает OnSharedShaderCodeRequest.Add(Delegate)
```

<a id="sym-1522198"></a>

## FShaderCodeLibrary::UnregisterSharedShaderCodeRequestDelegate_Handle

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2929 · function

```
void FShaderCodeLibrary::UnregisterSharedShaderCodeRequestDelegate_Handle(FDelegateHandle Handle)
```

Передаёт управление OnSharedShaderCodeRequest.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 2929–2932

```
2931 Вызывает OnSharedShaderCodeRequest.Remove(Handle)
```

<a id="sym-1522199"></a>

## FShaderCodeLibrary::DontOpenPluginShaderLibraryOnMount

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2934 · function

```
void FShaderCodeLibrary::DontOpenPluginShaderLibraryOnMount(const FString & PluginName)
```

AST · строки 2934–2941

```
2936 Вызывает check(IsInGameThread())
2937 Если (FApp::CanEverRender())
2939   Вызывает UE::ShaderLibrary::Private::PluginsToIgnoreOnMount.Add(PluginName)
```

<a id="sym-1522200"></a>

## FShaderCodeLibrary::OpenPluginShaderLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2943 · function

```
void FShaderCodeLibrary::OpenPluginShaderLibrary(IPlugin & Plugin,bool bMonolithicOnly)
```

AST · строки 2943–2958

```
2945 Если (Plugin.CanContainContent() && Plugin.IsEnabled() && FApp::CanEverRender())
2948   Если (!bMonolithicOnly)
2953     Вызывает UE_LOGF(LogShaderLibrary, Verbose, "Opening a chunked shader library for plugin '%ls' is ignored. Chunked libraries for plugins are not supported.", *Plugin.GetName())
2955   Записывает в bMonolithicOnly значение true
2956   Вызывает FShaderCodeLibrary::OpenLibrary(Plugin.GetName(), Plugin.GetContentDir(), bMonolithicOnly)
```

<a id="sym-1522201"></a>

## FShaderCodeLibraryInternal::MoveShaderMapResourceOwnership

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2960 · function

```
bool FShaderCodeLibraryInternal::MoveShaderMapResourceOwnership(FShaderMapResource_SharedCode * Resource)
```

Возвращает результат FShaderLibrariesCollection::Impl->MoveShaderMapResourceOwnership с аргументами Resource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2960–2963

```
2962 Возвращает FShaderLibrariesCollection::Impl->MoveShaderMapResourceOwnership(Resource)
```

<a id="sym-1522202"></a>

## FDeferredShaderLibraryInstanceDeleter::OnEndFrame

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2972 · function

```
void FDeferredShaderLibraryInstanceDeleter::OnEndFrame()
```

AST · строки 2972–2992

```
2974 Вызывает checkf(IsInGameThread(), TEXT("Shader library instances must be released on the game thread"))
2975 Объявляет — FScopeLock ScopeLock(&Lock);
2978 Вызывает ComponentsEnqueuedForRelease.Reset()
2981 Если (OnEndFrameDelegateHandle.IsValid())
2983   Если (FCoreDelegates::OnEndFrame.Remove(OnEndFrameDelegateHandle))
2985     Вызывает OnEndFrameDelegateHandle.Reset()
2987   Иначе
2989     Вызывает UE_LOGF(LogShaderLibrary, Warning, "Failed to remove `OnEndFrame` delegate to release shader library instances")
```

<a id="sym-1522203"></a>

## FDeferredShaderLibraryInstanceDeleter::RegisterDelegate

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 2994 · function

```
void FDeferredShaderLibraryInstanceDeleter::RegisterDelegate()
```

AST · строки 2994–3000

```
2996 Если (!OnEndFrameDelegateHandle.IsValid())
2998   Записывает в OnEndFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddRaw(this, &FDeferredShaderLibraryInstanceDeleter::OnEndFrame)
```

<a id="sym-1522204"></a>

## FDeferredShaderLibraryInstanceDeleter::FDeferredShaderLibraryInstanceDeleter

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3002 · prototype

```
FDeferredShaderLibraryInstanceDeleter::FDeferredShaderLibraryInstanceDeleter()
```

Явное объявление · строки 3002–3002

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522205"></a>

## FDeferredShaderLibraryInstanceDeleter::FDeferredShaderLibraryInstanceDeleter

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3005 · prototype

```
FDeferredShaderLibraryInstanceDeleter::FDeferredShaderLibraryInstanceDeleter(const FDeferredShaderLibraryInstanceDeleter &)
```

Явное объявление · строки 3005–3005

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1522206"></a>

## FDeferredShaderLibraryInstanceDeleter::operator =

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3006 · prototype

```
FDeferredShaderLibraryInstanceDeleter & FDeferredShaderLibraryInstanceDeleter::operator =(const FDeferredShaderLibraryInstanceDeleter &)
```

Явное объявление · строки 3006–3006

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1522207"></a>

## FDeferredShaderLibraryInstanceDeleter::EnqueueRelease

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3008 · function

```
void FDeferredShaderLibraryInstanceDeleter::EnqueueRelease(FShaderLibraryInstancePriorityPair && Component)
```

AST · строки 3008–3013

```
3010 Объявляет — FScopeLock ScopeLock(&Lock);
3011 Вызывает RegisterDelegate()
3012 Вызывает ComponentsEnqueuedForRelease.Add(MoveTemp(Component))
```

<a id="sym-1522208"></a>

## FDeferredShaderLibraryInstanceDeleter::Get

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3015 · function

```
FDeferredShaderLibraryInstanceDeleter & FDeferredShaderLibraryInstanceDeleter::Get()
```

Границы Ctags · строки 3015–3019

```
3017 Объявляет — static FDeferredShaderLibraryInstanceDeleter Instance;
3018 Возвращает Instance
```

<a id="sym-1522209"></a>

## LogShaderLibraryInstanceState

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3024 · function

```
void LogShaderLibraryInstanceState(const FShaderLibraryInstance * InLibraryInstance,const TCHAR * InLibraryName,const TCHAR * InStateInfo)
```

AST · строки 3024–3028

```
3026 Вызывает UE_LOGF(LogShaderLibrary, Display, "Cooked Context: %ls %ls Shader Library %ls", InStateInfo, InLibraryInstance->Library->IsNativeLibrary() ? TEXT("Native Shared") : TEXT("Shared"), InLibraryName)
```

<a id="sym-1522210"></a>

## PrintComponentChunkIds

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3030 · function

```
FString PrintComponentChunkIds(const TConstArrayView<FShaderLibraryInstancePriorityPair> & InComponents)
```

AST · строки 3030–3042

```
3032 Объявляет — TStringBuilder<1024> OutString;
3033 Перебор — for (const FShaderLibraryInstancePriorityPair& Component : InComponents)
3035   Если (OutString.Len() > 0)
3037     Вызывает OutString.Append(TEXT(", "))
3039   Вызывает OutString.Appendf(TEXT("%d"), Component.Value->GetChunkId())
3041 Возвращает FString(OutString)
```

<a id="sym-1522211"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::OpenShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3045 · function

```
bool UE::ShaderLibrary::Private::FNamedShaderLibrary::OpenShaderCode(const FString & ShaderCodeDir,FString const & Library,int32 ChunkId,int32 Priority)
```

Границы Ctags · строки 3045–3117

```
3047 Вызывает LLM_SCOPE(ELLMTag::Shaders)
3050 Объявляет — FRWScopeLock ReadLock(ComponentsMutex, SLT_ReadOnly);
3051 Перебор — for (const FShaderLibraryInstancePriorityPair& Component : Components)
3053   Если (Component.Value->HasContentFrom(ShaderCodeDir, Library))
3056     Вызывает ensureMsgf(Component.Key == Priority, TEXT("Priority mismatch of shader library '%s' between new request (%d) and existing instance (%d)"), *Library, Priority, Component.Key)
3059     Возвращает false
3066 Объявляет — const bool bRequireResolvedShaderMaps = Priority < 0;
3067 Объявляет — FShaderLibraryInstance* LibraryInstance = FShaderLibraryInstance::Create(ShaderPlatform, ShaderCodeDir, Library, ChunkId, bRequireResolvedShaderMaps);
3068 Если (LibraryInstance == nullptr)
3070   Вызывает UE_LOGF(LogShaderLibrary, Verbose, "Cooked Context: No Shared Shader Library for: %ls and native library not supported.", *Library)
3072   Возвращает false
3075 Объявляет — FRWScopeLock WriteLock(ComponentsMutex, SLT_Write);
3078 Перебор — for (const FShaderLibraryInstancePriorityPair& Component : Components)
3080   Если (Component.Value->HasContentFrom(ShaderCodeDir, Library))
3083     Если (bUseFixForDeferredShaderLibraryDeletion)
3086       Объявляет — FShaderLibraryInstancePriorityPair Pair(Priority, LibraryInstance);
3087       Вызывает FDeferredShaderLibraryInstanceDeleter::Get().EnqueueRelease(MoveTemp(Pair))
3089     Иначе
3091       Операция — delete LibraryInstance
3093     Возвращает false
3097 Вызывает LogShaderLibraryInstanceState(LibraryInstance, *Library, TEXT("Loaded"))
3103 Объявляет — const int32 InsertIndex = Components.IndexOfByPredicate([Priority](const FShaderLibraryInstancePriorityPair& Entry) -> bool { return Priority > Entry.Key; });
3104 Если (InsertIndex == INDEX_NONE)
3106   Вызывает Components.Emplace(FShaderLibraryInstancePriorityPair(Priority, LibraryInstance))
3108 Иначе
3110   Вызывает Components.Insert(FShaderLibraryInstancePriorityPair(Priority, LibraryInstance), InsertIndex)
3114 Вызывает UE_LOGF(LogShaderLibrary, Verbose, "OpenShaderCode('%ls'): Components=(%ls)", *Library, *PrintComponentChunkIds(Components))
3116 Возвращает true
```

<a id="sym-1522212"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::OpenShaderCode::__anon36885c4d0d02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3103 · function

```
bool UE::ShaderLibrary::Private::FNamedShaderLibrary::OpenShaderCode::__anon36885c4d0d02(const FShaderLibraryInstancePriorityPair& Entry)
```

Лямбда AST · строки 3103–3103

```
3103 Захват лямбды — [Priority]
3103 Возвращает Priority > Entry.Key
```

<a id="sym-1522213"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::CloseShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3119 · function

```
void UE::ShaderLibrary::Private::FNamedShaderLibrary::CloseShaderCode(const FString & ShaderCodeDir,FString const & Library,int32 ChunkId)
```

Границы Ctags · строки 3119–3147

```
3121 Вызывает LLM_SCOPE(ELLMTag::Shaders)
3123 Объявляет — FRWScopeLock WriteLock(ComponentsMutex, SLT_Write);
3124 Цикл — for (int32 Index = 0; Index < Components.Num(); ++Index)
3126   Если (const FShaderLibraryInstance* LibraryInstance = Components[Index].Value.Get())
3128     Если (LibraryInstance->Library->GetName() == Library && LibraryInstance->GetChunkId() == ChunkId)
3130       Вызывает LogShaderLibraryInstanceState(LibraryInstance, *Library, TEXT("Released"))
3133       Вызывает LibraryInstance->Library->OnCloseShaderCode()
3135       Вызывает FDeferredShaderLibraryInstanceDeleter::Get().EnqueueRelease(MoveTemp(Components[Index]))
3138       Вызывает Components.RemoveAt(Index)
3141       Вызывает UE_LOGF(LogShaderLibrary, Verbose, "CloseShaderCode('%ls'): Components=(%ls)", *Library, *PrintComponentChunkIds(Components))
3143       Завершает вызов без значения
```

<a id="sym-1522214"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::ForEachShaderLibraryWithShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3149 · function

```
void UE::ShaderLibrary::Private::FNamedShaderLibrary::ForEachShaderLibraryWithShaderMap(const FShaderHash & Hash,TFunctionRef<void (FShaderLibraryInstance * InLibraryInstance,int32 InShaderMapIndex)> InPerShaderMapCallback)
```

Границы Ctags · строки 3149–3161

```
3151 Объявляет — FRWScopeLock ReadLock(ComponentsMutex, SLT_ReadOnly);
3153 Перебор — for (const FShaderLibraryInstancePriorityPair& Instance : Components)
3155   Объявляет — const int32 ShaderMapIndex = Instance.Value->Library->FindShaderMapIndex(Hash);
3156   Если (ShaderMapIndex != INDEX_NONE)
3158     Вызывает InPerShaderMapCallback(Instance.Value.Get(), ShaderMapIndex)
```

<a id="sym-1522215"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::FindShaderLibraryForShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3163 · function

```
FShaderLibraryInstance * UE::ShaderLibrary::Private::FNamedShaderLibrary::FindShaderLibraryForShaderMap(const FShaderHash & Hash,int32 & OutShaderMapIndex,const FShaderLibraryInstance * SkipLibraryInstance)
```

Границы Ctags · строки 3163–3180

```
3165 Объявляет — FRWScopeLock ReadLock(ComponentsMutex, SLT_ReadOnly);
3167 Перебор — for (const FShaderLibraryInstancePriorityPair& Instance : Components)
3169   Если (Instance.Value.Get() != SkipLibraryInstance)
3171     Объявляет — const int32 ShaderMapIndex = Instance.Value->Library->FindShaderMapIndex(Hash);
3172     Если (ShaderMapIndex != INDEX_NONE)
3174       Записывает в OutShaderMapIndex значение ShaderMapIndex
3175       Возвращает Instance.Value.Get()
3179 Возвращает nullptr
```

<a id="sym-1522216"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::FindShaderLibraryForShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3182 · function

```
FShaderLibraryInstance * UE::ShaderLibrary::Private::FNamedShaderLibrary::FindShaderLibraryForShader(const FShaderHash & Hash,int32 & OutShaderIndex)
```

Границы Ctags · строки 3182–3196

```
3184 Объявляет — FRWScopeLock ReadLock(ComponentsMutex, SLT_ReadOnly);
3186 Перебор — for (const FShaderLibraryInstancePriorityPair& Instance : Components)
3188   Объявляет — const int32 ShaderIndex = Instance.Value->Library->FindShaderIndex(Hash);
3189   Если (ShaderIndex != INDEX_NONE)
3191     Записывает в OutShaderIndex значение ShaderIndex
3192     Возвращает Instance.Value.Get()
3195 Возвращает nullptr
```

<a id="sym-1522217"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::GetShaderCount

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3198 · function

```
uint32 UE::ShaderLibrary::Private::FNamedShaderLibrary::GetShaderCount(void)
```

Границы Ctags · строки 3198–3208

```
3200 Объявляет — FRWScopeLock ReadLock(ComponentsMutex, SLT_ReadOnly);
3202 Объявляет — int ShaderCount = 0;
3203 Перебор — for (const FShaderLibraryInstancePriorityPair& Instance : Components)
3205   Обновляет ShaderCount операцией += с Instance.Value->Library->GetNumShaders()
3207 Возвращает ShaderCount
```

<a id="sym-1522218"></a>

## UE::ShaderLibrary::Private::FNamedShaderLibrary::DumpLibraryContents

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3211 · function

```
void UE::ShaderLibrary::Private::FNamedShaderLibrary::DumpLibraryContents(const FString & Prefix)
```

Границы Ctags · строки 3211–3222

```
3213 Объявляет — FRWScopeLock ReadLock(ComponentsMutex, SLT_ReadOnly);
3215 Объявляет — int32 ComponentIdx = 0;
3216 Перебор — for (const FShaderLibraryInstancePriorityPair& Instance : Components)
3218   Вызывает UE_LOGF(LogShaderLibrary, Display, "%lsComponent %d: Native=%ls Shaders: %d Name: %ls", *Prefix, ComponentIdx, Instance.Value->Library->IsNativeLibrary() ? TEXT("yes") : TEXT("no"), Instance.Value->GetNumShaders(), *Instance.Value->Library->GetName() )
3220   Операция — ++ComponentIdx
```

<a id="sym-1522219"></a>

## __anon36885c4d0e02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3230 · function

```
__anon36885c4d0e02(const TArray<FString>& Params, FOutputDevice& Out)
```

Лямбда AST · строки 3230–3269

```
3229 Захват лямбды — []
3231 Объявляет — auto Iter = [&](const FString& LogicalName, UE::ShaderLibrary::Private::FNamedShaderLibrary& NamedShaderLibrary) { FRWScopeLock ComponentReadLock(NamedShaderLibrary.ComponentsMutex, SLT_ReadOnly); for (const FShaderLibraryInstancePriorityPair& ShaderLibraryPair : NamedShaderLibrary.Components) { FShaderLibraryInstance* ShaderLibrary = ShaderLibraryPair.Value.Get(); const FString& Name = ShaderLibrary->Library->GetName(); const FString OwnerName = ShaderLibrary->Library->GetOwnerName().ToString(); uint32 Id = ShaderLibrary->Library->GetId(); int32 NumShaders = ShaderLibrary->GetNumShaders(); int32 NumShaderMaps = ShaderLibrary->GetNumResources(); uint32 LibrarySize = ShaderLibrary->GetSizeBytes(); uint32 RHILibrarySize = ShaderLibrary->Library->GetSizeBytes(); uint32 MapsSize = ShaderLibrary->GetShaderMapsSizeBytes(); Out.Logf(TEXT("%s,%s,%s,%x,%d,%d,%.3f,%.3f,%.3f"), *Name, *LogicalName, *OwnerName, Id, NumShaders, NumShaderMaps, LibrarySize / 1024.f, RHILibrarySize / 1024.f, MapsSize / 1024.f ); } };
3260 Если (FShaderLibrariesCollection* Collection = FShaderLibrariesCollection::Impl)
3262   Вызывает Out.Logf(TEXT("ShaderLibraryName,LogicalName,OwnerName,Id,NumShaders,NumShaderMaps,LibrarySizeKb,RHILibrarySizeKb,ShaderMapsSizeKb"))
3263   Вызывает Collection->IterateNamedShaderLibrariesSafe(Iter)
3265 Иначе
3267   Вызывает UE_LOGF(LogShaderLibrary, Warning, "ShaderLibrariesCollection is not available.")
```

<a id="sym-1522220"></a>

## __anon36885c4d0e02::__anon36885c4d0f02

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibrary.cpp, строка 3232 · function

```
__anon36885c4d0e02::__anon36885c4d0f02(const FString& LogicalName, UE::ShaderLibrary::Private::FNamedShaderLibrary& NamedShaderLibrary)
```

Лямбда AST · строки 3232–3258

```
3231 Захват лямбды — [&]
3233 Объявляет — FRWScopeLock ComponentReadLock(NamedShaderLibrary.ComponentsMutex, SLT_ReadOnly);
3234 Перебор — for (const FShaderLibraryInstancePriorityPair& ShaderLibraryPair : NamedShaderLibrary.Components)
3236   Объявляет — FShaderLibraryInstance* ShaderLibrary = ShaderLibraryPair.Value.Get();
3237   Объявляет — const FString& Name = ShaderLibrary->Library->GetName();
3238   Объявляет — const FString OwnerName = ShaderLibrary->Library->GetOwnerName().ToString();
3239   Объявляет — uint32 Id = ShaderLibrary->Library->GetId();
3240   Объявляет — int32 NumShaders = ShaderLibrary->GetNumShaders();
3241   Объявляет — int32 NumShaderMaps = ShaderLibrary->GetNumResources();
3242   Объявляет — uint32 LibrarySize = ShaderLibrary->GetSizeBytes();
3243   Объявляет — uint32 RHILibrarySize = ShaderLibrary->Library->GetSizeBytes();
3244   Объявляет — uint32 MapsSize = ShaderLibrary->GetShaderMapsSizeBytes();
3246   Вызывает Out.Logf(TEXT("%s,%s,%s,%x,%d,%d,%.3f,%.3f,%.3f"), *Name, *LogicalName, *OwnerName, Id, NumShaders, NumShaderMaps, LibrarySize / 1024.f, RHILibrarySize / 1024.f, MapsSize / 1024.f )
```

<a id="sym-1522221"></a>

## UE::ShaderLibrary::Private::GetShaderCodeIntermediatePath

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 79 · function

```
FString UE::ShaderLibrary::Private::GetShaderCodeIntermediatePath()
```

AST · строки 79–82

```
81 Возвращает FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("Shaders"))
```

<a id="sym-1522222"></a>

## UE::ShaderLibrary::Private::GetCodeArchiveFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 84 · function

```
FString UE::ShaderLibrary::Private::GetCodeArchiveFilename(const FString & BaseDir,const FString & LibraryName,FName Platform,ESaveToDiskTarget Target)
```

AST · строки 84–96

```
86 Выбор ветви — switch (Target)
88   Ветка ESaveToDiskTarget::Staging
89     Возвращает BaseDir / FString::Printf(TEXT("ShaderArchive-%s-"), *LibraryName) + Platform.ToString() + ShaderExtension
90   Ветка ESaveToDiskTarget::CookCache
91     Возвращает BaseDir / FString::Printf(TEXT("ShaderArchive%s-%s-"), *CookCacheSuffix, *LibraryName) + Platform.ToString() + CookCacheShaderExtension
92   Ветка default
93     Вызывает checkNoEntry()
94     Возвращает FString()
```

<a id="sym-1522223"></a>

## UE::ShaderLibrary::Private::GetStableInfoArchiveFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 98 · function

```
FString UE::ShaderLibrary::Private::GetStableInfoArchiveFilename(const FString & BaseDir,const FString & LibraryName,FName Platform)
```

AST · строки 98–101

```
100 Возвращает BaseDir / FString::Printf(TEXT("ShaderStableInfo-%s-"), *LibraryName) + Platform.ToString() + StableExtension
```

<a id="sym-1522224"></a>

## UE::ShaderLibrary::Private::GetShaderCodeFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 103 · function

```
FString UE::ShaderLibrary::Private::GetShaderCodeFilename(const FString & BaseDir,const FString & LibraryName,FName Platform,ESaveToDiskTarget Target)
```

AST · строки 103–115

```
105 Выбор ветви — switch (Target)
107   Ветка ESaveToDiskTarget::Staging
108     Возвращает BaseDir / FString::Printf(TEXT("ShaderCode-%s-"), *LibraryName) + Platform.ToString() + ShaderExtension
109   Ветка ESaveToDiskTarget::CookCache
110     Возвращает BaseDir / FString::Printf(TEXT("ShaderCode%s-%s-"), *CookCacheSuffix, *LibraryName) + Platform.ToString() + CookCacheShaderExtension
111   Ветка default
112     Вызывает checkNoEntry()
113     Возвращает FString()
```

<a id="sym-1522225"></a>

## UE::ShaderLibrary::Private::GetShaderAssetInfoFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 117 · function

```
FString UE::ShaderLibrary::Private::GetShaderAssetInfoFilename(const FString & BaseDir,const FString & LibraryName,FName Platform,ESaveToDiskTarget Target)
```

AST · строки 117–129

```
119 Выбор ветви — switch (Target)
121   Ветка ESaveToDiskTarget::Staging
122     Возвращает BaseDir / FString::Printf(TEXT("ShaderAssetInfo-%s-"), *LibraryName) + Platform.ToString() + ShaderAssetInfoExtension
123   Ветка ESaveToDiskTarget::CookCache
124     Возвращает BaseDir / FString::Printf(TEXT("ShaderAssetInfo%s-%s-"), *CookCacheSuffix, *LibraryName) + Platform.ToString() + ShaderAssetInfoExtension
125   Ветка default
126     Вызывает checkNoEntry()
127     Возвращает FString()
```

<a id="sym-1522226"></a>

## UE::ShaderLibrary::Private::GetShaderTypeInfoFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 131 · function

```
FString UE::ShaderLibrary::Private::GetShaderTypeInfoFilename(const FString & BaseDir,const FString & LibraryName,FName Platform,ESaveToDiskTarget Target)
```

AST · строки 131–143

```
133 Выбор ветви — switch (Target)
135   Ветка ESaveToDiskTarget::Staging
136     Возвращает BaseDir / FString::Printf(TEXT("ShaderTypeInfo-%s-"), *LibraryName) + Platform.ToString() + ShaderTypeInfoExtension
137   Ветка ESaveToDiskTarget::CookCache
138     Возвращает BaseDir / FString::Printf(TEXT("ShaderTypeInfo%s-%s-"), *CookCacheSuffix, *LibraryName) + Platform.ToString() + ShaderTypeInfoExtension
139   Ветка default
140     Вызывает checkNoEntry()
141     Возвращает FString()
```

<a id="sym-1522227"></a>

## UE::ShaderLibrary::Private::GetShaderDebugFolder

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 145 · function

```
FString UE::ShaderLibrary::Private::GetShaderDebugFolder(const FString & BaseDir,const FString & LibraryName,FName Platform)
```

AST · строки 145–148

```
147 Возвращает BaseDir / FString::Printf(TEXT("ShaderDebug-%s-"), *LibraryName) + Platform.ToString()
```

<a id="sym-1522228"></a>

## UE::ShaderLibrary::Private::GetShaderLibraryNameForChunk

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 151 · function

```
FString UE::ShaderLibrary::Private::GetShaderLibraryNameForChunk(FString const & BaseName,int32 ChunkId)
```

AST · строки 151–158

```
153 Если (ChunkId == INDEX_NONE)
155   Возвращает BaseName
157 Возвращает FString::Printf(TEXT("%s_Chunk%d"), *BaseName, ChunkId)
```

<a id="sym-1522229"></a>

## UE::ShaderLibrary::Private::CreateShaderFileReader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 160 · function

```
FArchive * UE::ShaderLibrary::Private::CreateShaderFileReader(const TCHAR * Filename)
```

AST · строки 160–169

```
162 Ветка препроцессора — #if WITH_EDITOR
163   Если (CookArtifactReader)
165     Возвращает CookArtifactReader->CreateFileReader(Filename)
168 Возвращает IFileManager::Get().CreateFileReader(Filename)
```

<a id="sym-1522230"></a>

## UE::ShaderLibrary::Private::ShaderFindFiles

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 171 · function

```
void UE::ShaderLibrary::Private::ShaderFindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

AST · строки 171–180

```
173 Ветка препроцессора — #if WITH_EDITOR
174   Если (CookArtifactReader)
176     Возвращает CookArtifactReader->FindFiles(FoundFiles, Directory, FileExtension)
179 Возвращает IFileManager::Get().FindFiles(FoundFiles, Directory, FileExtension)
```

<a id="sym-1522231"></a>

## UE::ShaderLibrary::Private::ShaderFindFiles

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 182 · function

```
void UE::ShaderLibrary::Private::ShaderFindFiles(TArray<FString> & Result,const TCHAR * Filename,bool Files,bool Directories)
```

AST · строки 182–191

```
184 Ветка препроцессора — #if WITH_EDITOR
185   Если (CookArtifactReader)
187     Возвращает CookArtifactReader->FindFiles(Result, Filename, Files, Directories)
190 Возвращает IFileManager::Get().FindFiles(Result, Filename, Files, Directories)
```

<a id="sym-1522232"></a>

## UE::ShaderLibrary::Private::IsRunningWithPakFile

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 193 · function

```
bool UE::ShaderLibrary::Private::IsRunningWithPakFile()
```

AST · строки 193–198

```
195 Объявляет — static const bool bRunningWithPakFile = (FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile")) != nullptr);
197 Возвращает bRunningWithPakFile
```

<a id="sym-1522233"></a>

## UE::ShaderLibrary::Private::IsRunningWithIoStore

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 200 · function

```
bool UE::ShaderLibrary::Private::IsRunningWithIoStore()
```

AST · строки 200–205

```
202 Объявляет — static const bool bRunningWithIoStore = FIoDispatcher::IsInitialized() && FIoDispatcherInternal::HasPackageData();
204 Возвращает bRunningWithIoStore
```

<a id="sym-1522234"></a>

## UE::ShaderLibrary::Private::IsRunningWithZenStore

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 207 · function

```
bool UE::ShaderLibrary::Private::IsRunningWithZenStore()
```

AST · строки 207–212

```
209 Объявляет — static const bool bRunningWithZenStore = FPlatformFileManager::Get().FindPlatformFile(TEXT("StorageServer")) != nullptr;
211 Возвращает bRunningWithZenStore
```

<a id="sym-1522235"></a>

## UE::ShaderLibrary::Private::ShouldLookForLooseCookedChunks

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.cpp, строка 214 · function

```
bool UE::ShaderLibrary::Private::ShouldLookForLooseCookedChunks()
```

AST · строки 214–217

```
216 Возвращает IsRunningWithZenStore() || !IsRunningWithIoStore()
```

<a id="sym-1522236"></a>

## UE::ShaderLibrary::Private::GetShaderCodeIntermediatePath

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 51 · prototype

```
FString UE::ShaderLibrary::Private::GetShaderCodeIntermediatePath()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522221)

Комментарий исходника

```
Shader library utility functions:
```

<a id="sym-1522237"></a>

## UE::ShaderLibrary::Private::GetCodeArchiveFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 52 · prototype

```
FString UE::ShaderLibrary::Private::GetCodeArchiveFilename(const FString & BaseDir,const FString & LibraryName,FName Platform,ShaderCodeArchive::ESaveToDiskTarget Target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522238"></a>

## UE::ShaderLibrary::Private::GetStableInfoArchiveFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 53 · prototype

```
FString UE::ShaderLibrary::Private::GetStableInfoArchiveFilename(const FString & BaseDir,const FString & LibraryName,FName Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522223)

<a id="sym-1522239"></a>

## UE::ShaderLibrary::Private::GetShaderCodeFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 54 · prototype

```
FString UE::ShaderLibrary::Private::GetShaderCodeFilename(const FString & BaseDir,const FString & LibraryName,FName Platform,ShaderCodeArchive::ESaveToDiskTarget Target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522240"></a>

## UE::ShaderLibrary::Private::GetShaderAssetInfoFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 55 · prototype

```
FString UE::ShaderLibrary::Private::GetShaderAssetInfoFilename(const FString & BaseDir,const FString & LibraryName,FName Platform,ShaderCodeArchive::ESaveToDiskTarget Target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522241"></a>

## UE::ShaderLibrary::Private::GetShaderTypeInfoFilename

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 56 · prototype

```
FString UE::ShaderLibrary::Private::GetShaderTypeInfoFilename(const FString & BaseDir,const FString & LibraryName,FName Platform,ShaderCodeArchive::ESaveToDiskTarget Target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522242"></a>

## UE::ShaderLibrary::Private::GetShaderDebugFolder

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 57 · prototype

```
FString UE::ShaderLibrary::Private::GetShaderDebugFolder(const FString & BaseDir,const FString & LibraryName,FName Platform)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522227)

<a id="sym-1522243"></a>

## UE::ShaderLibrary::Private::GetShaderLibraryNameForChunk

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 60 · prototype

```
FString UE::ShaderLibrary::Private::GetShaderLibraryNameForChunk(FString const & BaseName,int32 ChunkId)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522228)

Комментарий исходника

```
Helper function shared between the cooker and runtime
```

<a id="sym-1522244"></a>

## UE::ShaderLibrary::Private::CreateShaderFileReader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 62 · prototype

```
FArchive * UE::ShaderLibrary::Private::CreateShaderFileReader(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522229)

<a id="sym-1522245"></a>

## UE::ShaderLibrary::Private::ShaderFindFiles

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 63 · prototype

```
void UE::ShaderLibrary::Private::ShaderFindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522230)

<a id="sym-1522246"></a>

## UE::ShaderLibrary::Private::ShaderFindFiles

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 64 · prototype

```
void UE::ShaderLibrary::Private::ShaderFindFiles(TArray<FString> & Result,const TCHAR * Filename,bool Files,bool Directories)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522231)

<a id="sym-1522247"></a>

## UE::ShaderLibrary::Private::IsRunningWithPakFile

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 66 · prototype

```
bool UE::ShaderLibrary::Private::IsRunningWithPakFile()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522232)

<a id="sym-1522248"></a>

## UE::ShaderLibrary::Private::IsRunningWithIoStore

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 67 · prototype

```
bool UE::ShaderLibrary::Private::IsRunningWithIoStore()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522233)

<a id="sym-1522249"></a>

## UE::ShaderLibrary::Private::IsRunningWithZenStore

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 68 · prototype

```
bool UE::ShaderLibrary::Private::IsRunningWithZenStore()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522234)

<a id="sym-1522250"></a>

## UE::ShaderLibrary::Private::ShouldLookForLooseCookedChunks

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderCodeLibraryUtilities.h, строка 69 · prototype

```
bool UE::ShaderLibrary::Private::ShouldLookForLooseCookedChunks()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522235)

<a id="sym-1522251"></a>

## FShaderLibraryInstance::Create

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 21 · function

```
FShaderLibraryInstance * FShaderLibraryInstance::Create(EShaderPlatform InShaderPlatform,const FString & ShaderCodeDir,FString const & InLibraryName,int32 InChunkId,bool bInRequireResolvedShaderMaps)
```

AST · строки 21–90

```
23 Объявляет — using namespace UE::ShaderLibrary::Private;
25 Вызывает LLM_SCOPE(ELLMTag::Shaders)
26 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(FName(*InLibraryName), FName("ShaderLibraryInstance"), FName(*TStringBuilder<520>(InPlace, ShaderCodeDir, TEXT("/"), InLibraryName)))
28 Объявляет — FRHIShaderLibraryRef Library;
29 Объявляет — FString ShaderCodeDirectory;
30 Если (RHISupportsNativeShaderLibraries(InShaderPlatform))
32   Записывает в Library значение RHICreateShaderLibrary(InShaderPlatform, ShaderCodeDir, InLibraryName)
33   Записывает в ShaderCodeDirectory значение ShaderCodeDir
36 Если (!Library && UE::ShaderLibrary::Private::IsRunningWithIoStore())
38   Записывает в Library значение FIoStoreShaderCodeArchive::Create(InShaderPlatform, InLibraryName, FIoDispatcher::Get())
39   Вызывает ShaderCodeDirectory.Empty()
43 Если (!Library && UE::ShaderLibrary::Private::ShouldLookForLooseCookedChunks())
45   Объявляет — const FName PlatformName = FDataDrivenShaderPlatformInfo::GetName(InShaderPlatform);
46   Объявляет — const FName ShaderFormatName = LegacyShaderPlatformToShaderFormat(InShaderPlatform);
47   Объявляет — FString ShaderFormatAndPlatform = ShaderFormatName.ToString() + TEXT("-") + PlatformName.ToString();
49   Объявляет — const FString DestFilePath = GetCodeArchiveFilename(ShaderCodeDir, InLibraryName, FName(ShaderFormatAndPlatform), ShaderCodeArchive::ESaveToDiskTarget::Staging);
50   Объявляет — TUniquePtr<FArchive> Ar(CreateShaderFileReader(*DestFilePath));
51   Если (Ar)
53     Если (FSerializedShaderArchive::SerializeHeaderVersion(*Ar))
55       Записывает в Library значение FShaderCodeArchive::Create(InShaderPlatform, *Ar, DestFilePath, ShaderCodeDir, InLibraryName)
56       Если (Library)
58         Записывает в ShaderCodeDirectory значение ShaderCodeDir
60         Объявляет — bool ShaderCodeLibrarySeparateLoadingCacheCommandLineOverride = FParse::Param(FCommandLine::Get(), TEXT("ShaderCodeLibrarySeparateLoadingCache"));
60         Операция — ;
61         Если (GShaderCodeLibrarySeparateLoadingCache || ShaderCodeLibrarySeparateLoadingCacheCommandLineOverride)
63           Объявляет — TArray<TArray<FString>> FilesToMakeUnique;
64           Вызывает FilesToMakeUnique.AddDefaulted(1)
65           Вызывает FilesToMakeUnique[0].Add(DestFilePath)
66           Вызывает FPlatformFileManager::Get().GetPlatformFile().MakeUniquePakFilesForTheseFiles(FilesToMakeUnique)
73 Если (!Library)
75   Возвращает nullptr
78 Объявляет — FShaderLibraryInstance* Instance = new FShaderLibraryInstance();
79 Записывает в Instance->Library значение Library
80 Записывает в Instance->ShaderCodeDirectory значение ShaderCodeDirectory
81 Записывает в Instance->ChunkId значение InChunkId
82 Записывает в Instance->bRequireResolvedShaderMaps значение bInRequireResolvedShaderMaps
84 Объявляет — const int32 NumResources = Library->GetNumShaderMaps();
85 Вызывает Instance->Resources.AddZeroed(NumResources)
87 Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, Instance->GetSizeBytes())
89 Возвращает Instance
```

<a id="sym-1522252"></a>

## FShaderLibraryInstance::~FShaderLibraryInstance

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 92 · function

```
FShaderLibraryInstance::~FShaderLibraryInstance()
```

AST · строки 92–131

```
95 Вызывает checkf(IsInGameThread(), TEXT("Shader library closure is expected to happen only on the game thread, at the \'top\' of the pipeline"))
96 Вызывает FlushRenderingCommands()
99 Перебор — for (FShaderMapResource_SharedCode* Resource : Resources)
101   Если (Resource)
103     Объявляет — const int32 NumRefs = Resource->GetNumRefs();
104     Если (NumRefs > 0)
107       Если (!FShaderCodeLibraryInternal::MoveShaderMapResourceOwnership(Resource))
109         Вызывает UE_LOGF(LogShaderLibrary, Warning, "Failed to move shadermap resource '%ls' (ShaderMapIndex=%d, Owner='%ls') to a new library instance, but its resource is still referenced (Refcount=%d).", *LexToString(Resource->GetShaderMapHash()), Resource->ShaderMapIndex, *Resource->GetOwnerName().ToString(), NumRefs)
115         Вызывает BeginReleaseResource(Resource)
118     Иначе
120       Вызывает BeginReleaseResource(Resource)
127 Вызывает FlushRenderingCommands()
129 Вызывает Library->Teardown()
130 Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, GetSizeBytes())
```

<a id="sym-1522253"></a>

## FShaderLibraryInstance::GetSizeBytes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 133 · function

```
uint32 FShaderLibraryInstance::GetSizeBytes()
```

AST · строки 133–142

```
135 Объявляет — uint32 ShaderBucketsSize = 0;
136 Цикл — for (int32 IdxBucket = 0, NumBuckets = UE_ARRAY_COUNT(RHIShaders); IdxBucket < NumBuckets; ++IdxBucket)
138   Объявляет — FRWScopeLock Locker(ShaderLocks[IdxBucket], SLT_ReadOnly);
139   Обновляет ShaderBucketsSize операцией += с RHIShaders[IdxBucket].GetAllocatedSize()
141 Возвращает sizeof(*this) + ShaderBucketsSize + Resources.GetAllocatedSize()
```

<a id="sym-1522254"></a>

## FShaderLibraryInstance::GetShaderMapsSizeBytes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 144 · function

```
uint32 FShaderLibraryInstance::GetShaderMapsSizeBytes()
```

AST · строки 144–156

```
146 Объявляет — uint32 ShaderMapsSize = 0;
147 Объявляет — FRWScopeLock Locker(ResourceLock, SLT_ReadOnly);
148 Перебор — for (FShaderMapResource_SharedCode* Resource : Resources)
150   Если (Resource)
152     Обновляет ShaderMapsSize операцией += с Resource->GetSizeBytes()
155 Возвращает ShaderMapsSize
```

<a id="sym-1522255"></a>

## FShaderLibraryInstance::GetNumShadersForShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 158 · function

```
int32 FShaderLibraryInstance::GetNumShadersForShaderMap(int32 ShaderMapIndex) const
```

Возвращает результат Library->GetNumShadersForShaderMap с аргументами ShaderMapIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Library->GetNumShadersForShaderMap(ShaderMapIndex)
```

<a id="sym-1522256"></a>

## FShaderLibraryInstance::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 163 · function

```
void FShaderLibraryInstance::PreloadShader(int32 ShaderIndex,FArchive * Ar)
```

AST · строки 163–176

```
165 Вызывает SCOPED_LOADTIMER(FShaderLibraryInstance_PreloadShader)
166 Объявляет — FGraphEventArray PreloadCompletionEvents;
167 Вызывает Library->PreloadShader(ShaderIndex, PreloadCompletionEvents)
168 Если (Ar && PreloadCompletionEvents.Num() > 0)
170   Объявляет — FExternalReadCallback ExternalReadCallback = [this, PreloadCompletionEvents = MoveTemp(PreloadCompletionEvents)](double ReaminingTime) { return this->OnExternalReadCallback(PreloadCompletionEvents, ReaminingTime); };
174   Вызывает Ar->AttachExternalReadDependency(ExternalReadCallback)
```

<a id="sym-1522257"></a>

## FShaderLibraryInstance::PreloadShader::__anon65ce01870102

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 171 · function

```
FShaderLibraryInstance::PreloadShader::__anon65ce01870102(double ReaminingTime)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this, PreloadCompletionEvents = MoveTemp(PreloadCompletionEvents)]
172 Возвращает this->OnExternalReadCallback(PreloadCompletionEvents, ReaminingTime)
```

<a id="sym-1522258"></a>

## FShaderLibraryInstance::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 178 · function

```
void FShaderLibraryInstance::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

AST · строки 178–198

```
180 Вызывает LLM_SCOPE(ELLMTag::Shaders)
181 Вызывает SCOPED_LOADTIMER(FShaderLibraryInstance_PreloadShader)
183 Объявляет — const int32 BucketIndex = ShaderIndex % NumShaderLocks;
186 Объявляет — FRWScopeLock Locker(ShaderLocks[BucketIndex], SLT_Write);
187 Объявляет — FCachedRHIShader& Shader = RHIShaders[BucketIndex].FindOrAdd(ShaderIndex, FCachedRHIShader());
188 Если (Shader.PreloadingState == EPreloadingState::NotPreloaded)
190   Вызывает Library->PreloadShader(ShaderIndex, OutCompletionEvents)
191   Записывает в Shader.PreloadingState значение EPreloadingState::Preloaded
193 Иначе
193   Если (Shader.PreloadingState == EPreloadingState::Preloaded)
196     Вызывает Library->IsPreloading(ShaderIndex, OutCompletionEvents)
```

<a id="sym-1522259"></a>

## FShaderLibraryInstance::ReleasePreloadedShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 200 · function

```
void FShaderLibraryInstance::ReleasePreloadedShader(int32 ShaderIndex)
```

AST · строки 200–204

```
202 Вызывает SCOPED_LOADTIMER(FShaderLibraryInstance_PreloadShader)
203 Вызывает Library->ReleasePreloadedShader(ShaderIndex)
```

<a id="sym-1522260"></a>

## FShaderLibraryInstance::GetResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 206 · function

```
TRefCountPtr<FShaderMapResource_SharedCode> FShaderLibraryInstance::GetResource(int32 ShaderMapIndex)
```

AST · строки 206–210

```
208 Объявляет — FRWScopeLock Locker(ResourceLock, SLT_ReadOnly);
209 Возвращает Resources[ShaderMapIndex]
```

<a id="sym-1522261"></a>

## FShaderLibraryInstance::IsShaderMapResourceResolved

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 212 · function

```
bool FShaderLibraryInstance::IsShaderMapResourceResolved(int32 ShaderMapIndex) const
```

AST · строки 212–217

```
216 Возвращает !bRequireResolvedShaderMaps || Library->IsShaderMapResolved(ShaderMapIndex)
```

<a id="sym-1522262"></a>

## FShaderLibraryInstance::AddResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 219 · function

```
TRefCountPtr<FShaderMapResource_SharedCode> FShaderLibraryInstance::AddResource(int32 ShaderMapIndex,FArchive * Ar)
```

AST · строки 219–259

```
221 Если (!IsShaderMapResourceResolved(ShaderMapIndex))
223   Возвращает nullptr
226 Объявляет — TRefCountPtr<FShaderMapResource_SharedCode> OutResource;
227 Объявляет — bool bPreload = false;
229 Объявляет — FRWScopeLock Locker(ResourceLock, SLT_Write);
230 Объявляет — FShaderMapResource_SharedCode* PrevResource = Resources[ShaderMapIndex];
231 Если (!PrevResource)
233   Записывает в Resources[ShaderMapIndex] значение new FShaderMapResource_SharedCode(this, ShaderMapIndex)
234   Записывает в OutResource значение Resources[ShaderMapIndex]
235   Записывает в bPreload значение !GRHILazyShaderCodeLoading && UE::ShaderLibrary::Private::GPreloadShaderMaps
237 Иначе
239   Записывает в OutResource значение PrevResource
243 Если (bPreload)
245   Вызывает SCOPED_LOADTIMER(FShaderLibraryInstance_PreloadShaderMap)
246   Объявляет — FGraphEventArray PreloadCompletionEvents;
247   Записывает в OutResource->bEntireShaderMapPreloaded значение Library->PreloadShaderMap(ShaderMapIndex, PreloadCompletionEvents)
248   Если (Ar && PreloadCompletionEvents.Num() > 0)
250     Объявляет — FExternalReadCallback ExternalReadCallback = [this, PreloadCompletionEvents = MoveTemp(PreloadCompletionEvents)](double ReaminingTime) { return this->OnExternalReadCallback(PreloadCompletionEvents, ReaminingTime); };
254     Вызывает Ar->AttachExternalReadDependency(ExternalReadCallback)
258 Возвращает OutResource
```

<a id="sym-1522263"></a>

## FShaderLibraryInstance::AddResource::__anon65ce01870202

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 251 · function

```
FShaderLibraryInstance::AddResource::__anon65ce01870202(double ReaminingTime)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [this, PreloadCompletionEvents = MoveTemp(PreloadCompletionEvents)]
252 Возвращает this->OnExternalReadCallback(PreloadCompletionEvents, ReaminingTime)
```

<a id="sym-1522264"></a>

## FShaderLibraryInstance::TryInsertResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 261 · function

```
bool FShaderLibraryInstance::TryInsertResource(FShaderMapResource_SharedCode * InResource)
```

AST · строки 261–288

```
263 Вызывает check(InResource)
264 Вызывает check(InResource->LibraryInstance == this)
268 Объявляет — FRWScopeLock Locker(ResourceLock, SLT_ReadOnly);
269 Вызывает check(InResource->ShaderMapIndex < Resources.Num())
270 Если (Resources[InResource->ShaderMapIndex] != nullptr)
272   Возвращает false
278 Объявляет — FRWScopeLock Locker(ResourceLock, SLT_Write);
280 Если (Resources[InResource->ShaderMapIndex] != nullptr)
282   Возвращает false
284 Записывает в Resources[InResource->ShaderMapIndex] значение InResource
287 Возвращает true
```

<a id="sym-1522265"></a>

## FShaderLibraryInstance::TryRemoveResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 290 · function

```
bool FShaderLibraryInstance::TryRemoveResource(FShaderMapResource_SharedCode * Resource,bool bForceRemoval)
```

AST · строки 290–307

```
292 Если (Resource->GetNumRefs() == 0 || bForceRemoval)
294   Объявляет — FRWScopeLock Locker(ResourceLock, SLT_Write);
297   Объявляет — const int32 ShaderMapIndex = Resource->ShaderMapIndex;
298   Если (Resources[ShaderMapIndex] == Resource)
300     Записывает в Resources[ShaderMapIndex] значение nullptr
301     Возвращает true
306 Возвращает false
```

<a id="sym-1522266"></a>

## FShaderLibraryInstance::GetOrCreateShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 309 · function

```
TRefCountPtr<FRHIShader> FShaderLibraryInstance::GetOrCreateShader(int32 ShaderIndex,bool bRequired)
```

AST · строки 309–359

```
311 Вызывает LLM_SCOPE(ELLMTag::Shaders)
313 Объявляет — const int32 BucketIndex = ShaderIndex % NumShaderLocks;
314 Объявляет — TRefCountPtr<FRHIShader> RHIShader;
316 Объявляет — FRWScopeLock Locker(ShaderLocks[BucketIndex], SLT_ReadOnly);
317 Объявляет — FCachedRHIShader* ShaderPtr = RHIShaders[BucketIndex].Find(ShaderIndex);
318 Если (ShaderPtr)
320   Записывает в RHIShader значение ShaderPtr->RHIShader
323 Если (!RHIShader)
327   Объявляет — FRWScopeLock Locker(ShaderLocks[BucketIndex], SLT_Write);
328   Объявляет — FCachedRHIShader& Shader = RHIShaders[BucketIndex].FindOrAdd(ShaderIndex, FCachedRHIShader());
329   Если (Shader.PreloadingState == EPreloadingState::NotPreloaded)
331     Записывает в Shader.PreloadingState значение EPreloadingState::CannotPreload
335   Записывает в RHIShader значение Library->CreateShader(ShaderIndex, bRequired)
337   Если (RHIShader)
339     Объявляет — FRWScopeLock Locker(ShaderLocks[BucketIndex], SLT_Write);
340     Объявляет — FCachedRHIShader& Shader = RHIShaders[BucketIndex].FindOrAdd(ShaderIndex, FCachedRHIShader());
341     Если (LIKELY(Shader.RHIShader == nullptr))
343       Записывает в Shader.RHIShader значение RHIShader
345       Если (Shader.PreloadingState == EPreloadingState::Preloaded)
347         Вызывает ReleasePreloadedShader(ShaderIndex)
348         Записывает в Shader.PreloadingState значение EPreloadingState::PreloadedAndCreated
351     Иначе
353       Записывает в RHIShader значение Shader.RHIShader
358 Возвращает RHIShader
```

<a id="sym-1522267"></a>

## FShaderLibraryInstance::ReleaseShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 361 · function

```
void FShaderLibraryInstance::ReleaseShader(int32 ShaderIndex)
```

AST · строки 361–379

```
363 Объявляет — const int32 BucketIndex = ShaderIndex % NumShaderLocks;
364 Объявляет — FRWScopeLock Locker(ShaderLocks[BucketIndex], SLT_Write);
365 Объявляет — FCachedRHIShader* ShaderPtr = RHIShaders[BucketIndex].Find(ShaderIndex);
366 Объявляет — FRHIShader* Shader = ShaderPtr ? ShaderPtr->RHIShader.GetReference() : nullptr;
367 Если (Shader)
372   Объявляет — const uint32 NumRefs = Shader->GetRefCount();
373   Вызывает check(NumRefs > 1u)
374   Если (NumRefs == 2u)
376     Вызывает RHIShaders[BucketIndex].Remove(ShaderIndex)
```

<a id="sym-1522268"></a>

## FShaderLibraryInstance::ReleasePreloadedShaderIfNecessary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 381 · function

```
void FShaderLibraryInstance::ReleasePreloadedShaderIfNecessary(int32 ShaderIndex)
```

AST · строки 381–393

```
383 Объявляет — const int32 BucketIndex = ShaderIndex % NumShaderLocks;
384 Объявляет — FRWScopeLock Locker(ShaderLocks[BucketIndex], SLT_Write);
385 Объявляет — FCachedRHIShader* ShaderPtr = RHIShaders[BucketIndex].Find(ShaderIndex);
386 Если (ShaderPtr && ShaderPtr->PreloadingState == EPreloadingState::Preloaded)
389   Вызывает check(!ShaderPtr->RHIShader.IsValid())
390   Вызывает Library->ReleasePreloadedShader(ShaderIndex)
391   Вызывает RHIShaders[BucketIndex].Remove(ShaderIndex)
```

<a id="sym-1522269"></a>

## FShaderLibraryInstance::ResolvePackageShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 395 · function

```
void FShaderLibraryInstance::ResolvePackageShaderMap(int32 ShaderMapIndex,FCoreDelegates::FIoChunkIdResolvedFunc IoChunkIdResolvedFunc) const
```

Передаёт управление Library->ResolveShaderMap с аргументами ShaderMapIndex, IoChunkIdResolvedFunc. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает Library->ResolveShaderMap(ShaderMapIndex, IoChunkIdResolvedFunc)
```

<a id="sym-1522270"></a>

## FShaderLibraryInstance::PreloadPackageShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 400 · function

```
void FShaderLibraryInstance::PreloadPackageShaderMap(int32 ShaderMapIndex,FCoreDelegates::FAttachShaderReadRequestFunc AttachShaderReadRequestFunc)
```

AST · строки 400–419

```
402 Если (!IsShaderMapResourceResolved(ShaderMapIndex))
404   Завершает вызов без значения
407 Объявляет — FRWScopeLock Locker(ResourceLock, SLT_Write);
408 Объявляет — FShaderMapResource_SharedCode*& Resource = Resources[ShaderMapIndex];
409 Если (!Resource)
411   Записывает в Resource значение new FShaderMapResource_SharedCode(this, ShaderMapIndex)
412   Если (UE::ShaderLibrary::Private::GPreloadShaderMaps)
414     Записывает в Resource->bEntireShaderMapPreloaded значение Library->PreloadShaderMap(ShaderMapIndex, AttachShaderReadRequestFunc)
416   Вызывает BeginInitResource(Resource)
418 Вызывает Resource->AddRef()
```

<a id="sym-1522271"></a>

## FShaderLibraryInstance::ReleasePreloadedPackageShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 421 · function

```
void FShaderLibraryInstance::ReleasePreloadedPackageShaderMap(int32 ShaderMapIndex)
```

AST · строки 421–433

```
423 Объявляет — FShaderMapResource_SharedCode* Resource = nullptr;
425 Объявляет — FRWScopeLock Locker(ResourceLock, SLT_Write);
426 Записывает в Resource значение Resources[ShaderMapIndex]
429 Если (Resource)
431   Вызывает Resource->Release()
```

<a id="sym-1522272"></a>

## FShaderLibraryInstance::HasContentFrom

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 435 · function

```
bool FShaderLibraryInstance::HasContentFrom(const FString & ShaderCodeDir,FString const & InLibraryName) const
```

AST · строки 435–444

```
437 Если (Library->GetName() == InLibraryName)
440   Возвращает ShaderCodeDirectory.IsEmpty() || (ShaderCodeDirectory == ShaderCodeDir)
443 Возвращает false
```

<a id="sym-1522273"></a>

## FShaderLibraryInstance::FShaderLibraryInstance

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 446 · function

```
FShaderLibraryInstance::FShaderLibraryInstance()
```

AST · строки 446–449

```
447 Пустое тело функции.
```

<a id="sym-1522274"></a>

## FShaderLibraryInstance::OnExternalReadCallback

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.cpp, строка 451 · function

```
bool FShaderLibraryInstance::OnExternalReadCallback(const FGraphEventArray & Events,double RemainingTime)
```

AST · строки 451–466

```
453 Если (Events.Num())
455   Если (RemainingTime < 0.0)
457     Перебор — for (const FGraphEventRef& Event : Events)
459       Если (!Event->IsComplete())
459         Возвращает false
461     Возвращает true
463   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Events)
465 Возвращает true
```

<a id="sym-1522275"></a>

## FShaderLibraryInstance::Create

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 22 · prototype

```
FShaderLibraryInstance * FShaderLibraryInstance::Create(EShaderPlatform InShaderPlatform,const FString & ShaderCodeDir,FString const & InLibraryName,int32 InChunkId,bool bInRequireResolvedShaderMaps=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522251)

<a id="sym-1522276"></a>

## FShaderLibraryInstance::~FShaderLibraryInstance

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 24 · prototype

```
FShaderLibraryInstance::~FShaderLibraryInstance()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522252)

<a id="sym-1522277"></a>

## FShaderLibraryInstance::GetPlatform

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 26 · function

```
EShaderPlatform FShaderLibraryInstance::GetPlatform() const
```

Возвращает результат Library->GetPlatform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Library->GetPlatform()
```

<a id="sym-1522278"></a>

## FShaderLibraryInstance::GetNumResources

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 27 · function

```
const int32 FShaderLibraryInstance::GetNumResources() const
```

Возвращает результат Resources.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает Resources.Num()
```

<a id="sym-1522279"></a>

## FShaderLibraryInstance::GetNumShaders

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 28 · function

```
const int32 FShaderLibraryInstance::GetNumShaders() const
```

Возвращает результат Library->GetNumShaders без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Library->GetNumShaders()
```

<a id="sym-1522280"></a>

## FShaderLibraryInstance::GetSizeBytes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 30 · prototype

```
uint32 FShaderLibraryInstance::GetSizeBytes()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522253)

<a id="sym-1522281"></a>

## FShaderLibraryInstance::GetShaderMapsSizeBytes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 32 · prototype

```
uint32 FShaderLibraryInstance::GetShaderMapsSizeBytes()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522254)

<a id="sym-1522282"></a>

## FShaderLibraryInstance::GetNumShadersForShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 34 · prototype

```
int32 FShaderLibraryInstance::GetNumShadersForShaderMap(int32 ShaderMapIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522255)

<a id="sym-1522283"></a>

## FShaderLibraryInstance::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 36 · prototype

```
void FShaderLibraryInstance::PreloadShader(int32 ShaderIndex,FArchive * Ar)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522256)

<a id="sym-1522284"></a>

## FShaderLibraryInstance::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 38 · prototype

```
void FShaderLibraryInstance::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522258)

<a id="sym-1522285"></a>

## FShaderLibraryInstance::ReleasePreloadedShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 40 · prototype

```
void FShaderLibraryInstance::ReleasePreloadedShader(int32 ShaderIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522259)

<a id="sym-1522286"></a>

## FShaderLibraryInstance::GetResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 42 · prototype

```
TRefCountPtr<FShaderMapResource_SharedCode> FShaderLibraryInstance::GetResource(int32 ShaderMapIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522260)

<a id="sym-1522287"></a>

## FShaderLibraryInstance::AddResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 44 · prototype

```
TRefCountPtr<FShaderMapResource_SharedCode> FShaderLibraryInstance::AddResource(int32 ShaderMapIndex,FArchive * Ar)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522262)

<a id="sym-1522288"></a>

## FShaderLibraryInstance::TryInsertResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 47 · prototype

```
bool FShaderLibraryInstance::TryInsertResource(FShaderMapResource_SharedCode * Resource)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522264)

Комментарий исходника

```
Tries to insert the specified shadermap resource into this library instance.
```

<a id="sym-1522289"></a>

## FShaderLibraryInstance::TryRemoveResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 49 · prototype

```
bool FShaderLibraryInstance::TryRemoveResource(FShaderMapResource_SharedCode * Resource,bool bForceRemoval=false)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522265)

<a id="sym-1522290"></a>

## FShaderLibraryInstance::GetOrCreateShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 51 · prototype

```
TRefCountPtr<FRHIShader> FShaderLibraryInstance::GetOrCreateShader(int32 ShaderIndex,bool bRequired=true)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522266)

<a id="sym-1522291"></a>

## FShaderLibraryInstance::ReleaseShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 53 · prototype

```
void FShaderLibraryInstance::ReleaseShader(int32 ShaderIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522267)

<a id="sym-1522292"></a>

## FShaderLibraryInstance::ReleasePreloadedShaderIfNecessary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 55 · prototype

```
void FShaderLibraryInstance::ReleasePreloadedShaderIfNecessary(int32 ShaderIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522268)

<a id="sym-1522293"></a>

## FShaderLibraryInstance::ResolvePackageShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 57 · prototype

```
void FShaderLibraryInstance::ResolvePackageShaderMap(int32 ShaderMapIndex,FCoreDelegates::FIoChunkIdResolvedFunc IoChunkIdResolvedFunc) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522269)

<a id="sym-1522294"></a>

## FShaderLibraryInstance::PreloadPackageShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 59 · prototype

```
void FShaderLibraryInstance::PreloadPackageShaderMap(int32 ShaderMapIndex,FCoreDelegates::FAttachShaderReadRequestFunc AttachShaderReadRequestFunc)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522270)

<a id="sym-1522295"></a>

## FShaderLibraryInstance::ReleasePreloadedPackageShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 61 · prototype

```
void FShaderLibraryInstance::ReleasePreloadedPackageShaderMap(int32 ShaderMapIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522271)

<a id="sym-1522296"></a>

## FShaderLibraryInstance::HasContentFrom

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 63 · prototype

```
bool FShaderLibraryInstance::HasContentFrom(const FString & ShaderCodeDir,FString const & InLibraryName) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522272)

<a id="sym-1522297"></a>

## FShaderLibraryInstance::GetChunkId

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 66 · function

```
int32 FShaderLibraryInstance::GetChunkId() const
```

AST · строки 66–66

```
66 Возвращает ChunkId
```

<a id="sym-1522298"></a>

## FShaderLibraryInstance::IsShaderMapResourceResolved

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 69 · prototype

```
bool FShaderLibraryInstance::IsShaderMapResourceResolved(int32 ShaderMapIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522261)

Комментарий исходника

```
Returns whether the specified shadermap in this library instance is considered resolved. Always true for shader libraries that represent non-IAD containers.
```

<a id="sym-1522299"></a>

## FShaderLibraryInstance::FShaderLibraryInstance

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 77 · prototype

```
FShaderLibraryInstance::FShaderLibraryInstance()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522273)

<a id="sym-1522300"></a>

## FShaderLibraryInstance::OnExternalReadCallback

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderLibraryInstance.h, строка 79 · prototype

```
bool FShaderLibraryInstance::OnExternalReadCallback(const FGraphEventArray & Events,double RemainingTime)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522274)

<a id="sym-1522301"></a>

## FShaderMapAssetAssociations::ReserveAssets

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapAssetAssociation.cpp, строка 7 · function

```
void FShaderMapAssetAssociations::ReserveAssets(int32 NumAssets)
```

AST · строки 7–11

```
9 Вызывает ShaderMapToAssets.Reserve(NumAssets)
10 Вызывает AssetToShaderMaps.Reserve(NumAssets)
```

<a id="sym-1522302"></a>

## FShaderMapAssetAssociations::FindOrAddAsset

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapAssetAssociation.cpp, строка 13 · function

```
FShaderMapAssetAssociations::FAssociatedAssetData & FShaderMapAssetAssociations::FindOrAddAsset(FName Asset,const FShaderHash & ShaderMap)
```

Границы Ctags · строки 13–25

```
15 Объявляет — FAssociatedAssetData& Result = AssetToShaderMaps.FindOrAdd(Asset);
16 Объявляет — FShaderMapAssetPaths& Assets = ShaderMapToAssets.FindOrAdd(ShaderMap);
17 Объявляет — bool bAlreadyExists = false;
18 Вызывает Assets.Add(Asset, &bAlreadyExists)
19 Если (!bAlreadyExists)
21   Вызывает Result.ShaderMaps.AddUnique(ShaderMap)
23 Вызывает check(AssetToShaderMaps.IsEmpty() == ShaderMapToAssets.IsEmpty())
24 Возвращает Result
```

<a id="sym-1522303"></a>

## FShaderMapAssetAssociations::RemoveAsset

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapAssetAssociation.cpp, строка 27 · function

```
void FShaderMapAssetAssociations::RemoveAsset(FName Asset)
```

AST · строки 27–46

```
29 Объявляет — FAssociatedAssetData Removed;
30 Если (AssetToShaderMaps.RemoveAndCopyValue(Asset, Removed))
32   Перебор — for (const FShaderHash& ShaderMap : Removed.ShaderMaps)
34     Объявляет — FShaderMapAssetPaths* AssetsUsingShader = ShaderMapToAssets.Find(ShaderMap);
35     Если (AssetsUsingShader)
37       Вызывает AssetsUsingShader->Remove(Asset)
38       Если (AssetsUsingShader->IsEmpty())
40         Вызывает ShaderMapToAssets.Remove(ShaderMap)
45 Вызывает check(AssetToShaderMaps.IsEmpty() == ShaderMapToAssets.IsEmpty())
```

<a id="sym-1522304"></a>

## FShaderMapAssetAssociations::SortForSaving

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapAssetAssociation.cpp, строка 48 · function

```
void FShaderMapAssetAssociations::SortForSaving()
```

AST · строки 48–59

```
50 Вызывает ShaderMapToAssets.KeySort( [](const FShaderHash& A, const FShaderHash& B) { return GetTypeHash(A) < GetTypeHash(B); })
55 Перебор — for (TPair<FShaderHash, FShaderMapAssetPaths>& Pair : ShaderMapToAssets)
57   Вызывает Pair.Value.Sort(FNameLexicalLess())
```

<a id="sym-1522305"></a>

## FShaderMapAssetAssociations::SortForSaving::__anond30666580102

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapAssetAssociation.cpp, строка 52 · function

```
FShaderMapAssetAssociations::SortForSaving::__anond30666580102(const FShaderHash& A, const FShaderHash& B)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает GetTypeHash(A) < GetTypeHash(B)
```

<a id="sym-1522306"></a>

## FShaderMapAssetAssociations::Append

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapAssetAssociation.cpp, строка 61 · function

```
void FShaderMapAssetAssociations::Append(const FShaderMapAssetAssociations & InOtherAssociation)
```

AST · строки 61–71

```
64 Перебор — for (const TPair<FName, FAssociatedAssetData>& AssetData : InOtherAssociation.ViewAssets())
66   Перебор — for (const FShaderHash& ShaderMapHash : AssetData.Value.ShaderMaps)
68     Вызывает this->FindOrAddAsset(AssetData.Key, ShaderMapHash)
```

<a id="sym-1522307"></a>

## FShaderMapResource_SharedCode::FShaderMapResource_SharedCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 17 · function

```
FShaderMapResource_SharedCode::FShaderMapResource_SharedCode(FShaderLibraryInstance * InLibraryInstance,int32 InShaderMapIndex)
```

AST · строки 17–39

```
18 Инициализирует — : FShaderMapResource(InLibraryInstance->GetPlatform(), InLibraryInstance->GetNumShadersForShaderMap(InShaderMapIndex)) , LibraryInstance(InLibraryInstance) , ShaderMapIndex(InShaderMapIndex) , bEntireShaderMapPreloaded(false)
23 Если (UE::ShaderLibrary::Private::GShaderMapResourceRef)
25   Объявляет — TArray<int32> ShaderGroupIndexes;
26   Объявляет — const int32 NumShaders = GetNumShaders();
27   Цикл — for (int32 i = 0; i < NumShaders; ++i)
29     Объявляет — const int32 LibraryShaderIndex = LibraryInstance->Library->GetShaderIndex(ShaderMapIndex, i);
30     Объявляет — const int32 ShaderGroupIndex = LibraryInstance->Library->GetGroupIndexForShader(LibraryShaderIndex);
31     Вызывает ShaderGroupIndexes.AddUnique(ShaderGroupIndex)
34   Перебор — for (int32 ShaderGroupIndex : ShaderGroupIndexes)
36     Вызывает LibraryInstance->Library->AddRefPreloadedShaderGroup(ShaderGroupIndex)
```

<a id="sym-1522308"></a>

## FShaderMapResource_SharedCode::~FShaderMapResource_SharedCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 41 · function

```
FShaderMapResource_SharedCode::~FShaderMapResource_SharedCode()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1522309"></a>

## FShaderMapResource_SharedCode::GetShaderHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 46 · function

```
FShaderHash FShaderMapResource_SharedCode::GetShaderHash(int32 ShaderIndex)
```

Возвращает результат LibraryInstance->Library->GetShaderHash с аргументами ShaderMapIndex, ShaderIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LibraryInstance->Library->GetShaderHash(ShaderMapIndex, ShaderIndex)
```

<a id="sym-1522310"></a>

## FShaderMapResource_SharedCode::CreateRHIShaderOrCrash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 51 · function

```
FRHIShader * FShaderMapResource_SharedCode::CreateRHIShaderOrCrash(int32 ShaderIndex,bool bRequired)
```

AST · строки 51–78

```
53 Вызывает SCOPED_LOADTIMER(FShaderMapResource_SharedCode_InitRHI)
55 Если (UNLIKELY(LibraryInstance == nullptr))
57   Если (bRequired)
59     Вызывает UE_LOGF(LogShaders, Fatal, "FShaderMapResource_SharedCode::CreateRHIShaderOrCrash: LibraryInstance is null")
61   Возвращает nullptr
64 Объявляет — const int32 LibraryShaderIndex = LibraryInstance->Library->GetShaderIndex(ShaderMapIndex, ShaderIndex);
65 Объявляет — TRefCountPtr<FRHIShader> CreatedShader = LibraryInstance->GetOrCreateShader(LibraryShaderIndex, bRequired);
66 Если (UNLIKELY(CreatedShader == nullptr))
68   Если (bRequired)
70     Вызывает UE_LOGF(LogShaders, Fatal, "FShaderMapResource_SharedCode::InitRHI is unable to create a shader")
73   Возвращает nullptr
76 Вызывает CreatedShader->AddRef()
77 Возвращает CreatedShader
```

<a id="sym-1522311"></a>

## FShaderMapResource_SharedCode::GetShaderSizeBytes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 80 · function

```
uint32 FShaderMapResource_SharedCode::GetShaderSizeBytes(int32 ShaderIndex) const
```

AST · строки 80–84

```
82 Объявляет — const int32 LibraryShaderIndex = LibraryInstance->Library->GetShaderIndex(ShaderMapIndex, ShaderIndex);
83 Возвращает LibraryInstance->Library->GetShaderSizeBytes(LibraryShaderIndex)
```

<a id="sym-1522312"></a>

## FShaderMapResource_SharedCode::GetShaderMapHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 86 · function

```
FShaderHash FShaderMapResource_SharedCode::GetShaderMapHash() const
```

Возвращает результат LibraryInstance->Library->GetShaderMapHash с аргументами ShaderMapIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает LibraryInstance->Library->GetShaderMapHash(ShaderMapIndex)
```

<a id="sym-1522313"></a>

## FShaderMapResource_SharedCode::IsResolved

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 91 · function

```
bool FShaderMapResource_SharedCode::IsResolved() const
```

AST · строки 91–94

```
93 Возвращает LibraryInstance && LibraryInstance->IsShaderMapResourceResolved(ShaderMapIndex)
```

<a id="sym-1522314"></a>

## FShaderMapResource_SharedCode::AssignToNewShaderLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 96 · function

```
void FShaderMapResource_SharedCode::AssignToNewShaderLibrary(FShaderLibraryInstance * NewLibraryInstance,int32 NewShaderMapIndex)
```

AST · строки 96–131

```
98 Объявляет — const int32 OldShaderMapIndex = this->ShaderMapIndex;
99 Объявляет — FShaderLibraryInstance* OldLibraryInstance = this->LibraryInstance;
101 Если (NewLibraryInstance == OldLibraryInstance)
103   Вызывает checkf(NewShaderMapIndex == OldShaderMapIndex, TEXT("Shader library assignment to shadermap resource is unchanged, but shadermap indices don't match: Old(%d) != New(%d)"), OldShaderMapIndex, NewShaderMapIndex)
104   Завершает вызов без значения
108 Вызывает ReleaseRHIShadersFromLibrary()
111 Вызывает OldLibraryInstance->TryRemoveResource(this, /*bForceRemoval:*/ true)
114 Записывает в this->LibraryInstance значение NewLibraryInstance
115 Записывает в this->ShaderMapIndex значение NewShaderMapIndex
119 Объявляет — const bool bIsResourceAttached = NewLibraryInstance->TryInsertResource(this);
121 Вызывает UE_LOGF(LogShaderLibrary, Verbose, "Moved shadermap '%ls' (Refcount=%d, Owner='%ls') from '%ls' (Index=%d) to '%ls' (Index=%d) with %hs resource" , *LexToString(this->GetShaderMapHash()) , this->GetNumRefs() , *this->GetOwnerName().ToString() , *OldLibraryInstance->Library->GetName() , OldShaderMapIndex , *NewLibraryInstance->Library->GetName() , NewShaderMapIndex , bIsResourceAttached ? "attached" : "detached" )
```

<a id="sym-1522315"></a>

## FShaderMapResource_SharedCode::ReleasePreloadedShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 133 · function

```
void FShaderMapResource_SharedCode::ReleasePreloadedShaderCode(int32 ShaderIndex)
```

AST · строки 133–142

```
135 Вызывает SCOPED_LOADTIMER(FShaderMapResource_SharedCode_InitRHI)
137 Если (bEntireShaderMapPreloaded)
139   Объявляет — const int32 LibraryShaderIndex = LibraryInstance->Library->GetShaderIndex(ShaderMapIndex, ShaderIndex);
140   Вызывает LibraryInstance->Library->ReleasePreloadedShader(LibraryShaderIndex)
```

<a id="sym-1522316"></a>

## FShaderMapResource_SharedCode::GetLibraryShaderIndex

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 144 · function

```
int32 FShaderMapResource_SharedCode::GetLibraryShaderIndex(int32 ShaderIndex) const
```

Возвращает результат LibraryInstance->Library->GetShaderIndex с аргументами ShaderMapIndex, ShaderIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает LibraryInstance->Library->GetShaderIndex(ShaderMapIndex, ShaderIndex)
```

<a id="sym-1522317"></a>

## FShaderMapResource_SharedCode::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 149 · function

```
void FShaderMapResource_SharedCode::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

AST · строки 149–159

```
152 Если (bEntireShaderMapPreloaded || HasShader(ShaderIndex))
154   Завершает вызов без значения
157 Объявляет — const int32 LibraryShaderIndex = LibraryInstance->Library->GetShaderIndex(ShaderMapIndex, ShaderIndex);
158 Вызывает LibraryInstance->PreloadShader(LibraryShaderIndex, OutCompletionEvents)
```

<a id="sym-1522318"></a>

## FShaderMapResource_SharedCode::PreloadShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 161 · function

```
void FShaderMapResource_SharedCode::PreloadShaderMap(FGraphEventArray & OutCompletionEvents)
```

AST · строки 161–170

```
163 Объявляет — TArray<int32> ShaderIndices;
164 Вызывает LibraryInstance->Library->GetAllShaderIndices(ShaderMapIndex, ShaderIndices)
166 Перебор — for (int32 ShaderIndex : ShaderIndices)
168   Вызывает LibraryInstance->PreloadShader(ShaderIndex, OutCompletionEvents)
```

<a id="sym-1522319"></a>

## FShaderMapResource_SharedCode::ReleaseRHIShadersFromLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 172 · function

```
void FShaderMapResource_SharedCode::ReleaseRHIShadersFromLibrary()
```

AST · строки 172–216

```
174 Если (LibraryInstance && ensureMsgf(LibraryInstance->Library, TEXT("LibraryInstance->Library pointer is expected to be valid as long as library's FShaderMapResource are alive.")))
176   Объявляет — const int32 NumShaders = GetNumShaders();
177   Объявляет — TArray<int32> ShaderGroupIndexes;
179   Цикл — for (int32 i = 0; i < NumShaders; ++i)
181     Объявляет — const int32 LibraryShaderIndex = LibraryInstance->Library->GetShaderIndex(ShaderMapIndex, i);
182     Если (HasShader(i))
184       Вызывает LibraryInstance->ReleaseShader(LibraryShaderIndex)
186     Иначе
186       Если (bEntireShaderMapPreloaded)
189         Вызывает LibraryInstance->Library->ReleasePreloadedShader(LibraryShaderIndex)
191       Иначе
194         Вызывает LibraryInstance->ReleasePreloadedShaderIfNecessary(LibraryShaderIndex)
197     Если (UE::ShaderLibrary::Private::GShaderMapResourceRef)
199       Объявляет — const int32 ShaderGroupIndex = LibraryInstance->Library->GetGroupIndexForShader(LibraryShaderIndex);
200       Вызывает ShaderGroupIndexes.AddUnique(ShaderGroupIndex)
204   Если (UE::ShaderLibrary::Private::GShaderMapResourceRef)
206     Перебор — for (int32 ShaderGroupIndex : ShaderGroupIndexes)
208       Вызывает LibraryInstance->Library->ReleasePreloadedShaderGroup(ShaderGroupIndex)
213 Записывает в bEntireShaderMapPreloaded значение false
215 Вызывает FShaderMapResource::ReleaseRHI()
```

<a id="sym-1522320"></a>

## FShaderMapResource_SharedCode::ReleaseRHI

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 218 · function

```
void FShaderMapResource_SharedCode::ReleaseRHI()
```

AST · строки 218–240

```
220 Вызывает ReleaseRHIShadersFromLibrary()
222 Если (GetNumRefs() > 0)
225   Вызывает ensureMsgf(false, TEXT("FShaderMapResource_SharedCode::ReleaseRHI is still referenced (Refcount=%d, Owner='%s')"), GetNumRefs(), *GetOwnerName().ToString())
226   Вызывает UE_LOGF(LogShaderLibrary, Warning, "FShaderMapResource_SharedCode::ReleaseRHI is still referenced (Refcount=%d, ShaderMapHash='%ls', ShaderMapIndex=%d, Library='%ls', Owner='%ls')" , GetNumRefs() , LibraryInstance ? *LexToString(GetShaderMapHash()) : TEXT("<Null>") , ShaderMapIndex , LibraryInstance ? *LibraryInstance->Library->GetName() : TEXT("<Null>") , *GetOwnerName().ToString() )
235   Вызывает OnSharedShaderMapResourceExplicitRelease.ExecuteIfBound(this)
239 Записывает в LibraryInstance значение nullptr
```

<a id="sym-1522321"></a>

## FShaderMapResource_SharedCode::TryRelease

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 242 · function

```
bool FShaderMapResource_SharedCode::TryRelease()
```

AST · строки 242–250

```
244 Если (LibraryInstance && LibraryInstance->TryRemoveResource(this))
246   Возвращает true
249 Возвращает false
```

<a id="sym-1522322"></a>

## FShaderMapResource_SharedCode::GetFriendlyName

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 252 · function

```
FString FShaderMapResource_SharedCode::GetFriendlyName() const
```

Возвращает результат LibraryInstance->Library->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает LibraryInstance->Library->GetName()
```

<a id="sym-1522323"></a>

## FShaderMapResource_SharedCode::GetGroupIndexForShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 257 · function

```
int32 FShaderMapResource_SharedCode::GetGroupIndexForShader(int32 ShaderIndex) const
```

AST · строки 257–262

```
259 Объявляет — const int32 LibraryShaderIndex = LibraryInstance->Library->GetShaderIndex(ShaderMapIndex, ShaderIndex);
260 Объявляет — const int32 ShaderGroupIndex = LibraryInstance->Library->GetGroupIndexForShader(LibraryShaderIndex);
261 Возвращает ShaderGroupIndex
```

<a id="sym-1522324"></a>

## FShaderMapResource_SharedCode::GetLibraryId

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.cpp, строка 264 · function

```
int32 FShaderMapResource_SharedCode::GetLibraryId() const
```

Возвращает результат LibraryInstance->Library->GetLibraryId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает LibraryInstance->Library->GetLibraryId()
```

<a id="sym-1522325"></a>

## FShaderMapResource_SharedCode::ReleaseRHIShadersFromLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 13 · prototype

```
void FShaderMapResource_SharedCode::ReleaseRHIShadersFromLibrary()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522319)

<a id="sym-1522326"></a>

## FShaderMapResource_SharedCode::FShaderMapResource_SharedCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 16 · prototype

```
FShaderMapResource_SharedCode::FShaderMapResource_SharedCode(class FShaderLibraryInstance * InLibraryInstance,int32 InShaderMapIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522307)

<a id="sym-1522327"></a>

## FShaderMapResource_SharedCode::~FShaderMapResource_SharedCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 17 · prototype

```
FShaderMapResource_SharedCode::~FShaderMapResource_SharedCode()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522308)

<a id="sym-1522328"></a>

## FShaderMapResource_SharedCode::ReleaseResource

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 20 · function

```
void FShaderMapResource_SharedCode::ReleaseResource()
```

AST · строки 20–24

```
22 Вызывает FShaderMapResource::ReleaseResource()
23 Вызывает ensureMsgf(!bEntireShaderMapPreloaded && !LibraryInstance, TEXT("FShaderMapResource_SharedCode::ReleaseRHI() was not called on a shadermap resource owned by %s"), *GetOwnerName().ToString())
```

<a id="sym-1522329"></a>

## FShaderMapResource_SharedCode::ReleaseRHI

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 25 · prototype

```
void FShaderMapResource_SharedCode::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522320)

<a id="sym-1522330"></a>

## FShaderMapResource_SharedCode::GetShaderHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 28 · prototype

```
FShaderHash FShaderMapResource_SharedCode::GetShaderHash(int32 ShaderIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522309)

Комментарий исходника

```
FShaderMapResource interface
```

<a id="sym-1522331"></a>

## FShaderMapResource_SharedCode::CreateRHIShaderOrCrash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 29 · prototype

```
FRHIShader * FShaderMapResource_SharedCode::CreateRHIShaderOrCrash(int32 ShaderIndex,bool bRequired)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522310)

<a id="sym-1522332"></a>

## FShaderMapResource_SharedCode::ReleasePreloadedShaderCode

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 30 · prototype

```
void FShaderMapResource_SharedCode::ReleasePreloadedShaderCode(int32 ShaderIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522315)

<a id="sym-1522333"></a>

## FShaderMapResource_SharedCode::PreloadShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 31 · prototype

```
void FShaderMapResource_SharedCode::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522317)

<a id="sym-1522334"></a>

## FShaderMapResource_SharedCode::PreloadShaderMap

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 32 · prototype

```
void FShaderMapResource_SharedCode::PreloadShaderMap(FGraphEventArray & OutCompletionEvents)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522318)

<a id="sym-1522335"></a>

## FShaderMapResource_SharedCode::TryRelease

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 33 · prototype

```
bool FShaderMapResource_SharedCode::TryRelease()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522321)

<a id="sym-1522336"></a>

## FShaderMapResource_SharedCode::GetSizeBytes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 34 · function

```
uint32 FShaderMapResource_SharedCode::GetSizeBytes() const
```

AST · строки 34–34

```
34 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1522337"></a>

## FShaderMapResource_SharedCode::GetFriendlyName

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 35 · prototype

```
FString FShaderMapResource_SharedCode::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522322)

<a id="sym-1522338"></a>

## FShaderMapResource_SharedCode::GetGroupIndexForShader

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 36 · prototype

```
int32 FShaderMapResource_SharedCode::GetGroupIndexForShader(int32 ShaderIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522323)

<a id="sym-1522339"></a>

## FShaderMapResource_SharedCode::GetLibraryId

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 37 · prototype

```
int32 FShaderMapResource_SharedCode::GetLibraryId() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522324)

<a id="sym-1522340"></a>

## FShaderMapResource_SharedCode::GetLibraryShaderIndex

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 38 · prototype

```
int32 FShaderMapResource_SharedCode::GetLibraryShaderIndex(int32 ShaderIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522316)

<a id="sym-1522341"></a>

## FShaderMapResource_SharedCode::GetShaderSizeBytes

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 39 · prototype

```
uint32 FShaderMapResource_SharedCode::GetShaderSizeBytes(int32 ShaderIndex) const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522311)

<a id="sym-1522342"></a>

## FShaderMapResource_SharedCode::GetShaderMapHash

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 40 · prototype

```
FShaderHash FShaderMapResource_SharedCode::GetShaderMapHash() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522312)

<a id="sym-1522343"></a>

## FShaderMapResource_SharedCode::IsResolved

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 41 · prototype

```
bool FShaderMapResource_SharedCode::IsResolved() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522313)

<a id="sym-1522344"></a>

## FShaderMapResource_SharedCode::AssignToNewShaderLibrary

Source/Runtime/RenderCore/Private/ShaderLibrary/ShaderMapResourceSharedCode.h, строка 44 · prototype

```
void FShaderMapResource_SharedCode::AssignToNewShaderLibrary(FShaderLibraryInstance * NewLibraryInstance,int32 NewShaderMapIndex)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522314)

Комментарий исходника

```
Assigns this resource to the new shader library with its new shadermap index. See FShaderLibrariesCollection::MoveShaderMapResourceOwnership().
```

<a id="sym-1522345"></a>

## GetCurrentShaderPermutationFlags

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 22 · function

```
EShaderPermutationFlags GetCurrentShaderPermutationFlags()
```

AST · строки 22–27

```
24 Объявляет — FPlatformTypeLayoutParameters LayoutParams;
25 Вызывает LayoutParams.InitializeForCurrent()
26 Возвращает GetShaderPermutationFlags(LayoutParams)
```

<a id="sym-1522346"></a>

## __anon060c1a800102

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 48 · function

```
__anon060c1a800102(const TArray<FString>& Params, FOutputDevice& Out)
```

Лямбда AST · строки 48–83

```
47 Захват лямбды — []
49 Ветка препроцессора — #if !UE_BUILD_SHIPPING
50   Если (!CVarEnableShaderMapTracking.GetValueOnGameThread())
52     Вызывает UE_LOGF(LogShaders, Warning, "Enable r.TrackShaderMaps in ini config to enable the functionality")
53     Завершает вызов без значения
55   Вызывает Out.Logf(TEXT("FriendlyName,OwnerName,ShaderMapHash,VertexFactoryName,ShaderTypeName,ShaderPermutation,UncompressedSizeKb,Hash,UsedForRenderingRHIPtr"))
56   Объявляет — FScopeLock SMAccess(&GAllShaderMapsGuard);
57   Перебор — for (FShaderMapBase* ShaderMap : GAllShaderMaps)
59     Объявляет — TStringBuilder<FShaderHash::GetStringLen()+1> ShaderMapHash;
60     Если (ShaderMap->GetResource())
62       Операция — ShaderMapHash << ShaderMap->GetResource()->GetShaderMapHash()
65     Объявляет — FShaderListReport Report;
66     Вызывает Report.BindLambda( [&Out, &ShaderMapHash]( const TCHAR* FriendlyName, const TCHAR* OwnerName, const TCHAR* VertexFactory, const TCHAR* ShaderType, uint32 Permutation, uint32 Bytes, const TCHAR* Hash, void* Ptr) { Out.Logf(TEXT("%s,%s,%s,%s,%s,%d,%.2f,%s,%p"), FriendlyName, OwnerName, ShaderMapHash.ToString(), VertexFactory, ShaderType, Permutation, Bytes / 1024.f, Hash, Ptr); } )
80     Вызывает ShaderMap->DumpShaderList(Report)
```

<a id="sym-1522347"></a>

## __anon060c1a800102::__anon060c1a800202

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 76 · function

```
__anon060c1a800102::__anon060c1a800202( const TCHAR* FriendlyName, const TCHAR* OwnerName, const TCHAR* VertexFactory, const TCHAR* ShaderType, uint32 Permutation, uint32 Bytes, const TCHAR* Hash, void* Ptr)
```

Лямбда AST · строки 76–78

```
67 Захват лямбды — [&Out, &ShaderMapHash]
77 Вызывает Out.Logf(TEXT("%s,%s,%s,%s,%s,%d,%.2f,%s,%p"), FriendlyName, OwnerName, ShaderMapHash.ToString(), VertexFactory, ShaderType, Permutation, Bytes / 1024.f, Hash, Ptr)
```

<a id="sym-1522348"></a>

## __anon060c1a800302

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 90 · function

```
__anon060c1a800302(const TArray<FString>& Params, FOutputDevice& Out)
```

Лямбда AST · строки 90–139

```
89 Захват лямбды — []
91 Если (!CVarEnableShaderMapTracking.GetValueOnGameThread())
93   Вызывает UE_LOGF(LogShaders, Warning, "Enable r.TrackShaderMaps in ini config to enable the functionality")
94   Завершает вызов без значения
96 Вызывает Out.Logf(TEXT("ShaderMapName,OwnerName,NumShaders,NumPipelines,SizeKb,bUsedForRendering"))
97 Объявляет — FScopeLock SMAccess(&GAllShaderMapsGuard);
98 Перебор — for (FShaderMapBase* ShaderMap : GAllShaderMaps)
100   Объявляет — FString FriendlyName = "Unknown";
101   Объявляет — FString OwnerName = "Unknown";
102   Объявляет — uint32 CodeSize = ShaderMap->GetFrozenContentSize();
103   Объявляет — bool bUseForRendering = false;
105   Если (const FShaderMapResource* Resource = ShaderMap->GetResource())
107     Записывает в FriendlyName значение Resource->GetFriendlyName()
108     Записывает в OwnerName значение Resource->GetOwnerName().ToString()
109     Обновляет CodeSize операцией += с Resource->GetSizeBytes()
110     Записывает в bUseForRendering значение Resource->ContainsAtLeastOneRHIShaderCreated()
113   Объявляет — TMap<FHashedName, TShaderRef<FShader>> Shaders;
114   Объявляет — TArray<FShaderPipelineRef> Pipelines;
115   Если (ShaderMap->GetContent())
117     Вызывает ShaderMap->GetShaderList(Shaders)
118     Вызывает ShaderMap->GetShaderPipelineList(Pipelines)
122   Если (CodeSize == 0)
124     Перебор — for (auto& [Hash, Shader] : Shaders)
126       Обновляет CodeSize операцией += с Shader->GetCodeSize()
130   Вызывает Out.Logf(TEXT("%s,%s,%d,%d,%.3f,%s"), *FriendlyName, *OwnerName, Shaders.Num(), Pipelines.Num(), CodeSize / 1024.f, bUseForRendering ? TEXT("YES") : TEXT("NO") )
```

<a id="sym-1522349"></a>

## FShaderMapBase::FShaderMapBase

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 142 · function

```
FShaderMapBase::FShaderMapBase()
```

AST · строки 142–156

```
143 Инициализирует — : PointerTable(nullptr) , NumFrozenShaders(0u)
146 Записывает в PermutationFlags значение GetCurrentShaderPermutationFlags()
148 Ветка препроцессора — #if ALLOW_SHADERMAP_TRACKING
149   Если (CVarEnableShaderMapTracking.GetValueOnAnyThread())
151     Вызывает LLM_SCOPE_BYNAME(TEXT("Debug/ShaderMapsTracking"))
152     Объявляет — FScopeLock SMAccess(&GAllShaderMapsGuard);
153     Вызывает GAllShaderMaps.Add(this)
```

<a id="sym-1522350"></a>

## FShaderMapBase::~FShaderMapBase

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 158 · function

```
FShaderMapBase::~FShaderMapBase()
```

AST · строки 158–173

```
160 Вызывает DestroyContent()
161 Если (PointerTable)
163   Операция — delete PointerTable
166 Ветка препроцессора — #if ALLOW_SHADERMAP_TRACKING
167   Если (CVarEnableShaderMapTracking.GetValueOnAnyThread())
169     Объявляет — FScopeLock SMAccess(&GAllShaderMapsGuard);
170     Вызывает GAllShaderMaps.RemoveSingleSwap(this, EAllowShrinking::No)
```

<a id="sym-1522351"></a>

## FShaderMapBase::GetResourceCode

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 175 · function

```
FShaderMapResourceCode * FShaderMapBase::GetResourceCode()
```

AST · строки 175–182

```
177 Если (!Code)
179   Записывает в Code значение new FShaderMapResourceCode()
181 Возвращает Code
```

<a id="sym-1522352"></a>

## FShaderMapBase::AssignContent

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 184 · function

```
void FShaderMapBase::AssignContent(TMemoryImageObject<FShaderMapContent> InContent)
```

AST · строки 184–195

```
186 Вызывает check(!Content.Object)
187 Вызывает check(!PointerTable)
188 Объявляет — const FTypeLayoutDesc& ExpectedTypeDesc = GetContentTypeDesc();
189 Вызывает checkf(*InContent.TypeDesc == ExpectedTypeDesc, TEXT("FShaderMapBase expected content of type %s, got %s"), ExpectedTypeDesc.Name, InContent.TypeDesc->Name)
191 Записывает в Content значение InContent
192 Записывает в PointerTable значение CreatePointerTable()
194 Вызывает PostFinalizeContent()
```

<a id="sym-1522353"></a>

## FShaderMapBase::AssignCopy

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 197 · function

```
void FShaderMapBase::AssignCopy(const FShaderMapBase & Source)
```

AST · строки 197–231

```
199 Вызывает check(!PointerTable)
200 Вызывает check(!Code)
201 Вызывает check(Source.Content.Object)
203 Если (Source.Content.FrozenSize == 0u)
205   Записывает в PointerTable значение CreatePointerTable()
206   Записывает в Content значение TMemoryImageObject<FShaderMapContent>(FreezeMemoryImageObject(Source.Content.Object, *Source.Content.TypeDesc, PointerTable))
208 Иначе
210   Записывает в PointerTable значение Source.PointerTable->Clone()
211   Записывает в Content.TypeDesc значение Source.Content.TypeDesc
212   Записывает в Content.FrozenSize значение Source.Content.FrozenSize
213   Записывает в Content.Object значение static_cast<FShaderMapContent*>(FMemory::Malloc(Content.FrozenSize))
214   Вызывает FMemory::Memcpy(Content.Object, Source.Content.Object, Content.FrozenSize)
217 Записывает в NumFrozenShaders значение Content.Object->GetNumShaders()
218 Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderMemory, Content.FrozenSize)
219 Вызывает INC_DWORD_STAT_BY(STAT_Shaders_NumShadersLoaded, NumFrozenShaders)
221 Ветка препроцессора — #if CSV_PROFILER_STATS
222   Объявляет — static TCsvPersistentCustomStat<float>* CsvStatShaderMemoryMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("ShaderMemoryMB"), CSV_CATEGORY_INDEX(Shaders));
223   Объявляет — static TCsvPersistentCustomStat<int>* CsvStatNumShadersLoaded = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersLoaded"), CSV_CATEGORY_INDEX(Shaders));
225   Вызывает CsvStatShaderMemoryMB->Add(float(Content.FrozenSize) / (1024.0f * 1024.f))
226   Вызывает CsvStatNumShadersLoaded->Add(NumFrozenShaders)
229 Записывает в Code значение new FShaderMapResourceCode(*Source.Code)
230 Вызывает InitResource()
```

<a id="sym-1522354"></a>

## FShaderMapBase::InitResource

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 233 · function

```
void FShaderMapBase::InitResource()
```

AST · строки 233–243

```
235 Вызывает Resource.SafeRelease()
236 Если (Code)
238   Вызывает Code->Finalize()
239   Записывает в Resource значение new FShaderMapResource_InlineCode(GetShaderPlatform(), Code)
240   Вызывает BeginInitResource(Resource)
242 Вызывает PostFinalizeContent()
```

<a id="sym-1522355"></a>

## FShaderMapBase::FinalizeContent

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 245 · function

```
void FShaderMapBase::FinalizeContent()
```

AST · строки 245–262

```
247 Если (Content.Freeze(PointerTable))
249   Записывает в NumFrozenShaders значение Content.Object->GetNumShaders()
250   Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderMemory, Content.FrozenSize)
251   Вызывает INC_DWORD_STAT_BY(STAT_Shaders_NumShadersLoaded, NumFrozenShaders)
253   Ветка препроцессора — #if CSV_PROFILER_STATS
254     Объявляет — static TCsvPersistentCustomStat<float>* CsvStatShaderMemoryMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("ShaderMemoryMB"), CSV_CATEGORY_INDEX(Shaders));
255     Объявляет — static TCsvPersistentCustomStat<int>* CsvStatNumShadersLoaded = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersLoaded"), CSV_CATEGORY_INDEX(Shaders));
257     Вызывает CsvStatShaderMemoryMB->Add(float(Content.FrozenSize) / (1024.0f * 1024.f))
258     Вызывает CsvStatNumShadersLoaded->Add(NumFrozenShaders)
261 Вызывает InitResource()
```

<a id="sym-1522356"></a>

## FShaderMapBase::UnfreezeContent

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 264 · function

```
void FShaderMapBase::UnfreezeContent()
```

AST · строки 264–279

```
266 Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderMemory, Content.FrozenSize)
267 Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_NumShadersLoaded, NumFrozenShaders)
269 Ветка препроцессора — #if CSV_PROFILER_STATS
270   Объявляет — static TCsvPersistentCustomStat<float>* CsvStatShaderMemoryMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("ShaderMemoryMB"), CSV_CATEGORY_INDEX(Shaders));
271   Объявляет — static TCsvPersistentCustomStat<int>* CsvStatNumShadersLoaded = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersLoaded"), CSV_CATEGORY_INDEX(Shaders));
273   Вызывает CsvStatShaderMemoryMB->Sub(float(Content.FrozenSize) / (1024.0f * 1024.f))
274   Вызывает CsvStatNumShadersLoaded->Sub(NumFrozenShaders)
277 Вызывает Content.Unfreeze(PointerTable)
278 Записывает в NumFrozenShaders значение 0u
```

<a id="sym-1522357"></a>

## FShaderMapBase::Serialize

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 283 · function

```
bool FShaderMapBase::Serialize(FShaderSerializeContext & Ctx)
```

AST с фрагментами · строки 283–428

```
285 Объявляет — FArchive& Ar = Ctx.GetMainArchive();
286 Вызывает LLM_SCOPE(ELLMTag::Shaders)
287 Объявляет — EShaderPlatform ShaderPlatform = EShaderPlatform::SP_NumPlatforms;
288 Если (Ar.IsSaving())
290   Вызывает check(Content.Object)
291   Вызывает Content.Object->Validate(*this)
294   Объявляет — TUniquePtr<FShaderMapPointerTable> SavePointerTable(CreatePointerTable());
296   Объявляет — FMemoryImage MemoryImage;
297   Записывает в MemoryImage.PrevPointerTable значение PointerTable
298   Записывает в MemoryImage.PointerTable значение SavePointerTable.Get()
299   Вызывает MemoryImage.TargetLayoutParameters.InitializeForArchive(Ar)
301   Объявляет — FMemoryImageWriter Writer(MemoryImage);
302   Вызывает Writer.WriteRootObject(Content.Object, *Content.TypeDesc)
304   Объявляет — FMemoryImageResult MemoryImageResult;
305   Вызывает MemoryImage.Flatten(MemoryImageResult, true)
307   Вызывает MemoryImageResult.SaveToArchive(Ar)
310   Объявляет — bool bShareCode = false;
311   Ветка препроцессора — #if WITH_EDITOR
312     Записывает в bShareCode значение FShaderLibraryCooker::IsShaderLibraryEnabled() && Ar.IsCooking()
314   Операция — Ar << bShareCode
315   Ветка препроцессора — #if WITH_EDITOR
319     Записывает в ShaderPlatform значение GetShaderPlatform()
320     Объявляет — FName ShaderPlatformName = FDataDrivenShaderPlatformInfo::GetName(ShaderPlatform);
321     Операция — Ar << ShaderPlatformName
323     Если (bShareCode)
325       Объявляет — FShaderHash ResourceHash = Code->ResourceHash;
326       Операция — Ar << ResourceHash
327       Вызывает FShaderLibraryCooker::AddShaderCode(ShaderPlatform, Code, GetAssociatedAssets())
329     Фрагмент с неоднозначным синтаксисом — else
332   Вызывает Code->Serialize(Ctx)
335 Иначе
337   Вызывает check(!PointerTable)
338   Записывает в PointerTable значение CreatePointerTable()
340   Объявляет — FPlatformTypeLayoutParameters LayoutParameters;
341   Объявляет — FMemoryImageObject LoadedContent = FMemoryImageResult::LoadFromArchive(Ar, GetContentTypeDesc(), PointerTable, LayoutParameters);
342   Записывает в PermutationFlags значение GetShaderPermutationFlags(LayoutParameters)
344   Объявляет — bool bShareCode = false;
345   Операция — Ar << bShareCode
347   Объявляет — FName ShaderPlatformName;
348   Операция — Ar << ShaderPlatformName
350   Записывает в ShaderPlatform значение FDataDrivenShaderPlatformInfo::GetShaderPlatformFromName(ShaderPlatformName)
352   Если (bShareCode)
354     Объявляет — FShaderHash ResourceHash;
355     Операция — Ar << ResourceHash
356     Записывает в Resource значение FShaderCodeLibrary::LoadResource(ResourceHash, &Ar)
357     Если (!Resource)
361       Если (FApp::CanEverRender() && ShaderPlatform == GMaxRHIShaderPlatform)
363         Вызывает UE_LOGF(LogShaders, Error, "Missing shader resource for hash '%ls' for shader platform '%ls' in the shader library while serializing asset %ls", *ResourceHash.ToString(), *LexToString(ShaderPlatform), *Ctx.SerializingAsset.ToString())
369   Иначе
371     Записывает в Code значение new FShaderMapResourceCode()
372     Вызывает Code->Serialize(Ctx)
373     Записывает в Resource значение new FShaderMapResource_InlineCode(ShaderPlatform, Code)
376   Если (LoadedContent.Object && Resource)
378     Записывает в Content значение TMemoryImageObject<FShaderMapContent>(LoadedContent)
381     Если (Content.FrozenSize == 0u)
383       Вызывает Content.Freeze(PointerTable)
385     Вызывает PostFinalizeContent()
387     Записывает в NumFrozenShaders значение Content.Object->GetNumShaders()
388     Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderMemory, Content.FrozenSize)
389     Вызывает INC_DWORD_STAT_BY(STAT_Shaders_NumShadersLoaded, NumFrozenShaders)
391     Ветка препроцессора — #if CSV_PROFILER_STATS
392       Объявляет — static TCsvPersistentCustomStat<float>* CsvStatShaderMemoryMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("ShaderMemoryMB"), CSV_CATEGORY_INDEX(Shaders));
393       Объявляет — static TCsvPersistentCustomStat<int>* CsvStatNumShadersLoaded = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersLoaded"), CSV_CATEGORY_INDEX(Shaders));
395       Вызывает CsvStatShaderMemoryMB->Add(float(Content.FrozenSize) / (1024.0f * 1024.f))
396       Вызывает CsvStatNumShadersLoaded->Add(NumFrozenShaders)
399     Вызывает BeginInitResource(Resource)
400     Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, Resource->GetSizeBytes())
402   Иначе
406     Вызывает LoadedContent.Destroy(PointerTable)
407     Вызывает Resource.SafeRelease()
411 Ветка препроцессора — #if WITH_EDITOR
412   Объявляет — bool bNotify = Ar.IsCooking() || GIsEditor;
413   Если (bNotify)
415     Вызывает check(ShaderPlatform != SP_NumPlatforms)
416     Объявляет — const FName ShaderFormat = LegacyShaderPlatformToShaderFormat(ShaderPlatform);
417     Если (ShaderFormat != NAME_None)
419       Если (Code)
421         Вызывает Code->NotifyShadersCompiled(ShaderFormat)
427 Возвращает (bool)Content.Object
```

<a id="sym-1522358"></a>

## FShaderMapBase::GetShaderStatistics

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 431 · function

```
TArray<FGenericShaderStat> FShaderMapBase::GetShaderStatistics(FShaderType * ShaderType) const
```

AST · строки 431–440

```
433 Объявляет — TArray<FGenericShaderStat> ShaderStatistics;
434 Объявляет — FShader* Shader = GetContent()->GetShader(ShaderType);
435 Если (Shader)
437   Записывает в ShaderStatistics значение GetShaderStatistics(*Shader)
439 Возвращает ShaderStatistics
```

<a id="sym-1522359"></a>

## FShaderMapBase::GetShaderStatistics

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 442 · function

```
TArray<FGenericShaderStat> FShaderMapBase::GetShaderStatistics(FShader & Shader) const
```

AST · строки 442–462

```
444 Объявляет — TArray<FGenericShaderStat> ShaderStatistics;
446 Если (Code)
448   Объявляет — const int32 ShaderIndex = Code->FindShaderIndex(Shader.GetOutputHash());
449   Если (Code->ShaderEditorOnlyDataEntries.IsValidIndex(ShaderIndex))
451     Перебор — for (const FGenericShaderStat& Stat : Code->ShaderEditorOnlyDataEntries[ShaderIndex].ShaderStatistics)
453       Если (!EnumHasAnyFlags(Stat.Flags, FGenericShaderStat::EFlags::Hidden))
455         Вызывает ShaderStatistics.Add(Stat)
461 Возвращает ShaderStatistics
```

<a id="sym-1522360"></a>

## FShaderMapBase::ToString

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 465 · function

```
FString FShaderMapBase::ToString() const
```

AST · строки 465–485

```
467 Объявляет — TStringBuilder<32000> String;
469 Объявляет — FMemoryToStringContext Context;
470 Записывает в Context.PrevPointerTable значение PointerTable
471 Записывает в Context.String значение &String
473 Объявляет — FPlatformTypeLayoutParameters LayoutParams;
474 Вызывает LayoutParams.InitializeForCurrent()
476 Вызывает Content.TypeDesc->ToStringFunc(Content.Object, *Content.TypeDesc, LayoutParams, Context)
479 Если (Code)
481   Вызывает Code->ToString(String)
484 Возвращает FString(String)
```

<a id="sym-1522361"></a>

## FShaderMapBase::DestroyContent

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 487 · function

```
void FShaderMapBase::DestroyContent()
```

AST · строки 487–502

```
489 Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderMemory, Content.FrozenSize)
490 Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_NumShadersLoaded, NumFrozenShaders)
492 Ветка препроцессора — #if CSV_PROFILER_STATS
493   Объявляет — static TCsvPersistentCustomStat<float>* CsvStatShaderMemoryMB = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatFloat(TEXT("ShaderMemoryMB"), CSV_CATEGORY_INDEX(Shaders));
494   Объявляет — static TCsvPersistentCustomStat<int>* CsvStatNumShadersLoaded = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersLoaded"), CSV_CATEGORY_INDEX(Shaders));
496   Вызывает CsvStatShaderMemoryMB->Sub(float(Content.FrozenSize) / (1024.0f * 1024.f))
497   Вызывает CsvStatNumShadersLoaded->Sub(NumFrozenShaders)
500 Вызывает Content.Destroy(PointerTable)
501 Записывает в NumFrozenShaders значение 0u
```

<a id="sym-1522362"></a>

## MakeShaderHash

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 504 · function

```
uint16 MakeShaderHash(const FHashedName & TypeName,int32 PermutationId)
```

AST · строки 504–507

```
506 Возвращает (uint16)CityHash128to64({ TypeName.GetHash(), (uint64)PermutationId })
```

<a id="sym-1522363"></a>

## FShaderMapContent::FShaderMapContent

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 509 · function

```
FShaderMapContent::FShaderMapContent(EShaderPlatform InPlatform)
```

AST · строки 509–511

```
510 Инициализирует — : ShaderHash(128u), ShaderPlatformName(FDataDrivenShaderPlatformInfo::GetName(InPlatform))
511 Пустое тело функции.
```

<a id="sym-1522364"></a>

## FShaderMapContent::~FShaderMapContent

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 513 · function

```
FShaderMapContent::~FShaderMapContent()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 513–516

```
515 Вызывает Empty()
```

<a id="sym-1522365"></a>

## FShaderMapContent::GetShaderPlatform

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 518 · function

```
EShaderPlatform FShaderMapContent::GetShaderPlatform() const
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetShaderPlatformFromName с аргументами ShaderPlatformName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает FDataDrivenShaderPlatformInfo::GetShaderPlatformFromName(ShaderPlatformName)
```

<a id="sym-1522366"></a>

## FShaderMapContent::GetShader

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 523 · function

```
FShader * FShaderMapContent::GetShader(const FHashedName & TypeName,int32 PermutationId) const
```

AST с фрагментами · строки 523–543

```
527 Объявляет — const uint16 Hash = MakeShaderHash(TypeName, PermutationId);
528 Объявляет — const FHashedName* RESTRICT LocalShaderTypes = ShaderTypes.GetData();
529 Объявляет — const int32* RESTRICT LocalShaderPermutations = ShaderPermutations.GetData();
530 Объявляет — const uint32* RESTRICT LocalNextHashIndices = ShaderHash.GetNextIndices();
531 Объявляет — const uint32 NumShaders = Shaders.Num();
533 Цикл — for (uint32 Index = ShaderHash.First(Hash); ShaderHash.IsValid(Index); Index = LocalNextHashIndices[Index])
535   Вызывает checkSlow(Index < NumShaders)
536   Если (LocalShaderTypes[Index] == TypeName && LocalShaderPermutations[Index] == PermutationId)
538     Возвращает Shaders[Index].GetChecked()
542 Возвращает nullptr
```

<a id="sym-1522367"></a>

## FShaderMapContent::AddShader

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 545 · function

```
void FShaderMapContent::AddShader(const FHashedName & TypeName,int32 PermutationId,FShader * Shader)
```

AST · строки 545–557

```
547 Вызывает check(!Shader->IsFrozen())
548 Вызывает checkSlow(!HasShader(TypeName, PermutationId))
550 Объявляет — const uint16 Hash = MakeShaderHash(TypeName, PermutationId);
551 Объявляет — const int32 Index = Shaders.Add(Shader);
552 Вызывает ShaderTypes.Add(TypeName)
553 Вызывает ShaderPermutations.Add(PermutationId)
554 Вызывает check(ShaderTypes.Num() == Shaders.Num())
555 Вызывает check(ShaderPermutations.Num() == Shaders.Num())
556 Вызывает ShaderHash.Add(Hash, Index)
```

<a id="sym-1522368"></a>

## FShaderMapContent::FindOrAddShader

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 559 · function

```
FShader * FShaderMapContent::FindOrAddShader(const FHashedName & TypeName,int32 PermutationId,FShader * Shader)
```

AST · строки 559–580

```
561 Вызывает check(!Shader->IsFrozen())
563 Объявляет — const uint16 Hash = MakeShaderHash(TypeName, PermutationId);
564 Цикл — for (uint32 Index = ShaderHash.First(Hash); ShaderHash.IsValid(Index); Index = ShaderHash.Next(Index))
566   Если (ShaderTypes[Index] == TypeName && ShaderPermutations[Index] == PermutationId)
568     Вызывает DeleteObjectFromLayout(Shader)
569     Возвращает Shaders[Index].GetChecked()
573 Объявляет — const int32 Index = Shaders.Add(Shader);
574 Вызывает ShaderHash.Add(Hash, Index)
575 Вызывает ShaderTypes.Add(TypeName)
576 Вызывает ShaderPermutations.Add(PermutationId)
577 Вызывает check(ShaderTypes.Num() == Shaders.Num())
578 Вызывает check(ShaderPermutations.Num() == Shaders.Num())
579 Возвращает Shader
```

<a id="sym-1522369"></a>

## FShaderMapContent::AddShaderPipeline

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 582 · function

```
void FShaderMapContent::AddShaderPipeline(FShaderPipeline * Pipeline)
```

AST · строки 582–587

```
584 Вызывает checkSlow(!HasShaderPipeline(Pipeline->TypeName))
585 Объявляет — const int32 Index = Algo::LowerBoundBy(ShaderPipelines, Pipeline->TypeName, FProjectShaderPipelineToKey());
586 Вызывает ShaderPipelines.Insert(Pipeline, Index)
```

<a id="sym-1522370"></a>

## FShaderMapContent::FindOrAddShaderPipeline

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 589 · function

```
FShaderPipeline * FShaderMapContent::FindOrAddShaderPipeline(FShaderPipeline * Pipeline)
```

AST · строки 589–604

```
591 Объявляет — const int32 Index = Algo::LowerBoundBy(ShaderPipelines, Pipeline->TypeName, FProjectShaderPipelineToKey());
592 Если (Index < ShaderPipelines.Num())
594   Объявляет — FShaderPipeline* PrevShaderPipeline = ShaderPipelines[Index];
595   Если (PrevShaderPipeline->TypeName == Pipeline->TypeName)
597     Операция — delete Pipeline
598     Возвращает PrevShaderPipeline
602 Вызывает ShaderPipelines.Insert(Pipeline, Index)
603 Возвращает Pipeline
```

<a id="sym-1522371"></a>

## FShaderMapContent::RemoveShaderTypePermutaion

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 610 · function

```
void FShaderMapContent::RemoveShaderTypePermutaion(const FHashedName & TypeName,int32 PermutationId)
```

AST · строки 610–643

```
612 Объявляет — const uint16 Hash = MakeShaderHash(TypeName, PermutationId);
614 Цикл — for (uint32 Index = ShaderHash.First(Hash); ShaderHash.IsValid(Index); Index = ShaderHash.Next(Index))
616   Объявляет — FShader* Shader = Shaders[Index].GetChecked();
617   Если (ShaderTypes[Index] == TypeName && ShaderPermutations[Index] == PermutationId)
619     Вызывает DeleteObjectFromLayout(Shader)
622     Вызывает Shaders.RemoveAtSwap(Index, 1, EAllowShrinking::No)
623     Вызывает ShaderTypes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
624     Вызывает ShaderPermutations.RemoveAtSwap(Index, 1, EAllowShrinking::No)
625     Вызывает check(ShaderTypes.Num() == Shaders.Num())
626     Вызывает check(ShaderPermutations.Num() == Shaders.Num())
627     Вызывает ShaderHash.Remove(Hash, Index)
630     Объявляет — const int32 SwapIndex = Shaders.Num();
631     Если (Index != SwapIndex)
635       Объявляет — const uint16 SwapHash = MakeShaderHash(ShaderTypes[Index], ShaderPermutations[Index]);
636       Вызывает ShaderHash.Remove(SwapHash, SwapIndex)
637       Вызывает ShaderHash.Add(SwapHash, Index)
640     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1522372"></a>

## FShaderMapContent::RemoveShaderPipelineType

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 645 · function

```
void FShaderMapContent::RemoveShaderPipelineType(const FShaderPipelineType * ShaderPipelineType)
```

AST · строки 645–654

```
647 Объявляет — const int32 Index = Algo::BinarySearchBy(ShaderPipelines, ShaderPipelineType->GetHashedName(), FProjectShaderPipelineToKey());
648 Если (Index != INDEX_NONE)
650   Объявляет — FShaderPipeline* Pipeline = ShaderPipelines[Index];
651   Операция — delete Pipeline
652   Вызывает ShaderPipelines.RemoveAt(Index, EAllowShrinking::No)
```

<a id="sym-1522373"></a>

## RetrieveShaderInfo

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 658 · function

```
void RetrieveShaderInfo(uint32 & OutShaderCodeSizeBytes,FRHIShader * & OutRHIShader,FString & OutHash,FShaderMapResource * Resource,FShader * Shader)
```

AST · строки 658–670

```
660 Если (Resource)
662   Если (Resource->HasShader(Shader->GetResourceIndex()))
664     Записывает в OutRHIShader значение Resource->GetShader(Shader->GetResourceIndex())
666   Объявляет — const uint32 Index = Shader->GetResourceIndex();
667   Записывает в OutShaderCodeSizeBytes значение Resource->GetShaderSizeBytes(Index)
668   Записывает в OutHash значение Resource->GetShaderHash(Index).ToString()
```

<a id="sym-1522374"></a>

## FShaderMapContent::DumpShaderList

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 672 · function

```
void FShaderMapContent::DumpShaderList(const FShaderMapBase & InShaderMap,FShaderListReport & Out) const
```

AST · строки 672–728

```
674 Объявляет — FString FriendlyName;
675 Объявляет — FString OwnerName;
676 Объявляет — FShaderMapResource* Resource = InShaderMap.GetResource();
677 Если (Resource)
679   Записывает в FriendlyName значение Resource->GetFriendlyName()
680   Записывает в OwnerName значение Resource->GetOwnerName().ToString()
682 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < Shaders.Num(); ++ShaderIndex)
684   Объявляет — FShader* Shader = Shaders[ShaderIndex].GetChecked();
685   Объявляет — uint32 ShaderCodeSizeBytes = 0;
686   Объявляет — FRHIShader* RHIShader = nullptr;
687   Объявляет — FString Hash;
688   Вызывает RetrieveShaderInfo(ShaderCodeSizeBytes, RHIShader, Hash, Resource, Shader)
690   Вызывает Out.ExecuteIfBound( *FriendlyName, *OwnerName, Shader->GetVertexFactoryType(InShaderMap.GetPointerTable()) ? Shader->GetVertexFactoryType(InShaderMap.GetPointerTable())->GetName() : TEXT(""), Shader->GetType(InShaderMap.GetPointerTable()) ? Shader->GetType(InShaderMap.GetPointerTable())->GetName() : TEXT(""), ShaderPermutations[ShaderIndex], ShaderCodeSizeBytes, *Hash, RHIShader )
702 Перебор — for (const FShaderPipeline* ShaderPipeline : ShaderPipelines)
704   Цикл — for (uint32 Frequency = 0u; Frequency < SF_NumGraphicsFrequencies; ++Frequency)
706     Объявляет — FShader* Shader = ShaderPipeline->Shaders[Frequency].Get();
707     Если (Shader)
709       Объявляет — uint32 ShaderCodeSizeBytes = 0;
710       Объявляет — FRHIShader* RHIShader = nullptr;
711       Объявляет — FString Hash;
713       Вызывает RetrieveShaderInfo(ShaderCodeSizeBytes, RHIShader, Hash, Resource, Shader)
715       Вызывает Out.ExecuteIfBound( *FriendlyName, *OwnerName, Shader->GetVertexFactoryType(InShaderMap.GetPointerTable()) ? Shader->GetVertexFactoryType(InShaderMap.GetPointerTable())->GetName() : TEXT(""), Shader->GetType(InShaderMap.GetPointerTable()) ? Shader->GetType(InShaderMap.GetPointerTable())->GetName() : TEXT(""), ShaderPipeline->PermutationIds[Frequency], ShaderCodeSizeBytes, *Hash, RHIShader )
```

<a id="sym-1522375"></a>

## FShaderMapContent::GetShaderList

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 731 · function

```
void FShaderMapContent::GetShaderList(const FShaderMapBase & InShaderMap,uint64 InMaterialShaderMapHash,TMap<FShaderId,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 731–765

```
733 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < Shaders.Num(); ++ShaderIndex)
735   Объявляет — FShader* Shader = Shaders[ShaderIndex].GetChecked();
736   Объявляет — const FShaderId ShaderId( Shader->GetType(InShaderMap.GetPointerTable()), InMaterialShaderMapHash, FHashedName(), Shader->GetVertexFactoryType(InShaderMap.GetPointerTable()), ShaderPermutations[ShaderIndex], GetShaderPlatform());
744   Вызывает OutShaders.Add(ShaderId, TShaderRef<FShader>(Shader, InShaderMap))
747 Перебор — for (const FShaderPipeline* ShaderPipeline : ShaderPipelines)
749   Цикл — for (uint32 Frequency = 0u; Frequency < SF_NumGraphicsFrequencies; ++Frequency)
751     Объявляет — FShader* Shader = ShaderPipeline->Shaders[Frequency].Get();
752     Если (Shader)
754       Объявляет — const FShaderId ShaderId( Shader->GetType(InShaderMap.GetPointerTable()), InMaterialShaderMapHash, ShaderPipeline->TypeName, Shader->GetVertexFactoryType(InShaderMap.GetPointerTable()), ShaderPipeline->PermutationIds[Frequency], GetShaderPlatform());
761       Вызывает OutShaders.Add(ShaderId, TShaderRef<FShader>(Shader, InShaderMap))
```

<a id="sym-1522376"></a>

## FShaderMapContent::GetShaderList

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 767 · function

```
void FShaderMapContent::GetShaderList(const FShaderMapBase & InShaderMap,TMap<FHashedName,TShaderRef<FShader>> & OutShaders) const
```

AST · строки 767–785

```
769 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < Shaders.Num(); ++ShaderIndex)
771   Объявляет — FShader* Shader = Shaders[ShaderIndex].Get();
772   Если (ensure(Shader))
774     Вызывает OutShaders.Add(ShaderTypes[ShaderIndex], TShaderRef<FShader>(Shader, InShaderMap))
778 Перебор — for (const FShaderPipeline* ShaderPipeline : ShaderPipelines)
780   Перебор — for (const TShaderRef<FShader>& Shader : ShaderPipeline->GetShaders(InShaderMap))
782     Вызывает OutShaders.Add(Shader.GetType()->GetHashedName(), Shader)
```

<a id="sym-1522377"></a>

## FShaderMapContent::GetShaderPipelineList

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 787 · function

```
void FShaderMapContent::GetShaderPipelineList(const FShaderMapBase & InShaderMap,TArray<FShaderPipelineRef> & OutShaderPipelines,FShaderPipeline::EFilter Filter) const
```

AST · строки 787–803

```
789 Объявляет — const EShaderPlatform ShaderPlatform = GetShaderPlatform();
790 Перебор — for (FShaderPipeline* Pipeline : ShaderPipelines)
792   Объявляет — const FShaderPipelineType* PipelineType = FShaderPipelineType::GetShaderPipelineTypeByName(Pipeline->TypeName);
793   Если (PipelineType->ShouldOptimizeUnusedOutputs(ShaderPlatform) && Filter == FShaderPipeline::EOnlyShared)
795     Переходит к следующей итерации — continue;
797   Иначе
797     Если (!PipelineType->ShouldOptimizeUnusedOutputs(ShaderPlatform) && Filter == FShaderPipeline::EOnlyUnique)
799       Переходит к следующей итерации — continue;
801   Вызывает OutShaderPipelines.Add(FShaderPipelineRef(Pipeline, InShaderMap))
```

<a id="sym-1522378"></a>

## FShaderMapContent::Validate

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 805 · function

```
void FShaderMapContent::Validate(const FShaderMapBase & InShaderMap) const
```

AST · строки 805–819

```
807 Перебор — for (const FShader* Shader : Shaders)
809   Вызывает checkf(Shader->GetResourceIndex() != INDEX_NONE, TEXT("Missing resource for %s"), Shader->GetType(InShaderMap.GetPointerTable())->GetName())
```

<a id="sym-1522379"></a>

## CheckOutdatedShaderType

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 822 · function

```
bool CheckOutdatedShaderType(EShaderPlatform Platform,const TShaderRef<FShader> & Shader,TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes)
```

AST · строки 822–840

```
824 Объявляет — const FShaderType* Type = Shader.GetType();
825 Объявляет — const bool bOutdatedShader = Type->GetSourceHash(Platform) != Shader->GetHash();
827 Объявляет — const FVertexFactoryType* VFType = Shader.GetVertexFactoryType();
828 Объявляет — const bool bOutdatedVertexFactory = VFType && VFType->GetSourceHash(Platform) != Shader->GetVertexFactoryHash();
830 Если (bOutdatedShader)
832   Вызывает OutdatedShaderTypes.AddUnique(Type)
834 Если (bOutdatedVertexFactory)
836   Вызывает OutdatedFactoryTypes.AddUnique(VFType)
839 Возвращает bOutdatedShader || bOutdatedVertexFactory
```

<a id="sym-1522380"></a>

## FShaderMapContent::GetOutdatedTypes

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 842 · function

```
void FShaderMapContent::GetOutdatedTypes(const FShaderMapBase & InShaderMap,TArray<const FShaderType * > & OutdatedShaderTypes,TArray<const FShaderPipelineType * > & OutdatedShaderPipelineTypes,TArray<const FVertexFactoryType * > & OutdatedFactoryTypes) const
```

AST · строки 842–861

```
844 Перебор — for (FShader* Shader : Shaders)
846   Вызывает CheckOutdatedShaderType(GetShaderPlatform(), TShaderRef<FShader>(Shader, InShaderMap), OutdatedShaderTypes, OutdatedFactoryTypes)
849 Перебор — for (const FShaderPipeline* Pipeline : ShaderPipelines)
851   Перебор — for (const TShaderRef<FShader>& Shader : Pipeline->GetShaders(InShaderMap))
853     Если (CheckOutdatedShaderType(GetShaderPlatform(), Shader, OutdatedShaderTypes, OutdatedFactoryTypes))
855       Объявляет — const FShaderPipelineType* PipelineType = FShaderPipelineType::GetShaderPipelineTypeByName(Pipeline->TypeName);
856       Вызывает check(PipelineType)
857       Вызывает OutdatedShaderPipelineTypes.AddUnique(PipelineType)
```

<a id="sym-1522381"></a>

## FShaderMapContent::SaveShaderStableKeys

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 863 · function

```
void FShaderMapContent::SaveShaderStableKeys(const FShaderMapBase & InShaderMap,EShaderPlatform TargetShaderPlatform,const struct FStableShaderKeyAndValue & SaveKeyVal)
```

AST · строки 863–875

```
865 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < Shaders.Num(); ++ShaderIndex)
867   Объявляет — const int32 PermutationId = ShaderPermutations[ShaderIndex];
868   Вызывает Shaders[ShaderIndex]->SaveShaderStableKeys(InShaderMap.GetPointerTable(), TargetShaderPlatform, PermutationId, SaveKeyVal)
871 Перебор — for (const FShaderPipeline* Pipeline : ShaderPipelines)
873   Вызывает Pipeline->SaveShaderStableKeys(InShaderMap.GetPointerTable(), TargetShaderPlatform, SaveKeyVal)
```

<a id="sym-1522382"></a>

## FShaderMapContent::GetMaxTextureSamplersShaderMap

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 877 · function

```
uint32 FShaderMapContent::GetMaxTextureSamplersShaderMap(const FShaderMapBase & InShaderMap) const
```

AST · строки 877–898

```
879 Объявляет — uint32 MaxTextureSamplers = 0;
881 Перебор — for (FShader* Shader : Shaders)
883   Если (ensure(Shader))
885     Записывает в MaxTextureSamplers значение FMath::Max(MaxTextureSamplers, Shader->GetNumTextureSamplers())
889 Перебор — for (FShaderPipeline* Pipeline : ShaderPipelines)
891   Перебор — for (const TShaderRef<FShader>& Shader : Pipeline->GetShaders(InShaderMap))
893     Записывает в MaxTextureSamplers значение FMath::Max(MaxTextureSamplers, Shader->GetNumTextureSamplers())
897 Возвращает MaxTextureSamplers
```

<a id="sym-1522383"></a>

## FShaderMapContent::GetNumShaders

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 901 · function

```
uint32 FShaderMapContent::GetNumShaders() const
```

AST · строки 901–909

```
903 Объявляет — uint32 NumShaders = Shaders.Num();
904 Перебор — for (FShaderPipeline* Pipeline : ShaderPipelines)
906   Обновляет NumShaders операцией += с Pipeline->GetNumShaders()
908 Возвращает NumShaders
```

<a id="sym-1522384"></a>

## FShaderMapContent::GetMaxNumInstructionsForShader

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 911 · function

```
uint32 FShaderMapContent::GetMaxNumInstructionsForShader(const FShaderMapBase & InShaderMap,FShaderType * ShaderType) const
```

AST · строки 911–935

```
913 Объявляет — uint32 MaxNumInstructions = 0;
914 Объявляет — FShader* Shader = GetShader(ShaderType);
915 Если (Shader)
917   Записывает в MaxNumInstructions значение FMath::Max(MaxNumInstructions, Shader->GetNumInstructions())
920 Перебор — for (FShaderPipeline* Pipeline : ShaderPipelines)
922   Объявляет — FShader* PipelineShader = Pipeline->GetShader(ShaderType->GetFrequency());
923   Если (PipelineShader)
925     Объявляет — const FShaderType* PipelineShaderType = PipelineShader->GetType(InShaderMap.GetPointerTable());
926     Если (PipelineShaderType && (PipelineShaderType == ShaderType))
929       Записывает в MaxNumInstructions значение FMath::Max(MaxNumInstructions, PipelineShader->GetNumInstructions())
934 Возвращает MaxNumInstructions
```

<a id="sym-1522385"></a>

## FShaderMapContent::GetShaderStatistics

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 938 · function

```
TArray<FGenericShaderStat> FShaderMapContent::GetShaderStatistics(const FShaderMapBase & InShaderMap,FShaderType * ShaderType) const
```

AST · строки 938–949

```
940 Объявляет — TArray<FGenericShaderStat> ShaderStatistics;
942 Объявляет — FShader* Shader = GetShader(ShaderType);
943 Если (Shader)
945   Записывает в ShaderStatistics значение InShaderMap.GetShaderStatistics(*Shader)
948 Возвращает ShaderStatistics
```

<a id="sym-1522386"></a>

## operator <

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 958 · function

```
bool operator <(const FSortedShaderEntry & Lhs,const FSortedShaderEntry & Rhs)
```

AST · строки 958–965

```
960 Если (Lhs.TypeName != Rhs.TypeName)
962   Возвращает Lhs.TypeName < Rhs.TypeName
964 Возвращает Lhs.PermutationId < Rhs.PermutationId
```

<a id="sym-1522387"></a>

## FShaderMapContent::Finalize

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 968 · function

```
void FShaderMapContent::Finalize(const FShaderMapResourceCode * Code)
```

AST · строки 968–1015

```
970 Вызывает check(Code)
972 Перебор — for (FShader* Shader : Shaders)
974   Вызывает Shader->Finalize(Code)
977 Перебор — for (FShaderPipeline* Pipeline : ShaderPipelines)
979   Вызывает Pipeline->Finalize(Code)
983 Объявляет — TArray<FSortedShaderEntry> SortedEntries;
984 Вызывает SortedEntries.Empty(Shaders.Num())
985 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < Shaders.Num(); ++ShaderIndex)
987   Объявляет — FSortedShaderEntry& Entry = SortedEntries.AddDefaulted_GetRef();
988   Записывает в Entry.TypeName значение ShaderTypes[ShaderIndex]
989   Записывает в Entry.PermutationId значение ShaderPermutations[ShaderIndex]
990   Записывает в Entry.Index значение ShaderIndex
992 Вызывает SortedEntries.Sort()
995 Объявляет — const uint32 HashSize = FMath::RoundUpToPowerOfTwo(FMath::Max((Shaders.Num() * 3) / 2, 1));
996 Объявляет — FMemoryImageHashTable NewShaderHash(HashSize, Shaders.Num());
997 Объявляет — TMemoryImageArray<TMemoryImagePtr<FShader>> NewShaders;
998 Вызывает NewShaders.Empty(Shaders.Num())
999 Вызывает ShaderTypes.Empty(Shaders.Num())
1000 Вызывает ShaderPermutations.Empty(Shaders.Num())
1002 Цикл — for (int32 SortedIndex = 0; SortedIndex < SortedEntries.Num(); ++SortedIndex)
1004   Объявляет — const FSortedShaderEntry& SortedEntry = SortedEntries[SortedIndex];
1006   Объявляет — const uint16 Key = MakeShaderHash(SortedEntry.TypeName, SortedEntry.PermutationId);
1007   Вызывает NewShaders.Add(Shaders[SortedEntry.Index])
1008   Вызывает ShaderTypes.Add(SortedEntry.TypeName)
1009   Вызывает ShaderPermutations.Add(SortedEntry.PermutationId)
1010   Вызывает NewShaderHash.Add(Key, SortedIndex)
1013 Записывает в Shaders значение MoveTemp(NewShaders)
1014 Записывает в ShaderHash значение MoveTemp(NewShaderHash)
```

<a id="sym-1522388"></a>

## FShaderMapContent::Empty

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 1017 · function

```
void FShaderMapContent::Empty()
```

AST · строки 1017–1029

```
1019 Вызывает EmptyShaderPipelines()
1020 Цикл — for (int32 i = 0; i < Shaders.Num(); ++i)
1022   Объявляет — TMemoryImagePtr<FShader>& Shader = Shaders[i];
1023   Вызывает Shader.SafeDelete()
1025 Вызывает Shaders.Empty()
1026 Вызывает ShaderTypes.Empty()
1027 Вызывает ShaderPermutations.Empty()
1028 Вызывает ShaderHash.Clear()
```

<a id="sym-1522389"></a>

## FShaderMapContent::EmptyShaderPipelines

Source/Runtime/RenderCore/Private/ShaderMap.cpp, строка 1031 · function

```
void FShaderMapContent::EmptyShaderPipelines()
```

AST · строки 1031–1038

```
1033 Перебор — for (TMemoryImagePtr<FShaderPipeline>& Pipeline : ShaderPipelines)
1035   Вызывает Pipeline.SafeDelete()
1037 Вызывает ShaderPipelines.Empty()
```

<a id="sym-1522390"></a>

## FetchRuntimeShaderGlobalDefines

Source/Runtime/RenderCore/Private/ShaderMaterialDerivedHelpers.cpp, строка 8 · function

```
FShaderGlobalDefines FetchRuntimeShaderGlobalDefines(EShaderPlatform TargetPlatform)
```

AST · строки 8–12

```
10 Объявляет — FShaderGlobalDefines Ret = {};
11 Возвращает Ret
```

<a id="sym-1522391"></a>

## CalculateDerivedMaterialParameters

Source/Runtime/RenderCore/Private/ShaderMaterialDerivedHelpers.cpp, строка 15 · function

```
FShaderMaterialDerivedDefines CalculateDerivedMaterialParameters(const FShaderMaterialPropertyDefines & Mat,const FShaderLightmapPropertyDefines & Lightmap,const FShaderGlobalDefines & SrcGlobal,const FShaderCompilerDefines & Compiler,ERHIFeatureLevel::Type FEATURE_LEVEL)
```

AST · строки 15–186

```
22 Объявляет — FShaderMaterialDerivedDefines Dst = {};
27 Записывает в Dst.TRANSLUCENCY_NEEDS_BASEPASS_FOGGING значение (Mat.MATERIAL_ENABLE_TRANSLUCENCY_FOGGING && Mat.MATERIALBLENDING_ANY_TRANSLUCENT && !Mat.MATERIAL_USES_SCENE_COLOR_COPY)
30 Записывает в Dst.OPAQUE_NEEDS_BASEPASS_FOGGING значение (!Mat.MATERIALBLENDING_ANY_TRANSLUCENT && SrcGlobal.FORWARD_SHADING)
32 Записывает в Dst.NEEDS_BASEPASS_VERTEX_FOGGING значение ((Dst.TRANSLUCENCY_NEEDS_BASEPASS_FOGGING && !Mat.MATERIAL_COMPUTE_FOG_PER_PIXEL) || (Dst.OPAQUE_NEEDS_BASEPASS_FOGGING && SrcGlobal.PROJECT_VERTEX_FOGGING_FOR_OPAQUE))
33 Записывает в Dst.NEEDS_BASEPASS_PIXEL_FOGGING значение ((Dst.TRANSLUCENCY_NEEDS_BASEPASS_FOGGING && Mat.MATERIAL_COMPUTE_FOG_PER_PIXEL) || (Dst.OPAQUE_NEEDS_BASEPASS_FOGGING && !SrcGlobal.PROJECT_VERTEX_FOGGING_FOR_OPAQUE))
37 Записывает в Dst.NEEDS_BASEPASS_PIXEL_VOLUMETRIC_FOGGING значение (Mat.MATERIALBLENDING_ANY_TRANSLUCENT || SrcGlobal.FORWARD_SHADING)
40 Записывает в Dst.NEEDS_LIGHTMAP_COORDINATE значение (Lightmap.HQ_TEXTURE_LIGHTMAP || Lightmap.LQ_TEXTURE_LIGHTMAP)
44 Записывает в Dst.NEEDS_LIGHTMAP значение (Dst.NEEDS_LIGHTMAP_COORDINATE) && !Lightmap.PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING
46 Записывает в Dst.USES_GBUFFER значение (FEATURE_LEVEL >= ERHIFeatureLevel::SM4_REMOVED && (Mat.MATERIALBLENDING_SOLID || Mat.MATERIALBLENDING_MASKED) && !SrcGlobal.FORWARD_SHADING)
49 Записывает в Dst.WRITES_CUSTOMDATA_TO_GBUFFER значение (Dst.USES_GBUFFER && (Mat.MATERIAL_SHADINGMODEL_SUBSURFACE || Mat.MATERIAL_SHADINGMODEL_PREINTEGRATED_SKIN || Mat.MATERIAL_SHADINGMODEL_SUBSURFACE_PROFILE || Mat.MATERIAL_SHADINGMODEL_CLEAR_COAT || Mat.MATERIAL_SHADINGMODEL_TWOSIDED_FOLIAGE || Mat.MATERIAL_SHADINGMODEL_HAIR || Mat.MATERIAL_SHADINGMODEL_CLOTH || Mat.MATERIAL_SHADINGMODEL_EYE || Mat.MATERIAL_SHADINGMODEL_TOON))
53 Записывает в Dst.GBUFFER_HAS_PRECSHADOWFACTOR значение (Dst.USES_GBUFFER && SrcGlobal.ALLOW_STATIC_LIGHTING)
54 Записывает в Dst.WRITES_PRECSHADOWFACTOR_ZERO значение (!(Lightmap.STATICLIGHTING_TEXTUREMASK && Lightmap.STATICLIGHTING_SIGNEDDISTANCEFIELD) && (Lightmap.HQ_TEXTURE_LIGHTMAP || Lightmap.LQ_TEXTURE_LIGHTMAP))
55 Записывает в Dst.WRITES_PRECSHADOWFACTOR_TO_GBUFFER значение (Dst.GBUFFER_HAS_PRECSHADOWFACTOR && !Dst.WRITES_PRECSHADOWFACTOR_ZERO)
58 Записывает в Dst.SUPPORTS_WRITING_VELOCITY_TO_BASE_PASS значение (FEATURE_LEVEL >= ERHIFeatureLevel::SM4_REMOVED && (Mat.MATERIALBLENDING_SOLID || Mat.MATERIALBLENDING_MASKED))
59 Записывает в Dst.WRITES_VELOCITY_TO_GBUFFER значение (Dst.SUPPORTS_WRITING_VELOCITY_TO_BASE_PASS || Dst.USES_GBUFFER) && SrcGlobal.GBUFFER_HAS_VELOCITY && (!Mat.COMPUTE_SHADED || SrcGlobal.USES_BASE_PASS_VELOCITY || Mat.USES_WORLD_POSITION_OFFSET || Mat.USES_FIRST_PERSON_INTERPOLATION)
63 Записывает в Dst.TRANSLUCENCY_ANY_PERVERTEX_LIGHTING значение (Mat.TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL || Mat.TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_DIRECTIONAL)
64 Записывает в Dst.TRANSLUCENCY_ANY_VOLUMETRIC значение (Mat.TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL || Mat.TRANSLUCENCY_LIGHTING_VOLUMETRIC_DIRECTIONAL || Dst.TRANSLUCENCY_ANY_PERVERTEX_LIGHTING)
65 Записывает в Dst.TRANSLUCENCY_PERVERTEX_LIGHTING_VOLUME значение (!SrcGlobal.FORWARD_SHADING && (Mat.TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_DIRECTIONAL || Mat.TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL))
66 Записывает в Dst.TRANSLUCENCY_PERVERTEX_FORWARD_SHADING значение (SrcGlobal.FORWARD_SHADING && (Mat.TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_DIRECTIONAL || Mat.TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL))
68 Записывает в Dst.COMPILE_SHADERS_FOR_DEVELOPMENT значение SrcGlobal.COMPILE_SHADERS_FOR_DEVELOPMENT_ALLOWED && Mat.bAllowDevelopmentShaderCompile
70 Записывает в Dst.USE_DEVELOPMENT_SHADERS значение (Dst.COMPILE_SHADERS_FOR_DEVELOPMENT && Compiler.PLATFORM_SUPPORTS_DEVELOPMENT_SHADERS)
73 Записывает в Dst.PLATFORM_SUPPORTS_EDITOR_SHADERS значение !Compiler.ESDEFERRED_PROFILE
75 Записывает в Dst.USE_EDITOR_SHADERS значение (Dst.PLATFORM_SUPPORTS_EDITOR_SHADERS && Dst.USE_DEVELOPMENT_SHADERS)
78 Записывает в Dst.USE_EDITOR_COMPOSITING значение (Dst.USE_EDITOR_SHADERS && Mat.EDITOR_PRIMITIVE_MATERIAL)
79 Записывает в Dst.MATERIALBLENDING_ANY_TRANSLUCENT значение (Mat.MATERIALBLENDING_TRANSLUCENT || Mat.MATERIALBLENDING_ADDITIVE || Mat.MATERIALBLENDING_MODULATE || Mat.SUBSTRATE_BLENDING_TRANSLUCENT_GREYTRANSMITTANCE || Mat.SUBSTRATE_BLENDING_TRANSLUCENT_COLOREDTRANSMITTANCE || Mat.SUBSTRATE_BLENDING_COLOREDTRANSMITTANCEONLY)
82 Записывает в Dst.IS_MESHPARTICLE_FACTORY значение (Lightmap.PARTICLE_MESH_FACTORY || Lightmap.NIAGARA_MESH_FACTORY)
84 Записывает в Dst.SUPPORTS_PIXEL_COVERAGE значение (FEATURE_LEVEL >= ERHIFeatureLevel::SM5 && !Compiler.COMPILER_GLSL)
86 Записывает в Dst.FORCE_FULLY_ROUGH значение (Mat.MATERIAL_FULLY_ROUGH)
87 Записывает в Dst.EDITOR_ALPHA2COVERAGE значение (Dst.USE_EDITOR_COMPOSITING && Dst.SUPPORTS_PIXEL_COVERAGE)
88 Записывает в Dst.POST_PROCESS_SUBSURFACE значение ((Mat.MATERIAL_SHADINGMODEL_SUBSURFACE_PROFILE || Mat.MATERIAL_SHADINGMODEL_EYE) && Dst.USES_GBUFFER)
91 Записывает в Dst.THIN_TRANSLUCENT_USE_DUAL_BLEND значение Mat.MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT && SrcGlobal.bSupportsDualBlending
94 Записывает в Dst.SUBSTRATE_ENABLED значение Mat.SUBSTRATE_ENABLED | Mat.MATERIAL_IS_SUBSTRATE
95 Записывает в Dst.SUBSTRATE_GBUFFER_FORMAT значение Mat.SUBSTRATE_GBUFFER_FORMAT
96 Записывает в Dst.SHADER_SUBSTRATE_TRANSLUCENT_ENABLED значение Dst.SUBSTRATE_ENABLED && Dst.MATERIALBLENDING_ANY_TRANSLUCENT
98 Записывает в Dst.MATERIAL_WORKS_WITH_DUAL_SOURCE_COLOR_BLENDING значение (Mat.MATERIAL_SHADINGMODEL_THIN_TRANSLUCENT || Mat.SUBSTRATE_BLENDING_TRANSLUCENT_COLOREDTRANSMITTANCE)
101 Записывает в Dst.OIT_ENABLED значение (FEATURE_LEVEL >= ERHIFeatureLevel::SM5) && Mat.PROJECT_OIT && (Mat.MATERIALBLENDING_TRANSLUCENT || Mat.MATERIALBLENDING_ADDITIVE || Dst.MATERIAL_WORKS_WITH_DUAL_SOURCE_COLOR_BLENDING)
105 Если (Mat.IS_VIRTUAL_TEXTURE_MATERIAL)
109   Если (Mat.OUT_BASECOLOR)
111     Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение 1
113   Иначе
113     Если (Mat.OUT_BASECOLOR_NORMAL_ROUGHNESS)
115       Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение 1
116       Записывает в Dst.PIXELSHADEROUTPUT_MRT1 значение 1
118     Иначе
118       Если (Mat.OUT_BASECOLOR_NORMAL_SPECULAR)
120         Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение 1
121         Записывает в Dst.PIXELSHADEROUTPUT_MRT1 значение 1
122         Записывает в Dst.PIXELSHADEROUTPUT_MRT2 значение 1
124       Иначе
124         Если (Mat.OUT_MASK4)
126           Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение 1
127           Записывает в Dst.PIXELSHADEROUTPUT_MRT1 значение 1
129         Иначе
129           Если (Mat.OUT_WORLDHEIGHT)
131             Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение 1
133           Иначе
133             Если (Mat.OUT_DISPLACEMENT)
135               Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение 1
139 Иначе
139   Если (Mat.IS_DECAL)
143     Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение Mat.DECAL_RENDERTARGET_COUNT > 0
144     Записывает в Dst.PIXELSHADEROUTPUT_MRT1 значение Mat.DECAL_RENDERTARGET_COUNT > 1
145     Записывает в Dst.PIXELSHADEROUTPUT_MRT2 значение Mat.DECAL_RENDERTARGET_COUNT > 2
146     Записывает в Dst.PIXELSHADEROUTPUT_MRT3 значение Mat.DECAL_RENDERTARGET_COUNT > 3
147     Записывает в Dst.PIXELSHADEROUTPUT_MRT4 значение Mat.DECAL_RENDERTARGET_COUNT > 4
150   Иначе
150     Если (Mat.IS_BASE_PASS)
152       Записывает в Dst.PIXELSHADEROUTPUT_BASEPASS значение 1
153       Если (Dst.USES_GBUFFER)
155         Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение (!SrcGlobal.SELECTIVE_BASEPASS_OUTPUTS || Dst.NEEDS_BASEPASS_VERTEX_FOGGING || Mat.USES_EMISSIVE_COLOR || SrcGlobal.ALLOW_STATIC_LIGHTING || Mat.MATERIAL_SHADINGMODEL_SINGLELAYERWATER)
156         Записывает в Dst.PIXELSHADEROUTPUT_MRT1 значение ((!SrcGlobal.SELECTIVE_BASEPASS_OUTPUTS || !Mat.MATERIAL_SHADINGMODEL_UNLIT))
157         Записывает в Dst.PIXELSHADEROUTPUT_MRT2 значение ((!SrcGlobal.SELECTIVE_BASEPASS_OUTPUTS || !Mat.MATERIAL_SHADINGMODEL_UNLIT))
158         Записывает в Dst.PIXELSHADEROUTPUT_MRT3 значение ((!SrcGlobal.SELECTIVE_BASEPASS_OUTPUTS || !Mat.MATERIAL_SHADINGMODEL_UNLIT))
159         Если (SrcGlobal.GBUFFER_HAS_VELOCITY || SrcGlobal.GBUFFER_HAS_TANGENT)
161           Записывает в Dst.PIXELSHADEROUTPUT_MRT4 значение Dst.WRITES_VELOCITY_TO_GBUFFER || SrcGlobal.GBUFFER_HAS_TANGENT
162           Записывает в Dst.PIXELSHADEROUTPUT_MRT5 значение (!SrcGlobal.SELECTIVE_BASEPASS_OUTPUTS || Dst.WRITES_CUSTOMDATA_TO_GBUFFER)
163           Записывает в Dst.PIXELSHADEROUTPUT_MRT6 значение (Dst.GBUFFER_HAS_PRECSHADOWFACTOR && (!SrcGlobal.SELECTIVE_BASEPASS_OUTPUTS || (Dst.WRITES_PRECSHADOWFACTOR_TO_GBUFFER && !Mat.MATERIAL_SHADINGMODEL_UNLIT)))
165         Иначе
167           Записывает в Dst.PIXELSHADEROUTPUT_MRT4 значение (!SrcGlobal.SELECTIVE_BASEPASS_OUTPUTS || Dst.WRITES_CUSTOMDATA_TO_GBUFFER)
168           Записывает в Dst.PIXELSHADEROUTPUT_MRT5 значение (Dst.GBUFFER_HAS_PRECSHADOWFACTOR && (!SrcGlobal.SELECTIVE_BASEPASS_OUTPUTS || (Dst.WRITES_PRECSHADOWFACTOR_TO_GBUFFER && !Mat.MATERIAL_SHADINGMODEL_UNLIT)))
171       Иначе
173         Записывает в Dst.PIXELSHADEROUTPUT_MRT0 значение true
175         Записывает в Dst.PIXELSHADEROUTPUT_MRT1 значение (Dst.WRITES_VELOCITY_TO_GBUFFER || (Mat.DUAL_SOURCE_COLOR_BLENDING_ENABLED && Dst.MATERIAL_WORKS_WITH_DUAL_SOURCE_COLOR_BLENDING))
178     Иначе
183 Записывает в Dst.PIXELSHADEROUTPUT_A2C значение ((Dst.EDITOR_ALPHA2COVERAGE) != 0)
184 Записывает в Dst.PIXELSHADEROUTPUT_COVERAGE значение (Mat.MATERIALBLENDING_MASKED_USING_COVERAGE && !SrcGlobal.EARLY_Z_PASS_ONLY_MATERIAL_MASKING)
185 Возвращает Dst
```

<a id="sym-1522392"></a>

## SupportShaderPrecisionModifier

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 23 · function

```
bool SupportShaderPrecisionModifier(EShaderPlatform Platform)
```

Возвращает результат IsMobilePlatform с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает IsMobilePlatform(Platform)
```

<a id="sym-1522393"></a>

## FUniformBufferStaticSlotRegistrar::FUniformBufferStaticSlotRegistrar

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 28 · function

```
FUniformBufferStaticSlotRegistrar::FUniformBufferStaticSlotRegistrar(const TCHAR * InName)
```

AST · строки 28–31

```
30 Вызывает FUniformBufferStaticSlotRegistry::Get().RegisterSlot(InName)
```

<a id="sym-1522394"></a>

## FUniformBufferStaticSlotRegistry::Get

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 33 · function

```
FUniformBufferStaticSlotRegistry & FUniformBufferStaticSlotRegistry::Get()
```

Границы Ctags · строки 33–37

```
35 Объявляет — static FUniformBufferStaticSlotRegistry Registry;
36 Возвращает Registry
```

<a id="sym-1522395"></a>

## FUniformBufferStaticSlotRegistry::RegisterSlot

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 39 · function

```
void FUniformBufferStaticSlotRegistry::RegisterSlot(FName SlotName)
```

AST · строки 39–48

```
42 Объявляет — const FUniformBufferStaticSlot Slot = FindSlotByName(SlotName);
44 Если (!IsUniformBufferStaticSlotValid(Slot))
46   Вызывает SlotNames.Emplace(SlotName)
```

<a id="sym-1522396"></a>

## GetGlobalShaderVariableToStructMap

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 53 · function

```
TMap<FName,FName> & GetGlobalShaderVariableToStructMap()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static TMap<FName, FName> GlobalShaderVariableToStructMap;
56 Возвращает GlobalShaderVariableToStructMap
```

<a id="sym-1522397"></a>

## GetLayoutHashStructMap

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 60 · function

```
TMap<uint32,FShaderParametersMetadata * > & GetLayoutHashStructMap()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static TMap<uint32, FShaderParametersMetadata*> GLayoutHashStructMap;
63 Возвращает GLayoutHashStructMap
```

<a id="sym-1522398"></a>

## FShaderParametersMetadata::GetStructList

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 66 · function

```
TLinkedList<FShaderParametersMetadata * > * & FShaderParametersMetadata::GetStructList()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static TLinkedList<FShaderParametersMetadata*>* GUniformStructList = nullptr;
69 Возвращает GUniformStructList
```

<a id="sym-1522399"></a>

## FShaderParametersMetadata::GetNameStructMap

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 72 · function

```
TMap<FHashedName,FShaderParametersMetadata * > & FShaderParametersMetadata::GetNameStructMap()
```

Границы Ctags · строки 72–76

```
74 Объявляет — static TMap<FHashedName, FShaderParametersMetadata*> NameStructMap;
75 Возвращает NameStructMap
```

<a id="sym-1522400"></a>

## FShaderParametersMetadata::GetStringStructMap

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 79 · function

```
TMap<FString,FShaderParametersMetadata * > & FShaderParametersMetadata::GetStringStructMap()
```

Границы Ctags · строки 79–83

```
81 Объявляет — static TMap<FString, FShaderParametersMetadata*> StringStructMap;
82 Возвращает StringStructMap
```

<a id="sym-1522401"></a>

## FShaderParametersMetadata::FMember::GenerateShaderParameterType

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 86 · function

```
void FShaderParametersMetadata::FMember::GenerateShaderParameterType(FString & Result,bool bSupportsPrecisionModifier,EUniformBufferBaseType BaseType,EShaderPrecisionModifier::Type PrecisionModifier,uint32 NumRows,uint32 NumColumns)
```

Границы Ctags · строки 86–128

```
94 Выбор ветви — switch (BaseType)
96   Ветка UBMT_INT32
96     Записывает в Result значение TEXT("int")
96     Выходит из ближайшего цикла или switch — break;
97   Ветка UBMT_UINT32
97     Записывает в Result значение TEXT("uint")
97     Выходит из ближайшего цикла или switch — break;
98   Ветка UBMT_FLOAT32
99     Если (PrecisionModifier == EShaderPrecisionModifier::Float || !bSupportsPrecisionModifier)
101       Записывает в Result значение TEXT("float")
103     Иначе
103       Если (PrecisionModifier == EShaderPrecisionModifier::Half)
105         Записывает в Result значение TEXT("half")
107       Иначе
107         Если (PrecisionModifier == EShaderPrecisionModifier::Fixed)
109           Записывает в Result значение TEXT("fixed")
111     Выходит из ближайшего цикла или switch — break;
112   Ветка UBMT_DESCRIPTOR_RANGE
113     Записывает в Result значение TEXT("FDescriptorRange")
114     Выходит из ближайшего цикла или switch — break;
115   Ветка default
116     Вызывает UE_LOGF(LogShaders, Fatal, "Unrecognized uniform buffer struct member base type.")
117 Операция — ;
120 Если (NumRows > 1)
122   Записывает в Result значение FString::Printf(TEXT("%s%ux%u"), *Result, NumRows, NumColumns)
124 Иначе
124   Если (NumColumns > 1)
126     Записывает в Result значение FString::Printf(TEXT("%s%u"), *Result, NumColumns)
```

<a id="sym-1522402"></a>

## FShaderParametersMetadata::FMember::GenerateShaderParameterType

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 130 · function

```
void FShaderParametersMetadata::FMember::GenerateShaderParameterType(FString & Result,bool bSupportsPrecisionModifier) const
```

Границы Ctags · строки 130–133

```
132 Вызывает GenerateShaderParameterType(Result, bSupportsPrecisionModifier, GetBaseType(), GetPrecision(), GetNumRows(), GetNumColumns())
```

<a id="sym-1522403"></a>

## FShaderParametersMetadata::FMember::GenerateShaderParameterType

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 135 · function

```
void FShaderParametersMetadata::FMember::GenerateShaderParameterType(FString & Result,EShaderPlatform ShaderPlatform) const
```

Границы Ctags · строки 135–138

```
137 Вызывает GenerateShaderParameterType(Result, SupportShaderPrecisionModifier(ShaderPlatform))
```

<a id="sym-1522404"></a>

## FindUniformBufferStructByName

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 140 · function

```
FShaderParametersMetadata * FindUniformBufferStructByName(const TCHAR * StructName)
```

AST · строки 140–143

```
142 Возвращает FindUniformBufferStructByFName(FName(StructName, FNAME_Find))
```

<a id="sym-1522405"></a>

## FindUniformBufferStructByFName

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 145 · function

```
FShaderParametersMetadata * FindUniformBufferStructByFName(FName StructName)
```

AST · строки 145–148

```
147 Возвращает FShaderParametersMetadata::GetNameStructMap().FindRef(StructName)
```

<a id="sym-1522406"></a>

## FindUniformBufferStructByLayoutHash

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 150 · function

```
FShaderParametersMetadata * FindUniformBufferStructByLayoutHash(uint32 Hash)
```

AST · строки 150–153

```
152 Возвращает GetLayoutHashStructMap().FindRef(Hash)
```

<a id="sym-1522407"></a>

## BuildShaderBindingLayout

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 155 · function

```
void BuildShaderBindingLayout(TConstArrayView<FShaderParametersMetadata * > UniformBuffers,EShaderBindingLayoutFlags BaseShaderBindingLayoutFlags,FShaderBindingLayoutContainer & OutShaderBindingLayoutContainer)
```

AST · строки 155–232

```
158 Объявляет — FShaderBindingLayoutContainer::EBindingType BindingType = FShaderBindingLayoutContainer::EBindingType::Bindless;
160 Объявляет — FShaderBindingLayout ShaderBindingLayout;
162 Объявляет — EShaderBindingLayoutFlags ShaderBindingLayoutFlags = BaseShaderBindingLayoutFlags;
165 Обновляет ShaderBindingLayoutFlags операцией |= с EShaderBindingLayoutFlags::BindlessResources | EShaderBindingLayoutFlags::BindlessSamplers
168 Объявляет — bool bBindlessResources = EnumHasAllFlags(ShaderBindingLayoutFlags, EShaderBindingLayoutFlags::BindlessResources);
169 Объявляет — bool bBindlessSamplers = EnumHasAllFlags(ShaderBindingLayoutFlags, EShaderBindingLayoutFlags::BindlessSamplers);
171 Объявляет — TArray<FRHIUniformBufferShaderBindingLayout> UniformBufferEntries;
172 Вызывает UniformBufferEntries.Reserve(UniformBuffers.Num())
174 Объявляет — int32 CurrentCBVResourceIndex = 0;
175 Объявляет — int32 CurrentBaseSRVResourceIndex = bBindlessResources ? -1 : 0;
176 Объявляет — int32 CurrentBaseUAVResourceIndex = bBindlessResources ? -1 : 0;
177 Объявляет — int32 CurrentBaseSamplerResourceIndex = bBindlessSamplers ? -1 : 0;
178 Перебор — for (FShaderParametersMetadata* ShaderParametersMetaData : UniformBuffers)
180   Объявляет — const FRHIUniformBufferLayout& UniformBufferLayout = ShaderParametersMetaData->GetLayout();
181   Вызывает check(UniformBufferLayout.ConstantBufferSize > 0)
183   Объявляет — FRHIUniformBufferShaderBindingLayout& NewEntry = UniformBufferEntries.AddDefaulted_GetRef();
184   Записывает в NewEntry.LayoutName значение UniformBufferLayout.Name
185   Записывает в NewEntry.RegisterSpace значение UE_HLSL_SPACE_STATIC_SHADER_BINDINGS
186   Записывает в NewEntry.CBVResourceIndex значение CurrentCBVResourceIndex
187   Записывает в NewEntry.BaseSRVResourceIndex значение CurrentBaseSRVResourceIndex
188   Записывает в NewEntry.BaseUAVResourceIndex значение CurrentBaseUAVResourceIndex
189   Записывает в NewEntry.BaseSamplerResourceIndex значение CurrentBaseSamplerResourceIndex
192   Операция — CurrentCBVResourceIndex++
195   Если (!bBindlessSamplers)
198     Вызывает check(false)
200   Если (!bBindlessResources)
203     Вызывает check(false)
207 Записывает в ShaderBindingLayout.RHILayout значение FRHIShaderBindingLayout(ShaderBindingLayoutFlags, UniformBufferEntries)
209 Ветка препроцессора — #if WITH_EDITOR
211   Цикл — for (uint8 UniformBufferIndex = 0; UniformBufferIndex < UniformBuffers.Num(); ++UniformBufferIndex)
213     Объявляет — FShaderParametersMetadata* ShaderParametersMetaData = UniformBuffers[UniformBufferIndex];
214     Объявляет — const FString& LayoutName = ShaderParametersMetaData->GetLayout().Name;
215     Объявляет — const FRHIUniformBufferShaderBindingLayout* UniformBufferSBLayout = ShaderBindingLayout.RHILayout.FindEntry(LayoutName);
216     Вызывает check(UniformBufferSBLayout)
218     Объявляет — FString UniformBufferName(ShaderParametersMetaData->GetShaderVariableName());
219     Объявляет — FString NewDeclaration = UE::ShaderParameters::CreateUniformBufferShaderDeclaration(*UniformBufferName, *ShaderParametersMetaData, UniformBufferSBLayout);
220     Вызывает check(!NewDeclaration.IsEmpty())
223     Объявляет — TArray<ANSICHAR>* NewDeclarationAnsi = new TArray<ANSICHAR>;
224     Вызывает ShaderConvertAndStripComments(NewDeclaration, *NewDeclarationAnsi)
225     Объявляет — FThreadSafeSharedAnsiStringPtr UniformBufferDeclarationAnsi = MakeShareable(NewDeclarationAnsi);
227     Вызывает ShaderBindingLayout.SetUniformBufferDeclarationAnsiPtr(ShaderParametersMetaData, UniformBufferDeclarationAnsi)
231 Вызывает OutShaderBindingLayoutContainer.SetLayout(BindingType, ShaderBindingLayout)
```

<a id="sym-1522408"></a>

## FShaderParametersMetadataRegistration::GetInstances

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 235 · function

```
TArray<const FShaderParametersMetadataRegistration * > & FShaderParametersMetadataRegistration::GetInstances()
```

Границы Ctags · строки 235–242

```
237 Если (GShaderParametersMetadataRegistrationInstances == nullptr)
239   Записывает в GShaderParametersMetadataRegistrationInstances значение new TArray<const FShaderParametersMetadataRegistration*>()
241 Возвращает *GShaderParametersMetadataRegistrationInstances
```

<a id="sym-1522409"></a>

## FShaderParametersMetadataRegistration::CommitAll

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 244 · function

```
void FShaderParametersMetadataRegistration::CommitAll()
```

AST · строки 244–251

```
246 Перебор — for (const auto* Instance : GetInstances())
248   Вызывает Instance->LazyShaderParametersMetadataAccessor()
250 Вызывает GetInstances().Empty()
```

<a id="sym-1522410"></a>

## FShaderParametersMetadataRegistration::IsReadyForRegistration

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 253 · function

```
bool FShaderParametersMetadataRegistration::IsReadyForRegistration()
```

AST · строки 253–257

```
255 Возвращает FCommandLine::IsInitialized() /* If cmd is not ready yet, then it's too early for the plugin manager */ && IPluginManager::Get().GetLastCompletedLoadingPhase() >= ELoadingPhase::PostConfigInit
```

<a id="sym-1522411"></a>

## UE_ARRAY_COUNT

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 306 · prototype

```
static_assert (==int32 (EUniformBufferBaseType_Num),"Shader parameter enum does not match name macro name array.") UE_ARRAY_COUNT(kShaderParameterMacroNames)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1522412"></a>

## GetShaderParameterMacroName

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 309 · function

```
const TCHAR * GetShaderParameterMacroName(EUniformBufferBaseType ShaderParameterBaseType)
```

AST · строки 309–313

```
311 Вызывает check(ShaderParameterBaseType != UBMT_INVALID)
312 Возвращает kShaderParameterMacroNames[int32(ShaderParameterBaseType)]
```

<a id="sym-1522413"></a>

## ParseShaderResourceBindingType

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 315 · function

```
EShaderCodeResourceBindingType ParseShaderResourceBindingType(const TCHAR * ShaderType)
```

AST · строки 315–407

```
317 Объявляет — const bool bIsRasterizerOrderedResource = FCString::Strncmp(ShaderType, TEXT("RasterizerOrdered"), 17) == 0;
318 Объявляет — const bool bIsRWResource = FCString::Strncmp(ShaderType, TEXT("RW"), 2) == 0 || bIsRasterizerOrderedResource;
319 Объявляет — const TCHAR* ComparedShaderType = ShaderType + (bIsRWResource ? 2 : 0);
321 Объявляет — int32 ShaderTypeLength = 0;
322 Цикл с условием — while (TCHAR c = ComparedShaderType[ShaderTypeLength])
324   Если (c == ' ' || c == '<')
325     Выходит из ближайшего цикла или switch — break;
326   Операция — ShaderTypeLength++
329 Объявляет — EShaderCodeResourceBindingType BindingType = EShaderCodeResourceBindingType::Invalid;
330 Если (!bIsRWResource && ShaderTypeLength == 12 && FCString::Strncmp(ComparedShaderType, TEXT("SamplerState"), ShaderTypeLength) == 0)
332   Записывает в BindingType значение EShaderCodeResourceBindingType::SamplerState
334 Иначе
334   Если (!bIsRWResource && ShaderTypeLength == 22 && FCString::Strncmp(ComparedShaderType, TEXT("SamplerComparisonState"), ShaderTypeLength) == 0)
336     Записывает в BindingType значение EShaderCodeResourceBindingType::SamplerState
338   Иначе
338     Если (ShaderTypeLength == 9 && FCString::Strncmp(ComparedShaderType, TEXT("Texture2D"), ShaderTypeLength) == 0)
340       Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWTexture2D : EShaderCodeResourceBindingType::Texture2D
342     Иначе
342       Если (ShaderTypeLength == 15 && FCString::Strncmp(ComparedShaderType, TEXT("TextureExternal"), ShaderTypeLength) == 0)
344         Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWTexture2D : EShaderCodeResourceBindingType::Texture2D
346       Иначе
346         Если (ShaderTypeLength == 14 && FCString::Strncmp(ComparedShaderType, TEXT("Texture2DArray"), ShaderTypeLength) == 0)
348           Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWTexture2DArray : EShaderCodeResourceBindingType::Texture2DArray
350         Иначе
350           Если (ShaderTypeLength == 18 && FCString::Strncmp(ComparedShaderType, TEXT("Texture2DMultiView"), ShaderTypeLength) == 0)
352             Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWTexture2DMultiView : EShaderCodeResourceBindingType::Texture2DMultiView
354           Иначе
354             Если (!bIsRWResource && ShaderTypeLength == 11 && FCString::Strncmp(ComparedShaderType, TEXT("Texture2DMS"), ShaderTypeLength) == 0)
356               Записывает в BindingType значение EShaderCodeResourceBindingType::Texture2DMS
358             Иначе
358               Если (ShaderTypeLength == 9 && FCString::Strncmp(ComparedShaderType, TEXT("Texture3D"), ShaderTypeLength) == 0)
360                 Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWTexture3D : EShaderCodeResourceBindingType::Texture3D
362               Иначе
362                 Если (ShaderTypeLength == 11 && FCString::Strncmp(ComparedShaderType, TEXT("TextureCube"), ShaderTypeLength) == 0)
364                   Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWTextureCube : EShaderCodeResourceBindingType::TextureCube
366                 Иначе
366                   Если (!bIsRWResource && ShaderTypeLength == 16 && FCString::Strncmp(ComparedShaderType, TEXT("TextureCubeArray"), ShaderTypeLength) == 0)
368                     Записывает в BindingType значение EShaderCodeResourceBindingType::TextureCubeArray
370                   Иначе
370                     Если (ShaderTypeLength == 15 && FCString::Strncmp(ComparedShaderType, TEXT("TextureMetadata"), ShaderTypeLength) == 0)
372                       Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWTextureMetadata : EShaderCodeResourceBindingType::TextureMetadata
374                     Иначе
374                       Если (ShaderTypeLength == 6 && FCString::Strncmp(ComparedShaderType, TEXT("Buffer"), ShaderTypeLength) == 0)
376                         Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWBuffer : EShaderCodeResourceBindingType::Buffer
378                       Иначе
378                         Если (ShaderTypeLength == 16 && FCString::Strncmp(ComparedShaderType, TEXT("StructuredBuffer"), ShaderTypeLength) == 0)
380                           Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWStructuredBuffer : EShaderCodeResourceBindingType::StructuredBuffer
382                         Иначе
382                           Если (ShaderTypeLength == 17 && FCString::Strncmp(ComparedShaderType, TEXT("ByteAddressBuffer"), ShaderTypeLength) == 0)
384                             Записывает в BindingType значение bIsRWResource ? EShaderCodeResourceBindingType::RWByteAddressBuffer : EShaderCodeResourceBindingType::ByteAddressBuffer
386                           Иначе
386                             Если (!bIsRWResource && ShaderTypeLength == 31 && FCString::Strncmp(ComparedShaderType, TEXT("RaytracingAccelerationStructure"), ShaderTypeLength) == 0)
388                               Записывает в BindingType значение EShaderCodeResourceBindingType::RaytracingAccelerationStructure
390                             Иначе
390                               Если (!bIsRWResource && ShaderTypeLength == 19 && FCString::Strncmp(ComparedShaderType, TEXT("FResourceCollection"), ShaderTypeLength) == 0)
392                                 Записывает в BindingType значение EShaderCodeResourceBindingType::ResourceCollection
394                               Иначе
394                                 Если (!bIsRWResource && ShaderTypeLength == 23 && FCString::Strncmp(ComparedShaderType, TEXT("FIndirectVirtualTexture"), ShaderTypeLength) == 0)
396                                   Записывает в BindingType значение EShaderCodeResourceBindingType::Buffer
398                                 Иначе
398                                   Если (!bIsRWResource && ShaderTypeLength == 16 && FCString::Strncmp(ComparedShaderType, TEXT("FDescriptorRange"), ShaderTypeLength) == 0)
400                                     Записывает в BindingType значение EShaderCodeResourceBindingType::DescriptorRange
402                                   Иначе
402                                     Если (bIsRasterizerOrderedResource)
404                                       Записывает в BindingType значение EShaderCodeResourceBindingType::RasterizerOrderedTexture2D
406 Возвращает BindingType
```

<a id="sym-1522414"></a>

## FUniformBufferMemberAndOffset::FUniformBufferMemberAndOffset

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 412 · function

```
FUniformBufferMemberAndOffset::FUniformBufferMemberAndOffset(const FShaderParametersMetadata & InContainingStruct,const FShaderParametersMetadata::FMember & InMember,int32 InStructOffset)
```

AST · строки 412–416

```
412 Инициализирует — : ContainingStruct(InContainingStruct), Member(InMember), StructOffset(InStructOffset)
416 Пустое тело функции.
```

<a id="sym-1522415"></a>

## FShaderParametersMetadata::FShaderParametersMetadata

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 423 · function

```
FShaderParametersMetadata::FShaderParametersMetadata(EUseCase InUseCase,EUniformBufferBindingFlags InBindingFlags,const TCHAR * InLayoutName,const TCHAR * InStructTypeName,const TCHAR * InShaderVariableName,const TCHAR * InStaticSlotName,const ANSICHAR * InFileName,const int32 InFileLine,uint32 InSize,const TArray<FMember> & InMembers,bool bForceCompleteInitialization,FRHIUniformBufferLayoutInitializer * OutLayoutInitializer,EUsageFlags InUsageFlags)
```

AST с фрагментами · строки 423–515

```
437 Инициализирует — : LayoutName(InLayoutName) , StructTypeName(InStructTypeName) , ShaderVariableName(InShaderVariableName) , StaticSlotName(InStaticSlotName) , ShaderVariableHashedName(InShaderVariableName) , FileName(InFileName) , FileLine(InFileLine) , Size(InSize) , UseCase(InUseCase) , BindingFlags(InBindingFlags) , UsageFlags(InUsageFlags) , Members(InMembers) , GlobalListLink(this)
451 Вызывает checkf(UseCase == EUseCase::UniformBuffer || !EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Static), TEXT("Only uniform buffers can utilize the global binding flag."))
453 Вызывает check(StructTypeName)
454 Если (UseCase == EUseCase::ShaderParameterStruct)
456   Вызывает checkf(!StaticSlotName, TEXT("Only uniform buffers can be tagged with a static slot."))
458   Вызывает check(ShaderVariableName == nullptr)
460 Иначе
462   Вызывает check(ShaderVariableName)
467 Ветка препроцессора — #if VALIDATE_UNIFORM_BUFFER_UNIQUE_NAME
468   Вызывает GetGlobalShaderVariableToStructMap()
470 Вызывает GetLayoutHashStructMap()
471 Вызывает GetStructList()
472 Вызывает GetNameStructMap()
474 Если (UseCase == EUseCase::UniformBuffer && !bForceCompleteInitialization)
477   Вызывает GlobalListLink.LinkHead(GetStructList())
479   Объявляет — FName StructTypeFName(StructTypeName);
481   Вызывает checkSlow(FCString::Strcmp(StructTypeName, *StructTypeFName.GetPlainNameString()) == 0)
482   Вызывает GetNameStructMap().Add(ShaderVariableHashedName, this)
485   Ветка препроцессора — #if VALIDATE_UNIFORM_BUFFER_UNIQUE_NAME
486     Объявляет — FName ShaderVariableFName(ShaderVariableName);
489     Если (FName* StructFName = GetGlobalShaderVariableToStructMap().Find(ShaderVariableFName))
491       Вызывает checkf( false, TEXT("Found duplicate Uniform Buffer shader variable name %s defined by struct %s. Previous definition ") TEXT("found on struct %s. Uniform buffer shader names must be unique to support name-based reflection of ") TEXT("shader source files."), ShaderVariableName, StructTypeName, *StructFName->GetPlainNameString())
501     Вызывает GetGlobalShaderVariableToStructMap().Add(ShaderVariableFName, StructTypeFName)
504 Иначе
506   Ветка препроцессора — #if WITH_EDITOR
507     Вызывает InitializeUniformBufferDeclaration()
513   Вызывает InitializeLayout(OutLayoutInitializer)
```

<a id="sym-1522416"></a>

## FShaderParametersMetadata::~FShaderParametersMetadata

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 517 · function

```
FShaderParametersMetadata::~FShaderParametersMetadata()
```

AST · строки 517–539

```
524 Если (GlobalListLink.IsLinked())
526   Вызывает check(UseCase == EUseCase::UniformBuffer)
527   Вызывает GlobalListLink.Unlink()
528   Вызывает GetNameStructMap().Remove(ShaderVariableHashedName)
530   Ветка препроцессора — #if VALIDATE_UNIFORM_BUFFER_UNIQUE_NAME
531     Вызывает GetGlobalShaderVariableToStructMap().Remove(FName(ShaderVariableName, FNAME_Find))
534   Если (IsLayoutInitialized())
536     Вызывает GetLayoutHashStructMap().Remove(GetLayout().GetHash())
```

<a id="sym-1522417"></a>

## FShaderParametersMetadata::InitializeAllUniformBufferStructs

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 542 · function

```
void FShaderParametersMetadata::InitializeAllUniformBufferStructs()
```

AST · строки 542–564

```
544 Ветка препроцессора — #if WITH_EDITOR
545   Объявляет — TMap<FString, FShaderParametersMetadata*>& StringStructMap = FShaderParametersMetadata::GetStringStructMap();
548 Цикл — for (TLinkedList<FShaderParametersMetadata*>::TIterator StructIt(FShaderParametersMetadata::GetStructList()); StructIt; StructIt.Next())
550   Ветка препроцессора — #if WITH_EDITOR
551     Если (!StructIt->IsUniformBufferDeclarationInitialized())
553       Вызывает StructIt->InitializeUniformBufferDeclaration()
556     Вызывает StringStructMap.Add(StructIt->GetShaderVariableName(), *StructIt)
559   Если (!StructIt->IsLayoutInitialized())
561     Вызывает StructIt->InitializeLayout()
```

<a id="sym-1522418"></a>

## FShaderParametersMetadata::AppendKeyString

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 568 · function

```
void FShaderParametersMetadata::AppendKeyString(FString & OutKeyString) const
```

AST · строки 568–572

```
570 Объявляет — FShaderKeyGenerator KeyGen(OutKeyString);
571 Вызывает Append(KeyGen)
```

<a id="sym-1522419"></a>

## FShaderParametersMetadata::Append

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 574 · function

```
void FShaderParametersMetadata::Append(FShaderKeyGenerator & KeyGen) const
```

AST · строки 574–578

```
576 Вызывает KeyGen.AppendDebugText(TEXT("SPM_"))
577 Вызывает KeyGen.Append(LayoutSignature)
```

<a id="sym-1522420"></a>

## FShaderParametersMetadata::InitializeLayout

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 582 · function

```
void FShaderParametersMetadata::InitializeLayout(FRHIUniformBufferLayoutInitializer * OutLayoutInitializer)
```

AST · строки 582–928

```
584 Вызывает check(!IsLayoutInitialized())
586 Объявляет — FRHIUniformBufferLayoutInitializer LocalLayoutInitializer(LayoutName);
587 Объявляет — FRHIUniformBufferLayoutInitializer& LayoutInitializer = OutLayoutInitializer ? *OutLayoutInitializer : LocalLayoutInitializer;
588 Записывает в LayoutInitializer.ConstantBufferSize значение Size
590 Если (EnumHasAnyFlags(UsageFlags, EUsageFlags::UniformView))
592   Вызывает EnumAddFlags(LayoutInitializer.Flags, ERHIUniformBufferFlags::UniformView)
595 Если (EnumHasAnyFlags(UsageFlags, EUsageFlags::NoEmulatedUniformBuffer|EUsageFlags::UniformView))
597   Вызывает EnumAddFlags(LayoutInitializer.Flags, ERHIUniformBufferFlags::NoEmulatedUniformBuffer)
600 Если (EnumHasAnyFlags(UsageFlags, EUsageFlags::NeedsReflectedMembers))
602   Вызывает EnumAddFlags(LayoutInitializer.Flags, ERHIUniformBufferFlags::NeedsReflectedMembers)
605 Если (EnumHasAnyFlags(UsageFlags, EUsageFlags::BindlessAccessible))
607   Вызывает EnumAddFlags(LayoutInitializer.Flags, ERHIUniformBufferFlags::BindlessAccessible)
610 Если (StaticSlotName)
612   Вызывает checkf(EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Static), TEXT("Uniform buffer of type '%s' and shader name '%s' attempted to reference static slot '%s', but the binding model does not contain 'Global'."), StructTypeName, ShaderVariableName, StaticSlotName)
615   Вызывает checkf(UseCase == EUseCase::UniformBuffer, TEXT("Attempted to assign static slot %s to uniform buffer %s. Static slots are only supported for compile-time uniform buffers."), ShaderVariableName, StaticSlotName)
619   Объявляет — const FUniformBufferStaticSlot StaticSlot = FUniformBufferStaticSlotRegistry::Get().FindSlotByName(StaticSlotName);
621   Вызывает checkf(IsUniformBufferStaticSlotValid(StaticSlot), TEXT("Uniform buffer of type '%s' and shader name '%s' attempted to reference static slot '%s', but the slot could not be found in the registry."), StructTypeName, ShaderVariableName, StaticSlotName)
625   Записывает в LayoutInitializer.StaticSlot значение StaticSlot
626   Записывает в LayoutInitializer.BindingFlags значение BindingFlags
628 Иначе
630   Вызывает checkf(!EnumHasAnyFlags(BindingFlags, EUniformBufferBindingFlags::Static), TEXT("Uniform buffer of type '%s' and shader name '%s' has no binding slot specified, but the binding model specifies 'Global'."), StructTypeName, ShaderVariableName)
634 Объявляет — TArray<FUniformBufferMemberAndOffset> MemberStack;
635 Вызывает MemberStack.Reserve(Members.Num())
636 Цикл — for (int32 MemberIndex = 0; MemberIndex < Members.Num(); MemberIndex++)
638   Вызывает MemberStack.Push(FUniformBufferMemberAndOffset(*this, Members[MemberIndex], 0))
644 Объявляет — const bool bAllowUniformBufferReferences = UseCase == EUseCase::ShaderParameterStruct;
647 Объявляет — const bool bAllowResourceArrays = UseCase == EUseCase::ShaderParameterStruct;
650 Объявляет — const bool bAllowStructureInlining = UseCase == EUseCase::ShaderParameterStruct || UseCase == EUseCase::UniformBuffer;
652 Объявляет — bool bHasNonGraphOutputs = false;
654 Цикл — for (int32 i = 0; i < MemberStack.Num(); ++i)
656   Объявляет — const FShaderParametersMetadata& CurrentStruct = MemberStack[i].ContainingStruct;
657   Объявляет — const FMember& CurrentMember = MemberStack[i].Member;
659   Объявляет — EUniformBufferBaseType BaseType = CurrentMember.GetBaseType();
660   Объявляет — const uint32 ArraySize = CurrentMember.GetNumElements();
661   Объявляет — const FShaderParametersMetadata* ChildStruct = CurrentMember.GetStructMetadata();
662   Объявляет — const TCHAR* ShaderType = CurrentMember.GetShaderType();
664   Объявляет — const bool bIsArray = ArraySize > 0;
665   Объявляет — const bool bIsRHIResource = IsShaderParameterTypeReadOnlyRHIResource(BaseType);
666   Объявляет — const bool bIsRDGResource = IsRDGResourceReferenceShaderParameterType(BaseType);
667   Объявляет — const bool bIsVariableNativeType = CurrentMember.IsVariableNativeType();
669   Обновляет bHasNonGraphOutputs операцией |= с (BaseType == UBMT_UAV)
671   Если (DO_CHECK)
673     Объявляет — auto GetMemberErrorPrefix = [&]() { return FString::Printf( TEXT("%s(%i): Shader parameter %s::%s error:\n"), ANSI_TO_TCHAR(CurrentStruct.GetFileName()), CurrentMember.GetFileLine(), CurrentStruct.GetStructTypeName(), CurrentMember.GetName()); };
683     Если (BaseType == UBMT_BOOL)
685       Вызывает UE_LOGF(LogRendererCore, Fatal, "%lsbool are actually illegal in shader parameter structure, " "because bool type in HLSL means using scalar register to store binary information. " "Boolean information should always be packed explicitly in bitfield to reduce memory footprint, " "and use HLSL comparison operators to translate into clean SGPR, to have minimal VGPR footprint.", *GetMemberErrorPrefix())
689     Если (BaseType == UBMT_REFERENCED_STRUCT || BaseType == UBMT_RDG_UNIFORM_BUFFER)
691       Вызывает check(ChildStruct)
693       Если (!bAllowUniformBufferReferences)
695         Вызывает UE_LOGF(LogRendererCore, Fatal, "%lsShader parameter struct reference can only be done in shader parameter structs.", *GetMemberErrorPrefix())
698     Иначе
698       Если (BaseType == UBMT_NESTED_STRUCT || BaseType == UBMT_INCLUDED_STRUCT)
700         Вызывает check(ChildStruct)
702         Если (!bAllowStructureInlining)
704           Вызывает UE_LOGF(LogRendererCore, Fatal, "%lsShader parameter struct is not known inline other structures.", *GetMemberErrorPrefix())
706         Иначе
706           Если (ChildStruct->GetUseCase() != EUseCase::ShaderParameterStruct && UseCase == EUseCase::ShaderParameterStruct)
708             Вызывает UE_LOGF(LogRendererCore, Fatal, "%lsCan only nest or include shader parameter struct define with BEGIN_SHADER_PARAMETER_STRUCT(), but %ls is not.", *GetMemberErrorPrefix(), ChildStruct->GetStructTypeName())
712     Если (UseCase != EUseCase::ShaderParameterStruct && IsShaderParameterTypeIgnoredByRHI(BaseType))
714       Вызывает UE_LOGF(LogRendererCore, Fatal, "Shader parameter %ls is not allowed in a uniform buffer.", *GetMemberErrorPrefix())
717     Объявляет — const bool bTypeCanBeArray = (bAllowResourceArrays && (bIsRHIResource || bIsRDGResource)) || bIsVariableNativeType || BaseType == UBMT_NESTED_STRUCT;
718     Если (bIsArray && !bTypeCanBeArray)
720       Вызывает UE_LOGF(LogRendererCore, Fatal, "%lsNot allowed to be an array.", *GetMemberErrorPrefix())
724     Если (bIsRHIResource || (bIsRDGResource && !IsRDGResourceAccessType(BaseType) && BaseType != UBMT_RDG_UNIFORM_BUFFER))
726       Объявляет — EShaderCodeResourceBindingType BindingType = ParseShaderResourceBindingType(ShaderType);
728       Если (BindingType == EShaderCodeResourceBindingType::Invalid)
730         Вызывает UE_LOGF(LogRendererCore, Warning, "%lsUnknown shader parameter type %ls.", *GetMemberErrorPrefix(), ShaderType)
733       Объявляет — bool bIsValidBindingType = false;
734       Если (BindingType == EShaderCodeResourceBindingType::SamplerState)
736         Записывает в bIsValidBindingType значение (BaseType == UBMT_SAMPLER)
738       Иначе
738         Если ( BindingType == EShaderCodeResourceBindingType::Texture2D || BindingType == EShaderCodeResourceBindingType::Texture2DArray || BindingType == EShaderCodeResourceBindingType::Texture2DMultiView || BindingType == EShaderCodeResourceBindingType::Texture2DMS || BindingType == EShaderCodeResourceBindingType::Texture3D || BindingType == EShaderCodeResourceBindingType::TextureCube || BindingType == EShaderCodeResourceBindingType::TextureCubeArray)
747           Записывает в bIsValidBindingType значение ( BaseType == UBMT_TEXTURE || BaseType == UBMT_SRV || BaseType == UBMT_RDG_TEXTURE || BaseType == UBMT_RDG_TEXTURE_SRV || BaseType == UBMT_RDG_TEXTURE_NON_PIXEL_SRV)
754         Иначе
754           Если (BindingType == EShaderCodeResourceBindingType::TextureMetadata)
756             Записывает в bIsValidBindingType значение ( BaseType == UBMT_SRV || BaseType == UBMT_RDG_TEXTURE_SRV || BaseType == UBMT_RDG_TEXTURE_NON_PIXEL_SRV)
761           Иначе
761             Если ( BindingType == EShaderCodeResourceBindingType::Buffer || BindingType == EShaderCodeResourceBindingType::StructuredBuffer || BindingType == EShaderCodeResourceBindingType::ByteAddressBuffer)
766               Записывает в bIsValidBindingType значение ( BaseType == UBMT_SRV || BaseType == UBMT_RDG_BUFFER_SRV)
770             Иначе
770               Если (BindingType == EShaderCodeResourceBindingType::RaytracingAccelerationStructure)
772                 Записывает в bIsValidBindingType значение ( BaseType == UBMT_SRV || BaseType == UBMT_RDG_BUFFER_SRV)
776               Иначе
776                 Если ( BindingType == EShaderCodeResourceBindingType::RWTexture2D || BindingType == EShaderCodeResourceBindingType::RWTexture2DArray || BindingType == EShaderCodeResourceBindingType::RWTexture2DMultiView || BindingType == EShaderCodeResourceBindingType::RWTexture3D || BindingType == EShaderCodeResourceBindingType::RWTextureCube || BindingType == EShaderCodeResourceBindingType::RWTextureMetadata || BindingType == EShaderCodeResourceBindingType::RasterizerOrderedTexture2D)
785                   Записывает в bIsValidBindingType значение ( BaseType == UBMT_UAV || BaseType == UBMT_RDG_TEXTURE_UAV)
789                 Иначе
789                   Если ( BindingType == EShaderCodeResourceBindingType::RWBuffer || BindingType == EShaderCodeResourceBindingType::RWStructuredBuffer || BindingType == EShaderCodeResourceBindingType::RWByteAddressBuffer)
794                     Записывает в bIsValidBindingType значение ( BaseType == UBMT_UAV || BaseType == UBMT_RDG_BUFFER_UAV)
798                   Иначе
798                     Если (BindingType == EShaderCodeResourceBindingType::ResourceCollection)
800                       Записывает в bIsValidBindingType значение BaseType == UBMT_RESOURCE_COLLECTION
802                     Иначе
802                       Если (BindingType == EShaderCodeResourceBindingType::DescriptorRange)
804                         Записывает в bIsValidBindingType значение BaseType == UBMT_DESCRIPTOR_RANGE
806                       Иначе
811       Если (!bIsValidBindingType)
813         Объявляет — const TCHAR* CurrentMacroName = GetShaderParameterMacroName(BaseType);
814         Вызывает UE_LOGF( LogRendererCore, Warning, "%lsUnable to bind a shader parameter type %ls with a %ls.", *GetMemberErrorPrefix(), ShaderType, CurrentMacroName)
822   Если (bHasNonGraphOutputs)
824     Вызывает EnumAddFlags(LayoutInitializer.Flags, ERHIUniformBufferFlags::HasNonGraphOutputs)
827   Если (IsShaderParameterTypeForUniformBufferLayout(BaseType))
829     Цикл — for (uint32 ArrayElementId = 0; ArrayElementId < (bIsArray ? ArraySize : 1u); ArrayElementId++)
831       Объявляет — const uint32 AbsoluteMemberOffset = CurrentMember.GetOffset() + MemberStack[i].StructOffset + ArrayElementId * SHADER_PARAMETER_POINTER_ALIGNMENT;
832       Вызывает check(AbsoluteMemberOffset < (1u << (sizeof(FRHIUniformBufferResourceInitializer::MemberOffset) * 8)))
833       Объявляет — const FRHIUniformBufferResourceInitializer ResourceParameter{ uint16(AbsoluteMemberOffset), BaseType };
835       Вызывает LayoutInitializer.Resources.Add(ResourceParameter)
837       Если (IsRDGTextureReferenceShaderParameterType(BaseType) || BaseType == UBMT_RENDER_TARGET_BINDING_SLOTS)
839         Вызывает LayoutInitializer.GraphResources.Add(ResourceParameter)
840         Вызывает LayoutInitializer.GraphTextures.Add(ResourceParameter)
842         Если (BaseType == UBMT_RENDER_TARGET_BINDING_SLOTS)
844           Вызывает checkf(!LayoutInitializer.HasRenderTargets(), TEXT("Shader parameter struct %s has multiple render target binding slots."), GetStructTypeName())
845           Записывает в LayoutInitializer.RenderTargetsOffset значение ResourceParameter.MemberOffset
848       Иначе
848         Если (IsRDGBufferReferenceShaderParameterType(BaseType))
850           Вызывает LayoutInitializer.GraphResources.Add(ResourceParameter)
851           Вызывает LayoutInitializer.GraphBuffers.Add(ResourceParameter)
853         Иначе
853           Если (BaseType == UBMT_RDG_UNIFORM_BUFFER)
855             Вызывает LayoutInitializer.GraphResources.Add(ResourceParameter)
856             Вызывает LayoutInitializer.GraphUniformBuffers.Add(ResourceParameter)
858           Иначе
858             Если (BaseType == UBMT_REFERENCED_STRUCT)
860               Вызывает LayoutInitializer.UniformBuffers.Add(ResourceParameter)
865   Если (ChildStruct && BaseType != UBMT_REFERENCED_STRUCT && BaseType != UBMT_RDG_UNIFORM_BUFFER)
867     Цикл — for (uint32 ArrayElementId = 0; ArrayElementId < (bIsArray ? ArraySize : 1u); ArrayElementId++)
869       Объявляет — int32 AbsoluteStructOffset = CurrentMember.GetOffset() + MemberStack[i].StructOffset + ArrayElementId * ChildStruct->GetSize();
871       Цикл — for (int32 StructMemberIndex = 0; StructMemberIndex < ChildStruct->Members.Num(); StructMemberIndex++)
873         Объявляет — const FMember& StructMember = ChildStruct->Members[StructMemberIndex];
874         Вызывает MemberStack.Insert(FUniformBufferMemberAndOffset(*ChildStruct, StructMember, AbsoluteStructOffset), i + 1 + StructMemberIndex)
880 Объявляет — const auto ByMemberOffset = []( const FRHIUniformBufferResourceInitializer& A, const FRHIUniformBufferResourceInitializer& B) { return A.MemberOffset < B.MemberOffset; };
887 Объявляет — const auto ByTypeThenMemberOffset = []( const FRHIUniformBufferResourceInitializer& A, const FRHIUniformBufferResourceInitializer& B) { if (A.MemberType == B.MemberType) { return A.MemberOffset < B.MemberOffset; } return A.MemberType < B.MemberType; };
898 Вызывает LayoutInitializer.Resources.Sort(ByMemberOffset)
899 Вызывает LayoutInitializer.GraphResources.Sort(ByMemberOffset)
900 Вызывает LayoutInitializer.GraphTextures.Sort(ByTypeThenMemberOffset)
901 Вызывает LayoutInitializer.GraphBuffers.Sort(ByTypeThenMemberOffset)
902 Вызывает LayoutInitializer.GraphUniformBuffers.Sort(ByMemberOffset)
903 Вызывает LayoutInitializer.UniformBuffers.Sort(ByMemberOffset)
906 Вызывает LayoutInitializer.ComputeHash()
910 Объявляет — TMemoryHasher<FXxHash64Builder, FXxHash64> FastHasher;
911 Вызывает HashLayout(FastHasher)
912 Записывает в LayoutHash значение (uint32)FastHasher.Finalize().Hash
915 Если (UseCase == EUseCase::UniformBuffer)
917   Вызывает GetLayoutHashStructMap().Emplace(LayoutInitializer.GetHash(), this)
920 Записывает в Layout значение RHICreateUniformBufferLayout(LayoutInitializer)
922 Ветка препроцессора — #if WITH_EDITOR
924   Объявляет — FMemoryHasherBlake3 Hasher;
925   Вызывает HashLayout(Hasher)
926   Записывает в LayoutSignature значение Hasher.Finalize()
```

<a id="sym-1522421"></a>

## FShaderParametersMetadata::InitializeLayout::__anona7f9dee40102

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 674 · function

```
FShaderParametersMetadata::InitializeLayout::__anona7f9dee40102()
```

Лямбда AST · строки 674–681

```
673 Захват лямбды — [&]
675 Возвращает FString::Printf( TEXT("%s(%i): Shader parameter %s::%s error:\n"), ANSI_TO_TCHAR(CurrentStruct.GetFileName()), CurrentMember.GetFileLine(), CurrentStruct.GetStructTypeName(), CurrentMember.GetName())
```

<a id="sym-1522422"></a>

## FShaderParametersMetadata::InitializeLayout::__anona7f9dee40202

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 883 · function

```
FShaderParametersMetadata::InitializeLayout::__anona7f9dee40202( const FRHIUniformBufferResourceInitializer& A, const FRHIUniformBufferResourceInitializer& B)
```

Лямбда AST · строки 883–885

```
880 Захват лямбды — []
884 Возвращает A.MemberOffset < B.MemberOffset
```

<a id="sym-1522423"></a>

## FShaderParametersMetadata::InitializeLayout::__anona7f9dee40302

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 890 · function

```
FShaderParametersMetadata::InitializeLayout::__anona7f9dee40302( const FRHIUniformBufferResourceInitializer& A, const FRHIUniformBufferResourceInitializer& B)
```

Лямбда AST · строки 890–896

```
887 Захват лямбды — []
891 Если (A.MemberType == B.MemberType)
893   Возвращает A.MemberOffset < B.MemberOffset
895 Возвращает A.MemberType < B.MemberType
```

<a id="sym-1522424"></a>

## FShaderParametersMetadata::GetNestedStructs

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 931 · function

```
void FShaderParametersMetadata::GetNestedStructs(TArray<const FShaderParametersMetadata * > & OutNestedStructs) const
```

AST · строки 931–945

```
933 Цикл — for (int32 i = 0; i < Members.Num(); ++i)
935   Объявляет — const FMember& CurrentMember = Members[i];
937   Объявляет — const FShaderParametersMetadata* MemberStruct = CurrentMember.GetStructMetadata();
939   Если (MemberStruct)
941     Вызывает OutNestedStructs.Add(MemberStruct)
942     Вызывает MemberStruct->GetNestedStructs(OutNestedStructs)
```

<a id="sym-1522425"></a>

## CacheResourceTableEntriesRecursive

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 953 · function

```
uint32 CacheResourceTableEntriesRecursive(const TArray<FShaderParametersMetadata::FMember> & Members,const TCHAR * UniformBufferName,FResourceTableEntryString & Prefix,uint16 & ResourceIndex,TCHAR * & MemberNameBuffer,TArray<FUniformResourceEntry> * Entries)
```

AST · строки 953–1029

```
956 Объявляет — uint32 MemberNameBufferCount = 0;
957 Объявляет — uint32 OriginalPrefixLength = Prefix.Len();
959 Объявляет — uint32 UniformBufferNameLength = FCString::Strlen(UniformBufferName);
960 Вызывает check(UniformBufferNameLength <= UINT8_MAX)
962 Перебор — for (const FShaderParametersMetadata::FMember& Member : Members)
964   Объявляет — const EUniformBufferBaseType BaseType = Member.GetBaseType();
965   Объявляет — const uint32 NumElements = Member.GetNumElements();
967   Если (IsShaderParameterTypeForUniformBufferLayout(BaseType))
970     Вызывает Prefix.Append(Member.GetName())
971     Объявляет — uint32 StringStorageCount = Prefix.Len() + 1;
972     Если (MemberNameBuffer)
974       Вызывает FCString::Strncpy(MemberNameBuffer, Prefix.ToString(), StringStorageCount)
976       Вызывает check(Entries)
977       Вызывает Entries->Add({ MemberNameBuffer, (uint8)UniformBufferNameLength, BaseType, ResourceIndex })
984       Обновляет MemberNameBuffer операцией += с StringStorageCount
987     Обновляет MemberNameBufferCount операцией += с StringStorageCount
988     Операция — ResourceIndex++
989     Вызывает Prefix.RemoveSuffix(Prefix.Len() - OriginalPrefixLength)
991   Иначе
991     Если (BaseType == UBMT_NESTED_STRUCT && NumElements == 0)
993       Вызывает check(Member.GetStructMetadata())
996       Вызывает Prefix.Append(Member.GetName())
997       Вызывает Prefix.AppendChar('_')
998       Обновляет MemberNameBufferCount операцией += с CacheResourceTableEntriesRecursive(Member.GetStructMetadata()->GetMembers(), UniformBufferName, Prefix, ResourceIndex, MemberNameBuffer, Entries)
999       Вызывает Prefix.RemoveSuffix(Prefix.Len() - OriginalPrefixLength)
1001     Иначе
1001       Если (BaseType == UBMT_NESTED_STRUCT && NumElements > 0)
1004         Вызывает Prefix.Append(Member.GetName())
1005         Вызывает Prefix.AppendChar('_')
1006         Объявляет — uint32 PrefixLengthMinusArrayIndex = Prefix.Len();
1008         Цикл — for (uint32 ArrayElementId = 0; ArrayElementId < NumElements; ArrayElementId++)
1010           Вызывает check(Member.GetStructMetadata())
1011           Вызывает Prefix.Appendf(TEXT("%u"), ArrayElementId)
1012           Вызывает Prefix.AppendChar('_')
1013           Обновляет MemberNameBufferCount операцией += с CacheResourceTableEntriesRecursive(Member.GetStructMetadata()->GetMembers(), UniformBufferName, Prefix, ResourceIndex, MemberNameBuffer, Entries)
1015           Вызывает Prefix.RemoveSuffix(Prefix.Len() - PrefixLengthMinusArrayIndex)
1018         Вызывает Prefix.RemoveSuffix(Prefix.Len() - OriginalPrefixLength)
1020       Иначе
1020         Если (BaseType == UBMT_INCLUDED_STRUCT)
1022           Вызывает check(Member.GetStructMetadata())
1023           Вызывает check(NumElements == 0)
1024           Обновляет MemberNameBufferCount операцией += с CacheResourceTableEntriesRecursive(Member.GetStructMetadata()->GetMembers(), UniformBufferName, Prefix, ResourceIndex, MemberNameBuffer, Entries)
1028 Возвращает MemberNameBufferCount
```

<a id="sym-1522426"></a>

## FShaderParametersMetadata::InitializeUniformBufferDeclaration

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 1031 · function

```
void FShaderParametersMetadata::InitializeUniformBufferDeclaration()
```

AST с фрагментами · строки 1031–1074

```
1033 Если (UseCase != EUseCase::ShaderParameterStruct)
1035   Объявляет — FString* NewDeclaration = new FString(UE::ShaderParameters::CreateUniformBufferShaderDeclaration(ShaderVariableName, *this, nullptr));
1036   Вызывает check(!NewDeclaration->IsEmpty())
1038   Записывает в UniformBufferDeclaration значение MakeShareable(NewDeclaration)
1041   Объявляет — TArray<ANSICHAR>* NewDeclarationAnsi = new TArray<ANSICHAR>;
1042   Вызывает ShaderConvertAndStripComments(*NewDeclaration, *NewDeclarationAnsi)
1043   Записывает в UniformBufferDeclarationAnsi значение MakeShareable(NewDeclarationAnsi)
1046   Объявляет — FResourceTableEntryString Prefix;
1047   Вызывает Prefix.Append(ShaderVariableName)
1048   Вызывает Prefix.AppendChar('_')
1051   Объявляет — uint16 ResourceIndex = 0;
1052   Объявляет — TCHAR* Buffer = nullptr;
1053   Объявляет — uint32 BufferCount = CacheResourceTableEntriesRecursive(Members, ShaderVariableName, Prefix, ResourceIndex, Buffer, nullptr);
1056   Объявляет — TArray<TCHAR>* MemberNameBufferAllocation = new TArray<TCHAR>();
1057   Вызывает MemberNameBufferAllocation->SetNumZeroed(BufferCount)
1058   Вызывает ResourceTableCache.Reserve(ResourceIndex)
1060   Записывает в ResourceIndex значение 0
1061   Записывает в Buffer значение MemberNameBufferAllocation->GetData()
1062   Вызывает CacheResourceTableEntriesRecursive(Members, ShaderVariableName, Prefix, ResourceIndex, Buffer, &ResourceTableCache)
1064   Записывает в MemberNameBuffer значение MakeShareable(MemberNameBufferAllocation)
1067   Записывает в UniformBufferPath значение FString::Printf(TEXT("/Engine/Generated/UniformBuffers/%s.ush"), ShaderVariableName)
1068   Записывает в UniformBufferInclude значение FString::Printf(TEXT("#include \"/Engine/Generated/UniformBuffers/%s.ush\"") HLSL_LINE_TERMINATOR, ShaderVariableName)
1071   Записывает в UniformBufferPathHash значение GetTypeHash(UniformBufferPath)
1072   Записывает в ShaderVariableNameHash значение GetTypeHash(FStringView(ShaderVariableName))
```

<a id="sym-1522427"></a>

## FShaderParametersMetadata::AddResourceTableEntries

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 1076 · function

```
void FShaderParametersMetadata::AddResourceTableEntries(FShaderResourceTableMap & ResourceTableMap,TMap<FString,FUniformBufferEntry> & UniformBufferMap) const
```

AST · строки 1076–1096

```
1078 Вызывает ResourceTableMap.Resources.Append(ResourceTableCache)
1080 Объявляет — FUniformBufferEntry UniformBufferEntry;
1081 Записывает в UniformBufferEntry.StaticSlotName значение StaticSlotName
1082 Записывает в UniformBufferEntry.MemberNameBuffer значение MemberNameBuffer
1083 Записывает в UniformBufferEntry.LayoutHash значение IsLayoutInitialized() ? GetLayout().GetHash() : 0
1084 Записывает в UniformBufferEntry.BindingFlags значение BindingFlags
1086 Если (EnumHasAnyFlags(UsageFlags, EUsageFlags::NoEmulatedUniformBuffer | EUsageFlags::UniformView))
1088   Вызывает EnumAddFlags(UniformBufferEntry.Flags, ERHIUniformBufferFlags::NoEmulatedUniformBuffer)
1090 Если (EnumHasAnyFlags(UsageFlags, EUsageFlags::NeedsReflectedMembers))
1092   Вызывает EnumAddFlags(UniformBufferEntry.Flags, ERHIUniformBufferFlags::NeedsReflectedMembers)
1095 Вызывает UniformBufferMap.AddByHash(ShaderVariableNameHash, ShaderVariableName, UniformBufferEntry)
```

<a id="sym-1522428"></a>

## FShaderParametersMetadata::FindMemberFromOffset

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 1100 · function

```
void FShaderParametersMetadata::FindMemberFromOffset(uint16 MemberOffset,const FShaderParametersMetadata ** OutContainingStruct,const FShaderParametersMetadata::FMember ** OutMember,int32 * ArrayElementId,FString * NamePrefix) const
```

AST · строки 1100–1172

```
1102 Вызывает check(MemberOffset < GetSize())
1104 Перебор — for (const FMember& Member : Members)
1106   Объявляет — EUniformBufferBaseType BaseType = Member.GetBaseType();
1107   Объявляет — uint32 NumElements = Member.GetNumElements();
1109   Если ((BaseType == UBMT_NESTED_STRUCT && NumElements == 0) || BaseType == UBMT_INCLUDED_STRUCT)
1111     Объявляет — const FShaderParametersMetadata* SubStruct = Member.GetStructMetadata();
1112     Если (MemberOffset < (Member.GetOffset() + SubStruct->GetSize()))
1114       Если (NamePrefix)
1116         Записывает в *NamePrefix значение FString::Printf(TEXT("%s%s::"), **NamePrefix, Member.GetName())
1119       Возвращает SubStruct->FindMemberFromOffset(MemberOffset - Member.GetOffset(), OutContainingStruct, OutMember, ArrayElementId, NamePrefix)
1122   Иначе
1122     Если (BaseType == UBMT_NESTED_STRUCT && NumElements > 0)
1124       Объявляет — const FShaderParametersMetadata* SubStruct = Member.GetStructMetadata();
1125       Объявляет — uint32 StructSize = SubStruct->GetSize();
1127       Объявляет — uint16 ArrayStartOffset = Member.GetOffset();
1128       Объявляет — uint16 ArrayEndOffset = ArrayStartOffset + SubStruct->GetSize() * NumElements;
1130       Если (MemberOffset >= ArrayStartOffset && MemberOffset < ArrayEndOffset)
1132         Объявляет — uint32 MemberOffsetInArray = MemberOffset - ArrayStartOffset;
1133         Вызывает check((MemberOffsetInArray % StructSize) == 0)
1135         Объявляет — uint32 MemberPosInStructArray = MemberOffsetInArray / StructSize;
1136         Объявляет — uint32 MemberOffsetInStructElement = MemberOffsetInArray - MemberPosInStructArray * StructSize;
1138         Если (NamePrefix)
1140           Записывает в *NamePrefix значение FString::Printf(TEXT("%s%s[%u]::"), **NamePrefix, Member.GetName(), MemberPosInStructArray)
1143         Возвращает SubStruct->FindMemberFromOffset(MemberOffsetInStructElement, OutContainingStruct, OutMember, ArrayElementId, NamePrefix)
1146     Иначе
1146       Если (NumElements > 0 && ( IsShaderParameterTypeReadOnlyRHIResource(BaseType) || IsRDGResourceReferenceShaderParameterType(BaseType)))
1150         Объявляет — uint16 ArrayStartOffset = Member.GetOffset();
1151         Объявляет — uint16 ArrayEndOffset = ArrayStartOffset + SHADER_PARAMETER_POINTER_ALIGNMENT * NumElements;
1153         Если (MemberOffset >= ArrayStartOffset && MemberOffset < ArrayEndOffset)
1155           Вызывает check((MemberOffset % SHADER_PARAMETER_POINTER_ALIGNMENT) == 0)
1156           Записывает в *OutContainingStruct значение this
1157           Записывает в *OutMember значение &Member
1158           Записывает в *ArrayElementId значение (MemberOffset - ArrayStartOffset) / SHADER_PARAMETER_POINTER_ALIGNMENT
1159           Завершает вызов без значения
1162       Иначе
1162         Если (Member.GetOffset() == MemberOffset)
1164           Записывает в *OutContainingStruct значение this
1165           Записывает в *OutMember значение &Member
1166           Записывает в *ArrayElementId значение 0
1167           Завершает вызов без значения
1171 Вызывает checkf(0, TEXT("Looks like this offset is invalid."))
```

<a id="sym-1522429"></a>

## FShaderParametersMetadata::GetFullMemberCodeName

Source/Runtime/RenderCore/Private/ShaderParameterMetadata.cpp, строка 1174 · function

```
FString FShaderParametersMetadata::GetFullMemberCodeName(uint16 MemberOffset) const
```

AST · строки 1174–1189

```
1176 Объявляет — const FShaderParametersMetadata* MemberContainingStruct = nullptr;
1177 Объявляет — const FShaderParametersMetadata::FMember* Member = nullptr;
1178 Объявляет — int32 ArrayElementId = 0;
1179 Объявляет — FString NamePrefix;
1180 Вызывает FindMemberFromOffset(MemberOffset, &MemberContainingStruct, &Member, &ArrayElementId, &NamePrefix)
1182 Объявляет — FString MemberName = FString::Printf(TEXT("%s%s"), *NamePrefix, Member->GetName());
1183 Если (Member->GetNumElements() > 0)
1185   Записывает в MemberName значение FString::Printf(TEXT("%s%s[%d]"), *NamePrefix, Member->GetName(), ArrayElementId)
1188 Возвращает MemberName
```

<a id="sym-1522430"></a>

## FShaderParametersMetadataBuilder::AddReferencedStruct

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 5 · function

```
void FShaderParametersMetadataBuilder::AddReferencedStruct(const TCHAR * Name,const FShaderParametersMetadata * StructMetadata,EShaderPrecisionModifier::Type Precision)
```

AST · строки 5–27

```
11 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_STRUCT_ALIGNMENT)
13 Вызывает Members.Emplace( Name, StructMetadata->GetStructTypeName(), __LINE__, NextMemberOffset, UBMT_REFERENCED_STRUCT, Precision, 1, 1, 0, StructMetadata )
26 Обновляет NextMemberOffset операцией += с Align(StructMetadata->GetSize(), SHADER_PARAMETER_STRUCT_ALIGNMENT)
```

<a id="sym-1522431"></a>

## FShaderParametersMetadataBuilder::AddIncludedStruct

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 29 · function

```
void FShaderParametersMetadataBuilder::AddIncludedStruct(const FShaderParametersMetadata * StructMetadata,EShaderPrecisionModifier::Type Precision)
```

AST · строки 29–50

```
34 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_STRUCT_ALIGNMENT)
36 Вызывает Members.Emplace( TEXT(""), StructMetadata->GetStructTypeName(), __LINE__, NextMemberOffset, UBMT_INCLUDED_STRUCT, Precision, 1, 1, 0, StructMetadata )
49 Обновляет NextMemberOffset операцией += с Align(StructMetadata->GetSize(), SHADER_PARAMETER_STRUCT_ALIGNMENT)
```

<a id="sym-1522432"></a>

## FShaderParametersMetadataBuilder::AddNestedStruct

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 52 · function

```
uint32 FShaderParametersMetadataBuilder::AddNestedStruct(const TCHAR * Name,const FShaderParametersMetadata * StructMetadata,EShaderPrecisionModifier::Type Precision)
```

AST · строки 52–76

```
58 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_STRUCT_ALIGNMENT)
59 Объявляет — const uint32 ThisMemberOffset = NextMemberOffset;
61 Вызывает Members.Emplace( Name, TEXT(""), __LINE__, NextMemberOffset, UBMT_NESTED_STRUCT, Precision, 1, 1, 0, StructMetadata )
74 Обновляет NextMemberOffset операцией += с Align(StructMetadata->GetSize(), SHADER_PARAMETER_STRUCT_ALIGNMENT)
75 Возвращает ThisMemberOffset
```

<a id="sym-1522433"></a>

## FShaderParametersMetadataBuilder::AddBufferSRV

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 78 · function

```
void FShaderParametersMetadataBuilder::AddBufferSRV(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision)
```

AST · строки 78–100

```
84 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_POINTER_ALIGNMENT)
86 Вызывает Members.Emplace( Name, ShaderType, __LINE__, NextMemberOffset, UBMT_SRV, Precision, TShaderResourceParameterTypeInfo<FRHIShaderResourceView*>::NumRows, TShaderResourceParameterTypeInfo<FRHIShaderResourceView*>::NumColumns, TShaderResourceParameterTypeInfo<FRHIShaderResourceView*>::NumElements, TShaderResourceParameterTypeInfo<FRHIShaderResourceView*>::GetStructMetadata() )
99 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
```

<a id="sym-1522434"></a>

## FShaderParametersMetadataBuilder::AddBufferUAV

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 102 · function

```
void FShaderParametersMetadataBuilder::AddBufferUAV(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision)
```

AST · строки 102–124

```
108 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_POINTER_ALIGNMENT)
110 Вызывает Members.Emplace( Name, ShaderType, __LINE__, NextMemberOffset, UBMT_UAV, Precision, TShaderResourceParameterTypeInfo<FRHIUnorderedAccessView*>::NumRows, TShaderResourceParameterTypeInfo<FRHIUnorderedAccessView*>::NumColumns, TShaderResourceParameterTypeInfo<FRHIUnorderedAccessView*>::NumElements, TShaderResourceParameterTypeInfo<FRHIUnorderedAccessView*>::GetStructMetadata() )
123 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
```

<a id="sym-1522435"></a>

## FShaderParametersMetadataBuilder::AddRDGBufferSRV

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 126 · function

```
void FShaderParametersMetadataBuilder::AddRDGBufferSRV(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision)
```

AST · строки 126–148

```
132 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_POINTER_ALIGNMENT)
134 Вызывает Members.Emplace( Name, ShaderType, __LINE__, NextMemberOffset, UBMT_RDG_BUFFER_SRV, Precision, TShaderResourceParameterTypeInfo<FRDGBufferSRV*>::NumRows, TShaderResourceParameterTypeInfo<FRDGBufferSRV*>::NumColumns, TShaderResourceParameterTypeInfo<FRDGBufferSRV*>::NumElements, TShaderResourceParameterTypeInfo<FRDGBufferSRV*>::GetStructMetadata() )
147 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
```

<a id="sym-1522436"></a>

## FShaderParametersMetadataBuilder::AddRDGBufferUAV

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 150 · function

```
void FShaderParametersMetadataBuilder::AddRDGBufferUAV(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision)
```

AST · строки 150–172

```
156 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_POINTER_ALIGNMENT)
158 Вызывает Members.Emplace( Name, ShaderType, __LINE__, NextMemberOffset, UBMT_RDG_BUFFER_UAV, Precision, TShaderResourceParameterTypeInfo<FRDGBufferUAV*>::NumRows, TShaderResourceParameterTypeInfo<FRDGBufferUAV*>::NumColumns, TShaderResourceParameterTypeInfo<FRDGBufferUAV*>::NumElements, TShaderResourceParameterTypeInfo<FRDGBufferUAV*>::GetStructMetadata() )
171 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
```

<a id="sym-1522437"></a>

## FShaderParametersMetadataBuilder::AddTexture

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 174 · function

```
void FShaderParametersMetadataBuilder::AddTexture(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision)
```

AST · строки 174–195

```
179 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_POINTER_ALIGNMENT)
181 Вызывает Members.Emplace( Name, ShaderType, __LINE__, NextMemberOffset, UBMT_TEXTURE, Precision, TShaderResourceParameterTypeInfo<FRHITexture*>::NumRows, TShaderResourceParameterTypeInfo<FRHITexture*>::NumColumns, TShaderResourceParameterTypeInfo<FRHITexture*>::NumElements, TShaderResourceParameterTypeInfo<FRHITexture*>::GetStructMetadata() )
194 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
```

<a id="sym-1522438"></a>

## FShaderParametersMetadataBuilder::AddRDGTexture

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 197 · function

```
void FShaderParametersMetadataBuilder::AddRDGTexture(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision)
```

AST · строки 197–219

```
203 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_POINTER_ALIGNMENT)
205 Вызывает Members.Emplace( Name, ShaderType, __LINE__, NextMemberOffset, UBMT_RDG_TEXTURE, Precision, TShaderResourceParameterTypeInfo<FRDGTexture*>::NumRows, TShaderResourceParameterTypeInfo<FRDGTexture*>::NumColumns, TShaderResourceParameterTypeInfo<FRDGTexture*>::NumElements, TShaderResourceParameterTypeInfo<FRDGTexture*>::GetStructMetadata() )
218 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
```

<a id="sym-1522439"></a>

## FShaderParametersMetadataBuilder::AddSampler

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 221 · function

```
void FShaderParametersMetadataBuilder::AddSampler(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision)
```

AST · строки 221–239

```
223 Записывает в NextMemberOffset значение Align(NextMemberOffset, SHADER_PARAMETER_POINTER_ALIGNMENT)
225 Вызывает Members.Emplace( Name, ShaderType, __LINE__, NextMemberOffset, UBMT_SAMPLER, Precision, TShaderResourceParameterTypeInfo<FRHISamplerState*>::NumRows, TShaderResourceParameterTypeInfo<FRHISamplerState*>::NumColumns, TShaderResourceParameterTypeInfo<FRHISamplerState*>::NumElements, TShaderResourceParameterTypeInfo<FRHISamplerState*>::GetStructMetadata() )
238 Обновляет NextMemberOffset операцией += с SHADER_PARAMETER_POINTER_ALIGNMENT
```

<a id="sym-1522440"></a>

## FShaderParametersMetadataBuilder::AddRenderTargetBindingSlots

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 241 · function

```
void FShaderParametersMetadataBuilder::AddRenderTargetBindingSlots(const TCHAR * Name,const TCHAR * ShaderType,EShaderPrecisionModifier::Type Precision)
```

AST · строки 241–259

```
243 Записывает в NextMemberOffset значение Align(NextMemberOffset, FRenderTargetBindingSlots::FTypeInfo::Alignment)
245 Вызывает Members.Emplace( Name, ShaderType, __LINE__, NextMemberOffset, UBMT_RENDER_TARGET_BINDING_SLOTS, Precision, FRenderTargetBindingSlots::FTypeInfo::NumRows, FRenderTargetBindingSlots::FTypeInfo::NumColumns, FRenderTargetBindingSlots::FTypeInfo::NumElements, FRenderTargetBindingSlots::FTypeInfo::GetStructMetadata() )
258 Обновляет NextMemberOffset операцией += с sizeof(FRenderTargetBindingSlots::FTypeInfo::TAlignedType)
```

<a id="sym-1522441"></a>

## FShaderParametersMetadataBuilder::Build

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 261 · function

```
FShaderParametersMetadata * FShaderParametersMetadataBuilder::Build(FShaderParametersMetadata::EUseCase UseCase,const TCHAR * ShaderParameterName)
```

AST · строки 261–282

```
266 Объявляет — const uint32 StructSize = Align(NextMemberOffset, SHADER_PARAMETER_STRUCT_ALIGNMENT);
268 Объявляет — FShaderParametersMetadata* ShaderParameterMetadata = new FShaderParametersMetadata( UseCase, EUniformBufferBindingFlags::Shader, ShaderParameterName, ShaderParameterName, nullptr, nullptr, __FILE__, __LINE__, StructSize, Members );
281 Возвращает ShaderParameterMetadata
```

<a id="sym-1522442"></a>

## FShaderParametersMetadataBuilder::Build

Source/Runtime/RenderCore/Private/ShaderParameterMetadataBuilder.cpp, строка 284 · function

```
FShaderParametersMetadata * FShaderParametersMetadataBuilder::Build(FShaderParametersMetadata::EUseCase InUseCase,EUniformBufferBindingFlags InBindingFlags,const TCHAR * InLayoutName,const TCHAR * InStructTypeName,const TCHAR * InShaderVariableName,const TCHAR * InStaticSlotName,const ANSICHAR * InFileName,const int32 InFileLine,bool bForceCompleteInitialization,FRHIUniformBufferLayoutInitializer * OutLayoutInitializer,FShaderParametersMetadata::EUsageFlags InUsageFlags)
```

AST · строки 284–317

```
298 Объявляет — const uint32 StructSize = Align(NextMemberOffset, SHADER_PARAMETER_STRUCT_ALIGNMENT);
300 Объявляет — FShaderParametersMetadata* ShaderParameterMetadata = new FShaderParametersMetadata( InUseCase, InBindingFlags, InLayoutName, InStructTypeName, InShaderVariableName, InStaticSlotName, InFileName, InFileLine, StructSize, Members, bForceCompleteInitialization, OutLayoutInitializer, InUsageFlags );
316 Возвращает ShaderParameterMetadata
```

<a id="sym-1522443"></a>

## StripTemplateFromType

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 9 · function

```
FStringView StripTemplateFromType(const FStringView & Input)
```

AST · строки 9–20

```
11 Объявляет — FStringView UntemplatedType = FStringView(Input);
12 Если (int32 Index = Input.Find(TEXT("<")); Index != INDEX_NONE)
15   Объявляет — const int32 NumChars = Input.Len() - Index;
16   Записывает в UntemplatedType значение Input.LeftChop(NumChars).TrimEnd()
19 Возвращает UntemplatedType
```

<a id="sym-1522444"></a>

## IterateShaderParameterMembersInternal

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 23 · function

```
void IterateShaderParameterMembersInternal(const FShaderParametersMetadata & ParametersMetadata,uint16 ByteOffset,TStringBuilder<1024> & ShaderBindingNameBuilder,TParameterFunction Lambda)
```

AST · строки 23–100

```
29 Перебор — for (const FShaderParametersMetadata::FMember& Member : ParametersMetadata.GetMembers())
31   Объявляет — EUniformBufferBaseType BaseType = Member.GetBaseType();
32   Объявляет — const uint16 MemberOffset = ByteOffset + uint16(Member.GetOffset());
33   Объявляет — const uint32 NumElements = Member.GetNumElements();
35   Объявляет — int32 MemberNameLength = FCString::Strlen(Member.GetName());
37   Если (BaseType == UBMT_INCLUDED_STRUCT)
39     Вызывает check(NumElements == 0)
40     Объявляет — const FShaderParametersMetadata& NewParametersMetadata = *Member.GetStructMetadata();
41     Вызывает IterateShaderParameterMembersInternal(NewParametersMetadata, MemberOffset, ShaderBindingNameBuilder, Lambda)
43   Иначе
43     Если (BaseType == UBMT_NESTED_STRUCT && NumElements == 0)
45       Вызывает ShaderBindingNameBuilder.Append(Member.GetName())
46       Вызывает ShaderBindingNameBuilder.Append(TEXT("_"))
48       Объявляет — const FShaderParametersMetadata& NewParametersMetadata = *Member.GetStructMetadata();
49       Вызывает IterateShaderParameterMembersInternal(NewParametersMetadata, MemberOffset, ShaderBindingNameBuilder, Lambda)
51       Вызывает ShaderBindingNameBuilder.RemoveSuffix(MemberNameLength + 1)
53     Иначе
53       Если (BaseType == UBMT_NESTED_STRUCT && NumElements > 0)
55         Вызывает ShaderBindingNameBuilder.Append(Member.GetName())
56         Вызывает ShaderBindingNameBuilder.Append(TEXT("_"))
58         Объявляет — const FShaderParametersMetadata& NewParametersMetadata = *Member.GetStructMetadata();
59         Цикл — for (uint32 ArrayElementId = 0; ArrayElementId < NumElements; ArrayElementId++)
61           Объявляет — FString ArrayElementIdString;
62           Вызывает ArrayElementIdString.AppendInt(ArrayElementId)
63           Объявляет — int32 ArrayElementIdLength = ArrayElementIdString.Len();
65           Вызывает ShaderBindingNameBuilder.Append(ArrayElementIdString)
66           Вызывает ShaderBindingNameBuilder.Append(TEXT("_"))
68           Объявляет — uint16 NewStructOffset = MemberOffset + ArrayElementId * NewParametersMetadata.GetSize();
69           Вызывает IterateShaderParameterMembersInternal(NewParametersMetadata, NewStructOffset, ShaderBindingNameBuilder, Lambda)
71           Вызывает ShaderBindingNameBuilder.RemoveSuffix(ArrayElementIdLength + 1)
74         Вызывает ShaderBindingNameBuilder.RemoveSuffix(MemberNameLength + 1)
76       Иначе
78         Объявляет — const bool bParametersAreExpanded = NumElements > 0 && (IsShaderParameterTypeRHIResource(BaseType) || IsRDGResourceReferenceShaderParameterType(BaseType));
79         Если (bParametersAreExpanded)
81           Объявляет — const uint16 ElementSize = SHADER_PARAMETER_POINTER_ALIGNMENT;
83           Цикл — for (uint32 Index = 0; Index < NumElements; Index++)
85             Объявляет — const FString RealBindingName = FString::Printf(TEXT("%s_%d"), Member.GetName(), Index);
87             Вызывает ShaderBindingNameBuilder.Append(RealBindingName)
88             Вызывает Lambda(ParametersMetadata, Member, *ShaderBindingNameBuilder, MemberOffset + Index * ElementSize)
89             Вызывает ShaderBindingNameBuilder.RemoveSuffix(RealBindingName.Len())
92         Иначе
94           Вызывает ShaderBindingNameBuilder.Append(Member.GetName())
95           Вызывает Lambda(ParametersMetadata, Member, *ShaderBindingNameBuilder, MemberOffset)
96           Вызывает ShaderBindingNameBuilder.RemoveSuffix(MemberNameLength)
```

<a id="sym-1522445"></a>

## IterateShaderParameterMembers

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 103 · function

```
void IterateShaderParameterMembers(const FShaderParametersMetadata & ShaderParametersMetadata,TParameterFunction Lambda)
```

AST · строки 103–116

```
105 Объявляет — FShaderParametersMetadata::EUseCase UseCase = ShaderParametersMetadata.GetUseCase();
107 Объявляет — TStringBuilder<1024> ShaderBindingNameBuilder;
108 Если (UseCase == FShaderParametersMetadata::EUseCase::UniformBuffer || UseCase == FShaderParametersMetadata::EUseCase::DataDrivenUniformBuffer)
110   Вызывает ShaderBindingNameBuilder.Append(ShaderParametersMetadata.GetShaderVariableName())
111   Вызывает ShaderBindingNameBuilder.Append(TEXT("_"))
114 Вызывает IterateShaderParameterMembersInternal( ShaderParametersMetadata, /* ByteOffset = */ 0, ShaderBindingNameBuilder, Lambda)
```

<a id="sym-1522446"></a>

## AddNoteToDisplayShaderParameterMemberOnCppSide

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 118 · function

```
void AddNoteToDisplayShaderParameterMemberOnCppSide(const FShaderCompilerInput & CompilerInput,const FShaderParameterParser::FParsedShaderParameter & ParsedParameter,FShaderCompilerOutput & CompilerOutput)
```

AST · строки 118–141

```
123 Объявляет — const FShaderParametersMetadata* MemberContainingStruct = nullptr;
124 Объявляет — const FShaderParametersMetadata::FMember* Member = nullptr;
126 Объявляет — int32 ArrayElementId = 0;
127 Объявляет — FString NamePrefix;
128 Вызывает CompilerInput.RootParametersStructure->FindMemberFromOffset(ParsedParameter.ConstantBufferOffset, &MemberContainingStruct, &Member, &ArrayElementId, &NamePrefix)
131 Объявляет — FString CppCodeName = CompilerInput.RootParametersStructure->GetFullMemberCodeName(ParsedParameter.ConstantBufferOffset);
133 Объявляет — FShaderCompilerError Error;
134 Записывает в Error.StrippedErrorMessage значение FString::Printf( TEXT("Note: Definition of %s"), *CppCodeName)
137 Записывает в Error.ErrorVirtualFilePath значение ANSI_TO_TCHAR(MemberContainingStruct->GetFileName())
138 Записывает в Error.ErrorLineString значение FString::FromInt(Member->GetFileLine())
140 Вызывает CompilerOutput.Errors.Add(Error)
```

<a id="sym-1522447"></a>

## FShaderParameterParser::~FShaderParameterParser

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 143 · prototype

```
FShaderParameterParser::~FShaderParameterParser()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522448"></a>

## FShaderParameterParser::FShaderParameterParser

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 145 · function

```
FShaderParameterParser::FShaderParameterParser(const FPlatformConfiguration & InPlatformConfiguration)
```

AST · строки 145–148

```
146 Инициализирует — : PlatformConfiguration(InPlatformConfiguration)
147 Пустое тело функции.
```

<a id="sym-1522449"></a>

## FShaderParameterParser::ParseParameterType

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 189 · function

```
EShaderParameterType FShaderParameterParser::ParseParameterType(FStringView InType)
```

AST · строки 189–218

```
191 Объявляет — TConstArrayView<FStringView> AllSamplerTypes(s_AllSamplerTypes);
192 Объявляет — TConstArrayView<FStringView> AllSRVTypes(s_AllSRVTypes);
193 Объявляет — TConstArrayView<FStringView> AllUAVTypes(s_AllUAVTypes);
195 Если (AllSamplerTypes.Contains(InType))
197   Возвращает EShaderParameterType::Sampler
200 Объявляет — FStringView UntemplatedType = StripTemplateFromType(InType);
202 Если (AllSRVTypes.Contains(UntemplatedType) || PlatformConfiguration.ExtraSRVTypes.Contains(UntemplatedType))
204   Возвращает EShaderParameterType::SRV
207 Если (AllUAVTypes.Contains(UntemplatedType) || PlatformConfiguration.ExtraUAVTypes.Contains(UntemplatedType))
209   Возвращает EShaderParameterType::UAV
212 Если (UntemplatedType == TEXTVIEW("ConstantBuffer"))
214   Возвращает EShaderParameterType::UniformBuffer
217 Возвращает EShaderParameterType::LooseData
```

<a id="sym-1522450"></a>

## FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 220 · function

```
EShaderParameterType FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(FStringView & InName)
```

AST · строки 220–240

```
222 Объявляет — const FStringView OriginalName = InName;
224 Если (InName = UE::String::RemoveFromStart(InName, FStringView(kBindlessSRVPrefix)); InName != OriginalName)
226   Возвращает EShaderParameterType::BindlessSRV
229 Если (InName = UE::String::RemoveFromStart(InName, FStringView(kBindlessUAVPrefix)); InName != OriginalName)
231   Возвращает EShaderParameterType::BindlessUAV
234 Если (InName = UE::String::RemoveFromStart(InName, FStringView(kBindlessSamplerPrefix)); InName != OriginalName)
236   Возвращает EShaderParameterType::BindlessSampler
239 Возвращает EShaderParameterType::LooseData
```

<a id="sym-1522451"></a>

## FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 242 · function

```
EShaderParameterType FShaderParameterParser::ParseAndRemoveBindlessParameterPrefix(FString & InName)
```

AST · строки 242–249

```
244 Объявляет — FStringView Name(InName);
245 Объявляет — const EShaderParameterType ParameterType = ParseAndRemoveBindlessParameterPrefix(Name);
246 Записывает в InName значение FString(Name)
248 Возвращает ParameterType
```

<a id="sym-1522452"></a>

## FShaderParameterParser::RemoveBindlessParameterPrefix

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 251 · function

```
bool FShaderParameterParser::RemoveBindlessParameterPrefix(FString & InName)
```

AST · строки 251–256

```
253 Возвращает InName.RemoveFromStart(kBindlessSRVPrefix) || InName.RemoveFromStart(kBindlessUAVPrefix) || InName.RemoveFromStart(kBindlessSamplerPrefix)
```

<a id="sym-1522453"></a>

## FShaderParameterParser::GetBindlessParameterPrefix

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 258 · function

```
FStringView FShaderParameterParser::GetBindlessParameterPrefix(EShaderParameterType InShaderParameterType)
```

AST · строки 258–268

```
260 Выбор ветви — switch (InShaderParameterType)
262   Ветка EShaderParameterType::BindlessSampler
262     Возвращает kBindlessSamplerPrefix
263   Ветка EShaderParameterType::BindlessSRV
263     Возвращает kBindlessSRVPrefix
264   Ветка EShaderParameterType::BindlessUAV
264     Возвращает kBindlessUAVPrefix
267 Возвращает FStringView()
```

<a id="sym-1522454"></a>

## IsBindlessHeap

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 270 · function

```
bool IsBindlessHeap(FStringView VariableName)
```

AST · строки 270–276

```
272 Возвращает VariableName.StartsWith(FShaderParameterParser::kBindlessSRVArrayPrefix) || VariableName.StartsWith(FShaderParameterParser::kBindlessUAVArrayPrefix) || VariableName.StartsWith(FShaderParameterParser::kBindlessCBVArrayPrefix) || VariableName.StartsWith(FShaderParameterParser::kBindlessSamplerArrayPrefix)
```

<a id="sym-1522455"></a>

## FShaderParameterParser::ParseParameters

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 278 · function

```
bool FShaderParameterParser::ParseParameters(const FShaderParametersMetadata * RootParametersStructure,TArray<FShaderCompilerError> & OutErrors)
```

AST · строки 278–923

```
282 Объявляет — const FStringView ShaderSource(OriginalParsedShader);
284 Если (RootParametersStructure)
287   Вызывает ParsedParameters.Reserve(RootParametersStructure->GetSize() / sizeof(int32))
289   Вызывает IterateShaderParameterMembers( *RootParametersStructure, [&](const FShaderParametersMetadata& ParametersMetadata, const FShaderParametersMetadata::FMember& Member, const TCHAR* ShaderBindingName, uint16 ByteOffset) { FParsedShaderParameter ParsedParameter; EnumAddFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::WasInRootParameters); ParsedParameter.ConstantBufferOffset = ByteOffset; ParsedParameter.BaseType = Member.GetBaseType(); ParsedParameter.PrecisionModifier = Member.GetPrecision(); ParsedParameter.NumRows = Member.GetNumRows(); ParsedParameter.NumColumns = Member.GetNumColumns(); if (Member.IsVariableNativeType()) { ParsedParameter.MemberSize = Member.GetMemberSize(); } else if (Member.GetBaseType() == UBMT_DESCRIPTOR_RANGE) { ParsedParameter.MemberSize = sizeof(uint32) * 2; } else { ParsedParameter.MemberSize = 0; } ParsedParameters.Add(ShaderBindingName, ParsedParameter); })
319 Объявляет — bool bSuccess = true;
323 Операция — enum class EState { // When to look for something to scan. Scanning, // When going to next ; in the global scope and reset. GoToNextSemicolonAndReset, // Parsing what might be a type of the parameter. ParsingPotentialType, ParsingPotentialTypeTemplateArguments, FinishedPotentialType, // Parsing what might be a name of the parameter. ParsingPotentialName, FinishedPotentialName, // Parsing what looks like array of the parameter. ParsingPotentialArraySize, FinishedArraySize, // Found a parameter, just finish to it's semi colon. FoundParameter, }
348 Объявляет — const int32 ShaderSourceLen = ShaderSource.Len();
350 Объявляет — int32 CurrentPragmaLineOffset = -1;
351 Объявляет — int32 CurrentLineOffset = 0;
353 Объявляет — int32 TypeQualifierStartPos = -1;
354 Объявляет — int32 TypeStartPos = -1;
355 Объявляет — int32 TypeEndPos = -1;
356 Объявляет — int32 NameStartPos = -1;
357 Объявляет — int32 NameEndPos = -1;
358 Объявляет — int32 ArrayStartPos = -1;
359 Объявляет — int32 ArrayEndPos = -1;
360 Объявляет — int32 ScopeIndent = 0;
361 Объявляет — bool bGloballyCoherent = false;
363 Объявляет — EState State = EState::Scanning;
364 Объявляет — bool bGoToNextLine = false;
365 Объявляет — bool bGoToCommentClose = false;
366 Объявляет — bool bGoToNextCloseParen = false;
368 Объявляет — auto ResetState = [&]() { TypeQualifierStartPos = -1; TypeStartPos = -1; TypeEndPos = -1; NameStartPos = -1; NameEndPos = -1; ArrayStartPos = -1; ArrayEndPos = -1; bGloballyCoherent = false; State = EState::Scanning; };
381 Объявляет — auto EmitError = [&](const FString& ErrorMessage) { FShaderCompilerError Error; Error.StrippedErrorMessage = ErrorMessage; ExtractFileAndLine(CurrentPragmaLineOffset, CurrentLineOffset, Error.ErrorVirtualFilePath, Error.ErrorLineString); OutErrors.Add(Error); bSuccess = false; };
390 Объявляет — auto EmitUnpextectedHLSLSyntaxError = [&]() { EmitError(TEXT("Unexpected syntax when parsing shader parameters from shader code.")); State = EState::GoToNextSemicolonAndReset; };
396 Цикл — for (int32 Cursor = 0; Cursor < ShaderSourceLen; Cursor++)
398   Объявляет — const TCHAR Char = ShaderSource[Cursor];
400   Объявляет — auto FoundShaderParameter = [&]() { check(Char == ';'); check(TypeStartPos != -1); check(TypeEndPos != -1); check(NameStartPos != -1); check(NameEndPos != -1); const FStringView Type = ShaderSource.Mid(TypeStartPos, TypeEndPos - TypeStartPos + 1); FStringView Name = ShaderSource.Mid(NameStartPos, NameEndPos - NameStartPos + 1); FStringView Leftovers = ShaderSource.Mid(NameEndPos + 1, (Cursor - 1) - (NameEndPos + 1) + 1); const EShaderParameterType ParsedBindlessType = ParseAndRemoveBindlessParameterPrefix(Name); const EShaderParameterType ParsedParameterType = ParseParameterType(Type); EBindlessConversionType BindlessConversionType = EBindlessConversionType::None; EShaderParameterType ParsedConstantBufferType = ParsedBindlessType; if (bBindlessEnabled && ParsedBindlessType == EShaderParameterType::LooseData) { if (bBindlessEnabled) { if (ParsedParameterType == EShaderParameterType::SRV) { BindlessConversionType = EBindlessConversionType::SRV; ParsedConstantBufferType = EShaderParameterType::BindlessSRV; } else if (ParsedParameterType == EShaderParameterType::UAV) { BindlessConversionType = EBindlessConversionType::UAV; ParsedConstantBufferType = EShaderParameterType::BindlessUAV; } else if (ParsedParameterType == EShaderParameterType::Sampler) { BindlessConversionType = EBindlessConversionType::Sampler; ParsedConstantBufferType = EShaderParameterType::BindlessSampler; } } if (BindlessConversionType != EBindlessConversionType::None && Leftovers.Contains(TEXT("register"))) { // avoid rewriting hardcoded register assignments BindlessConversionType = EBindlessConversionType::None; ParsedConstantBufferType = ParsedParameterType; } } FStringView StrippedTypeStringView = StripTemplateFromType(Type); FString StrippedTypeString(StrippedTypeStringView); EShaderCodeResourceBindingType TypeDecl = ParseShaderResourceBindingType(*StrippedTypeString); FParsedShaderParameter ParsedParameter; EShaderParameterType RootCBParameterType = EShaderParameterType::Num; bool bUpdateParsedParameters = false; const FString ParsedParameterKey(Name); if (ParsedParameters.Contains(ParsedParameterKey)) { if (ParsedParameters.FindChecked(ParsedParameterKey).IsFound()) { // If it has already been found, it means it is duplicated. Do nothing and let the shader compiler throw the error. } else { // Update the parsed parameters bUpdateParsedParameters = true; ParsedParameter = ParsedParameters.FindChecked(ParsedParameterKey); // Erase the parameter to move it into the root constant buffer. if (bMoveGlobalsToRootCB && EnumHasAnyFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::WasInRootParameters)) { const bool bMoveToRootCB = ParsedParameter.BaseType == UBMT_INT32 || ParsedParameter.BaseType == UBMT_UINT32 || ParsedParameter.BaseType == UBMT_FLOAT32 || ParsedParameter.BaseType == UBMT_DESCRIPTOR_RANGE || ParsedBindlessType != EShaderParameterType::LooseData || BindlessConversionType != EBindlessConversionType::None; if (bMoveToRootCB) { RootCBParameterType = ParsedConstantBufferType; } } } } else { // Update the parsed parameters to still have file and line number. bUpdateParsedParameters = true; } // Update if (bUpdateParsedParameters) { ParsedParameter.ParsedName = Name; ParsedParameter.ParsedType = Type; ParsedParameter.ParsedPragmaLineOffset = CurrentPragmaLineOffset; ParsedParameter.ParsedLineOffset = CurrentLineOffset; ParsedParameter.ParsedCharOffsetStart = TypeQualifierStartPos != -1 ? TypeQualifierStartPos : TypeStartPos; ParsedParameter.ParsedCharOffsetEnd = Cursor; ParsedParameter.BindlessConversionType = BindlessConversionType; ParsedParameter.RootCBParameterType = RootCBParameterType; ParsedParameter.ParsedTypeDecl = TypeDecl; if (ArrayStartPos != -1 && ArrayEndPos != -1) { ParsedParameter.ParsedArraySize = ShaderSource.Mid(ArrayStartPos + 1, ArrayEndPos - ArrayStartPos - 1); } if (bGloballyCoherent) { EnumAddFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::GloballyCoherent); } if (!EnumHasAnyFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::WasInRootParameters) && ParsedParameterType == EShaderParameterType::LooseData && ParsedBindlessType == EShaderParameterType::LooseData) { if (!EnumHasAnyFlags(PlatformConfiguration.Flags, EShaderParameterParserConfigurationFlags::BindlessUsesArrays) || !IsBindlessHeap(Name)) { EnumAddFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::IsGlobalParameter); } } ParsedParameters.Add(ParsedParameterKey, ParsedParameter); } ResetState(); };
530   Объявляет — const bool bIsWhiteSpace = Char == ' ' || Char == '\t' || Char == '\r' || Char == '\n';
531   Объявляет — const bool bIsLetter = (Char >= 'a' && Char <= 'z') || (Char >= 'A' && Char <= 'Z');
532   Объявляет — const bool bIsNumber = Char >= '0' && Char <= '9';
534   Объявляет — const TCHAR* UpComing = ShaderSource.GetData() + Cursor;
535   Объявляет — const int32 RemainingSize = ShaderSourceLen - Cursor;
537   Обновляет CurrentLineOffset операцией += с Char == '\n'
540   Если (bGoToNextLine)
542     Если (Char == '\n')
544       Записывает в bGoToNextLine значение false
546     Переходит к следующей итерации — continue;
548   Иначе
548     Если (bGoToCommentClose)
550       Если (Char == '*' && UpComing[1] == '/')
552         Операция — Cursor++
553         Записывает в bGoToCommentClose значение false
555       Переходит к следующей итерации — continue;
557     Иначе
557       Если (bGoToNextCloseParen)
559         Если (Char == ')')
561           Операция — Cursor++
562           Записывает в bGoToNextCloseParen значение false
564         Переходит к следующей итерации — continue;
566       Иначе
566         Если (Char == '#')
568           Если (RemainingSize > 6 && FCString::Strncmp(UpComing, TEXT("#line "), 6) == 0)
570             Записывает в CurrentPragmaLineOffset значение Cursor
571             Записывает в CurrentLineOffset значение -1
574           Записывает в bGoToNextLine значение true
575           Переходит к следующей итерации — continue;
577         Иначе
577           Если (Char == '_' && RemainingSize > 7 && FCString::Strncmp(UpComing, TEXT("_Pragma"), 7) == 0)
579             Записывает в bGoToNextCloseParen значение true
580             Переходит к следующей итерации — continue;
584   Если (ScopeIndent > 0 || Char == '{')
586     Если (Char == '{')
588       Операция — ScopeIndent++
590     Иначе
590       Если (Char == '}')
592         Операция — ScopeIndent--
593         Если (ScopeIndent == 0)
595           Вызывает ResetState()
598     Переходит к следующей итерации — continue;
601   Если (State == EState::Scanning)
603     Если (bIsLetter)
605       Объявляет — static const TCHAR* KeywordTable[] = { TEXT("const"), TEXT("globallycoherent"), TEXT("enum"), TEXT("class"), TEXT("struct"), TEXT("static"), };
614       Объявляет — static int32 KeywordTableSize[] = { 5, 16, 4, 5, 6, 6 };
616       Объявляет — int32 RecognisedKeywordId = -1;
617       Цикл — for (int32 KeywordId = 0; KeywordId < UE_ARRAY_COUNT(KeywordTable); KeywordId++)
619         Объявляет — const TCHAR* Keyword = KeywordTable[KeywordId];
620         Объявляет — const int32 KeywordSize = KeywordTableSize[KeywordId];
622         Если (RemainingSize > KeywordSize)
624           Объявляет — TCHAR KeywordEndTestChar = UpComing[KeywordSize];
626           Если ((KeywordEndTestChar == ' ' || KeywordEndTestChar == '\r' || KeywordEndTestChar == '\n' || KeywordEndTestChar == '\t') && FCString::Strncmp(UpComing, Keyword, KeywordSize) == 0)
629             Записывает в RecognisedKeywordId значение KeywordId
630             Выходит из ближайшего цикла или switch — break;
635       Если (RecognisedKeywordId == -1)
638         Записывает в State значение EState::ParsingPotentialType
639         Записывает в TypeStartPos значение Cursor
641       Иначе
641         Если (RecognisedKeywordId == 0)
644           Если (TypeQualifierStartPos == -1)
647             Записывает в TypeQualifierStartPos значение Cursor
649           Обновляет Cursor операцией += с KeywordTableSize[RecognisedKeywordId]
651         Иначе
651           Если (RecognisedKeywordId == 1)
654             Записывает в bGloballyCoherent значение true
655             Если (TypeQualifierStartPos == -1)
658               Записывает в TypeQualifierStartPos значение Cursor
660             Обновляет Cursor операцией += с KeywordTableSize[RecognisedKeywordId]
662           Иначе
665             Записывает в State значение EState::GoToNextSemicolonAndReset
668     Иначе
668       Если (bIsWhiteSpace)
672       Иначе
672         Если (Char == ';')
676         Иначе
676           Если (Char == '/')
678             Если (UpComing[1] == '/')
680               Записывает в bGoToNextLine значение true
681               Переходит к следующей итерации — continue;
684             Если (UpComing[1] == '*')
686               Записывает в bGoToCommentClose значение true
687               Переходит к следующей итерации — continue;
690           Иначе
693             Записывает в State значение EState::GoToNextSemicolonAndReset
696   Иначе
696     Если (State == EState::GoToNextSemicolonAndReset)
699       Если (Char == ';')
701         Вызывает ResetState()
704     Иначе
704       Если (State == EState::ParsingPotentialType)
707         Если (bIsLetter || bIsNumber || Char == '_')
713         Иначе
713           Если (Char == ':')
716             Если (UpComing[1] == ':')
719               Операция — Cursor++
722           Иначе
722             Если (Char == '<')
725               Записывает в State значение EState::ParsingPotentialTypeTemplateArguments
727             Иначе
727               Если (bIsWhiteSpace)
730                 Записывает в State значение EState::FinishedPotentialType
731                 Записывает в TypeEndPos значение Cursor - 1
733               Иначе
736                 Записывает в State значение EState::GoToNextSemicolonAndReset
739       Иначе
739         Если (State == EState::ParsingPotentialTypeTemplateArguments)
742           Если (bIsLetter || bIsNumber || Char == '_')
748           Иначе
748             Если (Char == ':')
751               Если (UpComing[1] == ':')
754                 Операция — Cursor++
757             Иначе
757               Если (bIsWhiteSpace || Char == ',')
761               Иначе
761                 Если (Char == '>')
764                   Записывает в State значение EState::FinishedPotentialType
765                   Записывает в TypeEndPos значение Cursor
767                 Иначе
770                   Записывает в State значение EState::GoToNextSemicolonAndReset
773         Иначе
773           Если (State == EState::FinishedPotentialType)
775             Если (bIsLetter)
778               Записывает в State значение EState::ParsingPotentialName
779               Записывает в NameStartPos значение Cursor
781             Иначе
781               Если (Char == '<')
784                 Записывает в State значение EState::ParsingPotentialTypeTemplateArguments
786               Иначе
786                 Если (bIsWhiteSpace)
790                 Иначе
793                   Записывает в State значение EState::GoToNextSemicolonAndReset
796           Иначе
796             Если (State == EState::ParsingPotentialName)
799               Если (bIsLetter || bIsNumber || Char == '_')
805               Иначе
805                 Если (Char == ':' || Char == '=')
810                   Записывает в NameEndPos значение Cursor - 1
811                   Записывает в State значение EState::FoundParameter
813                 Иначе
813                   Если (Char == ';')
817                     Записывает в NameEndPos значение Cursor - 1
818                     Вызывает FoundShaderParameter()
820                   Иначе
820                     Если (Char == '[')
824                       Записывает в NameEndPos значение Cursor - 1
825                       Записывает в ArrayStartPos значение Cursor
826                       Записывает в State значение EState::ParsingPotentialArraySize
828                     Иначе
828                       Если (bIsWhiteSpace)
832                         Записывает в NameEndPos значение Cursor - 1
833                         Записывает в State значение EState::FinishedPotentialName
835                       Иначе
840                         Записывает в State значение EState::GoToNextSemicolonAndReset
843             Иначе
843               Если (State == EState::FinishedPotentialName || State == EState::FinishedArraySize)
845                 Если (Char == ';')
849                   Вызывает FoundShaderParameter()
851                 Иначе
851                   Если (Char == ':')
855                     Записывает в State значение EState::FoundParameter
857                   Иначе
857                     Если (Char == '=')
861                       Записывает в State значение EState::FoundParameter
864                     Иначе
864                       Если (Char == '[')
866                         Если (State == EState::FinishedPotentialName)
870                           Записывает в ArrayStartPos значение Cursor
871                           Записывает в State значение EState::ParsingPotentialArraySize
873                         Иначе
875                           Вызывает EmitError(TEXT("Shader parameters can only support one dimensional array"))
878                       Иначе
878                         Если (bIsWhiteSpace)
882                         Иначе
885                           Записывает в State значение EState::GoToNextSemicolonAndReset
888               Иначе
888                 Если (State == EState::ParsingPotentialArraySize)
890                   Если (Char == ']')
892                     Записывает в ArrayEndPos значение Cursor
893                     Записывает в State значение EState::FinishedArraySize
895                   Иначе
895                     Если (Char == ';')
897                       Вызывает EmitUnpextectedHLSLSyntaxError()
899                     Иначе
904                 Иначе
904                   Если (State == EState::FoundParameter)
906                     Если (Char == ';')
908                       Вызывает FoundShaderParameter()
910                     Иначе
915                   Иначе
917                     Вызывает unimplemented()
922 Возвращает bSuccess
```

<a id="sym-1522456"></a>

## FShaderParameterParser::ParseParameters::__anon5f2301f00102

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 295 · function

```
FShaderParameterParser::ParseParameters::__anon5f2301f00102(const FShaderParametersMetadata& ParametersMetadata, const FShaderParametersMetadata::FMember& Member, const TCHAR* ShaderBindingName, uint16 ByteOffset)
```

Лямбда AST · строки 295–316

```
291 Захват лямбды — [&]
296 Объявляет — FParsedShaderParameter ParsedParameter;
297 Вызывает EnumAddFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::WasInRootParameters)
298 Записывает в ParsedParameter.ConstantBufferOffset значение ByteOffset
299 Записывает в ParsedParameter.BaseType значение Member.GetBaseType()
300 Записывает в ParsedParameter.PrecisionModifier значение Member.GetPrecision()
301 Записывает в ParsedParameter.NumRows значение Member.GetNumRows()
302 Записывает в ParsedParameter.NumColumns значение Member.GetNumColumns()
303 Если (Member.IsVariableNativeType())
305   Записывает в ParsedParameter.MemberSize значение Member.GetMemberSize()
307 Иначе
307   Если (Member.GetBaseType() == UBMT_DESCRIPTOR_RANGE)
309     Записывает в ParsedParameter.MemberSize значение sizeof(uint32) * 2
311   Иначе
313     Записывает в ParsedParameter.MemberSize значение 0
315 Вызывает ParsedParameters.Add(ShaderBindingName, ParsedParameter)
```

<a id="sym-1522457"></a>

## FShaderParameterParser::ParseParameters::__anon5f2301f00202

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 369 · function

```
FShaderParameterParser::ParseParameters::__anon5f2301f00202()
```

Лямбда AST · строки 369–379

```
368 Захват лямбды — [&]
370 Записывает в TypeQualifierStartPos значение -1
371 Записывает в TypeStartPos значение -1
372 Записывает в TypeEndPos значение -1
373 Записывает в NameStartPos значение -1
374 Записывает в NameEndPos значение -1
375 Записывает в ArrayStartPos значение -1
376 Записывает в ArrayEndPos значение -1
377 Записывает в bGloballyCoherent значение false
378 Записывает в State значение EState::Scanning
```

<a id="sym-1522458"></a>

## FShaderParameterParser::ParseParameters::__anon5f2301f00302

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 382 · function

```
FShaderParameterParser::ParseParameters::__anon5f2301f00302(const FString& ErrorMessage)
```

Лямбда AST · строки 382–388

```
381 Захват лямбды — [&]
383 Объявляет — FShaderCompilerError Error;
384 Записывает в Error.StrippedErrorMessage значение ErrorMessage
385 Вызывает ExtractFileAndLine(CurrentPragmaLineOffset, CurrentLineOffset, Error.ErrorVirtualFilePath, Error.ErrorLineString)
386 Вызывает OutErrors.Add(Error)
387 Записывает в bSuccess значение false
```

<a id="sym-1522459"></a>

## FShaderParameterParser::ParseParameters::__anon5f2301f00402

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 391 · function

```
FShaderParameterParser::ParseParameters::__anon5f2301f00402()
```

Лямбда AST · строки 391–394

```
390 Захват лямбды — [&]
392 Вызывает EmitError(TEXT("Unexpected syntax when parsing shader parameters from shader code."))
393 Записывает в State значение EState::GoToNextSemicolonAndReset
```

<a id="sym-1522460"></a>

## FShaderParameterParser::ParseParameters::__anon5f2301f00502

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 401 · function

```
FShaderParameterParser::ParseParameters::__anon5f2301f00502()
```

Лямбда AST · строки 401–528

```
400 Захват лямбды — [&]
402 Вызывает check(Char == ';')
403 Вызывает check(TypeStartPos != -1)
404 Вызывает check(TypeEndPos != -1)
405 Вызывает check(NameStartPos != -1)
406 Вызывает check(NameEndPos != -1)
408 Объявляет — const FStringView Type = ShaderSource.Mid(TypeStartPos, TypeEndPos - TypeStartPos + 1);
409 Объявляет — FStringView Name = ShaderSource.Mid(NameStartPos, NameEndPos - NameStartPos + 1);
411 Объявляет — FStringView Leftovers = ShaderSource.Mid(NameEndPos + 1, (Cursor - 1) - (NameEndPos + 1) + 1);
413 Объявляет — const EShaderParameterType ParsedBindlessType = ParseAndRemoveBindlessParameterPrefix(Name);
414 Объявляет — const EShaderParameterType ParsedParameterType = ParseParameterType(Type);
416 Объявляет — EBindlessConversionType BindlessConversionType = EBindlessConversionType::None;
417 Объявляет — EShaderParameterType ParsedConstantBufferType = ParsedBindlessType;
419 Если (bBindlessEnabled && ParsedBindlessType == EShaderParameterType::LooseData)
421   Если (bBindlessEnabled)
423     Если (ParsedParameterType == EShaderParameterType::SRV)
425       Записывает в BindlessConversionType значение EBindlessConversionType::SRV
426       Записывает в ParsedConstantBufferType значение EShaderParameterType::BindlessSRV
428     Иначе
428       Если (ParsedParameterType == EShaderParameterType::UAV)
430         Записывает в BindlessConversionType значение EBindlessConversionType::UAV
431         Записывает в ParsedConstantBufferType значение EShaderParameterType::BindlessUAV
433       Иначе
433         Если (ParsedParameterType == EShaderParameterType::Sampler)
435           Записывает в BindlessConversionType значение EBindlessConversionType::Sampler
436           Записывает в ParsedConstantBufferType значение EShaderParameterType::BindlessSampler
440   Если (BindlessConversionType != EBindlessConversionType::None && Leftovers.Contains(TEXT("register")))
443     Записывает в BindlessConversionType значение EBindlessConversionType::None
444     Записывает в ParsedConstantBufferType значение ParsedParameterType
448 Объявляет — FStringView StrippedTypeStringView = StripTemplateFromType(Type);
449 Объявляет — FString StrippedTypeString(StrippedTypeStringView);
450 Объявляет — EShaderCodeResourceBindingType TypeDecl = ParseShaderResourceBindingType(*StrippedTypeString);
452 Объявляет — FParsedShaderParameter ParsedParameter;
454 Объявляет — EShaderParameterType RootCBParameterType = EShaderParameterType::Num;
455 Объявляет — bool bUpdateParsedParameters = false;
457 Объявляет — const FString ParsedParameterKey(Name);
458 Если (ParsedParameters.Contains(ParsedParameterKey))
460   Если (ParsedParameters.FindChecked(ParsedParameterKey).IsFound())
464   Иначе
467     Записывает в bUpdateParsedParameters значение true
468     Записывает в ParsedParameter значение ParsedParameters.FindChecked(ParsedParameterKey)
471     Если (bMoveGlobalsToRootCB && EnumHasAnyFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::WasInRootParameters))
473       Объявляет — const bool bMoveToRootCB = ParsedParameter.BaseType == UBMT_INT32 || ParsedParameter.BaseType == UBMT_UINT32 || ParsedParameter.BaseType == UBMT_FLOAT32 || ParsedParameter.BaseType == UBMT_DESCRIPTOR_RANGE || ParsedBindlessType != EShaderParameterType::LooseData || BindlessConversionType != EBindlessConversionType::None;
481       Если (bMoveToRootCB)
483         Записывает в RootCBParameterType значение ParsedConstantBufferType
488 Иначе
491   Записывает в bUpdateParsedParameters значение true
495 Если (bUpdateParsedParameters)
497   Записывает в ParsedParameter.ParsedName значение Name
498   Записывает в ParsedParameter.ParsedType значение Type
499   Записывает в ParsedParameter.ParsedPragmaLineOffset значение CurrentPragmaLineOffset
500   Записывает в ParsedParameter.ParsedLineOffset значение CurrentLineOffset
501   Записывает в ParsedParameter.ParsedCharOffsetStart значение TypeQualifierStartPos != -1 ? TypeQualifierStartPos : TypeStartPos
502   Записывает в ParsedParameter.ParsedCharOffsetEnd значение Cursor
503   Записывает в ParsedParameter.BindlessConversionType значение BindlessConversionType
504   Записывает в ParsedParameter.RootCBParameterType значение RootCBParameterType
505   Записывает в ParsedParameter.ParsedTypeDecl значение TypeDecl
507   Если (ArrayStartPos != -1 && ArrayEndPos != -1)
509     Записывает в ParsedParameter.ParsedArraySize значение ShaderSource.Mid(ArrayStartPos + 1, ArrayEndPos - ArrayStartPos - 1)
512   Если (bGloballyCoherent)
514     Вызывает EnumAddFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::GloballyCoherent)
516   Если (!EnumHasAnyFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::WasInRootParameters) && ParsedParameterType == EShaderParameterType::LooseData && ParsedBindlessType == EShaderParameterType::LooseData)
518     Если (!EnumHasAnyFlags(PlatformConfiguration.Flags, EShaderParameterParserConfigurationFlags::BindlessUsesArrays) || !IsBindlessHeap(Name))
520       Вызывает EnumAddFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::IsGlobalParameter)
524   Вызывает ParsedParameters.Add(ParsedParameterKey, ParsedParameter)
527 Вызывает ResetState()
```

<a id="sym-1522461"></a>

## FShaderParameterParser::RemoveMovingParametersFromSource

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 925 · function

```
void FShaderParameterParser::RemoveMovingParametersFromSource(FString & PreprocessedShaderSource)
```

AST · строки 925–947

```
927 Перебор — for (TPair<FString, FParsedShaderParameter>& Itr : ParsedParameters)
929   Объявляет — const FParsedShaderParameter& ParsedParameter = Itr.Value;
932   Если (ParsedParameter.RootCBParameterType != EShaderParameterType::Num && // but it's not being converted to bindless ParsedParameter.BindlessConversionType == EBindlessConversionType::None && ParsedParameter.ParsedCharOffsetStart != INDEX_NONE)
938     Цикл — for (int32 j = ParsedParameter.ParsedCharOffsetStart; j <= ParsedParameter.ParsedCharOffsetEnd; j++)
940       Если (PreprocessedShaderSource[j] != '\r' && PreprocessedShaderSource[j] != '\n')
942         Записывает в PreprocessedShaderSource[j] значение ' '
```

<a id="sym-1522462"></a>

## GetBindlessParameterPrefix

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 949 · function

```
FStringView GetBindlessParameterPrefix(EBindlessConversionType InConversionType)
```

AST · строки 949–958

```
951 Выбор ветви — switch (InConversionType)
953   Ветка EBindlessConversionType::SRV
953     Возвращает FShaderParameterParser::kBindlessSRVPrefix
954   Ветка EBindlessConversionType::UAV
954     Возвращает FShaderParameterParser::kBindlessUAVPrefix
955   Ветка EBindlessConversionType::Sampler
955     Возвращает FShaderParameterParser::kBindlessSamplerPrefix
957 Возвращает FStringView()
```

<a id="sym-1522463"></a>

## GetBindlessArrayHeapPrefix

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 960 · function

```
FStringView GetBindlessArrayHeapPrefix(EBindlessConversionType InConversionType)
```

AST · строки 960–969

```
962 Выбор ветви — switch (InConversionType)
964   Ветка EBindlessConversionType::SRV
964     Возвращает FShaderParameterParser::kBindlessSRVArrayPrefix
965   Ветка EBindlessConversionType::UAV
965     Возвращает FShaderParameterParser::kBindlessUAVArrayPrefix
966   Ветка EBindlessConversionType::Sampler
966     Возвращает FShaderParameterParser::kBindlessSamplerArrayPrefix
968 Возвращает FStringView()
```

<a id="sym-1522464"></a>

## FShaderParameterParser::GenerateBindlessParameterDeclaration

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 971 · function

```
FString FShaderParameterParser::GenerateBindlessParameterDeclaration(const FParsedShaderParameter & ParsedParameter) const
```

AST · строки 971–1028

```
973 Объявляет — const bool bIsSampler = (ParsedParameter.BindlessConversionType == EBindlessConversionType::Sampler);
974 Объявляет — const bool bIsUAV = (ParsedParameter.BindlessConversionType == EBindlessConversionType::UAV);
975 Объявляет — const FStringView Name = ParsedParameter.ParsedName;
976 Объявляет — const FStringView Type = ParsedParameter.ParsedType;
977 Объявляет — const TCHAR* StorageClass = EnumHasAnyFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::GloballyCoherent) ? TEXT("globallycoherent ") : TEXT("");
978 Объявляет — const FStringView IndexPrefix = ::GetBindlessParameterPrefix(ParsedParameter.BindlessConversionType);
980 Объявляет — TStringBuilder<64> IndexString;
981 Операция — IndexString << IndexPrefix << Name
983 Объявляет — TStringBuilder<512> Result;
986 Если (ParsedParameter.RootCBParameterType == EShaderParameterType::Num)
989   Операция — Result << TEXT("uint ") << IndexString << TEXT("; ")
995 Объявляет — TStringBuilder<64> TypedefName;
996 Операция — TypedefName << TEXT("SafeType") << Name
998 Операция — Result << TEXT("typedef ") << Type << TEXT(" ") << TypedefName << TEXT(";")
1001 Объявляет — TStringBuilder<64> FullType;
1002 Операция — FullType << StorageClass << TypedefName
1004 Объявляет — TStringBuilder<64> HeapName;
1006 Если (EnumHasAnyFlags(PlatformConfiguration.Flags, EShaderParameterParserConfigurationFlags::BindlessUsesArrays))
1008   Объявляет — const FStringView HeapPrefix = GetBindlessArrayHeapPrefix(ParsedParameter.BindlessConversionType);
1010   Операция — HeapName << HeapPrefix << TypedefName
1014   Операция — Result << FullType << TEXT(" ") << HeapName << TEXT("[]; ")
1018 Объявляет — const FString BindlessAccess = PlatformConfiguration.GenerateBindlessAccess(ParsedParameter.BindlessConversionType, FullType, HeapName, IndexString);
1019 Объявляет — const TCHAR* FunctionPrefix = bIsSampler ? TEXT("GetBindlessSampler") : bIsUAV ? TEXT("GetBindlessUAV") : TEXT("GetBindlessSRV");
1024 Операция — Result << FullType << TEXT(" ") << FunctionPrefix << Name << TEXT("() { return ") << BindlessAccess << TEXT("; } ")
1025 Операция — Result << TEXT("static const ") << FullType << TEXT(" ") << Name << TEXT(" = ") << FunctionPrefix << Name << TEXT("();")
1027 Возвращает FString(Result)
```

<a id="sym-1522465"></a>

## FShaderParameterParser::ApplyBindlessModifications

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1030 · function

```
void FShaderParameterParser::ApplyBindlessModifications(FString & PreprocessedShaderSource)
```

AST · строки 1030–1131

```
1032 Если (bBindlessEnabled)
1035   Операция — struct FShaderCodeModifications { int32 CharOffsetStart; int32 CharOffsetEnd; FString Replace; }
1041   Объявляет — TArray<FShaderCodeModifications> Modifications;
1042   Вызывает Modifications.Reserve(ParsedParameters.Num())
1044   Объявляет — const bool bReplaceGlobals = EnumHasAnyFlags(PlatformConfiguration.Flags, EShaderParameterParserConfigurationFlags::ReplaceGlobals);
1046   Перебор — for (const TPair<FString, FParsedShaderParameter>& Itr : ParsedParameters)
1048     Объявляет — const FParsedShaderParameter& ParsedParameter = Itr.Value;
1050     Если (!ParsedParameter.IsFound())
1052       Переходит к следующей итерации — continue;
1055     Если (ParsedParameter.BindlessConversionType != EBindlessConversionType::None)
1057       Объявляет — FShaderCodeModifications Modif;
1058       Записывает в Modif.CharOffsetStart значение ParsedParameter.ParsedCharOffsetStart
1059       Записывает в Modif.CharOffsetEnd значение ParsedParameter.ParsedCharOffsetEnd + 1
1060       Записывает в Modif.Replace значение GenerateBindlessParameterDeclaration(ParsedParameter)
1062       Вызывает Modifications.Add(Modif)
1064     Иначе
1064       Если (bReplaceGlobals)
1066         Если (EnumHasAnyFlags(ParsedParameter.Flags, EParsedShaderParameterFlags::IsGlobalParameter))
1068           Объявляет — FShaderCodeModifications Modif;
1069           Записывает в Modif.CharOffsetStart значение ParsedParameter.ParsedCharOffsetStart
1070           Записывает в Modif.CharOffsetEnd значение ParsedParameter.ParsedCharOffsetEnd + 1
1072           Объявляет — const int32 NumChars = Modif.CharOffsetEnd - Modif.CharOffsetStart;
1073           Объявляет — const FStringView OriginalString(&OriginalParsedShader[Modif.CharOffsetStart], NumChars);
1074           Записывает в Modif.Replace значение PlatformConfiguration.ReplaceGlobal(OriginalString, ParsedParameter.ParsedName)
1076           Если (Modif.Replace != OriginalString)
1078             Вызывает Modifications.Add(Modif)
1085   Если (Modifications.Num() > 0)
1088     Вызывает Modifications.Sort( [](const FShaderCodeModifications& ModifA, const FShaderCodeModifications& ModifB) { return ModifA.CharOffsetStart < ModifB.CharOffsetStart; } )
1096     Объявляет — int32 NewShaderCodeSize = PreprocessedShaderSource.Len();
1097     Перебор — for (const FShaderCodeModifications& Modif : Modifications)
1100       Вызывает check(!Modif.Replace.Contains(TEXT("\n")))
1102       Цикл — for (int32 CharPos = Modif.CharOffsetStart; CharPos < Modif.CharOffsetEnd; CharPos++)
1104         Вызывает ensure(PreprocessedShaderSource[CharPos] != '\n')
1107       Обновляет NewShaderCodeSize операцией += с Modif.Replace.Len() - (Modif.CharOffsetEnd - Modif.CharOffsetStart)
1111     Объявляет — FString NewShaderCode;
1112     Вызывает NewShaderCode.Reserve(NewShaderCodeSize)
1114     Объявляет — int32 CurrentCodePos = 0;
1115     Перебор — for (const FShaderCodeModifications& Modif : Modifications)
1117       Вызывает check(CurrentCodePos <= Modif.CharOffsetStart)
1118       Обновляет NewShaderCode операцией += с PreprocessedShaderSource.Mid(CurrentCodePos, Modif.CharOffsetStart - CurrentCodePos)
1119       Обновляет NewShaderCode операцией += с Modif.Replace
1120       Записывает в CurrentCodePos значение Modif.CharOffsetEnd
1122     Вызывает check(CurrentCodePos <= PreprocessedShaderSource.Len())
1123     Обновляет NewShaderCode операцией += с PreprocessedShaderSource.Mid(CurrentCodePos, PreprocessedShaderSource.Len() - CurrentCodePos)
1126     Записывает в PreprocessedShaderSource значение NewShaderCode
1128     Записывает в bModifiedShader значение true
```

<a id="sym-1522466"></a>

## FShaderParameterParser::ApplyBindlessModifications::__anon5f2301f00602

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1090 · function

```
FShaderParameterParser::ApplyBindlessModifications::__anon5f2301f00602(const FShaderCodeModifications& ModifA, const FShaderCodeModifications& ModifB)
```

Лямбда AST · строки 1090–1092

```
1089 Захват лямбды — []
1091 Возвращает ModifA.CharOffsetStart < ModifB.CharOffsetStart
```

<a id="sym-1522467"></a>

## GetConstantSwizzle

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1133 · function

```
const TCHAR * GetConstantSwizzle(uint16 ByteOffset)
```

AST · строки 1133–1143

```
1135 Выбор ветви — switch (ByteOffset % 16)
1137   Ветка default
1137     Вызывает unimplemented()
1138   Ветка 0
1138     Возвращает TEXT("")
1139   Ветка 4
1139     Возвращает TEXT(".y")
1140   Ветка 8
1140     Возвращает TEXT(".z")
1141   Ветка 12
1141     Возвращает TEXT(".w")
```

<a id="sym-1522468"></a>

## FShaderParameterParser::MoveShaderParametersToRootConstantBuffer

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1145 · function

```
bool FShaderParameterParser::MoveShaderParametersToRootConstantBuffer(const FShaderParametersMetadata * RootParametersStructure,EShaderFrequency ShaderFrequency,FString & PreprocessedShaderSource)
```

AST · строки 1145–1244

```
1150 Объявляет — bool bSuccess = true;
1153 Если (RootParametersStructure && bMoveGlobalsToRootCB)
1155   Объявляет — TStringBuilder<0> ConstantBufferMembers;
1156   Объявляет — bool bNeedDescriptorRangeType = false;
1158   Вызывает IterateShaderParameterMembers( *RootParametersStructure, [&](const FShaderParametersMetadata& ParametersMetadata, const FShaderParametersMetadata::FMember& Member, const TCHAR* ShaderBindingName, uint16 ByteOffset) { FParsedShaderParameter* ParsedParameter = ParsedParameters.Find(ShaderBindingName); if (ParsedParameter && ParsedParameter->IsFound() && ParsedParameter->RootCBParameterType != EShaderParameterType::Num) { const uint32 ConstantRegister = ByteOffset / 16; const TCHAR* ConstantSwizzle = GetConstantSwizzle(ByteOffset); // Detect if we need to add the typedef before the constant buffer. if (ParsedParameter->BaseType == UBMT_DESCRIPTOR_RANGE) { bNeedDescriptorRangeType = true; } #define SVARG(N) N.Len(), N.GetData() if (IsParameterBindless(ParsedParameter->RootCBParameterType)) { const FStringView Prefix = GetBindlessParameterPrefix(ParsedParameter->RootCBParameterType); ConstantBufferMembers.Appendf( TEXT("uint %.*s%.*s : packoffset(c%d%s);\n"), SVARG(Prefix), SVARG(ParsedParameter->ParsedName), ConstantRegister, ConstantSwizzle ); } else if (ParsedParameter->RootCBParameterType == EShaderParameterType::LooseData) { if (!ParsedParameter->ParsedArraySize.IsEmpty()) { ConstantBufferMembers.Appendf( TEXT("%.*s %s[%.*s] : packoffset(c%d%s);\n"), SVARG(ParsedParameter->ParsedType), ShaderBindingName, SVARG(ParsedParameter->ParsedArraySize), ConstantRegister, ConstantSwizzle ); } else { ConstantBufferMembers.Appendf( TEXT("%.*s %s : packoffset(c%d%s);\n"), SVARG(ParsedParameter->ParsedType), ShaderBindingName, ConstantRegister, ConstantSwizzle ); } } #undef SVARG } })
1218   Если (ConstantBufferMembers.Len() > 0)
1220     Объявляет — TStringBuilder<0> ConstantBufferCode;
1223     Если (bNeedDescriptorRangeType)
1225       Вызывает ConstantBufferCode.Append(TEXT("typedef uint2 FDescriptorRange;\n"))
1228     Операция — ConstantBufferCode << PlatformConfiguration.StableConstantBufferType << TEXT(" ") << FShaderParametersMetadata::kRootUniformBufferBindingName << PlatformConfiguration.GetStableConstantBufferRegisterString(ShaderFrequency) << TEXT("\n{\n")
1229     Операция — ConstantBufferCode << ConstantBufferMembers
1230     Операция — ConstantBufferCode << TEXT("}\n\n")
1232     Объявляет — FString NewShaderCode = ( MakeInjectedShaderCodeBlock(TEXT("MoveShaderParametersToRootConstantBuffer"), *ConstantBufferCode) + PreprocessedShaderSource);
1236     Записывает в PreprocessedShaderSource значение MoveTemp(NewShaderCode)
1238     Записывает в bMovedLoosedParametersToRootConstantBuffer значение true
1239     Записывает в bModifiedShader значение true
1243 Возвращает bSuccess
```

<a id="sym-1522469"></a>

## FShaderParameterParser::MoveShaderParametersToRootConstantBuffer::__anon5f2301f00702

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1164 · function

```
FShaderParameterParser::MoveShaderParametersToRootConstantBuffer::__anon5f2301f00702(const FShaderParametersMetadata& ParametersMetadata, const FShaderParametersMetadata::FMember& Member, const TCHAR* ShaderBindingName, uint16 ByteOffset)
```

Лямбда AST · строки 1164–1216

```
1160 Захват лямбды — [&]
1165 Объявляет — FParsedShaderParameter* ParsedParameter = ParsedParameters.Find(ShaderBindingName);
1166 Если (ParsedParameter && ParsedParameter->IsFound() && ParsedParameter->RootCBParameterType != EShaderParameterType::Num)
1168   Объявляет — const uint32 ConstantRegister = ByteOffset / 16;
1169   Объявляет — const TCHAR* ConstantSwizzle = GetConstantSwizzle(ByteOffset);
1172   Если (ParsedParameter->BaseType == UBMT_DESCRIPTOR_RANGE)
1174     Записывает в bNeedDescriptorRangeType значение true
1177   Операция — #define SVARG(N) N.Len(), N.GetData()
1178   Если (IsParameterBindless(ParsedParameter->RootCBParameterType))
1180     Объявляет — const FStringView Prefix = GetBindlessParameterPrefix(ParsedParameter->RootCBParameterType);
1182     Вызывает ConstantBufferMembers.Appendf( TEXT("uint %.*s%.*s : packoffset(c%d%s);\n"), SVARG(Prefix), SVARG(ParsedParameter->ParsedName), ConstantRegister, ConstantSwizzle )
1190   Иначе
1190     Если (ParsedParameter->RootCBParameterType == EShaderParameterType::LooseData)
1192       Если (!ParsedParameter->ParsedArraySize.IsEmpty())
1194         Вызывает ConstantBufferMembers.Appendf( TEXT("%.*s %s[%.*s] : packoffset(c%d%s);\n"), SVARG(ParsedParameter->ParsedType), ShaderBindingName, SVARG(ParsedParameter->ParsedArraySize), ConstantRegister, ConstantSwizzle )
1203       Иначе
1205         Вызывает ConstantBufferMembers.Appendf( TEXT("%.*s %s : packoffset(c%d%s);\n"), SVARG(ParsedParameter->ParsedType), ShaderBindingName, ConstantRegister, ConstantSwizzle )
1214   Операция — #undef SVARG
```

<a id="sym-1522470"></a>

## FShaderParameterParser::ParseAndModify

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1246 · function

```
bool FShaderParameterParser::ParseAndModify(const FShaderCompilerInput & CompilerInput,TArray<FShaderCompilerError> & OutErrors,FString & PreprocessedShaderSource)
```

AST · строки 1246–1309

```
1248 Записывает в bBindlessEnabled значение CompilerInput.IsBindlessEnabled()
1250 Объявляет — const bool bUseStableConstantBuffer = EnumHasAnyFlags(PlatformConfiguration.Flags, EShaderParameterParserConfigurationFlags::UseStableConstantBuffer);
1251 Объявляет — const bool bSupportsBindless = EnumHasAnyFlags(PlatformConfiguration.Flags, EShaderParameterParserConfigurationFlags::SupportsBindless);
1252 Объявляет — const bool bAlwaysParseParams = EnumHasAnyFlags(PlatformConfiguration.Flags, EShaderParameterParserConfigurationFlags::AlwaysParseParams);
1253 Объявляет — const bool bHasRootParameters = (CompilerInput.RootParametersStructure != nullptr);
1254 Объявляет — const bool bRootParametersModification = bUseStableConstantBuffer && (CompilerInput.IsRayTracingShader() || CompilerInput.ShouldUseStableConstantBuffer());
1255 Объявляет — const bool bBindlessModifications = bSupportsBindless && bBindlessEnabled;
1257 Объявляет — const bool bShouldModify = bRootParametersModification || bBindlessModifications;
1260 Объявляет — const bool bShouldParse = bHasRootParameters || bShouldModify || bAlwaysParseParams;
1263 Если (!bShouldParse)
1265   Возвращает true
1268 Записывает в bMoveGlobalsToRootCB значение bRootParametersModification
1269 Записывает в OriginalParsedShader значение PreprocessedShaderSource
1271 Если (!ParseParameters(CompilerInput.RootParametersStructure, OutErrors))
1273   Возвращает false
1276 Объявляет — bool bResult = true;
1278 Если (bShouldModify)
1280   Вызывает RemoveMovingParametersFromSource(PreprocessedShaderSource)
1282   Если (bSupportsBindless)
1284     Вызывает ApplyBindlessModifications(PreprocessedShaderSource)
1287   Если (bMoveGlobalsToRootCB)
1289     Записывает в bResult значение MoveShaderParametersToRootConstantBuffer(CompilerInput.RootParametersStructure, CompilerInput.Target.GetFrequency(), PreprocessedShaderSource)
1292   Ветка препроцессора — #if DO_GUARD_SLOW
1293     Если (bResult)
1295       Если (DidModifyShader())
1297         Вызывает checkSlow(PreprocessedShaderSource != OriginalParsedShader)
1299       Иначе
1301         Вызывает checkSlow(PreprocessedShaderSource == OriginalParsedShader)
1308 Возвращает bResult
```

<a id="sym-1522471"></a>

## FShaderParameterParser::ValidateShaderParameterType

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1311 · function

```
void FShaderParameterParser::ValidateShaderParameterType(const FShaderCompilerInput & CompilerInput,FStringView ShaderBindingName,int32 ReflectionOffset,int32 ReflectionSize,bool bPlatformSupportsPrecisionModifier,FShaderCompilerOutput & CompilerOutput) const
```

AST · строки 1311–1439

```
1319 Объявляет — FString BindingName(ShaderBindingName);
1321 Объявляет — const bool bBindlessHack = RemoveBindlessParameterPrefix(BindingName);
1323 Объявляет — const FShaderParameterParser::FParsedShaderParameter& ParsedParameter = FindParameterInfos(BindingName);
1325 Вызывает check(ParsedParameter.IsFound())
1326 Вызывает check(CompilerInput.RootParametersStructure)
1328 Если (ReflectionSize > 0 && bMovedLoosedParametersToRootConstantBuffer)
1331   Вызывает check(ReflectionOffset == ParsedParameter.ConstantBufferOffset)
1335 Если (!bBindlessHack)
1337   Объявляет — FString ExpectedShaderType;
1338   Вызывает FShaderParametersMetadata::FMember::GenerateShaderParameterType( ExpectedShaderType, bPlatformSupportsPrecisionModifier, ParsedParameter.BaseType, ParsedParameter.PrecisionModifier, ParsedParameter.NumRows, ParsedParameter.NumColumns)
1346   Объявляет — const bool bShouldBeInt = ParsedParameter.BaseType == UBMT_INT32;
1347   Объявляет — const bool bShouldBeUint = ParsedParameter.BaseType == UBMT_UINT32;
1350   Объявляет — bool bIsTypeCorrect = ParsedParameter.ParsedType == ExpectedShaderType;
1352   Если (!bIsTypeCorrect)
1354     Объявляет — auto CheckTypeCorrect = [&ParsedParameter, &ExpectedShaderType](int32 ParsedOffset, int32 ExpectedOffset) -> bool { const FStringView Parsed = ParsedParameter.ParsedType.RightChop(ParsedOffset); const FStringView Expected = FStringView(ExpectedShaderType).RightChop(ExpectedOffset); return Parsed.Compare(Expected, ESearchCase::CaseSensitive) == 0; };
1363     Если (ParsedParameter.ParsedType.StartsWith(TEXT("half")) && ParsedParameter.BaseType == UBMT_FLOAT32)
1365       Записывает в bIsTypeCorrect значение CheckTypeCorrect(4, 5)
1368     Иначе
1368       Если (ParsedParameter.ParsedType.StartsWith(TEXT("float")) && ExpectedShaderType.StartsWith(TEXT("half")))
1370         Записывает в bIsTypeCorrect значение CheckTypeCorrect(5, 4)
1373       Иначе
1373         Если (ParsedParameter.ParsedType.StartsWith(TEXT("min16float")) && ExpectedShaderType.StartsWith(TEXT("float")))
1375           Записывает в bIsTypeCorrect значение CheckTypeCorrect(10, 5)
1377         Иначе
1377           Если (ParsedParameter.ParsedType.StartsWith(TEXT("min16float")) && ExpectedShaderType.StartsWith(TEXT("half")))
1379             Записывает в bIsTypeCorrect значение CheckTypeCorrect(10, 4)
1384   Если (!bIsTypeCorrect && (bShouldBeInt || bShouldBeUint))
1386     Объявляет — FString NewExpectedShaderType;
1387     Если (bShouldBeInt)
1390       Записывает в NewExpectedShaderType значение TEXT("u") + ExpectedShaderType
1392     Иначе
1395       Записывает в NewExpectedShaderType значение ExpectedShaderType
1396       Вызывает NewExpectedShaderType.RemoveAt(0)
1399     Записывает в bIsTypeCorrect значение ParsedParameter.ParsedType == NewExpectedShaderType
1402   Если (!bIsTypeCorrect)
1404     Объявляет — FString CppCodeName = CompilerInput.RootParametersStructure->GetFullMemberCodeName(ParsedParameter.ConstantBufferOffset);
1406     Объявляет — FShaderCompilerError Error(FString::Printf( TEXT("Error: Type %.*s of shader parameter %.*s in shader mismatch the shader parameter structure: %s expects a %s"), ParsedParameter.ParsedType.Len(), ParsedParameter.ParsedType.GetData(), ShaderBindingName.Len(), ShaderBindingName.GetData(), *CppCodeName, *ExpectedShaderType));
1412     Вызывает GetParameterFileAndLine(ParsedParameter, Error.ErrorVirtualFilePath, Error.ErrorLineString)
1414     Вызывает CompilerOutput.Errors.Add(Error)
1415     Записывает в CompilerOutput.bSucceeded значение false
1417     Вызывает AddNoteToDisplayShaderParameterMemberOnCppSide(CompilerInput, ParsedParameter, CompilerOutput)
1422 Если (!bBindlessHack && ReflectionSize > int32(ParsedParameter.MemberSize))
1424   Объявляет — FString CppCodeName = CompilerInput.RootParametersStructure->GetFullMemberCodeName(ParsedParameter.ConstantBufferOffset);
1426   Объявляет — FShaderCompilerError Error(FString::Printf( TEXT("Error: The size required to bind shader parameter %.*s is %i bytes, smaller than %s that is %i bytes in the parameter structure."), ShaderBindingName.Len(), ShaderBindingName.GetData(), ReflectionSize, *CppCodeName, ParsedParameter.MemberSize));
1432   Вызывает GetParameterFileAndLine(ParsedParameter, Error.ErrorVirtualFilePath, Error.ErrorLineString)
1434   Вызывает CompilerOutput.Errors.Add(Error)
1435   Записывает в CompilerOutput.bSucceeded значение false
1437   Вызывает AddNoteToDisplayShaderParameterMemberOnCppSide(CompilerInput, ParsedParameter, CompilerOutput)
```

<a id="sym-1522472"></a>

## FShaderParameterParser::ValidateShaderParameterType::__anon5f2301f00802

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1355 · function

```
bool FShaderParameterParser::ValidateShaderParameterType::__anon5f2301f00802(int32 ParsedOffset, int32 ExpectedOffset)
```

Лямбда AST · строки 1355–1360

```
1354 Захват лямбды — [&ParsedParameter, &ExpectedShaderType]
1356 Объявляет — const FStringView Parsed = ParsedParameter.ParsedType.RightChop(ParsedOffset);
1357 Объявляет — const FStringView Expected = FStringView(ExpectedShaderType).RightChop(ExpectedOffset);
1359 Возвращает Parsed.Compare(Expected, ESearchCase::CaseSensitive) == 0
```

<a id="sym-1522473"></a>

## FShaderParameterParser::ValidateShaderParameterTypes

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1441 · function

```
void FShaderParameterParser::ValidateShaderParameterTypes(const FShaderCompilerInput & CompilerInput,bool bPlatformSupportsPrecisionModifier,FShaderCompilerOutput & CompilerOutput) const
```

AST · строки 1441–1498

```
1447 Если (!CompilerInput.RootParametersStructure)
1449   Завершает вызов без значения
1452 Если (!CompilerOutput.bSucceeded)
1454   Завершает вызов без значения
1457 Объявляет — const TMap<FString, FParameterAllocation>& ParametersFoundByCompiler = CompilerOutput.ParameterMap.GetParameterMap();
1459 Вызывает IterateShaderParameterMembers( *CompilerInput.RootParametersStructure, [&](const FShaderParametersMetadata& ParametersMetadata, const FShaderParametersMetadata::FMember& Member, const TCHAR* ShaderBindingName, uint16 ByteOffset) { if ( Member.GetBaseType() != UBMT_INT32 && Member.GetBaseType() != UBMT_UINT32 && Member.GetBaseType() != UBMT_FLOAT32) { return; } const FParsedShaderParameter& ParsedParameter = ParsedParameters[ShaderBindingName]; // Did not find shader parameter in code. if (!ParsedParameter.IsFound()) { // Verify the shader compiler also did not find this parameter to make sure there is no bug in the parser. checkf( !ParametersFoundByCompiler.Contains(ShaderBindingName), TEXT("Looks like there is a bug in FShaderParameterParser ParameterName=%s DumpDebugInfoPath=%s"), ShaderBindingName, *CompilerInput.DumpDebugInfoPath); return; } int32 BoundOffset = 0; int32 BoundSize = 0; if (const FParameterAllocation* ParameterAllocation = ParametersFoundByCompiler.Find(ShaderBindingName)) { BoundOffset = ParameterAllocation->BaseIndex; BoundSize = ParameterAllocation->Size; } ValidateShaderParameterType(CompilerInput, ShaderBindingName, BoundOffset, BoundSize, bPlatformSupportsPrecisionModifier, CompilerOutput); })
```

<a id="sym-1522474"></a>

## FShaderParameterParser::ValidateShaderParameterTypes::__anon5f2301f00902

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1465 · function

```
FShaderParameterParser::ValidateShaderParameterTypes::__anon5f2301f00902(const FShaderParametersMetadata& ParametersMetadata, const FShaderParametersMetadata::FMember& Member, const TCHAR* ShaderBindingName, uint16 ByteOffset)
```

Лямбда AST · строки 1465–1497

```
1461 Захват лямбды — [&]
1466 Если ( Member.GetBaseType() != UBMT_INT32 && Member.GetBaseType() != UBMT_UINT32 && Member.GetBaseType() != UBMT_FLOAT32)
1471   Завершает вызов без значения
1474 Объявляет — const FParsedShaderParameter& ParsedParameter = ParsedParameters[ShaderBindingName];
1477 Если (!ParsedParameter.IsFound())
1480   Вызывает checkf( !ParametersFoundByCompiler.Contains(ShaderBindingName), TEXT("Looks like there is a bug in FShaderParameterParser ParameterName=%s DumpDebugInfoPath=%s"), ShaderBindingName, *CompilerInput.DumpDebugInfoPath)
1485   Завершает вызов без значения
1488 Объявляет — int32 BoundOffset = 0;
1489 Объявляет — int32 BoundSize = 0;
1490 Если (const FParameterAllocation* ParameterAllocation = ParametersFoundByCompiler.Find(ShaderBindingName))
1492   Записывает в BoundOffset значение ParameterAllocation->BaseIndex
1493   Записывает в BoundSize значение ParameterAllocation->Size
1496 Вызывает ValidateShaderParameterType(CompilerInput, ShaderBindingName, BoundOffset, BoundSize, bPlatformSupportsPrecisionModifier, CompilerOutput)
```

<a id="sym-1522475"></a>

## FShaderParameterParser::ExtractFileAndLine

Source/Runtime/RenderCore/Private/ShaderParameterParser.cpp, строка 1500 · function

```
void FShaderParameterParser::ExtractFileAndLine(int32 PragmaLineOffset,int32 LineOffset,FString & OutFile,FString & OutLine) const
```

AST · строки 1500–1552

```
1502 Если (PragmaLineOffset == -1)
1504   Завершает вызов без значения
1507 Вызывает check(FCString::Strncmp((*OriginalParsedShader) + PragmaLineOffset, TEXT("#line"), 5) == 0)
1509 Объявляет — const int32 ShaderSourceLen = OriginalParsedShader.Len();
1511 Объявляет — int32 StartFilePos = -1;
1512 Объявляет — int32 EndFilePos = -1;
1513 Объявляет — int32 StartLinePos = -1;
1514 Объявляет — int32 EndLinePos = -1;
1516 Цикл — for (int32 Cursor = PragmaLineOffset + 5; Cursor < ShaderSourceLen; Cursor++)
1518   Объявляет — const TCHAR Char = OriginalParsedShader[Cursor];
1520   Если (Char == '\n')
1522     Выходит из ближайшего цикла или switch — break;
1524   Иначе
1524     Если (StartLinePos == -1 && FChar::IsDigit(Char))
1526       Записывает в StartLinePos значение Cursor
1528     Иначе
1528       Если (StartLinePos != -1 && EndLinePos == -1 && !FChar::IsDigit(Char))
1530         Записывает в EndLinePos значение Cursor - 1
1532       Иначе
1532         Если (StartFilePos == -1 && Char == TEXT('"'))
1534           Записывает в StartFilePos значение Cursor + 1
1536         Иначе
1536           Если (StartFilePos != -1 && EndFilePos == -1 && Char == TEXT('"'))
1538             Записывает в EndFilePos значение Cursor - 1
1539             Выходит из ближайшего цикла или switch — break;
1543 Вызывает check(StartFilePos != -1)
1544 Вызывает check(EndFilePos != -1)
1545 Вызывает check(EndLinePos != -1)
1547 Записывает в OutFile значение OriginalParsedShader.Mid(StartFilePos, EndFilePos - StartFilePos + 1)
1548 Объявляет — FString LineBasis = OriginalParsedShader.Mid(StartLinePos, EndLinePos - StartLinePos + 1);
1550 Объявляет — int32 FinalLine = FCString::Atoi(*LineBasis) + LineOffset;
1551 Записывает в OutLine значение FString::FromInt(FinalLine)
```

<a id="sym-1522476"></a>

## FRDGTextureAccess::FRDGTextureAccess

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 9 · function

```
FRDGTextureAccess::FRDGTextureAccess(FRDGTexture * InTexture,ERHIAccess InAccess)
```

AST · строки 9–11

```
10 Инициализирует — : FRDGTextureAccess(InTexture, InTexture ? InTexture->GetSubresourceRange() : FRDGTextureSubresourceRange(), InAccess)
11 Пустое тело функции.
```

<a id="sym-1522477"></a>

## FRDGTextureAccess::FRDGTextureAccess

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 13 · function

```
FRDGTextureAccess::FRDGTextureAccess(FRDGTextureSRV * InTextureSRV,ERHIAccess InAccess)
```

AST · строки 13–15

```
14 Инициализирует — : FRDGTextureAccess(InTextureSRV ? InTextureSRV->GetParent() : nullptr, InTextureSRV ? InTextureSRV->GetSubresourceRange() : FRDGTextureSubresourceRange(), InAccess)
15 Пустое тело функции.
```

<a id="sym-1522478"></a>

## FRDGTextureAccess::FRDGTextureAccess

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 17 · function

```
FRDGTextureAccess::FRDGTextureAccess(FRDGTextureUAV * InTextureUAV,ERHIAccess InAccess)
```

AST · строки 17–19

```
18 Инициализирует — : FRDGTextureAccess(InTextureUAV ? InTextureUAV->GetParent() : nullptr, InTextureUAV ? InTextureUAV->GetSubresourceRange() : FRDGTextureSubresourceRange(), InAccess)
19 Пустое тело функции.
```

<a id="sym-1522479"></a>

## FShaderParameterStructBindingContext::Bind

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 46 · function

```
void FShaderParameterStructBindingContext::Bind(const FShaderParametersMetadata & StructMetaData,const TCHAR * MemberPrefix,uint32 GeneralByteOffset)
```

AST · строки 46–248

```
51 Объявляет — const TArray<FShaderParametersMetadata::FMember>& StructMembers = StructMetaData.GetMembers();
53 Перебор — for (const FShaderParametersMetadata::FMember& Member : StructMembers)
55   Объявляет — EUniformBufferBaseType BaseType = Member.GetBaseType();
57   Объявляет — FString CppName = FString::Printf(TEXT("%s::%s"), StructMetaData.GetStructTypeName(), Member.GetName());
60   Если (BaseType == UBMT_RENDER_TARGET_BINDING_SLOTS)
62     Если (!RenderTargetBindingSlotCppName.IsEmpty())
64       Вызывает UE_LOGF(LogShaders, Fatal, "Render target binding slots collision: %ls & %ls", *RenderTargetBindingSlotCppName, *CppName)
67     Записывает в RenderTargetBindingSlotCppName значение CppName
68     Переходит к следующей итерации — continue;
72   Если (IsRDGResourceAccessType(BaseType))
74     Переходит к следующей итерации — continue;
78   Объявляет — FString ShaderBindingName = FString::Printf(TEXT("%s%s"), MemberPrefix, Member.GetName());
80   Объявляет — uint16 ByteOffset = uint16(GeneralByteOffset + Member.GetOffset());
81   Вызывает check(uint32(ByteOffset) == GeneralByteOffset + Member.GetOffset())
83   Объявляет — const uint32 ArraySize = Member.GetNumElements();
84   Объявляет — const bool bIsArray = ArraySize > 0;
85   Объявляет — const bool bIsRHIResource = ( BaseType == UBMT_TEXTURE || BaseType == UBMT_SRV || BaseType == UBMT_UAV || BaseType == UBMT_SAMPLER || BaseType == UBMT_DESCRIPTOR_RANGE || BaseType == UBMT_RESOURCE_COLLECTION);
93   Объявляет — const bool bIsRDGResource = IsRDGResourceReferenceShaderParameterType(BaseType);
96   Объявляет — const bool bIsVariableNativeType = Member.IsVariableNativeType();
98   Вызывает checkf(BaseType != UBMT_BOOL, TEXT("Should have failed in FShaderParametersMetadata::InitializeLayout()"))
100   Если (BaseType == UBMT_INCLUDED_STRUCT)
102     Вызывает checkf(!bIsArray, TEXT("Array of included structure is impossible."))
103     Вызывает Bind( *Member.GetStructMetadata(), /* MemberPrefix = */ MemberPrefix, /* GeneralByteOffset = */ ByteOffset)
107     Переходит к следующей итерации — continue;
109   Иначе
109     Если (BaseType == UBMT_NESTED_STRUCT && bIsArray)
111       Объявляет — const FShaderParametersMetadata* ChildStruct = Member.GetStructMetadata();
112       Объявляет — uint32 StructSize = ChildStruct->GetSize();
113       Цикл — for (uint32 ArrayElementId = 0; ArrayElementId < (bIsArray ? ArraySize : 1u); ArrayElementId++)
115         Объявляет — FString NewPrefix = FString::Printf(TEXT("%s%s_%d_"), MemberPrefix, Member.GetName(), ArrayElementId);
116         Вызывает Bind( *ChildStruct, /* MemberPrefix = */ *NewPrefix, /* GeneralByteOffset = */ ByteOffset + ArrayElementId * StructSize)
121       Переходит к следующей итерации — continue;
123     Иначе
123       Если (BaseType == UBMT_NESTED_STRUCT && !bIsArray)
125         Объявляет — FString NewPrefix = FString::Printf(TEXT("%s%s_"), MemberPrefix, Member.GetName());
126         Вызывает Bind( *Member.GetStructMetadata(), /* MemberPrefix = */ *NewPrefix, /* GeneralByteOffset = */ ByteOffset)
130         Переходит к следующей итерации — continue;
132       Иначе
132         Если (BaseType == UBMT_REFERENCED_STRUCT || BaseType == UBMT_RDG_UNIFORM_BUFFER)
134           Вызывает checkf(!bIsArray, TEXT("Array of referenced structure is not supported, because the structure is globally uniquely named."))
136           Записывает в ShaderBindingName значение Member.GetStructMetadata()->GetShaderVariableName()
138         Иначе
138           Если (bUseRootShaderParameters && bIsVariableNativeType)
141             Переходит к следующей итерации — continue;
144   Объявляет — const bool bIsResourceArray = bIsArray && (bIsRHIResource || bIsRDGResource);
146   Цикл — for (uint32 ArrayElementId = 0; ArrayElementId < (bIsResourceArray ? ArraySize : 1u); ArrayElementId++)
148     Объявляет — FString ElementShaderBindingName;
149     Если (bIsResourceArray)
151       Ветка препроцессора — #if 0 // HLSLCC does not support array of resources.
152         Записывает в ElementShaderBindingName значение FString::Printf(TEXT("%s[%d]"), *ShaderBindingName, ArrayElementId)
153         Ветка препроцессора — #else
154           Записывает в ElementShaderBindingName значение FString::Printf(TEXT("%s_%d"), *ShaderBindingName, ArrayElementId)
157     Иначе
159       Записывает в ElementShaderBindingName значение ShaderBindingName
162     Если (ShaderGlobalScopeBindings.Contains(ElementShaderBindingName))
164       Вызывает UE_LOGF(LogShaders, Fatal, "%ls can't bind shader parameter %ls, because it has already be bound by %ls.", *CppName, *ElementShaderBindingName, **ShaderGlobalScopeBindings.Find(ShaderBindingName))
167     Объявляет — TOptional<FParameterAllocation> ParameterAllocation = ParametersMap->FindParameterAllocation(ElementShaderBindingName);
168     Если (!ParameterAllocation.IsSet())
170       Переходит к следующей итерации — continue;
173     Вызывает ShaderGlobalScopeBindings.Add(ElementShaderBindingName, CppName)
175     Если (bIsVariableNativeType)
177       Вызывает checkf(ArrayElementId == 0, TEXT("The entire array should be bound instead for RHI parameter submission performance."))
178       Объявляет — uint32 ByteSize = Member.GetMemberSize();
180       Объявляет — FShaderParameterBindings::FParameter Parameter;
181       Записывает в Parameter.BufferIndex значение ParameterAllocation->BufferIndex
182       Записывает в Parameter.BaseIndex значение ParameterAllocation->BaseIndex
183       Записывает в Parameter.ByteOffset значение ByteOffset
184       Записывает в Parameter.ByteSize значение ParameterAllocation->Size
186       Если (uint32(ParameterAllocation->Size) > ByteSize)
188         Вызывает UE_LOGF(LogShaders, Fatal, "The size required to bind shader %ls's (Permutation Id %d) struct %ls parameter %ls is %i bytes, smaller than %ls's %i bytes.", Shader->GetTypeUnfrozen()->GetName(), PermutationId, StructMetaData.GetStructTypeName(), *ElementShaderBindingName, ParameterAllocation->Size, *CppName, ByteSize)
193       Вызывает Bindings->Parameters.Add(Parameter)
195     Иначе
195       Если (BaseType == UBMT_REFERENCED_STRUCT || BaseType == UBMT_RDG_UNIFORM_BUFFER)
197         Вызывает check(!bIsArray)
198         Объявляет — FShaderParameterBindings::FParameterStructReference Parameter;
199         Записывает в Parameter.BufferIndex значение ParameterAllocation->BufferIndex
200         Записывает в Parameter.ByteOffset значение ByteOffset
202         Если (BaseType == UBMT_REFERENCED_STRUCT)
204           Вызывает Bindings->ParameterReferences.Add(Parameter)
206         Иначе
208           Вызывает Bindings->GraphUniformBuffers.Add(Parameter)
211       Иначе
211         Если (bIsRHIResource || bIsRDGResource)
213           Если (IsParameterBindless(ParameterAllocation->Type) || ParameterAllocation->Type == EShaderParameterType::DescriptorRange)
215             Объявляет — FShaderParameterBindings::FBindlessResourceParameter Parameter;
216             Записывает в Parameter.GlobalConstantOffset значение ParameterAllocation->BaseIndex
217             Записывает в Parameter.ByteOffset значение ByteOffset + ArrayElementId * SHADER_PARAMETER_POINTER_ALIGNMENT
218             Записывает в Parameter.BaseType значение BaseType
220             Вызывает Bindings->BindlessResourceParameters.Add(Parameter)
222           Иначе
224             Вызывает checkf(ParameterAllocation->BaseIndex < 256, TEXT("BaseIndex does not fit into uint8. Change FResourceParameter::BaseIndex type to uint16"))
226             Объявляет — FShaderParameterBindings::FResourceParameter Parameter;
227             Записывает в Parameter.BaseIndex значение (uint8)ParameterAllocation->BaseIndex
228             Записывает в Parameter.ByteOffset значение ByteOffset + ArrayElementId * SHADER_PARAMETER_POINTER_ALIGNMENT
229             Записывает в Parameter.BaseType значение BaseType
231             Если (ParameterAllocation->Size != 1)
233               Вызывает UE_LOGF(LogShaders, Fatal, "Error with shader %ls's (Permutation Id %d) parameter %ls is %i bytes, cpp name = %ls." "The shader compiler should give precisely which elements of an array did not get compiled out, " "for optimal automatic render graph pass dependency with ClearUnusedGraphResources().", Shader->GetTypeUnfrozen()->GetName(), PermutationId, *ElementShaderBindingName, ParameterAllocation->Size, *CppName)
239             Вызывает Bindings->ResourceParameters.Add(Parameter)
242         Иначе
244           Вызывает checkf(0, TEXT("Unexpected base type for a shader parameter struct member."))
```

<a id="sym-1522480"></a>

## FShaderParameterBindings::BindForLegacyShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 251 · function

```
void FShaderParameterBindings::BindForLegacyShaderParameters(const FShader * Shader,int32 PermutationId,const FShaderParameterMap & ParametersMap,const FShaderParametersMetadata & StructMetaData,bool bShouldBindEverything)
```

AST · строки 251–331

```
253 Объявляет — const FShaderType* Type = Shader->GetTypeUnfrozen();
254 Вызывает checkf(StructMetaData.GetSize() < (1 << (sizeof(uint16) * 8)), TEXT("Shader parameter structure can only have a size < 65536 bytes."))
255 Вызывает check(this == &Shader->Bindings)
257 Выбор ветви — switch (Type->GetFrequency())
259   Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
260     Ветка SF_Mesh
261     Ветка SF_Amplification
263   Ветка SF_Vertex
264   Ветка SF_Pixel
265   Ветка SF_Geometry
266   Ветка SF_Compute
267   Ветка SF_WorkGraphComputeNode
268     Выходит из ближайшего цикла или switch — break;
269   Ветка default
270     Вызывает checkf(0, TEXT("Invalid shader frequency for this shader binding technique."))
271     Выходит из ближайшего цикла или switch — break;
274 Объявляет — FShaderParameterStructBindingContext BindingContext;
275 Записывает в BindingContext.Shader значение Shader
276 Записывает в BindingContext.PermutationId значение PermutationId
277 Записывает в BindingContext.Bindings значение this
278 Записывает в BindingContext.ParametersMap значение &ParametersMap
282 Объявляет — const TCHAR* ShaderBindingName = FShaderParametersMetadata::kRootUniformBufferBindingName;
283 Записывает в BindingContext.bUseRootShaderParameters значение ParametersMap.ContainsParameterAllocation(ShaderBindingName)
285 Если (BindingContext.bUseRootShaderParameters)
287   Объявляет — const FParameterAllocation& Allocation = ParametersMap.ParameterMap.FindChecked(ShaderBindingName);
289   Вызывает check(int32(Allocation.BufferIndex) == FShaderParametersMetadata::kRootCBufferBindingIndex)
290   Вызывает check(uint32(Allocation.BaseIndex + Allocation.Size) <= StructMetaData.GetSize())
291   Вызывает check(Allocation.Type == EShaderParameterType::LooseData)
293   Объявляет — FShaderParameterBindings::FParameter Parameter;
294   Записывает в Parameter.BufferIndex значение Allocation.BufferIndex
295   Записывает в Parameter.BaseIndex значение Allocation.BaseIndex
296   Записывает в Parameter.ByteOffset значение Allocation.BaseIndex
297   Записывает в Parameter.ByteSize значение Allocation.Size
299   Вызывает Parameters.Add(Parameter)
301   Вызывает BindingContext.ShaderGlobalScopeBindings.Add(ShaderBindingName, StructMetaData.GetStructTypeName())
302   Записывает в Allocation.bBound значение true
306 Вызывает BindingContext.Bind( StructMetaData, /* MemberPrefix = */ TEXT(""), /* ByteOffset = */ 0)
311 Записывает в StructureLayoutHash значение StructMetaData.GetLayoutHash()
312 Записывает в RootParameterBufferIndex значение kInvalidBufferIndex
314 Объявляет — TArray<FString> AllParameterNames;
315 Вызывает ParametersMap.GetAllParameterNames(AllParameterNames)
316 Если (bShouldBindEverything && BindingContext.ShaderGlobalScopeBindings.Num() != AllParameterNames.Num())
318   Объявляет — FString ErrorString = FString::Printf( TEXT("Shader %s, permutation %d has unbound parameters not represented in the parameter struct:"), Type->GetName(), PermutationId);
321   Перебор — for (const FString& GlobalParameterName : AllParameterNames)
323     Если (!BindingContext.ShaderGlobalScopeBindings.Contains(GlobalParameterName))
325       Обновляет ErrorString операцией += с FString::Printf(TEXT("\n  %s"), *GlobalParameterName)
329   Вызывает ensureMsgf(false, TEXT("%s"), *ErrorString)
```

<a id="sym-1522481"></a>

## FShaderParameterBindings::BindForRootShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 333 · function

```
void FShaderParameterBindings::BindForRootShaderParameters(const FShader * Shader,int32 PermutationId,const FShaderParameterMap & ParametersMap)
```

AST · строки 333–399

```
335 Объявляет — const FShaderType* Type = Shader->GetTypeUnfrozen();
336 Вызывает check(this == &Shader->Bindings)
337 Вызывает check(Type->GetRootParametersMetadata())
339 Объявляет — const FShaderParametersMetadata& StructMetaData = *Type->GetRootParametersMetadata();
340 Вызывает checkf(StructMetaData.GetSize() < (1 << (sizeof(uint16) * 8)), TEXT("Shader parameter structure can only have a size < 65536 bytes."))
342 Выбор ветви — switch (Type->GetFrequency())
344   Ветка SF_RayGen
345   Ветка SF_RayMiss
346   Ветка SF_RayHitGroup
347   Ветка SF_RayCallable
348     Выходит из ближайшего цикла или switch — break;
349   Ветка default
350     Вызывает checkf(0, TEXT("Invalid shader frequency for this shader binding technic."))
351     Выходит из ближайшего цикла или switch — break;
354 Объявляет — FShaderParameterStructBindingContext BindingContext;
355 Записывает в BindingContext.Shader значение Shader
356 Записывает в BindingContext.PermutationId значение PermutationId
357 Записывает в BindingContext.Bindings значение this
358 Записывает в BindingContext.ParametersMap значение &ParametersMap
359 Записывает в BindingContext.bUseRootShaderParameters значение true
360 Вызывает BindingContext.Bind( StructMetaData, /* MemberPrefix = */ TEXT(""), /* ByteOffset = */ 0)
365 Записывает в StructureLayoutHash значение StructMetaData.GetLayoutHash()
369 Объявляет — const TCHAR* ShaderBindingName = FShaderParametersMetadata::kRootUniformBufferBindingName;
370 Если (TOptional<FParameterAllocation> Parameter = ParametersMap.FindParameterAllocation(ShaderBindingName))
372   Вызывает BindingContext.ShaderGlobalScopeBindings.Add(ShaderBindingName, ShaderBindingName)
373   Записывает в RootParameterBufferIndex значение Parameter->BufferIndex
375 Иначе
377   Вызывает check(RootParameterBufferIndex == FShaderParameterBindings::kInvalidBufferIndex)
381 Объявляет — TArray<FString> AllParameterNames;
382 Вызывает ParametersMap.GetAllParameterNames(AllParameterNames)
383 Если (BindingContext.ShaderGlobalScopeBindings.Num() != AllParameterNames.Num())
385   Объявляет — FString ErrorString = FString::Printf( TEXT("Shader %s, permutation %d has unbound parameters not represented in the parameter struct:"), Type->GetName(), PermutationId);
389   Перебор — for (const FString& GlobalParameterName : AllParameterNames)
391     Если (!BindingContext.ShaderGlobalScopeBindings.Contains(GlobalParameterName))
393       Обновляет ErrorString операцией += с FString::Printf(TEXT("\n  %s"), *GlobalParameterName)
397   Вызывает UE_LOGF(LogShaders, Fatal, "%ls", *ErrorString)
```

<a id="sym-1522482"></a>

## FRenderTargetBinding::Validate

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 401 · function

```
bool FRenderTargetBinding::Validate() const
```

AST · строки 401–412

```
403 Если (!Texture)
405   Вызывает checkf(LoadAction == ERenderTargetLoadAction::ENoAction, TEXT("Can't have a load action when no texture is bound."))
408   Вызывает checkf(!ResolveTexture, TEXT("Can't have a resolve texture when no render target texture is bound."))
411 Возвращает true
```

<a id="sym-1522483"></a>

## FDepthStencilBinding::Validate

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 414 · function

```
bool FDepthStencilBinding::Validate() const
```

AST · строки 414–466

```
416 Если (Texture)
418   Объявляет — EPixelFormat PixelFormat = Texture->Desc.Format;
419   Объявляет — const TCHAR* FormatString = GetPixelFormatString(PixelFormat);
421   Объявляет — bool bIsDepthFormat = PixelFormat == PF_DepthStencil || PixelFormat == PF_ShadowDepth || PixelFormat == PF_D24 || PixelFormat == PF_R32_FLOAT;
422   Вызывает checkf(bIsDepthFormat, TEXT("Can't bind texture %s as a depth stencil because its pixel format is %s."), Texture->Name, FormatString)
426   Вызывает checkf(DepthStencilAccess != FExclusiveDepthStencil::DepthNop_StencilNop, TEXT("Texture %s is bound but both depth / stencil are set to no-op."), Texture->Name)
430   Объявляет — bool bHasStencil = PixelFormat == PF_DepthStencil;
431   Если (!bHasStencil)
433     Вызывает checkf(StencilLoadAction == ERenderTargetLoadAction::ENoAction, TEXT("Unable to load stencil of texture %s that have a pixel format %s that does not support stencil."), Texture->Name, FormatString)
437     Вызывает checkf(!DepthStencilAccess.IsUsingStencil(), TEXT("Unable to have stencil access on texture %s that have a pixel format %s that does not support stencil."), Texture->Name, FormatString)
442   Объявляет — bool bReadDepth = DepthStencilAccess.IsUsingDepth() && !DepthStencilAccess.IsDepthWrite();
443   Объявляет — bool bReadStencil = DepthStencilAccess.IsUsingStencil() && !DepthStencilAccess.IsStencilWrite();
445   Вызывает checkf(!(bReadDepth && DepthLoadAction != ERenderTargetLoadAction::ELoad), TEXT("Depth read access without depth load action on texture %s."), Texture->Name)
449   Вызывает checkf(!(bReadStencil && StencilLoadAction != ERenderTargetLoadAction::ELoad), TEXT("Stencil read access without stencil load action on texture %s."), Texture->Name)
453 Иначе
455   Вызывает checkf(!ResolveTexture, TEXT("Can't have a depth stencil resolve texture when no depth stencil target texture is bound."))
457   Вызывает checkf(DepthLoadAction == ERenderTargetLoadAction::ENoAction, TEXT("Can't have a depth load action when no texture is bound."))
459   Вызывает checkf(StencilLoadAction == ERenderTargetLoadAction::ENoAction, TEXT("Can't have a stencil load action when no texture is bound."))
461   Вызывает checkf(DepthStencilAccess == FExclusiveDepthStencil::DepthNop_StencilNop, TEXT("Can't have a depth stencil access when no texture is bound."))
465 Возвращает true
```

<a id="sym-1522484"></a>

## EmitNullShaderParameterFatalError

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 468 · function

```
void EmitNullShaderParameterFatalError(const TShaderRef<FShader> & Shader,const FShaderParametersMetadata * ParametersMetadata,uint16 MemberOffset)
```

AST · строки 468–479

```
470 Объявляет — FString MemberName = ParametersMetadata->GetFullMemberCodeName(MemberOffset);
472 Объявляет — const TCHAR* ShaderClassName = Shader.GetType()->GetName();
474 Вызывает UE_LOGF(LogShaders, Fatal, "%ls's required shader parameter %ls::%ls was not set.", ShaderClassName, ParametersMetadata->GetStructTypeName(), *MemberName)
```

<a id="sym-1522485"></a>

## EmitIncompatibleShaderParameterFatalError

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 481 · function

```
void EmitIncompatibleShaderParameterFatalError(const TShaderRef<FShader> & Shader,const FShaderParametersMetadata * ParametersMetadata,uint16 MemberOffset)
```

AST · строки 481–492

```
483 Объявляет — const FString MemberName = ParametersMetadata->GetFullMemberCodeName(MemberOffset);
485 Объявляет — const TCHAR* ShaderClassName = Shader.GetType()->GetName();
487 Вызывает UE_LOG(LogShaders, Fatal, TEXT("%s's required shader parameter %s::%s is not compatible with shader stage."), ShaderClassName, ParametersMetadata->GetStructTypeName(), *MemberName)
```

<a id="sym-1522486"></a>

## FShaderParameterReader::FShaderParameterReader

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 497 · prototype

```
FShaderParameterReader::FShaderParameterReader()
```

Явное объявление · строки 497–497

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1522487"></a>

## FShaderParameterReader::FShaderParameterReader

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 498 · function

```
FShaderParameterReader::FShaderParameterReader(const void * InData,uint64 InDataSize)
```

AST · строки 498–498

```
498 Инициализирует — : Data(reinterpret_cast<const uint8*>(InData)), DataSize(InDataSize)
498 Пустое тело функции.
```

<a id="sym-1522488"></a>

## FShaderParameterReader::FShaderParameterReader

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 499 · function

```
FShaderParameterReader::FShaderParameterReader(TConstArrayView<uint8> InData)
```

AST · строки 499–499

```
499 Инициализирует — : Data(reinterpret_cast<const uint8*>(InData.GetData())), DataSize(InData.Num())
499 Пустое тело функции.
```

<a id="sym-1522489"></a>

## FShaderParameterReader::GetRawPointer

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 502 · function

```
const void * FShaderParameterReader::GetRawPointer(const TParameterIn & InParameter) const
```

AST · строки 502–506

```
504 Вызывает checkSlow(InParameter.ByteOffset <= DataSize)
505 Возвращает (Data + InParameter.ByteOffset)
```

<a id="sym-1522490"></a>

## FShaderParameterReader::Read

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 509 · function

```
const TParameterOut & FShaderParameterReader::Read(const TParameterIn & InParameter) const
```

Границы Ctags · строки 509–513

```
511 Вызывает checkSlow(InParameter.ByteOffset + sizeof(TParameterOut) <= DataSize)
512 Возвращает *reinterpret_cast<const TParameterOut*>(Data + InParameter.ByteOffset)
```

<a id="sym-1522491"></a>

## ValidateShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 521 · function

```
void ValidateShaderParameters(const TShaderRef<FShader> & Shader,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ExclusionList)
```

AST · строки 521–616

```
523 Объявляет — const FShaderParameterBindings& Bindings = Shader->Bindings;
525 Вызывает checkf( Bindings.StructureLayoutHash == ParametersMetadata->GetLayoutHash(), TEXT("Shader %s's parameter structure has changed without recompilation of the shader"), Shader.GetType()->GetName())
530 Объявляет — const FShaderParameterReader Reader(ParametersData, ParametersMetadata->GetSize());
532 Объявляет — const TCHAR* ShaderClassName = Shader.GetType()->GetName();
533 Объявляет — const TCHAR* ShaderParameterStructName = ParametersMetadata->GetStructTypeName();
535 Объявляет — FRHIShader* RHIShader = Shader.GetRHIShaderBase(Shader->GetFrequency());
537 Перебор — for (const FShaderParameterBindings::FResourceParameter& Parameter : Bindings.ResourceParameters)
539   Объявляет — const EUniformBufferBaseType BaseType = static_cast<EUniformBufferBaseType>(Parameter.BaseType);
540   Выбор ветви — switch (BaseType)
542     Ветка UBMT_TEXTURE
543     Ветка UBMT_SRV
544     Ветка UBMT_UAV
545     Ветка UBMT_SAMPLER
546     Ветка UBMT_RESOURCE_COLLECTION
548       Объявляет — const FRHIResource* Resource = Reader.Read<const FRHIResource*>(Parameter);
549       Если (!Resource && !ExclusionList.Contains(Parameter.BaseIndex))
551         Вызывает EmitNullShaderParameterFatalError(Shader, ParametersMetadata, Parameter.ByteOffset)
553       Выходит из ближайшего цикла или switch — break;
555     Ветка UBMT_RDG_TEXTURE
557       Объявляет — const FRDGTexture* GraphTexture = Reader.Read<const FRDGTexture*>(Parameter);
558       Если (!GraphTexture && !ExclusionList.Contains(Parameter.BaseIndex))
560         Вызывает EmitNullShaderParameterFatalError(Shader, ParametersMetadata, Parameter.ByteOffset)
562       Выходит из ближайшего цикла или switch — break;
564     Ветка UBMT_RDG_TEXTURE_SRV
566       Объявляет — const FRDGResource* GraphResource = Reader.Read<const FRDGResource*>(Parameter);
568       Если (GRHIGlobals.SupportsDedicatedSRVGraphicsNonPixelAccess && IsValidPreRasterizationFrequency(Shader->GetFrequency()))
570         Вызывает EmitIncompatibleShaderParameterFatalError(Shader, ParametersMetadata, Parameter.ByteOffset)
573       Если (!GraphResource && !ExclusionList.Contains(Parameter.BaseIndex))
575         Вызывает EmitNullShaderParameterFatalError(Shader, ParametersMetadata, Parameter.ByteOffset)
577       Выходит из ближайшего цикла или switch — break;
579     Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
580     Ветка UBMT_RDG_BUFFER_SRV
581     Ветка UBMT_RDG_TEXTURE_UAV
582     Ветка UBMT_RDG_BUFFER_UAV
584       Объявляет — const FRDGResource* GraphResource = Reader.Read<const FRDGResource*>(Parameter);
586       Если (!GraphResource && !ExclusionList.Contains(Parameter.BaseIndex))
588         Вызывает EmitNullShaderParameterFatalError(Shader, ParametersMetadata, Parameter.ByteOffset)
590       Выходит из ближайшего цикла или switch — break;
592     Ветка default
593       Выходит из ближайшего цикла или switch — break;
598 Перебор — for (const FShaderParameterBindings::FParameterStructReference& Parameter : Bindings.GraphUniformBuffers)
600   Объявляет — const FRDGUniformBufferBinding& UniformBufferBinding = Reader.Read<FRDGUniformBufferBinding>(Parameter);
601   Если (!UniformBufferBinding)
603     Вызывает EmitNullShaderParameterFatalError(Shader, ParametersMetadata, Parameter.ByteOffset)
608 Перебор — for (const FShaderParameterBindings::FParameterStructReference& Parameter : Bindings.ParameterReferences)
610   Объявляет — const FUniformBufferBinding& UniformBufferBinding = Reader.Read<FUniformBufferBinding>(Parameter);
611   Если (!UniformBufferBinding)
613     Вызывает EmitNullShaderParameterFatalError(Shader, ParametersMetadata, Parameter.ByteOffset)
```

<a id="sym-1522492"></a>

## ValidateShaderParameterResourcesRHI

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 618 · function

```
void ValidateShaderParameterResourcesRHI(const void * Contents,const FRHIUniformBufferLayout & Layout)
```

AST · строки 618–645

```
620 Цикл — for (int32 Index = 0, Count = Layout.Resources.Num(); Index < Count; ++Index)
622   Объявляет — const auto Parameter = Layout.Resources[Index];
624   Объявляет — FRHIResource* Resource = GetShaderParameterResourceRHI(Contents, Parameter.MemberOffset, Parameter.MemberType);
626   Объявляет — const bool bSRVorUAV = Parameter.MemberType == UBMT_SRV || Parameter.MemberType == UBMT_UAV || Parameter.MemberType == UBMT_RDG_TEXTURE_SRV || Parameter.MemberType == UBMT_RDG_TEXTURE_UAV || Parameter.MemberType == UBMT_RDG_TEXTURE_NON_PIXEL_SRV || Parameter.MemberType == UBMT_RDG_BUFFER_SRV || Parameter.MemberType == UBMT_RDG_BUFFER_UAV || Parameter.MemberType == UBMT_RESOURCE_COLLECTION;
638   Если (GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1 && bSRVorUAV)
640     Переходит к следующей итерации — continue;
643   Вызывает checkf(Resource, TEXT("Null resource entry in uniform buffer parameters: %s.Resources[%u], ResourceType 0x%x."), *Layout.GetDebugName(), Index, Parameter.MemberType)
```

<a id="sym-1522493"></a>

## GetSpecializationResourceExclusions

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 649 · function

```
FResourceExclusionArray GetSpecializationResourceExclusions(const TShaderRef<FShader> & Shader)
```

AST · строки 649–681

```
651 Ветка препроцессора — #if PLATFORM_SUPPORTS_SPECIALIZATION_CONSTANTS
652   Объявляет — FRHIShader* RHIShader = Shader.GetRHIShaderBase(Shader->GetFrequency());
653   Если (RHIShader->HasSpecializationConstants())
655     Объявляет — FResourceExclusionArray ResourceExclusions;
657     Объявляет — const uint32 SpecializationHash = GetTypeHash(Shader.GetSpecializationConstants());
658     Объявляет — const FShaderParameterBindings& Bindings = Shader->Bindings;
660     Перебор — for (const FShaderParameterBindings::FResourceParameter& Parameter : Bindings.ResourceParameters)
663       Если (RHIShader->IsExcludedFromSpecialization(Parameter.BaseIndex, SpecializationHash))
665         Вызывает ResourceExclusions.Add(Parameter.BaseIndex)
668     Перебор — for (const FShaderParameterBindings::FBindlessResourceParameter& Parameter : Bindings.BindlessResourceParameters)
671       Если (RHIShader->IsExcludedFromSpecialization(Parameter.GlobalConstantOffset, SpecializationHash))
673         Вызывает ResourceExclusions.Add(Parameter.GlobalConstantOffset)
677     Возвращает ResourceExclusions
680 Возвращает FResourceExclusionArray()
```

<a id="sym-1522494"></a>

## ExtractShaderParameterResource

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 684 · function

```
FRHIShaderParameterResource ExtractShaderParameterResource(FShaderParameterReader Reader,const BindingParameterType & Parameter)
```

AST · строки 684–754

```
686 Объявляет — const EUniformBufferBaseType BaseType = static_cast<EUniformBufferBaseType>(Parameter.BaseType);
688 Выбор ветви — switch (BaseType)
690   Ветка UBMT_TEXTURE
692     Объявляет — FRHITexture* Texture = Reader.Read<FRHITexture*>(Parameter);
693     Вызывает checkSlow(Texture)
694     Возвращает FRHIShaderParameterResource(Texture, GetParameterIndex(Parameter))
696   Ветка UBMT_SRV
698     Объявляет — FRHIShaderResourceView* ShaderResourceView = Reader.Read<FRHIShaderResourceView*>(Parameter);
699     Вызывает checkSlow(ShaderResourceView)
700     Возвращает FRHIShaderParameterResource(ShaderResourceView, GetParameterIndex(Parameter))
702   Ветка UBMT_UAV
704     Объявляет — FRHIUnorderedAccessView* UnorderedAccessView = Reader.Read<FRHIUnorderedAccessView*>(Parameter);
705     Вызывает checkSlow(UnorderedAccessView)
706     Возвращает FRHIShaderParameterResource(UnorderedAccessView, GetParameterIndex(Parameter))
708   Ветка UBMT_SAMPLER
710     Объявляет — FRHISamplerState* SamplerState = Reader.Read<FRHISamplerState*>(Parameter);
711     Вызывает checkSlow(SamplerState)
712     Возвращает FRHIShaderParameterResource(SamplerState, GetParameterIndex(Parameter))
714   Ветка UBMT_DESCRIPTOR_RANGE
716     Объявляет — FRHIDescriptorRange* DescriptorRange = Reader.Read<FRHIDescriptorRange*>(Parameter);
717     Вызывает checkSlow(DescriptorRange)
718     Возвращает FRHIShaderParameterResource(DescriptorRange, GetParameterIndex(Parameter))
720   Ветка UBMT_RESOURCE_COLLECTION
722     Объявляет — FRHIResourceCollection* Collection = Reader.Read<FRHIResourceCollection*>(Parameter);
723     Вызывает checkSlow(Collection)
724     Возвращает FRHIShaderParameterResource(Collection, GetParameterIndex(Parameter))
726   Ветка UBMT_RDG_TEXTURE
728     Объявляет — FRDGTexture* RDGTexture = Reader.Read<FRDGTexture*>(Parameter);
729     Вызывает checkSlow(RDGTexture)
730     Вызывает RDGTexture->MarkResourceAsUsed()
731     Возвращает FRHIShaderParameterResource(RDGTexture->GetRHI(), GetParameterIndex(Parameter))
733   Ветка UBMT_RDG_TEXTURE_SRV
734   Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
735   Ветка UBMT_RDG_BUFFER_SRV
737     Объявляет — FRDGShaderResourceView* RDGShaderResourceView = Reader.Read<FRDGShaderResourceView*>(Parameter);
738     Вызывает checkSlow(RDGShaderResourceView)
739     Вызывает RDGShaderResourceView->MarkResourceAsUsed()
740     Возвращает FRHIShaderParameterResource(RDGShaderResourceView->GetRHI(), GetParameterIndex(Parameter))
742   Ветка UBMT_RDG_TEXTURE_UAV
743   Ветка UBMT_RDG_BUFFER_UAV
745     Объявляет — FRDGUnorderedAccessView* RDGUnorderedAccessView = Reader.Read<FRDGUnorderedAccessView*>(Parameter);
746     Вызывает checkSlow(RDGUnorderedAccessView)
747     Вызывает RDGUnorderedAccessView->MarkResourceAsUsed()
748     Возвращает FRHIShaderParameterResource(RDGUnorderedAccessView->GetRHI(), GetParameterIndex(Parameter))
750   Ветка default
751     Вызывает checkf(false, TEXT("Unhandled resource type?"))
752     Возвращает FRHIShaderParameterResource()
```

<a id="sym-1522495"></a>

## IterateShaderParameterMembersInternal

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 757 · function

```
void IterateShaderParameterMembersInternal(const FShaderParametersMetadata & ParametersMetadata,uint16 ByteOffset,TParameterFunction Lambda)
```

AST · строки 757–804

```
762 Перебор — for (const FShaderParametersMetadata::FMember& Member : ParametersMetadata.GetMembers())
764   Объявляет — EUniformBufferBaseType BaseType = Member.GetBaseType();
765   Объявляет — const uint16 MemberOffset = ByteOffset + uint16(Member.GetOffset());
766   Объявляет — const uint32 NumElements = Member.GetNumElements();
768   Если (BaseType == UBMT_INCLUDED_STRUCT)
770     Вызывает check(NumElements == 0)
771     Вызывает IterateShaderParameterMembersInternal(*Member.GetStructMetadata(), MemberOffset, Lambda)
773   Иначе
773     Если (BaseType == UBMT_NESTED_STRUCT && NumElements == 0)
775       Вызывает IterateShaderParameterMembersInternal(*Member.GetStructMetadata(), MemberOffset, Lambda)
777     Иначе
777       Если (BaseType == UBMT_NESTED_STRUCT && NumElements > 0)
779         Объявляет — const FShaderParametersMetadata& NewParametersMetadata = *Member.GetStructMetadata();
780         Цикл — for (uint32 ArrayElementId = 0; ArrayElementId < NumElements; ArrayElementId++)
782           Объявляет — uint16 NewStructOffset = MemberOffset + ArrayElementId * NewParametersMetadata.GetSize();
783           Вызывает IterateShaderParameterMembersInternal(NewParametersMetadata, NewStructOffset, Lambda)
786       Иначе
788         Объявляет — const bool bParametersAreExpanded = NumElements > 0 && (IsShaderParameterTypeRHIResource(BaseType) || IsRDGResourceReferenceShaderParameterType(BaseType));
789         Если (bParametersAreExpanded)
791           Объявляет — const uint16 ElementSize = SHADER_PARAMETER_POINTER_ALIGNMENT;
793           Цикл — for (uint32 Index = 0; Index < NumElements; Index++)
795             Вызывает Lambda(BaseType, MemberOffset + Index * ElementSize)
798         Иначе
800           Вызывает Lambda(BaseType, MemberOffset)
```

<a id="sym-1522496"></a>

## DoesBaseTypeSupportBindless

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 806 · function

```
bool DoesBaseTypeSupportBindless(EUniformBufferBaseType Type)
```

AST · строки 806–825

```
808 Выбор ветви — switch (Type)
810   Ветка UBMT_TEXTURE
811   Ветка UBMT_SRV
812   Ветка UBMT_UAV
813   Ветка UBMT_SAMPLER
814   Ветка UBMT_RDG_TEXTURE
815   Ветка UBMT_RDG_TEXTURE_SRV
816   Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
817   Ветка UBMT_RDG_TEXTURE_UAV
818   Ветка UBMT_RDG_BUFFER_SRV
819   Ветка UBMT_RDG_BUFFER_UAV
820   Ветка UBMT_RESOURCE_COLLECTION
821   Ветка UBMT_DESCRIPTOR_RANGE
822     Возвращает true
824 Возвращает false
```

<a id="sym-1522497"></a>

## SetAllShaderParametersAsBindless

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 827 · function

```
void SetAllShaderParametersAsBindless(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParametersMetadata * ParametersMetadata,const void * InParametersData)
```

AST · строки 827–854

```
832 Объявляет — TConstArrayView<uint8> ParametersData((const uint8*)InParametersData, ParametersMetadata->GetSize());
834 Объявляет — const FShaderParameterReader Reader(ParametersData);
836 Объявляет — uint16 ByteOffset = 0;
837 Вызывает IterateShaderParameterMembersInternal(*ParametersMetadata, ByteOffset, [&BatchedParameters, Reader](EUniformBufferBaseType BaseType, uint16 ByteOffset) { if (DoesBaseTypeSupportBindless(BaseType)) { FShaderParameterBindings::FBindlessResourceParameter Parameter{}; Parameter.GlobalConstantOffset = ByteOffset; Parameter.ByteOffset = ByteOffset; Parameter.BaseType = BaseType; // Make sure the resource wasn't set to null if (Reader.Read<void*>(Parameter)) { const FRHIShaderParameterResource ShaderParameterResource = ExtractShaderParameterResource(Reader, Parameter); BatchedParameters.AddBindlessParameter(ShaderParameterResource); } } })
```

<a id="sym-1522498"></a>

## SetAllShaderParametersAsBindless::__anona5ed71a80102

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 838 · function

```
SetAllShaderParametersAsBindless::__anona5ed71a80102(EUniformBufferBaseType BaseType, uint16 ByteOffset)
```

Лямбда AST · строки 838–853

```
837 Захват лямбды — [&BatchedParameters, Reader]
839 Если (DoesBaseTypeSupportBindless(BaseType))
841   Объявляет — FShaderParameterBindings::FBindlessResourceParameter Parameter{};
842   Записывает в Parameter.GlobalConstantOffset значение ByteOffset
843   Записывает в Parameter.ByteOffset значение ByteOffset
844   Записывает в Parameter.BaseType значение BaseType
847   Если (Reader.Read<void*>(Parameter))
849     Объявляет — const FRHIShaderParameterResource ShaderParameterResource = ExtractShaderParameterResource(Reader, Parameter);
850     Вызывает BatchedParameters.AddBindlessParameter(ShaderParameterResource)
```

<a id="sym-1522499"></a>

## ExtractShaderParameterResources

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 856 · function

```
void ExtractShaderParameterResources(TArray<FRHIShaderParameterResource> & OutResourceParameters,TArray<FRHIShaderParameterResource> & OutBindlessParameters,const FShaderParameterBindings & Bindings,TConstArrayView<uint8> ParametersData,EUniformBufferBindingFlags UniformBufferBindingFlags)
```

AST · строки 856–910

```
863 Объявляет — const FShaderParameterReader Reader(ParametersData);
865 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
866   Если (int32 NumBindings = Bindings.BindlessResourceParameters.Num())
868     Вызывает OutBindlessParameters.Reserve(NumBindings)
870     Перебор — for (const FShaderParameterBindings::FBindlessResourceParameter& Parameter : Bindings.BindlessResourceParameters)
872       Объявляет — const FRHIShaderParameterResource ShaderParameterResource = ExtractShaderParameterResource(Reader, Parameter);
873       Вызывает OutBindlessParameters.Emplace(ShaderParameterResource)
878 Объявляет — const int32 NumBindings = Bindings.ResourceParameters.Num() + Bindings.GraphUniformBuffers.Num() + Bindings.ParameterReferences.Num();
880 Если (NumBindings)
882   Вызывает OutResourceParameters.Reserve(NumBindings)
884   Перебор — for (const FShaderParameterBindings::FResourceParameter& Parameter : Bindings.ResourceParameters)
886     Объявляет — const FRHIShaderParameterResource ShaderParameterResource = ExtractShaderParameterResource(Reader, Parameter);
887     Вызывает OutResourceParameters.Emplace(ShaderParameterResource)
890   Перебор — for (const FShaderParameterBindings::FParameterStructReference& Parameter : Bindings.GraphUniformBuffers)
892     Объявляет — const FRDGUniformBufferBinding& UniformBufferBinding = Reader.Read<FRDGUniformBufferBinding>(Parameter);
893     Если (EnumHasAnyFlags(UniformBufferBinding.GetBindingFlags(), UniformBufferBindingFlags))
895       Вызывает UniformBufferBinding->MarkResourceAsUsed()
897       Вызывает OutResourceParameters.Emplace(UniformBufferBinding->GetRHI(), GetParameterIndex(Parameter))
901   Перебор — for (const FShaderParameterBindings::FParameterStructReference& Parameter : Bindings.ParameterReferences)
903     Объявляет — const FUniformBufferBinding& UniformBufferBinding = Reader.Read<FUniformBufferBinding>(Parameter);
904     Если (EnumHasAnyFlags(UniformBufferBinding.GetBindingFlags(), UniformBufferBindingFlags))
906       Вызывает OutResourceParameters.Emplace(UniformBufferBinding.GetUniformBuffer(), GetParameterIndex(Parameter))
```

<a id="sym-1522500"></a>

## ExtractShaderParameterResources

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 912 · function

```
void ExtractShaderParameterResources(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParameterBindings & Bindings,TConstArrayView<uint8> ParametersData,EUniformBufferBindingFlags UniformBufferBindingFlags,const FResourceExclusionArrayView ResourceExclusions)
```

AST · строки 912–972

```
919 Объявляет — const FShaderParameterReader Reader(ParametersData);
921 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
922   Если (Bindings.BindlessResourceParameters.Num())
924     Перебор — for (const FShaderParameterBindings::FBindlessResourceParameter& Parameter : Bindings.BindlessResourceParameters)
926       Если (ResourceExclusions.Contains(Parameter.GlobalConstantOffset))
928         Переходит к следующей итерации — continue;
931       Объявляет — const FRHIShaderParameterResource ShaderParameterResource = ExtractShaderParameterResource(Reader, Parameter);
932       Вызывает BatchedParameters.AddBindlessParameter(ShaderParameterResource)
937 Объявляет — const int32 NumBindings = Bindings.ResourceParameters.Num() + Bindings.GraphUniformBuffers.Num() + Bindings.ParameterReferences.Num();
939 Если (NumBindings)
941   Перебор — for (const FShaderParameterBindings::FResourceParameter& Parameter : Bindings.ResourceParameters)
943     Если (ResourceExclusions.Contains(Parameter.BaseIndex))
945       Переходит к следующей итерации — continue;
948     Объявляет — const FRHIShaderParameterResource ShaderParameterResource = ExtractShaderParameterResource(Reader, Parameter);
949     Вызывает BatchedParameters.AddResourceParameter(ShaderParameterResource)
952   Перебор — for (const FShaderParameterBindings::FParameterStructReference& Parameter : Bindings.GraphUniformBuffers)
954     Объявляет — const FRDGUniformBufferBinding& UniformBufferBinding = Reader.Read<FRDGUniformBufferBinding>(Parameter);
955     Если (EnumHasAnyFlags(UniformBufferBinding.GetBindingFlags(), UniformBufferBindingFlags))
957       Вызывает UniformBufferBinding->MarkResourceAsUsed()
959       Вызывает BatchedParameters.AddResourceParameter(UniformBufferBinding->GetRHI(), GetParameterIndex(Parameter))
963   Перебор — for (const FShaderParameterBindings::FParameterStructReference& Parameter : Bindings.ParameterReferences)
965     Объявляет — const FUniformBufferBinding& UniformBufferBinding = Reader.Read<FUniformBufferBinding>(Parameter);
966     Если (EnumHasAnyFlags(UniformBufferBinding.GetBindingFlags(), UniformBufferBindingFlags))
968       Вызывает BatchedParameters.AddResourceParameter(UniformBufferBinding.GetUniformBuffer(), GetParameterIndex(Parameter))
```

<a id="sym-1522501"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 975 · function

```
void SetShaderParameters(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * InParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

AST · строки 975–990

```
982 Объявляет — TConstArrayView<uint8> FullParametersData((const uint8*)InParametersData, ParametersMetadata->GetSize());
984 Перебор — for (const FShaderParameterBindings::FParameter& Parameter : Bindings.Parameters)
986   Вызывает BatchedParameters.SetShaderParameter(Parameter.BufferIndex, Parameter.BaseIndex, Parameter.ByteSize, FullParametersData.GetData() + Parameter.ByteOffset)
989 Вызывает ExtractShaderParameterResources(BatchedParameters, Bindings, FullParametersData, EUniformBufferBindingFlags::Shader, ResourceExclusions)
```

<a id="sym-1522502"></a>

## SetShaderParametersInternal

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 994 · function

```
void SetShaderParametersInternal(TRHICmdList & RHICmdList,TShaderRHI * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * InParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

AST · строки 994–1008

```
1002 Вызывает checkf(Bindings.RootParameterBufferIndex == FShaderParameterBindings::kInvalidBufferIndex, TEXT("Can't use SetShaderParameters() for root parameter buffer index."))
1003 Вызывает checkf(!IsRayTracingShaderFrequency(ShaderRHI->GetFrequency()), TEXT("Can't use SetShaderParameters() with RHICmdList parameter for ray tracing shaders."))
1005 Объявляет — FRHIBatchedShaderParameters& ShaderParameters = RHICmdList.GetScratchShaderParameters();
1006 Вызывает SetShaderParameters(ShaderParameters, Bindings, ParametersMetadata, InParametersData, ResourceExclusions)
1007 Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, ShaderParameters)
```

<a id="sym-1522503"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 1010 · function

```
void SetShaderParameters(FRHIComputeCommandList & RHICmdList,FRHIComputeShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

Передаёт управление SetShaderParametersInternal с аргументами RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, ResourceExclusions. Сам вызов записан как отдельная инструкция.

AST · строки 1010–1019

```
1018 Вызывает SetShaderParametersInternal(RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, ResourceExclusions)
```

<a id="sym-1522504"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 1021 · function

```
void SetShaderParameters(FRHICommandList & RHICmdList,FRHIGraphicsShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

Передаёт управление SetShaderParametersInternal с аргументами RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, ResourceExclusions. Сам вызов записан как отдельная инструкция.

AST · строки 1021–1030

```
1029 Вызывает SetShaderParametersInternal(RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, ResourceExclusions)
```

<a id="sym-1522505"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 1032 · function

```
void SetShaderParameters(FRHICommandList & RHICmdList,FRHIComputeShader * ShaderRHI,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData,const FResourceExclusionArrayView ResourceExclusions)
```

Передаёт управление SetShaderParametersInternal с аргументами RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, ResourceExclusions. Сам вызов записан как отдельная инструкция.

AST · строки 1032–1041

```
1040 Вызывает SetShaderParametersInternal(RHICmdList, ShaderRHI, Bindings, ParametersMetadata, ParametersData, ResourceExclusions)
```

<a id="sym-1522506"></a>

## SetShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 1045 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SetShaderParameters(FRayTracingShaderBindingsWriter & RTBindingsWriter,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * ParametersData)
```

AST · строки 1045–1152

```
1051 Объявляет — const FShaderParameterReader Reader(ParametersData, ParametersMetadata->GetSize());
1053 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1054   Если (int32 NumBindings = Bindings.BindlessResourceParameters.Num())
1056     Перебор — for (const FShaderParameterBindings::FBindlessResourceParameter& Parameter : Bindings.BindlessResourceParameters)
1058       Объявляет — const FRHIShaderParameterResource ShaderParameterResource = ExtractShaderParameterResource(Reader, Parameter);
1059       Вызывает RTBindingsWriter.AddBindlessParameter(ShaderParameterResource)
1064 Перебор — for (const FShaderParameterBindings::FResourceParameter& Parameter : Bindings.ResourceParameters)
1066   Объявляет — const EUniformBufferBaseType BaseType = static_cast<EUniformBufferBaseType>(Parameter.BaseType);
1067   Выбор ветви — switch (BaseType)
1069     Ветка UBMT_TEXTURE
1071       Объявляет — FRHITexture* Texture = Reader.Read<FRHITexture*>(Parameter);
1072       Вызывает RTBindingsWriter.SetTexture(Parameter.BaseIndex, Texture)
1074       Выходит из ближайшего цикла или switch — break;
1075     Ветка UBMT_SRV
1077       Объявляет — FRHIShaderResourceView* ShaderResourceView = Reader.Read<FRHIShaderResourceView*>(Parameter);
1078       Вызывает RTBindingsWriter.SetSRV(Parameter.BaseIndex, ShaderResourceView)
1080       Выходит из ближайшего цикла или switch — break;
1081     Ветка UBMT_UAV
1083       Объявляет — FRHIUnorderedAccessView* UnorderedAccessView = Reader.Read<FRHIUnorderedAccessView*>(Parameter);
1084       Вызывает RTBindingsWriter.SetUAV(Parameter.BaseIndex, UnorderedAccessView)
1086       Выходит из ближайшего цикла или switch — break;
1087     Ветка UBMT_SAMPLER
1089       Объявляет — FRHISamplerState* SamplerState = Reader.Read<FRHISamplerState*>(Parameter);
1090       Вызывает RTBindingsWriter.SetSampler(Parameter.BaseIndex, SamplerState)
1092       Выходит из ближайшего цикла или switch — break;
1093     Ветка UBMT_RDG_TEXTURE
1095       Объявляет — FRDGTexture* RDGTexture = Reader.Read<FRDGTexture*>(Parameter);
1096       Вызывает checkSlow(RDGTexture)
1097       Вызывает RDGTexture->MarkResourceAsUsed()
1098       Вызывает RTBindingsWriter.SetTexture(Parameter.BaseIndex, RDGTexture->GetRHI())
1100       Выходит из ближайшего цикла или switch — break;
1101     Ветка UBMT_RDG_TEXTURE_SRV
1102     Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
1103     Ветка UBMT_RDG_BUFFER_SRV
1105       Объявляет — FRDGShaderResourceView* RDGShaderResourceView = Reader.Read<FRDGShaderResourceView*>(Parameter);
1106       Вызывает checkSlow(RDGShaderResourceView)
1107       Вызывает RDGShaderResourceView->MarkResourceAsUsed()
1108       Вызывает RTBindingsWriter.SetSRV(Parameter.BaseIndex, RDGShaderResourceView->GetRHI())
1110       Выходит из ближайшего цикла или switch — break;
1111     Ветка UBMT_RDG_TEXTURE_UAV
1112     Ветка UBMT_RDG_BUFFER_UAV
1114       Объявляет — FRDGUnorderedAccessView* RDGUnorderedAccessView = Reader.Read<FRDGUnorderedAccessView*>(Parameter);
1115       Вызывает checkSlow(RDGUnorderedAccessView)
1116       Вызывает RDGUnorderedAccessView->MarkResourceAsUsed()
1117       Вызывает RTBindingsWriter.SetUAV(Parameter.BaseIndex, RDGUnorderedAccessView->GetRHI())
1119       Выходит из ближайшего цикла или switch — break;
1120     Ветка default
1121       Вызывает checkf(false, TEXT("Unhandled resource type?"))
1122       Выходит из ближайшего цикла или switch — break;
1127 Перебор — for (const FShaderParameterBindings::FParameterStructReference& Parameter : Bindings.GraphUniformBuffers)
1129   Объявляет — const FRDGUniformBufferBinding& UniformBufferBinding = Reader.Read<FRDGUniformBufferBinding>(Parameter);
1131   Вызывает checkSlow(UniformBufferBinding)
1132   Вызывает UniformBufferBinding->MarkResourceAsUsed()
1133   Вызывает RTBindingsWriter.SetUniformBuffer(Parameter.BufferIndex, UniformBufferBinding->GetRHI())
1137 Перебор — for (const FShaderParameterBindings::FParameterStructReference& Parameter : Bindings.ParameterReferences)
1139   Объявляет — const FUniformBufferBinding& UniformBufferBinding = Reader.Read<FUniformBufferBinding>(Parameter);
1140   Вызывает RTBindingsWriter.SetUniformBuffer(Parameter.BufferIndex, UniformBufferBinding.GetUniformBuffer())
1144 Если (Bindings.RootParameterBufferIndex != FShaderParameterBindings::kInvalidBufferIndex)
1147   Объявляет — EUniformBufferValidation Validation = EUniformBufferValidation::None;
1149   Записывает в RTBindingsWriter.RootUniformBuffer значение RHICreateUniformBuffer(ParametersData, ParametersMetadata->GetLayoutPtr(), UniformBuffer_SingleDraw, Validation)
1150   Вызывает RTBindingsWriter.SetUniformBuffer(Bindings.RootParameterBufferIndex, RTBindingsWriter.RootUniformBuffer)
```

<a id="sym-1522507"></a>

## ConvertRayTracingShaderBindings

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 1155 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FRayTracingShaderBindings ConvertRayTracingShaderBindings(const FRHIBatchedShaderParameters & BatchedParameters)
```

AST · строки 1155–1202

```
1157 Объявляет — FRayTracingShaderBindings Result;
1160 Объявляет — TArrayView<FRHITexture*> Textures = Result.Textures;
1161 Объявляет — TArrayView<FRHIShaderResourceView*> SRVs = Result.SRVs;
1162 Объявляет — TArrayView<FRHIUniformBuffer*> UniformBuffers = Result.UniformBuffers;
1163 Объявляет — TArrayView<FRHISamplerState*> Samplers = Result.Samplers;
1164 Объявляет — TArrayView<FRHIUnorderedAccessView*> UAVs = Result.UAVs;
1166 Вызывает checkf(BatchedParameters.Parameters.IsEmpty(), TEXT("FRHIShaderParameter is not supported by FRayTracingShaderBindings"))
1168 Перебор — for (const FRHIShaderParameterResource& It : BatchedParameters.ResourceParameters)
1170   Операция — using EType = FRHIShaderParameterResource::EType;
1171   Выбор ветви — switch (It.Type)
1173     Ветка EType::Texture
1174       Записывает в Textures[It.Index] значение static_cast<FRHITexture*>(It.Resource)
1175       Выходит из ближайшего цикла или switch — break;
1176     Ветка EType::ResourceView
1177       Записывает в SRVs[It.Index] значение static_cast<FRHIShaderResourceView*>(It.Resource)
1178       Выходит из ближайшего цикла или switch — break;
1179     Ветка EType::UnorderedAccessView
1180       Записывает в UAVs[It.Index] значение static_cast<FRHIUnorderedAccessView*>(It.Resource)
1181       Выходит из ближайшего цикла или switch — break;
1182     Ветка EType::Sampler
1183       Записывает в Samplers[It.Index] значение static_cast<FRHISamplerState*>(It.Resource)
1184       Выходит из ближайшего цикла или switch — break;
1185     Ветка EType::UniformBuffer
1186       Записывает в UniformBuffers[It.Index] значение static_cast<FRHIUniformBuffer*>(It.Resource)
1187       Выходит из ближайшего цикла или switch — break;
1188     Ветка EType::ResourceCollection
1189       Вызывает checkNoEntry()
1190       Выходит из ближайшего цикла или switch — break;
1191     Ветка EType::DescriptorRange
1192       Вызывает checkNoEntry()
1193       Выходит из ближайшего цикла или switch — break;
1194     Ветка default
1195       Вызывает checkNoEntry()
1199 Записывает в Result.BindlessParameters значение BatchedParameters.BindlessParameters
1201 Возвращает Result
```

<a id="sym-1522508"></a>

## SetRayTracingShaderParameters

Source/Runtime/RenderCore/Private/ShaderParameterStruct.cpp, строка 1204 · function

```
void SetRayTracingShaderParameters(FRHIBatchedShaderParameters & BatchedParameters,const FShaderParameterBindings & Bindings,const FShaderParametersMetadata * ParametersMetadata,const void * InParametersData)
```

AST с фрагментами · строки 1204–1290

```
1210 Объявляет — TConstArrayView<uint8> FullParametersData((const uint8*)InParametersData, ParametersMetadata->GetSize());
1212 Ветка препроцессора — #if 0 // Loose parameter binding could be supported if the need arises, but we currently don't support it.
1214   Перебор — for (const FShaderParameterBindings::FParameter& Parameter : Bindings.Parameters)
1216     Вызывает BatchedParameters.SetShaderParameter(Parameter.BufferIndex, Parameter.BaseIndex, Parameter.ByteSize, FullParametersData.GetData() + Parameter.ByteOffset)
1219   Ветка препроцессора — #else
1221     Вызывает checkf(Bindings.Parameters.Num() == 0, TEXT("Ray tracing shader should use SHADER_USE_ROOT_PARAMETER_STRUCT() to passdown the cbuffer layout to the shader compiler."))
1225 Объявляет — const FResourceExclusionArrayView NoExclusions;
1226 Вызывает ExtractShaderParameterResources(BatchedParameters, Bindings, FullParametersData, EUniformBufferBindingFlags::StaticAndShader, NoExclusions)
1229 Если (Bindings.RootParameterBufferIndex != FShaderParameterBindings::kInvalidBufferIndex)
1232   Объявляет — EUniformBufferValidation Validation = EUniformBufferValidation::None;
1234   Объявляет — FUniformBufferRHIRef RootUniformBuffer = RHICreateUniformBuffer(InParametersData, ParametersMetadata->GetLayoutPtr(), UniformBuffer_SingleDraw, Validation);
1235   Вызывает BatchedParameters.AddResourceParameter(RootUniformBuffer, Bindings.RootParameterBufferIndex)
1238 Ветка препроцессора — #if DO_CHECK
1240   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Allow FRayTracingShaderBindingsWriter FRayTracingShaderBindingsWriter RTBindingsWriter;
1242   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SetShaderParameters(RTBindingsWriter, Bindings, ParametersMetadata, InParametersData);
1246   Объявляет — FRayTracingShaderBindings ConvertedBindings = ConvertRayTracingShaderBindings(BatchedParameters);
1249   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(ConvertedBindings.Textures); ++i)
1251     Вызывает check(RTBindingsWriter.Textures[i] == ConvertedBindings.Textures[i])
1254   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(ConvertedBindings.SRVs); ++i)
1256     Вызывает check(RTBindingsWriter.SRVs[i] == ConvertedBindings.SRVs[i])
1259   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(ConvertedBindings.UniformBuffers); ++i)
1261     Если (RTBindingsWriter.UniformBuffers[i])
1263       Вызывает check(ConvertedBindings.UniformBuffers[i])
1264       Вызывает check(RTBindingsWriter.UniformBuffers[i]->GetLayout() == ConvertedBindings.UniformBuffers[i]->GetLayout())
1266     Иначе
1268       Вызывает check(ConvertedBindings.UniformBuffers[i] == nullptr)
1272   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(ConvertedBindings.Samplers); ++i)
1274     Вызывает check(RTBindingsWriter.Samplers[i] == ConvertedBindings.Samplers[i])
1277   Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(ConvertedBindings.UAVs); ++i)
1279     Вызывает check(RTBindingsWriter.UAVs[i] == ConvertedBindings.UAVs[i])
1282   Вызывает check(RTBindingsWriter.BindlessParameters.Num() == ConvertedBindings.BindlessParameters.Num())
1283   Цикл — for (int32 i = 0; i < ConvertedBindings.BindlessParameters.Num(); ++i)
1285     Вызывает check(RTBindingsWriter.BindlessParameters[i] == ConvertedBindings.BindlessParameters[i])
```

<a id="sym-1522509"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 17 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderParameter)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1522510"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 18 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderResourceParameter)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1522511"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 19 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderUniformBufferParameter)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1522512"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 20 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FShaderUniformBufferMemberParameter)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1522513"></a>

## FailureToBindNonOptionalParameter

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 22 · function

```
void FailureToBindNonOptionalParameter(const TCHAR * ParameterType,const TCHAR * ParameterName)
```

AST · строки 22–37

```
24 Если (!UE_LOG_ACTIVE(LogShaders, Log))
26   Вызывает UE_LOGF(LogShaders, Fatal, "Failure to bind non-optional %ls %ls!  The parameter is either not present in the shader, or the shader compiler optimized it out.", ParameterType, ParameterName)
28 Иначе
30   Вызывает UE_LOGF(LogShaders, Log, "Failure to bind non-optional %ls %ls!  The parameter is either not present in the shader, or the shader compiler optimized it out.", ParameterType, ParameterName)
33   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *FText::Format( NSLOCTEXT("UnrealEd", "Error_FailedToBindShaderParameter", "Failure to bind non-optional shader parameter {0}! The parameter is either not present in the shader, or the shader compiler optimized it out. This will be an assert with LogShaders suppressed!"), FText::FromString(ParameterName)).ToString(), TEXT("Warning"))
```

<a id="sym-1522514"></a>

## FShaderParameter::Bind

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 39 · function

```
void FShaderParameter::Bind(const FShaderParameterMap & ParameterMap,const TCHAR * ParameterName,EShaderParameterFlags Flags)
```

AST · строки 39–45

```
41 Если (!ParameterMap.FindParameterAllocation(ParameterName,BufferIndex,BaseIndex,NumBytes) && Flags == SPF_Mandatory)
43   Вызывает FailureToBindNonOptionalParameter(TEXT("shader parameter"), ParameterName)
```

<a id="sym-1522515"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 47 · function

```
FArchive & operator <<(FArchive & Ar,FShaderParameter & P)
```

Границы Ctags · строки 47–51

```
49 Объявляет — uint16& PBufferIndex = P.BufferIndex;
50 Возвращает Ar << P.BaseIndex << P.NumBytes << PBufferIndex
```

<a id="sym-1522516"></a>

## FShaderResourceParameter::Bind

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 53 · function

```
void FShaderResourceParameter::Bind(const FShaderParameterMap & ParameterMap,const TCHAR * ParameterName,EShaderParameterFlags Flags)
```

AST · строки 53–65

```
55 Если (TOptional<FParameterAllocation> Allocation = ParameterMap.FindParameterAllocation(ParameterName))
57   Записывает в BaseIndex значение Allocation->BaseIndex
58   Записывает в NumResources значение Allocation->Size
59   Записывает в Type значение Allocation->Type
61 Иначе
61   Если (Flags == SPF_Mandatory)
63     Вызывает FailureToBindNonOptionalParameter(TEXT("shader resource parameter"), ParameterName)
```

<a id="sym-1522517"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 67 · function

```
FArchive & operator <<(FArchive & Ar,FShaderResourceParameter & P)
```

Границы Ctags · строки 67–70

```
69 Возвращает Ar << P.BaseIndex << P.NumResources
```

<a id="sym-1522518"></a>

## FShaderUniformBufferMemberParameter::Bind

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 72 · function

```
void FShaderUniformBufferMemberParameter::Bind(const FShaderParameterMap & ParameterMap,const TCHAR * ParameterName)
```

AST · строки 72–75

```
74 Записывает в bIsBound значение ParameterMap.ContainsParameterAllocation(ParameterName) ? 1 : 0
```

<a id="sym-1522519"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 77 · function

```
FArchive & operator <<(FArchive & Ar,FShaderUniformBufferMemberParameter & P)
```

Границы Ctags · строки 77–80

```
79 Возвращает Ar << P.bIsBound
```

<a id="sym-1522520"></a>

## FShaderUniformBufferParameter::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 83 · function

```
void FShaderUniformBufferParameter::ModifyCompilationEnvironment(const TCHAR * ParameterName,const FShaderParametersMetadata & Struct,EShaderPlatform Platform,FShaderCompilerEnvironment & OutEnvironment)
```

AST с фрагментами · строки 83–104

```
86 Объявляет — const FString IncludeName = FString::Printf(TEXT("/Engine/Generated/UniformBuffers/%s.ush"), ParameterName);
89 Если (FCString::Strcmp(ParameterName, Struct.GetShaderVariableName()) != 0)
91   Объявляет — const FString Declaration = UE::ShaderParameters::CreateUniformBufferShaderDeclaration(ParameterName, Struct, nullptr);
92   Вызывает OutEnvironment.IncludeVirtualPathToContentsMap.Add(IncludeName, Declaration)
94 Иначе
96   Вызывает OutEnvironment.IncludeVirtualPathToContentsMap.Add(IncludeName, Struct.GetUniformBufferDeclaration())
99 Объявляет — FString& GeneratedUniformBuffersInclude = OutEnvironment.IncludeVirtualPathToContentsMap.FindOrAdd("/Engine/Generated/GeneratedUniformBuffers.ush");
100 Объявляет — const FString Include = FString::Printf(TEXT("#include \"%s\"") HLSL_LINE_TERMINATOR, *IncludeName);
102 Вызывает GeneratedUniformBuffersInclude.Append(Include)
103 Вызывает Struct.AddResourceTableEntries(OutEnvironment.ResourceTableMap, OutEnvironment.UniformBufferMap)
```

<a id="sym-1522521"></a>

## FShaderUniformBufferParameter::Bind

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 107 · function

```
void FShaderUniformBufferParameter::Bind(const FShaderParameterMap & ParameterMap,const TCHAR * ParameterName,EShaderParameterFlags Flags)
```

AST · строки 107–126

```
109 Объявляет — uint16 UnusedBaseIndex = 0;
110 Объявляет — uint16 UnusedNumBytes = 0;
112 Если (TOptional<FParameterAllocation> Parameter = ParameterMap.FindParameterAllocation(ParameterName))
115   Записывает в BaseIndex значение Parameter->BufferIndex
116   Вызывает checkf(IsBound(), TEXT("UniformBuffer Parameter '%s' was not bound with a valid index. This can cause instability at runtime."), ParameterName)
118 Иначе
120   Записывает в BaseIndex значение 0xffff
121   Если (Flags == SPF_Mandatory)
123     Вызывает FailureToBindNonOptionalParameter(TEXT("shader resource parameter"), ParameterName)
```

<a id="sym-1522522"></a>

## GetShaderParameterTypeFromMemberResourceType

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 152 · function

```
EShaderParameterType GetShaderParameterTypeFromMemberResourceType(EUniformBufferBaseType InMemberType)
```

AST · строки 152–165

```
154 Если (InMemberType == UBMT_SAMPLER)
156   Возвращает EShaderParameterType::Sampler
159 Если (InMemberType == UBMT_UAV || InMemberType == UBMT_RDG_TEXTURE_UAV || InMemberType == UBMT_RDG_BUFFER_UAV)
161   Возвращает EShaderParameterType::UAV
164 Возвращает EShaderParameterType::SRV
```

<a id="sym-1522523"></a>

## GetShaderParameterTypeSuffix

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 167 · function

```
const TCHAR * GetShaderParameterTypeSuffix(EShaderParameterType ParameterType)
```

AST · строки 167–185

```
169 Если (ParameterType == EShaderParameterType::SRV)
171   Возвращает TEXT("SRV")
174 Если (ParameterType == EShaderParameterType::UAV)
176   Возвращает TEXT("UAV")
179 Если (ParameterType == EShaderParameterType::Sampler)
181   Возвращает TEXT("SAMPLER")
184 Возвращает TEXT("PARAMETER")
```

<a id="sym-1522524"></a>

## CanParameterTypeBeBindless

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 187 · function

```
bool CanParameterTypeBeBindless(EShaderParameterType ParameterType)
```

Результат определяет оператор != для левого операнда ParameterType и правого операнда EShaderParameterType::LooseData.

AST · строки 187–190

```
189 Возвращает ParameterType != EShaderParameterType::LooseData
```

<a id="sym-1522525"></a>

## GetBindlessPrefix

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 192 · function

```
const TCHAR * GetBindlessPrefix(EUniformBufferBaseType InBaseType)
```

AST · строки 192–205

```
194 Если (InBaseType == UBMT_SAMPLER)
196   Возвращает FShaderParameterParser::kBindlessSamplerPrefix
199 Если (InBaseType == UBMT_UAV || InBaseType == UBMT_RDG_TEXTURE_UAV || InBaseType == UBMT_RDG_BUFFER_UAV)
201   Возвращает FShaderParameterParser::kBindlessUAVPrefix
204 Возвращает FShaderParameterParser::kBindlessSRVPrefix
```

<a id="sym-1522526"></a>

## CreateHLSLUniformBufferStructMembersDeclaration

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 210 · function

```
void CreateHLSLUniformBufferStructMembersDeclaration(const FShaderParametersMetadata & UniformBufferStruct,const FString & UniformBufferName,const FString & StructPrefix,const FString & GlobalPrefix,uint32 StructOffset,FUniformBufferDecl & Decl,uint32 & HLSLBaseOffset)
```

AST · строки 210–447

```
219 Объявляет — const TArray<FShaderParametersMetadata::FMember>& StructMembers = UniformBufferStruct.GetMembers();
220 Объявляет — const bool bBindlessAccessible = EnumHasAnyFlags(UniformBufferStruct.GetUsageFlags(), FShaderParametersMetadata::EUsageFlags::BindlessAccessible);
222 Объявляет — auto GenerateGlobalMemberName = [&GlobalPrefix](FTempParameterStringBuilder& Builder, const FShaderParametersMetadata::FMember& Member) { if (!GlobalPrefix.IsEmpty()) { Builder << GlobalPrefix << TEXT("_"); } Builder << Member.GetName(); };
231 Объявляет — auto GenerateStructMemberName = [&StructPrefix](FStringBuilderBase& Builder, const FShaderParametersMetadata::FMember& Member) { if (!StructPrefix.IsEmpty()) { Builder << StructPrefix << TEXT("."); } Builder << Member.GetName(); };
240 Объявляет — auto AdjustConstantBufferPadding = [&HLSLBaseOffset, &Decl, StructOffset, &UniformBufferName](const FShaderParametersMetadata::FMember& Member, const TCHAR* PreviousBaseTypeName, uint32 HLSLMemberSize) { const uint32 AbsoluteMemberOffset = StructOffset + Member.GetOffset(); // If the HLSL offset doesn't match the C++ offset, generate padding to fix it. if (HLSLBaseOffset != AbsoluteMemberOffset) { check(HLSLBaseOffset < AbsoluteMemberOffset); while (HLSLBaseOffset < AbsoluteMemberOffset) { Decl.ConstantBufferMembers.Appendf(TEXT("\t%s() UB_CB_MEMBER_NAME(%s, Padding%u);\n"), PreviousBaseTypeName, *UniformBufferName, HLSLBaseOffset); HLSLBaseOffset += 4; }; check(HLSLBaseOffset == AbsoluteMemberOffset); } HLSLBaseOffset = AbsoluteMemberOffset + HLSLMemberSize; };
258 Объявляет — auto AddStructResource = [&Decl, bBindlessAccessible, &UniformBufferName, &GenerateStructMemberName, &GenerateGlobalMemberName](const FShaderParametersMetadata::FMember& Member, const TCHAR* ShaderType, FStringView GlobalName, EShaderParameterType ParameterType) { if (bBindlessAccessible) { // Converting UniformBuffer.Member into a function call without string reallocations: // The replacement code goes in *after* preprocessing, so we have to generate an actual function() call. At a minimum we have to cut 2 characters from "UniformBuffer.Member". // Removing the '.' gives us one character, the second one can be trimmed off of either the uniform buffer name or member name. We have to do this without causing collisions with other uniform buffers or members. // If we want to keep things readable and not cut off _# array expansions, we should cut off the last letter of the uniform buffer name. const FString TrimmedUBName(FStringView(UniformBufferName).LeftChop(1)); FTempParameterStringBuilder FullStructMemberName; GenerateStructMemberName(FullStructMemberName, Member); FTempParameterStringBuilder GlobalMemberName; GenerateGlobalMemberName(GlobalMemberName, Member); const TCHAR* LoadSuffix = GetShaderParameterTypeSuffix(ParameterType); // Global getter functions with the shortened name. Decl.BindlessResourceGetters.Appendf( TEXT("UB_RES_SAFE_TYPE(%s,%s) %s%s() { return UB_CBO_LOAD_%s(%s,%s,%s); }\n"), *UniformBufferName, *GlobalMemberName, *TrimmedUBName, *GlobalMemberName, LoadSuffix, *UniformBufferName, *UniformBufferName, *GlobalMemberName ); // "UniformBuffer.Member" -> "UniformBuffeMember()" Decl.BindlessRemappings.Appendf( TEXT("%s.%s = %s%s();\n"), *UniformBufferName, *FullStructMemberName, *TrimmedUBName, *GlobalMemberName ); } };
294 Объявляет — auto AddRemapping = [&](const FShaderParametersMetadata::FMember& Member, const FTempParameterStringBuilder& GlobalName, EShaderParameterType ParameterType) { const bool bResource = (ParameterType != EShaderParameterType::LooseData); // Members for the UniformBuffer { ... } code that is used to remap struct accesses to global resources // UB_CB_REMAP_PARAMETER(UniformBufferName, StructPrefix_Name, GlobalPrefix_Name) Decl.Remappings << (bResource ? TEXT("UB_CB_REMAP_RESOURCE(") : TEXT("UB_CB_REMAP_PARAMETER(")) << UniformBufferName << TEXT(","); GenerateStructMemberName(Decl.Remappings, Member); Decl.Remappings << TEXT(",") << GlobalName << TEXT(");\n"); };
307 Если (EnumHasAnyFlags(UniformBufferStruct.GetUsageFlags(), FShaderParametersMetadata::EUsageFlags::UniformView))
310   Вызывает check(StructMembers.Num() == 1)
311   Объявляет — const FShaderParametersMetadata::FMember& Member = StructMembers[0];
312   Вызывает check(Member.GetBaseType() == UBMT_SRV || Member.GetBaseType() == UBMT_RDG_BUFFER_SRV)
314   Объявляет — FTempParameterStringBuilder GlobalParameterName;
315   Вызывает GenerateGlobalMemberName(GlobalParameterName, Member)
317   Вызывает Decl.ConstantBufferMembers.Appendf(TEXT("UB_CB_UNIFORM_BLOCK(%s, %s);\n"), *UniformBufferName, *GlobalParameterName)
319   Вызывает AddRemapping(Member, GlobalParameterName, EShaderParameterType::LooseData)
321   Завершает вызов без значения
324 Объявляет — const TCHAR* PreviousBaseTypeName = TEXT("UB_FLOAT");
325 Цикл — for (int32 MemberIndex = 0; MemberIndex < StructMembers.Num(); ++MemberIndex)
327   Объявляет — const FShaderParametersMetadata::FMember& Member = StructMembers[MemberIndex];
329   Объявляет — TStringBuilder<8> ArrayDim;
330   Если (Member.GetNumElements() > 0)
332     Вызывает ArrayDim.Appendf(TEXT("[%u]"), Member.GetNumElements())
335   Если (Member.GetBaseType() == UBMT_NESTED_STRUCT)
337     Вызывает checkf(Member.GetNumElements() == 0, TEXT("SHADER_PARAMETER_STRUCT_ARRAY() is not supported in uniform buffer yet."))
339     Объявляет — FString NewStructPrefix = StructPrefix.IsEmpty() ? FString(Member.GetName()) : FString::Printf(TEXT("%s.%s"), *StructPrefix, Member.GetName());
340     Объявляет — FString NewGlobalPrefix = GlobalPrefix.IsEmpty() ? FString(Member.GetName()) : FString::Printf(TEXT("%s_%s"), *GlobalPrefix, Member.GetName());
342     Вызывает CreateHLSLUniformBufferStructMembersDeclaration(*Member.GetStructMetadata(), UniformBufferName, NewStructPrefix, NewGlobalPrefix, StructOffset + Member.GetOffset(), Decl, HLSLBaseOffset)
344   Иначе
344     Если (Member.GetBaseType() == UBMT_INCLUDED_STRUCT)
346       Вызывает CreateHLSLUniformBufferStructMembersDeclaration(*Member.GetStructMetadata(), UniformBufferName, StructPrefix, GlobalPrefix, StructOffset + Member.GetOffset(), Decl, HLSLBaseOffset)
348     Иначе
348       Если (IsShaderParameterTypeForUniformBufferLayout(Member.GetBaseType()))
351         Объявляет — constexpr uint32 HLSLMemberSize = 4;
353         Вызывает AdjustConstantBufferPadding(Member, PreviousBaseTypeName, HLSLMemberSize)
355         Записывает в PreviousBaseTypeName значение TEXT("UB_UINT")
358         Объявляет — const TCHAR* MemberPrefix = GetBindlessPrefix(Member.GetBaseType());
360         Объявляет — FTempParameterStringBuilder GlobalParameterName;
361         Вызывает GenerateGlobalMemberName(GlobalParameterName, Member)
363         Вызывает Decl.ConstantBufferMembers.Appendf(TEXT("\tUB_UINT() UB_CB_PREFIXED_MEMBER_NAME(%s, %s, %s);\n"), *UniformBufferName, MemberPrefix, *GlobalParameterName)
365       Иначе
368         Объявляет — const TCHAR* BaseTypeName = TEXT("");
369         Выбор ветви — switch (Member.GetBaseType())
371           Ветка UBMT_INT32
371             Записывает в BaseTypeName значение TEXT("UB_INT")
371             Выходит из ближайшего цикла или switch — break;
372           Ветка UBMT_UINT32
372             Записывает в BaseTypeName значение TEXT("UB_UINT")
372             Выходит из ближайшего цикла или switch — break;
373           Ветка UBMT_FLOAT32
374             Если (Member.GetPrecision() == EShaderPrecisionModifier::Float)
376               Записывает в BaseTypeName значение TEXT("UB_FLOAT")
378             Иначе
378               Если (Member.GetPrecision() == EShaderPrecisionModifier::Half)
380                 Записывает в BaseTypeName значение TEXT("UB_HALF_FLOAT")
382               Иначе
382                 Если (Member.GetPrecision() == EShaderPrecisionModifier::Fixed)
384                   Записывает в BaseTypeName значение TEXT("UB_FIXED_FLOAT")
386             Выходит из ближайшего цикла или switch — break;
387           Ветка default
387             Вызывает UE_LOGF(LogShaders, Fatal, "Unrecognized uniform buffer struct member base type.")
388         Операция — ;
391         Объявляет — TStringBuilder<16> TypeDim;
392         Объявляет — uint32 HLSLMemberSize = 4;
393         Если (Member.GetNumRows() > 1)
395           Вызывает TypeDim.Appendf(TEXT("%ux%u"), Member.GetNumRows(), Member.GetNumColumns())
398           Записывает в HLSLMemberSize значение (Member.GetNumRows() - 1) * 16 + Member.GetNumColumns() * 4
400         Иначе
400           Если (Member.GetNumColumns() > 1)
402             Вызывает TypeDim.Appendf(TEXT("%u"), Member.GetNumColumns())
403             Записывает в HLSLMemberSize значение Member.GetNumColumns() * 4
407         Если (Member.GetNumElements() > 0)
409           Записывает в HLSLMemberSize значение (Member.GetNumElements() - 1) * Align(HLSLMemberSize, 16) + HLSLMemberSize
412         Вызывает AdjustConstantBufferPadding(Member, PreviousBaseTypeName, HLSLMemberSize)
414         Записывает в PreviousBaseTypeName значение BaseTypeName
416         Объявляет — FTempParameterStringBuilder GlobalParameterName;
417         Вызывает GenerateGlobalMemberName(GlobalParameterName, Member)
419         Вызывает Decl.ConstantBufferMembers.Appendf(TEXT("\t%s(%s) UB_CB_MEMBER_NAME(%s, %s%s);\n"), BaseTypeName, *TypeDim, *UniformBufferName, *GlobalParameterName, *ArrayDim)
421         Вызывает AddRemapping(Member, GlobalParameterName, EShaderParameterType::LooseData)
425 Цикл — for (int32 MemberIndex = 0; MemberIndex < StructMembers.Num(); ++MemberIndex)
427   Объявляет — const FShaderParametersMetadata::FMember& Member = StructMembers[MemberIndex];
429   Если (IsShaderParameterTypeForUniformBufferLayout(Member.GetBaseType()))
432     Вызывает checkf(!IsRDGResourceAccessType(Member.GetBaseType()), TEXT("RDG access parameter types (e.g. RDG_TEXTURE_ACCESS) are not allowed in uniform buffers."))
434     Объявляет — FTempParameterStringBuilder GlobalParameterName;
435     Вызывает GenerateGlobalMemberName(GlobalParameterName, Member)
437     Объявляет — const EShaderParameterType ShaderParameterType = GetShaderParameterTypeFromMemberResourceType(Member.GetBaseType());
438     Объявляет — const TCHAR* MemberSuffix = GetShaderParameterTypeSuffix(ShaderParameterType);
440     Вызывает Decl.ResourceDecls.Appendf(TEXT("UB_RES_DECL_%s(%s, %s, %s);\n"), MemberSuffix, Member.GetShaderType(), *UniformBufferName, *GlobalParameterName)
441     Вызывает Decl.ResourceMembers.Appendf(TEXT("UB_RESOURCE_MEMBER_%s(%s, %s, %s);\n"), MemberSuffix, Member.GetShaderType(), *UniformBufferName, *GlobalParameterName)
443     Вызывает AddRemapping(Member, GlobalParameterName, ShaderParameterType)
444     Вызывает AddStructResource(Member, Member.GetShaderType(), GlobalParameterName, ShaderParameterType)
```

<a id="sym-1522527"></a>

## CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160102

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 223 · function

```
CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160102(FTempParameterStringBuilder& Builder, const FShaderParametersMetadata::FMember& Member)
```

Лямбда AST · строки 223–229

```
222 Захват лямбды — [&GlobalPrefix]
224 Если (!GlobalPrefix.IsEmpty())
226   Операция — Builder << GlobalPrefix << TEXT("_")
228 Операция — Builder << Member.GetName()
```

<a id="sym-1522528"></a>

## CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160202

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 232 · function

```
CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160202(FStringBuilderBase& Builder, const FShaderParametersMetadata::FMember& Member)
```

Лямбда AST · строки 232–238

```
231 Захват лямбды — [&StructPrefix]
233 Если (!StructPrefix.IsEmpty())
235   Операция — Builder << StructPrefix << TEXT(".")
237 Операция — Builder << Member.GetName()
```

<a id="sym-1522529"></a>

## CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160302

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 241 · function

```
CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160302(const FShaderParametersMetadata::FMember& Member, const TCHAR* PreviousBaseTypeName, uint32 HLSLMemberSize)
```

Лямбда AST · строки 241–256

```
240 Захват лямбды — [&HLSLBaseOffset, &Decl, StructOffset, &UniformBufferName]
242 Объявляет — const uint32 AbsoluteMemberOffset = StructOffset + Member.GetOffset();
245 Если (HLSLBaseOffset != AbsoluteMemberOffset)
247   Вызывает check(HLSLBaseOffset < AbsoluteMemberOffset)
248   Цикл с условием — while (HLSLBaseOffset < AbsoluteMemberOffset)
250     Вызывает Decl.ConstantBufferMembers.Appendf(TEXT("\t%s() UB_CB_MEMBER_NAME(%s, Padding%u);\n"), PreviousBaseTypeName, *UniformBufferName, HLSLBaseOffset)
251     Обновляет HLSLBaseOffset операцией += с 4
252   Операция — ;
253   Вызывает check(HLSLBaseOffset == AbsoluteMemberOffset)
255 Записывает в HLSLBaseOffset значение AbsoluteMemberOffset + HLSLMemberSize
```

<a id="sym-1522530"></a>

## CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160402

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 259 · function

```
CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160402(const FShaderParametersMetadata::FMember& Member, const TCHAR* ShaderType, FStringView GlobalName, EShaderParameterType ParameterType)
```

Лямбда AST · строки 259–292

```
258 Захват лямбды — [&Decl, bBindlessAccessible, &UniformBufferName, &GenerateStructMemberName, &GenerateGlobalMemberName]
260 Если (bBindlessAccessible)
267   Объявляет — const FString TrimmedUBName(FStringView(UniformBufferName).LeftChop(1));
269   Объявляет — FTempParameterStringBuilder FullStructMemberName;
270   Вызывает GenerateStructMemberName(FullStructMemberName, Member)
272   Объявляет — FTempParameterStringBuilder GlobalMemberName;
273   Вызывает GenerateGlobalMemberName(GlobalMemberName, Member)
275   Объявляет — const TCHAR* LoadSuffix = GetShaderParameterTypeSuffix(ParameterType);
278   Вызывает Decl.BindlessResourceGetters.Appendf( TEXT("UB_RES_SAFE_TYPE(%s,%s) %s%s() { return UB_CBO_LOAD_%s(%s,%s,%s); }\n"), *UniformBufferName, *GlobalMemberName, *TrimmedUBName, *GlobalMemberName, LoadSuffix, *UniformBufferName, *UniformBufferName, *GlobalMemberName )
286   Вызывает Decl.BindlessRemappings.Appendf( TEXT("%s.%s = %s%s();\n"), *UniformBufferName, *FullStructMemberName, *TrimmedUBName, *GlobalMemberName )
```

<a id="sym-1522531"></a>

## CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160502

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 295 · function

```
CreateHLSLUniformBufferStructMembersDeclaration::__anonff2ef1160502(const FShaderParametersMetadata::FMember& Member, const FTempParameterStringBuilder& GlobalName, EShaderParameterType ParameterType)
```

Лямбда AST · строки 295–305

```
294 Захват лямбды — [&]
296 Объявляет — const bool bResource = (ParameterType != EShaderParameterType::LooseData);
300 Операция — Decl.Remappings << (bResource ? TEXT("UB_CB_REMAP_RESOURCE(") : TEXT("UB_CB_REMAP_PARAMETER(")) << UniformBufferName << TEXT(",")
302 Вызывает GenerateStructMemberName(Decl.Remappings, Member)
304 Операция — Decl.Remappings << TEXT(",") << GlobalName << TEXT(");\n")
```

<a id="sym-1522532"></a>

## CreateHLSLUniformBufferDeclaration

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 450 · function

```
FString CreateHLSLUniformBufferDeclaration(const TCHAR * UniformBufferName,const FShaderParametersMetadata & UniformBufferStruct,const FRHIUniformBufferShaderBindingLayout * UniformBufferSBLayout)
```

AST с фрагментами · строки 450–561

```
453 Если (UniformBufferStruct.GetMembers().Num() > 0)
455   Объявляет — FUniformBufferDecl Decl;
456   Объявляет — uint32 HLSLBaseOffset = 0;
457   Вызывает CreateHLSLUniformBufferStructMembersDeclaration(UniformBufferStruct, UniformBufferName, TEXT(""), TEXT(""), 0, Decl, HLSLBaseOffset)
459   Объявляет — const bool bBindlessAccessible = EnumHasAnyFlags(UniformBufferStruct.GetUsageFlags(), FShaderParametersMetadata::EUsageFlags::BindlessAccessible);
460   Объявляет — const bool bUseRegister = (UniformBufferSBLayout && UniformBufferSBLayout->RegisterSpace > 0);
463   Объявляет — const FString StartEndSuffix = bUseRegister ? FString::Printf(TEXT("_REG(%s,%d,%d)"), UniformBufferName, UniformBufferSBLayout->CBVResourceIndex, UniformBufferSBLayout->RegisterSpace) : FString::Printf(TEXT("(%s)"), UniformBufferName);
467   Объявляет — TStringBuilder<0> Builder;
468   Вызывает Builder.Append(TEXT("#pragma once\n"))
471   Вызывает Builder.Append(Decl.ResourceDecls)
474   Вызывает Builder.Append(TEXT("#if MOBILE_MULTI_VIEW\n"))
475   Вызывает Builder.Append(TEXT("#define Texture2DMultiView Texture2DArray\n"))
476   Вызывает Builder.Append(TEXT("#else\n"))
477   Вызывает Builder.Append(TEXT("#define Texture2DMultiView Texture2D\n"))
478   Вызывает Builder.Append(TEXT("#endif\n"))
480   Если (bBindlessAccessible)
482     Вызывает Builder.Append(TEXT("#if !(UE_BINDLESS_ENABLED && SUPPORTS_BINDLESS_UNIFORM_BUFFER)\n"))
485   Вызывает Builder.Appendf( TEXT("UB_CB_DEFINITION_START%s\n") TEXT("%s") TEXT("UB_CB_DEFINITION_END(%s)\n") TEXT("UB_CB_FINALIZE%s\n"), *StartEndSuffix, *Decl.ConstantBufferMembers, UniformBufferName, *StartEndSuffix )
496   Вызывает Builder.Append(Decl.ResourceMembers)
497   Вызывает Builder.Appendf( TEXT("UniformBuffer %s\n") TEXT("{\n") TEXT("%s") TEXT("};\n"), UniformBufferName, *Decl.Remappings )
506   Если (bBindlessAccessible)
508     Вызывает Builder.Append(TEXT("#else\n"))
511     Объявляет — const FString CBOMembers = FString(*Decl.ConstantBufferMembers).Replace(TEXT("UB_CB_"), TEXT("UB_CBO_"), ESearchCase::CaseSensitive);
514     Вызывает Builder.Appendf(TEXT("#define UB_HAS_DECL_%s 1\n"), UniformBufferName)
516     Вызывает Builder.Appendf( TEXT("UB_CBO_DEFINITION_START(%s)\n") TEXT("%s") TEXT("UB_CBO_DEFINITION_END(%s)\n"), UniformBufferName, *CBOMembers, UniformBufferName )
525     Вызывает Builder.Appendf( TEXT("UB_BINDLESS_DECL(UB_CBO_TYPE(%s), %s);\n"), UniformBufferName, UniformBufferName )
531     Вызывает Builder.Appendf(TEXT("static UB_SAFE_TYPE(%s) %s;\n"), UniformBufferName, UniformBufferName )
535     Вызывает Builder.Append(Decl.BindlessResourceGetters)
537     Вызывает Builder.Appendf( TEXT("UniformBuffer %s\n") TEXT("{\n") TEXT("%s") TEXT("};\n"), UniformBufferName, *Decl.BindlessRemappings )
545     Вызывает Builder.Append(TEXT("#endif\n"))
548   Вызывает Builder.Append(TEXT("\n"))
550   Объявляет — FString Result(Builder);
552   Если (Decl.ResourceMembers.Len() == 0 && !bBindlessAccessible)
554     Возвращает Result.Replace(TEXT("UB_CB_"), TEXT("UB_CBO_"), ESearchCase::CaseSensitive)
557   Возвращает Result
560 Возвращает FString("\n")
```

<a id="sym-1522533"></a>

## UE::ShaderParameters::CreateUniformBufferShaderDeclaration

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 563 · function

```
FString UE::ShaderParameters::CreateUniformBufferShaderDeclaration(const TCHAR * UniformBufferName,const FShaderParametersMetadata & UniformBufferStruct,const FRHIUniformBufferShaderBindingLayout * UniformBufferSBLayout)
```

Возвращает результат CreateHLSLUniformBufferDeclaration с аргументами UniformBufferName, UniformBufferStruct, UniformBufferSBLayout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 563–566

```
565 Возвращает CreateHLSLUniformBufferDeclaration(UniformBufferName, UniformBufferStruct, UniformBufferSBLayout)
```

<a id="sym-1522534"></a>

## UE::ShaderParameters::AddUniformBufferIncludesToEnvironment

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 568 · function

```
void UE::ShaderParameters::AddUniformBufferIncludesToEnvironment(FShaderCompilerEnvironment & OutEnvironment,const TSet<const FShaderParametersMetadata * > & InUniformBuffers)
```

Границы Ctags · строки 568–617

```
570 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::ShaderParameters::AddUniformBufferIncludesToEnvironment)
572 Объявляет — FString UniformBufferIncludes;
574 Объявляет — auto AddUniformBufferData = [&OutEnvironment, &UniformBufferIncludes](const FShaderParametersMetadata* Metadata, FThreadSafeSharedAnsiStringPtr UniformBufferDeclaration) { FStringView UniformBufferNameView(Metadata->GetShaderVariableName()); uint32 UniformBufferNameHash = GetTypeHash(UniformBufferNameView); if (!OutEnvironment.UniformBufferMap.FindByHash(UniformBufferNameHash, UniformBufferNameView)) { check(UniformBufferDeclaration.Get() != NULL); check(!UniformBufferDeclaration.Get()->IsEmpty()); UniformBufferIncludes += Metadata->GetUniformBufferInclude(); OutEnvironment.IncludeVirtualPathToSharedContentsMap.AddByHash(Metadata->GetUniformBufferPathHash(), Metadata->GetUniformBufferPath(), UniformBufferDeclaration); Metadata->AddResourceTableEntries(OutEnvironment.ResourceTableMap, OutEnvironment.UniformBufferMap); } };
592 Если (OutEnvironment.ShaderBindingLayout)
594   Цикл — for (auto Iter = OutEnvironment.ShaderBindingLayout->GetUniformBufferDeclarations().CreateConstIterator(); Iter; ++Iter)
596     Объявляет — const FShaderParametersMetadata* UniformBufferStruct = FindUniformBufferStructByName(*Iter.Key());
597     Если (UniformBufferStruct)
599       Вызывает AddUniformBufferData(UniformBufferStruct, Iter.Value())
604 Перебор — for (const FShaderParametersMetadata* Metadata : InUniformBuffers)
606   Объявляет — FStringView UniformBufferNameView(Metadata->GetShaderVariableName());
607   Объявляет — uint32 UniformBufferNameHash = GetTypeHash(UniformBufferNameView);
608   Если (!OutEnvironment.UniformBufferMap.FindByHash(UniformBufferNameHash, UniformBufferNameView))
610     Объявляет — FThreadSafeSharedAnsiStringPtr UniformBufferDeclaration = Metadata->GetUniformBufferDeclarationAnsiPtr();
611     Вызывает AddUniformBufferData(Metadata, UniformBufferDeclaration)
615 Объявляет — FString& GeneratedUniformBuffersInclude = OutEnvironment.IncludeVirtualPathToContentsMap.FindOrAdd("/Engine/Generated/GeneratedUniformBuffers.ush");
616 Вызывает GeneratedUniformBuffersInclude.Append(UniformBufferIncludes)
```

<a id="sym-1522535"></a>

## UE::ShaderParameters::AddUniformBufferIncludesToEnvironment::__anonff2ef1160602

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 575 · function

```
UE::ShaderParameters::AddUniformBufferIncludesToEnvironment::__anonff2ef1160602(const FShaderParametersMetadata* Metadata, FThreadSafeSharedAnsiStringPtr UniformBufferDeclaration)
```

Лямбда AST · строки 575–589

```
574 Захват лямбды — [&OutEnvironment, &UniformBufferIncludes]
576 Объявляет — FStringView UniformBufferNameView(Metadata->GetShaderVariableName());
577 Объявляет — uint32 UniformBufferNameHash = GetTypeHash(UniformBufferNameView);
578 Если (!OutEnvironment.UniformBufferMap.FindByHash(UniformBufferNameHash, UniformBufferNameView))
580   Вызывает check(UniformBufferDeclaration.Get() != NULL)
581   Вызывает check(!UniformBufferDeclaration.Get()->IsEmpty())
583   Обновляет UniformBufferIncludes операцией += с Metadata->GetUniformBufferInclude()
585   Вызывает OutEnvironment.IncludeVirtualPathToSharedContentsMap.AddByHash(Metadata->GetUniformBufferPathHash(), Metadata->GetUniformBufferPath(), UniformBufferDeclaration)
587   Вызывает Metadata->AddResourceTableEntries(OutEnvironment.ResourceTableMap, OutEnvironment.UniformBufferMap)
```

<a id="sym-1522536"></a>

## FShaderType::AddUniformBufferIncludesToEnvironment

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 619 · function

```
void FShaderType::AddUniformBufferIncludesToEnvironment(FShaderCompilerEnvironment & OutEnvironment,EShaderPlatform Platform) const
```

AST · строки 619–624

```
621 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderType::AddReferencedUniformBufferIncludes)
623 Вызывает UE::ShaderParameters::AddUniformBufferIncludesToEnvironment(OutEnvironment, ReferencedUniformBuffers)
```

<a id="sym-1522537"></a>

## FShaderType::DumpDebugInfo

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 628 · function

```
void FShaderType::DumpDebugInfo()
```

AST · строки 628–663

```
630 Вызывает UE_LOGF(LogConsoleResponse, Display, "----------------------------- GLobalShader %ls", GetName())
631 Вызывает UE_LOGF(LogConsoleResponse, Display, "               :Target %ls", GetShaderFrequencyString(GetFrequency()))
632 Вызывает UE_LOGF(LogConsoleResponse, Display, "               :TotalPermutationCount %d", TotalPermutationCount)
633 Ветка препроцессора — #if WITH_EDITOR
634   Вызывает UE_LOGF(LogConsoleResponse, Display, "               :SourceHash %ls", *GetSourceHash(GMaxRHIShaderPlatform).ToString())
636 Выбор ветви — switch (ShaderTypeForDynamicCast)
638   Ветка EShaderTypeForDynamicCast::Global
639     Вызывает UE_LOGF(LogConsoleResponse, Display, "               :ShaderType Global")
640     Выходит из ближайшего цикла или switch — break;
641   Ветка EShaderTypeForDynamicCast::Material
642     Вызывает UE_LOGF(LogConsoleResponse, Display, "               :ShaderType Material")
643     Выходит из ближайшего цикла или switch — break;
644   Ветка EShaderTypeForDynamicCast::MeshMaterial
645     Вызывает UE_LOGF(LogConsoleResponse, Display, "               :ShaderType MeshMaterial")
646     Выходит из ближайшего цикла или switch — break;
647   Ветка EShaderTypeForDynamicCast::Niagara
648     Вызывает UE_LOGF(LogConsoleResponse, Display, "               :ShaderType Niagara")
649     Выходит из ближайшего цикла или switch — break;
652 Ветка препроцессора — #if 0
653   Вызывает UE_LOGF(LogConsoleResponse, Display, "  --- %d shaders", ShaderIdMap.Num())
654   Объявляет — int32 Index = 0;
655   Перебор — for (auto& KeyValue : ShaderIdMap)
657     Вызывает UE_LOGF(LogConsoleResponse, Display, "    --- shader %d", Index)
658     Объявляет — FShader* Shader = KeyValue.Value;
659     Вызывает Shader->DumpDebugInfo()
660     Операция — Index++
```

<a id="sym-1522538"></a>

## FShaderType::GetShaderStableKeyParts

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 666 · function

```
void FShaderType::GetShaderStableKeyParts(FStableShaderKeyAndValue & SaveKeyVal)
```

AST · строки 666–687

```
668 Объявляет — static FName NAME_Material("Material");
669 Объявляет — static FName NAME_MeshMaterial("MeshMaterial");
670 Объявляет — static FName NAME_Niagara("Niagara");
671 Выбор ветви — switch (ShaderTypeForDynamicCast)
673   Ветка EShaderTypeForDynamicCast::Global
674     Записывает в SaveKeyVal.ShaderClass значение NAME_Global
675     Выходит из ближайшего цикла или switch — break;
676   Ветка EShaderTypeForDynamicCast::Material
677     Записывает в SaveKeyVal.ShaderClass значение NAME_Material
678     Выходит из ближайшего цикла или switch — break;
679   Ветка EShaderTypeForDynamicCast::MeshMaterial
680     Записывает в SaveKeyVal.ShaderClass значение NAME_MeshMaterial
681     Выходит из ближайшего цикла или switch — break;
682   Ветка EShaderTypeForDynamicCast::Niagara
683     Записывает в SaveKeyVal.ShaderClass значение NAME_Niagara
684     Выходит из ближайшего цикла или switch — break;
686 Записывает в SaveKeyVal.ShaderType значение FName(GetName() ? GetName() : TEXT("null"))
```

<a id="sym-1522539"></a>

## FVertexFactoryType::AddUniformBufferIncludesToEnvironment

Source/Runtime/RenderCore/Private/ShaderParameters.cpp, строка 689 · function

```
void FVertexFactoryType::AddUniformBufferIncludesToEnvironment(FShaderCompilerEnvironment & OutEnvironment,EShaderPlatform Platform) const
```

Передаёт управление UE::ShaderParameters::AddUniformBufferIncludesToEnvironment с аргументами OutEnvironment, ReferencedUniformBuffers. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает UE::ShaderParameters::AddUniformBufferIncludesToEnvironment(OutEnvironment, ReferencedUniformBuffers)
```

<a id="sym-1522540"></a>

## GetShaderPipelineCacheSaveBoundPSOLog

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 202 · function

```
bool GetShaderPipelineCacheSaveBoundPSOLog()
```

AST · строки 202–212

```
204 Объявляет — static bool bOnce = false;
205 Объявляет — static bool bCmdLineForce = false;
206 Если (!bOnce)
208   Записывает в bOnce значение true
209   Записывает в bCmdLineForce значение FParse::Param(FCommandLine::Get(), TEXT("logpso"))
211 Возвращает GRHISupportsPipelineFileCache && (bCmdLineForce || CVarPSOFileCacheSaveBoundPSOLog.GetValueOnAnyThread() == 1)
```

<a id="sym-1522541"></a>

## GetPSOFileCacheSaveUserCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 214 · function

```
bool GetPSOFileCacheSaveUserCache()
```

AST · строки 214–218

```
216 Объявляет — static const auto CVarPSOFileCacheSaveUserCache = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ShaderPipelineCache.SaveUserCache"));
217 Возвращает GRHISupportsPipelineFileCache && (CVarPSOFileCacheSaveUserCache && CVarPSOFileCacheSaveUserCache->GetInt() > 0)
```

<a id="sym-1522542"></a>

## ConsoleCommandLoadPipelineFileCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 220 · function

```
void ConsoleCommandLoadPipelineFileCache()
```

AST · строки 220–224

```
222 Вызывает FShaderPipelineCache::CloseUserPipelineFileCache()
223 Вызывает FShaderPipelineCache::OpenUserPipelineFileCache(GMaxRHIShaderPlatform)
```

<a id="sym-1522543"></a>

## ConsoleCommandClosePipelineFileCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 226 · function

```
void ConsoleCommandClosePipelineFileCache()
```

Передаёт управление FShaderPipelineCache::CloseUserPipelineFileCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает FShaderPipelineCache::CloseUserPipelineFileCache()
```

<a id="sym-1522544"></a>

## ConsoleCommandSavePipelineFileCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 231 · function

```
void ConsoleCommandSavePipelineFileCache()
```

AST · строки 231–241

```
233 Если (GetShaderPipelineCacheSaveBoundPSOLog())
235   Вызывает FShaderPipelineCache::SavePipelineFileCache(FPipelineFileCacheManager::SaveMode::BoundPSOsOnly)
237 Если (GetPSOFileCacheSaveUserCache())
239   Вызывает FShaderPipelineCache::SavePipelineFileCache(FPipelineFileCacheManager::SaveMode::Incremental)
```

<a id="sym-1522545"></a>

## ConsoleCommandSwitchModePipelineCacheCmd

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 243 · function

```
void ConsoleCommandSwitchModePipelineCacheCmd(const TArray<FString> & Args)
```

AST · строки 243–268

```
245 Если (Args.Num() > 0)
247   Объявляет — FString Mode = Args[0];
248   Если (Mode == TEXT("Pause"))
250     Вызывает FShaderPipelineCache::PauseBatching()
252   Иначе
252     Если (Mode == TEXT("Background"))
254       Вызывает FShaderPipelineCache::SetBatchMode(FShaderPipelineCache::BatchMode::Background)
255       Вызывает FShaderPipelineCache::ResumeBatching()
257     Иначе
257       Если (Mode == TEXT("Fast"))
259         Вызывает FShaderPipelineCache::SetBatchMode(FShaderPipelineCache::BatchMode::Fast)
260         Вызывает FShaderPipelineCache::ResumeBatching()
262       Иначе
262         Если (Mode == TEXT("Precompile"))
264           Вызывает FShaderPipelineCache::SetBatchMode(FShaderPipelineCache::BatchMode::Precompile)
265           Вызывает FShaderPipelineCache::ResumeBatching()
```

<a id="sym-1522546"></a>

## UsePSOPrecachingThreadPool

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 319 · function

```
bool UsePSOPrecachingThreadPool()
```

AST · строки 319–322

```
321 Возвращает GShaderPipelineCacheUsePrecachingThreadPool && PipelineStateCache::IsPSOPrecachingEnabled()
```

<a id="sym-1522547"></a>

## FShaderPipelineCacheArchive::FShaderPipelineCacheArchive

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 330 · function

```
FShaderPipelineCacheArchive::FShaderPipelineCacheArchive()
```

AST · строки 330–332

```
331 Пустое тело функции.
```

<a id="sym-1522548"></a>

## FShaderPipelineCacheArchive::~FShaderPipelineCacheArchive

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 333 · function

```
FShaderPipelineCacheArchive::~FShaderPipelineCacheArchive()
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-1522549"></a>

## FShaderPipelineCacheArchive::AttachExternalReadDependency

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 337 · function

```
bool FShaderPipelineCacheArchive::AttachExternalReadDependency(FExternalReadCallback & ReadCallback)
```

AST · строки 337–341

```
339 Вызывает ExternalReadDependencies.Add(ReadCallback)
340 Возвращает true
```

<a id="sym-1522550"></a>

## FShaderPipelineCacheArchive::PollExternalReadDependencies

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 343 · function

```
bool FShaderPipelineCacheArchive::PollExternalReadDependencies()
```

AST · строки 343–359

```
345 Цикл — for (uint32 i = 0; i < (uint32)ExternalReadDependencies.Num(); )
347   Объявляет — FExternalReadCallback& ReadCallback = ExternalReadDependencies[i];
348   Объявляет — bool bFinished = ReadCallback(-1.0);
349   Если (bFinished)
351     Вызывает ExternalReadDependencies.RemoveAt(i)
353   Иначе
355     Операция — ++i
358 Возвращает (ExternalReadDependencies.Num() == 0)
```

<a id="sym-1522551"></a>

## FShaderPipelineCacheArchive::BlockingWaitComplete

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 361 · function

```
void FShaderPipelineCacheArchive::BlockingWaitComplete()
```

AST · строки 361–368

```
363 Цикл — for (uint32 i = 0; i < (uint32)ExternalReadDependencies.Num(); ++i)
365   Объявляет — FExternalReadCallback& ReadCallback = ExternalReadDependencies[i];
366   Вызывает ReadCallback(0.0)
```

<a id="sym-1522552"></a>

## UE::ShaderPipeline::ShouldLoadUserCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 383 · function

```
bool UE::ShaderPipeline::ShouldLoadUserCache()
```

AST · строки 383–386

```
385 Возвращает GetShaderPipelineCacheSaveBoundPSOLog() || GetPSOFileCacheSaveUserCache()
```

<a id="sym-1522553"></a>

## UE::ShaderPipeline::GetShaderPipelineBaseName

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 389 · function

```
FString UE::ShaderPipeline::GetShaderPipelineBaseName(bool bWantUserCacheName)
```

AST · строки 389–404

```
391 Объявляет — FString Name = FApp::GetProjectName();
393 Объявляет — const TCHAR* OverrideFilenameParam = bWantUserCacheName ? FShaderPipelineCacheConstants::UserCacheFileNameOverride : FShaderPipelineCacheConstants::CacheFileNameOverride;
394 Объявляет — FString OverrideName;
395 Если (GConfig && ( (GConfig->GetString(FShaderPipelineCacheConstants::SectionHeading, OverrideFilenameParam, OverrideName, *GGameUserSettingsIni) || GConfig->GetString(FShaderPipelineCacheConstants::SectionHeading, OverrideFilenameParam, OverrideName, *GGameIni)) && OverrideName.Len()) )
400   Записывает в Name значение OverrideName
403 Возвращает Name
```

<a id="sym-1522554"></a>

## UE::ShaderPipeline::CompileJob::PreloadShaders

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 422 · prototype

```
bool UE::ShaderPipeline::CompileJob::PreloadShaders(TSet<FShaderHash> & OutRequiredShaders,bool & bOutCompatible)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522598)

Комментарий исходника

```
Schedules preload for all the shaders in the PSO. No shaders are preloaded if one of them isn't in the library.
Multiple jobs can request to preload the same shaders and then release them independently.

@param OutRequiredShaders shader hashes of shaders that are actually required by this PSO
@param bOutCompatible if set to false, then this PSO type isn't supported (RTX as of now)
```

<a id="sym-1522555"></a>

## UE::ShaderPipeline::CompileJob::ReleasePreloadedShaders

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 428 · prototype

```
void UE::ShaderPipeline::CompileJob::ReleasePreloadedShaders()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522600)

Комментарий исходника

```
Releases preloaded entries for the shaders in the PSO. Symmetric to to PreloadShaders.
Multiple jobs can request to preload the same shaders and then release them independently.
```

<a id="sym-1522556"></a>

## FShaderPipelineCacheTask::FShaderPipelineCacheTask

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 441 · function

```
FShaderPipelineCacheTask::FShaderPipelineCacheTask(FShaderPipelineCache * InCache,bool bIsUserCacheIn,EShaderPlatform InShaderPlatform)
```

AST · строки 441–450

```
441 Инициализирует — : ShaderPlatform(InShaderPlatform), bIsUserCache(bIsUserCacheIn), Cache(InCache)
448 Записывает в bReady значение (!CVarPSOFileCacheGameFileMaskEnabled.GetValueOnAnyThread() || FPipelineFileCacheManager::IsGameUsageMaskSet()) || CVarPSOFileCachePreOptimizeEnabled.GetValueOnAnyThread()
```

<a id="sym-1522557"></a>

## FShaderPipelineCacheTask::Open

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 452 · prototype

```
bool FShaderPipelineCacheTask::Open(const FString & Key,const FString & Name,EShaderPlatform Platform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522558"></a>

## FShaderPipelineCacheTask::Close

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 454 · prototype

```
void FShaderPipelineCacheTask::Close()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522627)

<a id="sym-1522559"></a>

## FShaderPipelineCacheTask::Shutdown

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 455 · prototype

```
void FShaderPipelineCacheTask::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1522560"></a>

## FShaderPipelineCacheTask::BeginPrecompilingPipelineCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 457 · prototype

```
void FShaderPipelineCacheTask::BeginPrecompilingPipelineCache()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522625)

<a id="sym-1522561"></a>

## FShaderPipelineCacheTask::Precompile

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 459 · prototype

```
bool FShaderPipelineCacheTask::Precompile(FRHICommandListImmediate & RHICmdList,EShaderPlatform Platform,FPipelineCacheFileFormatPSO const & PSO)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522595)

<a id="sym-1522562"></a>

## FShaderPipelineCacheTask::PreparePipelineBatch

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 460 · prototype

```
void FShaderPipelineCacheTask::PreparePipelineBatch(TDoubleLinkedList<FPipelineCacheFileFormatPSORead * > & PipelineBatch)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522602)

<a id="sym-1522563"></a>

## FShaderPipelineCacheTask::ReadyForPrecompile

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 461 · prototype

```
bool FShaderPipelineCacheTask::ReadyForPrecompile()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522603)

<a id="sym-1522564"></a>

## FShaderPipelineCacheTask::PrecompilePipelineBatch

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 462 · prototype

```
void FShaderPipelineCacheTask::PrecompilePipelineBatch(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522604)

<a id="sym-1522565"></a>

## FShaderPipelineCacheTask::ReadyForNextBatch

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 463 · prototype

```
bool FShaderPipelineCacheTask::ReadyForNextBatch() const
```

[Разбор связанной реализации](symbols-1523.md#sym-1522605)

<a id="sym-1522566"></a>

## FShaderPipelineCacheTask::ReadyForAutoSave

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 464 · prototype

```
bool FShaderPipelineCacheTask::ReadyForAutoSave() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1522567"></a>

## FShaderPipelineCacheTask::PollShutdownItems

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 465 · prototype

```
void FShaderPipelineCacheTask::PollShutdownItems()
```

Реализация для этой записи пока не установлена.

<a id="sym-1522568"></a>

## FShaderPipelineCacheTask::Flush

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 466 · prototype

```
void FShaderPipelineCacheTask::Flush()
```

[Разбор связанной реализации](symbols-1523.md#sym-1522606)

<a id="sym-1522569"></a>

## FShaderPipelineCacheTask::Tick

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 467 · prototype

```
void FShaderPipelineCacheTask::Tick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522620)

<a id="sym-1522570"></a>

## FShaderPipelineCacheTask::OnShaderLibraryStateChanged

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 468 · prototype

```
bool FShaderPipelineCacheTask::OnShaderLibraryStateChanged(FShaderPipelineCache::ELibraryState State,EShaderPlatform Platform,FString const & Name,int32 ComponentID)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522628)

<a id="sym-1522571"></a>

## UE::ShaderPipeline::FShutdownContainer::Get

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 526 · function

```
TUniquePtr<class FShutdownContainer> & UE::ShaderPipeline::FShutdownContainer::Get()
```

Границы Ctags · строки 526–533

```
528 Если (!Instance.IsValid())
530   Записывает в Instance значение MakeUnique<FShutdownContainer>()
532 Возвращает Instance
```

<a id="sym-1522572"></a>

## UE::ShaderPipeline::FShutdownContainer::AbandonCompileJobs

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 535 · function

```
void UE::ShaderPipeline::FShutdownContainer::AbandonCompileJobs(TArray<UE::ShaderPipeline::CompileJob> && AbandonedCompileJobs)
```

AST · строки 535–539

```
537 Обновляет TotalRemainingTasks операцией += с AbandonedCompileJobs.Num()
538 Вызывает ShutdownReadCompileTasks.Append(MoveTemp(AbandonedCompileJobs))
```

<a id="sym-1522573"></a>

## UE::ShaderPipeline::FShutdownContainer::AbandonCompileJob

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 541 · function

```
void UE::ShaderPipeline::FShutdownContainer::AbandonCompileJob(UE::ShaderPipeline::CompileJob && AbandonedCompileJob)
```

AST · строки 541–545

```
543 Вызывает ShutdownReadCompileTasks.Emplace(AbandonedCompileJob)
544 Операция — TotalRemainingTasks++
```

<a id="sym-1522574"></a>

## UE::ShaderPipeline::FShutdownContainer::AbandonFetchTasks

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 547 · function

```
void UE::ShaderPipeline::FShutdownContainer::AbandonFetchTasks(TDoubleLinkedList<FPipelineCacheFileFormatPSORead * > && AbandonedFetchTasks)
```

AST · строки 547–559

```
550 Цикл — for (TDoubleLinkedList<FPipelineCacheFileFormatPSORead*>::TIterator It(AbandonedFetchTasks.GetHead()); It; ++It)
552   Объявляет — FPipelineCacheFileFormatPSORead* Entry = *It;
553   Вызывает check(Entry->ReadRequest.IsValid())
554   Вызывает Entry->ReadRequest->Cancel()
555   Вызывает ShutdownFetchTasks.AddTail(Entry)
556   Операция — TotalRemainingTasks++
```

<a id="sym-1522575"></a>

## UE::ShaderPipeline::FShutdownContainer::IsTickable

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 561 · function

```
bool UE::ShaderPipeline::FShutdownContainer::IsTickable() const
```

Результат определяет оператор > для левого операнда TotalRemainingTasks и правого операнда 0.

AST · строки 561–564

```
563 Возвращает TotalRemainingTasks > 0
```

<a id="sym-1522576"></a>

## UE::ShaderPipeline::FShutdownContainer::Tick

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 566 · function

```
void UE::ShaderPipeline::FShutdownContainer::Tick()
```

AST · строки 566–623

```
568 Объявляет — int64 RemovedTaskCount = 0;
570 Объявляет — const int64 InitialCompileTaskCount = ShutdownReadCompileTasks.Num();
571 Если (ShutdownReadCompileTasks.Num() > 0)
573   Цикл — for (uint32 i = 0; i < (uint32)ShutdownReadCompileTasks.Num(); )
575     Вызывает check(ShutdownReadCompileTasks[i].ReadRequests)
576     Если (ShutdownReadCompileTasks[i].ReadRequests->PollExternalReadDependencies())
578       Вызывает ShutdownReadCompileTasks[i].ReleasePreloadedShaders()
579       Операция — delete ShutdownReadCompileTasks[i].ReadRequests
580       Записывает в ShutdownReadCompileTasks[i].ReadRequests значение nullptr
582       Вызывает ShutdownReadCompileTasks.RemoveAtSwap(i, EAllowShrinking::No)
583       Операция — ++RemovedTaskCount
585     Иначе
587       Операция — ++i
591   Если (ShutdownReadCompileTasks.Num() == 0)
593     Вызывает ShutdownReadCompileTasks.Shrink()
597 Если (ShutdownFetchTasks.Num() > 0)
599   Объявляет — TDoubleLinkedList<FPipelineCacheFileFormatPSORead*>::TDoubleLinkedListNode* CurrentNode = ShutdownFetchTasks.GetHead();
600   Цикл с условием — while (CurrentNode)
602     Объявляет — FPipelineCacheFileFormatPSORead* PSORead = CurrentNode->GetValue();
603     Вызывает check(PSORead)
604     Объявляет — FShaderPipelineCacheArchive* Archive = (FShaderPipelineCacheArchive*)(PSORead->Ar);
605     Вызывает check(Archive)
607     Объявляет — TDoubleLinkedList<FPipelineCacheFileFormatPSORead*>::TDoubleLinkedListNode* PrevNode = CurrentNode;
608     Записывает в CurrentNode значение CurrentNode->GetNextNode()
610     Если (PSORead->bReadCompleted || Archive->PollExternalReadDependencies())
612       Операция — delete PSORead
613       Вызывает ShutdownFetchTasks.RemoveNode(PrevNode)
614       Операция — ++RemovedTaskCount
619 Если (RemovedTaskCount > 0)
621   Обновляет TotalRemainingTasks операцией -= с RemovedTaskCount
```

<a id="sym-1522577"></a>

## UE::ShaderPipeline::FShutdownContainer::ShutdownAndWait

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 625 · function

```
void UE::ShaderPipeline::FShutdownContainer::ShutdownAndWait()
```

AST · строки 625–650

```
627 Перебор — for (UE::ShaderPipeline::CompileJob& Entry : ShutdownReadCompileTasks)
629   Если (Entry.ReadRequests != nullptr)
631     Вызывает Entry.ReadRequests->BlockingWaitComplete()
632     Вызывает Entry.ReleasePreloadedShaders()
633     Операция — delete Entry.ReadRequests
634     Записывает в Entry.ReadRequests значение nullptr
637 Вызывает ShutdownReadCompileTasks.Empty()
639 Перебор — for (FPipelineCacheFileFormatPSORead* Entry : ShutdownFetchTasks)
641   Если (Entry->ReadRequest.IsValid())
643     Вызывает Entry->ReadRequest->WaitCompletion(0.f)
645   Операция — delete Entry
647 Вызывает ShutdownFetchTasks.Empty()
648 Записывает в TotalRemainingTasks значение 0
649 Записывает в Instance значение nullptr
```

<a id="sym-1522578"></a>

## PipelineStateCacheOnAppDeactivate

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 665 · function

```
void PipelineStateCacheOnAppDeactivate()
```

AST · строки 665–675

```
667 Если (GetShaderPipelineCacheSaveBoundPSOLog())
669   Вызывает FShaderPipelineCache::SavePipelineFileCache(FPipelineFileCacheManager::SaveMode::BoundPSOsOnly)
671 Если (GetPSOFileCacheSaveUserCache())
673   Вызывает FShaderPipelineCache::SavePipelineFileCache(FPipelineFileCacheManager::SaveMode::Incremental)
```

<a id="sym-1522579"></a>

## FShaderPipelineCache::GetGameVersionForPSOFileCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 677 · function

```
int32 FShaderPipelineCache::GetGameVersionForPSOFileCache()
```

AST · строки 677–698

```
679 Объявляет — int32 GameVersion = (int32)FEngineVersion::Current().GetChangelist();
680 Ветка препроцессора — #if WITH_EDITOR
683   Объявляет — FBuildVersion BuildVersion;
684   Если (FBuildVersion::TryRead(FBuildVersion::GetDefaultFileName(), BuildVersion))
690     Если (FEngineVersion::Current().GetChangelist() >= (uint32)BuildVersion.CompatibleChangelist)
692       Записывает в GameVersion значение BuildVersion.Changelist
696 Вызывает GConfig->GetInt(FShaderPipelineCacheConstants::SectionHeading, FShaderPipelineCacheConstants::GameVersionKey, GameVersion, *GGameIni)
697 Возвращает GameVersion
```

<a id="sym-1522580"></a>

## FShaderPipelineCache::SetGameUsageMaskWithComparison

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 700 · function

```
bool FShaderPipelineCache::SetGameUsageMaskWithComparison(uint64 InMask,FPSOMaskComparisonFn InComparisonFnPtr)
```

AST · строки 700–742

```
702 Объявляет — static bool bMaskChanged = false;
704 Если (ShaderPipelineCache != nullptr && CVarPSOFileCacheGameFileMaskEnabled.GetValueOnAnyThread())
706   Объявляет — FScopeLock Lock(&ShaderPipelineCache->Mutex);
708   Если (!ShaderPipelineCache->ShaderCacheTasks.IsEmpty())
710     Объявляет — uint64 OldMask = FPipelineFileCacheManager::SetGameUsageMaskWithComparison(InMask, InComparisonFnPtr);
711     Обновляет bMaskChanged операцией |= с OldMask != InMask
712     Если (bMaskChanged)
714       Объявляет — int PendingPSOCacheCount = ShaderPipelineCache->ApplyNewUsageMaskToAllTasks(InMask);
716       Записывает в bMaskChanged значение false
718       Вызывает UE_LOGF(LogRHI, Display, "New ShaderPipelineCacheTask GameUsageMask [%llu=>%llu], queued %d cache(s) for precompile.", OldMask, InMask, PendingPSOCacheCount)
720       Возвращает OldMask != InMask
722     Иначе
724       Вызывает UE_LOGF(LogRHI, Display, "ShaderPipelineCache::SetGameUsageMaskWithComparison failed to set a new mask because the game mask was not different")
727   Иначе
729     Объявляет — uint64 OldMask = FPipelineFileCacheManager::SetGameUsageMaskWithComparison(InMask, InComparisonFnPtr);
730     Обновляет bMaskChanged операцией |= с OldMask != InMask
732     Вызывает UE_LOGF(LogRHI, Display, "ShaderPipelineCache::SetGameUsageMaskWithComparison set a new mask but did not attempt to setup any tasks because there are no PSO caching tasks.")
733     Возвращает OldMask != InMask
736 Иначе
738   Вызывает UE_LOGF(LogRHI, Display, "ShaderPipelineCache::SetGameUsageMaskWithComparison failed to set a new mask because the cache was not open or game mask is not enabled")
741 Возвращает bMaskChanged
```

<a id="sym-1522581"></a>

## FShaderPipelineCache::ApplyNewUsageMaskToAllTasks

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 745 · function

```
int FShaderPipelineCache::ApplyNewUsageMaskToAllTasks(uint64 Mask)
```

AST · строки 745–764

```
748 Вызывает ShaderPipelineCache->ClearPendingPrecompileTaskQueue()
749 Объявляет — int PendingPSOCacheCount = 0;
750 Перебор — for (TPair < FString, TUniquePtr<class FShaderPipelineCacheTask>>& ShaderCacheTask : ShaderPipelineCache->ShaderCacheTasks)
752   Если (!ShaderCacheTask.Value->CompletedMasks.Contains(Mask))
757     Записывает в ShaderCacheTask.Value->bReady значение true
758     Вызывает ShaderPipelineCache->EnqueuePendingPrecompileTask(ShaderCacheTask.Key)
759     Операция — PendingPSOCacheCount++
763 Возвращает PendingPSOCacheCount
```

<a id="sym-1522582"></a>

## FShaderPipelineCache::Initialize

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 766 · function

```
void FShaderPipelineCache::Initialize(EShaderPlatform Platform)
```

AST · строки 766–775

```
768 Вызывает check(ShaderPipelineCache == nullptr)
770 Если (FShaderCodeLibrary::IsEnabled())
772   Вызывает FPipelineFileCacheManager::Initialize(GetGameVersionForPSOFileCache())
773   Записывает в ShaderPipelineCache значение new FShaderPipelineCache(Platform)
```

<a id="sym-1522583"></a>

## FShaderPipelineCache::Shutdown

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 777 · function

```
void FShaderPipelineCache::Shutdown(void)
```

AST · строки 777–784

```
779 Если (ShaderPipelineCache)
781   Операция — delete ShaderPipelineCache
782   Записывает в ShaderPipelineCache значение nullptr
```

<a id="sym-1522584"></a>

## FShaderPipelineCache::PauseBatching

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 786 · function

```
void FShaderPipelineCache::PauseBatching()
```

AST · строки 786–797

```
788 Если (ShaderPipelineCache)
790   Операция — ShaderPipelineCache->PausedCount++
791   Вызывает UE_LOGF(LogRHI, Display, "ShaderPipelineCache: Paused Batching. %d", ShaderPipelineCache->PausedCount)
792   Если (ShaderPipelineCache->PausedCount > 0)
794     Записывает в ShaderPipelineCache->bPaused значение true
```

<a id="sym-1522585"></a>

## FShaderPipelineCache::IsBatchingPaused

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 799 · function

```
bool FShaderPipelineCache::IsBatchingPaused()
```

AST · строки 799–806

```
801 Если (ShaderPipelineCache)
803   Возвращает ShaderPipelineCache->bPaused
805 Возвращает true
```

<a id="sym-1522586"></a>

## FShaderPipelineCache::SetBatchMode

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 808 · function

```
void FShaderPipelineCache::SetBatchMode(BatchMode Mode)
```

AST · строки 808–847

```
810 Если (ShaderPipelineCache)
812   Объявляет — uint32 PreviousBatchSize = ShaderPipelineCache->BatchSize;
813   Объявляет — float PreviousBatchTime = ShaderPipelineCache->BatchTime;
814   Если (UsePSOPrecachingThreadPool())
816     Записывает в BatchSize значение CVarPSOFileCachePSOPrecacheThreadPool.GetValueOnAnyThread()
817     Записывает в BatchTime значение CVarPSOFileCachePSOPrecacheThreadPoolBatchTime.GetValueOnAnyThread()
819   Иначе
821     Выбор ветви — switch (Mode)
823       Ветка BatchMode::Precompile
825         Записывает в ShaderPipelineCache->BatchSize значение CVarPSOFileCachePrecompileBatchSize.GetValueOnAnyThread()
826         Записывает в ShaderPipelineCache->BatchTime значение CVarPSOFileCachePrecompileBatchTime.GetValueOnAnyThread()
827         Выходит из ближайшего цикла или switch — break;
829       Ветка BatchMode::Fast
831         Записывает в ShaderPipelineCache->BatchSize значение CVarPSOFileCacheBatchSize.GetValueOnAnyThread()
832         Записывает в ShaderPipelineCache->BatchTime значение CVarPSOFileCacheBatchTime.GetValueOnAnyThread()
833         Выходит из ближайшего цикла или switch — break;
835       Ветка BatchMode::Background
836       Ветка default
838         Записывает в ShaderPipelineCache->BatchSize значение CVarPSOFileCacheBackgroundBatchSize.GetValueOnAnyThread()
839         Записывает в ShaderPipelineCache->BatchTime значение CVarPSOFileCacheBackgroundBatchTime.GetValueOnAnyThread()
840         Выходит из ближайшего цикла или switch — break;
844   Вызывает UE_CLOGF(PreviousBatchSize != ShaderPipelineCache->BatchSize || PreviousBatchTime != ShaderPipelineCache->BatchTime, LogRHI, Log, "ShaderPipelineCache: Batch mode changed (%d): Size: %d -> %d, Time: %f -> %f", (uint32)Mode, PreviousBatchSize, ShaderPipelineCache->BatchSize, PreviousBatchTime, ShaderPipelineCache->BatchTime)
```

<a id="sym-1522587"></a>

## FShaderPipelineCache::ResumeBatching

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 849 · function

```
void FShaderPipelineCache::ResumeBatching()
```

AST · строки 849–862

```
851 Если (ShaderPipelineCache)
853   Операция — ShaderPipelineCache->PausedCount--
854   Вызывает UE_LOGF(LogRHI, Display, "ShaderPipelineCache: Resumed Batching. %d", ShaderPipelineCache->PausedCount)
855   Если (ShaderPipelineCache->PausedCount <= 0)
857     Вызывает UE_LOGF(LogRHI, Display, "ShaderPipelineCache: Batching Resumed.")
858     Записывает в ShaderPipelineCache->PausedCount значение 0
859     Записывает в ShaderPipelineCache->bPaused значение false
```

<a id="sym-1522588"></a>

## FShaderPipelineCache::NumPrecompilesRemaining

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 864 · function

```
uint32 FShaderPipelineCache::NumPrecompilesRemaining()
```

AST · строки 864–890

```
866 Объявляет — uint32 NumRemaining = 0;
868 Если (ShaderPipelineCache)
870   Если (CVarPSOFileCacheMaxPrecompileTime.GetValueOnAnyThread() > 0.0 && FShaderPipelineCacheTask::TotalPrecompileTasks > 0)
872     Объявляет — float Mult = FShaderPipelineCacheTask::TotalPrecompileWallTime / CVarPSOFileCacheMaxPrecompileTime.GetValueOnAnyThread();
873     Записывает в NumRemaining значение uint32(FMath::Max(0.f, 1.f - Mult) * FShaderPipelineCacheTask::TotalPrecompileTasks)
875   Иначе
877     Объявляет — int64 NumActiveTasksRemaining = FMath::Max((int64_t)0, FShaderPipelineCacheTask::TotalActiveTasks.load());
878     Объявляет — int64 NumWaitingTasksRemaining = FMath::Max((int64_t)0, FShaderPipelineCacheTask::TotalWaitingTasks.load());
879     Записывает в NumRemaining значение (uint32)(NumActiveTasksRemaining + NumWaitingTasksRemaining)
884 Обновляет NumRemaining операцией += с PipelineStateCache::NumActivePrecacheRequests()
888 Объявляет — uint32 PendingCaches = IsPrecompiling() ? 1 : 0;
889 Возвращает FMath::Max(PendingCaches,NumRemaining)
```

<a id="sym-1522589"></a>

## FShaderPipelineCache::OpenPipelineFileCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 892 · function

```
bool FShaderPipelineCache::OpenPipelineFileCache(EShaderPlatform Platform)
```

AST · строки 892–912

```
894 Если (CVarPSOFileCacheOnlyOpenUserCache.GetValueOnAnyThread())
896   Вызывает UE_LOGF(LogRHI, Log, "Ignoring request to open static pipeline file cache because r.ShaderPipelineCache.OnlyOpenUserCache is set.")
897   Возвращает false
900 Объявляет — bool bFileOpen = false;
901 Если (ShaderPipelineCache)
903   Объявляет — FScopeLock Lock(&ShaderPipelineCache->Mutex);
905   Объявляет — FString CacheName = UE::ShaderPipeline::GetShaderPipelineBaseName(false);
907   Объявляет — const FString& Key = CacheName;
909   Записывает в bFileOpen значение ShaderPipelineCache->OpenPipelineFileCacheInternal(false, Key, CacheName, Platform)
911 Возвращает bFileOpen
```

<a id="sym-1522590"></a>

## FShaderPipelineCache::OpenUserPipelineFileCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 914 · function

```
bool FShaderPipelineCache::OpenUserPipelineFileCache(EShaderPlatform Platform)
```

AST · строки 914–929

```
916 Объявляет — bool bFileOpen = false;
917 Если (ShaderPipelineCache)
919   Объявляет — FScopeLock Lock(&ShaderPipelineCache->Mutex);
921   Объявляет — FString UserCacheName = UE::ShaderPipeline::GetShaderPipelineBaseName(true);
922   Записывает в UserCacheTaskKey значение UserCacheName + TEXT("_usr")
923   Если (UE::ShaderPipeline::ShouldLoadUserCache() && !ShaderPipelineCache->GetTask(UserCacheTaskKey))
925     Записывает в bFileOpen значение ShaderPipelineCache->OpenPipelineFileCacheInternal(true, UserCacheTaskKey, UserCacheName, Platform)
928 Возвращает bFileOpen
```

<a id="sym-1522591"></a>

## FShaderPipelineCache::OpenPipelineFileCacheInternal

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 931 · function

```
bool FShaderPipelineCache::OpenPipelineFileCacheInternal(bool bWantUserCache,const FString & PSOCacheKey,const FString & CacheName,EShaderPlatform Platform)
```

AST · строки 931–949

```
933 Если (!ShaderCacheTasks.Contains(PSOCacheKey))
935   Объявляет — TUniquePtr<FShaderPipelineCacheTask> NewPSOTask = MakeUnique<FShaderPipelineCacheTask>(this, bWantUserCache, Platform);
936   Объявляет — bool bOpened = NewPSOTask->Open(PSOCacheKey, CacheName, Platform);
937   Если (bOpened)
939     Объявляет — bool bReady = NewPSOTask->bReady;
940     Вызывает ShaderCacheTasks.FindOrAdd(PSOCacheKey, MoveTemp(NewPSOTask))
941     Если (bReady)
943       Вызывает EnqueuePendingPrecompileTask(PSOCacheKey)
946   Возвращает bOpened
948 Возвращает false
```

<a id="sym-1522592"></a>

## FShaderPipelineCache::SavePipelineFileCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 951 · function

```
bool FShaderPipelineCache::SavePipelineFileCache(FPipelineFileCacheManager::SaveMode Mode)
```

AST · строки 951–966

```
953 Если (ShaderPipelineCache)
955   Объявляет — FScopeLock Lock(&ShaderPipelineCache->Mutex);
957   Объявляет — bool bOK = FPipelineFileCacheManager::SavePipelineFileCache(Mode);
958   Вызывает UE_CLOGF(!bOK, LogRHI, Warning, "Failed to save shader pipeline cache for using save mode %d.", (uint32)Mode)
960   Записывает в ShaderPipelineCache->LastAutoSaveTime значение FPlatformTime::Seconds()
962   Возвращает bOK
965 Возвращает false
```

<a id="sym-1522593"></a>

## FShaderPipelineCache::CloseUserPipelineFileCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 968 · function

```
void FShaderPipelineCache::CloseUserPipelineFileCache()
```

AST · строки 968–995

```
970 Если (ShaderPipelineCache)
972   Объявляет — FScopeLock Lock(&ShaderPipelineCache->Mutex);
975   Если (GetShaderPipelineCacheSaveBoundPSOLog())
977     Вызывает SavePipelineFileCache(FPipelineFileCacheManager::SaveMode::BoundPSOsOnly)
980   Если (GetPSOFileCacheSaveUserCache())
982     Вызывает SavePipelineFileCache(FPipelineFileCacheManager::SaveMode::Incremental)
986   Если (FShaderPipelineCacheTask* Found = ShaderPipelineCache->GetTask(UserCacheTaskKey))
988     Вызывает Found->Close()
989     Вызывает ShaderPipelineCache->PendingPrecompilePSOCacheKeys.Remove(UserCacheTaskKey)
990     Вызывает ShaderPipelineCache->ShaderCacheTasks.Remove(UserCacheTaskKey)
993   Вызывает FPipelineFileCacheManager::CloseUserPipelineFileCache()
```

<a id="sym-1522594"></a>

## FShaderPipelineCache::ShaderLibraryStateChanged

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 998 · function

```
void FShaderPipelineCache::ShaderLibraryStateChanged(ELibraryState State,EShaderPlatform Platform,FString const & PSOCacheBaseName,int32 ComponentID)
```

AST · строки 998–1035

```
1000 Если (ShaderPipelineCache)
1002   Объявляет — const FString PSOCacheName = UE::ShaderLibrary::Private::GetShaderLibraryNameForChunk(PSOCacheBaseName, ComponentID);
1004   Объявляет — const FString& PSOCacheKey = PSOCacheName;
1006   Объявляет — FScopeLock Lock(&ShaderPipelineCache->Mutex);
1007   Если (!CVarPSOFileCacheOnlyOpenUserCache.GetValueOnAnyThread())
1009     Если (TUniquePtr<class FShaderPipelineCacheTask>* Found = ShaderPipelineCache->ShaderCacheTasks.Find(PSOCacheKey))
1011       Вызывает (*Found)->OnShaderLibraryStateChanged(State, Platform, PSOCacheName, ComponentID)
1013     Иначе
1015       Объявляет — bool bSuccess = ShaderPipelineCache->OpenPipelineFileCacheInternal(false, PSOCacheKey, PSOCacheName, Platform);
1017       Объявляет — const FString& PSOCacheBaseKey = PSOCacheBaseName;
1019       Если ( !bSuccess && !ShaderPipelineCache->ShaderCacheTasks.Contains(PSOCacheBaseKey))
1021         Вызывает ShaderPipelineCache->OpenPipelineFileCacheInternal(false, PSOCacheBaseKey, PSOCacheBaseName, Platform)
1025   Иначе
1029     Вызывает FPipelineFileCacheManager::SetNewPSOConsoleAndCSVLogging(false)
1033   Вызывает OpenUserPipelineFileCache(Platform)
```

<a id="sym-1522595"></a>

## FShaderPipelineCacheTask::Precompile

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1037 · function

```
bool FShaderPipelineCacheTask::Precompile(FRHICommandListImmediate & RHICmdList,EShaderPlatform Platform,FPipelineCacheFileFormatPSO const & PSO)
```

AST с фрагментами · строки 1037–1347

```
1039 Вызывает INC_DWORD_STAT(STAT_PreCompileShadersTotal)
1040 Вызывает INC_DWORD_STAT(STAT_PreCompileShadersNum)
1042 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
1044 Объявляет — bool bOk = false;
1046 Если (PSO.Verify())
1048   Объявляет — FString GlobalLibraryName(TEXT("Global"));
1050   Объявляет — auto IsGlobalShader = [GlobalLibraryName](bool bGlobalShader, const FShaderHash& Hash) { return bGlobalShader && FShaderCodeLibrary::ContainsShaderCode(Hash, GlobalLibraryName); };
1055   Объявляет — auto ShouldCompilePSO = [PSO](bool bGlobalShader) { // Check if we should skip compiling this PSO due to PSO precaching state if (GPSOPrecacheIncludeMode > 0) { bool bIsPrecached = PSO.PSOPrecacheResult == EPSOPrecacheResult::Complete; // Include all global shaders when mode > 1 if (GPSOPrecacheIncludeMode > 1) { if (bIsPrecached && !bGlobalShader) { return false; } } // Otherwise ignore all PSOs which are precached correctly else if (bIsPrecached) { return false; } } return true; };
1080   Если (FPipelineCacheFileFormatPSO::DescriptorType::Graphics == PSO.Type)
1082     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderPipelineCache::PrecompileGraphics)
1084     Объявляет — FGraphicsPipelineStateInitializer GraphicsInitializer;
1085     Объявляет — bool bOnlyGlobalShaders = true;
1088     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FShaderPipelineCache_PrepareInitializer)
1090     Если (PSO.GraphicsDesc.MeshShader != FShaderHash())
1093       Если (!GRHISupportsMeshShadersTier0)
1095         Возвращает false
1098       Объявляет — FMeshShaderRHIRef MeshShader = FShaderCodeLibrary::CreateMeshShader(Platform, PSO.GraphicsDesc.MeshShader);
1099       Вызывает GraphicsInitializer.BoundShaderState.SetMeshShader(MeshShader)
1101       Если (PSO.GraphicsDesc.AmplificationShader != FShaderHash())
1103         Объявляет — FAmplificationShaderRHIRef AmplificationShader = FShaderCodeLibrary::CreateAmplificationShader(Platform, PSO.GraphicsDesc.AmplificationShader);
1104         Вызывает GraphicsInitializer.BoundShaderState.SetAmplificationShader(AmplificationShader)
1105         Записывает в bOnlyGlobalShaders значение IsGlobalShader(bOnlyGlobalShaders, PSO.GraphicsDesc.AmplificationShader)
1108     Иначе
1110       Объявляет — FRHIVertexDeclaration* VertexDesc = PipelineStateCache::GetOrCreateVertexDeclaration(PSO.GraphicsDesc.VertexDescriptor);
1111       Записывает в GraphicsInitializer.BoundShaderState.VertexDeclarationRHI значение VertexDesc
1113       Объявляет — FVertexShaderRHIRef VertexShader;
1114       Если (PSO.GraphicsDesc.VertexShader != FShaderHash())
1116         Записывает в VertexShader значение FShaderCodeLibrary::CreateVertexShader(Platform, PSO.GraphicsDesc.VertexShader)
1117         Записывает в GraphicsInitializer.BoundShaderState.VertexShaderRHI значение VertexShader
1118         Записывает в bOnlyGlobalShaders значение IsGlobalShader(bOnlyGlobalShaders, PSO.GraphicsDesc.VertexShader)
1121       Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1122         Объявляет — FGeometryShaderRHIRef GeometryShader;
1123         Если (PSO.GraphicsDesc.GeometryShader != FShaderHash())
1125           Записывает в GeometryShader значение FShaderCodeLibrary::CreateGeometryShader(Platform, PSO.GraphicsDesc.GeometryShader)
1126           Вызывает GraphicsInitializer.BoundShaderState.SetGeometryShader(GeometryShader)
1127           Записывает в bOnlyGlobalShaders значение IsGlobalShader(bOnlyGlobalShaders, PSO.GraphicsDesc.GeometryShader)
1132     Объявляет — FPixelShaderRHIRef FragmentShader;
1133     Если (PSO.GraphicsDesc.FragmentShader != FShaderHash())
1135       Записывает в FragmentShader значение FShaderCodeLibrary::CreatePixelShader(Platform, PSO.GraphicsDesc.FragmentShader)
1136       Записывает в GraphicsInitializer.BoundShaderState.PixelShaderRHI значение FragmentShader
1137       Записывает в bOnlyGlobalShaders значение IsGlobalShader(bOnlyGlobalShaders, PSO.GraphicsDesc.FragmentShader)
1140     Объявляет — auto BlendState = FShaderPipelineCache::Get()->GetOrCreateBlendState(PSO.GraphicsDesc.BlendState);
1141     Записывает в GraphicsInitializer.BlendState значение BlendState
1143     Объявляет — auto RasterState = FShaderPipelineCache::Get()->GetOrCreateRasterizerState(PSO.GraphicsDesc.RasterizerState);
1144     Записывает в GraphicsInitializer.RasterizerState значение RasterState
1146     Объявляет — auto DepthState = FShaderPipelineCache::Get()->GetOrCreateDepthStencilState(PSO.GraphicsDesc.DepthStencilState);
1147     Записывает в GraphicsInitializer.DepthStencilState значение DepthState
1149     Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; ++i)
1151       Записывает в GraphicsInitializer.RenderTargetFormats[i] значение PSO.GraphicsDesc.RenderTargetFormats[i]
1152       Записывает в GraphicsInitializer.RenderTargetFlags[i] значение PSO.GraphicsDesc.RenderTargetFlags[i]
1155     Записывает в GraphicsInitializer.RenderTargetsEnabled значение PSO.GraphicsDesc.RenderTargetsActive
1156     Записывает в GraphicsInitializer.NumSamples значение PSO.GraphicsDesc.MSAASamples
1158     Записывает в GraphicsInitializer.SubpassHint значение (ESubpassHint)PSO.GraphicsDesc.SubpassHint
1159     Записывает в GraphicsInitializer.SubpassIndex значение PSO.GraphicsDesc.SubpassIndex
1161     Записывает в GraphicsInitializer.MultiViewCount значение PSO.GraphicsDesc.MultiViewCount
1162     Записывает в GraphicsInitializer.bHasFragmentDensityAttachment значение PSO.GraphicsDesc.bHasFragmentDensityAttachment
1164     Записывает в GraphicsInitializer.bAllowVariableRateShading значение PSO.GraphicsDesc.bAllowVariableRateShading
1165     Записывает в GraphicsInitializer.ShadingRate значение PSO.GraphicsDesc.ShadingRate
1167     Записывает в GraphicsInitializer.bDepthBounds значение PSO.GraphicsDesc.bDepthBounds
1169     Записывает в GraphicsInitializer.DepthStencilTargetFormat значение PSO.GraphicsDesc.DepthStencilFormat
1170     Записывает в GraphicsInitializer.DepthStencilTargetFlag значение PSO.GraphicsDesc.DepthStencilFlags
1171     Записывает в GraphicsInitializer.DepthTargetLoadAction значение PSO.GraphicsDesc.DepthLoad
1172     Записывает в GraphicsInitializer.StencilTargetLoadAction значение PSO.GraphicsDesc.StencilLoad
1173     Записывает в GraphicsInitializer.DepthTargetStoreAction значение PSO.GraphicsDesc.DepthStore
1174     Записывает в GraphicsInitializer.StencilTargetStoreAction значение PSO.GraphicsDesc.StencilStore
1176     Записывает в GraphicsInitializer.PrimitiveType значение PSO.GraphicsDesc.PrimitiveType
1180     Записывает в GraphicsInitializer.bFromPSOFileCache значение true
1181     Вызывает GraphicsInitializer.SetPSOPrecacheCompileType(FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType::NormalPri)
1183     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1185       Если (Cache && Cache->ShaderHashToStableKey.IsInitialized())
1187         Вызывает Cache->ShaderHashToStableKey.DumpPSOToLogIfConfigured(GraphicsInitializer)
1192     Если (ShouldCompilePSO(bOnlyGlobalShaders))
1198       Если (UsePSOPrecachingThreadPool())
1201         Записывает в GraphicsInitializer.bFromPSOFileCache значение false
1202         Записывает в GraphicsInitializer.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(GraphicsInitializer)
1204         Объявляет — static FString BundledGlobalGraphicsPSOCollectorName = TEXT("BundledGlobalGraphicsPSO");
1205         Объявляет — static FString BundledMeshPassGraphicsPSOCollectorName = TEXT("BundledMeshPassGraphicsPSO");
1208         Объявляет — FPSOPrecacheRequestParams PrecacheRequestParams;
1209         Записывает в PrecacheRequestParams.PrecachePriority значение bOnlyGlobalShaders ? EPSOPrecachePriority::High : EPSOPrecachePriority::Medium
1210         Записывает в PrecacheRequestParams.InMemoryMode значение bOnlyGlobalShaders ? EPSOPrecacheInMemoryMode::Cached : EPSOPrecacheInMemoryMode::Uncached
1211         Записывает в PrecacheRequestParams.CollectorName значение bOnlyGlobalShaders ? *BundledGlobalGraphicsPSOCollectorName : *BundledMeshPassGraphicsPSOCollectorName
1212         Вызывает PipelineStateCache::PrecacheGraphicsPipelineState(GraphicsInitializer, PrecacheRequestParams)
1214       Иначе
1216         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FShaderPipelineCache_SetGraphicsPipelineState)
1217         Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsInitializer, 0, EApplyRendertargetOption::DoNothing, false)
1220       Вызывает INC_DWORD_STAT(STAT_GraphicPSOsCompiled)
1222     Иначе
1224       Вызывает INC_DWORD_STAT(STAT_GraphicPSOsSkipped)
1227     Записывает в bOk значение true
1229   Иначе
1229     Если (FPipelineCacheFileFormatPSO::DescriptorType::Compute == PSO.Type)
1231       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderPipelineCache::PrecompileCompute)
1233       Если (LIKELY(!GShaderPipelineCacheDoNotPrecompileComputePSO))
1235         Объявляет — FComputeShaderRHIRef ComputeShaderRef = FShaderCodeLibrary::CreateComputeShader(Platform, PSO.ComputeDesc.ComputeShader);
1236         Если (ComputeShaderRef.IsValid() && !ComputeShaderRef->HasSpecializationConstants())
1238           Объявляет — bool bIsGlobalShader = IsGlobalShader(true, PSO.ComputeDesc.ComputeShader);
1240           Если (ShouldCompilePSO(bIsGlobalShader))
1242             Объявляет — FComputePipelineStateInitializer ComputeInitializer(ComputeShaderRef);
1243             Если (UsePSOPrecachingThreadPool())
1245               Объявляет — static FString BundledGlobalComputePSOCollectorName = TEXT("BundledGlobalComputePSO");
1246               Объявляет — static FString BundledMeshPassComputePSOCollectorName = TEXT("BundledMeshPassComputePSO");
1248               Объявляет — FPSOPrecacheRequestParams PrecacheRequestParams;
1249               Записывает в PrecacheRequestParams.PrecachePriority значение bIsGlobalShader ? EPSOPrecachePriority::High : EPSOPrecachePriority::Medium
1250               Записывает в PrecacheRequestParams.InMemoryMode значение bIsGlobalShader ? EPSOPrecacheInMemoryMode::Cached : EPSOPrecacheInMemoryMode::Uncached
1251               Записывает в PrecacheRequestParams.CollectorName значение bIsGlobalShader ? *BundledGlobalComputePSOCollectorName : *BundledMeshPassComputePSOCollectorName
1253               Вызывает PipelineStateCache::PrecacheComputePipelineState(ComputeInitializer, PrecacheRequestParams)
1254               Записывает в bOk значение true
1256             Иначе
1258               Записывает в ComputeInitializer.bFromPSOFileCache значение true
1260               Объявляет — FComputePipelineState* ComputeResult = PipelineStateCache::GetAndOrCreateComputePipelineState(RHICmdList, ComputeInitializer);
1261               Записывает в bOk значение ComputeResult != nullptr
1264             Вызывает INC_DWORD_STAT(STAT_ComputePSOsCompiled)
1266           Иначе
1268             Вызывает INC_DWORD_STAT(STAT_ComputePSOsSkipped)
1269             Записывает в bOk значение true
1273       Иначе
1275         Записывает в bOk значение true
1278     Иначе
1278       Если (FPipelineCacheFileFormatPSO::DescriptorType::RayTracing == PSO.Type)
1284         Если (!GShaderPipelineCacheDoNotPrecompileRayTracingPSO && IsRayTracingEnabled())
1286           Объявляет — FRayTracingShaderRHIRef RayTracingShader = FShaderCodeLibrary::CreateRayTracingShader(Platform, PSO.RayTracingDesc.ShaderHash, PSO.RayTracingDesc.Frequency);
1287           Если (RayTracingShader.IsValid())
1289             Объявляет — FRayTracingPipelineStateInitializer Initializer;
1290             Записывает в Initializer.bPartial значение true
1291             Записывает в Initializer.MaxPayloadSizeInBytes значение RayTracingShader->RayTracingPayloadSize
1292             Записывает в Initializer.ShaderBindingLayout значение PSO.RayTracingDesc.ShaderBindingLayout.GetNumUniformBufferEntries() > 0 ? &PSO.RayTracingDesc.ShaderBindingLayout : nullptr
1294             Объявляет — FRHIRayTracingShader* ShaderTable[] = { RayTracingShader.GetReference() };
1299             Выбор ветви — switch (PSO.RayTracingDesc.Frequency)
1301               Ветка SF_RayGen
1302                 Вызывает Initializer.SetRayGenShaderTable(ShaderTable)
1303                 Выходит из ближайшего цикла или switch — break;
1304               Ветка SF_RayMiss
1305                 Вызывает Initializer.SetMissShaderTable(ShaderTable)
1306                 Выходит из ближайшего цикла или switch — break;
1307               Ветка SF_RayHitGroup
1308                 Вызывает Initializer.SetHitGroupTable(ShaderTable)
1309                 Выходит из ближайшего цикла или switch — break;
1310               Ветка SF_RayCallable
1311                 Вызывает Initializer.SetCallableTable(ShaderTable)
1312                 Выходит из ближайшего цикла или switch — break;
1313               Ветка default
1314                 Вызывает checkNoEntry()
1317             Объявляет — FRayTracingPipelineState* RayTracingPipeline = PipelineStateCache::GetAndOrCreateRayTracingPipelineState(RHICmdList, Initializer);
1318             Записывает в bOk значение RayTracingPipeline != nullptr
1321         Иначе
1323           Записывает в bOk значение GShaderPipelineCacheDoNotPrecompileRayTracingPSO
1326       Иначе
1328         Вызывает check(false)
1331 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1332   Операция — else { UE_LOGF(LogRHI, Warning, "FShaderPipelineCache::Precompile() - PSO Verify failure - Did not attempt to precompile"); }
1341 Объявляет — uint64 TimeDelta = FPlatformTime::Cycles64() - StartTime;
1342 Операция — TotalCompleteTasks++
1343 Обновляет TotalPrecompileTime операцией += с TimeDelta
1346 Возвращает bOk
```

<a id="sym-1522596"></a>

## FShaderPipelineCacheTask::Precompile::__anonb413e56c0102

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1051 · function

```
FShaderPipelineCacheTask::Precompile::__anonb413e56c0102(bool bGlobalShader, const FShaderHash& Hash)
```

Лямбда AST · строки 1051–1053

```
1050 Захват лямбды — [GlobalLibraryName]
1052 Возвращает bGlobalShader && FShaderCodeLibrary::ContainsShaderCode(Hash, GlobalLibraryName)
```

<a id="sym-1522597"></a>

## FShaderPipelineCacheTask::Precompile::__anonb413e56c0202

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1056 · function

```
FShaderPipelineCacheTask::Precompile::__anonb413e56c0202(bool bGlobalShader)
```

Лямбда AST · строки 1056–1078

```
1055 Захват лямбды — [PSO]
1058 Если (GPSOPrecacheIncludeMode > 0)
1060   Объявляет — bool bIsPrecached = PSO.PSOPrecacheResult == EPSOPrecacheResult::Complete;
1063   Если (GPSOPrecacheIncludeMode > 1)
1065     Если (bIsPrecached && !bGlobalShader)
1067       Возвращает false
1071   Иначе
1071     Если (bIsPrecached)
1073       Возвращает false
1077 Возвращает true
```

<a id="sym-1522598"></a>

## UE::ShaderPipeline::CompileJob::PreloadShaders

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1349 · function

```
bool UE::ShaderPipeline::CompileJob::PreloadShaders(TSet<FShaderHash> & OutRequiredShaders,bool & bOutCompatible)
```

Границы Ctags · строки 1349–1469

```
1351 Объявляет — static FShaderHash EmptyHash;
1352 Объявляет — bool bOK = true;
1353 Объявляет — TArray<FShaderHash> ShadersToUnpreloadInCaseOfFailure;
1355 Объявляет — auto PreloadShader = [&bOK, &ShadersToUnpreloadInCaseOfFailure](const FShaderHash& ShaderHash, FShaderPipelineCacheArchive* ReadReqs) { if (bOK && ShaderHash != EmptyHash) { bOK &= FShaderCodeLibrary::PreloadShader(ShaderHash, ReadReqs); if (bOK) { ShadersToUnpreloadInCaseOfFailure.Add(ShaderHash); } UE_CLOGF(!bOK, LogRHI, Verbose, "Failed to read shader: %ls", *(ShaderHash.ToString())); } };
1368 Если (PSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::Graphics)
1371   Если (PSO.GraphicsDesc.MeshShader != EmptyHash)
1373     Вызывает OutRequiredShaders.Add(PSO.GraphicsDesc.MeshShader)
1374     Обновляет bOK операцией &= с FShaderCodeLibrary::ContainsShaderCode(PSO.GraphicsDesc.MeshShader)
1375     Вызывает UE_CLOGF(!bOK, LogRHI, Verbose, "Failed to find MeshShader shader: %ls", *(PSO.GraphicsDesc.MeshShader.ToString()))
1377     Если (PSO.GraphicsDesc.AmplificationShader != EmptyHash)
1379       Вызывает OutRequiredShaders.Add(PSO.GraphicsDesc.AmplificationShader)
1380       Обновляет bOK операцией &= с FShaderCodeLibrary::ContainsShaderCode(PSO.GraphicsDesc.AmplificationShader)
1381       Вызывает UE_CLOGF(!bOK, LogRHI, Verbose, "Failed to find AmplificationShader shader: %ls", *(PSO.GraphicsDesc.AmplificationShader.ToString()))
1384   Иначе
1384     Если (PSO.GraphicsDesc.VertexShader != EmptyHash)
1386       Вызывает OutRequiredShaders.Add(PSO.GraphicsDesc.VertexShader)
1387       Обновляет bOK операцией &= с FShaderCodeLibrary::ContainsShaderCode(PSO.GraphicsDesc.VertexShader)
1388       Вызывает UE_CLOGF(!bOK, LogRHI, Verbose, "Failed to find VertexShader shader: %ls", *(PSO.GraphicsDesc.VertexShader.ToString()))
1390       Если (PSO.GraphicsDesc.GeometryShader != EmptyHash)
1392         Вызывает OutRequiredShaders.Add(PSO.GraphicsDesc.GeometryShader)
1393         Обновляет bOK операцией &= с FShaderCodeLibrary::ContainsShaderCode(PSO.GraphicsDesc.GeometryShader)
1394         Вызывает UE_CLOGF(!bOK, LogRHI, Verbose, "Failed to find GeometryShader shader: %ls", *(PSO.GraphicsDesc.GeometryShader.ToString()))
1397     Иначе
1401       Вызывает UE_LOGF(LogRHI, Error, "PSO Entry has no vertex shader!")
1402       Записывает в bOK значение false
1405   Если (PSO.GraphicsDesc.FragmentShader != EmptyHash)
1407     Вызывает OutRequiredShaders.Add(PSO.GraphicsDesc.FragmentShader)
1408     Обновляет bOK операцией &= с FShaderCodeLibrary::ContainsShaderCode(PSO.GraphicsDesc.FragmentShader)
1409     Вызывает UE_CLOGF(!bOK, LogRHI, Verbose, "Failed to find FragmentShader shader: %ls", *(PSO.GraphicsDesc.FragmentShader.ToString()))
1413   Вызывает PreloadShader(PSO.GraphicsDesc.VertexShader, ReadRequests)
1414   Вызывает PreloadShader(PSO.GraphicsDesc.MeshShader, ReadRequests)
1415   Вызывает PreloadShader(PSO.GraphicsDesc.AmplificationShader, ReadRequests)
1416   Вызывает PreloadShader(PSO.GraphicsDesc.FragmentShader, ReadRequests)
1417   Вызывает PreloadShader(PSO.GraphicsDesc.GeometryShader, ReadRequests)
1419 Иначе
1419   Если (PSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::Compute)
1421     Если (PSO.ComputeDesc.ComputeShader != EmptyHash)
1423       Вызывает OutRequiredShaders.Add(PSO.ComputeDesc.ComputeShader)
1424       Вызывает PreloadShader(PSO.ComputeDesc.ComputeShader, ReadRequests)
1426     Иначе
1428       Записывает в bOK значение false
1429       Вызывает UE_LOGF(LogRHI, Error, "Invalid PSO entry in pipeline cache!")
1432   Иначе
1432     Если (PSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::RayTracing)
1434       Если (IsRayTracingEnabled())
1436         Если (PSO.RayTracingDesc.ShaderHash != EmptyHash)
1438           Вызывает OutRequiredShaders.Add(PSO.RayTracingDesc.ShaderHash)
1439           Вызывает PreloadShader(PSO.RayTracingDesc.ShaderHash, ReadRequests)
1441         Иначе
1443           Записывает в bOK значение false
1444           Вызывает UE_LOGF(LogRHI, Error, "Invalid PSO entry in pipeline cache!")
1447       Иначе
1449         Записывает в bOutCompatible значение false
1452     Иначе
1454       Записывает в bOK значение false
1455       Вызывает UE_LOGF(LogRHI, Error, "Invalid PSO entry in pipeline cache!")
1458 Если (!bOK)
1460   Перебор — for (const FShaderHash& PreloadedShader : ShadersToUnpreloadInCaseOfFailure)
1462     Вызывает FShaderCodeLibrary::ReleasePreloadedShader(PreloadedShader)
1464   Вызывает ShadersToUnpreloadInCaseOfFailure.Empty()
1467 Записывает в bShadersPreloaded значение bOK
1468 Возвращает bShadersPreloaded
```

<a id="sym-1522599"></a>

## UE::ShaderPipeline::CompileJob::PreloadShaders::__anonb413e56c0302

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1356 · function

```
UE::ShaderPipeline::CompileJob::PreloadShaders::__anonb413e56c0302(const FShaderHash& ShaderHash, FShaderPipelineCacheArchive* ReadReqs)
```

Лямбда AST · строки 1356–1366

```
1355 Захват лямбды — [&bOK, &ShadersToUnpreloadInCaseOfFailure]
1357 Если (bOK && ShaderHash != EmptyHash)
1359   Обновляет bOK операцией &= с FShaderCodeLibrary::PreloadShader(ShaderHash, ReadReqs)
1360   Если (bOK)
1362     Вызывает ShadersToUnpreloadInCaseOfFailure.Add(ShaderHash)
1364   Вызывает UE_CLOGF(!bOK, LogRHI, Verbose, "Failed to read shader: %ls", *(ShaderHash.ToString()))
```

<a id="sym-1522600"></a>

## UE::ShaderPipeline::CompileJob::ReleasePreloadedShaders

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1471 · function

```
void UE::ShaderPipeline::CompileJob::ReleasePreloadedShaders()
```

Границы Ctags · строки 1471–1507

```
1473 Если (bShadersPreloaded)
1475   Объявляет — static FShaderHash EmptyHash;
1477   Объявляет — auto ReleasePreloadedShader = [](const FShaderHash& ShaderHash) { if (ShaderHash != EmptyHash) { FShaderCodeLibrary::ReleasePreloadedShader(ShaderHash); } };
1485   Если (PSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::Graphics)
1487     Вызывает ReleasePreloadedShader(PSO.GraphicsDesc.VertexShader)
1488     Вызывает ReleasePreloadedShader(PSO.GraphicsDesc.MeshShader)
1489     Вызывает ReleasePreloadedShader(PSO.GraphicsDesc.AmplificationShader)
1490     Вызывает ReleasePreloadedShader(PSO.GraphicsDesc.FragmentShader)
1491     Вызывает ReleasePreloadedShader(PSO.GraphicsDesc.GeometryShader)
1493   Иначе
1493     Если (PSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::Compute)
1495       Вызывает ReleasePreloadedShader(PSO.ComputeDesc.ComputeShader)
1497     Иначе
1497       Если (PSO.Type == FPipelineCacheFileFormatPSO::DescriptorType::RayTracing)
1499         Если (IsRayTracingEnabled())
1501           Вызывает ReleasePreloadedShader(PSO.RayTracingDesc.ShaderHash)
1505   Записывает в bShadersPreloaded значение true
```

<a id="sym-1522601"></a>

## UE::ShaderPipeline::CompileJob::ReleasePreloadedShaders::__anonb413e56c0402

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1478 · function

```
UE::ShaderPipeline::CompileJob::ReleasePreloadedShaders::__anonb413e56c0402(const FShaderHash& ShaderHash)
```

Лямбда AST · строки 1478–1483

```
1477 Захват лямбды — []
1479 Если (ShaderHash != EmptyHash)
1481   Вызывает FShaderCodeLibrary::ReleasePreloadedShader(ShaderHash)
```

<a id="sym-1522602"></a>

## FShaderPipelineCacheTask::PreparePipelineBatch

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1509 · function

```
void FShaderPipelineCacheTask::PreparePipelineBatch(TDoubleLinkedList<FPipelineCacheFileFormatPSORead * > & PipelineBatch)
```

AST · строки 1509–1590

```
1511 Объявляет — TDoubleLinkedList<FPipelineCacheFileFormatPSORead*>::TDoubleLinkedListNode* CurrentNode = PipelineBatch.GetHead();
1512 Цикл с условием — while(CurrentNode)
1514   Объявляет — FPipelineCacheFileFormatPSORead* PSORead = CurrentNode->GetValue();
1515   Вызывает check(PSORead)
1516   Объявляет — FShaderPipelineCacheArchive* Archive = (FShaderPipelineCacheArchive*)(PSORead->Ar);
1517   Вызывает check(Archive)
1519   Объявляет — bool bRemoveEntry = false;
1521   Если (PSORead->bValid && (PSORead->bReadCompleted || Archive->PollExternalReadDependencies()))
1524     Вызывает check(PSORead->bReadCompleted)
1526     Объявляет — FPipelineCacheFileFormatPSO PSO;
1528     Объявляет — FMemoryReader Ar(PSORead->Data);
1529     Вызывает Ar.SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
1530     Операция — Ar << PSO
1533     Объявляет — bool bOK = true;
1534     Объявляет — bool bCompatible = true;
1537     Объявляет — TSet<FShaderHash> RequiredShaders;
1539     Объявляет — UE::ShaderPipeline::CompileJob AsyncJob;
1540     Записывает в AsyncJob.PSO значение PSO
1541     Записывает в AsyncJob.ReadRequests значение new FShaderPipelineCacheArchive
1543     Записывает в bOK значение AsyncJob.PreloadShaders(RequiredShaders, bCompatible)
1547     Если (bOK && bCompatible)
1549       Вызывает ReadTasks.Add(AsyncJob)
1551     Иначе
1553       Если (RequiredShaders.Num())
1557         Объявляет — FPipelineCachePSOHeader Hdr;
1558         Записывает в Hdr.Hash значение PSORead->Hash
1559         Записывает в Hdr.Shaders значение RequiredShaders
1560         Вызывает OrderedCompileTasks.Add(Hdr)
1562       Иначе
1562         Если (bCompatible)
1564           Вызывает UE_LOGF(LogRHI, Error, "Invalid PSO entry in pipeline cache: %u!", PSORead->Hash)
1567       Вызывает UE::ShaderPipeline::FShutdownContainer::Get()->AbandonCompileJob(MoveTemp(AsyncJob))
1568       Операция — TotalActiveTasks--
1571     Записывает в bRemoveEntry значение true
1573   Иначе
1573     Если (!PSORead->bValid)
1575       Вызывает UE_LOGF(LogRHI, Error, "Invalid PSO entry in pipeline cache: %u!", PSORead->Hash)
1578       Операция — TotalActiveTasks--
1579       Записывает в bRemoveEntry значение true
1582   Объявляет — TDoubleLinkedList<FPipelineCacheFileFormatPSORead*>::TDoubleLinkedListNode* PrevNode = CurrentNode;
1583   Записывает в CurrentNode значение CurrentNode->GetNextNode()
1584   Если (bRemoveEntry)
1586     Операция — delete PSORead
1587     Вызывает PipelineBatch.RemoveNode(PrevNode)
```

<a id="sym-1522603"></a>

## FShaderPipelineCacheTask::ReadyForPrecompile

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1606 · function

```
bool FShaderPipelineCacheTask::ReadyForPrecompile()
```

AST · строки 1606–1624

```
1608 Цикл — for(uint32 i = 0; i < (uint32)ReadTasks.Num();/*NOP*/)
1610   Вызывает check(ReadTasks[i].ReadRequests)
1611   Если (ReadTasks[i].ReadRequests->PollExternalReadDependencies())
1613     Вызывает CompileTasks.Add(ReadTasks[i])
1614     Вызывает ReadTasks.RemoveAt(i)
1616   Иначе
1618     Операция — ++i
1622 Возвращает (CompileTasks.Num() != 0) && PipelineStateCache::GetNumActivePipelinePrecompileTasks() < GMinPipelinePrecompileTasksInFlightThreshold
```

<a id="sym-1522604"></a>

## FShaderPipelineCacheTask::PrecompilePipelineBatch

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1626 · function

```
void FShaderPipelineCacheTask::PrecompilePipelineBatch(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1626–1681

```
1628 Вызывает INC_DWORD_STAT(STAT_PreCompileBatchTotal)
1629 Вызывает INC_DWORD_STAT(STAT_PreCompileBatchNum)
1631 Объявляет — int32 NumToPrecompile = FMath::Min<int32>(CompileTasks.Num(), FShaderPipelineCache::BatchSize);
1633 Объявляет — FShaderPipelineCacheTask* UserCacheTask = FShaderPipelineCache::Get()->GetTask(FShaderPipelineCache::UserCacheTaskKey);
1635 Цикл — for(uint32 i = 0; i < (uint32)NumToPrecompile; i++)
1637   Объявляет — UE::ShaderPipeline::CompileJob& CompileTask = CompileTasks[i];
1639   Вызывает check(CompileTask.ReadRequests && CompileTask.ReadRequests->PollExternalReadDependencies())
1641   Объявляет — uint32 PSOHash = GetTypeHash(CompileTask.PSO);
1642   Вызывает UE_LOGF(LogRHI, Verbose, "Precompiling PSO %u (type %d) (%d/%d)", PSOHash, int(CompileTask.PSO.Type), i+1, NumToPrecompile)
1643   Вызывает Precompile(RHICmdList, GMaxRHIShaderPlatform, CompileTask.PSO)
1644   Вызывает FShaderPipelineCache::Get()->CompiledHashes.Add(PSOHash)
1646   Вызывает CompileTask.ReleasePreloadedShaders()
1647   Операция — delete CompileTask.ReadRequests
1648   Записывает в CompileTask.ReadRequests значение nullptr
1650   Ветка препроцессора — #if STATS
1651     Выбор ветви — switch(CompileTask.PSO.Type)
1653       Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
1655         Вызывает INC_DWORD_STAT(STAT_TotalComputePipelineStateCount)
1656         Выходит из ближайшего цикла или switch — break;
1658       Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
1660         Вызывает INC_DWORD_STAT(STAT_TotalGraphicsPipelineStateCount)
1661         Выходит из ближайшего цикла или switch — break;
1663       Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
1665         Вызывает INC_DWORD_STAT(STAT_TotalRayTracingPipelineStateCount)
1666         Выходит из ближайшего цикла или switch — break;
1668       Ветка default
1670         Вызывает check(false)
1671         Выходит из ближайшего цикла или switch — break;
1677 Обновляет TotalPSOsCompiled операцией += с NumToPrecompile
1678 Обновляет TotalActiveTasks операцией -= с NumToPrecompile
1680 Вызывает CompileTasks.RemoveAt(0, NumToPrecompile)
```

<a id="sym-1522605"></a>

## FShaderPipelineCacheTask::ReadyForNextBatch

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1683 · function

```
bool FShaderPipelineCacheTask::ReadyForNextBatch() const
```

AST · строки 1683–1686

```
1685 Возвращает ReadTasks.Num() == 0
```

<a id="sym-1522606"></a>

## FShaderPipelineCacheTask::Flush

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1688 · function

```
void FShaderPipelineCacheTask::Flush()
```

AST · строки 1688–1710

```
1693 Вызывает OrderedCompileTasks.Empty()
1696 Объявляет — int32 TotalAbandonedTasks = ReadTasks.Num() + CompileTasks.Num() + FetchTasks.Num();
1697 Вызывает UE::ShaderPipeline::FShutdownContainer::Get()->AbandonCompileJobs(MoveTemp(ReadTasks))
1698 Вызывает UE::ShaderPipeline::FShutdownContainer::Get()->AbandonCompileJobs(MoveTemp(CompileTasks))
1699 Вызывает UE::ShaderPipeline::FShutdownContainer::Get()->AbandonFetchTasks(MoveTemp(FetchTasks))
1700 Обновляет TotalActiveTasks операцией -= с TotalAbandonedTasks
1702 Вызывает ReadTasks.Empty()
1703 Вызывает CompileTasks.Empty()
1704 Вызывает FetchTasks.Empty()
1706 Записывает в TotalWaitingTasks значение 0
1707 Записывает в TotalPrecompileTasks значение 0
1708 Записывает в TotalCompleteTasks значение 0
1709 Записывает в TotalPrecompileTime значение 0
```

<a id="sym-1522607"></a>

## PreCompileMaskComparison

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1712 · prototype

```
bool PreCompileMaskComparison(uint64 ReferenceGameMask,uint64 PSOMask)
```

[Разбор связанной реализации](symbols-1523.md#sym-1522623)

<a id="sym-1522608"></a>

## FShaderPipelineCache::FShaderPipelineCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1714 · function

```
FShaderPipelineCache::FShaderPipelineCache(EShaderPlatform Platform)
```

AST · строки 1714–1765

```
1715 Инициализирует — : FTickableObjectRenderThread(true, false) // (RegisterNow, HighFrequency) , bPaused(false) , PausedCount(0) , LastAutoSaveTime(0) , LastAutoSaveTimeLogBoundPSO(FPlatformTime::Seconds()) , LastAutoSaveNum(-1)
1722 Вызывает SET_DWORD_STAT(STAT_ShaderPipelineTaskCount, 0)
1723 Вызывает SET_DWORD_STAT(STAT_ShaderPipelineWaitingTaskCount, 0)
1724 Вызывает SET_DWORD_STAT(STAT_ShaderPipelineActiveTaskCount, 0)
1726 Если (UsePSOPrecachingThreadPool())
1728   Записывает в BatchSize значение CVarPSOFileCachePSOPrecacheThreadPool.GetValueOnAnyThread()
1729   Записывает в BatchTime значение CVarPSOFileCachePSOPrecacheThreadPoolBatchTime.GetValueOnAnyThread()
1731 Иначе
1733   Объявляет — int32 Mode = CVarPSOFileCacheStartupMode.GetValueOnAnyThread();
1734   Выбор ветви — switch (Mode)
1736     Ветка 0
1737       Записывает в BatchSize значение CVarPSOFileCacheBatchSize.GetValueOnAnyThread()
1738       Записывает в BatchTime значение CVarPSOFileCacheBatchTime.GetValueOnAnyThread()
1739       Записывает в PausedCount значение 1
1740       Записывает в bPaused значение true
1741       Вызывает UE_LOGF(LogRHI, Display, "ShaderPipelineCache: Starting paused. %d", PausedCount)
1742       Выходит из ближайшего цикла или switch — break;
1743     Ветка 2
1744       Записывает в BatchSize значение CVarPSOFileCacheBackgroundBatchSize.GetValueOnAnyThread()
1745       Записывает в BatchTime значение CVarPSOFileCacheBackgroundBatchTime.GetValueOnAnyThread()
1746       Выходит из ближайшего цикла или switch — break;
1747     Ветка 1
1748     Ветка default
1749       Записывает в BatchSize значение CVarPSOFileCacheBatchSize.GetValueOnAnyThread()
1750       Записывает в BatchTime значение CVarPSOFileCacheBatchTime.GetValueOnAnyThread()
1751       Выходит из ближайшего цикла или switch — break;
1755 Объявляет — FString StableShaderKeyFile;
1756 Если (FParse::Value(FCommandLine::Get(), TEXT("-shkfile="), StableShaderKeyFile) && !StableShaderKeyFile.IsEmpty())
1758   Вызывает ShaderHashToStableKey.Initialize(StableShaderKeyFile)
1761 Объявляет — uint64 PreCompileMask = (uint64)CVarPSOFileCachePreCompileMask.GetValueOnAnyThread();
1762 Вызывает FPipelineFileCacheManager::SetGameUsageMaskWithComparison(PreCompileMask, PreCompileMaskComparison)
1764 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddStatic(&PipelineStateCacheOnAppDeactivate)
```

<a id="sym-1522609"></a>

## FShaderPipelineCache::ReadyForAutoSave

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1767 · function

```
bool FShaderPipelineCache::ReadyForAutoSave() const
```

AST · строки 1767–1783

```
1769 Объявляет — bool bAutoSave = false;
1770 Объявляет — uint32 SaveAfterNum = CVarPSOFileCacheSaveAfterPSOsLogged.GetValueOnAnyThread();
1771 Объявляет — uint32 NumLogged = FPipelineFileCacheManager::NumPSOsLogged();
1773 Объявляет — const double TimeSinceSave = FPlatformTime::Seconds() - LastAutoSaveTime;
1776 Если (SaveAfterNum > 0 && (NumLogged >= SaveAfterNum || (NumLogged > 0 && TimeSinceSave >= CVarPSOFileCacheAutoSaveTime.GetValueOnAnyThread())) )
1780   Записывает в bAutoSave значение true
1782 Возвращает bAutoSave
```

<a id="sym-1522610"></a>

## FShaderPipelineCache::~FShaderPipelineCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1785 · function

```
FShaderPipelineCache::~FShaderPipelineCache()
```

AST · строки 1785–1825

```
1789 Объявляет — FScopeLock Lock(&Mutex);
1790 Если (NextPrecompileCacheTask.IsValid() && !NextPrecompileCacheTask->IsComplete())
1792   Вызывает NextPrecompileCacheTask->Wait()
1794 Записывает в NextPrecompileCacheTask значение FGraphEventRef()
1796 Вызывает FShaderPipelineCache::CloseUserPipelineFileCache()
1798 Перебор — for (auto& PSOTask : ShaderCacheTasks)
1800   Вызывает PSOTask.Value->Close()
1807 Перебор — for (auto& Pair : BlendStateCache)
1809   Вызывает Pair.Value->Release()
1811 Вызывает BlendStateCache.Empty()
1813 Перебор — for (auto& Pair : RasterizerStateCache)
1815   Вызывает Pair.Value->Release()
1817 Вызывает RasterizerStateCache.Empty()
1819 Перебор — for (auto& Pair : DepthStencilStateCache)
1821   Вызывает Pair.Value->Release()
1823 Вызывает DepthStencilStateCache.Empty()
1824 Вызывает UE::ShaderPipeline::FShutdownContainer::Get()->ShutdownAndWait()
```

<a id="sym-1522611"></a>

## FShaderPipelineCache::BeginNextPrecompileCacheTask

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1827 · function

```
void FShaderPipelineCache::BeginNextPrecompileCacheTask()
```

AST · строки 1827–1851

```
1831 Если (!NextPrecompileCacheTask.IsValid() || NextPrecompileCacheTask->IsComplete())
1833   Записывает в NextPrecompileCacheTask значение FGraphEventRef()
1836   Если (IsInGameThread())
1838     Вызывает ShaderPipelineCache->BeginNextPrecompileCacheTaskInternal()
1840   Иначе
1843     Записывает в NextPrecompileCacheTask значение FFunctionGraphTask::CreateAndDispatchWhenReady( []() { ShaderPipelineCache->BeginNextPrecompileCacheTaskInternal(); } , TStatId(), NULL, ENamedThreads::GameThread)
```

<a id="sym-1522612"></a>

## FShaderPipelineCache::BeginNextPrecompileCacheTask::__anonb413e56c0502

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1845 · function

```
FShaderPipelineCache::BeginNextPrecompileCacheTask::__anonb413e56c0502()
```

Лямбда AST · строки 1845–1847

```
1844 Захват лямбды — []
1846 Вызывает ShaderPipelineCache->BeginNextPrecompileCacheTaskInternal()
```

<a id="sym-1522613"></a>

## FShaderPipelineCache::ClearPendingPrecompileTaskQueue

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1853 · function

```
void FShaderPipelineCache::ClearPendingPrecompileTaskQueue()
```

AST · строки 1853–1862

```
1855 Если (!CurrentPrecompilingPSOFCKey.IsEmpty())
1857   Вызывает GetTask(CurrentPrecompilingPSOFCKey)->Flush()
1858   Вызывает CurrentPrecompilingPSOFCKey.Empty()
1860 Вызывает PendingPrecompilePSOCacheKeys.Reset()
1861 Записывает в bHasShaderPipelineTask значение false
```

<a id="sym-1522614"></a>

## FShaderPipelineCache::EnqueuePendingPrecompileTask

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1864 · function

```
void FShaderPipelineCache::EnqueuePendingPrecompileTask(const FString & PSOCacheKey)
```

AST · строки 1864–1870

```
1866 Вызывает check(!PendingPrecompilePSOCacheKeys.Contains(PSOCacheKey))
1867 Вызывает check(ShaderCacheTasks.Contains(PSOCacheKey))
1868 Вызывает PendingPrecompilePSOCacheKeys.Add(PSOCacheKey)
1869 Вызывает BeginNextPrecompileCacheTask()
```

<a id="sym-1522615"></a>

## FShaderPipelineCache::IsPrecompiling

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1872 · function

```
bool FShaderPipelineCache::IsPrecompiling()
```

AST · строки 1872–1879

```
1874 Если (ShaderPipelineCache)
1876   Возвращает ShaderPipelineCache->bHasShaderPipelineTask
1878 Возвращает false
```

<a id="sym-1522616"></a>

## FShaderPipelineCache::BeginNextPrecompileCacheTaskInternal

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1881 · function

```
void FShaderPipelineCache::BeginNextPrecompileCacheTaskInternal()
```

AST · строки 1881–1917

```
1883 Объявляет — FScopeLock Lock(&Mutex);
1884 Если (!CurrentPrecompilingPSOFCKey.IsEmpty())
1886   Завершает вызов без значения
1889 Цикл с условием — while(!PendingPrecompilePSOCacheKeys.IsEmpty())
1891   Записывает в CurrentPrecompilingPSOFCKey значение PendingPrecompilePSOCacheKeys[0]
1892   Вызывает PendingPrecompilePSOCacheKeys.RemoveAtSwap(0)
1893   Объявляет — FShaderPipelineCacheTask* NextPrecompileTask = ShaderCacheTasks.Find(CurrentPrecompilingPSOFCKey)->Get();
1894   Вызывает check(NextPrecompileTask->bReady)
1895   Вызывает UE_LOGF(LogRHI, Log, "FShaderPipelineCache::BeginNextPrecompileCacheTask() - %ls begining compile.", *CurrentPrecompilingPSOFCKey)
1896   Вызывает NextPrecompileTask->BeginPrecompilingPipelineCache()
1899   Если (NextPrecompileTask->bReady)
1901     Записывает в bHasShaderPipelineTask значение true
1902     Выходит из ближайшего цикла или switch — break;
1904   Иначе
1906     Вызывает UE_LOGF(LogRHI, Warning, "FShaderPipelineCache::BeginNextPrecompileCacheTask() - skipping %ls, not ready for precompile.", *CurrentPrecompilingPSOFCKey)
1907     Вызывает CurrentPrecompilingPSOFCKey.Empty()
1911 Если (PendingPrecompilePSOCacheKeys.IsEmpty() && CurrentPrecompilingPSOFCKey.IsEmpty())
1914   Вызывает UE_LOGF(LogRHI, Log, "FShaderPipelineCache::BeginNextPrecompileCacheTask() - Finished, no jobs remaining.")
1915   Записывает в bHasShaderPipelineTask значение false
```

<a id="sym-1522617"></a>

## FShaderPipelineCache::IsTickable

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1919 · function

```
bool FShaderPipelineCache::IsTickable() const
```

AST · строки 1919–1931

```
1921 Вызывает check(IsInRenderingThread())
1923 Возвращает FPlatformProperties::RequiresCookedData() && !bPaused && ( bHasShaderPipelineTask || ReadyForAutoSave() || GetShaderPipelineCacheSaveBoundPSOLog() || GetPSOFileCacheSaveUserCache() || UE::ShaderPipeline::FShutdownContainer::Get()->IsTickable() )
```

<a id="sym-1522618"></a>

## FShaderPipelineCache::Tick

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 1933 · function

```
void FShaderPipelineCache::Tick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

AST · строки 1933–2010

```
1935 Вызывает LLM_SCOPE(ELLMTag::Shaders)
1936 Объявляет — FScopeLock Lock(&Mutex);
1938 Объявляет — FShaderPipelineCacheTask* CurrentCacheTask = CurrentPrecompilingPSOFCKey.IsEmpty() ? nullptr : ShaderCacheTasks.Find(CurrentPrecompilingPSOFCKey)->Get();
1939 Объявляет — const bool bHasActiveCacheTask = CurrentCacheTask != nullptr;
1942 Объявляет — const bool bHasCurrentCacheTaskCompleted = bHasActiveCacheTask && PipelineStateCache::GetNumActivePipelinePrecompileTasks() == 0 && ( FMath::Max((int64_t)0, FShaderPipelineCacheTask::TotalWaitingTasks.load()) == 0 && FMath::Max((int64_t)0, FShaderPipelineCacheTask::TotalActiveTasks.load()) == 0 && (FShaderPipelineCacheTask::TotalPrecompileTasks == 0 || FShaderPipelineCacheTask::TotalCompleteTasks != 0) );
1950 Если (!bHasActiveCacheTask || bHasCurrentCacheTaskCompleted )
1953   Если (CVarPSOFileCacheMaxPrecompileTime.GetValueOnAnyThread() > 0.0 && FShaderPipelineCacheTask::TotalPrecompileWallTime - 20.0f > CVarPSOFileCacheMaxPrecompileTime.GetValueOnAnyThread() && FShaderPipelineCacheTask::TotalPrecompileTasks > 0)
1955     Вызывает SetBatchMode(BatchMode::Background)
1958   Если (bHasCurrentCacheTaskCompleted)
1960     Вызывает UE_LOGF(LogRHI, Warning, "FShaderPipelineCache %ls completed %u tasks in %.2fs (%.2fs wall time since intial open).", *CurrentCacheTask->PSOCacheKey, (uint32)FShaderPipelineCacheTask::TotalCompleteTasks, FPlatformTime::ToSeconds64(FShaderPipelineCacheTask::TotalPrecompileTime), FShaderPipelineCacheTask::TotalPrecompileWallTime)
1961     Если (OnPrecompilationComplete.IsBound())
1963       Вызывает OnPrecompilationComplete.Broadcast((uint32)FShaderPipelineCacheTask::TotalCompleteTasks, FPlatformTime::ToSeconds64(FShaderPipelineCacheTask::TotalPrecompileTime), CurrentCacheTask->PrecompileContext)
1966     Вызывает FPipelineFileCacheManager::PreCompileComplete()
1967     Вызывает PipelineStateCache::PreCompileComplete()
1969     Записывает в FShaderPipelineCacheTask::PrecompileStartTime значение 0.0
1970     Записывает в FShaderPipelineCacheTask::TotalPrecompileTasks значение 0
1971     Записывает в FShaderPipelineCacheTask::TotalCompleteTasks значение 0
1972     Записывает в FShaderPipelineCacheTask::TotalPrecompileTime значение 0
1973     Записывает в CurrentCacheTask->bPreOptimizing значение false
1975     Вызывает CurrentPrecompilingPSOFCKey.Empty()
1976     Записывает в CurrentCacheTask значение nullptr
1977     Вызывает BeginNextPrecompileCacheTask()
1981 Если (ReadyForAutoSave())
1983   Если (GetPSOFileCacheSaveUserCache())
1985     Вызывает SavePipelineFileCache(FPipelineFileCacheManager::SaveMode::Incremental)
1989 Если (GetShaderPipelineCacheSaveBoundPSOLog())
1991   Если (LastAutoSaveNum < int32(FPipelineFileCacheManager::NumPSOsLogged()))
1993     Объявляет — const double TimeSinceSave = FPlatformTime::Seconds() - LastAutoSaveTimeLogBoundPSO;
1995     Если (TimeSinceSave >= CVarPSOFileCacheAutoSaveTimeBoundPSO.GetValueOnAnyThread())
1997       Вызывает SavePipelineFileCache(FPipelineFileCacheManager::SaveMode::BoundPSOsOnly)
1998       Записывает в LastAutoSaveTimeLogBoundPSO значение FPlatformTime::Seconds()
1999       Записывает в LastAutoSaveNum значение FPipelineFileCacheManager::NumPSOsLogged()
2004 Вызывает UE::ShaderPipeline::FShutdownContainer::Get()->Tick()
2006 Если (CurrentCacheTask)
2008   Вызывает CurrentCacheTask->Tick(RHICmdList, DeltaTime)
```

<a id="sym-1522619"></a>

## FShaderPipelineCache::Tick

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2013 · function

```
void FShaderPipelineCache::Tick(float DeltaTime)
```

AST · строки 2013–2016

```
2015 Вызывает Tick(FRHICommandListImmediate::Get(), DeltaTime)
```

<a id="sym-1522620"></a>

## FShaderPipelineCacheTask::Tick

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2018 · function

```
void FShaderPipelineCacheTask::Tick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

AST · строки 2018–2157

```
2020 Если (PrecompileStartTime > 0.0)
2022   Записывает в TotalPrecompileWallTime значение float(FPlatformTime::Seconds() - PrecompileStartTime)
2025 Если (PrecompileStartTime == 0.0 && (FetchTasks.Num() || OrderedCompileTasks.Num()))
2027   Записывает в PrecompileStartTime значение FPlatformTime::Seconds()
2030 Если (ReadyForPrecompile())
2032   Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_PreCompileTotalTime)
2033   Вызывает SCOPE_CYCLE_COUNTER(STAT_PreCompileTime)
2035   Объявляет — uint32 Start = FPlatformTime::Cycles();
2037   Вызывает PrecompilePipelineBatch(RHICmdList)
2039   Объявляет — uint32 End = FPlatformTime::Cycles();
2041   Если (FShaderPipelineCache::BatchTime > 0.0f)
2043     Объявляет — float ElapsedMs = FPlatformTime::ToMilliseconds(End - Start);
2044     Если (ElapsedMs < FShaderPipelineCache::BatchTime)
2046       Операция — FShaderPipelineCache::BatchSize++
2048     Иначе
2048       Если (ElapsedMs > FShaderPipelineCache::BatchTime)
2050         Если (FShaderPipelineCache::BatchSize > 1)
2052           Операция — FShaderPipelineCache::BatchSize--
2054         Иначе
2056           Вызывает UE_LOGF(LogRHI, Warning, "FShaderPipelineCache: Cannot reduce BatchSize below 1 to meet target of %f ms, elapsed time was %f ms)", FShaderPipelineCache::BatchTime, ElapsedMs)
2062 Если (ReadyForNextBatch() && (OrderedCompileTasks.Num() || FetchTasks.Num()))
2064   Объявляет — uint32 Num = 0;
2065   Если (FShaderPipelineCache::BatchSize > static_cast<uint32>(FetchTasks.Num()))
2067     Записывает в Num значение FShaderPipelineCache::BatchSize - FetchTasks.Num()
2069   Записывает в Num значение FMath::Min(Num, (uint32)OrderedCompileTasks.Num())
2071   Если (FetchTasks.Num() < (int32)Num)
2073     Объявляет — TDoubleLinkedList<FPipelineCacheFileFormatPSORead*> NewBatch;
2075     Обновляет Num операцией -= с FetchTasks.Num()
2076     Цикл — for (int32 Index = OrderedCompileTasks.Num() - 1; Index >= 0 && Num > 0; --Index)
2078       Объявляет — bool bHasShaders = true;
2079       Перебор — for (FShaderHash const& Hash : OrderedCompileTasks[Index].Shaders)
2081         Обновляет bHasShaders операцией &= с FShaderCodeLibrary::ContainsShaderCode(Hash)
2083       Если (bHasShaders)
2085         Объявляет — FPipelineCacheFileFormatPSORead* Entry = new FPipelineCacheFileFormatPSORead;
2086         Записывает в Entry->Hash значение OrderedCompileTasks[Index].Hash
2087         Записывает в Entry->Ar значение new FShaderPipelineCacheArchive
2090         Вызывает NewBatch.AddTail(Entry)
2091         Вызывает FetchTasks.AddTail(Entry)
2093         Вызывает OrderedCompileTasks.RemoveAtSwap(Index)
2094         Операция — TotalActiveTasks++
2095         Операция — TotalWaitingTasks--
2096         Операция — --Num
2100     Вызывает FPipelineFileCacheManager::FetchPSODescriptors(PSOCacheKey, NewBatch)
2103   Если (static_cast<uint32>(FetchTasks.Num()) > FShaderPipelineCache::BatchSize)
2105     Вызывает UE_LOGF(LogRHI, Warning, "FShaderPipelineCache: Attempting to pre-compile more jobs (%d) than the batch size (%d)", FetchTasks.Num(), FShaderPipelineCache::BatchSize)
2108   Вызывает PreparePipelineBatch(FetchTasks)
2111 Если (CVarPSOFileCacheGameFileMaskEnabled.GetValueOnAnyThread())
2113   Если (TotalActiveTasks + TotalWaitingTasks == 0)
2115     Объявляет — const uint64 Mask = FPipelineFileCacheManager::GetGameUsageMask();
2116     Объявляет — bool bAlreadyInSet = false;
2117     Вызывает CompletedMasks.Add(Mask, &bAlreadyInSet)
2118     Если (!bAlreadyInSet)
2120       Вызывает UE_LOGF(LogRHI, Display, "ShaderPipelineCache: GameUsageMask [%llu] precompile complete.", Mask)
2125 Ветка препроцессора — #if STATS
2126   Объявляет — int64 ActiveTaskCount = FMath::Max((int64_t)0, TotalActiveTasks.load());
2127   Объявляет — int64 WaitingTaskCount = FMath::Max((int64_t)0, TotalWaitingTasks.load());
2128   Вызывает SET_DWORD_STAT(STAT_ShaderPipelineTaskCount, ActiveTaskCount+WaitingTaskCount)
2129   Вызывает SET_DWORD_STAT(STAT_ShaderPipelineWaitingTaskCount, WaitingTaskCount)
2130   Вызывает SET_DWORD_STAT(STAT_ShaderPipelineActiveTaskCount, ActiveTaskCount)
2132   Объявляет — using UE::ShaderPipeline::FShutdownContainer;
2135   Объявляет — int64 InUseMemory = OrderedCompileTasks.GetAllocatedSize() + ReadTasks.GetAllocatedSize() + CompileTasks.GetAllocatedSize() + FShaderPipelineCache::Get()->CompiledHashes.GetAllocatedSize() + FShutdownContainer::Get()->ShutdownReadCompileTasks.GetAllocatedSize();
2140   Если (ActiveTaskCount+WaitingTaskCount > 0)
2142     Обновляет InUseMemory операцией += с (ReadTasks.Num() + CompileTasks.Num() + FShutdownContainer::Get()->ShutdownReadCompileTasks.Num()) * (sizeof(FShaderPipelineCacheArchive))
2143     Обновляет InUseMemory операцией += с (FetchTasks.Num() + FShutdownContainer::Get()->ShutdownFetchTasks.Num()) * (sizeof(FPipelineCacheFileFormatPSORead))
2144     Цикл — for (TDoubleLinkedList<FPipelineCacheFileFormatPSORead*>::TIterator It(FetchTasks.GetHead()); It; ++It)
2146       Объявляет — FPipelineCacheFileFormatPSORead* Entry = *It;
2147       Обновляет InUseMemory операцией += с Entry->Data.Num()
2149     Цикл — for (TDoubleLinkedList<FPipelineCacheFileFormatPSORead*>::TIterator It(FShutdownContainer::Get()->ShutdownFetchTasks.GetHead()); It; ++It)
2151       Объявляет — FPipelineCacheFileFormatPSORead* Entry = *It;
2152       Обновляет InUseMemory операцией += с Entry->Data.Num()
2155   Вызывает SET_MEMORY_STAT(STAT_PreCompileMemory, InUseMemory)
```

<a id="sym-1522621"></a>

## FShaderPipelineCache::NeedsRenderingResumedForRenderingThreadTick

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2159 · function

```
bool FShaderPipelineCache::NeedsRenderingResumedForRenderingThreadTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2159–2162

```
2161 Возвращает true
```

<a id="sym-1522622"></a>

## FShaderPipelineCache::GetStatId

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2164 · function

```
TStatId FShaderPipelineCache::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FShaderPipelineBatchCompiler, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 2164–2167

```
2166 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FShaderPipelineBatchCompiler, STATGROUP_Tickables)
```

<a id="sym-1522623"></a>

## PreCompileMaskComparison

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2174 · function

```
bool PreCompileMaskComparison(uint64 ReferenceGameMask,uint64 PSOMask)
```

AST · строки 2174–2181

```
2177 Объявляет — const bool bIgnoreGameMask = CVarPSOFileCacheGameFileMaskEnabled.GetValueOnAnyThread() == 0;
2179 Объявляет — uint64 UsageMask = (ReferenceGameMask & PSOMask);
2180 Возвращает bIgnoreGameMask || ((UsageMask & (7l << (MaxQualityCount*3+MaxPlaylistCount))) && (UsageMask & (7 << (MaxQualityCount*3))) && (UsageMask & (63 << MaxQualityCount*2)) && (UsageMask & (63 << MaxQualityCount)) && (UsageMask & 63))
```

<a id="sym-1522624"></a>

## FShaderPipelineCacheTask::Open

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2183 · function

```
bool FShaderPipelineCacheTask::Open(const FString & Key,FString const & Name,EShaderPlatform Platform)
```

AST · строки 2183–2197

```
2185 Записывает в PSOCacheKey значение Key
2186 Записывает в ShaderPlatform значение Platform
2187 Записывает в PrecompileContext значение FShaderPipelineCache::FShaderCachePrecompileContext(Name)
2189 Если (bIsUserCache)
2191   Возвращает FPipelineFileCacheManager::OpenUserPipelineFileCache(Key, Name, Platform, CacheFileGuid)
2193 Иначе
2195   Возвращает FPipelineFileCacheManager::OpenPipelineFileCache(Key, Name, Platform, CacheFileGuid)
```

<a id="sym-1522625"></a>

## FShaderPipelineCacheTask::BeginPrecompilingPipelineCache

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2199 · function

```
void FShaderPipelineCacheTask::BeginPrecompilingPipelineCache()
```

AST с фрагментами · строки 2199–2294

```
2201 Вызывает Flush()
2203 Записывает в FShaderPipelineCacheTask::TotalPrecompileWallTime значение 0.0f
2204 Записывает в FShaderPipelineCacheTask::PrecompileStartTime значение 0.0
2205 Записывает в FShaderPipelineCacheTask::TotalPrecompileTasks значение 0
2208 Вызывает check(FShaderPipelineCacheTask::TotalActiveTasks == 0)
2209 Вызывает check(FShaderPipelineCacheTask::TotalWaitingTasks == 0)
2210 Вызывает check(FShaderPipelineCacheTask::TotalCompleteTasks == 0)
2211 Вызывает check(FShaderPipelineCacheTask::TotalPrecompileTime == 0)
2213 Если (FShaderPipelineCache::OnCachePreOpen.IsBound())
2215   Вызывает FShaderPipelineCache::OnCachePreOpen.Broadcast(PSOCacheKey, ShaderPlatform, bReady)
2218 Если (bReady)
2220   Объявляет — int32 Order = (int32)FPipelineFileCacheManager::PSOOrder::Default;
2222   Если (!GConfig->GetInt(FShaderPipelineCacheConstants::SectionHeading, FShaderPipelineCacheConstants::SortOrderKey, Order, *GGameUserSettingsIni))
2224     Вызывает GConfig->GetInt(FShaderPipelineCacheConstants::SectionHeading, FShaderPipelineCacheConstants::SortOrderKey, Order, *GGameIni)
2227   Объявляет — TArray<FPipelineCachePSOHeader> LocalPreFetchedTasks;
2229   Вызывает FPipelineFileCacheManager::GetOrderedPSOHashes(PSOCacheKey, LocalPreFetchedTasks, (FPipelineFileCacheManager::PSOOrder)Order, (int64)CVarPSOFileCacheMinBindCount.GetValueOnAnyThread(), FShaderPipelineCache::Get()->CompiledHashes)
2231   Объявляет — int64 EligibleTaskCount = LocalPreFetchedTasks.Num();
2234   Объявляет — FString LibraryName("Global");
2236   Объявляет — int32 MissingShaders = 0;
2237   Объявляет — int32 NewSize = Algo::StableRemoveIf(LocalPreFetchedTasks, [&MissingShaders, LibraryName](FPipelineCachePSOHeader& Task) { bool bHasShaders = true; for (FShaderHash const& Hash : Task.Shaders) { if (PipelineStateCache::IsPSOPrecachingEnabled() && CVarPSOGlobalShadersOnlyWhenPSOPrecaching.GetValueOnAnyThread() > 0) { bHasShaders &= FShaderCodeLibrary::ContainsShaderCode(Hash, LibraryName); } else { bHasShaders &= FShaderCodeLibrary::ContainsShaderCode(Hash); } } if(!bHasShaders) { MissingShaders++; } return !bHasShaders; });
2258   Вызывает LocalPreFetchedTasks.SetNum(NewSize)
2259   Объявляет — int64 PossibleTasks = LocalPreFetchedTasks.Num();
2260   Записывает в TotalWaitingTasks значение PossibleTasks
2262   Если (FShaderPipelineCache::OnCachedOpened.IsBound())
2264     Вызывает FShaderPipelineCache::OnCachedOpened.Broadcast(PSOCacheKey, ShaderPlatform, LocalPreFetchedTasks.Num(), CacheFileGuid, PrecompileContext)
2268   Вызывает check(OrderedCompileTasks.IsEmpty())
2270   Объявляет — const int32 NumLocalPreFetchedTasks = LocalPreFetchedTasks.Num();
2271   Вызывает OrderedCompileTasks.Reserve(NumLocalPreFetchedTasks)
2272   Цикл — for (int32 Index = NumLocalPreFetchedTasks - 1; Index >= 0; --Index)
2274     Вызывает OrderedCompileTasks.Add(LocalPreFetchedTasks[Index])
2277   Записывает в TotalPrecompileTasks значение OrderedCompileTasks.Num()
2280   Записывает в bPreOptimizing значение TotalPrecompileTasks > 0
2281   Объявляет — int32 TotalPSOCount = FPipelineFileCacheManager::GetTotalPSOCount(PSOCacheKey);
2282   Вызывает UE_LOG(LogRHI, Display, TEXT("FShaderPipelineCache starting pipeline cache '%s' and enqueued %" INT64_FMT " tasks for precompile. (cache contains %d, %" INT64_FMT " eligible, %d had missing shaders. %d already compiled). BatchSize %d and BatchTime %f."), *PSOCacheKey, TotalPrecompileTasks, TotalPSOCount, EligibleTaskCount, MissingShaders, TotalPSOsCompiled, FShaderPipelineCache::BatchSize, FShaderPipelineCache::BatchTime)
2285   Если (FShaderPipelineCache::OnPrecompilationBegin.IsBound())
2287     Вызывает FShaderPipelineCache::OnPrecompilationBegin.Broadcast(TotalPrecompileTasks, PrecompileContext)
2290 Иначе
2292   Вызывает UE_LOGF(LogRHI, Display, "FShaderPipelineCache pipeline cache %ls - precompile deferred on UsageMask.", *PSOCacheKey)
```

<a id="sym-1522626"></a>

## FShaderPipelineCacheTask::BeginPrecompilingPipelineCache::__anonb413e56c0602

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2238 · function

```
FShaderPipelineCacheTask::BeginPrecompilingPipelineCache::__anonb413e56c0602(FPipelineCachePSOHeader& Task)
```

Лямбда AST · строки 2238–2256

```
2237 Захват лямбды — [&MissingShaders, LibraryName]
2239 Объявляет — bool bHasShaders = true;
2240 Перебор — for (FShaderHash const& Hash : Task.Shaders)
2242   Если (PipelineStateCache::IsPSOPrecachingEnabled() && CVarPSOGlobalShadersOnlyWhenPSOPrecaching.GetValueOnAnyThread() > 0)
2244     Обновляет bHasShaders операцией &= с FShaderCodeLibrary::ContainsShaderCode(Hash, LibraryName)
2246   Иначе
2248     Обновляет bHasShaders операцией &= с FShaderCodeLibrary::ContainsShaderCode(Hash)
2251 Если (!bHasShaders)
2253   Операция — MissingShaders++
2255 Возвращает !bHasShaders
```

<a id="sym-1522627"></a>

## FShaderPipelineCacheTask::Close

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2296 · function

```
void FShaderPipelineCacheTask::Close()
```

AST · строки 2296–2309

```
2299 Вызывает Flush()
2301 Если (FShaderPipelineCache::OnCachedClosed.IsBound())
2303   Вызывает FShaderPipelineCache::OnCachedClosed.Broadcast(PSOCacheKey, ShaderPlatform)
2306 Записывает в bOpened значение false
2308 Вызывает FPipelineFileCacheManager::CloseUserPipelineFileCache()
```

<a id="sym-1522628"></a>

## FShaderPipelineCacheTask::OnShaderLibraryStateChanged

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2311 · function

```
bool FShaderPipelineCacheTask::OnShaderLibraryStateChanged(FShaderPipelineCache::ELibraryState State,EShaderPlatform Platform,FString const & Name,int32 ComponentID)
```

AST · строки 2311–2333

```
2313 Вызывает check(!bIsUserCache)
2314 Если (State == FShaderPipelineCache::Opened && Name == FApp::GetProjectName() && Platform == ShaderPlatform && !bOpened)
2316   Вызывает Close()
2318 Иначе
2318   Если (State == FShaderPipelineCache::OpenedComponent)
2320     Вызывает check(ComponentID != INDEX_NONE)
2323 Если (ensure(!Name.IsEmpty()))
2326   Объявляет — const FString& Key = Name;
2327   Объявляет — bool bDidOpen = Open(Key, Name, Platform);
2328   Вызывает UE_LOGF(LogRHI, Display, "Shader library state change %d, pipeline cache %ls was opened=%d", State, *Name, bDidOpen)
2329   Возвращает bDidOpen
2332 Возвращает false
```

<a id="sym-1522629"></a>

## FShaderPipelineCache::GetOrCreateBlendState

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2335 · function

```
FRHIBlendState * FShaderPipelineCache::GetOrCreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 2335–2349

```
2337 Объявляет — FRHIBlendState** Found = BlendStateCache.Find(Initializer);
2338 Если (Found)
2340   Возвращает *Found
2343 Объявляет — FBlendStateRHIRef NewState = RHICreateBlendState(Initializer);
2346 Вызывает NewState->AddRef()
2347 Вызывает BlendStateCache.Add(Initializer, NewState)
2348 Возвращает NewState
```

<a id="sym-1522630"></a>

## FShaderPipelineCache::GetOrCreateRasterizerState

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2351 · function

```
FRHIRasterizerState * FShaderPipelineCache::GetOrCreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 2351–2365

```
2353 Объявляет — FRHIRasterizerState** Found = RasterizerStateCache.Find(Initializer);
2354 Если (Found)
2356   Возвращает *Found
2359 Объявляет — FRasterizerStateRHIRef NewState = RHICreateRasterizerState(Initializer);
2362 Вызывает NewState->AddRef()
2363 Вызывает RasterizerStateCache.Add(Initializer, NewState)
2364 Возвращает NewState
```

<a id="sym-1522631"></a>

## FShaderPipelineCache::GetOrCreateDepthStencilState

Source/Runtime/RenderCore/Private/ShaderPipelineCache.cpp, строка 2367 · function

```
FRHIDepthStencilState * FShaderPipelineCache::GetOrCreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 2367–2381

```
2369 Объявляет — FRHIDepthStencilState** Found = DepthStencilStateCache.Find(Initializer);
2370 Если (Found)
2372   Возвращает *Found
2375 Объявляет — FDepthStencilStateRHIRef NewState = RHICreateDepthStencilState(Initializer);
2378 Вызывает NewState->AddRef()
2379 Вызывает DepthStencilStateCache.Add(Initializer, NewState)
2380 Возвращает NewState
```

<a id="sym-1522632"></a>

## FShaderPlatformConfig::FPlatformConfig::FPlatformConfig

Source/Runtime/RenderCore/Private/ShaderPlatformConfig.cpp, строка 12 · function

```
FShaderPlatformConfig::FPlatformConfig::FPlatformConfig()
```

Передаёт управление SetDefaultValues без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 12–15

```
14 Вызывает SetDefaultValues()
```

<a id="sym-1522633"></a>

## FShaderPlatformConfig::FPlatformConfig::SetDefaultValues

Source/Runtime/RenderCore/Private/ShaderPlatformConfig.cpp, строка 17 · function

```
void FShaderPlatformConfig::FPlatformConfig::SetDefaultValues()
```

Границы Ctags · строки 17–25

```
19 Записывает в SubstrateMaxClosuresPerPixel значение 8
21 Записывает в BindlessConfiguration значение ERHIBindlessConfiguration::Disabled
22 Записывает в bEnableNaniteBindlessShading значение false
23 Записывает в bEnableNaniteBindlessRasterization значение false
24 Записывает в bEnableNaniteBindlessPixelProgrammable значение false
```

<a id="sym-1522634"></a>

## SetupBindlessConfiguration

Source/Runtime/RenderCore/Private/ShaderPlatformConfig.cpp, строка 27 · function

```
void SetupBindlessConfiguration(EShaderPlatform ShaderPlatform,FStringView InString,ERHIBindlessConfiguration & OutBindlessConfiguration)
```

AST · строки 27–41

```
29 Если (!FDataDrivenShaderPlatformInfo::GetSupportsBindless(ShaderPlatform))
31   Записывает в OutBindlessConfiguration значение ERHIBindlessConfiguration::Disabled
33 Иначе
33   Если (TOptional<ERHIBindlessConfiguration> ForcedBindlessConfiguration = RHIGetForcedBindlessConfiguration())
35     Записывает в OutBindlessConfiguration значение ForcedBindlessConfiguration.GetValue()
37   Иначе
39     Вызывает GetBindlessConfigurationFromString(InString, OutBindlessConfiguration)
```

<a id="sym-1522635"></a>

## FShaderPlatformConfig::FPlatformConfig::InitializeProperties

Source/Runtime/RenderCore/Private/ShaderPlatformConfig.cpp, строка 43 · function

```
void FShaderPlatformConfig::FPlatformConfig::InitializeProperties(const FConfigSection & InConfigSection)
```

Границы Ctags · строки 43–80

```
45 Вызывает check(bValidShaderPlatform)
47 Операция — #define GET_CONFIG_BOOL(SettingName) \ if (const FConfigValue* ConfigValue = InConfigSection.Find(#SettingName)) \ { \ this->SettingName = FCString::ToBool(*ConfigValue->GetValue()); \ }
53 Операция — #define GET_CONFIG_UINT(SettingName) \ if (const FConfigValue* ConfigValue = InConfigSection.Find(#SettingName)) \ { \ const int32 IntValue = FCString::Atoi(*ConfigValue->GetValue()); \ this->SettingName = static_cast<uint32>(FMath::Clamp<int32>(IntValue, 0, TNumericLimits<int32>::Max())); \ }
60 Операция — #define GET_CONFIG_BINDLESS_CONFIGURATION(SettingName) \ if (const FConfigValue* ConfigValue = InConfigSection.Find(#SettingName)) \ { \ SetupBindlessConfiguration(this->ShaderPlatform, ConfigValue->GetValue(), this->SettingName); \ }
66 Вызывает GET_CONFIG_UINT(SubstrateMaxClosuresPerPixel)
67 Вызывает GET_CONFIG_BINDLESS_CONFIGURATION(BindlessConfiguration)
70 Если (IsBindlessEnabledForAnyGraphics(BindlessConfiguration))
72   Вызывает GET_CONFIG_BOOL(bEnableNaniteBindlessShading)
73   Вызывает GET_CONFIG_BOOL(bEnableNaniteBindlessRasterization)
74   Вызывает GET_CONFIG_BOOL(bEnableNaniteBindlessPixelProgrammable)
77 Операция — #undef GET_CONFIG_BINDLESS_CONFIGURATION
78 Операция — #undef GET_CONFIG_UINT
79 Операция — #undef GET_CONFIG_BOOL
```

<a id="sym-1522636"></a>

## FShaderPlatformConfig::FPlatformConfig::InitializePropertiesForPreview

Source/Runtime/RenderCore/Private/ShaderPlatformConfig.cpp, строка 83 · function

```
void FShaderPlatformConfig::FPlatformConfig::InitializePropertiesForPreview(const FPlatformConfig & RuntimeConfig)
```

Границы Ctags · строки 83–109

```
85 Вызывает check(bValidShaderPlatform)
87 Операция — #define PREVIEW_USE_RUNTIME_VALUE(SettingName) \ this->SettingName = RuntimeConfig.SettingName
90 Операция — #define PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(SettingName) \ this->SettingName &= RuntimeConfig.SettingName
93 Операция — #define PREVIEW_FORCE_SETTING(SettingName, Value) \ this->SettingName = (Value)
96 Операция — #define PREVIEW_FORCE_DISABLE(SettingName) \ PREVIEW_FORCE_SETTING(SettingName, false)
100 Если (IsMetalPlatform(GMaxRHIShaderPlatform))
102   Вызывает PREVIEW_FORCE_SETTING(BindlessConfiguration, PlatformConfigs[GMaxRHIShaderPlatform].BindlessConfiguration)
105 Операция — #undef PREVIEW_FORCE_DISABLE
106 Операция — #undef PREVIEW_FORCE_SETTING
107 Операция — #undef PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED
108 Операция — #undef PREVIEW_USE_RUNTIME_VALUE
```

<a id="sym-1522637"></a>

## FShaderPlatformConfig::FPlatformConfig::Initialize

Source/Runtime/RenderCore/Private/ShaderPlatformConfig.cpp, строка 112 · function

```
void FShaderPlatformConfig::FPlatformConfig::Initialize(EShaderPlatform InShaderPlatform)
```

Границы Ctags · строки 112–127

```
114 Записывает в ShaderPlatform значение InShaderPlatform
115 Записывает в bValidShaderPlatform значение true
117 Вызывает SetDefaultValues()
119 Объявляет — TStringBuilder<64> SectionName;
120 Если (const FConfigSection* Section = UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(InShaderPlatform, SectionName))
122   Записывает в ConfigSectionName значение SectionName
123   Записывает в bLoadedFromConfigFiles значение true
125   Вызывает InitializeProperties(*Section)
```

<a id="sym-1522638"></a>

## FShaderPlatformConfig::FPlatformConfig::InitializeForPreview

Source/Runtime/RenderCore/Private/ShaderPlatformConfig.cpp, строка 130 · function

```
void FShaderPlatformConfig::FPlatformConfig::InitializeForPreview(EShaderPlatform InShaderPlatform,const FPlatformConfig & RuntimeConfig)
```

Границы Ctags · строки 130–138

```
132 Записывает в *this значение RuntimeConfig
134 Записывает в ShaderPlatform значение InShaderPlatform
135 Записывает в bValidShaderPlatform значение true
137 Вызывает InitializePropertiesForPreview(RuntimeConfig)
```

<a id="sym-1522639"></a>

## FShaderPlatformConfig::Initialize

Source/Runtime/RenderCore/Private/ShaderPlatformConfig.cpp, строка 141 · function

```
void FShaderPlatformConfig::Initialize()
```

AST · строки 141–170

```
143 Ветка препроцессора — #if USE_STATIC_SHADER_PLATFORM_ENUMS
144   Вызывает PlatformConfigs[GMaxRHIShaderPlatform].Initialize(GMaxRHIShaderPlatform)
145   Ветка препроцессора — #else
146     Цикл — for (uint32 ShaderPlatformIndex = 0; ShaderPlatformIndex < SP_NumPlatforms; ShaderPlatformIndex++)
148       Объявляет — const EShaderPlatform ShaderPlatform = static_cast<EShaderPlatform>(ShaderPlatformIndex);
149       Если (FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform))
151         Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(ShaderPlatform))
153           Ветка препроцессора — #if WITH_EDITOR
154             Объявляет — const ERHIFeatureLevel::Type PreviewFeatureLevel = FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform);
155             Объявляет — const EShaderPlatform RuntimePlatform = FDataDrivenShaderPlatformInfo::GetPreviewRuntimePlatform(ShaderPlatform);
157             Если (RuntimePlatform < SP_NumPlatforms && PlatformConfigs[RuntimePlatform].IsValid())
159               Вызывает PlatformConfigs[ShaderPlatform].InitializeForPreview(ShaderPlatform, PlatformConfigs[RuntimePlatform])
163         Иначе
165           Вызывает PlatformConfigs[ShaderPlatform].Initialize(ShaderPlatform)
```

<a id="sym-1522640"></a>

## FPreprocessConstants::FPreprocessConstants

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 20 · function

```
FPreprocessConstants::FPreprocessConstants()
```

AST · строки 20–36

```
26 Если (CVarEnableDebugHashAssociation.GetValueOnAnyThread())
28   Операция — StrippedCodeHeaderBuilder << DebugHashCommentStart << DebugHashPrefix << FShaderCompilerInputHash() << DebugHashCommentEnd
31 Операция — StrippedCodeHeaderBuilder << LineDirectiveStart << FilenameSentinel << LineDirectiveEnd
33 Вызывает check(StrippedCodeHeaderBuilder.GetAllocatedSize() == 0)
35 Записывает в StrippedCodeHeader значение StrippedCodeHeaderBuilder.ToView()
```

<a id="sym-1522641"></a>

## GetPreprocessConstants

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 64 · function

```
FPreprocessConstants & GetPreprocessConstants()
```

Границы Ctags · строки 64–68

```
66 Объявляет — static FPreprocessConstants PreprocessConstants;
67 Возвращает PreprocessConstants
```

<a id="sym-1522642"></a>

## GetShaderSourceDebugHashPrefix

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 70 · function

```
FShaderSource::FViewType GetShaderSourceDebugHashPrefix()
```

AST · строки 70–73

```
72 Возвращает GetPreprocessConstants().DebugHashPrefix
```

<a id="sym-1522643"></a>

## GetShaderSourceDebugHashPrefixWide

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 75 · function

```
FStringView GetShaderSourceDebugHashPrefixWide()
```

AST · строки 75–78

```
77 Возвращает GetPreprocessConstants().DebugHashPrefixWide
```

<a id="sym-1522644"></a>

## FShaderDiagnosticRemapper::Remap

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 80 · function

```
void FShaderDiagnosticRemapper::Remap(FShaderCompilerError & Diagnostic) const
```

AST · строки 80–158

```
82 Если (!Diagnostic.ErrorLineString.IsEmpty() && !Diagnostic.ErrorVirtualFilePath.IsEmpty() && Diagnostic.ErrorVirtualFilePath == GetPreprocessConstants().FilenameSentinel.GetData())
90   Объявляет — const FString& ErrorLineStr = Diagnostic.ErrorLineString;
91   Вызывает check(FChar::IsDigit(ErrorLineStr[0]))
92   Объявляет — int32 StrippedLineNum = 0, LineNumberEnd = 0;
93   Цикл с условием — while (LineNumberEnd < ErrorLineStr.Len() && FChar::IsDigit(ErrorLineStr[LineNumberEnd]))
95     Записывает в StrippedLineNum значение StrippedLineNum * 10 + ErrorLineStr[LineNumberEnd++] - TEXT('0')
98   Объявляет — FRemapData RemapData = GetRemapData(StrippedLineNum);
102   Если (RemapData.IsValid())
104     Объявляет — FString NewErrorLineString;
105     Вызывает NewErrorLineString.Reserve(ErrorLineStr.Len())
106     Вызывает NewErrorLineString.AppendInt(RemapData.LineNumber)
107     Вызывает NewErrorLineString.Append(ErrorLineStr.GetCharArray().GetData() + LineNumberEnd, ErrorLineStr.Len() - LineNumberEnd)
109     Записывает в Diagnostic.ErrorLineString значение MoveTemp(NewErrorLineString)
110     Записывает в Diagnostic.ErrorVirtualFilePath значение RemapData.Filename
114 Объявляет — int32 FilenameIndex = Diagnostic.StrippedErrorMessage.Find(GetPreprocessConstants().FilenameSentinel.GetData());
117 Цикл с условием — while (FilenameIndex >= 0)
119   Объявляет — const FString& OriginalMessage = Diagnostic.StrippedErrorMessage;
122   Объявляет — int32 LineNumberStart = FilenameIndex + GetPreprocessConstants().FilenameSentinel.Len();
123   Цикл с условием — while (LineNumberStart < OriginalMessage.Len() && !FChar::IsDigit(OriginalMessage[LineNumberStart]))
125     Операция — ++LineNumberStart
127   Объявляет — int32 LineNumberEnd = LineNumberStart;
128   Объявляет — int32 StrippedLineNum = 0;
129   Цикл с условием — while (LineNumberEnd < OriginalMessage.Len() && FChar::IsDigit(OriginalMessage[LineNumberEnd]))
131     Записывает в StrippedLineNum значение StrippedLineNum * 10 + (OriginalMessage[LineNumberEnd++] - TEXT('0'))
134   Объявляет — FRemapData RemapData = GetRemapData(StrippedLineNum);
138   Если (!RemapData.IsValid())
140     Выходит из ближайшего цикла или switch — break;
145   Объявляет — int32 RemappedLen = OriginalMessage.Len() - GetPreprocessConstants().FilenameSentinel.Len() + RemapData.Filename.Len();
146   Объявляет — FString RemappedMessage;
147   Вызывает RemappedMessage.Reserve(RemappedLen)
148   Вызывает RemappedMessage.AppendChars(OriginalMessage.GetCharArray().GetData(), FilenameIndex)
149   Вызывает RemappedMessage.Append(RemapData.Filename)
150   Объявляет — int32 SeparatorStart = FilenameIndex + GetPreprocessConstants().FilenameSentinel.Len();
151   Вызывает RemappedMessage.Append(OriginalMessage.GetCharArray().GetData() + SeparatorStart, LineNumberStart - SeparatorStart)
152   Вызывает RemappedMessage.AppendInt(RemapData.LineNumber)
153   Вызывает RemappedMessage.Append(OriginalMessage.GetCharArray().GetData() + LineNumberEnd, OriginalMessage.Len() - LineNumberEnd)
155   Записывает в Diagnostic.StrippedErrorMessage значение MoveTemp(RemappedMessage)
156   Записывает в FilenameIndex значение Diagnostic.StrippedErrorMessage.Find(GetPreprocessConstants().FilenameSentinel.GetData())
```

<a id="sym-1522645"></a>

## FShaderDiagnosticRemapper::AddSourceBlock

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 160 · function

```
void FShaderDiagnosticRemapper::AddSourceBlock(int32 OriginalLineNum,int32 StrippedLineNum,FString && OriginalPath)
```

AST · строки 160–185

```
162 Если (Blocks.Num() && Blocks.Last().StrippedLineNum == StrippedLineNum)
167   Записывает в Blocks.Last().OriginalLineNum значение OriginalLineNum
169   Записывает в Blocks.Last().OriginalPath значение OriginalPath.IsEmpty() ? Blocks.Last().OriginalPath : MoveTemp(OriginalPath)
171 Иначе
174   Вызывает check(Blocks.Num() == 0 || Blocks.Last().StrippedLineNum < StrippedLineNum)
180   Если (!OriginalPath.IsEmpty() || Blocks.Num() > 0)
182     Вызывает Blocks.Add(FSourceBlock{ StrippedLineNum, OriginalLineNum, OriginalPath.IsEmpty() ? Blocks.Last().OriginalPath : MoveTemp(OriginalPath) })
```

<a id="sym-1522646"></a>

## FShaderDiagnosticRemapper::AddStrippedLine

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 187 · function

```
void FShaderDiagnosticRemapper::AddStrippedLine(int32 StrippedLineNum,int32 Offset)
```

AST · строки 187–191

```
189 Вызывает check(StrippedLineOffsets.Num() == (StrippedLineNum - 1))
190 Вызывает StrippedLineOffsets.Add(Offset)
```

<a id="sym-1522647"></a>

## FShaderDiagnosticRemapper::Shrink

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 193 · function

```
void FShaderDiagnosticRemapper::Shrink()
```

AST · строки 193–197

```
195 Вызывает Blocks.Shrink()
196 Вызывает StrippedLineOffsets.Shrink()
```

<a id="sym-1522648"></a>

## FShaderDiagnosticRemapper::GetRemapData

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 199 · function

```
FShaderDiagnosticRemapper::FRemapData FShaderDiagnosticRemapper::GetRemapData(int32 StrippedLineNum) const
```

AST · строки 199–229

```
201 Если (StrippedLineNum >= 1 && StrippedLineNum <= StrippedLineOffsets.Num())
206   Объявляет — int32 FoundIndex = Algo::UpperBoundBy(Blocks, StrippedLineNum, [](const FSourceBlock& Block) { return Block.StrippedLineNum; }) - 1;
210   Вызывает check(FoundIndex >= 0)
212   Объявляет — const FSourceBlock& FoundBlock = Blocks[FoundIndex];
217   Вызывает checkf(!FoundBlock.OriginalPath.IsEmpty(), TEXT("Unexpected compile error/warning found in system-generated code"))
220   Возвращает FRemapData{ FoundBlock.OriginalPath, FoundBlock.OriginalLineNum + StrippedLineOffsets[StrippedLineNum - 1] }
222 Иначе
226   Объявляет — static FString InvalidPath;
227   Возвращает FRemapData{ InvalidPath }
```

<a id="sym-1522649"></a>

## FShaderDiagnosticRemapper::GetRemapData::__anon63accbdd0102

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 206 · function

```
FShaderDiagnosticRemapper::GetRemapData::__anon63accbdd0102(const FSourceBlock& Block)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — []
206 Возвращает Block.StrippedLineNum
```

<a id="sym-1522650"></a>

## IsEndOfTheLine

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 231 · function

```
bool IsEndOfTheLine(FShaderSource::CharType C)
```

AST · строки 231–234

```
233 Возвращает C == '\r' || C == '\n'
```

<a id="sym-1522651"></a>

## StripNeedsHandling

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 236 · function

```
bool StripNeedsHandling(FShaderSource::CharType C)
```

AST · строки 236–239

```
238 Возвращает IsEndOfTheLine(C) || C == '/' || C == '#' || C == 0
```

<a id="sym-1522652"></a>

## SkipNewLine

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 241 · function

```
void SkipNewLine(const FShaderSource::CharType * & Current,const FShaderSource::CharType * End)
```

AST · строки 241–246

```
243 Объявляет — FShaderSource::CharType First = Current < End ? Current[0] : 0;
244 Объявляет — FShaderSource::CharType Second = Current + 1 < End ? Current[1] : 0;
245 Обновляет Current операцией += с ((First + Second) == '\r' + '\n') ? 2 : 1
```

<a id="sym-1522653"></a>

## FShaderPreprocessOutput::StripCode

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 248 · function

```
void FShaderPreprocessOutput::StripCode(bool bCopyOriginalPreprocessdSource)
```

AST · строки 248–384

```
251 Объявляет — FShaderSource PreprocessedSourceStripped(GetPreprocessConstants().StrippedCodeHeader, PreprocessedSource.Len());
252 Объявляет — FShaderSource::CharType* OutStrippedData = PreprocessedSourceStripped.GetData();
253 Объявляет — FShaderSource::CharType* OutStripped = OutStrippedData + GetPreprocessConstants().StrippedCodeHeader.Len();
255 Объявляет — const FShaderSource::CharType* Begin = PreprocessedSource.GetData(), * Current = Begin;
256 Объявляет — const FShaderSource::CharType* End = Current + PreprocessedSource.Len();
257 Объявляет — int32 CurrentBlockUnstrippedLineOffset = 0;
258 Объявляет — int32 CurrentStrippedLineNum = 1;
259 Цикл с условием — while (Current < End && *Current)
261   Цикл с условием — while (!StripNeedsHandling(*Current))
263     Записывает в *OutStripped++ значение *Current++
266   Если (IsEndOfTheLine(*Current))
270     Если (!IsEndOfTheLine(*(OutStripped - 1)))
274       Вызывает Remapper.AddStrippedLine(CurrentStrippedLineNum, CurrentBlockUnstrippedLineOffset)
277       Записывает в *OutStripped++ значение '\n'
278       Операция — CurrentStrippedLineNum++
280     Операция — CurrentBlockUnstrippedLineOffset++
281     Вызывает SkipNewLine(Current, End)
283   Иначе
283     Если (Current[0] == '/')
285       Если (Current[1] == '/')
287         Цикл с условием — while (!IsEndOfTheLine(*Current) && Current < End)
289           Операция — ++Current
292       Иначе
292         Если (Current[1] == '*')
294           Обновляет Current операцией += с 2
295           Цикл с условием — while (Current < End && !(Current[0] == '*' && Current[1] == '/'))
297             Операция — ++Current
299           Обновляет Current операцией += с 2
301         Иначе
303           Записывает в *OutStripped++ значение *Current++
306     Иначе
306       Если (Current[0] == '#')
308         Если (Current + 4 < End && Current[1] == 'l' && Current[2] == 'i' && Current[3] == 'n' && Current[4] == 'e')
314           Обновляет Current операцией += с 4
317           Цикл с условием — while (!FChar::IsDigit(*Current) && Current < End)
319             Операция — ++Current
321           Объявляет — int32 DirectiveLineNumber = 0;
322           Цикл с условием — while (FChar::IsDigit(*Current) && Current < End)
324             Записывает в DirectiveLineNumber значение 10 * DirectiveLineNumber + (*Current - '0')
325             Операция — ++Current
329           Цикл с условием — while (*Current != '\"' && Current < End && !IsEndOfTheLine(*Current))
331             Операция — ++Current
334           Если (*Current == '\"')
336             Операция — ++Current
338             Объявляет — const FShaderSource::CharType* DirectiveFileNameStart = Current;
339             Объявляет — int32 DirectiveFileNameLen = 0;
342             Цикл с условием — while (*Current != '\"' && Current < End)
344               Операция — ++DirectiveFileNameLen
345               Операция — ++Current
348             Объявляет — FString DirectiveFileName = FString::ConstructFromPtrSize(DirectiveFileNameStart, DirectiveFileNameLen);
353             Цикл с условием — while (!IsEndOfTheLine(*Current) && Current < End)
355               Операция — ++Current
357             Вызывает Remapper.AddSourceBlock(DirectiveLineNumber, CurrentStrippedLineNum, MoveTemp(DirectiveFileName))
359           Иначе
362             Вызывает Remapper.AddSourceBlock(DirectiveLineNumber, CurrentStrippedLineNum)
364           Вызывает SkipNewLine(Current, End)
366           Записывает в CurrentBlockUnstrippedLineOffset значение 0
368         Иначе
370           Записывает в *OutStripped++ значение *Current++
374 Вызывает check(OutStripped <= OutStrippedData + PreprocessedSourceStripped.Len())
376 Вызывает PreprocessedSourceStripped.ShrinkToLen((int32)(OutStripped - OutStrippedData))
377 Вызывает Remapper.Shrink()
379 Если (bCopyOriginalPreprocessdSource)
381   Записывает в OriginalPreprocessedSource значение MoveTemp(PreprocessedSource)
383 Записывает в PreprocessedSource значение MoveTemp(PreprocessedSourceStripped)
```

<a id="sym-1522654"></a>

## FShaderPreprocessOutput::RemapErrors

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 386 · function

```
void FShaderPreprocessOutput::RemapErrors(FShaderCompilerOutput & Output) const
```

AST · строки 386–392

```
388 Перебор — for (FShaderCompilerError& Error : Output.Errors)
390   Вызывает Remapper.Remap(Error)
```

<a id="sym-1522655"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderPreprocessTypes.cpp, строка 394 · function

```
FArchive & operator <<(FArchive & Ar,FShaderPreprocessOutput & PreprocessOutput)
```

Границы Ctags · строки 394–403

```
396 Операция — Ar << PreprocessOutput.bSucceeded
397 Операция — Ar << PreprocessOutput.bIsSecondary
398 Операция — Ar << PreprocessOutput.Errors
399 Операция — Ar << PreprocessOutput.PragmaDirectives
400 Операция — Ar << PreprocessOutput.PreprocessedSource
401 Операция — Ar << PreprocessOutput.ShaderDiagnosticDatas
402 Возвращает Ar
```

<a id="sym-1522656"></a>

## GetShaderCompressionFormat

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 37 · function

```
FName GetShaderCompressionFormat()
```

AST · строки 37–43

```
42 Возвращает NAME_Oodle
```

<a id="sym-1522657"></a>

## GetShaderCompressionOodleSettings

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 45 · function

```
void GetShaderCompressionOodleSettings(FOodleDataCompression::ECompressor & OutCompressor,FOodleDataCompression::ECompressionLevel & OutLevel,const FName & ShaderFormat)
```

AST · строки 45–63

```
48 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
50   Объявляет — static const IConsoleVariable* CVarSkipCompression = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Shaders.SkipCompression"));
51   Объявляет — static bool bSkipCompression = (CVarSkipCompression && CVarSkipCompression->GetInt() != 0);
52   Если (UNLIKELY(bSkipCompression))
54     Записывает в OutCompressor значение FOodleDataCompression::ECompressor::Selkie
55     Записывает в OutLevel значение FOodleDataCompression::ECompressionLevel::None
56     Завершает вызов без значения
61 Записывает в OutCompressor значение FOodleDataCompression::ECompressor::Mermaid
62 Записывает в OutLevel значение FOodleDataCompression::ECompressionLevel::Normal
```

<a id="sym-1522658"></a>

## FShaderMapResource::ArePlatformsCompatible

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 65 · function

```
bool FShaderMapResource::ArePlatformsCompatible(EShaderPlatform CurrentPlatform,EShaderPlatform TargetPlatform)
```

AST с фрагментами · строки 65–93

```
67 Объявляет — bool bFeatureLevelCompatible = CurrentPlatform == TargetPlatform;
69 Если (!bFeatureLevelCompatible && IsPCPlatform(CurrentPlatform) && IsPCPlatform(TargetPlatform))
71   Записывает в bFeatureLevelCompatible значение GetMaxSupportedFeatureLevel(CurrentPlatform) >= GetMaxSupportedFeatureLevel(TargetPlatform)
73   Объявляет — bool const bIsTargetD3D = IsD3DPlatform(TargetPlatform);
75   Объявляет — bool const bIsCurrentPlatformD3D = IsD3DPlatform(CurrentPlatform);
78   Объявляет — bool const bIsCurrentMetal = IsMetalPlatform(CurrentPlatform);
79   Объявляет — bool const bIsTargetMetal = IsMetalPlatform(TargetPlatform);
80   Объявляет — bool const bIsMetalCompatible = (bIsCurrentMetal == bIsTargetMetal)
81   Ветка препроцессора — #if !WITH_EDITOR // Static analysis doesn't like (|| WITH_EDITOR)
82     Фрагмент с неоднозначным синтаксисом — && (!IsMetalPlatform(CurrentPlatform) || (CurrentPlatform == TargetPlatform))
84   Операция — ;
86   Объявляет — bool const bIsCurrentOpenGL = IsOpenGLPlatform(CurrentPlatform);
87   Объявляет — bool const bIsTargetOpenGL = IsOpenGLPlatform(TargetPlatform);
89   Записывает в bFeatureLevelCompatible значение bFeatureLevelCompatible && (bIsCurrentPlatformD3D == bIsTargetD3D && bIsMetalCompatible && bIsCurrentOpenGL == bIsTargetOpenGL)
92 Возвращает bFeatureLevelCompatible
```

<a id="sym-1522659"></a>

## FRayTracingShaderLibrary::AddShader

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 99 · function

```
uint32 FRayTracingShaderLibrary::AddShader(EShaderPlatform ShaderPlatform,FRHIRayTracingShader * Shader)
```

AST · строки 99–116

```
101 Объявляет — const int32 PayloadIndex = FMath::CountTrailingZeros(Shader->RayTracingPayloadType);
102 Объявляет — FScopeLock Lock(&CS);
104 Объявляет — FShaderLibrary& ShaderLibrary = ShadersPerPlatform.FindOrAdd(ShaderPlatform);
105 Если (ShaderLibrary.UnusedIndicies[PayloadIndex].Num() != 0)
107   Объявляет — uint32 Index = ShaderLibrary.UnusedIndicies[PayloadIndex].Pop(EAllowShrinking::No);
108   Вызывает checkSlow(ShaderLibrary.Shaders[PayloadIndex][Index] == nullptr)
109   Записывает в ShaderLibrary.Shaders[PayloadIndex][Index] значение Shader
110   Возвращает Index
112 Иначе
114   Возвращает ShaderLibrary.Shaders[PayloadIndex].Add(Shader)
```

<a id="sym-1522660"></a>

## FRayTracingShaderLibrary::RemoveShader

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 118 · function

```
void FRayTracingShaderLibrary::RemoveShader(EShaderPlatform ShaderPlatform,uint32 Index,FRHIRayTracingShader * Shader)
```

AST · строки 118–131

```
120 Если (Index != ~0u)
122   Объявляет — const int32 PayloadIndex = FMath::CountTrailingZeros(Shader->RayTracingPayloadType);
124   Объявляет — FScopeLock Lock(&CS);
125   Объявляет — FShaderLibrary* ShaderLibrary = ShadersPerPlatform.Find(ShaderPlatform);
126   Вызывает check(ShaderLibrary)
127   Вызывает checkSlow(ShaderLibrary->Shaders[PayloadIndex][Index] == Shader)
128   Вызывает ShaderLibrary->UnusedIndicies[PayloadIndex].Push(Index)
129   Записывает в ShaderLibrary->Shaders[PayloadIndex][Index] значение nullptr
```

<a id="sym-1522661"></a>

## FRayTracingShaderLibrary::GetShaders

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 133 · function

```
void FRayTracingShaderLibrary::GetShaders(EShaderPlatform ShaderPlatform,TArray<FRHIRayTracingShader * > & OutShaders,FRHIRayTracingShader * DefaultShader)
```

AST · строки 133–150

```
135 Объявляет — const int32 PayloadIndex = FMath::CountTrailingZeros(DefaultShader->RayTracingPayloadType);
136 Объявляет — const int32 BaseOutIndex = OutShaders.Num();
138 Объявляет — FScopeLock Lock(&CS);
140 Объявляет — FShaderLibrary* ShaderLibrary = ShadersPerPlatform.Find(ShaderPlatform);
141 Если (ShaderLibrary)
143   Вызывает OutShaders.Append(ShaderLibrary->Shaders[PayloadIndex])
145   Перебор — for (uint32 Index : ShaderLibrary->UnusedIndicies[PayloadIndex])
147     Записывает в OutShaders[BaseOutIndex + Index] значение DefaultShader
```

<a id="sym-1522662"></a>

## FShaderMapResource::GetRayTracingHitGroupLibrary

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 166 · function

```
void FShaderMapResource::GetRayTracingHitGroupLibrary(EShaderPlatform ShaderPlatform,TArray<FRHIRayTracingShader * > & RayTracingShaders,FRHIRayTracingShader * DefaultShader)
```

Передаёт управление GlobalRayTracingHitGroupLibrary.GetShaders с аргументами ShaderPlatform, RayTracingShaders, DefaultShader. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает GlobalRayTracingHitGroupLibrary.GetShaders(ShaderPlatform, RayTracingShaders, DefaultShader)
```

<a id="sym-1522663"></a>

## FShaderMapResource::GetRayTracingCallableShaderLibrary

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 171 · function

```
void FShaderMapResource::GetRayTracingCallableShaderLibrary(EShaderPlatform ShaderPlatform,TArray<FRHIRayTracingShader * > & RayTracingCallableShaders,FRHIRayTracingShader * DefaultShader)
```

Передаёт управление GlobalRayTracingCallableShaderLibrary.GetShaders с аргументами ShaderPlatform, RayTracingCallableShaders, DefaultShader. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает GlobalRayTracingCallableShaderLibrary.GetShaders(ShaderPlatform, RayTracingCallableShaders, DefaultShader)
```

<a id="sym-1522664"></a>

## FShaderMapResource::GetRayTracingMissShaderLibrary

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 176 · function

```
void FShaderMapResource::GetRayTracingMissShaderLibrary(EShaderPlatform ShaderPlatform,TArray<FRHIRayTracingShader * > & RayTracingMissShaders,FRHIRayTracingShader * DefaultShader)
```

Передаёт управление GlobalRayTracingMissShaderLibrary.GetShaders с аргументами ShaderPlatform, RayTracingMissShaders, DefaultShader. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает GlobalRayTracingMissShaderLibrary.GetShaders(ShaderPlatform, RayTracingMissShaders, DefaultShader)
```

<a id="sym-1522665"></a>

## ApplyResourceStats

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 182 · function

```
void ApplyResourceStats(FShaderMapResourceCode & Resource)
```

AST · строки 182–191

```
184 Ветка препроцессора — #if STATS
185   Вызывает INC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, Resource.GetSizeBytes())
186   Перебор — for (const FShaderCodeResource& Shader : Resource.ShaderCodeResources)
188     Вызывает INC_DWORD_STAT_BY_FName(GetMemoryStatType(Shader.GetFrequency()).GetName(), Shader.GetCodeBuffer().GetSize())
```

<a id="sym-1522666"></a>

## RemoveResourceStats

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 193 · function

```
void RemoveResourceStats(FShaderMapResourceCode & Resource)
```

AST · строки 193–202

```
195 Ветка препроцессора — #if STATS
196   Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, Resource.GetSizeBytes())
197   Перебор — for (const FShaderCodeResource& Shader : Resource.ShaderCodeResources)
199     Вызывает DEC_DWORD_STAT_BY_FName(GetMemoryStatType(Shader.GetFrequency()).GetName(), Shader.GetCodeBuffer().GetSize())
```

<a id="sym-1522667"></a>

## FShaderMapResourceCode::FShaderMapResourceCode

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 204 · function

```
FShaderMapResourceCode::FShaderMapResourceCode(const FShaderMapResourceCode & Other)
```

AST · строки 204–213

```
206 Записывает в ResourceHash значение Other.ResourceHash
207 Записывает в ShaderHashes значение Other.ShaderHashes
208 Записывает в ShaderCodeResources значение Other.ShaderCodeResources
210 Ветка препроцессора — #if WITH_EDITORONLY_DATA
211   Записывает в ShaderEditorOnlyDataEntries значение Other.ShaderEditorOnlyDataEntries
```

<a id="sym-1522668"></a>

## FShaderMapResourceCode::~FShaderMapResourceCode

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 216 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FShaderMapResourceCode::~FShaderMapResourceCode()
```

Передаёт управление RemoveResourceStats с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает RemoveResourceStats(*this)
```

<a id="sym-1522669"></a>

## FShaderMapResourceCode::Finalize

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 222 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FShaderMapResourceCode::Finalize()
```

AST · строки 222–231

```
224 Объявляет — uint64 Combined = 0;
225 Перебор — for (const FShaderHash& Hash : ShaderHashes)
227   Обновляет Combined операцией += с Hash.Hash
229 Записывает в ResourceHash.Hash значение Combined
230 Вызывает ApplyResourceStats(*this)
```

<a id="sym-1522670"></a>

## FShaderMapResourceCode::GetSizeBytes

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 233 · function

```
uint32 FShaderMapResourceCode::GetSizeBytes() const
```

AST · строки 233–242

```
235 Объявляет — uint64 Size = sizeof(*this) + ShaderHashes.GetAllocatedSize() + ShaderCodeResources.GetAllocatedSize();
236 Перебор — for (const FShaderCodeResource& Entry : ShaderCodeResources)
238   Обновляет Size операцией += с Entry.GetCacheBuffer().GetSize()
240 Вызывает check(Size <= TNumericLimits<uint32>::Max())
241 Возвращает static_cast<uint32>(Size)
```

<a id="sym-1522671"></a>

## FShaderMapResourceCode::FindShaderIndex

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 244 · function

```
int32 FShaderMapResourceCode::FindShaderIndex(const FShaderHash & InHash) const
```

Возвращает результат Algo::BinarySearch с аргументами ShaderHashes, InHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает Algo::BinarySearch(ShaderHashes, InHash)
```

<a id="sym-1522672"></a>

## FShaderMapResourceCode::FShaderEditorOnlyDataEntry::ConditionalSetSymbolBuffer

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 250 · function

```
void FShaderMapResourceCode::FShaderEditorOnlyDataEntry::ConditionalSetSymbolBuffer(FCompressedBuffer InSymbols)
```

Границы Ctags · строки 250–259

```
253 Объявляет — const uint64 InSymbolHash = reinterpret_cast<uint64*>(InSymbols.GetRawHash().GetBytes())[0];
254 Если (SymbolBuffer.IsNull() || InSymbolHash < SymbolHash)
256   Записывает в SymbolBuffer значение InSymbols
257   Записывает в SymbolHash значение InSymbolHash
```

<a id="sym-1522673"></a>

## FShaderMapResourceCode::AddShaderCompilerOutput

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 262 · function

```
void FShaderMapResourceCode::AddShaderCompilerOutput(const FShaderCompilerOutput & Output,const FShaderCompileJobKey & Key,FString DebugInfo)
```

AST с фрагментами · строки 262–298

```
264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderMapResourceCode::AddShaderCode)
266 Объявляет — const FShaderHash& InHash = Output.OutputHash;
267 Объявляет — FString DebugName = Key.ToString();
268 Объявляет — uint64 ShaderTypeHash = Key.ShaderType->GetHashedName().GetHash();
269 Объявляет — const int32 Index = Algo::LowerBound(ShaderHashes, InHash);
270 Объявляет — const FShaderCodeResource& CodeResource = Output.GetFinalizedCodeResource();
272 Ветка препроцессора — #if WITH_EDITORONLY_DATA
273   Объявляет — TArray<FGenericShaderStat> ShaderStatsSorted(Output.ShaderStatistics);
274   Вызывает ShaderStatsSorted.StableSort()
277 Если (Index >= ShaderHashes.Num() || ShaderHashes[Index] != InHash)
279   Вызывает ShaderHashes.Insert(InHash, Index)
281   Ветка препроцессора — #if WITH_EDITORONLY_DATA
283     Вызывает AddEditorOnlyData(Index, DebugName, ShaderTypeHash, CodeResource.GetSymbolsBuffer(), MoveTemp(ShaderStatsSorted), DebugInfo)
286   Вызывает ShaderCodeResources.Insert(CodeResource, Index)
288 Ветка препроцессора — #if WITH_EDITORONLY_DATA
289   Операция — else { // Output.Errors contains warnings in the case any exist (no errors since if there were the job would have failed) // We append the warnings and deduplicate other data like DebugInfo for any additional jobs which resulted in the // same bytecode for the sake of determinism in the results saved to DDC. UpdateEditorOnlyData(Index, DebugName, ShaderTypeHash, CodeResource.GetSymbolsBuffer(), DebugInfo)
295   Вызывает ValidateShaderStatisticsEditorOnlyData(Index, ShaderStatsSorted)
296   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1522674"></a>

## FShaderMapResourceCode::AddEditorOnlyData

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 301 · function

```
void FShaderMapResourceCode::AddEditorOnlyData(int32 Index,const FString & DebugName,uint64 ShaderTypeHash,FCompressedBuffer InSymbols,TArray<FGenericShaderStat> && ShaderStatistics,const FString & DebugInfo)
```

AST · строки 301–310

```
303 Объявляет — FShaderEditorOnlyDataEntry& Entry = ShaderEditorOnlyDataEntries.InsertDefaulted_GetRef(Index);
306 Вызывает check(Entry.ShaderStatistics.Num() == 0)
307 Записывает в Entry.ShaderStatistics значение MoveTemp(ShaderStatistics)
309 Вызывает UpdateEditorOnlyData(Index, DebugName, ShaderTypeHash, InSymbols, DebugInfo)
```

<a id="sym-1522675"></a>

## FShaderMapResourceCode::UpdateEditorOnlyData

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 312 · function

```
void FShaderMapResourceCode::UpdateEditorOnlyData(int32 Index,const FString & DebugName,uint64 ShaderTypeHash,FCompressedBuffer InSymbols,const FString & DebugInfo)
```

AST · строки 312–329

```
314 Объявляет — FShaderEditorOnlyDataEntry& Entry = ShaderEditorOnlyDataEntries[Index];
317 Если (!DebugInfo.IsEmpty() && (Entry.DebugInfo.IsEmpty() || (DebugInfo < Entry.DebugInfo)))
319   Записывает в Entry.DebugInfo значение DebugInfo
322 Вызывает Entry.ConditionalSetSymbolBuffer(InSymbols)
324 Объявляет — const int32 HashIndex = Algo::LowerBound(Entry.ShaderTypeHashes, ShaderTypeHash);
325 Если (HashIndex >= Entry.ShaderTypeHashes.Num() || Entry.ShaderTypeHashes[HashIndex] != ShaderTypeHash)
327   Вызывает Entry.ShaderTypeHashes.Insert(ShaderTypeHash, HashIndex)
```

<a id="sym-1522676"></a>

## FShaderMapResourceCode::ValidateShaderStatisticsEditorOnlyData

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 331 · function

```
void FShaderMapResourceCode::ValidateShaderStatisticsEditorOnlyData(int32 Index,const TArray<FGenericShaderStat> & ShaderStatistics)
```

AST · строки 331–363

```
333 Вызывает check(ShaderEditorOnlyDataEntries.IsValidIndex(Index))
334 Объявляет — FShaderEditorOnlyDataEntry& Entry = ShaderEditorOnlyDataEntries[Index];
336 Объявляет — auto PrintMismatchWarning = [](FShaderEditorOnlyDataEntry& Entry, const TArray<FGenericShaderStat>& ShaderStatistics) { TStringBuilder<512> WarningMessage; WarningMessage << TEXT("Non-determinism detected in shader statistics; existing entry contains:\n"); WarningMessage.Join(Entry.ShaderStatistics, TEXT(", ")); WarningMessage << TEXT("\nNew entry contains:\n"); WarningMessage.Join(ShaderStatistics, TEXT(", ")); WarningMessage << TEXT("\nShader statistics are assumed to be a property of the bytecode and so must match when bytecode matches."); UE_LOGF(LogShaders, Warning, "%ls", WarningMessage.ToString()); };
347 Если (Entry.ShaderStatistics.Num() != ShaderStatistics.Num())
349   Вызывает PrintMismatchWarning(Entry, ShaderStatistics)
350   Завершает вызов без значения
353 Цикл — for (int i = 0; i < ShaderStatistics.Num(); ++i)
355   Объявляет — const FGenericShaderStat& StatA = Entry.ShaderStatistics[i];
356   Объявляет — const FGenericShaderStat& StatB = ShaderStatistics[i];
357   Если (!(StatA == StatB))
359     Вызывает PrintMismatchWarning(Entry, ShaderStatistics)
360     Завершает вызов без значения
```

<a id="sym-1522677"></a>

## FShaderMapResourceCode::ValidateShaderStatisticsEditorOnlyData::__anon47adb08a0102

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 337 · function

```
FShaderMapResourceCode::ValidateShaderStatisticsEditorOnlyData::__anon47adb08a0102(FShaderEditorOnlyDataEntry& Entry, const TArray<FGenericShaderStat>& ShaderStatistics)
```

Лямбда AST · строки 337–345

```
336 Захват лямбды — []
338 Объявляет — TStringBuilder<512> WarningMessage;
339 Операция — WarningMessage << TEXT("Non-determinism detected in shader statistics; existing entry contains:\n")
340 Вызывает WarningMessage.Join(Entry.ShaderStatistics, TEXT(", "))
341 Операция — WarningMessage << TEXT("\nNew entry contains:\n")
342 Вызывает WarningMessage.Join(ShaderStatistics, TEXT(", "))
343 Операция — WarningMessage << TEXT("\nShader statistics are assumed to be a property of the bytecode and so must match when bytecode matches.")
344 Вызывает UE_LOGF(LogShaders, Warning, "%ls", WarningMessage.ToString())
```

<a id="sym-1522678"></a>

## FShaderMapResourceCode::ToString

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 367 · function

```
void FShaderMapResourceCode::ToString(FStringBuilderBase & OutString) const
```

AST · строки 367–376

```
369 Вызывает OutString.Appendf(TEXT("Shaders: Num=%d\n"), ShaderHashes.Num())
370 Цикл — for (int32 i = 0; i < ShaderHashes.Num(); ++i)
372   Объявляет — const FShaderCodeResource& Res = ShaderCodeResources[i];
373   Вызывает OutString.Appendf(TEXT("    [%d]: { Hash: %s, Freq: %s, Size: %llu, UncompressedSize: %d }\n"), i, *ShaderHashes[i].ToString(), GetShaderFrequencyString(Res.GetFrequency()), Res.GetCodeBuffer().GetSize(), Res.GetUncompressedSize())
```

<a id="sym-1522679"></a>

## FShaderMapResourceCode::Serialize

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 378 · function

```
void FShaderMapResourceCode::Serialize(FShaderSerializeContext & Ctx)
```

AST · строки 378–420

```
380 Объявляет — FArchive& Ar = Ctx.GetMainArchive();
381 Операция — Ar << ResourceHash
382 Операция — Ar << ShaderHashes
383 Если (!Ctx.EnableCustomCodeSerialize())
385   Операция — Ar << ShaderCodeResources
387 Иначе
389   Если (Ar.IsLoading())
391     Вызывает ShaderCodeResources.SetNum(ShaderHashes.Num())
394   Вызывает Ctx.ReserveCode(ShaderCodeResources.Num())
396   Цикл — for (int32 CodeIndex = 0; CodeIndex < ShaderCodeResources.Num(); ++CodeIndex)
398     Вызывает Ctx.SerializeCode(ShaderCodeResources[CodeIndex], CodeIndex)
401 Вызывает check(ShaderCodeResources.Num() == ShaderHashes.Num())
402 Ветка препроцессора — #if WITH_EDITORONLY_DATA
403   Объявляет — const bool bSerializeEditorOnlyData = !Ctx.bLoadingCooked && (!Ar.IsCooking() || Ar.CookingTarget()->HasEditorOnlyData());
404   Если (bSerializeEditorOnlyData)
406     Операция — Ar << ShaderEditorOnlyDataEntries
407     Если (Ar.IsLoading())
412       Цикл — for (int32 CodeIndex = 0; CodeIndex < ShaderCodeResources.Num(); ++CodeIndex)
414         Вызывает ShaderEditorOnlyDataEntries[CodeIndex].ConditionalSetSymbolBuffer(ShaderCodeResources[CodeIndex].GetSymbolsBuffer())
419 Вызывает ApplyResourceStats(*this)
```

<a id="sym-1522680"></a>

## FShaderMapResourceCode::NotifyShadersCompiled

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 423 · function

```
void FShaderMapResourceCode::NotifyShadersCompiled(FName FormatName)
```

AST · строки 423–439

```
425 Ветка препроцессора — #if WITH_ENGINE
428   Если (ShaderEditorOnlyDataEntries.Num())
430     Если (const IShaderFormat* ShaderFormat = GetTargetPlatformManagerRef().FindShaderFormat(FormatName))
432       Перебор — for (const FShaderEditorOnlyDataEntry& Entry : ShaderEditorOnlyDataEntries)
434         Вызывает ShaderFormat->NotifyShaderCompiled(Entry.SymbolBuffer, FormatName, Entry.DebugInfo)
```

<a id="sym-1522681"></a>

## FShaderMapResource::FShaderMapResource

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 442 · function

```
FShaderMapResource::FShaderMapResource(EShaderPlatform InPlatform,int32 NumShaders)
```

AST · строки 442–456

```
443 Инициализирует — : NumRHIShaders(static_cast<uint32>(NumShaders)) , bAtLeastOneRHIShaderCreated(0) , Platform(InPlatform) , NumRefs(0)
448 Записывает в RHIShaders значение MakeUnique<std::atomic<FRHIShader*>[]>(NumRHIShaders)
449 Ветка препроцессора — #if RHI_RAYTRACING
450   Если (GRHISupportsRayTracing && GRHISupportsRayTracingShaders)
452     Вызывает RayTracingLibraryIndices.AddUninitialized(NumShaders)
453     Вызывает FMemory::Memset(RayTracingLibraryIndices.GetData(), 0xff, NumShaders * RayTracingLibraryIndices.GetTypeSize())
```

<a id="sym-1522682"></a>

## FShaderMapResource::~FShaderMapResource

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 458 · function

```
FShaderMapResource::~FShaderMapResource()
```

AST · строки 458–462

```
460 Вызывает ReleaseShaders()
461 Вызывает check(NumRefs.load(std::memory_order_relaxed) == 0)
```

<a id="sym-1522683"></a>

## FShaderMapResource::AddRef

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 464 · function

```
void FShaderMapResource::AddRef()
```

Передаёт управление NumRefs.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает NumRefs.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1522684"></a>

## FShaderMapResource::GetShaderSizeBytes

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 469 · function

```
uint32 FShaderMapResource::GetShaderSizeBytes(int32 ShaderIndex) const
```

AST · строки 469–473

```
472 Возвращает 0
```

<a id="sym-1522685"></a>

## FShaderMapResource::Release

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 475 · function

```
void FShaderMapResource::Release()
```

AST · строки 475–488

```
477 Вызывает check(NumRefs.load(std::memory_order_relaxed) > 0)
478 Если (NumRefs.fetch_sub(1, std::memory_order_release) - 1 == 0 && TryRelease())
481   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
483   Вызывает BeginReleaseResource(this)
484   Вызывает BeginCleanup(this)
486   Вызывает DEC_DWORD_STAT_BY(STAT_Shaders_ShaderResourceMemory, GetSizeBytes())
```

<a id="sym-1522686"></a>

## FShaderMapResource::ReleaseShaders

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 490 · function

```
void FShaderMapResource::ReleaseShaders()
```

AST · строки 490–528

```
494 Объявляет — FScopeLock ScopeLock(&RHIShadersCreationGuard);
496 Если (bAtLeastOneRHIShaderCreated)
498   Объявляет — int NumReleaseShaders = 0;
500   Цикл — for (uint32 Idx = 0; Idx < NumRHIShaders; ++Idx)
502     Если (FRHIShader* Shader = ExchangeShader(Idx, nullptr))
504       Вызывает Shader->Release()
505       Операция — NumReleaseShaders++
506       Вызывает DEC_DWORD_STAT(STAT_Shaders_NumShadersCreated)
510   Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
511     Объявляет — TCsvPersistentCustomStat<int>* CsvStatNumShadersCreated = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersCreated"), CSV_CATEGORY_INDEX(Shaders));
512     Вызывает CsvStatNumShadersCreated->Sub(NumReleaseShaders)
516   Вызывает DEC_DWORD_STAT(STAT_Shaders_NumShaderMapsUsedForRendering)
518   Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
519     Если (CsvStatNumShaderMapsUsedForRendering == nullptr)
521       Записывает в CsvStatNumShaderMapsUsedForRendering значение FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShaderMapsUsedForRendering"), CSV_CATEGORY_INDEX(Shaders))
523     Вызывает CsvStatNumShaderMapsUsedForRendering->Sub(1)
526   Записывает в bAtLeastOneRHIShaderCreated значение false
```

<a id="sym-1522687"></a>

## FShaderMapResource::ReleaseRHI

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 531 · function

```
void FShaderMapResource::ReleaseRHI()
```

AST · строки 531–564

```
533 Ветка препроцессора — #if RHI_RAYTRACING
534   Если (GRHISupportsRayTracing && GRHISupportsRayTracingShaders)
536     Вызывает check(NumRHIShaders == static_cast<uint32>(RayTracingLibraryIndices.Num()))
538     Цикл — for (uint32 Idx = 0; Idx < NumRHIShaders; ++Idx)
540       Если (FRHIShader* Shader = RHIShaders[Idx].load(std::memory_order_acquire))
542         Объявляет — int32 IndexInLibrary = RayTracingLibraryIndices[Idx];
543         Выбор ветви — switch (Shader->GetFrequency())
545           Ветка SF_RayHitGroup
546             Вызывает GlobalRayTracingHitGroupLibrary.RemoveShader(Platform, IndexInLibrary, static_cast<FRHIRayTracingShader*>(Shader))
547             Выходит из ближайшего цикла или switch — break;
548           Ветка SF_RayCallable
549             Вызывает GlobalRayTracingCallableShaderLibrary.RemoveShader(Platform, IndexInLibrary, static_cast<FRHIRayTracingShader*>(Shader))
550             Выходит из ближайшего цикла или switch — break;
551           Ветка SF_RayMiss
552             Вызывает GlobalRayTracingMissShaderLibrary.RemoveShader(Platform, IndexInLibrary, static_cast<FRHIRayTracingShader*>(Shader))
553             Выходит из ближайшего цикла или switch — break;
554           Ветка default
555             Выходит из ближайшего цикла или switch — break;
560   Вызывает RayTracingLibraryIndices.Empty()
563 Вызывает ReleaseShaders()
```

<a id="sym-1522688"></a>

## FShaderMapResource::BeginCreateAllShaders

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 566 · function

```
void FShaderMapResource::BeginCreateAllShaders()
```

AST · строки 566–577

```
568 Объявляет — FShaderMapResource* Resource = this;
569 Вызывает ENQUEUE_RENDER_COMMAND(InitCommand)( [Resource](FRHICommandListImmediate& RHICmdList) { for (int32 ShaderIndex = 0; ShaderIndex < Resource->GetNumShaders(); ++ShaderIndex) { Resource->GetShader(ShaderIndex, true /*bRequired*/); } })
```

<a id="sym-1522689"></a>

## FShaderMapResource::BeginCreateAllShaders::__anon47adb08a0202

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 571 · function

```
FShaderMapResource::BeginCreateAllShaders::__anon47adb08a0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 571–576

```
570 Захват лямбды — [Resource]
572 Цикл — for (int32 ShaderIndex = 0; ShaderIndex < Resource->GetNumShaders(); ++ShaderIndex)
574   Вызывает Resource->GetShader(ShaderIndex, true /*bRequired*/)
```

<a id="sym-1522690"></a>

## FShaderMapResource::CreateShaderOrCrash

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 579 · function

```
FRHIShader * FShaderMapResource::CreateShaderOrCrash(int32 ShaderIndex,bool bRequired)
```

AST · строки 579–657

```
581 Объявляет — FRHIShader* Shader = nullptr;
584 Объявляет — FRHIShader* CreatedShader = CreateRHIShaderOrCrash(ShaderIndex, bRequired);
585 Если (CreatedShader == nullptr)
587   Вызывает check(!bRequired)
588   Возвращает nullptr
594 Объявляет — FScopeLock ScopeLock(&RHIShadersCreationGuard);
596 Записывает в Shader значение RHIShaders[ShaderIndex].load(std::memory_order_relaxed)
597 Если (UNLIKELY(Shader == nullptr))
599   Записывает в Shader значение CreatedShader
600   Записывает в CreatedShader значение nullptr
602   Если (!bAtLeastOneRHIShaderCreated)
604     Вызывает INC_DWORD_STAT(STAT_Shaders_NumShaderMapsUsedForRendering)
606     Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
607       Если (CsvStatNumShaderMapsUsedForRendering == nullptr)
609         Записывает в CsvStatNumShaderMapsUsedForRendering значение FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShaderMapsUsedForRendering"), CSV_CATEGORY_INDEX(Shaders))
611       Вызывает CsvStatNumShaderMapsUsedForRendering->Add(1)
613     Записывает в bAtLeastOneRHIShaderCreated значение 1
616   Ветка препроцессора — #if RHI_RAYTRACING
618     Объявляет — EShaderFrequency Frequency = Shader->GetFrequency();
619     Если (LIKELY(GRHISupportsRayTracing && GRHISupportsRayTracingShaders))
621       Выбор ветви — switch (Frequency)
623         Ветка SF_RayHitGroup
624           Записывает в RayTracingLibraryIndices[ShaderIndex] значение GlobalRayTracingHitGroupLibrary.AddShader(Platform, static_cast<FRHIRayTracingShader*>(Shader))
625           Выходит из ближайшего цикла или switch — break;
626         Ветка SF_RayCallable
627           Записывает в RayTracingLibraryIndices[ShaderIndex] значение GlobalRayTracingCallableShaderLibrary.AddShader(Platform, static_cast<FRHIRayTracingShader*>(Shader))
628           Выходит из ближайшего цикла или switch — break;
629         Ветка SF_RayMiss
630           Записывает в RayTracingLibraryIndices[ShaderIndex] значение GlobalRayTracingMissShaderLibrary.AddShader(Platform, static_cast<FRHIRayTracingShader*>(Shader))
631           Выходит из ближайшего цикла или switch — break;
632         Ветка SF_RayGen
634           Выходит из ближайшего цикла или switch — break;
635         Ветка default
636           Выходит из ближайшего цикла или switch — break;
641   Вызывает RHIShaders[ShaderIndex].store(Shader, std::memory_order_release)
645   Вызывает ReleasePreloadedShaderCode(ShaderIndex)
649 Если (LIKELY(CreatedShader))
652   Вызывает checkSlow(Shader != nullptr)
653   Вызывает CreatedShader->Release()
656 Возвращает Shader
```

<a id="sym-1522691"></a>

## FShaderMapResource_InlineCode::GetShaderHash

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 659 · function

```
FShaderHash FShaderMapResource_InlineCode::GetShaderHash(int32 ShaderIndex)
```

Возвращает результат индексирования Code->ShaderHashes значением ShaderIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Code->ShaderHashes.

AST · строки 659–662

```
661 Возвращает Code->ShaderHashes[ShaderIndex]
```

<a id="sym-1522692"></a>

## FShaderMapResource_InlineCode::CreateRHIShaderOrCrash

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 664 · function

```
FRHIShader * FShaderMapResource_InlineCode::CreateRHIShaderOrCrash(int32 ShaderIndex,bool bRequired)
```

AST · строки 664–740

```
666 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderMapResource_InlineCode::CreateRHIShaderOrCrash)
669 Если (!ArePlatformsCompatible(GMaxRHIShaderPlatform, GetPlatform()))
671   Вызывает UE_LOGF(LogShaders, Fatal, "FShaderMapResource_InlineCode::InitRHI got platform %ls but it is not compatible with %ls", *LegacyShaderPlatformToShaderFormat(GetPlatform()).ToString(), *LegacyShaderPlatformToShaderFormat(GMaxRHIShaderPlatform).ToString())
674   Возвращает nullptr
677 Объявляет — FMemStackBase& MemStack = FMemStack::Get();
678 Объявляет — const FShaderCodeResource& ShaderCodeResource = Code->ShaderCodeResources[ShaderIndex];
679 Объявляет — FSharedBuffer ShaderCode = ShaderCodeResource.GetCodeBuffer();
680 Объявляет — TConstArrayView<uint8> ShaderCodeView = ShaderCodeResource.GetCodeView();
682 Объявляет — FMemMark Mark(MemStack);
683 Объявляет — int32 UncompressedSize = ShaderCodeResource.GetUncompressedSize();
684 Если (ShaderCode.GetSize() != UncompressedSize)
686   Объявляет — void* UncompressedCode = MemStack.Alloc(UncompressedSize, 16);
687   Объявляет — bool bSucceed = FCompression::UncompressMemory(GetShaderCompressionFormat(), UncompressedCode, UncompressedSize, ShaderCode.GetData(), ShaderCode.GetSize());
688   Вызывает check(bSucceed)
689   Записывает в ShaderCodeView значение MakeArrayView(reinterpret_cast<const uint8*>(UncompressedCode), UncompressedSize)
692 Объявляет — FRHICreateShaderDesc CreateShaderDesc = FRHICreateShaderDesc(ShaderCodeView);
693 Объявляет — const EShaderFrequency Frequency = ShaderCodeResource.GetFrequency();
695 Объявляет — TRefCountPtr<FRHIShader> RHIShader;
696 Выбор ветви — switch (Frequency)
698   Ветка SF_Vertex
698     Записывает в RHIShader значение RHICreateVertexShader(CreateShaderDesc)
698     Выходит из ближайшего цикла или switch — break;
699   Ветка SF_Mesh
699     Записывает в RHIShader значение RHICreateMeshShader(CreateShaderDesc)
699     Выходит из ближайшего цикла или switch — break;
700   Ветка SF_Amplification
700     Записывает в RHIShader значение RHICreateAmplificationShader(CreateShaderDesc)
700     Выходит из ближайшего цикла или switch — break;
701   Ветка SF_Pixel
701     Записывает в RHIShader значение RHICreatePixelShader(CreateShaderDesc)
701     Выходит из ближайшего цикла или switch — break;
702   Ветка SF_Geometry
702     Записывает в RHIShader значение RHICreateGeometryShader(CreateShaderDesc)
702     Выходит из ближайшего цикла или switch — break;
703   Ветка SF_Compute
703     Записывает в RHIShader значение RHICreateComputeShader(CreateShaderDesc)
703     Выходит из ближайшего цикла или switch — break;
704   Ветка SF_WorkGraphRoot
704     Записывает в RHIShader значение RHICreateWorkGraphShader(CreateShaderDesc, SF_WorkGraphRoot)
704     Выходит из ближайшего цикла или switch — break;
705   Ветка SF_WorkGraphComputeNode
705     Записывает в RHIShader значение RHICreateWorkGraphShader(CreateShaderDesc, SF_WorkGraphComputeNode)
705     Выходит из ближайшего цикла или switch — break;
706   Ветка SF_RayGen
706   Ветка SF_RayMiss
706   Ветка SF_RayHitGroup
706   Ветка SF_RayCallable
707   Ветка препроцессора — #if RHI_RAYTRACING
708     Если (GRHISupportsRayTracing && GRHISupportsRayTracingShaders)
710       Записывает в RHIShader значение RHICreateRayTracingShader(CreateShaderDesc, Frequency)
713   Выходит из ближайшего цикла или switch — break;
714   Ветка default
715     Вызывает checkNoEntry()
716     Выходит из ближайшего цикла или switch — break;
718 Объявляет — const FShaderHash& ShaderHash = Code->ShaderHashes[ShaderIndex];
719 Если (UNLIKELY(RHIShader == nullptr))
721   Если (bRequired)
723     Вызывает UE_LOGF(LogShaders, Fatal, "FShaderMapResource_InlineCode::InitRHI is unable to create a shader: frequency=%d, hash=%ls.", static_cast<int32>(Frequency), *ShaderHash.ToString())
725   Возвращает nullptr
728 Вызывает INC_DWORD_STAT(STAT_Shaders_NumShadersCreated)
730 Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
731   Объявляет — TCsvPersistentCustomStat<int>* CsvStatNumShadersCreated = FCsvProfiler::Get()->GetOrCreatePersistentCustomStatInt(TEXT("NumShadersCreated"), CSV_CATEGORY_INDEX(Shaders));
732   Вызывает CsvStatNumShadersCreated->Add(1)
735 Вызывает RHIShader->SetHash(ShaderHash)
738 Вызывает RHIShader->AddRef()
739 Возвращает RHIShader
```

<a id="sym-1522693"></a>

## FShaderMapResource_InlineCode::GetSizeBytes

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 742 · function

```
uint32 FShaderMapResource_InlineCode::GetSizeBytes() const
```

AST · строки 742–755

```
744 Объявляет — uint32 TotalSize = 0;
746 Если (Code)
748   Обновляет TotalSize операцией += с Code->GetSizeBytes()
751 Обновляет TotalSize операцией += с sizeof(FShaderMapResource_InlineCode)
752 Обновляет TotalSize операцией += с GetAllocatedSize()
754 Возвращает TotalSize
```

<a id="sym-1522694"></a>

## FShaderMapResource_InlineCode::GetShaderSizeBytes

Source/Runtime/RenderCore/Private/ShaderResource.cpp, строка 757 · function

```
uint32 FShaderMapResource_InlineCode::GetShaderSizeBytes(int32 ShaderIndex) const
```

AST · строки 757–764

```
759 Если (Code)
761   Возвращает Code->ShaderCodeResources[ShaderIndex].GetUncompressedSize()
763 Возвращает 0u
```

<a id="sym-1522695"></a>

## FShaderCacheSaveContext::FShaderCacheSaveContext

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 13 · function

```
FShaderCacheSaveContext::FShaderCacheSaveContext()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Reset()
```

<a id="sym-1522696"></a>

## FShaderCacheSaveContext::SerializeCode

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 26 · function

```
void FShaderCacheSaveContext::SerializeCode(FShaderCodeResource & Resource,int32 Index)
```

AST · строки 26–37

```
28 Вызывает OwnedShaderCode.Add(Resource.GetCacheBuffer())
31 Записывает в ShaderCode значение OwnedShaderCode
33 Вызывает OwnedShaderSymbols.Add(Resource.GetSymbolsBuffer())
34 Записывает в ShaderSymbols значение OwnedShaderSymbols
36 Вызывает checkf(ShaderCode.Num() == ShaderSymbols.Num(), TEXT("It is required to serialize a (possibly empty, but non-null) symbols buffer for every code buffer."))
```

<a id="sym-1522697"></a>

## FShaderCacheSaveContext::ReserveCode

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 39 · function

```
void FShaderCacheSaveContext::ReserveCode(int32 Count)
```

AST · строки 39–43

```
41 Вызывает OwnedShaderCode.Reserve(Count)
42 Вызывает OwnedShaderSymbols.Reserve(Count)
```

<a id="sym-1522698"></a>

## FShaderCacheSaveContext::Reset

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 45 · function

```
void FShaderCacheSaveContext::Reset()
```

AST · строки 45–52

```
47 Вызывает ShaderObjectData.Reset()
48 Вызывает OwnedShaderCode.Reset()
49 Вызывает OwnedShaderSymbols.Reset()
50 Записывает в Writer значение MakeUnique<FMemoryWriter64>(ShaderObjectRawData)
51 Записывает в Ar значение Writer.Get()
```

<a id="sym-1522699"></a>

## FShaderCacheSaveContext::Finalize

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 54 · function

```
void FShaderCacheSaveContext::Finalize()
```

AST · строки 54–60

```
56 Если (!ShaderObjectData)
58   Записывает в ShaderObjectData значение MakeSharedBufferFromArray(MoveTemp(ShaderObjectRawData))
```

<a id="sym-1522700"></a>

## FShaderCacheSaveContext::BuildCacheRecord

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 63 · function

```
UE::DerivedData::FCacheRecord FShaderCacheSaveContext::BuildCacheRecord(const UE::DerivedData::FCacheKey & Key)
```

AST · строки 63–101

```
65 Вызывает Finalize()
67 Объявляет — UE::DerivedData::FCacheRecordBuilder RecordBuilder(Key);
68 Вызывает RecordBuilder.AddValue(ShaderObjectDataValue, ShaderObjectData)
69 Объявляет — int32 CodeIndex = 0;
71 Объявляет — const ECompressedBufferCompressor CodeComp = ECompressedBufferCompressor::NotSet;
72 Объявляет — const ECompressedBufferCompressionLevel CodeCompLevel = ECompressedBufferCompressionLevel::None;
76 Объявляет — bool bHasSymbols = false;
77 Перебор — for (FCompressedBuffer& SymbolsBuf : ShaderSymbols)
79   Обновляет bHasSymbols операцией |= с (SymbolsBuf.GetRawSize() > 0)
82 Перебор — for (FCompositeBuffer& CodeBuf : ShaderCode)
84   Вызывает RecordBuilder.AddValue(ShaderCodeDataValue.MakeIndexed(CodeIndex), UE::DerivedData::FValue(FCompressedBuffer::Compress(CodeBuf, CodeComp, CodeCompLevel)))
85   Если (bHasSymbols)
87     Вызывает RecordBuilder.AddValue(ShaderSymbolsDataValue.MakeIndexed(CodeIndex), UE::DerivedData::FValue(ShaderSymbols[CodeIndex]))
89   Операция — CodeIndex++
92 Объявляет — TCbWriter<16> MetaWriter;
93 Вызывает MetaWriter.BeginObject()
94 Вызывает MetaWriter.AddInteger(CodeCountMetaField, ShaderCode.Num())
95 Вызывает MetaWriter.AddBool(HasSymbolsMetaField, bHasSymbols)
96 Вызывает MetaWriter.EndObject()
98 Вызывает RecordBuilder.SetMeta(MetaWriter.Save().AsObject())
100 Возвращает RecordBuilder.Build()
```

<a id="sym-1522701"></a>

## FShaderCacheLoadContext::FShaderCacheLoadContext

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 105 · function

```
FShaderCacheLoadContext::FShaderCacheLoadContext(FSharedBuffer InShaderObjectData,TArrayView<FCompositeBuffer> InCodeBuffers,TArrayView<FCompressedBuffer> InSymbolBuffers)
```

Передаёт управление Reset с аргументами InShaderObjectData, InCodeBuffers, InSymbolBuffers. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Reset(InShaderObjectData, InCodeBuffers, InSymbolBuffers)
```

<a id="sym-1522702"></a>

## FShaderCacheLoadContext::Reset

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 110 · function

```
void FShaderCacheLoadContext::Reset(FSharedBuffer InShaderObjectData,TArrayView<FCompositeBuffer> InCodeBuffers,TArrayView<FCompressedBuffer> InSymbolBuffers)
```

AST · строки 110–120

```
112 Записывает в ShaderObjectData значение InShaderObjectData
113 Записывает в ShaderCode значение InCodeBuffers
114 Записывает в ShaderSymbols значение InSymbolBuffers
116 Вызывает checkf(ShaderCode.Num() == ShaderSymbols.Num(), TEXT("It is required to serialize a (possibly empty, but non-null) symbols buffer for every code buffer."))
118 Записывает в Reader значение MakeUnique<FMemoryReaderView>(ShaderObjectData)
119 Записывает в Ar значение Reader.Get()
```

<a id="sym-1522703"></a>

## FShaderCacheLoadContext::SerializeCode

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 122 · function

```
void FShaderCacheLoadContext::SerializeCode(FShaderCodeResource & Resource,int32 Index)
```

Передаёт управление Resource.PopulateFromComposite с аргументами ShaderCode[Index], ShaderSymbols[Index]. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Resource.PopulateFromComposite(ShaderCode[Index], ShaderSymbols[Index])
```

<a id="sym-1522704"></a>

## FShaderCacheLoadContext::Reuse

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 127 · function

```
void FShaderCacheLoadContext::Reuse()
```

Передаёт управление Reader->Seek с аргументами 0u. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает Reader->Seek(0u)
```

<a id="sym-1522705"></a>

## FShaderCacheLoadContext::ReadFromRecord

Source/Runtime/RenderCore/Private/ShaderSerialization.cpp, строка 133 · function

```
void FShaderCacheLoadContext::ReadFromRecord(const UE::DerivedData::FCacheRecord & Record,bool bIsPersistent)
```

AST · строки 133–168

```
135 Записывает в ShaderObjectData значение Record.GetValue(ShaderObjectDataValue).GetData().Decompress()
139 Записывает в Reader значение MakeUnique<FMemoryReaderView>(ShaderObjectData, bIsPersistent)
140 Записывает в Ar значение Reader.Get()
142 Объявляет — int32 CodeCount = Record.GetMeta()[CodeCountMetaField].AsInt32();
143 Вызывает OwnedShaderCode.Reserve(CodeCount)
144 Вызывает OwnedShaderSymbols.Reserve(CodeCount)
146 Объявляет — const bool bHasSymbols = Record.GetMeta()[HasSymbolsMetaField].AsBool();
148 Цикл — for (int32 CodeIndex = 0; CodeIndex < CodeCount; ++CodeIndex)
150   Объявляет — FSharedBuffer CombinedBuffer = Record.GetValue(ShaderCodeDataValue.MakeIndexed(CodeIndex)).GetData().Decompress();
151   Вызывает OwnedShaderCode.Add(FShaderCodeResource::Unpack(CombinedBuffer))
152   Если (bHasSymbols)
154     Объявляет — UE::DerivedData::FValueWithId Value = Record.GetValue(ShaderSymbolsDataValue.MakeIndexed(CodeIndex));
155     Объявляет — FCompressedBuffer SymbolsBuffer = Value.GetData();
156     Вызывает OwnedShaderSymbols.Add(SymbolsBuffer)
158   Иначе
162     Объявляет — static FCompressedBuffer Empty = FCompressedBuffer::Compress(FUniqueBuffer::Alloc(0).MoveToShared());
163     Вызывает OwnedShaderSymbols.Add(Empty)
166 Записывает в ShaderCode значение OwnedShaderCode
167 Записывает в ShaderSymbols значение OwnedShaderSymbols
```

<a id="sym-1522706"></a>

## FShaderSource::FShaderSource

Source/Runtime/RenderCore/Private/ShaderSource.cpp, строка 23 · function

```
FShaderSource::FShaderSource(FShaderSource::FViewType InSrc,int32 AdditionalSlack)
```

Передаёт управление Set с аргументами InSrc, AdditionalSlack. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Set(InSrc, AdditionalSlack)
```

<a id="sym-1522707"></a>

## FShaderSource::Set

Source/Runtime/RenderCore/Private/ShaderSource.cpp, строка 28 · function

```
void FShaderSource::Set(FShaderSource::FViewType InSrc,int32 AdditionalSlack)
```

AST · строки 28–33

```
30 Вызывает SetLen(InSrc.Len() + AdditionalSlack)
31 Объявляет — FShaderSource::CharType* SourceData = Source.GetData();
32 Вызывает FMemory::Memcpy(SourceData, InSrc.GetData(), sizeof(FShaderSource::CharType) * InSrc.Len())
```

<a id="sym-1522708"></a>

## FShaderSource::operator =

Source/Runtime/RenderCore/Private/ShaderSource.cpp, строка 35 · function

```
FShaderSource & FShaderSource::operator =(FShaderSource::FStringType && InSrc)
```

Границы Ctags · строки 35–46

```
37 Вызывает SourceCompressed.Empty()
38 Записывает в DecompressedCharCount значение 0
40 Объявляет — int32 InInitialLen = InSrc.Len();
42 Объявляет — TArray<CharType>& InSrcArray = InSrc.GetCharArray();
43 Вызывает InSrcArray.AddZeroed(ShaderSourceSimdPadding - 1)
44 Записывает в Source значение MoveTemp(InSrcArray)
45 Возвращает *this
```

<a id="sym-1522709"></a>

## FShaderSource::Compress

Source/Runtime/RenderCore/Private/ShaderSource.cpp, строка 48 · function

```
void FShaderSource::Compress()
```

AST · строки 48–74

```
50 Объявляет — FOodleDataCompression::ECompressor Compressor = static_cast<FOodleDataCompression::ECompressor>(GShaderSourceCompressionMethod);
51 Если (Compressor == FOodleDataCompression::ECompressor::NotSet)
53   Завершает вызов без значения
56 Вызывает checkf(!IsCompressed(), TEXT("FShaderSource is already compressed"))
58 Объявляет — FOodleDataCompression::ECompressionLevel CompressionLevel = static_cast<FOodleDataCompression::ECompressionLevel>(GShaderSourceCompressionLevel);
60 Записывает в DecompressedCharCount значение Source.Num()
61 Объявляет — int32 CompressionBufferSize = FOodleDataCompression::CompressedBufferSizeNeeded(GetDecompressedSize());
62 Вызывает SourceCompressed.SetNumUninitialized(CompressionBufferSize)
64 Объявляет — int32 CompressedSize = FOodleDataCompression::Compress( SourceCompressed.GetData(), CompressionBufferSize, Source.GetData(), GetDecompressedSize(), Compressor, CompressionLevel);
72 Вызывает SourceCompressed.SetNum(CompressedSize, EAllowShrinking::Yes)
73 Вызывает Source.Empty()
```

<a id="sym-1522710"></a>

## FShaderSource::Decompress

Source/Runtime/RenderCore/Private/ShaderSource.cpp, строка 76 · function

```
void FShaderSource::Decompress()
```

AST · строки 76–85

```
78 Если (IsCompressed())
80   Вызывает Source.SetNumUninitialized(DecompressedCharCount)
81   Вызывает FOodleDataCompression::Decompress(Source.GetData(), GetDecompressedSize(), SourceCompressed.GetData(), SourceCompressed.Num())
82   Вызывает SourceCompressed.Empty()
83   Записывает в DecompressedCharCount значение 0
```

<a id="sym-1522711"></a>

## operator <<

Source/Runtime/RenderCore/Private/ShaderSource.cpp, строка 87 · function

```
FArchive & operator <<(FArchive & Ar,FShaderSource & Src)
```

Границы Ctags · строки 87–100

```
89 Операция — Ar << Src.DecompressedCharCount
90 Если (Src.IsCompressed())
92   Операция — Ar << Src.SourceCompressed
94 Иначе
96   Операция — Ar << Src.Source
99 Возвращает Ar
```

<a id="sym-1522712"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::Initialize

Source/Runtime/RenderCore/Private/ShaderStableKeyDebugInfoReader.cpp, строка 14 · function

```
bool UE::ShaderUtils::FShaderStableKeyDebugInfoReader::Initialize(const FString & ShaderStableKeyFile)
```

Границы Ctags · строки 14–34

```
16 Объявляет — bool bResult = false;
18 Ветка препроцессора — #if UE_WITH_SHK_READER
19   Объявляет — TArray<FStableShaderKeyAndValue> StableArray;
20   Если (UE::PipelineCacheUtilities::LoadStableKeysFile(ShaderStableKeyFile, StableArray))
22     Вызывает ShaderHashesToSource.Empty()
23     Перебор — for (const FStableShaderKeyAndValue& StableKey : StableArray)
25       Объявляет — TSet<FStableShaderKeyAndValue>& DedupShaders = ShaderHashesToSource.FindOrAdd(StableKey.OutputHash);
26       Вызывает DedupShaders.Add(StableKey)
29     Записывает в bResult значение true
33 Возвращает bResult
```

<a id="sym-1522713"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::GetShaderStableNameOptions

Source/Runtime/RenderCore/Private/ShaderStableKeyDebugInfoReader.cpp, строка 36 · function

```
FString UE::ShaderUtils::FShaderStableKeyDebugInfoReader::GetShaderStableNameOptions(const FShaderHash & ShaderHash,int32 MaxOptionsToInclude)
```

Границы Ctags · строки 36–68

```
38 Объявляет — FString Output;
40 Ветка препроцессора — #if UE_WITH_SHK_READER
41   Если (TSet<FStableShaderKeyAndValue>* SourceSet = ShaderHashesToSource.Find(ShaderHash))
43     Обновляет Output операцией += с FString::Printf(TEXT("hash %s maps to %d shaders"), *ShaderHash.ToString(), SourceSet->Num())
45     Если (SourceSet->Num() > MaxOptionsToInclude)
47       Обновляет Output операцией += с FString::Printf(TEXT(", limiting output to %d"), MaxOptionsToInclude)
49     Обновляет Output операцией += с TEXT(":\n")
51     Объявляет — int32 OptionsToInclude = FMath::Min(MaxOptionsToInclude, SourceSet->Num());
52     Перебор — for (const FStableShaderKeyAndValue& StableKey : *SourceSet)
54       Если (--OptionsToInclude < 0)
56         Выходит из ближайшего цикла или switch — break;
58       Обновляет Output операцией += с FString::Printf(TEXT("\t%s\n"), *StableKey.ToString())
61   Иначе
63     Обновляет Output операцией += с FString::Printf(TEXT("hash %s not in the key file(s)! (were key file(s) produced in the same cook as this build?)\n"), *ShaderHash.ToString())
67 Возвращает Output
```

<a id="sym-1522714"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::GetPSOStableNameOptions

Source/Runtime/RenderCore/Private/ShaderStableKeyDebugInfoReader.cpp, строка 70 · function

```
FString UE::ShaderUtils::FShaderStableKeyDebugInfoReader::GetPSOStableNameOptions(const FGraphicsPipelineStateInitializer & Initializer,int32 MaxOptionsToInclude)
```

Границы Ctags · строки 70–97

```
72 Объявляет — FString Output;
74 Ветка препроцессора — #if UE_WITH_SHK_READER
76   Операция — #define UE_FPTSM_DUMPSHADER(ShaderType) \ if (FRHIShader* Shader = Initializer.BoundShaderState.Get##ShaderType()) \ { \ const FShaderHash& Hash = Shader->GetHash(); \ Output += FString::Printf(TEXT("%s: %s"), TEXT(#ShaderType), *GetShaderStableNameOptions(Hash, MaxOptionsToInclude)); \ }
83   Обновляет Output операцией += с FString::Printf(TEXT("---- begin FGraphicsPipelineStateInitializer -----\n"))
84   Вызывает UE_FPTSM_DUMPSHADER(VertexShader)
85   Вызывает UE_FPTSM_DUMPSHADER(MeshShader)
86   Вызывает UE_FPTSM_DUMPSHADER(AmplificationShader)
87   Вызывает UE_FPTSM_DUMPSHADER(PixelShader)
88   Вызывает UE_FPTSM_DUMPSHADER(GeometryShader)
90   Операция — #undef UE_FPTSM_DUMPSHADER
92   Обновляет Output операцией += с FString::Printf(TEXT("----- end -----\n"))
96 Возвращает Output
```

<a id="sym-1522715"></a>

## UE::ShaderUtils::FShaderStableKeyDebugInfoReader::DumpPSOToLogIfConfigured

Source/Runtime/RenderCore/Private/ShaderStableKeyDebugInfoReader.cpp, строка 99 · function

```
void UE::ShaderUtils::FShaderStableKeyDebugInfoReader::DumpPSOToLogIfConfigured(const FGraphicsPipelineStateInitializer & Initializer)
```

Границы Ctags · строки 99–104

```
101 Ветка препроцессора — #if UE_WITH_SHK_READER
102   Вызывает UE_LOGF(LogInit, Log, "%ls", *GetPSOStableNameOptions(Initializer))
```

<a id="sym-1522716"></a>

## FGlobalBoundShaderStateResource::GetGlobalBoundShaderStateList

Source/Runtime/RenderCore/Private/StaticBoundShaderState.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TLinkedList<FGlobalBoundShaderStateResource * > * & FGlobalBoundShaderStateResource::GetGlobalBoundShaderStateList()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static TLinkedList<FGlobalBoundShaderStateResource*>* List = NULL;
15 Возвращает List
```

<a id="sym-1522717"></a>

## FGlobalBoundShaderStateResource::FGlobalBoundShaderStateResource

Source/Runtime/RenderCore/Private/StaticBoundShaderState.cpp, строка 18 · function

```
FGlobalBoundShaderStateResource::FGlobalBoundShaderStateResource()
```

AST · строки 18–41

```
19 Инициализирует — : GlobalListLink(this) #if DO_CHECK , BoundVertexDeclaration(nullptr) , BoundVertexShader(nullptr) , BoundPixelShader(nullptr) , BoundGeometryShader(nullptr)
28 Если (IsInRenderingThread())
30   Вызывает GlobalListLink.LinkHead(GetGlobalBoundShaderStateList())
32 Иначе
34   Объявляет — FGlobalBoundShaderStateResource* Resource = this;
35   Вызывает ENQUEUE_RENDER_COMMAND(LinkGlobalBoundShaderStateResource)( [Resource](FRHICommandList& RHICmdList) { Resource->GlobalListLink.LinkHead(GetGlobalBoundShaderStateList()); })
```

<a id="sym-1522718"></a>

## FGlobalBoundShaderStateResource::FGlobalBoundShaderStateResource::__anone4637ca30102

Source/Runtime/RenderCore/Private/StaticBoundShaderState.cpp, строка 37 · function

```
FGlobalBoundShaderStateResource::FGlobalBoundShaderStateResource::__anone4637ca30102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [Resource]
38 Вызывает Resource->GlobalListLink.LinkHead(GetGlobalBoundShaderStateList())
```

<a id="sym-1522719"></a>

## FGlobalBoundShaderStateResource::~FGlobalBoundShaderStateResource

Source/Runtime/RenderCore/Private/StaticBoundShaderState.cpp, строка 43 · function

```
FGlobalBoundShaderStateResource::~FGlobalBoundShaderStateResource()
```

Передаёт управление GlobalListLink.Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–47

```
46 Вызывает GlobalListLink.Unlink()
```

<a id="sym-1522720"></a>

## FGlobalBoundShaderStateResource::ReleaseRHI

Source/Runtime/RenderCore/Private/StaticBoundShaderState.cpp, строка 49 · function

```
void FGlobalBoundShaderStateResource::ReleaseRHI()
```

Передаёт управление BoundShaderState.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–53

```
52 Вызывает BoundShaderState.SafeRelease()
```

<a id="sym-1522721"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects

Source/Runtime/RenderCore/Private/StereoRenderUtils.cpp, строка 53 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects(EShaderPlatform Platform)
```

Границы Ctags · строки 53–120

```
60 Вызывает check(Platform < EShaderPlatform::SP_NumPlatforms)
61 Вызывает UE_DEBUG_SSA_LOG_INIT(Platform)
64 Объявляет — static FShaderPlatformCachedIniValue<bool> CVarInstancedStereo(TEXT("vr.InstancedStereo"));
65 Объявляет — static FShaderPlatformCachedIniValue<bool> CVarMobileMultiView(TEXT("vr.MobileMultiView"));
67 Объявляет — const bool bInstancedStereo = CVarInstancedStereo.Get(Platform);
69 Объявляет — const bool bMobilePlatform = IsMobilePlatform(Platform);
70 Объявляет — const bool bMobilePostprocessing = IsMobileHDR();
71 Объявляет — const bool bMobileMultiView = CVarMobileMultiView.Get(Platform);
73 Объявляет — const bool bMultiViewportCapable = (GRHISupportsArrayIndexFromAnyShader || !FApp::CanEverRender()) && RHISupportsMultiViewport(Platform);
75 Записывает в bInstancedStereoNative значение !bMobilePlatform && bInstancedStereo && RHISupportsInstancedStereo(Platform)
77 Вызывает UE_DEBUG_SSA_LOG(Log, TEXT("--- StereoAspects begin ---"))
78 Вызывает UE_DEBUG_SSA_LOG(Log, TEXT("Platform=%s (%d)"), *LexToString(Platform), static_cast<int32>(Platform))
79 Вызывает UE_DEBUG_SSA_LOG_BOOL(bInstancedStereo)
80 Вызывает UE_DEBUG_SSA_LOG_BOOL(bMobilePlatform)
81 Вызывает UE_DEBUG_SSA_LOG_BOOL(bMobilePostprocessing)
82 Вызывает UE_DEBUG_SSA_LOG_BOOL(bMobileMultiView)
83 Вызывает UE_DEBUG_SSA_LOG_BOOL(bMultiViewportCapable)
84 Вызывает UE_DEBUG_SSA_LOG_BOOL(bInstancedStereoNative)
85 Вызывает UE_DEBUG_SSA_LOG(Log, TEXT("---"))
87 Объявляет — const bool bMobileMultiViewCoreSupport = bMobilePlatform && bMobileMultiView;
88 Если (bMobileMultiViewCoreSupport)
90   Вызывает UE_DEBUG_SSA_LOG(Log, TEXT("RHISupportsMobileMultiView(%s) = %d."), *LexToString(Platform), RHISupportsMobileMultiView(Platform))
91   Вызывает UE_DEBUG_SSA_LOG(Log, TEXT("RHISupportsInstancedStereo(%s) = %d."), *LexToString(Platform), RHISupportsInstancedStereo(Platform))
93   Если (RHISupportsMobileMultiView(Platform))
95     Записывает в bMobileMultiViewNative значение true
99 Вызывает UE_DEBUG_SSA_LOG_BOOL(bMobileMultiViewCoreSupport)
100 Вызывает UE_DEBUG_SSA_LOG_BOOL(bMobileMultiViewNative)
101 Вызывает UE_DEBUG_SSA_LOG(Log, TEXT("---"))
104 Записывает в bInstancedMultiViewportEnabled значение bInstancedStereoNative && bMultiViewportCapable
106 Записывает в bInstancedStereoEnabled значение bInstancedStereoIsMultiViewport ? bInstancedStereoNative && bMultiViewportCapable : bInstancedStereoNative
107 Записывает в bMobileMultiViewEnabled значение bMobileMultiViewNative
109 Вызывает UE_DEBUG_SSA_LOG_BOOL(bInstancedStereoEnabled)
110 Вызывает UE_DEBUG_SSA_LOG_BOOL(bMobileMultiViewEnabled)
111 Вызывает UE_DEBUG_SSA_LOG(Log, TEXT("--- StereoAspects end ---"))
114 Вызывает checkf(!bMobileMultiViewNative || !bInstancedStereoEnabled, TEXT("When a platform supports MMV natively, ISR should not be enabled."))
116 Если (!bInstancedStereoIsMultiViewport)
118   Вызывает checkf(!bInstancedStereoEnabled || bInstancedMultiViewportEnabled, TEXT("If ISR is enabled, we need either multi-viewport (since we no longer support clip-distance method)."))
```

<a id="sym-1522722"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects

Source/Runtime/RenderCore/Private/StereoRenderUtils.cpp, строка 122 · function

```
UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects()
```

Границы Ctags · строки 122–128

```
128 Пустое тело функции.
```

<a id="sym-1522723"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects

Source/Runtime/RenderCore/Private/StereoRenderUtils.cpp, строка 130 · function

```
UE::StereoRenderUtils::FStereoShaderAspects::FStereoShaderAspects(const FStereoShaderAspects & Copy)
```

AST · строки 130–136

```
130 Инициализирует — : bInstancedStereoEnabled(Copy.bInstancedStereoEnabled) , bMobileMultiViewEnabled(Copy.IsMobileMultiViewEnabled()) , bInstancedMultiViewportEnabled(Copy.bInstancedMultiViewportEnabled) , bInstancedStereoNative(Copy.bInstancedStereoNative) , bMobileMultiViewNative(Copy.bMobileMultiViewNative)
136 Пустое тело функции.
```

<a id="sym-1522724"></a>

## UE::StereoRenderUtils::FStereoShaderAspects::IsInstancedMultiViewportEnabled

Source/Runtime/RenderCore/Private/StereoRenderUtils.cpp, строка 138 · function

```
bool UE::StereoRenderUtils::FStereoShaderAspects::IsInstancedMultiViewportEnabled() const
```

AST · строки 138–141

```
140 Возвращает bInstancedMultiViewportEnabled
```

<a id="sym-1522725"></a>

## UE::StereoRenderUtils::LogISRInit

Source/Runtime/RenderCore/Private/StereoRenderUtils.cpp, строка 144 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::StereoRenderUtils::LogISRInit(const UE::StereoRenderUtils::FStereoShaderAspects & Aspects)
```

AST · строки 144–148

```
146 Вызывает UE_LOGF(LogInit, Log, "XR: Instanced Stereo Rendering is %ls", (Aspects.IsInstancedStereoEnabled() ? TEXT("Enabled") : TEXT("Disabled")))
147 Вызывает UE_LOGF(LogInit, Log, "XR: Mobile Multiview is %ls", (Aspects.IsMobileMultiViewEnabled() ? TEXT("Enabled") : TEXT("Disabled")))
```

<a id="sym-1522726"></a>

## TickHighFrequencyTickables

Source/Runtime/RenderCore/Private/TickableObjectRenderThread.cpp, строка 10 · function

```
void TickHighFrequencyTickables(FRHICommandListImmediate & RHICmdList,double CurTime)
```

AST с фрагментами · строки 10–28

```
12 Объявляет — static double LastHighFreqTime = FPlatformTime::Seconds();
13 Объявляет — float DeltaSecondsHighFreq = float(CurTime - LastHighFreqTime);
16 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < FTickableObjectRenderThread::RenderingThreadHighFrequencyTickableObjects.Num(); ObjectIndex++)
18   Объявляет — FTickableObjectRenderThread* TickableObject = FTickableObjectRenderThread::RenderingThreadHighFrequencyTickableObjects[ObjectIndex];
20   Если (TickableObject->IsTickable())
22     Вызывает STAT(FScopeCycleCounter(TickableObject->GetStatId());)
23     Вызывает TickableObject->Tick(RHICmdList, DeltaSecondsHighFreq)
27 Записывает в LastHighFreqTime значение CurTime
```

<a id="sym-1522727"></a>

## TickRenderingTickables

Source/Runtime/RenderCore/Private/TickableObjectRenderThread.cpp, строка 32 · function

```
void TickRenderingTickables(FRHICommandListImmediate & RHICmdList)
```

AST с фрагментами · строки 32–61

```
34 Объявляет — static double LastTickTime = FPlatformTime::Seconds();
37 Объявляет — double CurTime = FPlatformTime::Seconds();
38 Объявляет — float DeltaSeconds = float(CurTime - LastTickTime);
40 Вызывает TickHighFrequencyTickables(RHICmdList, CurTime)
42 Если (DeltaSeconds < (1.f/GRenderingThreadMaxIdleTickFrequency))
44   Завершает вызов без значения
48 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < FTickableObjectRenderThread::RenderingThreadTickableObjects.Num(); ObjectIndex++)
50   Объявляет — FTickableObjectRenderThread* TickableObject = FTickableObjectRenderThread::RenderingThreadTickableObjects[ObjectIndex];
52   Если (TickableObject->IsTickable())
54     Вызывает STAT(FScopeCycleCounter(TickableObject->GetStatId());)
55     Вызывает TickableObject->Tick(RHICmdList, DeltaSeconds)
60 Записывает в LastTickTime значение CurTime
```

<a id="sym-1522728"></a>

## TickRenderingTickables

Source/Runtime/RenderCore/Private/TickableObjectRenderThread.cpp, строка 64 · function

```
void TickRenderingTickables()
```

AST · строки 64–67

```
66 Вызывает TickRenderingTickables(FRHICommandListImmediate::Get())
```

<a id="sym-1522729"></a>

## GetMaxUploadBufferElements

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 15 · function

```
uint64 GetMaxUploadBufferElements()
```

AST · строки 15–18

```
17 Возвращает (1 << 27)
```

<a id="sym-1522730"></a>

## FByteBufferShader::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 46 · prototype

```
FByteBufferShader::DECLARE_INLINE_TYPE_LAYOUT(FByteBufferShader,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1522731"></a>

## FByteBufferShader::FByteBufferShader

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 48 · function

```
FByteBufferShader::FByteBufferShader()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1522732"></a>

## FByteBufferShader::FByteBufferShader

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 49 · function

```
FByteBufferShader::FByteBufferShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 49–51

```
50 Инициализирует — : FGlobalShader(Initializer)
51 Пустое тело функции.
```

<a id="sym-1522733"></a>

## FByteBufferShader::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 58 · function

```
bool FByteBufferShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 58–78

```
60 Объявляет — FPermutationDomain PermutationVector( Parameters.PermutationId );
62 Объявляет — EByteBufferResourceType ResourceType = (EByteBufferResourceType)PermutationVector.Get<ResourceTypeDim>();
64 Если (ResourceType == EByteBufferResourceType::Uint_Buffer || ResourceType == EByteBufferResourceType::Uint4Aligned_Buffer)
66   Возвращает true
69 Иначе
69   Если (ResourceType != EByteBufferResourceType::StructuredBuffer && static_cast<EByteBufferStructuredSize>(PermutationVector.Get<StructuredElementSizeDim>()) != EByteBufferStructuredSize::Uint4)
71     Возвращает false
73   Иначе
75     Возвращает true
```

<a id="sym-1522734"></a>

## FMemsetBufferCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 93 · prototype

```
FMemsetBufferCS::DECLARE_GLOBAL_SHADER(FMemsetBufferCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522735"></a>

## FMemsetBufferCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 94 · prototype

```
FMemsetBufferCS::SHADER_USE_PARAMETER_STRUCT(FMemsetBufferCS,FByteBufferShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522736"></a>

## FMemsetBufferCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 96 · function

```
bool FMemsetBufferCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 96–105

```
98 Объявляет — FPermutationDomain PermutationVector( Parameters.PermutationId );
100 Если (static_cast<EByteBufferStructuredSize>(PermutationVector.Get<StructuredElementSizeDim>()) != EByteBufferStructuredSize::Uint4)
102   Возвращает false
104 Возвращает FByteBufferShader::ShouldCompilePermutation(Parameters)
```

<a id="sym-1522737"></a>

## FMemcpyCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 111 · prototype

```
FMemcpyCS::DECLARE_GLOBAL_SHADER(FMemcpyCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522738"></a>

## FMemcpyCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 112 · prototype

```
FMemcpyCS::SHADER_USE_PARAMETER_STRUCT(FMemcpyCS,FByteBufferShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522739"></a>

## FMemcpyCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 114 · function

```
bool FMemcpyCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 114–123

```
116 Объявляет — FPermutationDomain PermutationVector( Parameters.PermutationId );
118 Если (static_cast<EByteBufferStructuredSize>(PermutationVector.Get<StructuredElementSizeDim>()) != EByteBufferStructuredSize::Uint4)
120   Возвращает false
122 Возвращает FByteBufferShader::ShouldCompilePermutation(Parameters)
```

<a id="sym-1522740"></a>

## FScatterCopyCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 136 · prototype

```
FScatterCopyCS::DECLARE_GLOBAL_SHADER(FScatterCopyCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522741"></a>

## FScatterCopyCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 137 · prototype

```
FScatterCopyCS::SHADER_USE_PARAMETER_STRUCT(FScatterCopyCS,FByteBufferShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522742"></a>

## FScatterCopyCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 139 · function

```
bool FScatterCopyCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 139–148

```
141 Объявляет — FPermutationDomain PermutationVector( Parameters.PermutationId );
143 Если (static_cast<EByteBufferStructuredSize>(PermutationVector.Get<StructuredElementSizeDim>()) != EByteBufferStructuredSize::Uint4)
145   Возвращает false
147 Возвращает FByteBufferShader::ShouldCompilePermutation(Parameters)
```

<a id="sym-1522743"></a>

## FRDGByteBufferShader::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 193 · prototype

```
FRDGByteBufferShader::DECLARE_INLINE_TYPE_LAYOUT(FRDGByteBufferShader,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1522744"></a>

## FRDGByteBufferShader::FRDGByteBufferShader

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 195 · function

```
FRDGByteBufferShader::FRDGByteBufferShader()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1522745"></a>

## FRDGByteBufferShader::FRDGByteBufferShader

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 196 · function

```
FRDGByteBufferShader::FRDGByteBufferShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 196–198

```
197 Инициализирует — : FGlobalShader(Initializer)
198 Пустое тело функции.
```

<a id="sym-1522746"></a>

## FRDGByteBufferShader::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 204 · function

```
bool FRDGByteBufferShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат FByteBufferShader::ShouldCompilePermutation с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает FByteBufferShader::ShouldCompilePermutation(Parameters)
```

<a id="sym-1522747"></a>

## FRDGMemsetBufferCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 225 · prototype

```
FRDGMemsetBufferCS::DECLARE_GLOBAL_SHADER(FRDGMemsetBufferCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522748"></a>

## FRDGMemsetBufferCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 226 · prototype

```
FRDGMemsetBufferCS::SHADER_USE_PARAMETER_STRUCT(FRDGMemsetBufferCS,FRDGByteBufferShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522749"></a>

## FRDGMemcpyCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 232 · prototype

```
FRDGMemcpyCS::DECLARE_GLOBAL_SHADER(FRDGMemcpyCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522750"></a>

## FRDGMemcpyCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 233 · prototype

```
FRDGMemcpyCS::SHADER_USE_PARAMETER_STRUCT(FRDGMemcpyCS,FRDGByteBufferShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522751"></a>

## FRDGScatterCopyCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 249 · prototype

```
FRDGScatterCopyCS::DECLARE_GLOBAL_SHADER(FRDGScatterCopyCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522752"></a>

## FRDGScatterCopyCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 250 · prototype

```
FRDGScatterCopyCS::SHADER_USE_PARAMETER_STRUCT(FRDGScatterCopyCS,FRDGByteBufferShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522753"></a>

## GetBufferType

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 266 · function

```
EResourceType GetBufferType(FRDGBuffer * Buffer)
```

AST · строки 266–282

```
268 Объявляет — const FRDGBufferDesc& Desc = Buffer->Desc;
270 Если (EnumHasAnyFlags(Desc.Usage, EBufferUsageFlags::ByteAddressBuffer))
272   Возвращает EResourceType::BYTEBUFFER
274 Иначе
274   Если (EnumHasAnyFlags(Desc.Usage, EBufferUsageFlags::StructuredBuffer))
276     Возвращает EResourceType::STRUCTURED_BUFFER
278   Иначе
280     Возвращает EResourceType::BUFFER
```

<a id="sym-1522754"></a>

## GetResourceType

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 284 · function

```
EResourceType GetResourceType(FRDGViewableResource * Resource)
```

AST · строки 284–294

```
286 Вызывает check(Resource)
287 Выбор ветви — switch (Resource->Type)
289   Ветка ERDGViewableResourceType::Buffer
290     Возвращает GetBufferType(GetAsBuffer(Resource))
292 Вызывает checkNoEntry()
293 Возвращает EResourceType::BUFFER
```

<a id="sym-1522755"></a>

## GetBufferPixelFormat

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 296 · function

```
EPixelFormat GetBufferPixelFormat(FRDGBuffer * Buffer)
```

AST · строки 296–299

```
298 Возвращает EnumHasAnyFlags(Buffer->Desc.Usage, EBufferUsageFlags::ByteAddressBuffer | EBufferUsageFlags::StructuredBuffer) ? PF_Unknown : PF_A32B32G32R32F
```

<a id="sym-1522756"></a>

## MemsetResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 301 · function

```
void MemsetResource(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource,const FMemsetResourceParams & Params)
```

AST · строки 301–304

```
303 Вызывает MemsetResource(GraphBuilder, GraphBuilder.CreateUAV(DstResource, GetBufferPixelFormat(DstResource), ERDGUnorderedAccessViewFlags::SkipBarrier), Params)
```

<a id="sym-1522757"></a>

## MemcpyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 306 · function

```
void MemcpyResource(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource,FRDGBuffer * SrcResource,const FMemcpyResourceParams & Params)
```

AST · строки 306–309

```
308 Вызывает MemcpyResource(GraphBuilder, GraphBuilder.CreateUAV(DstResource, GetBufferPixelFormat(DstResource), ERDGUnorderedAccessViewFlags::SkipBarrier), GraphBuilder.CreateSRV(SrcResource, GetBufferPixelFormat(SrcResource)), Params)
```

<a id="sym-1522758"></a>

## GetStructuredBufferElementSize

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 311 · function

```
EByteBufferStructuredSize GetStructuredBufferElementSize(FRDGBufferUAV * RDGBufferUAV)
```

AST · строки 311–319

```
313 Объявляет — int32 BytesPerElement = RDGBufferUAV->Desc.Buffer->Desc.BytesPerElement;
314 Объявляет — uint32 Log2NumElements = FMath::FloorLog2(BytesPerElement / 4);
315 Вызывает checkf((BytesPerElement % 4) == 0 && FMath::IsPowerOfTwo(BytesPerElement / 4) && Log2NumElements < uint32(EByteBufferStructuredSize::Count), TEXT("Unsupported structured buffer BytesPerElement size (%d) for buffer '%s' (supported sizes are 4,8,16,32)."), BytesPerElement, RDGBufferUAV->Name)
317 Возвращает static_cast<EByteBufferStructuredSize>(Log2NumElements)
```

<a id="sym-1522759"></a>

## MemsetResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 321 · function

```
void MemsetResource(FRDGBuilder & GraphBuilder,FRDGUnorderedAccessView * UAV,const FMemsetResourceParams & Params)
```

AST · строки 321–388

```
323 Вызывает check(UAV)
324 Объявляет — FRDGViewableResource* Resource = UAV->GetParent();
326 Объявляет — EByteBufferResourceType ResourceTypeEnum = EByteBufferResourceType::Count;
328 Объявляет — EByteBufferStructuredSize ByteBufferStructuredSize = EByteBufferStructuredSize::Uint4;
330 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRDGMemsetBufferCS::FParameters>();
331 Записывает в PassParameters->Value значение Params.Value
332 Записывает в PassParameters->Size значение Params.Count
333 Записывает в PassParameters->DstOffset значение Params.DstOffset
336 Объявляет — uint32 Divisor = 1;
338 Выбор ветви — switch (GetResourceType(Resource))
340   Ветка EResourceType::BYTEBUFFER
341     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Uint_Buffer
342     Записывает в PassParameters->DstByteAddressBuffer значение GetAs<FRDGBufferUAV>(UAV)
343     Записывает в Divisor значение 4
344     Выходит из ближайшего цикла или switch — break;
345   Ветка EResourceType::BUFFER
346     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Float4_Buffer
347     Записывает в PassParameters->DstBuffer значение GetAs<FRDGBufferUAV>(UAV)
348     Выходит из ближайшего цикла или switch — break;
349   Ветка EResourceType::STRUCTURED_BUFFER
351     Записывает в ResourceTypeEnum значение EByteBufferResourceType::StructuredBuffer
352     Объявляет — FRDGBufferUAV * RDGBufferUAV = GetAs<FRDGBufferUAV>(UAV);
353     Записывает в ByteBufferStructuredSize значение GetStructuredBufferElementSize(RDGBufferUAV)
354     Выбор ветви — switch(ByteBufferStructuredSize)
356       Ветка EByteBufferStructuredSize::Uint1
357         Записывает в PassParameters->DstStructuredBuffer1x значение RDGBufferUAV
358         Выходит из ближайшего цикла или switch — break;
359       Ветка EByteBufferStructuredSize::Uint2
360         Записывает в PassParameters->DstStructuredBuffer2x значение RDGBufferUAV
361         Выходит из ближайшего цикла или switch — break;
362       Ветка EByteBufferStructuredSize::Uint4
363         Записывает в PassParameters->DstStructuredBuffer4x значение RDGBufferUAV
364         Выходит из ближайшего цикла или switch — break;
365       Ветка EByteBufferStructuredSize::Uint8
366         Записывает в PassParameters->DstStructuredBuffer8x значение RDGBufferUAV
367         Выходит из ближайшего цикла или switch — break;
368       Ветка default
369         Выходит из ближайшего цикла или switch — break;
370     Операция — ;
371     Выходит из ближайшего цикла или switch — break;
373   Ветка default
374     Вызывает checkNoEntry()
377 Объявляет — FRDGMemsetBufferCS::FPermutationDomain PermutationVector;
378 Вызывает PermutationVector.Set<FRDGMemsetBufferCS::ResourceTypeDim >((int)ResourceTypeEnum)
379 Вызывает PermutationVector.Set<FRDGMemsetBufferCS::StructuredElementSizeDim >((int)ByteBufferStructuredSize)
380 Объявляет — TShaderMapRef<FRDGMemsetBufferCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
382 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("MemsetResource (%s)", Resource->Name), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(FMath::DivideAndRoundUp(Params.Count, Divisor), 64))
```

<a id="sym-1522760"></a>

## MemsetResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 390 · function

```
void MemsetResource(FRDGBuilder & GraphBuilder,FRDGBufferUAV * UAV,const FMemsetResourceParams & Params)
```

AST с фрагментами · строки 390–395

```
392 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MemsetResource(GraphBuilder, static_cast<FRDGUnorderedAccessView*>(UAV), Params);
394 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1522761"></a>

## MemcpyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 397 · function

```
void MemcpyResource(FRDGBuilder & GraphBuilder,FRDGUnorderedAccessView * UAV,FRDGShaderResourceView * SRV,const FMemcpyResourceParams & Params)
```

AST · строки 397–475

```
399 Вызывает check(UAV && SRV)
400 Объявляет — FRDGViewableResource* DstResource = UAV->GetParent();
401 Объявляет — FRDGViewableResource* SrcResource = SRV->GetParent();
403 Объявляет — const EResourceType ResourceType = GetResourceType(DstResource);
404 Вызывает checkf(ResourceType == GetResourceType(SrcResource), TEXT("Unable to MemcpyResource because the source and destination view types don't match."))
407 Объявляет — const uint32 Divisor = ResourceType == EResourceType::BYTEBUFFER ? 4 : 1;
410 Объявляет — EByteBufferResourceType ResourceTypeEnum = EByteBufferResourceType::Count;
411 Объявляет — EByteBufferStructuredSize ByteBufferStructuredSize = EByteBufferStructuredSize::Uint4;
413 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRDGMemcpyCS::FParameters>();
414 Записывает в PassParameters->Common.Size значение Params.Count
415 Записывает в PassParameters->Common.SrcOffset значение Params.SrcOffset
416 Записывает в PassParameters->Common.DstOffset значение Params.DstOffset
418 Выбор ветви — switch (ResourceType)
420   Ветка EResourceType::BYTEBUFFER
421     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Uint_Buffer
422     Записывает в PassParameters->SrcByteAddressBuffer значение GetAs<FRDGBufferSRV>(SRV)
423     Записывает в PassParameters->Common.DstByteAddressBuffer значение GetAs<FRDGBufferUAV>(UAV)
424     Выходит из ближайшего цикла или switch — break;
425   Ветка EResourceType::STRUCTURED_BUFFER
427     Записывает в ResourceTypeEnum значение EByteBufferResourceType::StructuredBuffer
429     Объявляет — FRDGBufferUAV * RDGBufferUAV = GetAs<FRDGBufferUAV>(UAV);
430     Записывает в ByteBufferStructuredSize значение GetStructuredBufferElementSize(RDGBufferUAV)
431     Выбор ветви — switch(ByteBufferStructuredSize)
433       Ветка EByteBufferStructuredSize::Uint1
434         Записывает в PassParameters->SrcStructuredBuffer1x значение GetAs<FRDGBufferSRV>(SRV)
435         Записывает в PassParameters->Common.DstStructuredBuffer1x значение RDGBufferUAV
436         Выходит из ближайшего цикла или switch — break;
437       Ветка EByteBufferStructuredSize::Uint2
438         Записывает в PassParameters->SrcStructuredBuffer2x значение GetAs<FRDGBufferSRV>(SRV)
439         Записывает в PassParameters->Common.DstStructuredBuffer2x значение RDGBufferUAV
440         Выходит из ближайшего цикла или switch — break;
441       Ветка EByteBufferStructuredSize::Uint4
442         Записывает в PassParameters->SrcStructuredBuffer4x значение GetAs<FRDGBufferSRV>(SRV)
443         Записывает в PassParameters->Common.DstStructuredBuffer4x значение RDGBufferUAV
444         Выходит из ближайшего цикла или switch — break;
445       Ветка EByteBufferStructuredSize::Uint8
446         Записывает в PassParameters->SrcStructuredBuffer8x значение GetAs<FRDGBufferSRV>(SRV)
447         Записывает в PassParameters->Common.DstStructuredBuffer8x значение RDGBufferUAV
448         Выходит из ближайшего цикла или switch — break;
449       Ветка default
450         Выходит из ближайшего цикла или switch — break;
451     Операция — ;
452     Выходит из ближайшего цикла или switch — break;
454   Ветка EResourceType::BUFFER
455     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Float4_Buffer
456     Записывает в PassParameters->SrcBuffer значение GetAs<FRDGBufferSRV>(SRV)
457     Записывает в PassParameters->Common.DstBuffer значение GetAs<FRDGBufferUAV>(UAV)
458     Выходит из ближайшего цикла или switch — break;
459   Ветка default
460     Вызывает checkNoEntry()
463 Объявляет — FRDGMemcpyCS::FPermutationDomain PermutationVector;
464 Вызывает PermutationVector.Set<FRDGMemcpyCS::ResourceTypeDim >((int)ResourceTypeEnum)
465 Вызывает PermutationVector.Set<FRDGMemcpyCS::StructuredElementSizeDim >((int)ByteBufferStructuredSize)
466 Объявляет — TShaderMapRef<FRDGMemcpyCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
468 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Memcpy %s -> %s", DstResource->Name, SrcResource->Name), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(FMath::DivideAndRoundUp(Params.Count, Divisor), 64))
```

<a id="sym-1522762"></a>

## MemcpyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 477 · function

```
void MemcpyResource(FRDGBuilder & GraphBuilder,FRDGBufferUAV * UAV,FRDGBufferSRV * SRV,const FMemcpyResourceParams & Params)
```

AST с фрагментами · строки 477–482

```
479 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MemcpyResource(GraphBuilder, static_cast<FRDGUnorderedAccessView*>(UAV), static_cast<FRDGShaderResourceView*>(SRV), Params);
481 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1522763"></a>

## ResizeBufferIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 484 · function

```
FRDGBuffer * ResizeBufferIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,const FRDGBufferDesc & BufferDesc,const TCHAR * Name)
```

AST · строки 484–528

```
486 Объявляет — FRDGBuffer* InternalBufferNew = nullptr;
488 Если (!ExternalBuffer)
490   Записывает в InternalBufferNew значение GraphBuilder.CreateBuffer(BufferDesc, Name)
491   Записывает в ExternalBuffer значение GraphBuilder.ConvertToExternalBuffer(InternalBufferNew)
492   Возвращает InternalBufferNew
495 Объявляет — const uint32 BufferSizeNew = BufferDesc.GetSize();
496 Объявляет — const uint32 BufferSizeOld = ExternalBuffer->GetCommittedSize();
498 Объявляет — FRDGBuffer* InternalBufferOld = GraphBuilder.RegisterExternalBuffer(ExternalBuffer);
500 Если (BufferSizeNew == BufferSizeOld)
502   Возвращает InternalBufferOld
505 Если (EnumHasAllFlags(ExternalBuffer->Desc.Usage, EBufferUsageFlags::ReservedResource) && ensureMsgf(ExternalBuffer->GetSize() >= BufferSizeNew, TEXT("Reserved buffers can't grow beyond the size specified at creation")))
508   Вызывает GraphBuilder.QueueCommitReservedBuffer(InternalBufferOld, BufferSizeNew)
510   Возвращает InternalBufferOld
512 Иначе
514   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "ResizeIfNeeded::MemcpyResource %d->%d", BufferSizeOld, BufferSizeNew)
516   Записывает в InternalBufferNew значение GraphBuilder.CreateBuffer(BufferDesc, Name)
517   Записывает в ExternalBuffer значение GraphBuilder.ConvertToExternalBuffer(InternalBufferNew)
520   Объявляет — FMemcpyResourceParams Params;
521   Записывает в Params.Count значение FMath::Min(BufferSizeNew, BufferSizeOld) / BufferDesc.BytesPerElement
522   Записывает в Params.SrcOffset значение 0
523   Записывает в Params.DstOffset значение 0
524   Вызывает MemcpyResource(GraphBuilder, InternalBufferNew, InternalBufferOld, Params)
526   Возвращает InternalBufferNew
```

<a id="sym-1522764"></a>

## ResizeBufferIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 530 · function

```
FRDGBuffer * ResizeBufferIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,EPixelFormat Format,uint32 NumElements,const TCHAR * Name)
```

AST · строки 530–535

```
532 Объявляет — const uint32 BytesPerElement = GPixelFormats[Format].BlockBytes;
534 Возвращает ResizeBufferIfNeeded(GraphBuilder, ExternalBuffer, FRDGBufferDesc::CreateBufferDesc(BytesPerElement, NumElements), Name)
```

<a id="sym-1522765"></a>

## ResizeStructuredBufferIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 537 · function

```
FRDGBuffer * ResizeStructuredBufferIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,uint32 NumBytes,const TCHAR * Name)
```

AST · строки 537–546

```
539 Объявляет — const uint32 BytesPerElement = 16;
541 Вызывает check((NumBytes & (BytesPerElement - 1)) == 0)
543 Объявляет — const uint32 NumElements = NumBytes / BytesPerElement;
545 Возвращает ResizeBufferIfNeeded(GraphBuilder, ExternalBuffer, FRDGBufferDesc::CreateStructuredDesc(BytesPerElement, NumElements), Name)
```

<a id="sym-1522766"></a>

## ResizeStructuredBufferSOAIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 548 · function

```
FRDGBuffer * ResizeStructuredBufferSOAIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,const FResizeResourceSOAParams & Params,const TCHAR * Name)
```

AST · строки 548–604

```
550 Объявляет — const uint32 BytesPerElement = 16;
551 Объявляет — const uint32 ExternalBufferSize = TryGetSize(ExternalBuffer);
553 Вызывает checkf(Params.NumBytes % BytesPerElement == 0, TEXT("NumBytes (%u) must be a multiple of BytesPerElement (%u)"), Params.NumBytes, BytesPerElement)
554 Вызывает checkf(ExternalBufferSize % BytesPerElement == 0, TEXT("NumBytes (%u) must be a multiple of BytesPerElement (%u)"), ExternalBufferSize, BytesPerElement)
556 Объявляет — uint32 NumElements = Params.NumBytes / BytesPerElement;
557 Объявляет — uint32 NumElementsOld = ExternalBufferSize / BytesPerElement;
559 Вызывает checkf(NumElements % Params.NumArrays == 0, TEXT("NumElements (%u) must be a multiple of NumArrays (%u)"), NumElements, Params.NumArrays)
560 Вызывает checkf(NumElementsOld % Params.NumArrays == 0, TEXT("NumElements (%u) must be a multiple of NumArrays (%u)"), NumElementsOld, Params.NumArrays)
562 Объявляет — const FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(BytesPerElement, NumElements);
564 Объявляет — FRDGBuffer* InternalBufferNew = nullptr;
566 Если (!ExternalBuffer)
568   Записывает в InternalBufferNew значение GraphBuilder.CreateBuffer(BufferDesc, Name)
569   Записывает в ExternalBuffer значение GraphBuilder.ConvertToExternalBuffer(InternalBufferNew)
570   Возвращает InternalBufferNew
573 Объявляет — FRDGBuffer* InternalBufferOld = GraphBuilder.RegisterExternalBuffer(ExternalBuffer);
575 Объявляет — const uint32 BufferSize = BufferDesc.GetSize();
576 Объявляет — const uint32 BufferSizeOld = InternalBufferOld->GetSize();
578 Если (BufferSize != BufferSizeOld)
580   Записывает в InternalBufferNew значение GraphBuilder.CreateBuffer(BufferDesc, Name)
581   Записывает в ExternalBuffer значение GraphBuilder.ConvertToExternalBuffer(InternalBufferNew)
583   Объявляет — FRDGBufferUAV* NewBufferUAV = GraphBuilder.CreateUAV(InternalBufferNew, ERDGUnorderedAccessViewFlags::SkipBarrier);
584   Объявляет — FRDGBufferSRV* OldBufferSRV = GraphBuilder.CreateSRV(InternalBufferOld);
587   Объявляет — uint32 OldArraySize = NumElementsOld / Params.NumArrays;
588   Объявляет — uint32 NewArraySize = NumElements / Params.NumArrays;
590   Объявляет — FMemcpyResourceParams MemcpyParams;
591   Записывает в MemcpyParams.Count значение FMath::Min(NewArraySize, OldArraySize)
593   Цикл — for (uint32 Index = 0; Index < Params.NumArrays; Index++)
595     Записывает в MemcpyParams.SrcOffset значение Index * OldArraySize
596     Записывает в MemcpyParams.DstOffset значение Index * NewArraySize
597     Вызывает MemcpyResource(GraphBuilder, NewBufferUAV, OldBufferSRV, MemcpyParams)
600   Возвращает InternalBufferNew
603 Возвращает InternalBufferOld
```

<a id="sym-1522767"></a>

## ResizeByteAddressBufferIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 606 · function

```
FRDGBuffer * ResizeByteAddressBufferIfNeeded(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,uint32 NumBytes,const TCHAR * Name)
```

AST · строки 606–612

```
609 Вызывает check((NumBytes & 15) == 0)
611 Возвращает ResizeBufferIfNeeded(GraphBuilder, ExternalBuffer, FRDGBufferDesc::CreateByteAddressDesc(NumBytes), Name)
```

<a id="sym-1522768"></a>

## ResizeByteAddressBufferIfNeededWithCurrentLLMTag

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 615 · function

```
FRDGBuffer * ResizeByteAddressBufferIfNeededWithCurrentLLMTag(FRDGBuilder & GraphBuilder,TRefCountPtr<FRDGPooledBuffer> & ExternalBuffer,uint32 NumBytes,const TCHAR * Name)
```

AST · строки 615–625

```
617 Объявляет — const bool bCurrentBufferValid = ExternalBuffer && (ExternalBuffer->GetCommittedSize() == NumBytes);
619 Объявляет — FRDGBuffer* RDGBuffer = ResizeByteAddressBufferIfNeeded(GraphBuilder, ExternalBuffer, NumBytes, Name);
620 Если (!bCurrentBufferValid && ExternalBuffer && ExternalBuffer->GetRHI())
622   Вызывает GraphBuilder.RHICmdList.UpdateAllocationTags(ExternalBuffer->GetRHI())
624 Возвращает RDGBuffer
```

<a id="sym-1522769"></a>

## FRDGScatterUploadBuffer::Release

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 628 · function

```
void FRDGScatterUploadBuffer::Release()
```

AST · строки 628–633

```
630 Вызывает check(!ScatterData)
631 Записывает в ScatterBuffer значение nullptr
632 Записывает в UploadBuffer значение nullptr
```

<a id="sym-1522770"></a>

## FRDGScatterUploadBuffer::GetNumBytes

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 635 · function

```
uint32 FRDGScatterUploadBuffer::GetNumBytes() const
```

AST · строки 635–638

```
637 Возвращает TryGetSize(ScatterBuffer) + TryGetSize(UploadBuffer)
```

<a id="sym-1522771"></a>

## FRDGScatterUploadBuffer::Init

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 640 · function

```
void FRDGScatterUploadBuffer::Init(FRDGBuilder & GraphBuilder,TArrayView<const uint32> ElementScatterOffsets,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

AST · строки 640–645

```
642 Вызывает Init(GraphBuilder, ElementScatterOffsets.Num(), InNumBytesPerElement, bInFloat4Buffer, DebugName)
643 Вызывает FMemory::ParallelMemcpy(ScatterData, ElementScatterOffsets.GetData(), ElementScatterOffsets.Num() * ElementScatterOffsets.GetTypeSize(), EMemcpyCachePolicy::StoreUncached)
644 Записывает в NumScatters значение ElementScatterOffsets.Num()
```

<a id="sym-1522772"></a>

## FRDGScatterUploadBuffer::InitPreSized

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 647 · function

```
void FRDGScatterUploadBuffer::InitPreSized(FRDGBuilder & GraphBuilder,uint32 NumElements,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

AST · строки 647–651

```
649 Вызывает Init(GraphBuilder, NumElements, InNumBytesPerElement, bInFloat4Buffer, DebugName)
650 Записывает в NumScatters значение NumElements
```

<a id="sym-1522773"></a>

## GetScatterUploadConfig

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 659 · function

```
FScatterUploadConfig GetScatterUploadConfig(uint32 NumBytesPerElement,int32 NumElementsPerScatter=-1)
```

AST · строки 659–673

```
661 Объявляет — FScatterUploadConfig Config;
662 Если (NumElementsPerScatter != INDEX_NONE)
664   Записывает в Config.NumBytesPerThread значение NumBytesPerElement
665   Записывает в Config.NumThreadsPerScatter значение NumElementsPerScatter
667 Иначе
669   Записывает в Config.NumBytesPerThread значение (NumBytesPerElement & 15) == 0 ? 16 : 4
670   Записывает в Config.NumThreadsPerScatter значение NumBytesPerElement / Config.NumBytesPerThread
672 Возвращает Config
```

<a id="sym-1522774"></a>

## GetScatterUploadDispatchConfig

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 682 · function

```
FScatterUploadDispatchConfig GetScatterUploadDispatchConfig(const FScatterUploadConfig & Config,uint32 NumScatters)
```

AST · строки 682–691

```
684 Объявляет — constexpr uint32 ThreadGroupSize = 64u;
686 Объявляет — FScatterUploadDispatchConfig DispatchConfig;
687 Записывает в DispatchConfig.ThreadGroupSize значение ThreadGroupSize
688 Записывает в DispatchConfig.NumThreads значение NumScatters * Config.NumThreadsPerScatter
689 Записывает в DispatchConfig.GroupCountWrapped значение FComputeShaderUtils::GetGroupCountWrapped(DispatchConfig.NumThreads, DispatchConfig.ThreadGroupSize)
690 Возвращает DispatchConfig
```

<a id="sym-1522775"></a>

## GetScatterCopyParamsAndPermutation

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 693 · function

```
void GetScatterCopyParamsAndPermutation(FRDGBuilder & GraphBuilder,FRDGViewableResource * DstResource,FRDGBufferSRV * ScatterBufferSRV,FRDGBufferSRV * UploadBufferSRV,const FScatterUploadConfig & Config,uint32 NumScatters,FRDGScatterCopyCS::FParameters & OutParameters,FRDGScatterCopyCS::FPermutationDomain & OutPermutationVector)
```

AST · строки 693–767

```
703 Объявляет — const EResourceType DstResourceType = GetResourceType(DstResource);
705 Объявляет — EByteBufferResourceType ResourceTypeEnum = EByteBufferResourceType::Count;
706 Объявляет — EByteBufferStructuredSize ByteBufferStructuredSize = EByteBufferStructuredSize::Uint4;
708 Записывает в OutParameters.Common.Size значение Config.NumThreadsPerScatter
709 Записывает в OutParameters.Common.SrcOffset значение 0
710 Записывает в OutParameters.Common.DstOffset значение 0
711 Записывает в OutParameters.NumScatters значение NumScatters
713 Если (DstResourceType == EResourceType::BYTEBUFFER)
715   Если (Config.NumBytesPerThread == 16)
717     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Uint4Aligned_Buffer
719   Иначе
721     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Uint_Buffer
723   Записывает в OutParameters.UploadByteAddressBuffer значение UploadBufferSRV
724   Записывает в OutParameters.ScatterByteAddressBuffer значение ScatterBufferSRV
725   Записывает в OutParameters.Common.DstByteAddressBuffer значение GraphBuilder.CreateUAV(GetAsBuffer(DstResource), ERDGUnorderedAccessViewFlags::SkipBarrier)
727 Иначе
727   Если (DstResourceType == EResourceType::STRUCTURED_BUFFER)
729     Записывает в ResourceTypeEnum значение EByteBufferResourceType::StructuredBuffer
731     Объявляет — FRDGBufferUAV* RDGBufferUAV = GraphBuilder.CreateUAV(GetAsBuffer(DstResource), ERDGUnorderedAccessViewFlags::SkipBarrier);
732     Записывает в ByteBufferStructuredSize значение GetStructuredBufferElementSize(RDGBufferUAV)
733     Выбор ветви — switch (ByteBufferStructuredSize)
735       Ветка EByteBufferStructuredSize::Uint1
736         Записывает в OutParameters.UploadStructuredBuffer1x значение UploadBufferSRV
737         Записывает в OutParameters.Common.DstStructuredBuffer1x значение RDGBufferUAV
738         Выходит из ближайшего цикла или switch — break;
739       Ветка EByteBufferStructuredSize::Uint2
740         Записывает в OutParameters.UploadStructuredBuffer2x значение UploadBufferSRV
741         Записывает в OutParameters.Common.DstStructuredBuffer2x значение RDGBufferUAV
742         Выходит из ближайшего цикла или switch — break;
743       Ветка EByteBufferStructuredSize::Uint4
744         Записывает в OutParameters.UploadStructuredBuffer4x значение UploadBufferSRV
745         Записывает в OutParameters.Common.DstStructuredBuffer4x значение RDGBufferUAV
746         Выходит из ближайшего цикла или switch — break;
747       Ветка EByteBufferStructuredSize::Uint8
748         Записывает в OutParameters.UploadStructuredBuffer8x значение UploadBufferSRV
749         Записывает в OutParameters.Common.DstStructuredBuffer8x значение RDGBufferUAV
750         Выходит из ближайшего цикла или switch — break;
751       Ветка default
752         Выходит из ближайшего цикла или switch — break;
753     Операция — ;
754     Записывает в OutParameters.ScatterStructuredBuffer значение ScatterBufferSRV
756   Иначе
756     Если (DstResourceType == EResourceType::BUFFER)
758       Записывает в ResourceTypeEnum значение EByteBufferResourceType::Float4_Buffer
760       Записывает в OutParameters.UploadStructuredBuffer4x значение UploadBufferSRV
761       Записывает в OutParameters.ScatterStructuredBuffer значение ScatterBufferSRV
762       Записывает в OutParameters.Common.DstBuffer значение GraphBuilder.CreateUAV(GetAsBuffer(DstResource), PF_A32B32G32R32F, ERDGUnorderedAccessViewFlags::SkipBarrier)
765 Вызывает OutPermutationVector.Set<FRDGScatterCopyCS::ResourceTypeDim>((int)ResourceTypeEnum)
766 Вызывает OutPermutationVector.Set<FRDGScatterCopyCS::StructuredElementSizeDim >((int)ByteBufferStructuredSize)
```

<a id="sym-1522776"></a>

## ScatterCopyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 769 · function

```
void ScatterCopyResource(FRDGBuilder & GraphBuilder,FRDGViewableResource * DstResource,FRDGBufferSRV * ScatterBufferSRV,FRDGBufferSRV * UploadBufferSRV,const FScatterCopyParams & Params)
```

AST · строки 769–786

```
771 Объявляет — const FScatterUploadConfig Config = GetScatterUploadConfig(Params.NumBytesPerElement, Params.NumElementsPerScatter);
772 Объявляет — const FScatterUploadDispatchConfig DispatchConfig = GetScatterUploadDispatchConfig(Config, Params.NumScatters);
774 Объявляет — FRDGScatterCopyCS::FParameters Parameters;
775 Объявляет — FRDGScatterCopyCS::FPermutationDomain PermutationVector;
776 Вызывает GetScatterCopyParamsAndPermutation(GraphBuilder, DstResource, ScatterBufferSRV, UploadBufferSRV, Config, Params.NumScatters, Parameters, PermutationVector)
778 Объявляет — TShaderMapRef<FRDGScatterCopyCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
780 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ScatterUpload (Resource: %s)", DstResource->Name), ComputeShader, GraphBuilder.AllocParameters(&Parameters), DispatchConfig.GroupCountWrapped)
```

<a id="sym-1522777"></a>

## ScatterCopyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 788 · function

```
void ScatterCopyResource(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource,FRDGBufferSRV * ScatterBufferSRV,FRDGBufferSRV * UploadBufferSRV,const FAsyncScatterCopyParams & Params)
```

AST · строки 788–819

```
790 Объявляет — const FScatterUploadConfig Config = GetScatterUploadConfig(Params.NumBytesPerElement, Params.NumElementsPerScatter);
792 Объявляет — FRDGScatterCopyCS::FParameters Parameters;
793 Объявляет — FRDGScatterCopyCS::FPermutationDomain PermutationVector;
794 Вызывает GetScatterCopyParamsAndPermutation(GraphBuilder, DstResource, ScatterBufferSRV, UploadBufferSRV, Config, 0, Parameters, PermutationVector)
796 Объявляет — TShaderMapRef<FRDGScatterCopyCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
798 Объявляет — FRDGScatterCopyCS::FParameters* PassParameters = GraphBuilder.AllocParameters(&Parameters);
800 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ScatterUpload"), PassParameters, ERDGPassFlags::Compute, [PassParameters, ComputeShader, Config, GetNumScatters = Params.GetNumScatters](FRDGAsyncTask, FRHIComputeCommandList& RHICmdList) { PassParameters->NumScatters = GetNumScatters(); if (PassParameters->NumScatters) { const FScatterUploadDispatchConfig DispatchConfig = GetScatterUploadDispatchConfig(Config, PassParameters->NumScatters); FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, *PassParameters, DispatchConfig.GroupCountWrapped); } } )
```

<a id="sym-1522778"></a>

## ScatterCopyResource::__anon0ccadd090102

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 805 · function

```
ScatterCopyResource::__anon0ccadd090102(FRDGAsyncTask, FRHIComputeCommandList& RHICmdList)
```

Лямбда AST · строки 805–817

```
804 Захват лямбды — [PassParameters, ComputeShader, Config, GetNumScatters = Params.GetNumScatters]
806 Записывает в PassParameters->NumScatters значение GetNumScatters()
807 Если (PassParameters->NumScatters)
809   Объявляет — const FScatterUploadDispatchConfig DispatchConfig = GetScatterUploadDispatchConfig(Config, PassParameters->NumScatters);
811   Вызывает FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, *PassParameters, DispatchConfig.GroupCountWrapped)
```

<a id="sym-1522779"></a>

## ScatterCopyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 821 · function

```
void ScatterCopyResource(FRDGBuilder & GraphBuilder,FRDGBuffer * DstResource,FRDGBufferSRV * ScatterBufferSRV,FRDGBufferSRV * UploadBufferSRV,const FScatterCopyParams & Params)
```

AST с фрагментами · строки 821–826

```
823 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ScatterCopyResource(GraphBuilder, static_cast<FRDGViewableResource*>(DstResource), ScatterBufferSRV, UploadBufferSRV, Params);
825 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1522780"></a>

## FRDGScatterUploadBuffer::Init

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 828 · function

```
void FRDGScatterUploadBuffer::Init(FRDGBuilder & GraphBuilder,uint32 NumElements,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * Name)
```

AST · строки 828–877

```
830 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRDGScatterUploadBuffer::Init)
832 Записывает в NumScatters значение 0
833 Записывает в MaxScatters значение NumElements
834 Записывает в NumBytesPerElement значение InNumBytesPerElement
835 Записывает в bFloat4Buffer значение bInFloat4Buffer
837 Объявляет — FRHICommandListBase& RHICmdList = GraphBuilder.RHICmdList;
839 Объявляет — const EBufferUsageFlags Usage = bInFloat4Buffer ? BUF_None : BUF_ByteAddressBuffer;
840 Объявляет — const uint32 TypeSize = bInFloat4Buffer ? 16 : 4;
842 Объявляет — const uint32 ScatterNumBytesPerElement = sizeof(uint32);
843 Объявляет — const uint32 ScatterBytes = NumElements * ScatterNumBytesPerElement;
844 Объявляет — const uint32 ScatterBufferSize = (uint32)FMath::Min(FMath::RoundUpToPowerOfTwo64((uint64)ScatterBytes), GetMaxUploadBufferElements() * sizeof(uint32));
845 Вызывает check(ScatterBufferSize >= ScatterBytes)
847 Объявляет — const uint32 UploadNumBytesPerElement = TypeSize;
848 Объявляет — const uint32 UploadBytes = NumElements * NumBytesPerElement;
849 Объявляет — const uint32 UploadBufferSize = (uint32)FMath::Min(FMath::RoundUpToPowerOfTwo64((uint64)UploadBytes), GetMaxUploadBufferElements() * TypeSize);
850 Вызывает check(UploadBufferSize >= UploadBytes)
853 Если (IsRegistered(GraphBuilder, ScatterBuffer))
855   Записывает в ScatterBuffer значение nullptr
856   Записывает в UploadBuffer значение nullptr
859 Если (!ScatterBuffer || ScatterBytes > ScatterBuffer->GetSize() || ScatterBufferSize < ScatterBuffer->GetSize() / 2)
861   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredUploadDesc(ScatterNumBytesPerElement, ScatterBufferSize / ScatterNumBytesPerElement);
862   Обновляет Desc.Usage операцией |= с Usage
864   Вызывает AllocatePooledBuffer(Desc, ScatterBuffer, Name, ERDGPooledBufferAlignment::None)
867 Если (!UploadBuffer || UploadBytes > UploadBuffer->GetSize() || UploadBufferSize < UploadBuffer->GetSize() / 2)
869   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredUploadDesc(TypeSize, UploadBufferSize / UploadNumBytesPerElement);
870   Обновляет Desc.Usage операцией |= с Usage
872   Вызывает AllocatePooledBuffer(Desc, UploadBuffer, Name, ERDGPooledBufferAlignment::None)
875 Записывает в ScatterData значение (uint32*)RHICmdList.LockBuffer(ScatterBuffer->GetRHI(), 0, ScatterBytes, RLM_WriteOnly)
876 Записывает в UploadData значение (uint8*)RHICmdList.LockBuffer(UploadBuffer->GetRHI(), 0, UploadBytes, RLM_WriteOnly)
```

<a id="sym-1522781"></a>

## FRDGScatterUploadBuffer::ResourceUploadToInternal

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 879 · function

```
void FRDGScatterUploadBuffer::ResourceUploadToInternal(FRDGBuilder & GraphBuilder,FRDGViewableResource * DstResource)
```

AST · строки 879–906

```
881 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRDGScatterUploadBuffer::ResourceUploadTo)
882 Объявляет — FRHICommandListBase& RHICmdList = GraphBuilder.RHICmdList;
884 Вызывает RHICmdList.UnlockBuffer(ScatterBuffer->GetRHI())
885 Вызывает RHICmdList.UnlockBuffer(UploadBuffer->GetRHI())
887 Записывает в ScatterData значение nullptr
888 Записывает в UploadData значение nullptr
890 Если (NumScatters == 0)
892   Завершает вызов без значения
895 Объявляет — const EResourceType DstResourceType = GetResourceType(DstResource);
896 Вызывает check(bFloat4Buffer != (DstResourceType == EResourceType::BYTEBUFFER))
898 Объявляет — FRDGBufferSRV* ScatterBufferSRV = GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(ScatterBuffer));
899 Объявляет — FRDGBufferSRV* UploadBufferSRV = GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(UploadBuffer));
901 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ScatterCopyResource(GraphBuilder, DstResource, ScatterBufferSRV, UploadBufferSRV, FScatterCopyParams { NumScatters, NumBytesPerElement, INDEX_NONE});
903 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Reset();
```

<a id="sym-1522782"></a>

## FRDGScatterUploadBuffer::Reset

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 908 · function

```
void FRDGScatterUploadBuffer::Reset()
```

AST · строки 908–913

```
910 Записывает в NumScatters значение 0
911 Записывает в MaxScatters значение 0
912 Записывает в NumBytesPerElement значение 0
```

<a id="sym-1522783"></a>

## FRDGScatterUploader::Lock

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 915 · function

```
void FRDGScatterUploader::Lock(FRHICommandListBase & RHICmdList,uint32 ActualMaxScatters)
```

AST · строки 915–927

```
917 Вызывает check(State == EState::Empty)
918 Вызывает check(ActualMaxScatters <= MaxScatters)
919 Записывает в State значение EState::Locked
921 Записывает в ScatterBytes значение ActualMaxScatters * sizeof(uint32)
922 Записывает в UploadBytes значение ActualMaxScatters * NumBytesPerElement
923 Записывает в MaxScatters значение ActualMaxScatters
925 Записывает в ScatterData значение (uint32*)RHICmdList.LockBuffer(ScatterBuffer, 0, ScatterBytes, RLM_WriteOnly)
926 Записывает в UploadData значение (uint8*)RHICmdList.LockBuffer(UploadBuffer, 0, UploadBytes, RLM_WriteOnly)
```

<a id="sym-1522784"></a>

## FRDGScatterUploader::Unlock

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 929 · function

```
void FRDGScatterUploader::Unlock(FRHICommandListBase & RHICmdList)
```

AST · строки 929–935

```
931 Вызывает check(State == EState::Locked)
932 Записывает в State значение EState::Unlocked
933 Вызывает RHICmdList.UnlockBuffer(ScatterBuffer)
934 Вызывает RHICmdList.UnlockBuffer(UploadBuffer)
```

<a id="sym-1522785"></a>

## FRDGAsyncScatterUploadBuffer::Begin

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 937 · function

```
FRDGScatterUploader * FRDGAsyncScatterUploadBuffer::Begin(FRDGBuilder & GraphBuilder,FRDGViewableResource * DstResource,uint32 NumElements,uint32 NumBytesPerElement,const TCHAR * Name)
```

AST · строки 937–987

```
939 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRDGAsyncScatterUploadBuffer::Upload)
941 Объявляет — const EResourceType DstResourceType = GetResourceType(DstResource);
942 Объявляет — const EBufferUsageFlags Usage = DstResourceType == EResourceType::BYTEBUFFER ? BUF_ByteAddressBuffer : BUF_None;
943 Объявляет — const uint32 TypeSize = DstResourceType == EResourceType::BYTEBUFFER ? 4 : 16;
945 Объявляет — const uint32 ScatterNumBytesPerElement = sizeof(uint32);
946 Объявляет — const uint32 ScatterBytes = NumElements * ScatterNumBytesPerElement;
947 Объявляет — const uint32 ScatterBufferSize = (uint32)FMath::Min((uint64)FMath::RoundUpToPowerOfTwo(ScatterBytes), GetMaxUploadBufferElements() * sizeof(uint32));
948 Вызывает check(ScatterBufferSize >= ScatterBytes)
950 Объявляет — const uint32 UploadNumBytesPerElement = TypeSize;
951 Объявляет — const uint32 UploadBytes = NumElements * NumBytesPerElement;
952 Объявляет — const uint32 UploadBufferSize = (uint32)FMath::Min((uint64)FMath::RoundUpToPowerOfTwo(UploadBytes), GetMaxUploadBufferElements() * TypeSize);
953 Вызывает check(UploadBufferSize >= UploadBytes)
956 Если (IsRegistered(GraphBuilder, ScatterBuffer))
958   Записывает в ScatterBuffer значение nullptr
959   Записывает в UploadBuffer значение nullptr
962 Если (!ScatterBuffer || ScatterBytes > ScatterBuffer->GetSize() || ScatterBufferSize < ScatterBuffer->GetSize() / 2)
964   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredUploadDesc(ScatterNumBytesPerElement, ScatterBufferSize / ScatterNumBytesPerElement);
965   Обновляет Desc.Usage операцией |= с Usage
967   Вызывает AllocatePooledBuffer(Desc, ScatterBuffer, Name, ERDGPooledBufferAlignment::None)
970 Если (!UploadBuffer || UploadBytes > UploadBuffer->GetSize() || UploadBufferSize < UploadBuffer->GetSize() / 2)
972   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredUploadDesc(TypeSize, UploadBufferSize / UploadNumBytesPerElement);
973   Обновляет Desc.Usage операцией |= с Usage
975   Вызывает AllocatePooledBuffer(Desc, UploadBuffer, Name, ERDGPooledBufferAlignment::None)
978 Объявляет — FRDGScatterUploader* Uploader = GraphBuilder.AllocObject<FRDGScatterUploader>();
979 Записывает в Uploader->MaxScatters значение NumElements
980 Записывает в Uploader->NumBytesPerElement значение NumBytesPerElement
981 Записывает в Uploader->DstResource значение DstResource
982 Записывает в Uploader->ScatterBuffer значение ScatterBuffer->GetRHI()
983 Записывает в Uploader->UploadBuffer значение UploadBuffer->GetRHI()
984 Записывает в Uploader->ScatterBytes значение ScatterBytes
985 Записывает в Uploader->UploadBytes значение UploadBytes
986 Возвращает Uploader
```

<a id="sym-1522786"></a>

## FRDGAsyncScatterUploadBuffer::BeginPreSized

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 989 · function

```
FRDGScatterUploader * FRDGAsyncScatterUploadBuffer::BeginPreSized(FRDGBuilder & GraphBuilder,FRDGViewableResource * DstResource,uint32 NumElements,uint32 NumBytesPerElement,const TCHAR * Name)
```

AST · строки 989–995

```
991 Объявляет — FRDGScatterUploader* Uploader = Begin(GraphBuilder, DstResource, NumElements, NumBytesPerElement, Name);
992 Записывает в Uploader->NumScatters значение NumElements
993 Записывает в Uploader->bNumScattersPreSized значение true
994 Возвращает Uploader
```

<a id="sym-1522787"></a>

## FRDGAsyncScatterUploadBuffer::End

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 997 · function

```
void FRDGAsyncScatterUploadBuffer::End(FRDGBuilder & GraphBuilder,FRDGScatterUploader * Uploader)
```

AST · строки 997–1048

```
999 Вызывает check(Uploader)
1000 Вызывает checkf(!FRDGBuilder::IsImmediateMode() || Uploader->State == FRDGScatterUploader::EState::Unlocked, TEXT("In immediate mode, you must fill the uploader prior to calling End."))
1002 Объявляет — const uint32 NumScatters = Uploader->bNumScattersPreSized ? Uploader->NumScatters : Uploader->MaxScatters;
1004 Объявляет — const FScatterUploadConfig Config = GetScatterUploadConfig(Uploader->NumBytesPerElement);
1005 Объявляет — const FScatterUploadDispatchConfig DispatchConfig = GetScatterUploadDispatchConfig(Config, NumScatters);
1007 Объявляет — FRDGViewableResource* DstResource = Uploader->DstResource;
1009 Объявляет — FRDGBufferSRV* ScatterBufferSRV = GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(ScatterBuffer));
1010 Объявляет — FRDGBufferSRV* UploadBufferSRV = GraphBuilder.CreateSRV(GraphBuilder.RegisterExternalBuffer(UploadBuffer));
1012 Объявляет — FRDGScatterCopyCS::FParameters Parameters;
1013 Объявляет — FRDGScatterCopyCS::FPermutationDomain PermutationVector;
1014 Вызывает GetScatterCopyParamsAndPermutation(GraphBuilder, DstResource, ScatterBufferSRV, UploadBufferSRV, Config, NumScatters, Parameters, PermutationVector)
1016 Объявляет — TShaderMapRef<FRDGScatterCopyCS> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel), PermutationVector);
1019 Объявляет — FRDGScatterCopyCS::FParameters* PassParameters = GraphBuilder.AllocParameters(&Parameters);
1021 Если (Uploader->bNumScattersPreSized)
1023   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ScatterUpload (Resource: %s)", DstResource->Name), ComputeShader, PassParameters, DispatchConfig.GroupCountWrapped)
1030 Иначе
1032   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ScatterUpload (Resource: %s)", DstResource->Name), ComputeShader, PassParameters, [PassParameters, Config, Uploader] { const uint32 NumScatters = Uploader->GetFinalNumScatters(); const FScatterUploadDispatchConfig DispatchConfig = GetScatterUploadDispatchConfig(Config, NumScatters); PassParameters->NumScatters = NumScatters; return DispatchConfig.GroupCountWrapped; })
```

<a id="sym-1522788"></a>

## FRDGAsyncScatterUploadBuffer::End::__anon0ccadd090202

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1038 · function

```
FRDGAsyncScatterUploadBuffer::End::__anon0ccadd090202
```

Лямбда AST · строки 1038–1045

```
1037 Захват лямбды — [PassParameters, Config, Uploader]
1039 Объявляет — const uint32 NumScatters = Uploader->GetFinalNumScatters();
1040 Объявляет — const FScatterUploadDispatchConfig DispatchConfig = GetScatterUploadDispatchConfig(Config, NumScatters);
1042 Записывает в PassParameters->NumScatters значение NumScatters
1044 Возвращает DispatchConfig.GroupCountWrapped
```

<a id="sym-1522789"></a>

## FRDGAsyncScatterUploadBuffer::Release

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1050 · function

```
void FRDGAsyncScatterUploadBuffer::Release()
```

AST · строки 1050–1054

```
1052 Записывает в ScatterBuffer значение nullptr
1053 Записывает в UploadBuffer значение nullptr
```

<a id="sym-1522790"></a>

## FRDGAsyncScatterUploadBuffer::GetNumBytes

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1056 · function

```
uint32 FRDGAsyncScatterUploadBuffer::GetNumBytes() const
```

AST · строки 1056–1059

```
1058 Возвращает TryGetSize(ScatterBuffer) + TryGetSize(UploadBuffer)
```

<a id="sym-1522791"></a>

## FRDGScatterUploadBuilder::Create

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1061 · function

```
FRDGScatterUploadBuilder * FRDGScatterUploadBuilder::Create(FRDGBuilder & GraphBuilder)
```

AST · строки 1061–1064

```
1063 Возвращает GraphBuilder.AllocObject<FRDGScatterUploadBuilder>()
```

<a id="sym-1522792"></a>

## FRDGScatterUploadBuilder::Execute

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1066 · function

```
UE::Tasks::FTask FRDGScatterUploadBuilder::Execute(FRDGBuilder & GraphBuilder)
```

AST · строки 1066–1108

```
1068 Объявляет — UE::Tasks::FTask Task;
1070 Если (!Passes.IsEmpty() || !CommandListFunctions.IsEmpty())
1072   Объявляет — const bool bUseAsyncTask = MaxBytes > 32 * 1024 || !CommandListFunctions.IsEmpty();
1074   Записывает в Task значение GraphBuilder.AddCommandListSetupTask([Passes = Passes, CommandListFunctions = MoveTemp(CommandListFunctions)] (FRHICommandList& RHICmdList) { TRACE_CPUPROFILER_EVENT_SCOPE(FRDGScatterUploadBuilder); for (auto& Pass : Passes) { if (Pass.GetMaxScattersFunction) { Pass.Uploader->Lock(RHICmdList, Pass.GetMaxScattersFunction()); } else { Pass.Uploader->Lock(RHICmdList); } Pass.Function(*Pass.Uploader); Pass.Uploader->Unlock(RHICmdList); } for (auto& CommandListFunction : CommandListFunctions) { CommandListFunction(RHICmdList); } }, PrerequisiteTasks, UE::Tasks::ETaskPriority::Normal, bUseAsyncTask)
1099 Перебор — for (auto& Pass : Passes)
1101   Вызывает Pass.UploadBuffer.End(GraphBuilder, Pass.Uploader)
1104 Вызывает Passes.Empty()
1105 Вызывает CommandListFunctions.Empty()
1106 Вызывает PrerequisiteTasks.Empty()
1107 Возвращает Task
```

<a id="sym-1522793"></a>

## FRDGScatterUploadBuilder::Execute::__anon0ccadd090302

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1075 · function

```
FRDGScatterUploadBuilder::Execute::__anon0ccadd090302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1075–1096

```
1074 Захват лямбды — [Passes = Passes, CommandListFunctions = MoveTemp(CommandListFunctions)]
1076 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRDGScatterUploadBuilder)
1077 Перебор — for (auto& Pass : Passes)
1079   Если (Pass.GetMaxScattersFunction)
1081     Вызывает Pass.Uploader->Lock(RHICmdList, Pass.GetMaxScattersFunction())
1083   Иначе
1085     Вызывает Pass.Uploader->Lock(RHICmdList)
1087   Вызывает Pass.Function(*Pass.Uploader)
1088   Вызывает Pass.Uploader->Unlock(RHICmdList)
1091 Перебор — for (auto& CommandListFunction : CommandListFunctions)
1093   Вызывает CommandListFunction(RHICmdList)
```

<a id="sym-1522794"></a>

## MemsetResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1111 · function

```
void MemsetResource(FRHICommandList & RHICmdList,const ResourceType & DstBuffer,const FMemsetResourceParams & Params)
```

AST · строки 1111–1151

```
1113 Объявляет — EByteBufferResourceType ResourceTypeEnum;
1115 Объявляет — FMemsetBufferCS::FParameters Parameters;
1116 Записывает в Parameters.Value значение Params.Value
1117 Записывает в Parameters.Size значение Params.Count
1118 Записывает в Parameters.DstOffset значение Params.DstOffset
1120 Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::BYTEBUFFER)
1122   Записывает в ResourceTypeEnum значение EByteBufferResourceType::Uint_Buffer
1124   Записывает в Parameters.DstByteAddressBuffer значение DstBuffer.UAV
1126 Иначе
1126   Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::BUFFER)
1128     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Float4_Buffer
1130     Записывает в Parameters.DstBuffer значение DstBuffer.UAV
1132   Иначе
1132     Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::STRUCTURED_BUFFER)
1134       Записывает в ResourceTypeEnum значение EByteBufferResourceType::StructuredBuffer
1136       Записывает в Parameters.DstStructuredBuffer4x значение DstBuffer.UAV
1139 Объявляет — FMemcpyCS::FPermutationDomain PermutationVector;
1140 Вызывает PermutationVector.Set<FMemcpyCS::ResourceTypeDim >((int)ResourceTypeEnum)
1141 Вызывает PermutationVector.Set<FMemcpyCS::StructuredElementSizeDim>((int32)EByteBufferStructuredSize::Uint4)
1143 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
1145 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FMemsetBufferCS>(PermutationVector);
1148 Объявляет — const uint32 Divisor = ResourceTypeTraits<ResourceType>::Type == EResourceType::BYTEBUFFER ? 4 : 1;
1150 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, FIntVector(FMath::DivideAndRoundUp(Params.Count / Divisor, 64u), 1, 1))
```

<a id="sym-1522795"></a>

## MemcpyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1154 · function

```
void MemcpyResource(FRHICommandList & RHICmdList,const ResourceType & DstBuffer,const ResourceType & SrcBuffer,const FMemcpyResourceParams & Params,bool bAlreadyInUAVOverlap)
```

AST · строки 1154–1211

```
1157 Объявляет — const uint32 Divisor = ResourceTypeTraits<ResourceType>::Type == EResourceType::BYTEBUFFER ? 4 : 1;
1159 Если (!bAlreadyInUAVOverlap)
1160   Вызывает RHICmdList.BeginUAVOverlap(DstBuffer.UAV)
1163 Объявляет — EByteBufferResourceType ResourceTypeEnum;
1165 Объявляет — FMemcpyCS::FParameters Parameters;
1166 Записывает в Parameters.Common.Size значение Params.Count
1167 Записывает в Parameters.Common.SrcOffset значение Params.SrcOffset
1168 Записывает в Parameters.Common.DstOffset значение Params.DstOffset
1170 Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::BYTEBUFFER)
1172   Записывает в ResourceTypeEnum значение EByteBufferResourceType::Uint_Buffer
1174   Записывает в Parameters.SrcByteAddressBuffer значение SrcBuffer.SRV
1175   Записывает в Parameters.Common.DstByteAddressBuffer значение DstBuffer.UAV
1177 Иначе
1177   Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::STRUCTURED_BUFFER)
1179     Записывает в ResourceTypeEnum значение EByteBufferResourceType::StructuredBuffer
1181     Записывает в Parameters.SrcStructuredBuffer4x значение SrcBuffer.SRV
1182     Записывает в Parameters.Common.DstStructuredBuffer4x значение DstBuffer.UAV
1184   Иначе
1184     Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::BUFFER)
1186       Записывает в ResourceTypeEnum значение EByteBufferResourceType::Float4_Buffer
1188       Записывает в Parameters.SrcBuffer значение SrcBuffer.SRV
1189       Записывает в Parameters.Common.DstBuffer значение DstBuffer.UAV
1191     Иначе
1193       Вызывает check(false)
1196 Объявляет — FMemcpyCS::FPermutationDomain PermutationVector;
1197 Вызывает PermutationVector.Set<FMemcpyCS::ResourceTypeDim >((int)ResourceTypeEnum)
1198 Вызывает PermutationVector.Set<FMemcpyCS::StructuredElementSizeDim>((int32)EByteBufferStructuredSize::Uint4)
1200 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FMemcpyCS >(PermutationVector);
1202 Вызывает FComputeShaderUtils::Dispatch( RHICmdList, ComputeShader, Parameters, FComputeShaderUtils::GetGroupCountWrapped(Params.Count / Divisor, 64))
1209 Если (!bAlreadyInUAVOverlap)
1210   Вызывает RHICmdList.EndUAVOverlap(DstBuffer.UAV)
```

<a id="sym-1522796"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1214 · function

```
bool ResizeResourceIfNeeded(FRHICommandList & RHICmdList,FRWBufferStructured & Buffer,uint32 NumBytes,const TCHAR * DebugName)
```

AST · строки 1214–1247

```
1216 Объявляет — const uint32 BytesPerElement = 16;
1218 Вызывает check((NumBytes & (BytesPerElement - 1)) == 0)
1220 Объявляет — uint32 NumElements = NumBytes / BytesPerElement;
1222 Если (Buffer.NumBytes == 0)
1224   Вызывает Buffer.Initialize(RHICmdList, DebugName, BytesPerElement, NumElements)
1225   Возвращает true
1227 Иначе
1227   Если (NumBytes != Buffer.NumBytes)
1229     Объявляет — FRWBufferStructured NewBuffer;
1230     Вызывает NewBuffer.Initialize(RHICmdList, DebugName, BytesPerElement, NumElements)
1232     Вызывает RHICmdList.Transition(FRHITransitionInfo(Buffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute))
1233     Вызывает RHICmdList.Transition(FRHITransitionInfo(NewBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
1236     Объявляет — FMemcpyResourceParams Params;
1237     Записывает в Params.Count значение FMath::Min(NumBytes, Buffer.NumBytes) / BytesPerElement
1238     Записывает в Params.SrcOffset значение 0
1239     Записывает в Params.DstOffset значение 0
1240     Вызывает MemcpyResource(RHICmdList, NewBuffer, Buffer, Params)
1242     Записывает в Buffer значение NewBuffer
1243     Возвращает true
1246 Возвращает false
```

<a id="sym-1522797"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1250 · function

```
bool ResizeResourceIfNeeded(FRHICommandList & RHICmdList,FRWByteAddressBuffer & Buffer,uint32 NumBytes,const TCHAR * DebugName)
```

AST · строки 1250–1284

```
1252 Объявляет — const uint32 BytesPerElement = 4;
1255 Вызывает check((NumBytes & 15) == 0)
1257 Если (Buffer.NumBytes == 0)
1259   Вызывает Buffer.Initialize(RHICmdList, DebugName, NumBytes)
1260   Возвращает true
1262 Иначе
1262   Если (NumBytes != Buffer.NumBytes)
1264     Объявляет — FRWByteAddressBuffer NewBuffer;
1265     Вызывает NewBuffer.Initialize(RHICmdList, DebugName, NumBytes)
1267     Вызывает RHICmdList.Transition({ FRHITransitionInfo(Buffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute), FRHITransitionInfo(NewBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
1273     Объявляет — FMemcpyResourceParams Params;
1274     Записывает в Params.Count значение FMath::Min(NumBytes, Buffer.NumBytes) / BytesPerElement
1275     Записывает в Params.SrcOffset значение 0
1276     Записывает в Params.DstOffset значение 0
1277     Вызывает MemcpyResource(RHICmdList, NewBuffer, Buffer, Params)
1279     Записывает в Buffer значение NewBuffer
1280     Возвращает true
1283 Возвращает false
```

<a id="sym-1522798"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1286 · function

```
bool ResizeResourceIfNeeded(FRHICommandList & RHICmdList,FRWBuffer & Buffer,EPixelFormat Format,uint32 NumElements,const TCHAR * DebugName)
```

AST · строки 1286–1316

```
1288 Объявляет — const uint32 BytesPerElement = GPixelFormats[Format].BlockBytes;
1289 Объявляет — const uint32 NumBytes = BytesPerElement * NumElements;
1291 Если (Buffer.NumBytes == 0)
1293   Вызывает Buffer.Initialize(RHICmdList, DebugName, BytesPerElement, NumElements, Format)
1294   Возвращает true
1296 Иначе
1296   Если (NumBytes != Buffer.NumBytes)
1298     Объявляет — FRWBuffer NewBuffer;
1299     Вызывает NewBuffer.Initialize(RHICmdList, DebugName, BytesPerElement, NumElements, Format)
1301     Вызывает RHICmdList.Transition(FRHITransitionInfo(Buffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute))
1302     Вызывает RHICmdList.Transition(FRHITransitionInfo(NewBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
1305     Объявляет — FMemcpyResourceParams MemcpyParams;
1306     Записывает в MemcpyParams.Count значение FMath::Min(NumBytes, Buffer.NumBytes) / BytesPerElement
1307     Записывает в MemcpyParams.SrcOffset значение 0
1308     Записывает в MemcpyParams.DstOffset значение 0
1309     Вызывает MemcpyResource(RHICmdList, NewBuffer, Buffer, MemcpyParams)
1311     Записывает в Buffer значение NewBuffer
1312     Возвращает true
1315 Возвращает false
```

<a id="sym-1522799"></a>

## ResizeResourceSOAIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1318 · function

```
bool ResizeResourceSOAIfNeeded(FRHICommandList & RHICmdList,FRWBufferStructured & Buffer,const FResizeResourceSOAParams & Params,const TCHAR * DebugName)
```

AST · строки 1318–1369

```
1320 Объявляет — const uint32 BytesPerElement = 16;
1322 Вызывает checkf(Params.NumBytes % BytesPerElement == 0, TEXT("NumBytes (%u) must be a multiple of BytesPerElement (%u)"), Params.NumBytes, BytesPerElement)
1323 Вызывает checkf(Buffer.NumBytes % BytesPerElement == 0, TEXT("NumBytes (%u) must be a multiple of BytesPerElement (%u)"), Buffer.NumBytes, BytesPerElement)
1325 Объявляет — uint32 NumElements = Params.NumBytes / BytesPerElement;
1326 Объявляет — uint32 NumElementsOld = Buffer.NumBytes / BytesPerElement;
1328 Вызывает checkf(NumElements % Params.NumArrays == 0, TEXT("NumElements (%u) must be a multiple of NumArrays (%u)"), NumElements, Params.NumArrays)
1329 Вызывает checkf(NumElementsOld % Params.NumArrays == 0, TEXT("NumElements (%u) must be a multiple of NumArrays (%u)"), NumElementsOld, Params.NumArrays)
1331 Если (Buffer.NumBytes == 0)
1333   Вызывает Buffer.Initialize(RHICmdList, DebugName, BytesPerElement, NumElements)
1334   Возвращает true
1336 Иначе
1336   Если (Params.NumBytes != Buffer.NumBytes)
1338     Объявляет — FRWBufferStructured NewBuffer;
1339     Вызывает NewBuffer.Initialize(RHICmdList, DebugName, BytesPerElement, NumElements)
1341     Вызывает RHICmdList.Transition({ FRHITransitionInfo(Buffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute), FRHITransitionInfo(NewBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
1347     Объявляет — uint32 OldArraySize = NumElementsOld / Params.NumArrays;
1348     Объявляет — uint32 NewArraySize = NumElements / Params.NumArrays;
1350     Вызывает RHICmdList.BeginUAVOverlap(NewBuffer.UAV)
1352     Объявляет — FMemcpyResourceParams MemcpyParams;
1353     Записывает в MemcpyParams.Count значение FMath::Min(NewArraySize, OldArraySize)
1355     Цикл — for( uint32 i = 0; i < Params.NumArrays; i++ )
1357       Записывает в MemcpyParams.SrcOffset значение i * OldArraySize
1358       Записывает в MemcpyParams.DstOffset значение i * NewArraySize
1359       Вызывает MemcpyResource( RHICmdList, NewBuffer, Buffer, MemcpyParams, true )
1362     Вызывает RHICmdList.EndUAVOverlap(NewBuffer.UAV)
1364     Записывает в Buffer значение NewBuffer
1365     Возвращает true
1368 Возвращает false
```

<a id="sym-1522800"></a>

## ResizeResourceSOAIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1371 · function

```
bool ResizeResourceSOAIfNeeded(FRDGBuilder & GraphBuilder,FRWBufferStructured & Buffer,const FResizeResourceSOAParams & Params,const TCHAR * DebugName)
```

AST · строки 1371–1426

```
1373 Объявляет — const uint32 BytesPerElement = 16;
1375 Вызывает checkf(Params.NumBytes % BytesPerElement == 0, TEXT("NumBytes (%u) must be a multiple of BytesPerElement (%u)"), Params.NumBytes, BytesPerElement)
1376 Вызывает checkf(Buffer.NumBytes % BytesPerElement == 0, TEXT("NumBytes (%u) must be a multiple of BytesPerElement (%u)"), Buffer.NumBytes, BytesPerElement)
1378 Объявляет — uint32 NumElements = Params.NumBytes / BytesPerElement;
1379 Объявляет — uint32 NumElementsOld = Buffer.NumBytes / BytesPerElement;
1381 Вызывает checkf(NumElements % Params.NumArrays == 0, TEXT("NumElements (%u) must be a multiple of NumArrays (%u)"), NumElements, Params.NumArrays)
1382 Вызывает checkf(NumElementsOld % Params.NumArrays == 0, TEXT("NumElements (%u) must be a multiple of NumArrays (%u)"), NumElementsOld, Params.NumArrays)
1384 Если (Buffer.NumBytes == 0)
1386   Вызывает Buffer.Initialize(GraphBuilder.RHICmdList, DebugName, BytesPerElement, NumElements)
1387   Возвращает true
1389 Иначе
1389   Если (Params.NumBytes != Buffer.NumBytes)
1391     Объявляет — FRWBufferStructured NewBuffer;
1392     Объявляет — FRWBufferStructured OldBuffer = Buffer;
1393     Вызывает NewBuffer.Initialize(GraphBuilder.RHICmdList, DebugName, BytesPerElement, NumElements)
1395     Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("ResizeResourceSOAIfNeeded"), [OldBuffer, NewBuffer, NumElements, NumElementsOld, Params](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.Transition({ FRHITransitionInfo(OldBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute), FRHITransitionInfo(NewBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute) }); // Copy data to new buffer uint32 OldArraySize = NumElementsOld / Params.NumArrays; uint32 NewArraySize = NumElements / Params.NumArrays; RHICmdList.BeginUAVOverlap(NewBuffer.UAV); FMemcpyResourceParams MemcpyParams; MemcpyParams.Count = FMath::Min(NewArraySize, OldArraySize); for (uint32 i = 0; i < Params.NumArrays; i++) { MemcpyParams.SrcOffset = i * OldArraySize; MemcpyParams.DstOffset = i * NewArraySize; MemcpyResource(RHICmdList, NewBuffer, OldBuffer, MemcpyParams, true); } RHICmdList.EndUAVOverlap(NewBuffer.UAV); })
1421     Записывает в Buffer значение NewBuffer
1422     Возвращает true
1425 Возвращает false
```

<a id="sym-1522801"></a>

## ResizeResourceSOAIfNeeded::__anon0ccadd090402

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1397 · function

```
ResizeResourceSOAIfNeeded::__anon0ccadd090402(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1397–1419

```
1396 Захват лямбды — [OldBuffer, NewBuffer, NumElements, NumElementsOld, Params]
1398 Вызывает RHICmdList.Transition({ FRHITransitionInfo(OldBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute), FRHITransitionInfo(NewBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
1404 Объявляет — uint32 OldArraySize = NumElementsOld / Params.NumArrays;
1405 Объявляет — uint32 NewArraySize = NumElements / Params.NumArrays;
1407 Вызывает RHICmdList.BeginUAVOverlap(NewBuffer.UAV)
1409 Объявляет — FMemcpyResourceParams MemcpyParams;
1410 Записывает в MemcpyParams.Count значение FMath::Min(NewArraySize, OldArraySize)
1412 Цикл — for (uint32 i = 0; i < Params.NumArrays; i++)
1414   Записывает в MemcpyParams.SrcOffset значение i * OldArraySize
1415   Записывает в MemcpyParams.DstOffset значение i * NewArraySize
1416   Вызывает MemcpyResource(RHICmdList, NewBuffer, OldBuffer, MemcpyParams, true)
1418 Вызывает RHICmdList.EndUAVOverlap(NewBuffer.UAV)
```

<a id="sym-1522802"></a>

## AddCopyBufferPass

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1429 · function

```
void AddCopyBufferPass(FRDGBuilder & GraphBuilder,const FBufferType & NewBuffer,const FBufferType & OldBuffer,uint32 ElementSize)
```

AST · строки 1429–1447

```
1431 Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("ResizeResourceIfNeeded-Copy"), [OldBuffer, NewBuffer, ElementSize](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.Transition({ FRHITransitionInfo(OldBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute), FRHITransitionInfo(NewBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute) }); // Copy data to new buffer FMemcpyResourceParams MemcpyParams; MemcpyParams.Count = FMath::Min(NewBuffer.NumBytes, OldBuffer.NumBytes) / ElementSize; MemcpyParams.SrcOffset = 0; MemcpyParams.DstOffset = 0; MemcpyResource(RHICmdList, NewBuffer, OldBuffer, MemcpyParams); })
```

<a id="sym-1522803"></a>

## AddCopyBufferPass::__anon0ccadd090502

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1433 · function

```
AddCopyBufferPass::__anon0ccadd090502(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1433–1446

```
1432 Захват лямбды — [OldBuffer, NewBuffer, ElementSize]
1434 Вызывает RHICmdList.Transition({ FRHITransitionInfo(OldBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::SRVCompute), FRHITransitionInfo(NewBuffer.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute) })
1440 Объявляет — FMemcpyResourceParams MemcpyParams;
1441 Записывает в MemcpyParams.Count значение FMath::Min(NewBuffer.NumBytes, OldBuffer.NumBytes) / ElementSize
1442 Записывает в MemcpyParams.SrcOffset значение 0
1443 Записывает в MemcpyParams.DstOffset значение 0
1445 Вызывает MemcpyResource(RHICmdList, NewBuffer, OldBuffer, MemcpyParams)
```

<a id="sym-1522804"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1449 · function

```
bool ResizeResourceIfNeeded(FRDGBuilder & GraphBuilder,FRWBufferStructured & Buffer,uint32 NumBytes,const TCHAR * DebugName)
```

AST · строки 1449–1474

```
1451 Объявляет — const uint32 BytesPerElement = 16;
1453 Вызывает checkf((NumBytes % BytesPerElement) == 0, TEXT("NumBytes (%u) must be a multiple of BytesPerElement (%u)"), NumBytes, BytesPerElement)
1455 Объявляет — uint32 NumElements = NumBytes / BytesPerElement;
1457 Если (Buffer.NumBytes == 0)
1459   Вызывает Buffer.Initialize(GraphBuilder.RHICmdList, DebugName, BytesPerElement, NumElements)
1460   Возвращает true
1462 Иначе
1462   Если (NumBytes != Buffer.NumBytes)
1464     Объявляет — FRWBufferStructured NewBuffer;
1465     Вызывает NewBuffer.Initialize(GraphBuilder.RHICmdList, DebugName, BytesPerElement, NumElements)
1467     Вызывает AddCopyBufferPass(GraphBuilder, NewBuffer, Buffer, BytesPerElement)
1469     Записывает в Buffer значение NewBuffer
1470     Возвращает true
1473 Возвращает false
```

<a id="sym-1522805"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1476 · function

```
bool ResizeResourceIfNeeded(FRDGBuilder & GraphBuilder,FRWByteAddressBuffer & Buffer,uint32 NumBytes,const TCHAR * DebugName)
```

AST · строки 1476–1498

```
1479 Вызывает check((NumBytes & 15) == 0)
1481 Если (Buffer.NumBytes == 0)
1483   Вызывает Buffer.Initialize(GraphBuilder.RHICmdList, DebugName, NumBytes)
1484   Возвращает true
1486 Иначе
1486   Если (NumBytes != Buffer.NumBytes)
1488     Объявляет — FRWByteAddressBuffer NewBuffer;
1489     Вызывает NewBuffer.Initialize(GraphBuilder.RHICmdList, DebugName, NumBytes)
1491     Вызывает AddCopyBufferPass(GraphBuilder, NewBuffer, Buffer, 4)
1493     Записывает в Buffer значение NewBuffer
1494     Возвращает true
1497 Возвращает false
```

<a id="sym-1522806"></a>

## ResizeResourceIfNeeded

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1500 · function

```
bool ResizeResourceIfNeeded(FRDGBuilder & GraphBuilder,FRWBuffer & Buffer,EPixelFormat Format,uint32 NumElements,const TCHAR * DebugName)
```

AST · строки 1500–1522

```
1502 Объявляет — const uint32 BytesPerElement = GPixelFormats[Format].BlockBytes;
1503 Объявляет — const uint32 NumBytes = BytesPerElement * NumElements;
1505 Если (Buffer.NumBytes == 0)
1507   Вызывает Buffer.Initialize(GraphBuilder.RHICmdList, DebugName, BytesPerElement, NumElements, Format)
1508   Возвращает true
1510 Иначе
1510   Если (NumBytes != Buffer.NumBytes)
1512     Объявляет — FRWBuffer NewBuffer;
1513     Вызывает NewBuffer.Initialize(GraphBuilder.RHICmdList, DebugName, BytesPerElement, NumElements, Format)
1515     Вызывает AddCopyBufferPass(GraphBuilder, NewBuffer, Buffer, BytesPerElement)
1517     Записывает в Buffer значение NewBuffer
1518     Возвращает true
1521 Возвращает false
```

<a id="sym-1522807"></a>

## FScatterUploadBuffer::Init

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1524 · function

```
void FScatterUploadBuffer::Init(uint32 NumElements,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

AST · строки 1524–1593

```
1526 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
1527 Записывает в NumScatters значение 0
1528 Записывает в MaxScatters значение NumElements
1529 Записывает в NumBytesPerElement значение InNumBytesPerElement
1530 Записывает в bFloat4Buffer значение bInFloat4Buffer
1532 Объявляет — const EBufferUsageFlags Usage = BUF_ShaderResource | BUF_Volatile | (bInFloat4Buffer ? BUF_None : BUF_ByteAddressBuffer);
1533 Объявляет — const uint32 TypeSize = bInFloat4Buffer ? 16 : 4;
1535 Объявляет — uint32 ScatterBytes = NumElements * sizeof( uint32 );
1536 Объявляет — uint32 ScatterBufferSize = FMath::RoundUpToPowerOfTwo( ScatterBytes );
1538 Объявляет — uint32 UploadBytes = NumElements * NumBytesPerElement;
1539 Объявляет — uint32 UploadBufferSize = FMath::RoundUpToPowerOfTwo( UploadBytes );
1541 Если (bUploadViaCreate)
1543   Если (ScatterBytes > ScatterDataSize || ScatterBufferSize < ScatterDataSize / 2)
1545     Вызывает FMemory::Free(ScatterData)
1546     Записывает в ScatterData значение (uint32*)FMemory::Malloc(ScatterBufferSize)
1547     Записывает в ScatterDataSize значение ScatterBufferSize
1550   Если (UploadBytes > UploadDataSize || UploadBufferSize < UploadDataSize / 2)
1552     Вызывает FMemory::Free(UploadData)
1553     Записывает в UploadData значение (uint8*)FMemory::Malloc(UploadBufferSize)
1554     Записывает в UploadDataSize значение UploadBufferSize
1557 Иначе
1559   Вызывает check(ScatterData == nullptr)
1560   Вызывает check(UploadData == nullptr)
1562   Если (ScatterBytes > ScatterBuffer.NumBytes || ScatterBufferSize < ScatterBuffer.NumBytes / 2)
1565     Вызывает ScatterBuffer.Release()
1566     Записывает в ScatterBuffer.NumBytes значение ScatterBufferSize
1568     Объявляет — const FRHIBufferCreateDesc ScatterBufferDesc = FRHIBufferCreateDesc::CreateStructured(DebugName, ScatterBuffer.NumBytes, sizeof(uint32)) .AddUsage(Usage);
1572     Записывает в ScatterBuffer.Buffer значение RHICmdList.CreateBuffer(ScatterBufferDesc)
1573     Записывает в ScatterBuffer.SRV значение RHICmdList.CreateShaderResourceView(ScatterBuffer.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(ScatterBuffer.Buffer))
1576   Если (UploadBytes > UploadBuffer.NumBytes || UploadBufferSize < UploadBuffer.NumBytes / 2)
1579     Вызывает UploadBuffer.Release()
1580     Записывает в UploadBuffer.NumBytes значение UploadBufferSize
1582     Объявляет — const FRHIBufferCreateDesc UploadBufferDesc = FRHIBufferCreateDesc::CreateStructured(DebugName, UploadBuffer.NumBytes, TypeSize) .AddUsage(Usage);
1586     Записывает в UploadBuffer.Buffer значение RHICmdList.CreateBuffer(UploadBufferDesc)
1587     Записывает в UploadBuffer.SRV значение RHICmdList.CreateShaderResourceView(UploadBuffer.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(UploadBuffer.Buffer))
1590   Записывает в ScatterData значение (uint32*)RHICmdList.LockBuffer(ScatterBuffer.Buffer, 0, ScatterBytes, RLM_WriteOnly)
1591   Записывает в UploadData значение (uint8*)RHICmdList.LockBuffer(UploadBuffer.Buffer, 0, UploadBytes, RLM_WriteOnly)
```

<a id="sym-1522808"></a>

## FScatterUploadBuffer::Init

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1595 · function

```
void FScatterUploadBuffer::Init(TArrayView<const uint32> ElementScatterOffsets,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

AST · строки 1595–1600

```
1597 Вызывает Init(ElementScatterOffsets.Num(), InNumBytesPerElement, bInFloat4Buffer, DebugName)
1598 Вызывает FMemory::ParallelMemcpy(ScatterData, ElementScatterOffsets.GetData(), ElementScatterOffsets.Num() * ElementScatterOffsets.GetTypeSize(), EMemcpyCachePolicy::StoreUncached)
1599 Записывает в NumScatters значение ElementScatterOffsets.Num()
```

<a id="sym-1522809"></a>

## FScatterUploadBuffer::InitPreSized

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1602 · function

```
void FScatterUploadBuffer::InitPreSized(uint32 NumElements,uint32 InNumBytesPerElement,bool bInFloat4Buffer,const TCHAR * DebugName)
```

AST · строки 1602–1606

```
1604 Вызывает Init(NumElements, InNumBytesPerElement, bInFloat4Buffer, DebugName)
1605 Записывает в NumScatters значение NumElements
```

<a id="sym-1522810"></a>

## FScatterUploadBuffer::ResourceUploadTo

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1609 · function

```
void FScatterUploadBuffer::ResourceUploadTo(FRHICommandList & RHICmdList,const ResourceType & DstBuffer)
```

AST · строки 1609–1706

```
1611 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FScatterUploadBuffer::ResourceUploadTo)
1613 Если (bUploadViaCreate)
1615   Вызывает ScatterBuffer.Release()
1616   Вызывает UploadBuffer.Release()
1618   Записывает в ScatterBuffer.NumBytes значение ScatterDataSize
1619   Записывает в UploadBuffer.NumBytes значение UploadDataSize
1621   Объявляет — const uint32 TypeSize = bFloat4Buffer ? 16 : 4;
1622   Объявляет — const EBufferUsageFlags Usage = EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Volatile | (bFloat4Buffer ? EBufferUsageFlags::None : EBufferUsageFlags::ByteAddressBuffer);
1625   Записывает в ScatterBuffer.Buffer значение UE::RHIResourceUtils::CreateBufferFromArray(RHICmdList, TEXT("ScatterResourceArray"), Usage, sizeof(uint32), ScatterData, ScatterDataSize)
1626   Записывает в ScatterBuffer.SRV значение RHICmdList.CreateShaderResourceView(ScatterBuffer.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(ScatterBuffer.Buffer))
1629   Записывает в UploadBuffer.Buffer значение UE::RHIResourceUtils::CreateBufferFromArray(RHICmdList, TEXT("ScatterUploadBuffer"), Usage, TypeSize, UploadData, UploadDataSize)
1630   Записывает в UploadBuffer.SRV значение RHICmdList.CreateShaderResourceView(UploadBuffer.Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(UploadBuffer.Buffer))
1633 Иначе
1635   Вызывает RHICmdList.UnlockBuffer(ScatterBuffer.Buffer)
1636   Вызывает RHICmdList.UnlockBuffer(UploadBuffer.Buffer)
1638   Записывает в ScatterData значение nullptr
1639   Записывает в UploadData значение nullptr
1642 Если (NumScatters == 0)
1644   Завершает вызов без значения
1647 Объявляет — const FScatterUploadConfig Config = GetScatterUploadConfig(NumBytesPerElement);
1648 Объявляет — const FScatterUploadDispatchConfig DispatchConfig = GetScatterUploadDispatchConfig(Config, NumScatters);
1650 Объявляет — EByteBufferResourceType ResourceTypeEnum;
1652 Объявляет — FScatterCopyCS::FParameters Parameters;
1653 Записывает в Parameters.Common.Size значение Config.NumThreadsPerScatter
1654 Записывает в Parameters.Common.SrcOffset значение 0
1655 Записывает в Parameters.Common.DstOffset значение 0
1656 Записывает в Parameters.NumScatters значение NumScatters
1658 Вызывает check(bFloat4Buffer || ResourceTypeTraits<ResourceType>::Type == EResourceType::BYTEBUFFER)
1660 Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::BYTEBUFFER)
1662   Если (Config.NumBytesPerThread == 16)
1664     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Uint4Aligned_Buffer
1666   Иначе
1668     Записывает в ResourceTypeEnum значение EByteBufferResourceType::Uint_Buffer
1670   Записывает в Parameters.UploadByteAddressBuffer значение UploadBuffer.SRV
1671   Записывает в Parameters.ScatterByteAddressBuffer значение ScatterBuffer.SRV
1672   Записывает в Parameters.Common.DstByteAddressBuffer значение DstBuffer.UAV
1674 Иначе
1674   Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::STRUCTURED_BUFFER)
1676     Записывает в ResourceTypeEnum значение EByteBufferResourceType::StructuredBuffer
1678     Записывает в Parameters.UploadStructuredBuffer4x значение UploadBuffer.SRV
1679     Записывает в Parameters.ScatterStructuredBuffer значение ScatterBuffer.SRV
1680     Записывает в Parameters.Common.DstStructuredBuffer4x значение DstBuffer.UAV
1682   Иначе
1682     Если (ResourceTypeTraits<ResourceType>::Type == EResourceType::BUFFER)
1684       Записывает в ResourceTypeEnum значение EByteBufferResourceType::Float4_Buffer
1686       Записывает в Parameters.UploadStructuredBuffer4x значение UploadBuffer.SRV
1687       Записывает в Parameters.ScatterStructuredBuffer значение ScatterBuffer.SRV
1688       Записывает в Parameters.Common.DstBuffer значение DstBuffer.UAV
1691 Объявляет — FByteBufferShader::FPermutationDomain PermutationVector;
1692 Вызывает PermutationVector.Set<FByteBufferShader::ResourceTypeDim>((int)ResourceTypeEnum)
1693 Вызывает PermutationVector.Set<FMemcpyCS::StructuredElementSizeDim>((int32)EByteBufferStructuredSize::Uint4)
1695 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FScatterCopyCS>(PermutationVector);
1697 Вызывает RHICmdList.BeginUAVOverlap(DstBuffer.UAV)
1699 Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, Parameters, DispatchConfig.GroupCountWrapped)
1701 Вызывает RHICmdList.EndUAVOverlap(DstBuffer.UAV)
1705 Вызывает UnsetShaderSRVs(RHICmdList, ComputeShader, ComputeShader.GetComputeShader())
```

<a id="sym-1522811"></a>

## MemsetResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1708 · prototype

```
void MemsetResource(FRHICommandList & RHICmdList,const FRWBufferStructured & DstBuffer,const FMemsetResourceParams & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522812"></a>

## MemsetResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1709 · prototype

```
void MemsetResource(FRHICommandList & RHICmdList,const FRWByteAddressBuffer & DstBuffer,const FMemsetResourceParams & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522813"></a>

## MemcpyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1711 · prototype

```
void MemcpyResource(FRHICommandList & RHICmdList,const FRWBuffer & DstBuffer,const FRWBuffer & SrcBuffer,const FMemcpyResourceParams & Params,bool bAlreadyInUAVOverlap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 524](symbols-1523.md#sym-1522763) · [строка 597](symbols-1523.md#sym-1522766) · [строка 1240](symbols-1523.md#sym-1522796) · [строка 1277](symbols-1523.md#sym-1522797)

<a id="sym-1522814"></a>

## MemcpyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1712 · prototype

```
void MemcpyResource(FRHICommandList & RHICmdList,const FRWBufferStructured & DstBuffer,const FRWBufferStructured & SrcBuffer,const FMemcpyResourceParams & Params,bool bAlreadyInUAVOverlap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 524](symbols-1523.md#sym-1522763) · [строка 597](symbols-1523.md#sym-1522766) · [строка 1240](symbols-1523.md#sym-1522796) · [строка 1277](symbols-1523.md#sym-1522797)

<a id="sym-1522815"></a>

## MemcpyResource

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1713 · prototype

```
void MemcpyResource(FRHICommandList & RHICmdList,const FRWByteAddressBuffer & DstBuffer,const FRWByteAddressBuffer & SrcBuffer,const FMemcpyResourceParams & Params,bool bAlreadyInUAVOverlap)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 524](symbols-1523.md#sym-1522763) · [строка 597](symbols-1523.md#sym-1522766) · [строка 1240](symbols-1523.md#sym-1522796) · [строка 1277](symbols-1523.md#sym-1522797)

<a id="sym-1522816"></a>

## FScatterUploadBuffer::ResourceUploadTo

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1715 · prototype

```
void FScatterUploadBuffer::ResourceUploadTo(FRHICommandList & RHICmdList,const FRWBuffer & DstBuffer,bool bFlush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522817"></a>

## FScatterUploadBuffer::ResourceUploadTo

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1716 · prototype

```
void FScatterUploadBuffer::ResourceUploadTo(FRHICommandList & RHICmdList,const FRWBufferStructured & DstBuffer,bool bFlush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522818"></a>

## FScatterUploadBuffer::ResourceUploadTo

Source/Runtime/RenderCore/Private/UnifiedBuffer.cpp, строка 1717 · prototype

```
void FScatterUploadBuffer::ResourceUploadTo(FRHICommandList & RHICmdList,const FRWByteAddressBuffer & DstBuffer,bool bFlush)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522819"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 19 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FVertexFactoryShaderParameters)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1522820"></a>

## GetSortedMaterialVertexFactoryTypes

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 26 · function

```
TArray<FVertexFactoryType * > & GetSortedMaterialVertexFactoryTypes()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static TArray<FVertexFactoryType*> Types;
29 Возвращает Types
```

<a id="sym-1522821"></a>

## GetVFTypeMap

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 32 · function

```
TMap<FHashedName,FVertexFactoryType * > & GetVFTypeMap()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static TMap<FHashedName, FVertexFactoryType*> VTTypeMap;
35 Возвращает VTTypeMap
```

<a id="sym-1522822"></a>

## FVertexInputStream::SetOnRHICommandList

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 38 · function

```
void FVertexInputStream::SetOnRHICommandList(FRHICommandList & RHICmdList) const
```

AST · строки 38–48

```
40 Если (bStreamSourceSlot)
42   Вызывает RHICmdList.SetStreamSourceSlot(StreamIndex, StreamSourceSlot, Offset)
44 Иначе
46   Вызывает RHICmdList.SetStreamSource(StreamIndex, VertexBuffer, Offset)
```

<a id="sym-1522823"></a>

## FVertexFactoryType::GetTypeList

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 53 · function

```
TLinkedList<FVertexFactoryType * > * & FVertexFactoryType::GetTypeList()
```

Границы Ctags · строки 53–56

```
55 Возвращает GVFTypeList
```

<a id="sym-1522824"></a>

## FVertexFactoryType::GetSortedMaterialTypes

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 58 · function

```
const TArray<FVertexFactoryType * > & FVertexFactoryType::GetSortedMaterialTypes()
```

Возвращает результат GetSortedMaterialVertexFactoryTypes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–61

```
60 Возвращает GetSortedMaterialVertexFactoryTypes()
```

<a id="sym-1522825"></a>

## FVertexFactoryType::GetVFByName

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 66 · function

```
FVertexFactoryType * FVertexFactoryType::GetVFByName(const FHashedName & VFName)
```

AST · строки 66–70

```
68 Объявляет — FVertexFactoryType** Type = GetVFTypeMap().Find(VFName);
69 Возвращает Type ? *Type : nullptr
```

<a id="sym-1522826"></a>

## FVertexFactoryType::UpdateReferencedUniformBufferNames

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 73 · function

```
void FVertexFactoryType::UpdateReferencedUniformBufferNames(const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

AST · строки 73–81

```
75 Вызывает ReferencedUniformBuffers.Empty()
76 Вызывает GenerateReferencedUniformBuffers(ShaderFilename, Name, ShaderFileToUniformBufferVariables, ReferencedUniformBuffers)
77 Если (IncludesFwdShaderFile())
79   Вызывает GenerateReferencedUniformBuffers(GetShaderFwdFilename(), Name, ShaderFileToUniformBufferVariables, ReferencedUniformBuffers)
```

<a id="sym-1522827"></a>

## FVertexFactoryType::Initialize

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 84 · function

```
void FVertexFactoryType::Initialize(const TMap<FString,TArray<const TCHAR * >> & ShaderFileToUniformBufferVariables)
```

AST · строки 84–100

```
86 Ветка препроцессора — #if WITH_EDITOR
87   Если (!FPlatformProperties::RequiresCookedData())
91     Цикл — for(TLinkedList<FVertexFactoryType*>::TIterator It(FVertexFactoryType::GetTypeList()); It; It.Next())
93       Объявляет — FVertexFactoryType* Type = *It;
94       Вызывает Type->UpdateReferencedUniformBufferNames(ShaderFileToUniformBufferVariables)
99 Записывает в bVertexFactoriesInitialized значение true
```

<a id="sym-1522828"></a>

## FVertexFactoryType::FVertexFactoryType

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 102 · function

```
FVertexFactoryType::FVertexFactoryType(const TCHAR * InName,const TCHAR * InShaderFilename,EVertexFactoryFlags InFlags,ConstructParametersType InConstructParameters,GetParameterTypeLayoutType InGetParameterTypeLayout,GetParameterTypeElementShaderBindingsType InGetParameterTypeElementShaderBindings,GetPSOPrecacheVertexFetchElementsType InGetPSOPrecacheVertexFetchElements,ShouldCacheType InShouldCache,ModifyCompilationEnvironmentType InModifyCompilationEnvironment,ValidateCompiledResultType InValidateCompiledResult)
```

AST · строки 102–161

```
115 Инициализирует — : Name(InName), ShaderFilename(InShaderFilename), TypeName(InName), HashedName(TypeName), Flags(InFlags), ConstructParameters(InConstructParameters), GetParameterTypeLayout(InGetParameterTypeLayout), GetParameterTypeElementShaderBindings(InGetParameterTypeElementShaderBindings), GetPSOPrecacheVertexFetchElements(InGetPSOPrecacheVertexFetchElements), ShouldCacheRef(InShouldCache), #if WITH_EDITOR ModifyCompilationEnvironmentRef(InModifyCompilationEnvironment), ValidateCompiledResultRef(InValidateCompiledResult), #endif // WITH_EDITOR GlobalListLink(this)
133 Вызывает check(CheckVirtualShaderFilePath(InShaderFilename))
135 Вызывает checkf(FPaths::GetExtension(InShaderFilename) == TEXT("ush"), TEXT("Incorrect virtual shader path extension for vertex factory shader header '%s': Only .ush files should be included."), InShaderFilename)
139 Если (IncludesFwdShaderFile())
141   Записывает в ShaderFwdFilename значение FPaths::GetBaseFilename(InShaderFilename, false) + TEXT("Fwd.ush")
142   Вызывает check(CheckVirtualShaderFilePath(ShaderFwdFilename))
147 Вызывает checkf(!bVertexFactoriesInitialized, TEXT("VF type was loaded after engine init, use ELoadingPhase::PostConfigInit on your module to cause it to load earlier."))
150 Вызывает GlobalListLink.LinkHead(GetTypeList())
151 Вызывает GetVFTypeMap().Add(HashedName, this)
153 Если (IsUsedWithMaterials())
155   Объявляет — TArray<FVertexFactoryType*>& SortedTypes = GetSortedMaterialVertexFactoryTypes();
156   Объявляет — const int32 SortedIndex = Algo::LowerBoundBy(SortedTypes, HashedName, [](const FVertexFactoryType* InType) { return InType->GetHashedName(); });
157   Вызывает SortedTypes.Insert(this, SortedIndex)
160 Операция — ++NumVertexFactories
```

<a id="sym-1522829"></a>

## FVertexFactoryType::FVertexFactoryType::__anonfc421b010102

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 156 · function

```
FVertexFactoryType::FVertexFactoryType::__anonfc421b010102(const FVertexFactoryType* InType)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — []
156 Возвращает InType->GetHashedName()
```

<a id="sym-1522830"></a>

## FVertexFactoryType::~FVertexFactoryType

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 163 · function

```
FVertexFactoryType::~FVertexFactoryType()
```

AST · строки 163–178

```
165 Вызывает GlobalListLink.Unlink()
166 Вызывает verify(GetVFTypeMap().Remove(HashedName) == 1)
168 Если (IsUsedWithMaterials())
170   Объявляет — TArray<FVertexFactoryType*>& SortedTypes = GetSortedMaterialVertexFactoryTypes();
171   Объявляет — const int32 SortedIndex = Algo::BinarySearchBy(SortedTypes, HashedName, [](const FVertexFactoryType* InType) { return InType->GetHashedName(); });
172   Вызывает check(SortedIndex != INDEX_NONE)
173   Вызывает SortedTypes.RemoveAt(SortedIndex)
176 Вызывает check(NumVertexFactories > 0u)
177 Операция — --NumVertexFactories
```

<a id="sym-1522831"></a>

## FVertexFactoryType::~FVertexFactoryType::__anonfc421b010202

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 171 · function

```
FVertexFactoryType::~FVertexFactoryType::__anonfc421b010202(const FVertexFactoryType* InType)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Возвращает InType->GetHashedName()
```

<a id="sym-1522832"></a>

## FVertexFactoryType::CheckManualVertexFetchSupport

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 180 · function

```
bool FVertexFactoryType::CheckManualVertexFetchSupport(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 180–184

```
182 Вызывает check(InFeatureLevel != ERHIFeatureLevel::Num)
183 Возвращает (InFeatureLevel > ERHIFeatureLevel::ES3_1) && RHISupportsManualVertexFetch(GShaderPlatformForFeatureLevel[InFeatureLevel])
```

<a id="sym-1522833"></a>

## FVertexFactoryType::GetSourceHash

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 187 · function

```
const FSHAHash & FVertexFactoryType::GetSourceHash(EShaderPlatform ShaderPlatform) const
```

Границы Ctags · строки 187–190

```
189 Возвращает GetShaderFileHash(GetShaderFilename(), ShaderPlatform)
```

<a id="sym-1522834"></a>

## operator <<

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 192 · function

```
FArchive & operator <<(FArchive & Ar,FVertexFactoryType * & TypeRef)
```

Границы Ctags · строки 192–206

```
194 Если (Ar.IsSaving())
196   Объявляет — FName TypeName = TypeRef ? FName(TypeRef->GetName()) : NAME_None;
197   Операция — Ar << TypeName
199 Иначе
199   Если (Ar.IsLoading())
201     Объявляет — FName TypeName = NAME_None;
202     Операция — Ar << TypeName
203     Записывает в TypeRef значение FindVertexFactoryType(TypeName)
205 Возвращает Ar
```

<a id="sym-1522835"></a>

## FindVertexFactoryType

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 208 · function

```
FVertexFactoryType * FindVertexFactoryType(const FHashedName & TypeName)
```

Возвращает результат FVertexFactoryType::GetVFByName с аргументами TypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает FVertexFactoryType::GetVFByName(TypeName)
```

<a id="sym-1522836"></a>

## FVertexFactoryTypeDependency::RefreshCachedSourceHash

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 213 · function

```
void FVertexFactoryTypeDependency::RefreshCachedSourceHash(EShaderPlatform ShaderPlatform)
```

AST · строки 213–222

```
215 Объявляет — const FVertexFactoryType* VertexFactory = FindVertexFactoryType(VertexFactoryTypeName);
216 Если (!VertexFactory)
218   Записывает в VFSourceHash значение FSHAHash()
219   Завершает вызов без значения
221 Записывает в VFSourceHash значение VertexFactory->GetSourceHash(ShaderPlatform)
```

<a id="sym-1522837"></a>

## FVertexFactoryTypeDependency::Save

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 225 · function

```
void FVertexFactoryTypeDependency::Save(FCbWriter & Writer) const
```

AST · строки 225–231

```
227 Вызывает Writer.BeginArray()
228 Операция — Writer << VertexFactoryTypeName
229 Операция — Writer << VFSourceHash
230 Вызывает Writer.EndArray()
```

<a id="sym-1522838"></a>

## FVertexFactoryTypeDependency::TryLoad

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 233 · function

```
bool FVertexFactoryTypeDependency::TryLoad(FCbFieldView Field)
```

AST · строки 233–246

```
235 Записывает в *this значение FVertexFactoryTypeDependency()
236 Объявляет — FCbFieldViewIterator ElementField(Field.CreateViewIterator());
237 Если (!LoadFromCompactBinary(ElementField++, VertexFactoryTypeName))
239   Возвращает false
241 Если (!LoadFromCompactBinary(ElementField++, VFSourceHash))
243   Возвращает false
245 Возвращает true
```

<a id="sym-1522839"></a>

## LoadFromCompactBinary

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 248 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FVertexFactoryTypeDependency & OutValue)
```

Возвращает результат OutValue.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает OutValue.TryLoad(Field)
```

<a id="sym-1522840"></a>

## FVertexFactory::~FVertexFactory

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 254 · prototype

```
FVertexFactory::~FVertexFactory()
```

Явное объявление · строки 254–254

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522841"></a>

## FVertexFactory::GetStreams

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 256 · function

```
void FVertexFactory::GetStreams(ERHIFeatureLevel::Type InFeatureLevel,EVertexInputStreamType VertexStreamType,FVertexInputStreamArray & OutVertexStreams) const
```

AST · строки 256–314

```
258 Вызывает check(IsInitialized())
259 Если (VertexStreamType == EVertexInputStreamType::Default)
261   Объявляет — const bool bSupportsVertexFetch = SupportsManualVertexFetch(InFeatureLevel);
263   Цикл — for (int32 StreamIndex = 0; StreamIndex < Streams.Num(); StreamIndex++)
265     Объявляет — const FVertexStream& Stream = Streams[StreamIndex];
268     Если (EnumHasAnyFlags(Stream.VertexStreamUsage, EVertexStreamUsage::ManualFetch) && bSupportsVertexFetch)
270       Переходит к следующей итерации — continue;
274     Если (EnumHasAnyFlags(Stream.VertexStreamUsage, EVertexStreamUsage::Overridden))
276       Переходит к следующей итерации — continue;
280     Если (!Stream.VertexBuffer || !Stream.VertexBuffer->IsInitialized())
282       Вызывает OutVertexStreams.Add(FVertexInputStream(StreamIndex, 0, nullptr))
284     Иначе
286       Вызывает OutVertexStreams.Add(FVertexInputStream(StreamIndex, Stream.Offset, Stream.VertexBuffer->VertexBufferRHI))
290 Иначе
290   Если (VertexStreamType == EVertexInputStreamType::PositionOnly)
293     Цикл — for (int32 StreamIndex = 0; StreamIndex < PositionStream.Num(); StreamIndex++)
295       Объявляет — const FVertexStream& Stream = PositionStream[StreamIndex];
296       Вызывает check(Stream.VertexBuffer->IsInitialized())
297       Вызывает OutVertexStreams.Add(FVertexInputStream(StreamIndex, Stream.Offset, Stream.VertexBuffer->VertexBufferRHI))
300   Иначе
300     Если (VertexStreamType == EVertexInputStreamType::PositionAndNormalOnly)
303       Цикл — for (int32 StreamIndex = 0; StreamIndex < PositionAndNormalStream.Num(); StreamIndex++)
305         Объявляет — const FVertexStream& Stream = PositionAndNormalStream[StreamIndex];
306         Вызывает check(Stream.VertexBuffer->IsInitialized())
307         Вызывает OutVertexStreams.Add(FVertexInputStream(StreamIndex, Stream.Offset, Stream.VertexBuffer->VertexBufferRHI))
310     Иначе
```

<a id="sym-1522842"></a>

## FVertexFactory::OffsetInstanceStreams

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 316 · function

```
void FVertexFactory::OffsetInstanceStreams(uint32 InstanceOffset,EVertexInputStreamType VertexStreamType,FVertexInputStreamArray & VertexStreams) const
```

AST · строки 316–338

```
318 Объявляет — const TArrayView<const FVertexStream>& StreamArray = VertexStreamType == EVertexInputStreamType::PositionOnly ? MakeArrayView(PositionStream) : ( VertexStreamType == EVertexInputStreamType::PositionAndNormalOnly ? MakeArrayView(PositionAndNormalStream) : /*VertexStreamType == EVertexInputStreamType::Default*/ MakeArrayView(Streams));
323 Цикл — for (int32 StreamIndex = 0; StreamIndex < StreamArray.Num(); StreamIndex++)
325   Объявляет — const FVertexStream& Stream = StreamArray[StreamIndex];
327   Если (EnumHasAnyFlags(EVertexStreamUsage::Instancing, Stream.VertexStreamUsage))
329     Цикл — for (int32 BindingIndex = 0; BindingIndex < VertexStreams.Num(); BindingIndex++)
331       Если (VertexStreams[BindingIndex].StreamIndex == StreamIndex)
333         Записывает в VertexStreams[BindingIndex].Offset значение Stream.Offset + Stream.Stride * InstanceOffset
```

<a id="sym-1522843"></a>

## FVertexFactory::ReleaseRHI

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 340 · function

```
void FVertexFactory::ReleaseRHI()
```

AST · строки 340–348

```
342 Вызывает Declaration.SafeRelease()
343 Вызывает PositionDeclaration.SafeRelease()
344 Вызывает PositionAndNormalDeclaration.SafeRelease()
345 Вызывает Streams.Empty()
346 Вызывает PositionStream.Empty()
347 Вызывает PositionAndNormalStream.Empty()
```

<a id="sym-1522844"></a>

## FVertexFactory::AddPrimitiveIdStreamElement

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 350 · function

```
bool FVertexFactory::AddPrimitiveIdStreamElement(EVertexInputStreamType InputStreamType,FVertexDeclarationElementList & Elements,uint8 AttributeIndex,uint8 AttributeIndex_Mobile)
```

AST · строки 350–380

```
352 Если (GetType()->SupportsPrimitiveIdStream() && UseGPUScene(GMaxRHIShaderPlatform))
355   Вызывает check(AttributeIndex_Mobile == 0xff || AttributeIndex == AttributeIndex_Mobile)
357   Если (GMaxRHIFeatureLevel > ERHIFeatureLevel::ES3_1 || AttributeIndex_Mobile != 0xff)
360     Объявляет — int32 AddedStreamIndex = 0;
361     Если (!PlatformGPUSceneUsesUniformBufferView(GMaxRHIShaderPlatform))
364       Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&GPrimitiveIdDummy, 0, 0, 0u, VET_UInt, EVertexStreamUsage::Instancing), AttributeIndex, InputStreamType))
365       Записывает в AddedStreamIndex значение Elements.Last().StreamIndex
368     Вызывает SetPrimitiveIdStreamIndex(GMaxRHIFeatureLevel, InputStreamType, AddedStreamIndex)
370     Если (GIsEditor && (AttributeIndex_Mobile != 0xff && GMaxRHIFeatureLevel != ERHIFeatureLevel::ES3_1))
372       Вызывает SetPrimitiveIdStreamIndex(ERHIFeatureLevel::ES3_1, InputStreamType, AddedStreamIndex)
376   Возвращает true
379 Возвращает false
```

<a id="sym-1522845"></a>

## FVertexFactory::AccessStreamComponent

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 382 · function

```
FVertexElement FVertexFactory::AccessStreamComponent(const FVertexStreamComponent & Component,uint8 AttributeIndex,EVertexInputStreamType InputStreamType)
```

AST · строки 382–396

```
384 Если (InputStreamType == EVertexInputStreamType::PositionOnly)
386   Возвращает AccessStreamComponent(Component, AttributeIndex, PositionStream)
388 Иначе
388   Если (InputStreamType == EVertexInputStreamType::PositionAndNormalOnly)
390     Возвращает AccessStreamComponent(Component, AttributeIndex, PositionAndNormalStream)
392   Иначе
394     Возвращает AccessStreamComponent(Component, AttributeIndex, Streams)
```

<a id="sym-1522846"></a>

## FVertexFactory::InitDeclaration

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 398 · function

```
void FVertexFactory::InitDeclaration(const FVertexDeclarationElementList & Elements,EVertexInputStreamType StreamType)
```

AST · строки 398–414

```
401 Если (StreamType == EVertexInputStreamType::PositionOnly)
403   Записывает в PositionDeclaration значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
405 Иначе
405   Если (StreamType == EVertexInputStreamType::PositionAndNormalOnly)
407     Записывает в PositionAndNormalDeclaration значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
409   Иначе
412     Записывает в Declaration значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1522847"></a>

## FPrimitiveIdDummyBuffer::InitRHI

Source/Runtime/RenderCore/Private/VertexFactory.cpp, строка 416 · function

```
void FPrimitiveIdDummyBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 416–430

```
419 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("FPrimitiveIdDummyBuffer"), sizeof(uint32)) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask);
424 Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateBufferZeroed(RHICmdList, CreateDesc)
425 Записывает в VertexBufferSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_UINT))
```

<a id="sym-1522848"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/RenderCore/Private/VirtualTexturing.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogVirtualTexturing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1522849"></a>

## FVTProducerDescription::FVTProducerDescription

Source/Runtime/RenderCore/Private/VirtualTexturing.cpp, строка 11 · function

```
FVTProducerDescription::FVTProducerDescription()
```

AST · строки 11–13

```
12 Инициализирует — : Priority(EVTProducerPriority::Normal)
13 Пустое тело функции.
```

<a id="sym-1522850"></a>

## FVirtualTextureLocalTileRequest::ValidatePriorities

Source/Runtime/RenderCore/Private/VirtualTexturing.cpp, строка 18 · function

```
void FVirtualTextureLocalTileRequest::ValidatePriorities() const
```

AST · строки 18–24

```
20 Операция — static_assert(static_cast<uint64>(EVTProducerPriority::Count) <= (1 << 3), "EVTProducerPriority should be packable on 3 bits");
21 Операция — static_assert(static_cast<uint64>(EVTInvalidatePriority::Count) <= (1 << 1), "EVTInvalidatePriority should be packable on 1 bit");
22 Вызывает checkSlow(ProducerPriority < (1 << 3))
23 Вызывает checkSlow(InvalidatePriority < (1 << 1))
```

<a id="sym-1522851"></a>

## FVisualizeTexture::ParseCommands

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 17 · function

```
void FVisualizeTexture::ParseCommands(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 17–292

```
19 Ветка препроцессора — #if SUPPORTS_VISUALIZE_TEXTURE
21   Объявляет — ECommand Command = ECommand::Unknown;
22   Объявляет — int32 ViewId = 0;
23   Объявляет — FString ViewName;
24   Объявляет — FString RDGResourceName;
25   Объявляет — TOptional<uint32> ResourceVersion;
26   Объявляет — TOptional<FWildcardString> ResourceListWildCard;
28   Объявляет — FString FirstParameter = FParse::Token(Cmd, 0);
31   Если (FirstParameter.IsEmpty())
35   Иначе
35     Если (FChar::IsDigit(**FirstParameter))
37       Записывает в Command значение ECommand::DisableVisualization
39     Иначе
39       Если (FirstParameter == TEXT("help"))
41         Записывает в Command значение ECommand::DisplayHelp
43       Иначе
43         Если (FirstParameter == TEXT("pool"))
45           Записывает в Command значение ECommand::DisplayPoolResourceList
47         Иначе
47           Если (FirstParameter.StartsWith(TEXT("view=")))
49             Если (FirstParameter.Len() == 5)
52               Записывает в Command значение ECommand::SetViewId
53               Записывает в ViewId значение 0
55             Иначе
55               Если (FirstParameter[5] == TEXT('?'))
57                 Записывает в Command значение ECommand::DisplayViewList
59               Иначе
61                 Записывает в Command значение ECommand::SetViewId
64                 Объявляет — TCHAR* EndOfNumber;
65                 Записывает в ViewId значение FCString::Strtoi(&FirstParameter[5], &EndOfNumber, 0)
66                 Если (EndOfNumber - &FirstParameter[0] != FirstParameter.Len())
69                   Записывает в ViewId значение 0
70                   Записывает в ViewName значение FirstParameter.Right(FirstParameter.Len() - 5)
74           Иначе
76             Объявляет — const TCHAR* AfterAt = *FirstParameter;
78             Цикл с условием — while (*AfterAt != 0 && *AfterAt != TCHAR('@'))
80               Операция — ++AfterAt
83             Если (*AfterAt == TCHAR('@'))
85               Записывает в RDGResourceName значение FirstParameter.Left(AfterAt - *FirstParameter)
86               Записывает в ResourceVersion значение FCString::Atoi(AfterAt + 1)
88             Иначе
90               Записывает в RDGResourceName значение FirstParameter
93             Если (RDGResourceName.Contains(TEXT("*")))
95               Записывает в ResourceListWildCard значение FWildcardString(RDGResourceName)
96               Записывает в Command значение ECommand::DisplayResourceList
98             Иначе
100               Записывает в Command значение ECommand::VisualizeResource
101               Вызывает Visualize(RDGResourceName, ResourceVersion)
106   Если (Command == ECommand::Unknown)
108     Вызывает FVisualizeTexture::DisplayHelp(Ar)
109     Вызывает DisplayResourceListToLog(TOptional<FWildcardString>())
111   Иначе
111     Если (Command == ECommand::DisplayHelp)
113       Вызывает FVisualizeTexture::DisplayHelp(Ar)
115     Иначе
115       Если (Command == ECommand::DisableVisualization)
117         Вызывает Visualize({})
119       Иначе
119         Если (Command == ECommand::VisualizeResource)
121           Записывает в Config значение {}
122           Вызывает Visualize(RDGResourceName, ResourceVersion)
123           Цикл — for (;;)
125             Объявляет — FString Parameter = FParse::Token(Cmd, 0);
127             Если (Parameter.IsEmpty())
129               Выходит из ближайшего цикла или switch — break;
131             Иначе
131               Если (Parameter == TEXT("uv0"))
133                 Записывает в Config.InputUVMapping значение EInputUVMapping::LeftTop
135               Иначе
135                 Если (Parameter == TEXT("uv1"))
137                   Записывает в Config.InputUVMapping значение EInputUVMapping::Whole
139                 Иначе
139                   Если (Parameter == TEXT("uv2"))
141                     Записывает в Config.InputUVMapping значение EInputUVMapping::PixelPerfectCenter
143                   Иначе
143                     Если (Parameter == TEXT("pip"))
145                       Записывает в Config.InputUVMapping значение EInputUVMapping::PictureInPicture
147                     Иначе
147                       Если (Parameter == TEXT("bmp"))
149                         Обновляет Config.Flags операцией |= с EFlags::SaveBitmap
151                       Иначе
151                         Если (Parameter == TEXT("stencil"))
153                           Обновляет Config.Flags операцией |= с EFlags::SaveBitmapAsStencil
155                         Иначе
155                           Если (Parameter == TEXT("frac"))
157                             Записывает в Config.ShaderOp значение EShaderOp::Frac
159                           Иначе
159                             Если (Parameter == TEXT("sat"))
161                               Записывает в Config.ShaderOp значение EShaderOp::Saturate
163                             Иначе
163                               Если (Parameter.Left(3) == TEXT("mip"))
165                                 Вызывает Parameter.RightInline(Parameter.Len() - 3, EAllowShrinking::No)
166                                 Записывает в Config.MipIndex значение FCString::Atoi(*Parameter)
168                               Иначе
168                                 Если (Parameter.Left(5) == TEXT("index"))
170                                   Вызывает Parameter.RightInline(Parameter.Len() - 5, EAllowShrinking::No)
171                                   Записывает в Config.ArrayIndex значение FCString::Atoi(*Parameter)
174                                 Иначе
174                                   Если (Parameter.Left(3) == TEXT("rgb") || Parameter.Left(1) == TEXT("a") || Parameter.Left(1) == TEXT("r") || Parameter.Left(1) == TEXT("g") || Parameter.Left(1) == TEXT("b") || Parameter.Left(1) == TEXT("*") || Parameter.Left(1) == TEXT("/"))
182                                     Записывает в Config.SingleChannel значение -1
184                                     Если (Parameter.Left(3) == TEXT("rgb"))
186                                       Вызывает Parameter.RightInline(Parameter.Len() - 3, EAllowShrinking::No)
188                                     Иначе
188                                       Если (Parameter.Left(1) == TEXT("r"))
188                                         Записывает в Config.SingleChannel значение 0
189                                       Иначе
189                                         Если (Parameter.Left(1) == TEXT("g"))
189                                           Записывает в Config.SingleChannel значение 1
190                                         Иначе
190                                           Если (Parameter.Left(1) == TEXT("b"))
190                                             Записывает в Config.SingleChannel значение 2
191                                           Иначе
191                                             Если (Parameter.Left(1) == TEXT("a"))
191                                               Записывает в Config.SingleChannel значение 3
192                                     Если (Config.SingleChannel >= 0)
194                                       Вызывает Parameter.RightInline(Parameter.Len() - 1, EAllowShrinking::No)
195                                       Записывает в Config.SingleChannelMul значение 1.0f
196                                       Записывает в Config.RGBMul значение 0.0f
199                                     Объявляет — float Mul = 1.0f;
202                                     Если (Parameter.Left(1) == TEXT("*"))
204                                       Вызывает Parameter.RightInline(Parameter.Len() - 1, EAllowShrinking::No)
205                                       Записывает в Mul значение FCString::Atof(*Parameter)
207                                     Иначе
207                                       Если (Parameter.Left(1) == TEXT("/"))
209                                         Вызывает Parameter.RightInline(Parameter.Len() - 1, EAllowShrinking::No)
210                                         Записывает в Mul значение 1.0f / FCString::Atof(*Parameter)
212                                     Обновляет Config.RGBMul операцией *= с Mul
213                                     Обновляет Config.SingleChannelMul операцией *= с Mul
214                                     Обновляет Config.AMul операцией *= с Mul
216                                   Иначе
218                                     Вызывает Ar.Logf(TEXT("Error: parameter \"%s\" not recognized"), *Parameter)
223         Иначе
223           Если (Command == ECommand::DisplayPoolResourceList)
225             Объявляет — ESortBy SortBy = ESortBy::Index;
227             Цикл — for (;;)
229               Объявляет — FString Parameter = FParse::Token(Cmd, 0);
231               Если (Parameter.IsEmpty())
233                 Выходит из ближайшего цикла или switch — break;
235               Иначе
235                 Если (Parameter == TEXT("byname"))
237                   Записывает в SortBy значение ESortBy::Name
239                 Иначе
239                   Если (Parameter == TEXT("bysize"))
241                     Записывает в SortBy значение ESortBy::Size
243                   Иначе
245                     Вызывает Ar.Logf(TEXT("Error: parameter \"%s\" not recognized"), *Parameter)
249             Вызывает DisplayPoolResourceListToLog(SortBy)
251           Иначе
251             Если (Command == ECommand::DisplayResourceList)
253               Объявляет — bool bListAllocated = false;
254               Объявляет — ESortBy SortBy = ESortBy::Index;
256               Цикл — for (;;)
258                 Объявляет — FString Parameter = FParse::Token(Cmd, 0);
260                 Если (Parameter.IsEmpty())
262                   Выходит из ближайшего цикла или switch — break;
264                 Иначе
266                   Вызывает Ar.Logf(TEXT("Error: parameter \"%s\" not recognized"), *Parameter)
270               Вызывает DisplayResourceListToLog(ResourceListWildCard)
272             Иначе
272               Если (Command == ECommand::DisplayViewList)
274                 Вызывает DisplayViewListToLog()
276               Иначе
276                 Если (Command == ECommand::SetViewId)
278                   Записывает в Requested.ViewUniqueId значение ViewId
279                   Записывает в Requested.ViewName значение ViewName
281                 Иначе
283                   Вызывает unimplemented()
287   Если (State == EState::Inactive)
289     Записывает в State значение EState::TrackResources
```

<a id="sym-1522852"></a>

## FVisualizeTexture::DebugLogOnCrash

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 294 · function

```
void FVisualizeTexture::DebugLogOnCrash()
```

AST · строки 294–300

```
296 Ветка препроцессора — #if SUPPORTS_VISUALIZE_TEXTURE
297   Вызывает DisplayPoolResourceListToLog(ESortBy::Size)
298   Вызывает DisplayResourceListToLog(TOptional<FWildcardString>())
```

<a id="sym-1522853"></a>

## FVisualizeTexture::GetTextureInfos_GameThread

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 302 · function

```
void FVisualizeTexture::GetTextureInfos_GameThread(TArray<FString> & Infos) const
```

AST · строки 302–325

```
304 Вызывает check(IsInGameThread())
305 Вызывает FlushRenderingCommands()
307 Цикл — for (uint32 Index = 0, Num = GRenderTargetPool.GetElementCount(); Index < Num; ++Index)
309   Объявляет — FPooledRenderTarget* RenderTarget = GRenderTargetPool.GetElementById(Index);
311   Если (!RenderTarget)
313     Переходит к следующей итерации — continue;
316   Объявляет — FPooledRenderTargetDesc Desc = RenderTarget->GetDesc();
317   Объявляет — uint32 SizeInKB = (RenderTarget->ComputeMemorySize() + 1023) / 1024;
318   Объявляет — FString Entry = FString::Printf(TEXT("%s %d %s %d"), *Desc.GenerateInfoString(), Index + 1, Desc.DebugName ? Desc.DebugName : TEXT("<Unnamed>"), SizeInKB);
323   Вызывает Infos.Add(Entry)
```

<a id="sym-1522854"></a>

## FVisualizeTexture::DisplayHelp

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 331 · function

```
void FVisualizeTexture::DisplayHelp(FOutputDevice & Ar)
```

AST · строки 331–373

```
333 Вызывает Ar.Logf(TEXT("VisualizeTexture/Vis <RDGResourceNameWildcard>:"))
334 Вызывает Ar.Logf(TEXT("  Lists all RDG resource names with wildcard filtering."))
335 Вызывает Ar.Logf(TEXT(""))
336 Вызывает Ar.Logf(TEXT("VisualizeTexture/Vis <RDGResourceName>[@<Version>] [<Mode>] [PIP/UV0/UV1/UV2] [BMP] [FRAC/SAT] [FULL]:"))
337 Вызывает Ar.Logf(TEXT("  RDGResourceName = Name of the resource set when creating it with RDG."))
338 Вызывает Ar.Logf(TEXT("  Version = Integer to specify a specific intermediate version."))
339 Вызывает Ar.Logf(TEXT("  Mode (examples):"))
340 Вызывает Ar.Logf(TEXT("    RGB      = RGB in range 0..1 (default)"))
341 Вызывает Ar.Logf(TEXT("    *8       = RGB * 8"))
342 Вызывает Ar.Logf(TEXT("    A        = alpha channel in range 0..1"))
343 Вызывает Ar.Logf(TEXT("    R        = red channel in range 0..1"))
344 Вызывает Ar.Logf(TEXT("    G        = green channel in range 0..1"))
345 Вызывает Ar.Logf(TEXT("    B        = blue channel in range 0..1"))
346 Вызывает Ar.Logf(TEXT("    A*16     = Alpha * 16"))
347 Вызывает Ar.Logf(TEXT("    RGB/2    = RGB / 2"))
348 Вызывает Ar.Logf(TEXT("  SubResource:"))
349 Вызывает Ar.Logf(TEXT("    MIP5     = Mip level 5 (0 is default)"))
350 Вызывает Ar.Logf(TEXT("    INDEX5   = Array Element 5 (0 is default)"))
351 Вызывает Ar.Logf(TEXT("  InputMapping:"))
352 Вызывает Ar.Logf(TEXT("    PIP      = like UV1 but as picture in picture with normal rendering  (default)"))
353 Вызывает Ar.Logf(TEXT("    UV0      = UV in left top"))
354 Вызывает Ar.Logf(TEXT("    UV1      = full texture"))
355 Вызывает Ar.Logf(TEXT("    UV2      = pixel perfect centered"))
356 Вызывает Ar.Logf(TEXT("  Flags:"))
357 Вызывает Ar.Logf(TEXT("    BMP      = save out bitmap to the screenshots folder (not on console, normalized)"))
358 Вызывает Ar.Logf(TEXT("    STENCIL  = Stencil normally displayed in alpha channel of depth.  This option is used for BMP to get a stencil only BMP."))
359 Вызывает Ar.Logf(TEXT("    FRAC     = use frac() in shader (default)"))
360 Вызывает Ar.Logf(TEXT("    SAT      = use saturate() in shader"))
361 Вызывает Ar.Logf(TEXT(""))
362 Вызывает Ar.Logf(TEXT("VisualizeTexture/Vis 0"))
363 Вызывает Ar.Logf(TEXT("  Stops visualizing a resource."))
364 Вызывает Ar.Logf(TEXT(""))
365 Вызывает Ar.Logf(TEXT("VisualizeTexture/Vis pool [BYNAME/BYSIZE]:"))
366 Вызывает Ar.Logf(TEXT("  Shows list of all resources in the pool."))
367 Вызывает Ar.Logf(TEXT("  BYNAME   = sort pool list by name"))
368 Вызывает Ar.Logf(TEXT("  BYSIZE   = show pool list by size"))
369 Вызывает Ar.Logf(TEXT(""))
370 Вызывает Ar.Logf(TEXT("VisualizeTexture/Vis view=[ID/NAME]"))
371 Вызывает Ar.Logf(TEXT("  Unique ID or name of view to visualize textures from, \"view=?\" to dump list of available views"))
372 Вызывает Ar.Logf(TEXT(""))
```

<a id="sym-1522855"></a>

## FVisualizeTexture::DisplayPoolResourceListToLog

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 375 · function

```
void FVisualizeTexture::DisplayPoolResourceListToLog(FVisualizeTexture::ESortBy SortBy)
```

AST · строки 375–485

```
377 Операция — struct FSortedLines { FString Line; int32 SortIndex = 0; uint32 PoolIndex = 0; bool operator < (const FSortedLines& B) const { // first large ones if (SortIndex < B.SortIndex) { return true; } if (SortIndex > B.SortIndex) { return false; } return Line < B.Line; } }
399 Объявляет — TArray<FSortedLines> SortedLines;
401 Цикл — for (uint32 Index = 0, Num = GRenderTargetPool.GetElementCount(); Index < Num; ++Index)
403   Объявляет — FPooledRenderTarget* RenderTarget = GRenderTargetPool.GetElementById(Index);
405   Если (!RenderTarget)
407     Переходит к следующей итерации — continue;
410   Объявляет — const FPooledRenderTargetDesc Desc = RenderTarget->GetDesc();
412   Объявляет — const uint32 SizeInKB = (RenderTarget->ComputeMemorySize() + 1023) / 1024;
414   Объявляет — FString UnusedStr;
416   Если (RenderTarget->GetUnusedForNFrames() > 0)
418     Записывает в UnusedStr значение FString::Printf(TEXT(" unused(%d)"), RenderTarget->GetUnusedForNFrames())
421   Объявляет — FSortedLines Element;
422   Записывает в Element.PoolIndex значение Index
423   Записывает в Element.SortIndex значение Index
425   Объявляет — FString InfoString = Desc.GenerateInfoString();
427   Выбор ветви — switch (SortBy)
429     Ветка ESortBy::Index
432       Объявляет — const uint32 TotalSpacerSize = 36;
433       Объявляет — const uint32 SpaceCount = FMath::Max<int32>(0, TotalSpacerSize - InfoString.Len());
435       Цикл — for (uint32 Space = 0; Space < SpaceCount; ++Space)
437         Вызывает InfoString.AppendChar((TCHAR)' ')
441       Записывает в Element.Line значение FString::Printf(TEXT("%s %s %d KB%s"), *InfoString, Desc.DebugName, SizeInKB, *UnusedStr)
443       Выходит из ближайшего цикла или switch — break;
445     Ветка ESortBy::Name
447       Записывает в Element.Line значение FString::Printf(TEXT("%s %s %d KB%s"), Desc.DebugName, *InfoString, SizeInKB, *UnusedStr)
448       Записывает в Element.SortIndex значение 0
450       Выходит из ближайшего цикла или switch — break;
452     Ветка ESortBy::Size
454       Записывает в Element.Line значение FString::Printf(TEXT("%d KB %s %s%s"), SizeInKB, *InfoString, Desc.DebugName, *UnusedStr)
455       Записывает в Element.SortIndex значение -(int32)SizeInKB
457       Выходит из ближайшего цикла или switch — break;
459     Ветка default
460       Вызывает checkNoEntry()
463   Вызывает SortedLines.Add(Element)
466 Вызывает SortedLines.Sort()
468 Цикл — for (int32 Index = 0; Index < SortedLines.Num(); Index++)
470   Объявляет — const FSortedLines& Entry = SortedLines[Index];
472   Вызывает UE_LOGF(LogConsoleResponse, Log, "   %3d = %ls", Entry.PoolIndex + 1, *Entry.Line)
475 Вызывает UE_LOGF(LogConsoleResponse, Log, "")
477 Объявляет — uint32 WholeCount;
478 Объявляет — uint32 WholePoolInKB;
479 Объявляет — uint32 UsedInKB;
480 Вызывает GRenderTargetPool.GetStats(WholeCount, WholePoolInKB, UsedInKB)
482 Вызывает UE_LOGF(LogConsoleResponse, Log, "Pool: %d/%d MB (referenced/allocated)", (UsedInKB + 1023) / 1024, (WholePoolInKB + 1023) / 1024)
484 Вызывает UE_LOGF(LogConsoleResponse, Log, "")
```

<a id="sym-1522856"></a>

## FVisualizeTexture::DisplayPoolResourceListToLog::FSortedLines::operator <

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 383 · function

```
bool FVisualizeTexture::DisplayPoolResourceListToLog::FSortedLines::operator <(const FSortedLines & B) const
```

AST · строки 383–396

```
386 Если (SortIndex < B.SortIndex)
388   Возвращает true
390 Если (SortIndex > B.SortIndex)
392   Возвращает false
395 Возвращает Line < B.Line
```

<a id="sym-1522857"></a>

## FVisualizeTexture::DisplayResourceListToLog

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 487 · function

```
void FVisualizeTexture::DisplayResourceListToLog(const TOptional<FWildcardString> & Wildcard)
```

AST · строки 487–571

```
489 Если (!IsActive())
491   Записывает в State значение EState::DisplayResources
492   Записывает в DisplayResourcesParam значение Wildcard
493   Завершает вызов без значения
496 Вызывает UE_LOGF(LogConsoleResponse, Log, "RDGResourceName (what was rendered this frame, use <RDGResourceName>@<Version> to get intermediate versions):")
498 Объявляет — TArray<FString> Entries;
499 Вызывает Entries.Reserve(VersionCountMap.Num())
500 Перебор — for (auto KV : VersionCountMap)
502   Если (Wildcard.IsSet())
504     Если (Wildcard->IsMatch(KV.Key))
506       Вызывает Entries.Add(KV.Key)
509   Иначе
511     Вызывает Entries.Add(KV.Key)
514 Вызывает Entries.Sort()
517 Объявляет — const int32 MaxColumnCount = 5;
518 Объявляет — const int32 SpaceBetweenColumns = 1;
519 Объявляет — const int32 TargetColumnHeight = 8;
521 Объявляет — int32 ColumnCount = FMath::Clamp(FMath::DivideAndRoundUp(Entries.Num(), TargetColumnHeight), 1, MaxColumnCount);
522 Объявляет — int32 ColumnHeight = FMath::DivideAndRoundUp(Entries.Num(), ColumnCount);
525 Объявляет — TStaticArray<int32, MaxColumnCount> ColumnWidths;
526 Цикл — for (int32 ColumnId = 0; ColumnId < MaxColumnCount; ColumnId++)
528   Записывает в ColumnWidths[ColumnId] значение 0
531 Цикл — for (int32 Index = 0, Count = Entries.Num(); Index < Count; ++Index)
533   Объявляет — const FString& Entry = *Entries[Index];
534   Объявляет — const int32 Column = Index / ColumnHeight;
535   Записывает в ColumnWidths[Column] значение FMath::Max(ColumnWidths[Column], Entry.Len())
539 Цикл — for (int32 RowId = 0; RowId < ColumnHeight; RowId++)
541   Объявляет — FString Line;
542   Объявляет — int32 ColumnAlignment = 0;
544   Цикл — for (int32 ColumnId = 0; ColumnId < ColumnCount; ColumnId++)
546     Объявляет — int32 EntryId = ColumnId * ColumnHeight + RowId;
548     Если (EntryId >= Entries.Num())
550       Выходит из ближайшего цикла или switch — break;
553     Объявляет — const FString& Entry = *Entries[EntryId];
555     Объявляет — const int32 SpaceCount = ColumnAlignment - Line.Len();
556     Вызывает check(SpaceCount >= 0)
557     Цикл — for (int32 Space = 0; Space < SpaceCount; ++Space)
559       Вызывает Line.AppendChar((TCHAR)' ')
562     Обновляет Line операцией += с Entry
564     Обновляет ColumnAlignment операцией += с SpaceBetweenColumns + ColumnWidths[ColumnId]
567   Вызывает UE_LOGF(LogConsoleResponse, Log, "   %ls", *Line)
570 Вызывает UE_LOGF(LogConsoleResponse, Log, "")
```

<a id="sym-1522858"></a>

## FVisualizeTexture::DisplayViewListToLog

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 573 · function

```
void FVisualizeTexture::DisplayViewListToLog()
```

AST · строки 573–600

```
575 Если (!IsActive())
577   Записывает в State значение EState::DisplayViews
578   Завершает вызов без значения
582 Объявляет — TArray<FSetElementId> Entries;
583 Вызывает Entries.Reserve(ViewDescriptionMap.Num())
584 Цикл — for (auto ViewIt = ViewDescriptionMap.CreateConstIterator(); ViewIt; ++ViewIt)
586   Вызывает Entries.Add(ViewIt.GetId())
589 Вызывает Entries.Sort([ViewDescriptionMap = ViewDescriptionMap](const FSetElementId& A, const FSetElementId& B) { return ViewDescriptionMap.Get(A).Key < ViewDescriptionMap.Get(B).Key; })
594 Вызывает UE_LOGF(LogConsoleResponse, Log, "Visualize Texture available views:")
596 Перебор — for (FSetElementId ElementId : Entries)
598   Вызывает UE_LOGF(LogConsoleResponse, Log, "   %d  %ls", ViewDescriptionMap.Get(ElementId).Key, *ViewDescriptionMap.Get(ElementId).Value)
```

<a id="sym-1522859"></a>

## FVisualizeTexture::DisplayViewListToLog::__anon290f0bf80102

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 590 · function

```
FVisualizeTexture::DisplayViewListToLog::__anon290f0bf80102(const FSetElementId& A, const FSetElementId& B)
```

Лямбда AST · строки 590–592

```
589 Захват лямбды — [ViewDescriptionMap = ViewDescriptionMap]
591 Возвращает ViewDescriptionMap.Get(A).Key < ViewDescriptionMap.Get(B).Key
```

<a id="sym-1522860"></a>

## FVisualizeTexturePS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 625 · prototype

```
FVisualizeTexturePS::DECLARE_GLOBAL_SHADER(FVisualizeTexturePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522861"></a>

## FVisualizeTexturePS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 626 · prototype

```
FVisualizeTexturePS::SHADER_USE_PARAMETER_STRUCT(FVisualizeTexturePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522862"></a>

## FVisualizeTexturePS::ShouldCompilePermutation

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 632 · function

```
bool FVisualizeTexturePS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 632–636

```
634 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
635 Возвращает PermutationVector.Get<FVisualisePSTypeDim>() != EVisualisePSType::Texture1D
```

<a id="sym-1522863"></a>

## GetVisualizePSType

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 660 · function

```
EVisualisePSType GetVisualizePSType(const FRDGTextureDesc & Desc)
```

AST · строки 660–708

```
662 Если (Desc.IsTexture2D())
665   Если (Desc.NumSamples > 1)
668     Возвращает EVisualisePSType::Texture2DMSAA
670   Иначе
672     Если (Desc.Format == PF_DepthStencil)
675       Возвращает EVisualisePSType::Texture2DDepthStencilNoMSAA
677     Иначе
677       Если (Desc.Format == PF_R8_UINT)
679         Возвращает EVisualisePSType::Texture2DUINT8
681       Иначе
681         Если (Desc.Format == PF_R32_UINT)
683           Возвращает EVisualisePSType::Texture2DUINT32
685         Иначе
688           Возвращает EVisualisePSType::Texture2DNoMSAA
692 Иначе
692   Если (Desc.IsTextureCube())
694     Если (Desc.IsTextureArray())
697       Возвращает EVisualisePSType::CubeArray
699     Иначе
702       Возвращает EVisualisePSType::Cube
706 Вызывает check(Desc.IsTexture3D())
707 Возвращает EVisualisePSType::Texture3D
```

<a id="sym-1522864"></a>

## FVisualizeTexture::ReleaseRHI

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 710 · function

```
void FVisualizeTexture::ReleaseRHI()
```

AST · строки 710–715

```
712 Записывает в Config значение {}
713 Записывает в Requested значение {}
714 Записывает в Captured значение {}
```

<a id="sym-1522865"></a>

## FVisualizeTexture::AddVisualizeTexturePass

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 718 · function

```
FRDGTextureRef FVisualizeTexture::AddVisualizeTexturePass(FRDGBuilder & GraphBuilder,FGlobalShaderMap * ShaderMap,const FRDGTextureRef InputTexture,const FConfig & VisualizeConfig,EInputValueMapping InputValueMapping,uint32 CaptureId)
```

AST · строки 718–868

```
726 Вызывает check(InputTexture)
727 Вызывает check(!EnumHasAnyFlags(InputTexture->Desc.Flags, TexCreate_CPUReadback))
729 Объявляет — const FRDGTextureDesc& InputDesc = InputTexture->Desc;
730 Объявляет — FIntPoint InputExtent = InputDesc.Extent;
731 Объявляет — FIntPoint OutputExtent = InputExtent;
736 Объявляет — FIntPoint VisualizeTextureExtent = InputTexture->GetVisualizeExtent();
737 Если ((VisualizeTextureExtent.X > 0) && (VisualizeTextureExtent.Y > 0))
740   Записывает в OutputExtent.X значение FMath::Min(VisualizeTextureExtent.X, OutputExtent.X)
741   Записывает в OutputExtent.Y значение FMath::Min(VisualizeTextureExtent.Y, OutputExtent.Y)
744 Если (InputDesc.IsTextureCube())
749   Если (GVisualizeTexture.Config.InputUVMapping == EInputUVMapping::PixelPerfectCenter)
751     Обновляет InputExtent.X операцией *= с 4
752     Обновляет InputExtent.Y операцией *= с 3
753     Обновляет OutputExtent.X операцией *= с 4
754     Обновляет OutputExtent.Y операцией *= с 3
756   Иначе
759     Обновляет InputExtent.X операцией *= с 2
760     Обновляет OutputExtent.X операцией *= с 2
764 Записывает в GVisualizeTexture.Captured.OutputExtent значение OutputExtent
767 Записывает в OutputExtent.X значение FMath::Max(OutputExtent.X, 1)
768 Записывает в OutputExtent.Y значение FMath::Max(OutputExtent.Y, 1)
770 Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(OutputExtent, PF_B8G8R8A8, FClearValueBinding(FLinearColor(1, 1, 0, 1)), TexCreate_RenderTargetable | TexCreate_ShaderResource), InputTexture->Name);
773 Объявляет — const EVisualisePSType VisualizeType = GetVisualizePSType(InputDesc);
775 Объявляет — FVisualizeTexturePS::FParameters* PassParameters = GraphBuilder.AllocParameters<FVisualizeTexturePS::FParameters>();
778 Записывает в PassParameters->TextureExtent значение FVector3f(InputExtent.X, InputExtent.Y, InputDesc.Depth)
782 Объявляет — const float FracTimeScale = 1.0f / 4.0f;
783 Объявляет — float FracTime = FApp::GetCurrentTime() * FracTimeScale - floor(FApp::GetCurrentTime() * FracTimeScale);
784 Объявляет — float BlinkState = (FracTime < 1.0f / 16.0f) ? 1.0f : 0.0f;
786 Объявляет — FVector4f VisualizeParamValue[3];
788 Объявляет — float Add = 0.0f;
789 Объявляет — float FracScale = 1.0f;
792 Записывает в PassParameters->VisualizeParam[0] значение FVector4f(VisualizeConfig.RGBMul, VisualizeConfig.SingleChannelMul, Add, FracScale * 0.9999f)
793 Записывает в PassParameters->VisualizeParam[1] значение FVector4f(CVarAllowBlinking.GetValueOnRenderThread() ? BlinkState : 0.0f, (VisualizeConfig.ShaderOp == EShaderOp::Saturate) ? 1.0f : 0.0f, VisualizeConfig.ArrayIndex, VisualizeConfig.MipIndex)
794 Записывает в PassParameters->VisualizeParam[2] значение FVector4f((float)InputValueMapping, 0.0f, VisualizeConfig.SingleChannel)
797 Объявляет — FRDGTextureSRV* InputSRV = nullptr;
798 Объявляет — FRHISamplerState* PointSampler = TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI();
799 Если (InputTexture->Desc.Dimension == ETextureDimension::Texture2DArray)
801   Записывает в InputSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForSlice(InputTexture, FMath::Clamp(int32(VisualizeConfig.ArrayIndex), 0, int32(InputDesc.ArraySize) - 1)))
803 Иначе
805   Записывает в InputSRV значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(InputTexture))
808 Записывает в PassParameters->VisualizeTexture2D значение InputSRV
809 Записывает в PassParameters->VisualizeTexture2DSampler значение PointSampler
810 Записывает в PassParameters->VisualizeTexture3D значение InputSRV
811 Записывает в PassParameters->VisualizeTexture3DSampler значение PointSampler
812 Записывает в PassParameters->VisualizeTextureCube значение InputSRV
813 Записывает в PassParameters->VisualizeTextureCubeSampler значение PointSampler
814 Записывает в PassParameters->VisualizeTextureCubeArray значение InputSRV
815 Записывает в PassParameters->VisualizeTextureCubeArraySampler значение PointSampler
817 Если (VisualizeType == EVisualisePSType::Texture2DDepthStencilNoMSAA)
819   Объявляет — FRDGTextureSRVDesc SRVDesc = FRDGTextureSRVDesc::CreateWithPixelFormat(InputTexture, PF_X24_G8);
820   Записывает в PassParameters->VisualizeDepthStencil значение GraphBuilder.CreateSRV(SRVDesc)
823 Записывает в PassParameters->VisualizeTexture2DMS значение InputTexture
824 Записывает в PassParameters->VisualizeUINT8Texture2D значение InputTexture
826 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(OutputTexture, ERenderTargetLoadAction::EClear)
829 Объявляет — FVisualizeTexturePS::FPermutationDomain PermutationVector;
830 Вызывает PermutationVector.Set<FVisualizeTexturePS::FVisualisePSTypeDim>(VisualizeType)
832 Объявляет — TShaderMapRef<FVisualizeTexturePS> PixelShader(ShaderMap, PermutationVector);
834 Объявляет — FString ExtendedDrawEvent;
835 Если (GraphBuilder.ShouldEmitEvents())
837   Если (InputDesc.IsTexture3D())
839     Обновляет ExtendedDrawEvent операцией += с FString::Printf(TEXT("x%d CapturedSlice=%d"), InputDesc.Depth, VisualizeConfig.ArrayIndex)
842   Если (InputDesc.IsTextureArray())
844     Обновляет ExtendedDrawEvent операцией += с FString::Printf(TEXT(" ArraySize=%d CapturedSlice=%d"), InputDesc.ArraySize, VisualizeConfig.ArrayIndex)
848   Если (InputDesc.IsMipChain())
850     Обновляет ExtendedDrawEvent операцией += с FString::Printf(TEXT(" Mips=%d CapturedMip=%d"), InputDesc.NumMips, VisualizeConfig.MipIndex)
854 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("VisualizeTextureCapture(%s@%d %s %dx%d%s)", InputTexture->Name, CaptureId, GPixelFormats[InputDesc.Format].Name, InputExtent.X, InputExtent.Y, *ExtendedDrawEvent), PixelShader, PassParameters, FIntRect(0, 0, OutputExtent.X, OutputExtent.Y))
867 Возвращает OutputTexture
```

<a id="sym-1522866"></a>

## FVisualizeTexture::CreateContentCapturePass

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 870 · function

```
void FVisualizeTexture::CreateContentCapturePass(FRDGBuilder & GraphBuilder,const FRDGTextureRef InputTexture,uint32 CaptureId)
```

AST · строки 870–955

```
872 Если (!InputTexture)
874   Завершает вызов без значения
877 Объявляет — const FRDGTextureDesc& InputDesc = InputTexture->Desc;
878 Объявляет — const FIntPoint InputExtent = InputDesc.Extent;
880 Если (EnumHasAnyFlags(InputDesc.Flags, TexCreate_CPUReadback))
882   Завершает вызов без значения
885 Объявляет — EInputValueMapping InputValueMapping = EInputValueMapping::Color;
887 Если (InputDesc.Format == PF_ShadowDepth)
889   Записывает в InputValueMapping значение EInputValueMapping::Shadow
891 Иначе
891   Если (EnumHasAnyFlags(InputDesc.Flags, TexCreate_DepthStencilTargetable))
893     Записывает в InputValueMapping значение EInputValueMapping::Depth
897 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
898 Объявляет — FRDGTextureRef OutputTexture = AddVisualizeTexturePass(GraphBuilder, ShaderMap, InputTexture, Config, InputValueMapping, CaptureId);
900 Объявляет — FIntPoint OutputExtent = InputExtent;
901 Записывает в OutputExtent.X значение FMath::Max(OutputExtent.X, 1)
902 Записывает в OutputExtent.Y значение FMath::Max(OutputExtent.Y, 1)
905 Записывает в Captured.Desc значение Translate(InputDesc)
906 Записывает в Captured.Desc.DebugName значение InputTexture->Name
907 Записывает в Captured.PooledRenderTarget значение nullptr
908 Записывает в Captured.Texture значение OutputTexture
909 Записывает в Captured.InputValueMapping значение InputValueMapping
910 Записывает в Captured.ViewRects значение FamilyViewRects
912 Вызывает GraphBuilder.QueueTextureExtraction(OutputTexture, &Captured.PooledRenderTarget)
915 Если (EnumHasAnyFlags(Config.Flags, EFlags::SaveBitmap | EFlags::SaveBitmapAsStencil))
917   Объявляет — uint32 MipAdjustedExtentX = FMath::Clamp(OutputExtent.X >> Config.MipIndex, 0, OutputExtent.X);
918   Объявляет — uint32 MipAdjustedExtentY = FMath::Clamp(OutputExtent.Y >> Config.MipIndex, 0, OutputExtent.Y);
919   Объявляет — FIntPoint Extent(MipAdjustedExtentX, MipAdjustedExtentY);
921   Объявляет — FReadSurfaceDataFlags ReadDataFlags;
922   Вызывает ReadDataFlags.SetLinearToGamma(false)
923   Вызывает ReadDataFlags.SetOutputStencil(EnumHasAnyFlags(Config.Flags, EFlags::SaveBitmapAsStencil))
924   Вызывает ReadDataFlags.SetMip(Config.MipIndex)
926   Объявляет — const TCHAR* DebugName = Captured.Desc.DebugName;
928   Вызывает AddReadbackTexturePass(GraphBuilder, RDG_EVENT_NAME("SaveBitmap"), OutputTexture, [OutputTexture, Extent, ReadDataFlags, DebugName](FRHICommandListImmediate& RHICmdList) { TArray<FColor> Bitmap; RHICmdList.ReadSurfaceData(OutputTexture->GetRHI(), FIntRect(0, 0, Extent.X, Extent.Y), Bitmap, ReadDataFlags); // if the format and texture type is supported if (Bitmap.Num()) { // Create screenshot folder if not already present. IFileManager::Get().MakeDirectory(*FPaths::ScreenShotDir(), true); const FString Filename(FPaths::ScreenShotDir() / TEXT("VisualizeTexture")); uint32 ExtendXWithMSAA = Bitmap.Num() / Extent.Y; // Save the contents of the array to a bitmap file. (24bit only so alpha channel is dropped) FFileHelper::CreateBitmap(*Filename, ExtendXWithMSAA, Extent.Y, Bitmap.GetData()); UE_LOGF(LogRendererCore, Display, "Content was saved to \"%ls\"", *FPaths::ScreenShotDir()); } else { UE_LOGF(LogRendererCore, Error, "Failed to save BMP for VisualizeTexture, format or texture type is not supported"); } })
```

<a id="sym-1522867"></a>

## FVisualizeTexture::CreateContentCapturePass::__anon290f0bf80202

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 930 · function

```
FVisualizeTexture::CreateContentCapturePass::__anon290f0bf80202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 930–953

```
929 Захват лямбды — [OutputTexture, Extent, ReadDataFlags, DebugName]
931 Объявляет — TArray<FColor> Bitmap;
932 Вызывает RHICmdList.ReadSurfaceData(OutputTexture->GetRHI(), FIntRect(0, 0, Extent.X, Extent.Y), Bitmap, ReadDataFlags)
935 Если (Bitmap.Num())
938   Вызывает IFileManager::Get().MakeDirectory(*FPaths::ScreenShotDir(), true)
940   Объявляет — const FString Filename(FPaths::ScreenShotDir() / TEXT("VisualizeTexture"));
942   Объявляет — uint32 ExtendXWithMSAA = Bitmap.Num() / Extent.Y;
945   Вызывает FFileHelper::CreateBitmap(*Filename, ExtendXWithMSAA, Extent.Y, Bitmap.GetData())
947   Вызывает UE_LOGF(LogRendererCore, Display, "Content was saved to \"%ls\"", *FPaths::ScreenShotDir())
949 Иначе
951   Вызывает UE_LOGF(LogRendererCore, Error, "Failed to save BMP for VisualizeTexture, format or texture type is not supported")
```

<a id="sym-1522868"></a>

## FVisualizeTexture::BeginFrameRenderThread

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 957 · function

```
void FVisualizeTexture::BeginFrameRenderThread()
```

AST · строки 957–962

```
959 Записывает в bAnyViewRendered значение false
960 Записывает в bIsRequestedView значение false
961 Записывает в bFoundRequestedView значение false
```

<a id="sym-1522869"></a>

## VisualizeTextureViewNameMatches

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 964 · function

```
bool VisualizeTextureViewNameMatches(const FString & ViewName,const TCHAR * Description)
```

AST · строки 964–969

```
967 Объявляет — int32 ViewNameLen = ViewName.Len();
968 Возвращает !FCString::Strnicmp(*ViewName, Description, ViewNameLen) && (Description[ViewNameLen] == ' ' || Description[ViewNameLen] == 0)
```

<a id="sym-1522870"></a>

## FVisualizeTexture::BeginViewRenderThread

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 971 · function

```
void FVisualizeTexture::BeginViewRenderThread(ERHIFeatureLevel::Type InFeatureLevel,int32 UniqueId,const TCHAR * Description,bool bIsSceneCapture,bool bIsReflectionCapture)
```

AST · строки 971–1009

```
974 Если (State == EState::Inactive || (!UniqueId && !(bIsSceneCapture && bIsReflectionCapture)))
976   Завершает вызов без значения
979 Записывает в FeatureLevel значение InFeatureLevel
981 Если (!bAnyViewRendered)
984   Вызывает ViewDescriptionMap.Empty()
985   Записывает в bAnyViewRendered значение true
988 Записывает в ViewDescriptionMap.FindOrAdd(UniqueId) значение Description
990 Если (!Requested.ViewName.IsEmpty() ? VisualizeTextureViewNameMatches(Requested.ViewName, Description) : (UniqueId && Requested.ViewUniqueId == UniqueId))
993   Записывает в bIsRequestedView значение true
994   Записывает в bFoundRequestedView значение true
996 Иначе
996   Если (!bFoundRequestedView)
999     Записывает в bIsRequestedView значение !bIsSceneCapture
1003 Если (bIsRequestedView)
1005   Вызывает VersionCountMap.Empty()
1006   Записывает в Captured значение {}
1007   Записывает в Captured.ViewUniqueId значение UniqueId
```

<a id="sym-1522871"></a>

## FVisualizeTexture::SetSceneTextures

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1011 · function

```
void FVisualizeTexture::SetSceneTextures(const TArray<FRDGTextureRef> & InSceneTextures,FIntPoint InFamilySize,const TArray<FIntRect> & InFamilyViewRects)
```

AST · строки 1011–1018

```
1013 Перебор — for (FRDGTextureRef Texture : InSceneTextures)
1015   Вызывает Texture->EncloseVisualizeExtent(InFamilySize)
1017 Записывает в FamilyViewRects значение InFamilyViewRects
```

<a id="sym-1522872"></a>

## FVisualizeTexture::ShouldCapture

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1020 · function

```
TOptional<uint32> FVisualizeTexture::ShouldCapture(const TCHAR * InName,uint32 InMipIndex)
```

AST · строки 1020–1033

```
1022 Объявляет — TOptional<uint32> CaptureId;
1023 Объявляет — uint32& VersionCount = VersionCountMap.FindOrAdd(InName);
1024 Если (!Requested.Name.IsEmpty() && Requested.Name == InName)
1026   Если (!Requested.Version || VersionCount == Requested.Version.GetValue())
1028     Записывает в CaptureId значение VersionCount
1031 Операция — ++VersionCount
1032 Возвращает CaptureId
```

<a id="sym-1522873"></a>

## FVisualizeTexture::EndViewRenderThread

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1035 · function

```
void FVisualizeTexture::EndViewRenderThread()
```

AST · строки 1035–1042

```
1037 Если (bIsRequestedView)
1039   Записывает в bIsRequestedView значение false
1040   Вызывает FamilyViewRects.Empty()
```

<a id="sym-1522874"></a>

## FVisualizeTexture::EndFrameRenderThread

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1044 · function

```
void FVisualizeTexture::EndFrameRenderThread()
```

AST · строки 1044–1060

```
1046 Если (bAnyViewRendered)
1048   Если (State == EState::DisplayResources)
1050     Вызывает DisplayResourceListToLog(DisplayResourcesParam)
1051     Вызывает DisplayResourcesParam.Reset()
1052     Записывает в State значение EState::TrackResources
1054   Иначе
1054     Если (State == EState::DisplayViews)
1056       Вызывает DisplayViewListToLog()
1057       Записывает в State значение EState::TrackResources
```

<a id="sym-1522875"></a>

## FVisualizeTexture::GetVersionCount

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1062 · function

```
uint32 FVisualizeTexture::GetVersionCount(const TCHAR * InName) const
```

AST · строки 1062–1069

```
1064 Если (const uint32* VersionCount = VersionCountMap.Find(InName))
1066   Возвращает *VersionCount
1068 Возвращает 0
```

<a id="sym-1522876"></a>

## FVisualizeTexture::SetCheckPoint

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1071 · function

```
void FVisualizeTexture::SetCheckPoint(FRDGBuilder & GraphBuilder,IPooledRenderTarget * PooledRenderTarget)
```

AST · строки 1071–1095

```
1073 Вызывает check(IsInRenderingThread())
1075 Если (!PooledRenderTarget)
1077   Завершает вызов без значения
1080 Объявляет — const FPooledRenderTargetDesc& Desc = PooledRenderTarget->GetDesc();
1082 Если (!EnumHasAnyFlags(Desc.Flags, TexCreate_ShaderResource))
1084   Завершает вызов без значения
1087 Объявляет — TOptional<uint32> CaptureId = ShouldCapture(Desc.DebugName, Config.MipIndex);
1088 Если (!CaptureId)
1090   Завершает вызов без значения
1093 Объявляет — FRDGTextureRef TextureToCapture = GraphBuilder.RegisterExternalTexture(PooledRenderTarget);
1094 Вызывает CreateContentCapturePass(GraphBuilder, TextureToCapture, CaptureId.GetValue())
```

<a id="sym-1522877"></a>

## FVisualizeTexture::SetCheckPoint

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1097 · function

```
void FVisualizeTexture::SetCheckPoint(FRHICommandListImmediate & RHICmdList,IPooledRenderTarget * PooledRenderTarget)
```

AST · строки 1097–1102

```
1099 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
1100 Вызывает SetCheckPoint(GraphBuilder, PooledRenderTarget)
1101 Вызывает GraphBuilder.Execute()
```

<a id="sym-1522878"></a>

## FVisualizeTexture::Visualize

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1104 · function

```
void FVisualizeTexture::Visualize(const FString & InName,TOptional<uint32> InVersion)
```

AST · строки 1104–1108

```
1106 Записывает в Requested.Name значение InName
1107 Записывает в Requested.Version значение InVersion
```

<a id="sym-1522879"></a>

## FVisualizeTexture::IsNamedView

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1112 · function

```
bool FVisualizeTexture::IsNamedView(const TCHAR * Name) const
```

AST · строки 1112–1119

```
1114 Ветка препроцессора — #if SUPPORTS_VISUALIZE_TEXTURE
1115   Возвращает VisualizeTextureViewNameMatches(Requested.ViewName, Name)
1116   Ветка препроцессора — #else
1117     Возвращает false
```

<a id="sym-1522880"></a>

## FVisualizeTexture::AddVisualizeTexturePass

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1122 · function

```
FRDGTextureRef FVisualizeTexture::AddVisualizeTexturePass(FRDGBuilder & GraphBuilder,class FGlobalShaderMap * ShaderMap,const FRDGTextureRef InputTexture,bool bUseConfig)
```

Границы Ctags · строки 1122–1166

```
1129 Вызывает check(InputTexture)
1131 Если (bUseConfig)
1136   Если (!GVisualizeTexture.IsRequestedView() || GVisualizeTexture.VersionCountMap.Find(InputTexture->Name))
1138     Возвращает InputTexture
1142   Записывает в GVisualizeTexture.VersionCountMap.Add(InputTexture->Name) значение 1
1145   Если (InputTexture->Name != GVisualizeTexture.Requested.Name)
1147     Возвращает InputTexture
1151 Объявляет — EInputValueMapping InputValueMapping = EInputValueMapping::Color;
1153 Если (InputTexture->Desc.Format == PF_ShadowDepth)
1155   Записывает в InputValueMapping значение EInputValueMapping::Shadow
1157 Иначе
1157   Если (EnumHasAnyFlags(InputTexture->Desc.Flags, TexCreate_DepthStencilTargetable))
1159     Записывает в InputValueMapping значение EInputValueMapping::Depth
1163 Объявляет — FConfig VisualizeConfig;
1165 Возвращает AddVisualizeTexturePass(GraphBuilder, ShaderMap, InputTexture, bUseConfig ? GVisualizeTexture.Config : VisualizeConfig, InputValueMapping, /* CaptureId = */ 0)
```

<a id="sym-1522881"></a>

## FVisualizeTexture::AddVisualizeTextureAlphaPass

Source/Runtime/RenderCore/Private/VisualizeTexture.cpp, строка 1174 · function

```
FRDGTextureRef FVisualizeTexture::AddVisualizeTextureAlphaPass(FRDGBuilder & GraphBuilder,class FGlobalShaderMap * ShaderMap,const FRDGTextureRef InputTexture)
```

Границы Ctags · строки 1174–1187

```
1180 Вызывает check(InputTexture)
1181 Объявляет — FConfig VisualizeConfig;
1182 Записывает в VisualizeConfig.SingleChannel значение 3
1183 Записывает в VisualizeConfig.SingleChannelMul значение 1.0f
1184 Записывает в VisualizeConfig.RGBMul значение 0.0f
1186 Возвращает AddVisualizeTexturePass(GraphBuilder, ShaderMap, InputTexture, VisualizeConfig, EInputValueMapping::Color, /* CaptureId = */ 0)
```

<a id="sym-1522882"></a>

## IMeshDeformerProvider::~IMeshDeformerProvider

Source/Runtime/RenderCore/Public/Animation/MeshDeformerProvider.h, строка 20 · prototype

```
IMeshDeformerProvider::~IMeshDeformerProvider()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522883"></a>

## IMeshDeformerProvider::IsAvailable

Source/Runtime/RenderCore/Public/Animation/MeshDeformerProvider.h, строка 23 · prototype

```
bool IMeshDeformerProvider::IsAvailable()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519671)

<a id="sym-1522884"></a>

## IMeshDeformerProvider::Get

Source/Runtime/RenderCore/Public/Animation/MeshDeformerProvider.h, строка 24 · prototype

```
IMeshDeformerProvider * IMeshDeformerProvider::Get()
```

[Разбор связанной реализации](symbols-1520.md#sym-1519670)

<a id="sym-1522885"></a>

## IMeshDeformerProvider::IsSupported

Source/Runtime/RenderCore/Public/Animation/MeshDeformerProvider.h, строка 27 · prototype

```
bool IMeshDeformerProvider::IsSupported(EShaderPlatform Platform) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1522886"></a>

## IMeshDeformerProvider::GetDefaultMeshDeformer

Source/Runtime/RenderCore/Public/Animation/MeshDeformerProvider.h, строка 40 · prototype

```
TObjectPtr<class UMeshDeformer> IMeshDeformerProvider::GetDefaultMeshDeformer(FDefaultMeshDeformerSetup const & Setup)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1522887"></a>

## FBinkDrawVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 52 · prototype

```
FBinkDrawVS::SHADER_USE_PARAMETER_STRUCT(FBinkDrawVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522888"></a>

## FBinkDrawVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 54 · function

```
bool FBinkDrawVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-1522889"></a>

## FBinkDrawVS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 59 · function

```
void FBinkDrawVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1522890"></a>

## FBinkDrawYCbCrPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 71 · prototype

```
FBinkDrawYCbCrPS::SHADER_USE_PARAMETER_STRUCT(FBinkDrawYCbCrPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522891"></a>

## FBinkDrawYCbCrPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 78 · function

```
bool FBinkDrawYCbCrPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-1522892"></a>

## FBinkDrawYCbCrPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 83 · function

```
void FBinkDrawYCbCrPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-1522893"></a>

## FBinkDrawICtCpPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 95 · prototype

```
FBinkDrawICtCpPS::SHADER_USE_PARAMETER_STRUCT(FBinkDrawICtCpPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522894"></a>

## FBinkDrawICtCpPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 103 · function

```
bool FBinkDrawICtCpPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-1522895"></a>

## FBinkDrawICtCpPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/BinkShaders.h, строка 108 · function

```
void FBinkDrawICtCpPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-1522896"></a>

## FBuiltInRayTracingShader::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 17 · function

```
void FBuiltInRayTracingShader::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1522897"></a>

## FBuiltInRayTracingShader::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 21 · function

```
bool FBuiltInRayTracingShader::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат ShouldCompileRayTracingShadersForProject с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ShouldCompileRayTracingShadersForProject(Parameters.Platform)
```

<a id="sym-1522898"></a>

## FBuiltInRayTracingShader::FBuiltInRayTracingShader

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 26 · prototype

```
FBuiltInRayTracingShader::FBuiltInRayTracingShader()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522899"></a>

## FBuiltInRayTracingShader::FBuiltInRayTracingShader

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 27 · function

```
FBuiltInRayTracingShader::FBuiltInRayTracingShader(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 27–29

```
28 Инициализирует — : FGlobalShader(Initializer)
29 Пустое тело функции.
```

<a id="sym-1522900"></a>

## FDefaultPayloadMS::GetRayTracingPayloadType

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 37 · prototype

```
ERayTracingPayloadType FDefaultPayloadMS::GetRayTracingPayloadType(const int32 PermutationId)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519674)

<a id="sym-1522901"></a>

## FDefaultPayloadMS::FDefaultPayloadMS

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 39 · prototype

```
FDefaultPayloadMS::FDefaultPayloadMS()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522902"></a>

## FDefaultPayloadMS::FDefaultPayloadMS

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 40 · function

```
FDefaultPayloadMS::FDefaultPayloadMS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 40–42

```
41 Инициализирует — : FBuiltInRayTracingShader(Initializer)
42 Пустое тело функции.
```

<a id="sym-1522903"></a>

## FPackedMaterialClosestHitPayloadMS::GetRayTracingPayloadType

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 49 · prototype

```
ERayTracingPayloadType FPackedMaterialClosestHitPayloadMS::GetRayTracingPayloadType(const int32 PermutationId)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519675)

<a id="sym-1522904"></a>

## FPackedMaterialClosestHitPayloadMS::FPackedMaterialClosestHitPayloadMS

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 51 · prototype

```
FPackedMaterialClosestHitPayloadMS::FPackedMaterialClosestHitPayloadMS()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522905"></a>

## FPackedMaterialClosestHitPayloadMS::FPackedMaterialClosestHitPayloadMS

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 52 · function

```
FPackedMaterialClosestHitPayloadMS::FPackedMaterialClosestHitPayloadMS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 52–54

```
53 Инициализирует — : FBuiltInRayTracingShader(Initializer)
54 Пустое тело функции.
```

<a id="sym-1522906"></a>

## FRayTracingDispatchDescCS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 59 · prototype

```
FRayTracingDispatchDescCS::DECLARE_GLOBAL_SHADER(FRayTracingDispatchDescCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522907"></a>

## FRayTracingDispatchDescCS::FRayTracingDispatchDescCS

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 62 · prototype

```
FRayTracingDispatchDescCS::FRayTracingDispatchDescCS()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522908"></a>

## FRayTracingDispatchDescCS::FRayTracingDispatchDescCS

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 63 · function

```
FRayTracingDispatchDescCS::FRayTracingDispatchDescCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 63–72

```
64 Инициализирует — : FBuiltInRayTracingShader(Initializer)
66 Вызывает DispatchDescInputParam.Bind(Initializer.ParameterMap, TEXT("DispatchDescInput"), SPF_Mandatory)
67 Вызывает DispatchDescSizeDwordsParam.Bind(Initializer.ParameterMap, TEXT("DispatchDescSizeDwords"), SPF_Mandatory)
68 Вызывает DispatchDescDimensionsOffsetDwordsParam.Bind(Initializer.ParameterMap, TEXT("DispatchDescDimensionsOffsetDwords"), SPF_Mandatory)
69 Вызывает DimensionsBufferOffsetDwordsParam.Bind(Initializer.ParameterMap, TEXT("DimensionsBufferOffsetDwords"), SPF_Mandatory)
70 Вызывает DispatchDimensionsParam.Bind(Initializer.ParameterMap, TEXT("DispatchDimensions"), SPF_Mandatory)
71 Вызывает DispatchDescOutputParam.Bind(Initializer.ParameterMap, TEXT("DispatchDescOutput"), SPF_Mandatory)
```

<a id="sym-1522909"></a>

## FRayTracingDispatchDescCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 74 · function

```
void FRayTracingDispatchDescCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 74–78

```
76 Вызывает OutEnvironment.SetDefine(TEXT("DISPATCH_DESC_MAX_SIZE_DWORDS"), DispatchDescMaxSizeDwords)
77 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
```

<a id="sym-1522910"></a>

## FRayTracingDispatchDescCS::Dispatch

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 80 · prototype

```
void FRayTracingDispatchDescCS::Dispatch(FRHICommandList & RHICmdList,const void * DispatchDescInput,uint32 DispatchDescSize,uint32 DispatchDescDimensionsOffset,FRHIShaderResourceView * DispatchDimensionsSRV,uint32 DimensionsBufferOffset,FRHIUnorderedAccessView * DispatchDescOutputUAV)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519676)

<a id="sym-1522911"></a>

## FRayTracingDispatchDescCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 87 · prototype

```
FRayTracingDispatchDescCS::LAYOUT_FIELD(FShaderParameter,DispatchDescInputParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522912"></a>

## FRayTracingDispatchDescCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 88 · prototype

```
FRayTracingDispatchDescCS::LAYOUT_FIELD(FShaderParameter,DispatchDescSizeDwordsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522913"></a>

## FRayTracingDispatchDescCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 89 · prototype

```
FRayTracingDispatchDescCS::LAYOUT_FIELD(FShaderParameter,DispatchDescDimensionsOffsetDwordsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522914"></a>

## FRayTracingDispatchDescCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 90 · prototype

```
FRayTracingDispatchDescCS::LAYOUT_FIELD(FShaderParameter,DimensionsBufferOffsetDwordsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522915"></a>

## FRayTracingDispatchDescCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 91 · prototype

```
FRayTracingDispatchDescCS::LAYOUT_FIELD(FShaderResourceParameter,DispatchDimensionsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522916"></a>

## FRayTracingDispatchDescCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/BuiltInRayTracingShaders.h, строка 92 · prototype

```
FRayTracingDispatchDescCS::LAYOUT_FIELD(FShaderResourceParameter,DispatchDescOutputParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522917"></a>

## FClearVertexBuffer::InitRHI

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 25 · prototype

```
void FClearVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519677)

Комментарий исходника

```
Initialize the RHI for this rendering resource
```

<a id="sym-1522918"></a>

## ClearUAV

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 36 · prototype

```
void ClearUAV(FRHICommandList & RHICmdList,FRHIUnorderedAccessView * Buffer,uint32 NumBytes,uint32 Value,bool bBarriers=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1522919"></a>

## DrawClearQuadAlpha

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 37 · prototype

```
void DrawClearQuadAlpha(FRHICommandList & RHICmdList,float Alpha)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519679)

<a id="sym-1522920"></a>

## DrawClearQuadMRT

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 38 · prototype

```
void DrawClearQuadMRT(FRHICommandList & RHICmdList,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519680)

<a id="sym-1522921"></a>

## DrawClearQuadMRT

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 39 · prototype

```
void DrawClearQuadMRT(FRHICommandList & RHICmdList,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil,FClearQuadCallbacks ClearQuadCallbacks)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519682)

<a id="sym-1522922"></a>

## DrawClearQuadMRT

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 40 · prototype

```
void DrawClearQuadMRT(FRHICommandList & RHICmdList,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil,FIntPoint ViewSize,FIntRect ExcludeRect)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519683)

<a id="sym-1522923"></a>

## DrawClearQuadMRTWithUints

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 41 · prototype

```
void DrawClearQuadMRTWithUints(FRHICommandList & RHICmdList,bool bClearColor,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil,uint8 NumUintOutput)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519681)

<a id="sym-1522924"></a>

## DrawClearQuad

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 43 · function

```
void DrawClearQuad(FRHICommandList & RHICmdList,bool bClearColor,const FLinearColor & Color,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

Передаёт управление DrawClearQuadMRT с аргументами RHICmdList, bClearColor, 1, &Color, bClearDepth, Depth, bClearStencil, Stencil. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает DrawClearQuadMRT(RHICmdList, bClearColor, 1, &Color, bClearDepth, Depth, bClearStencil, Stencil)
```

<a id="sym-1522925"></a>

## DrawClearQuad

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 48 · function

```
void DrawClearQuad(FRHICommandList & RHICmdList,bool bClearColor,const FLinearColor & Color,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil,FIntPoint ViewSize,FIntRect ExcludeRect)
```

Передаёт управление DrawClearQuadMRT с аргументами RHICmdList, bClearColor, 1, &Color, bClearDepth, Depth, bClearStencil, Stencil, ViewSize, ExcludeRect. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает DrawClearQuadMRT(RHICmdList, bClearColor, 1, &Color, bClearDepth, Depth, bClearStencil, Stencil, ViewSize, ExcludeRect)
```

<a id="sym-1522926"></a>

## DrawClearQuad

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 53 · function

```
void DrawClearQuad(FRHICommandList & RHICmdList,const FLinearColor & Color)
```

Передаёт управление DrawClearQuadMRT с аргументами RHICmdList, true, 1, &Color, false, 0, false, 0. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает DrawClearQuadMRT(RHICmdList, true, 1, &Color, false, 0, false, 0)
```

<a id="sym-1522927"></a>

## DrawClearQuad

Source/Runtime/RenderCore/Public/ClearQuad.h, строка 58 · function

```
void DrawClearQuad(FRHICommandList & RHICmdList,const FLinearColor & Color,FClearQuadCallbacks ClearQuadCallbacks)
```

Передаёт управление DrawClearQuadMRT с аргументами RHICmdList, true, 1, &Color, false, 0, false, 0, ClearQuadCallbacks. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает DrawClearQuadMRT(RHICmdList, true, 1, &Color, false, 0, false, 0, ClearQuadCallbacks)
```

<a id="sym-1522928"></a>

## TClearReplacementBase::DECLARE_INLINE_TYPE_LAYOUT

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 54 · prototype

```
TClearReplacementBase::DECLARE_INLINE_TYPE_LAYOUT(TClearReplacementBase,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-322)

<a id="sym-1522929"></a>

## TClearReplacementBase::TClearReplacementBase

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 60 · function

```
TClearReplacementBase::TClearReplacementBase()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1522930"></a>

## TClearReplacementBase::TClearReplacementBase

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 61 · function

```
TClearReplacementBase::TClearReplacementBase(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 61–73

```
62 Инициализирует — : FGlobalShader(Initializer)
64 Если (!bZeroOutput)
66   Вызывает ClearValueParam.Bind(Initializer.ParameterMap, TEXT("ClearValue"), SPF_Mandatory)
68 Если (bEnableBounds)
70   Вызывает MinBoundsParam.Bind(Initializer.ParameterMap, TEXT("MinBounds"), SPF_Mandatory)
71   Вызывает MaxBoundsParam.Bind(Initializer.ParameterMap, TEXT("MaxBounds"), SPF_Mandatory)
```

<a id="sym-1522931"></a>

## TClearReplacementBase::GetSourceFilename

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 76 · function

```
const TCHAR * TClearReplacementBase::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Engine/Private/ClearReplacementShaders.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает TEXT("/Engine/Private/ClearReplacementShaders.usf")
```

<a id="sym-1522932"></a>

## TClearReplacementBase::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 78 · function

```
void TClearReplacementBase::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 78–117

```
80 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
82 Вызывает OutEnvironment.SetDefine(TEXT("ENABLE_CLEAR_VALUE"), !bZeroOutput)
83 Вызывает OutEnvironment.SetDefine(TEXT("ENABLE_BOUNDS"), bEnableBounds)
85 Выбор ветви — switch (ValueType)
87   Ветка EClearReplacementValueType::Float
88     Выбор ветви — switch (NumChannels)
90       Ветка 1
90         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("float"))
90         Выходит из ближайшего цикла или switch — break;
91       Ветка 2
91         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("float2"))
91         Выходит из ближайшего цикла или switch — break;
92       Ветка 3
92         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("float3"))
92         Выходит из ближайшего цикла или switch — break;
93       Ветка 4
93         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("float4"))
93         Выходит из ближайшего цикла или switch — break;
95     Выходит из ближайшего цикла или switch — break;
97   Ветка EClearReplacementValueType::Int32
98     Выбор ветви — switch (NumChannels)
100       Ветка 1
100         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("int"))
100         Выходит из ближайшего цикла или switch — break;
101       Ветка 2
101         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("int2"))
101         Выходит из ближайшего цикла или switch — break;
102       Ветка 3
102         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("int3"))
102         Выходит из ближайшего цикла или switch — break;
103       Ветка 4
103         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("int4"))
103         Выходит из ближайшего цикла или switch — break;
105     Выходит из ближайшего цикла или switch — break;
107   Ветка EClearReplacementValueType::Uint32
108     Выбор ветви — switch (NumChannels)
110       Ветка 1
110         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint"))
110         Выходит из ближайшего цикла или switch — break;
111       Ветка 2
111         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint2"))
111         Выходит из ближайшего цикла или switch — break;
112       Ветка 3
112         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint3"))
112         Выходит из ближайшего цикла или switch — break;
113       Ветка 4
113         Вызывает OutEnvironment.SetDefine(TEXT("VALUE_TYPE"), TEXT("uint4"))
113         Выходит из ближайшего цикла или switch — break;
115     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1522933"></a>

## TClearReplacementBase::GetClearValueParam

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 119 · function

```
TEnableIf<!bZeroOutput,T>::Type TClearReplacementBase::GetClearValueParam() const
```

AST · строки 119–119

```
119 Возвращает ClearValueParam
```

<a id="sym-1522934"></a>

## TClearReplacementBase::GetMinBoundsParam

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 120 · function

```
TEnableIf<bEnableBounds,T>::Type TClearReplacementBase::GetMinBoundsParam() const
```

AST · строки 120–120

```
120 Возвращает MinBoundsParam
```

<a id="sym-1522935"></a>

## TClearReplacementBase::GetMaxBoundsParam

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 121 · function

```
TEnableIf<bEnableBounds,T>::Type TClearReplacementBase::GetMaxBoundsParam() const
```

AST · строки 121–121

```
121 Возвращает MaxBoundsParam
```

<a id="sym-1522936"></a>

## TClearReplacementBase::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 124 · prototype

```
TClearReplacementBase::LAYOUT_FIELD(FShaderParameter,ClearValueParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522937"></a>

## TClearReplacementBase::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 125 · prototype

```
TClearReplacementBase::LAYOUT_FIELD(FShaderParameter,MinBoundsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522938"></a>

## TClearReplacementBase::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 126 · prototype

```
TClearReplacementBase::LAYOUT_FIELD(FShaderParameter,MaxBoundsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522939"></a>

## TClearReplacementCS::TClearReplacementCS

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 154 · function

```
TClearReplacementCS::TClearReplacementCS()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1522940"></a>

## TClearReplacementCS::TClearReplacementCS

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 155 · function

```
TClearReplacementCS::TClearReplacementCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 155–159

```
156 Инициализирует — : BaseType(Initializer)
158 Вызывает ClearResourceParam.Bind(Initializer.ParameterMap, TEXT("ClearResource"), SPF_Mandatory)
```

<a id="sym-1522941"></a>

## TClearReplacementCS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 161 · function

```
bool TClearReplacementCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–164

```
163 Возвращает true
```

<a id="sym-1522942"></a>

## TClearReplacementCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 166 · function

```
void TClearReplacementCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 166–180

```
168 Вызывает BaseType::ModifyCompilationEnvironment(Parameters, OutEnvironment)
170 Если (FDataDrivenShaderPlatformInfo::GetRequiresBindfulUtilityShaders(Parameters.Platform))
172   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceBindful)
175 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_X"), ThreadGroupSizeX)
176 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Y"), ThreadGroupSizeY)
177 Вызывает OutEnvironment.SetDefine(TEXT("THREADGROUPSIZE_Z"), ThreadGroupSizeZ)
178 Вызывает OutEnvironment.SetDefine(TEXT("USE_WRAPPED_GROUP_COUNT"), bUseWrappedGroupCount ? 1 : 0)
179 Вызывает OutEnvironment.SetDefine(TEXT("RESOURCE_TYPE"), uint32(ResourceType))
```

<a id="sym-1522943"></a>

## TClearReplacementCS::GetFunctionName

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 182 · function

```
const TCHAR * TClearReplacementCS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "ClearCS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает TEXT("ClearCS")
```

<a id="sym-1522944"></a>

## TClearReplacementCS::GetClearResourceParam

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 184 · function

```
const FShaderResourceParameter & TClearReplacementCS::GetClearResourceParam() const
```

Границы Ctags · строки 184–184

```
184 Возвращает ClearResourceParam
```

<a id="sym-1522945"></a>

## TClearReplacementCS::GetResourceParamIndex

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 185 · function

```
uint32 TClearReplacementCS::GetResourceParamIndex() const
```

Возвращает результат ClearResourceParam.GetBaseIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает ClearResourceParam.GetBaseIndex()
```

<a id="sym-1522946"></a>

## TClearReplacementCS::GetGroupCount

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 187 · function

```
FIntVector TClearReplacementCS::GetGroupCount(uint32 SizeX,uint32 SizeY,uint32 SizeZ)
```

AST · строки 187–198

```
189 Если (bUseWrappedGroupCount)
191   Возвращает FComputeShaderUtils::GetGroupCountWrapped(SizeX, ThreadGroupSizeX)
194 Возвращает FIntVector( FMath::DivideAndRoundUp(SizeX, ThreadGroupSizeX), FMath::DivideAndRoundUp(SizeY, ThreadGroupSizeY), FMath::DivideAndRoundUp(SizeZ, ThreadGroupSizeZ))
```

<a id="sym-1522947"></a>

## TClearReplacementCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 201 · prototype

```
TClearReplacementCS::LAYOUT_FIELD(FShaderResourceParameter,ClearResourceParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522948"></a>

## TClearReplacementVS::TClearReplacementVS

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 210 · function

```
TClearReplacementVS::TClearReplacementVS()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1522949"></a>

## TClearReplacementVS::TClearReplacementVS

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 211 · function

```
TClearReplacementVS::TClearReplacementVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 211–218

```
212 Инициализирует — : BaseType(Initializer)
214 Если (bEnableDepth)
216   Вызывает DepthParam.Bind(Initializer.ParameterMap, TEXT("Depth"), SPF_Mandatory)
```

<a id="sym-1522950"></a>

## TClearReplacementVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 220 · function

```
bool TClearReplacementVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 220–223

```
222 Возвращает true
```

<a id="sym-1522951"></a>

## TClearReplacementVS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 225 · function

```
void TClearReplacementVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 225–229

```
227 Вызывает BaseType::ModifyCompilationEnvironment(Parameters, OutEnvironment)
228 Вызывает OutEnvironment.SetDefine(TEXT("ENABLE_DEPTH"), bEnableDepth)
```

<a id="sym-1522952"></a>

## TClearReplacementVS::GetFunctionName

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 231 · function

```
const TCHAR * TClearReplacementVS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "ClearVS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает TEXT("ClearVS")
```

<a id="sym-1522953"></a>

## TClearReplacementVS::GetDepthParam

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 234 · function

```
TEnableIf<bEnableDepth,T>::Type TClearReplacementVS::GetDepthParam() const
```

AST · строки 234–237

```
236 Возвращает DepthParam
```

<a id="sym-1522954"></a>

## TClearReplacementVS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 240 · prototype

```
TClearReplacementVS::LAYOUT_FIELD(FShaderParameter,DepthParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522955"></a>

## TClearReplacementPS::TClearReplacementPS

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 249 · function

```
TClearReplacementPS::TClearReplacementPS()
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1522956"></a>

## TClearReplacementPS::TClearReplacementPS

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 250 · function

```
TClearReplacementPS::TClearReplacementPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 250–253

```
251 Инициализирует — : BaseType(Initializer)
252 Пустое тело функции.
```

<a id="sym-1522957"></a>

## TClearReplacementPS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 255 · function

```
bool TClearReplacementPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 255–258

```
257 Возвращает true
```

<a id="sym-1522958"></a>

## TClearReplacementPS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 260 · function

```
void TClearReplacementPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 260–269

```
262 Вызывает BaseType::ModifyCompilationEnvironment(Parameters, OutEnvironment)
264 Если (b128BitOutput)
266   Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_A32B32G32R32F)
268 Вызывает OutEnvironment.SetDefine(TEXT("ENABLE_DEPTH"), false)
```

<a id="sym-1522959"></a>

## TClearReplacementPS::GetFunctionName

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 271 · function

```
const TCHAR * TClearReplacementPS::GetFunctionName()
```

Возвращает результат TEXT с аргументами "ClearPS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает TEXT("ClearPS")
```

<a id="sym-1522960"></a>

## ClearUAVShader_T

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 354 · function

```
void ClearUAVShader_T(FRHIComputeCommandList & RHICmdList,FRHIUnorderedAccessView * UAV,uint32 SizeX,uint32 SizeY,uint32 SizeZ,const typename TClearReplacementTypeSelector<ValueType>::Type (& ClearValues)[NumChannels],TFunctionRef<void (FRHIComputeShader *,const FShaderResourceParameter &,bool)> ResourceBindCallback)
```

AST · строки 354–387

```
356 Операция — typedef TClearReplacementCS<ResourceType, TClearReplacementBase<ValueType, NumChannels, false, true>> FClearShader;
358 Объявляет — TShaderMapRef<FClearShader> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
359 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
360 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
362 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
364 Вызывает SetShaderValue(BatchedParameters, ComputeShader->GetClearValueParam(), ClearValues)
365 Вызывает SetShaderValue(BatchedParameters, ComputeShader->GetMinBoundsParam(), FUintVector4(0, 0, 0, 0))
366 Вызывает SetShaderValue(BatchedParameters, ComputeShader->GetMaxBoundsParam(), FUintVector4(SizeX, SizeY, SizeZ, 0))
368 Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, BatchedParameters)
370 Если (bBarriers)
372   Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
375 Вызывает ResourceBindCallback(ShaderRHI, ComputeShader->GetClearResourceParam(), true)
377 Объявляет — FIntVector GroupCount = FClearShader::GetGroupCount(SizeX, SizeY, SizeZ);
379 Вызывает RHICmdList.DispatchComputeShader(GroupCount.X, GroupCount.Y, GroupCount.Z)
381 Вызывает ResourceBindCallback(ShaderRHI, ComputeShader->GetClearResourceParam(), false)
383 Если (bBarriers)
385   Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVCompute))
```

<a id="sym-1522961"></a>

## ClearUAVShader_T

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 391 · function

```
void ClearUAVShader_T(FRHIComputeCommandList & RHICmdList,FRHIUnorderedAccessView * UAV,uint32 SizeX,uint32 SizeY,uint32 SizeZ,const typename TClearReplacementTypeSelector<ValueType>::Type (& ClearValues)[NumChannels])
```

AST · строки 391–429

```
393 Операция — typedef TClearReplacementCS<ResourceType, TClearReplacementBase<ValueType, NumChannels, false, true>> FClearShader;
395 Объявляет — TShaderMapRef<FClearShader> ComputeShader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
396 Объявляет — FRHIComputeShader* ShaderRHI = ComputeShader.GetComputeShader();
397 Вызывает SetComputePipelineState(RHICmdList, ShaderRHI)
399 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
401 Вызывает SetShaderValue(BatchedParameters, ComputeShader->GetClearValueParam(), ClearValues)
402 Вызывает SetShaderValue(BatchedParameters, ComputeShader->GetMinBoundsParam(), FUintVector4(0, 0, 0, 0))
403 Вызывает SetShaderValue(BatchedParameters, ComputeShader->GetMaxBoundsParam(), FUintVector4(SizeX, SizeY, SizeZ, 0))
405 Если (bBarriers)
407   Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
410 Вызывает SetUAVParameter(BatchedParameters, ComputeShader->GetClearResourceParam(), UAV)
412 Вызывает RHICmdList.SetBatchedShaderParameters(ShaderRHI, BatchedParameters)
414 Объявляет — const FIntVector GroupCount = FClearShader::GetGroupCount(SizeX, SizeY, SizeZ);
416 Вызывает RHICmdList.DispatchComputeShader(GroupCount.X, GroupCount.Y, GroupCount.Z)
418 Если (RHICmdList.NeedsShaderUnbinds())
420   Объявляет — FRHIBatchedShaderUnbinds& BatchedUnbinds = RHICmdList.GetScratchShaderUnbinds();
421   Вызывает UnsetUAVParameter(BatchedUnbinds, ComputeShader->GetClearResourceParam())
422   Вызывает RHICmdList.SetBatchedShaderUnbinds(ShaderRHI, BatchedUnbinds)
425 Если (bBarriers)
427   Вызывает RHICmdList.Transition(FRHITransitionInfo(UAV, ERHIAccess::UAVCompute, ERHIAccess::SRVCompute))
```

<a id="sym-1522962"></a>

## ClearUAVShader_T

Source/Runtime/RenderCore/Public/ClearReplacementShaders.h, строка 433 · function

```
void ClearUAVShader_T(FRHIComputeCommandList & RHICmdList,FRHIUnorderedAccessView * UAV,uint32 SizeX,uint32 SizeY,uint32 SizeZ,const void * ClearValues,EClearReplacementValueType ValueType)
```

AST · строки 433–449

```
435 Выбор ветви — switch (ValueType)
437   Ветка EClearReplacementValueType::Float
438     Вызывает ClearUAVShader_T<ResourceType, EClearReplacementValueType::Float, NumChannels, bBarriers>(RHICmdList, UAV, SizeX, SizeY, SizeZ, *reinterpret_cast<const float(*)[NumChannels]>(ClearValues))
439     Выходит из ближайшего цикла или switch — break;
441   Ветка EClearReplacementValueType::Uint32
442     Вызывает ClearUAVShader_T<ResourceType, EClearReplacementValueType::Uint32, NumChannels, bBarriers>(RHICmdList, UAV, SizeX, SizeY, SizeZ, *reinterpret_cast<const uint32(*)[NumChannels]>(ClearValues))
443     Выходит из ближайшего цикла или switch — break;
445   Ветка EClearReplacementValueType::Int32
446     Вызывает ClearUAVShader_T<ResourceType, EClearReplacementValueType::Int32, NumChannels, bBarriers>(RHICmdList, UAV, SizeX, SizeY, SizeZ, *reinterpret_cast<const int32(*)[NumChannels]>(ClearValues))
447     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1522963"></a>

## FFilterVertexDeclaration::~FFilterVertexDeclaration

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 43 · prototype

```
FFilterVertexDeclaration::~FFilterVertexDeclaration()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522964"></a>

## FFilterVertexDeclaration::InitRHI

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 45 · function

```
void FFilterVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 45–52

```
47 Объявляет — FVertexDeclarationElementList Elements;
48 Объявляет — uint16 Stride = sizeof(FFilterVertex);
49 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FFilterVertex, Position), VET_Float4, 0, Stride))
50 Вызывает Elements.Add(FVertexElement(0, STRUCT_OFFSET(FFilterVertex, UV), VET_Float2, 1, Stride))
51 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1522965"></a>

## FFilterVertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 54 · function

```
void FFilterVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1522966"></a>

## FEmptyVertexDeclaration::~FEmptyVertexDeclaration

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 69 · prototype

```
FEmptyVertexDeclaration::~FEmptyVertexDeclaration()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1522967"></a>

## FEmptyVertexDeclaration::InitRHI

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 71 · function

```
void FEmptyVertexDeclaration::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 71–75

```
73 Объявляет — FVertexDeclarationElementList Elements;
74 Записывает в VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1522968"></a>

## FEmptyVertexDeclaration::ReleaseRHI

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 77 · function

```
void FEmptyVertexDeclaration::ReleaseRHI()
```

Передаёт управление VertexDeclarationRHI.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает VertexDeclarationRHI.SafeRelease()
```

<a id="sym-1522969"></a>

## FScreenRectangleVertexBuffer::InitRHI

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 92 · prototype

```
void FScreenRectangleVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519687)

Комментарий исходника

```
Initialize the RHI for this rendering resource
```

<a id="sym-1522970"></a>

## FScreenRectangleIndexBuffer::InitRHI

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 102 · prototype

```
void FScreenRectangleIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519688)

Комментарий исходника

```
Initialize the RHI for this rendering resource
```

<a id="sym-1522971"></a>

## FScreenVertexShaderVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 113 · prototype

```
FScreenVertexShaderVS::SHADER_USE_PARAMETER_STRUCT(FScreenVertexShaderVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522972"></a>

## FInstancedScreenVertexShaderVS::DECLARE_GLOBAL_SHADER

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 123 · prototype

```
FInstancedScreenVertexShaderVS::DECLARE_GLOBAL_SHADER(FInstancedScreenVertexShaderVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1522973"></a>

## FInstancedScreenVertexShaderVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 124 · prototype

```
FInstancedScreenVertexShaderVS::SHADER_USE_PARAMETER_STRUCT(FInstancedScreenVertexShaderVS,FScreenVertexShaderVS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522974"></a>

## FInstancedScreenVertexShaderVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 126 · prototype

```
bool FInstancedScreenVertexShaderVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519685)

<a id="sym-1522975"></a>

## FInstancedScreenVertexShaderVS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 128 · function

```
void FInstancedScreenVertexShaderVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 128–132

```
130 Вызывает FScreenVertexShaderVS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
131 Вызывает OutEnvironment.SetDefine(TEXT("SCREEN_VS_FOR_INSTANCED_VIEWS"), 1)
```

<a id="sym-1522976"></a>

## FMobileMultiViewVertexShaderVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 143 · prototype

```
FMobileMultiViewVertexShaderVS::SHADER_USE_PARAMETER_STRUCT(FMobileMultiViewVertexShaderVS,FScreenVertexShaderVS)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522977"></a>

## FMobileMultiViewVertexShaderVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 145 · prototype

```
bool FMobileMultiViewVertexShaderVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1520.md#sym-1519686)

<a id="sym-1522978"></a>

## FMobileMultiViewVertexShaderVS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 147 · function

```
void FMobileMultiViewVertexShaderVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 147–151

```
149 Вызывает FScreenVertexShaderVS::ModifyCompilationEnvironment(Parameters, OutEnvironment)
150 Вызывает OutEnvironment.SetDefine(TEXT("SCREEN_VS_FOR_MOBILE_MULTI_VIEW"), 1)
```

<a id="sym-1522979"></a>

## FCopyRectPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 161 · prototype

```
FCopyRectPS::SHADER_USE_PARAMETER_STRUCT(FCopyRectPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522980"></a>

## FCopyRectSrvPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 174 · prototype

```
FCopyRectSrvPS::SHADER_USE_PARAMETER_STRUCT(FCopyRectSrvPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522981"></a>

## FImagePreTransformVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 187 · prototype

```
FImagePreTransformVS::SHADER_USE_PARAMETER_STRUCT(FImagePreTransformVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1522982"></a>

## FImagePreTransformVS::ShouldCompilePermutation

Source/Runtime/RenderCore/Public/CommonRenderResources.h, строка 189 · function

```
bool FImagePreTransformVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 189–192

```
191 Возвращает IsVulkanMobilePlatform(Parameters.Platform) || IsVulkanMobileSM5Platform(Parameters.Platform)
```

<a id="sym-1522983"></a>

## FCopyTextureCS::FCopyTextureCS

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 57 · function

```
FCopyTextureCS::FCopyTextureCS()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1522984"></a>

## FCopyTextureCS::FCopyTextureCS

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 58 · function

```
FCopyTextureCS::FCopyTextureCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 58–66

```
59 Инициализирует — : FGlobalShader(Initializer)
61 Вызывает DstOffsetParam.Bind(Initializer.ParameterMap, TEXT("DstOffset"), SPF_Mandatory)
62 Вызывает SrcOffsetParam.Bind(Initializer.ParameterMap, TEXT("SrcOffset"), SPF_Mandatory)
63 Вызывает DimensionsParam.Bind(Initializer.ParameterMap, TEXT("Dimensions"), SPF_Mandatory)
64 Вызывает SrcResourceParam.Bind(Initializer.ParameterMap, TEXT("SrcResource"), SPF_Mandatory)
65 Вызывает DstResourceParam.Bind(Initializer.ParameterMap, TEXT("DstResource"), SPF_Mandatory)
```

<a id="sym-1522985"></a>

## FCopyTextureCS::ModifyCompilationEnvironment

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 69 · function

```
void FCopyTextureCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 69–77

```
71 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
73 Если (FDataDrivenShaderPlatformInfo::GetRequiresBindfulUtilityShaders(Parameters.Platform))
75   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceBindful)
```

<a id="sym-1522986"></a>

## FCopyTextureCS::GetSrcResourceParam

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 79 · function

```
const FShaderResourceParameter & FCopyTextureCS::GetSrcResourceParam()
```

Границы Ctags · строки 79–79

```
79 Возвращает SrcResourceParam
```

<a id="sym-1522987"></a>

## FCopyTextureCS::GetDstResourceParam

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 80 · function

```
const FShaderResourceParameter & FCopyTextureCS::GetDstResourceParam()
```

Границы Ctags · строки 80–80

```
80 Возвращает DstResourceParam
```

<a id="sym-1522988"></a>

## FCopyTextureCS::Dispatch

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 82 · function

```
void FCopyTextureCS::Dispatch(FRHIComputeCommandList & RHICmdList,const CopyTextureCS::DispatchContext & Context,FIntVector const & SrcOffset,FIntVector const & DstOffset,FIntVector const & Dimensions)
```

AST · строки 82–106

```
90 Вызывает check(SrcOffset.GetMin() >= 0 && DstOffset.GetMin() >= 0 && Dimensions.GetMin() >= 0)
91 Вызывает check(Context.DstType != ECopyTextureResourceType::Texture2D || Dimensions.Z <= 1)
93 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
95 Вызывает SetShaderValue(BatchedParameters, SrcOffsetParam, SrcOffset)
96 Вызывает SetShaderValue(BatchedParameters, DstOffsetParam, DstOffset)
97 Вызывает SetShaderValue(BatchedParameters, DimensionsParam, Dimensions)
99 Вызывает RHICmdList.SetBatchedShaderParameters(RHICmdList.GetBoundComputeShader(), BatchedParameters)
101 Вызывает RHICmdList.DispatchComputeShader( FMath::DivideAndRoundUp(uint32(Dimensions.X), Context.ThreadGroupSizeX), FMath::DivideAndRoundUp(uint32(Dimensions.Y), Context.ThreadGroupSizeY), FMath::DivideAndRoundUp(uint32(Dimensions.Z), Context.ThreadGroupSizeZ) )
```

<a id="sym-1522989"></a>

## FCopyTextureCS::SelectShader

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 108 · prototype

```
TShaderRef<FCopyTextureCS> FCopyTextureCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,ECopyTextureResourceType SrcType,ECopyTextureResourceType DstType,ECopyTextureValueType ValueType,CopyTextureCS::DispatchContext & OutContext)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523008)

<a id="sym-1522990"></a>

## FCopyTextureCS::SelectShader

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 112 · prototype

```
TShaderRef<FCopyTextureCS> FCopyTextureCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,CopyTextureCS::DispatchContext & OutContext)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523005)

<a id="sym-1522991"></a>

## FCopyTextureCS::SelectShader

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 115 · prototype

```
TShaderRef<FCopyTextureCS> FCopyTextureCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,ECopyTextureResourceType DstType,ECopyTextureValueType ValueType,CopyTextureCS::DispatchContext & OutContext)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523007)

<a id="sym-1522992"></a>

## FCopyTextureCS::SelectShader

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 118 · prototype

```
TShaderRef<FCopyTextureCS> FCopyTextureCS::SelectShader(FGlobalShaderMap * GlobalShaderMap,ECopyTextureValueType ValueType,CopyTextureCS::DispatchContext & OutContext)
```

[Разбор связанной реализации](symbols-1524.md#sym-1523006)

<a id="sym-1522993"></a>

## FCopyTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 120 · prototype

```
FCopyTextureCS::LAYOUT_FIELD(FShaderParameter,DstOffsetParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522994"></a>

## FCopyTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 121 · prototype

```
FCopyTextureCS::LAYOUT_FIELD(FShaderParameter,SrcOffsetParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522995"></a>

## FCopyTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 122 · prototype

```
FCopyTextureCS::LAYOUT_FIELD(FShaderParameter,DimensionsParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522996"></a>

## FCopyTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 123 · prototype

```
FCopyTextureCS::LAYOUT_FIELD(FShaderResourceParameter,SrcResourceParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522997"></a>

## FCopyTextureCS::LAYOUT_FIELD

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 124 · prototype

```
FCopyTextureCS::LAYOUT_FIELD(FShaderResourceParameter,DstResourceParam)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1522998"></a>

## TCopyResourceCS::TCopyResourceCS

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 135 · function

```
TCopyResourceCS::TCopyResourceCS()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1522999"></a>

## TCopyResourceCS::TCopyResourceCS

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 136 · function

```
TCopyResourceCS::TCopyResourceCS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 136–138

```
137 Инициализирует — : FCopyTextureCS(Initializer)
138 Пустое тело функции.
```

<a id="sym-1523000"></a>

## TCopyResourceCS::GetSourceFilename

Source/Runtime/RenderCore/Public/CopyTextureShaders.h, строка 144 · function

```
const TCHAR * TCopyResourceCS::GetSourceFilename()
```

Возвращает результат TEXT с аргументами "/Engine/Private/CopyTextureShaders.usf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает TEXT("/Engine/Private/CopyTextureShaders.usf")
```

