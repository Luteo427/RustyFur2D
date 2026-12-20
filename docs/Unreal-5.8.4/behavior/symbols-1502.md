# Записи 1501001–1502000

[По модулям](README.md) · [Предыдущий том](symbols-1501.md) · [Следующий том](symbols-1503.md)

<a id="sym-1501001"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 211 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001502()
```

Лямбда AST · строки 211–218

```
210 Захват лямбды — [this]
212 Вызывает It("should create an empty structure.", [this]() { OtherStructure = BlockStructure; TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); })
```

<a id="sym-1501002"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001502::__anonc8e065001602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 213 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001502::__anonc8e065001602()
```

Лямбда AST · строки 213–217

```
212 Захват лямбды — [this]
214 Записывает в OtherStructure значение BlockStructure
215 Вызывает TEST_NULL(OtherStructure.GetHead())
216 Вызывает TEST_NULL(OtherStructure.GetTail())
```

<a id="sym-1501003"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 221 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001702()
```

Лямбда AST · строки 221–241

```
220 Захват лямбды — [this]
222 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
230 Вызывает It("should create an equal structure.", [this]() { OtherStructure = BlockStructure; TEST_EQUAL(ToArrayU64(OtherStructure), ToArrayU64(BlockStructure)); })
236 Вызывает It("should not share memory.", [this]() { OtherStructure = BlockStructure; TEST_TRUE(EnumeratePtrs(OtherStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0); })
```

<a id="sym-1501004"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001702::__anonc8e065001802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 223 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001702::__anonc8e065001802()
```

Лямбда AST · строки 223–228

```
222 Захват лямбды — [this]
224 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
226   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501005"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001702::__anonc8e065001902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 231 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001702::__anonc8e065001902()
```

Лямбда AST · строки 231–234

```
230 Захват лямбды — [this]
232 Записывает в OtherStructure значение BlockStructure
233 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), ToArrayU64(BlockStructure))
```

<a id="sym-1501006"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001702::__anonc8e065001a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 237 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001302::__anonc8e065001702::__anonc8e065001a02()
```

Лямбда AST · строки 237–240

```
236 Захват лямбды — [this]
238 Записывает в OtherStructure значение BlockStructure
239 Вызывает TEST_TRUE(EnumeratePtrs(OtherStructure).Intersect(EnumeratePtrs(BlockStructure)).Num() == 0)
```

<a id="sym-1501007"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 245 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02()
```

Лямбда AST · строки 245–302

```
244 Захват лямбды — [this]
246 Вызывает BeforeEach([this]() { OtherStructure.Add(5, 7); OtherStructure.Add(19, 12); OtherStructure.Add(42, 2); })
253 Вызывает Describe("when moving from an empty structure", [this]() { It("should become an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); It("should leave source as an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
270 Вызывает Describe("when moving from a non-empty structure", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should take memory ownership.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); const FBlockEntry* TailPtr = BlockStructure.GetTail(); OtherStructure = MoveTemp(BlockStructure); TEST_EQUAL(OtherStructure.GetHead(), HeadPtr); TEST_EQUAL(OtherStructure.GetTail(), TailPtr); }); It("should become a structure with same data.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should make source an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
```

<a id="sym-1501008"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065001c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 247 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065001c02()
```

Лямбда AST · строки 247–251

```
246 Захват лямбды — [this]
248 Вызывает OtherStructure.Add(5, 7)
249 Вызывает OtherStructure.Add(19, 12)
250 Вызывает OtherStructure.Add(42, 2)
```

<a id="sym-1501009"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065001d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 254 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065001d02()
```

Лямбда AST · строки 254–268

```
253 Захват лямбды — [this]
255 Вызывает It("should become an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); })
262 Вызывает It("should leave source as an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1501010"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065001d02::__anonc8e065001e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 256 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065001d02::__anonc8e065001e02()
```

Лямбда AST · строки 256–260

```
255 Захват лямбды — [this]
257 Записывает в OtherStructure значение MoveTemp(BlockStructure)
258 Вызывает TEST_NULL(OtherStructure.GetHead())
259 Вызывает TEST_NULL(OtherStructure.GetTail())
```

<a id="sym-1501011"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065001d02::__anonc8e065001f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 263 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065001d02::__anonc8e065001f02()
```

Лямбда AST · строки 263–267

```
262 Захват лямбды — [this]
264 Записывает в OtherStructure значение MoveTemp(BlockStructure)
265 Вызывает TEST_NULL(BlockStructure.GetHead())
266 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501012"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 271 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002()
```

Лямбда AST · строки 271–301

```
270 Захват лямбды — [this]
272 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
280 Вызывает It("should take memory ownership.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); const FBlockEntry* TailPtr = BlockStructure.GetTail(); OtherStructure = MoveTemp(BlockStructure); TEST_EQUAL(OtherStructure.GetHead(), HeadPtr); TEST_EQUAL(OtherStructure.GetTail(), TailPtr); })
289 Вызывает It("should become a structure with same data.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); })
295 Вызывает It("should make source an empty structure.", [this]() { OtherStructure = MoveTemp(BlockStructure); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1501013"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002::__anonc8e065002102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 273 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002::__anonc8e065002102()
```

Лямбда AST · строки 273–278

```
272 Захват лямбды — [this]
274 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
276   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501014"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002::__anonc8e065002202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 281 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002::__anonc8e065002202()
```

Лямбда AST · строки 281–287

```
280 Захват лямбды — [this]
282 Объявляет — const FBlockEntry* HeadPtr = BlockStructure.GetHead();
283 Объявляет — const FBlockEntry* TailPtr = BlockStructure.GetTail();
284 Записывает в OtherStructure значение MoveTemp(BlockStructure)
285 Вызывает TEST_EQUAL(OtherStructure.GetHead(), HeadPtr)
286 Вызывает TEST_EQUAL(OtherStructure.GetTail(), TailPtr)
```

<a id="sym-1501015"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002::__anonc8e065002302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 290 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002::__anonc8e065002302()
```

Лямбда AST · строки 290–293

```
289 Захват лямбды — [this]
291 Записывает в OtherStructure значение MoveTemp(BlockStructure)
292 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks)
```

<a id="sym-1501016"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002::__anonc8e065002402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 296 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065001b02::__anonc8e065002002::__anonc8e065002402()
```

Лямбда AST · строки 296–300

```
295 Захват лямбды — [this]
297 Записывает в OtherStructure значение MoveTemp(BlockStructure)
298 Вызывает TEST_NULL(BlockStructure.GetHead())
299 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501017"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 305 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502()
```

Лямбда AST · строки 305–339

```
304 Захват лямбды — [this]
306 Вызывает Describe("when currently an empty structure", [this]() { It("should return nullptr.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); TEST_NULL(HeadPtr); }); })
315 Вызывает Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return valid ptr.", [this]() { TEST_NOT_NULL(BlockStructure.GetHead()); }); It("should return the ptr to the head block.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); if (HeadPtr != nullptr) { TEST_EQUAL(ARRAYU64(HeadPtr->GetOffset(), HeadPtr->GetSize()), ArrayHead(SetupBlocks)); } }); })
```

<a id="sym-1501018"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 307 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002602()
```

Лямбда AST · строки 307–313

```
306 Захват лямбды — [this]
308 Вызывает It("should return nullptr.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); TEST_NULL(HeadPtr); })
```

<a id="sym-1501019"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002602::__anonc8e065002702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 309 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002602::__anonc8e065002702()
```

Лямбда AST · строки 309–312

```
308 Захват лямбды — [this]
310 Объявляет — const FBlockEntry* HeadPtr = BlockStructure.GetHead();
311 Вызывает TEST_NULL(HeadPtr)
```

<a id="sym-1501020"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 316 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002802()
```

Лямбда AST · строки 316–338

```
315 Захват лямбды — [this]
317 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
325 Вызывает It("should return valid ptr.", [this]() { TEST_NOT_NULL(BlockStructure.GetHead()); })
330 Вызывает It("should return the ptr to the head block.", [this]() { const FBlockEntry* HeadPtr = BlockStructure.GetHead(); if (HeadPtr != nullptr) { TEST_EQUAL(ARRAYU64(HeadPtr->GetOffset(), HeadPtr->GetSize()), ArrayHead(SetupBlocks)); } })
```

<a id="sym-1501021"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002802::__anonc8e065002902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 318 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002802::__anonc8e065002902()
```

Лямбда AST · строки 318–323

```
317 Захват лямбды — [this]
319 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
321   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501022"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002802::__anonc8e065002a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 326 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002802::__anonc8e065002a02()
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [this]
327 Вызывает TEST_NOT_NULL(BlockStructure.GetHead())
```

<a id="sym-1501023"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002802::__anonc8e065002b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 331 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002502::__anonc8e065002802::__anonc8e065002b02()
```

Лямбда AST · строки 331–337

```
330 Захват лямбды — [this]
332 Объявляет — const FBlockEntry* HeadPtr = BlockStructure.GetHead();
333 Если (HeadPtr != nullptr)
335   Вызывает TEST_EQUAL(ARRAYU64(HeadPtr->GetOffset(), HeadPtr->GetSize()), ArrayHead(SetupBlocks))
```

<a id="sym-1501024"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 342 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02()
```

Лямбда AST · строки 342–376

```
341 Захват лямбды — [this]
343 Вызывает Describe("when currently an empty structure", [this]() { It("should return nullptr.", [this]() { const FBlockEntry* TailPtr = BlockStructure.GetTail(); TEST_NULL(TailPtr); }); })
352 Вызывает Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return valid ptr.", [this]() { TEST_NOT_NULL(BlockStructure.GetTail()); }); It("should return the ptr to the head block.", [this]() { const FBlockEntry* TailPtr = BlockStructure.GetTail(); if (TailPtr != nullptr) { TEST_EQUAL(ARRAYU64(TailPtr->GetOffset(), TailPtr->GetSize()), ArrayTail(SetupBlocks)); } }); })
```

<a id="sym-1501025"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 344 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002d02()
```

Лямбда AST · строки 344–350

```
343 Захват лямбды — [this]
345 Вызывает It("should return nullptr.", [this]() { const FBlockEntry* TailPtr = BlockStructure.GetTail(); TEST_NULL(TailPtr); })
```

<a id="sym-1501026"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002d02::__anonc8e065002e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 346 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002d02::__anonc8e065002e02()
```

Лямбда AST · строки 346–349

```
345 Захват лямбды — [this]
347 Объявляет — const FBlockEntry* TailPtr = BlockStructure.GetTail();
348 Вызывает TEST_NULL(TailPtr)
```

<a id="sym-1501027"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 353 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002f02()
```

Лямбда AST · строки 353–375

```
352 Захват лямбды — [this]
354 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
362 Вызывает It("should return valid ptr.", [this]() { TEST_NOT_NULL(BlockStructure.GetTail()); })
367 Вызывает It("should return the ptr to the head block.", [this]() { const FBlockEntry* TailPtr = BlockStructure.GetTail(); if (TailPtr != nullptr) { TEST_EQUAL(ARRAYU64(TailPtr->GetOffset(), TailPtr->GetSize()), ArrayTail(SetupBlocks)); } })
```

<a id="sym-1501028"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002f02::__anonc8e065003002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 355 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002f02::__anonc8e065003002()
```

Лямбда AST · строки 355–360

```
354 Захват лямбды — [this]
356 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
358   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501029"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002f02::__anonc8e065003102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 363 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002f02::__anonc8e065003102()
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [this]
364 Вызывает TEST_NOT_NULL(BlockStructure.GetTail())
```

<a id="sym-1501030"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002f02::__anonc8e065003202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 368 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065002c02::__anonc8e065002f02::__anonc8e065003202()
```

Лямбда AST · строки 368–374

```
367 Захват лямбды — [this]
369 Объявляет — const FBlockEntry* TailPtr = BlockStructure.GetTail();
370 Если (TailPtr != nullptr)
372   Вызывает TEST_EQUAL(ARRAYU64(TailPtr->GetOffset(), TailPtr->GetSize()), ArrayTail(SetupBlocks))
```

<a id="sym-1501031"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 379 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302()
```

Лямбда AST · строки 379–407

```
378 Захват лямбды — [this]
380 Вызывает Describe("when currently an empty structure", [this]() { It("should stay as an empty structure.", [this]() { BlockStructure.Empty(); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
390 Вызывает Describe("when some blocks already exist", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should become an empty structure.", [this]() { BlockStructure.Empty(); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
```

<a id="sym-1501032"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 381 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003402()
```

Лямбда AST · строки 381–388

```
380 Захват лямбды — [this]
382 Вызывает It("should stay as an empty structure.", [this]() { BlockStructure.Empty(); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1501033"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003402::__anonc8e065003502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 383 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003402::__anonc8e065003502()
```

Лямбда AST · строки 383–387

```
382 Захват лямбды — [this]
384 Вызывает BlockStructure.Empty()
385 Вызывает TEST_NULL(BlockStructure.GetHead())
386 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501034"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 391 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003602()
```

Лямбда AST · строки 391–406

```
390 Захват лямбды — [this]
392 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
400 Вызывает It("should become an empty structure.", [this]() { BlockStructure.Empty(); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1501035"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003602::__anonc8e065003702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 393 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003602::__anonc8e065003702()
```

Лямбда AST · строки 393–398

```
392 Захват лямбды — [this]
394 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
396   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501036"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003602::__anonc8e065003802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 401 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003302::__anonc8e065003602::__anonc8e065003802()
```

Лямбда AST · строки 401–405

```
400 Захват лямбды — [this]
402 Вызывает BlockStructure.Empty()
403 Вызывает TEST_NULL(BlockStructure.GetHead())
404 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501037"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 410 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902()
```

Лямбда AST · строки 410–861

```
409 Захват лямбды — [this]
411 Цикл — for (int32 DirIdx = 0; DirIdx < DirTypes.Num(); ++DirIdx)
413   Объявляет — ESearchDir::Type Dir = DirTypes[DirIdx];
414   Вызывает Describe(FString::Printf(TEXT("when called with %s"), *DirNames[DirIdx]), [this, Dir]() { Describe("when currently an empty structure", [this, Dir]() { Describe("when adding a single block", [this, Dir]() { It("should result in containing the single block.", [this, Dir]() { BlockStructure.Add(70, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(70, 10)); }); It("should stay empty when adding zero.", [this, Dir]() { BlockStructure.Add(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when adding multiple blocks", [this, Dir]() { It("should result in containing each of the blocks.", [this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine right adjacent blocks.", [this, Dir]() { BlockStructure.Add(10, 7, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(22, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); It("should combine left adjacent blocks.", [this, Dir]() { BlockStructure.Add(22, 9, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(10, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); }); Describe("when adding another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(OtherStructure)); }); }); }); Describe("when some blocks already exist", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should ignore zero size block left of head.", [this, Dir]() { BlockStructure.Add(0, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block right of tail.", [this, Dir]() { BlockStructure.Add(100, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block in empty space.", [this, Dir]() { BlockStructure.Add(28, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new head.", [this, Dir]() { BlockStructure.Add(0, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(0, 6) + SetupBlocks); }); It("should grow left an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(8, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow left an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(8, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow left an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow right an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(15, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow right an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(12, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow right an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(10, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow outwards an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 9))); }); It("should combine an existing head with second block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(15, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); }); It("should combine an existing head with second block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(13, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); }); It("should swallow a block enclosed in existing head from left edge to inside.", [this, Dir]() { BlockStructure.Add(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing head from inside to right edge.", [this, Dir]() { BlockStructure.Add(12, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing head.", [this, Dir]() { BlockStructure.Add(11, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing head.", [this, Dir]() { BlockStructure.Add(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new tail.", [this, Dir]() { BlockStructure.Add(50, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks + ARRAYU64(50, 6)); }); It("should grow left an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(38, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow left an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(38, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow left an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow right an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(45, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow right an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(42, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow right an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(40, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow outwards an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 9))); }); It("should combine an existing tail with second last block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(33, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); }); It("should combine an existing tail with second last block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(31, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); }); It("should swallow a block enclosed in existing tail from left edge to inside.", [this, Dir]() { BlockStructure.Add(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing tail from inside to right edge.", [this, Dir]() { BlockStructure.Add(42, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing tail.", [this, Dir]() { BlockStructure.Add(41, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing tail.", [this, Dir]() { BlockStructure.Add(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new middle block.", [this, Dir]() { BlockStructure.Add(16, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 2) + ArrayChopLeft(SetupBlocks, 2)); }); It("should grow left an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(18, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow left an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(18, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow left an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow right an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(27, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow right an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(26, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow right an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(20, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow outwards an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 11))); }); It("should combine existing blocks when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine existing blocks when overlapping the gap.", [this, Dir]() { BlockStructure.Add(26, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should swallow a block enclosed in existing middle block from left edge to inside.", [this, Dir]() { BlockStructure.Add(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing middle block from inside to right edge.", [this, Dir]() { BlockStructure.Add(24, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing middle block.", [this, Dir]() { BlockStructure.Add(21, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing middle block.", [this, Dir]() { BlockStructure.Add(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine blocks when left of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(5, 25, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 28) + ArrayTail(SetupBlocks)); }); It("should combine blocks when start of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(10, 20, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when inside of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(12, 18, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when left of second block up to right of second last block.", [this, Dir]() { BlockStructure.Add(16, 23, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when start of second block up to end of second last block.", [this, Dir]() { BlockStructure.Add(20, 13, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when inside of second block up to inside of second last block.", [this, Dir]() { BlockStructure.Add(22, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when end of second block up to start of second last block.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when overlapping whole structure.", [this, Dir]() { BlockStructure.Add(5, 45, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 45)); }); Describe("when adding another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); }); Describe("when adding a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 3, 10, 5, 16, 3, 20, 7, 28, 1, 30, 3, 35, 4, 40, 5, 50, 6)); }); }); Describe("when adding a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 5, Dir); OtherStructure.Add(19, 9, Dir); OtherStructure.Add(33, 7, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 10, 19, 9, 30, 15)); }); }); }); })
```

<a id="sym-1501038"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 415 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02()
```

Лямбда AST · строки 415–859

```
414 Захват лямбды — [this, Dir]
416 Вызывает Describe("when currently an empty structure", [this, Dir]() { Describe("when adding a single block", [this, Dir]() { It("should result in containing the single block.", [this, Dir]() { BlockStructure.Add(70, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(70, 10)); }); It("should stay empty when adding zero.", [this, Dir]() { BlockStructure.Add(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when adding multiple blocks", [this, Dir]() { It("should result in containing each of the blocks.", [this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine right adjacent blocks.", [this, Dir]() { BlockStructure.Add(10, 7, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(22, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); It("should combine left adjacent blocks.", [this, Dir]() { BlockStructure.Add(22, 9, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(10, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); }); Describe("when adding another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(OtherStructure)); }); }); })
480 Вызывает Describe("when some blocks already exist", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should ignore zero size block left of head.", [this, Dir]() { BlockStructure.Add(0, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block right of tail.", [this, Dir]() { BlockStructure.Add(100, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block in empty space.", [this, Dir]() { BlockStructure.Add(28, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new head.", [this, Dir]() { BlockStructure.Add(0, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(0, 6) + SetupBlocks); }); It("should grow left an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(8, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow left an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(8, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow left an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); }); It("should grow right an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(15, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow right an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(12, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow right an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(10, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); }); It("should grow outwards an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 9))); }); It("should combine an existing head with second block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(15, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); }); It("should combine an existing head with second block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(13, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); }); It("should swallow a block enclosed in existing head from left edge to inside.", [this, Dir]() { BlockStructure.Add(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing head from inside to right edge.", [this, Dir]() { BlockStructure.Add(12, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing head.", [this, Dir]() { BlockStructure.Add(11, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing head.", [this, Dir]() { BlockStructure.Add(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new tail.", [this, Dir]() { BlockStructure.Add(50, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks + ARRAYU64(50, 6)); }); It("should grow left an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(38, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow left an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(38, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow left an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); }); It("should grow right an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(45, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow right an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(42, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow right an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(40, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); }); It("should grow outwards an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 9))); }); It("should combine an existing tail with second last block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(33, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); }); It("should combine an existing tail with second last block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(31, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); }); It("should swallow a block enclosed in existing tail from left edge to inside.", [this, Dir]() { BlockStructure.Add(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing tail from inside to right edge.", [this, Dir]() { BlockStructure.Add(42, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing tail.", [this, Dir]() { BlockStructure.Add(41, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing tail.", [this, Dir]() { BlockStructure.Add(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should insert a new middle block.", [this, Dir]() { BlockStructure.Add(16, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 2) + ArrayChopLeft(SetupBlocks, 2)); }); It("should grow left an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(18, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow left an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(18, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow left an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); }); It("should grow right an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(27, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow right an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(26, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow right an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(20, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); }); It("should grow outwards an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 11))); }); It("should combine existing blocks when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine existing blocks when overlapping the gap.", [this, Dir]() { BlockStructure.Add(26, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should swallow a block enclosed in existing middle block from left edge to inside.", [this, Dir]() { BlockStructure.Add(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block enclosed in existing middle block from inside to right edge.", [this, Dir]() { BlockStructure.Add(24, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block fully enclosed in existing middle block.", [this, Dir]() { BlockStructure.Add(21, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should swallow a block perfectly matching an existing middle block.", [this, Dir]() { BlockStructure.Add(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine blocks when left of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(5, 25, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 28) + ArrayTail(SetupBlocks)); }); It("should combine blocks when start of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(10, 20, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when inside of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(12, 18, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when left of second block up to right of second last block.", [this, Dir]() { BlockStructure.Add(16, 23, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 23) + ArrayTail(SetupBlocks)); }); It("should combine blocks when start of second block up to end of second last block.", [this, Dir]() { BlockStructure.Add(20, 13, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when inside of second block up to inside of second last block.", [this, Dir]() { BlockStructure.Add(22, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when end of second block up to start of second last block.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); }); It("should combine blocks when overlapping whole structure.", [this, Dir]() { BlockStructure.Add(5, 45, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 45)); }); Describe("when adding another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); }); Describe("when adding a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 3, 10, 5, 16, 3, 20, 7, 28, 1, 30, 3, 35, 4, 40, 5, 50, 6)); }); }); Describe("when adding a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 5, Dir); OtherStructure.Add(19, 9, Dir); OtherStructure.Add(33, 7, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 10, 19, 9, 30, 15)); }); }); })
```

<a id="sym-1501039"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 417 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02()
```

Лямбда AST · строки 417–478

```
416 Захват лямбды — [this, Dir]
418 Вызывает Describe("when adding a single block", [this, Dir]() { It("should result in containing the single block.", [this, Dir]() { BlockStructure.Add(70, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(70, 10)); }); It("should stay empty when adding zero.", [this, Dir]() { BlockStructure.Add(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
434 Вызывает Describe("when adding multiple blocks", [this, Dir]() { It("should result in containing each of the blocks.", [this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should combine right adjacent blocks.", [this, Dir]() { BlockStructure.Add(10, 7, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(22, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); It("should combine left adjacent blocks.", [this, Dir]() { BlockStructure.Add(22, 9, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(10, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); }); })
462 Вызывает Describe("when adding another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(OtherStructure)); }); })
```

<a id="sym-1501040"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 419 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003c02()
```

Лямбда AST · строки 419–432

```
418 Захват лямбды — [this, Dir]
420 Вызывает It("should result in containing the single block.", [this, Dir]() { BlockStructure.Add(70, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(70, 10)); })
426 Вызывает It("should stay empty when adding zero.", [this, Dir]() { BlockStructure.Add(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1501041"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003c02::__anonc8e065003d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 421 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003c02::__anonc8e065003d02()
```

Лямбда AST · строки 421–424

```
420 Захват лямбды — [this, Dir]
422 Вызывает BlockStructure.Add(70, 10, Dir)
423 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(70, 10))
```

<a id="sym-1501042"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003c02::__anonc8e065003e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 427 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003c02::__anonc8e065003e02()
```

Лямбда AST · строки 427–431

```
426 Захват лямбды — [this, Dir]
428 Вызывает BlockStructure.Add(70, 0, Dir)
429 Вызывает TEST_NULL(BlockStructure.GetHead())
430 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501043"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 435 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003f02()
```

Лямбда AST · строки 435–460

```
434 Захват лямбды — [this, Dir]
436 Вызывает It("should result in containing each of the blocks.", [this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
445 Вызывает It("should combine right adjacent blocks.", [this, Dir]() { BlockStructure.Add(10, 7, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(22, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); })
453 Вызывает It("should combine left adjacent blocks.", [this, Dir]() { BlockStructure.Add(22, 9, Dir); BlockStructure.Add(17, 5, Dir); BlockStructure.Add(10, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21)); })
```

<a id="sym-1501044"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003f02::__anonc8e065004002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 437 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003f02::__anonc8e065004002()
```

Лямбда AST · строки 437–443

```
436 Захват лямбды — [this, Dir]
438 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
440   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir)
442 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501045"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003f02::__anonc8e065004102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 446 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003f02::__anonc8e065004102()
```

Лямбда AST · строки 446–451

```
445 Захват лямбды — [this, Dir]
447 Вызывает BlockStructure.Add(10, 7, Dir)
448 Вызывает BlockStructure.Add(17, 5, Dir)
449 Вызывает BlockStructure.Add(22, 9, Dir)
450 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21))
```

<a id="sym-1501046"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003f02::__anonc8e065004202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 454 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065003f02::__anonc8e065004202()
```

Лямбда AST · строки 454–459

```
453 Захват лямбды — [this, Dir]
455 Вызывает BlockStructure.Add(22, 9, Dir)
456 Вызывает BlockStructure.Add(17, 5, Dir)
457 Вызывает BlockStructure.Add(10, 7, Dir)
458 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 21))
```

<a id="sym-1501047"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065004302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 463 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065004302()
```

Лямбда AST · строки 463–477

```
462 Захват лямбды — [this, Dir]
464 Вызывает BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } })
472 Вызывает It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(OtherStructure)); })
```

<a id="sym-1501048"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065004302::__anonc8e065004402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 465 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065004302::__anonc8e065004402()
```

Лямбда AST · строки 465–470

```
464 Захват лямбды — [this, Dir]
466 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
468   Вызывает OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir)
```

<a id="sym-1501049"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065004302::__anonc8e065004502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 473 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065003b02::__anonc8e065004302::__anonc8e065004502()
```

Лямбда AST · строки 473–476

```
472 Захват лямбды — [this, Dir]
474 Вызывает BlockStructure.Add(OtherStructure, Dir)
475 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ToArrayU64(OtherStructure))
```

<a id="sym-1501050"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 481 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602()
```

Лямбда AST · строки 481–858

```
480 Захват лямбды — [this, Dir]
482 Вызывает BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } })
490 Вызывает It("should ignore zero size block left of head.", [this, Dir]() { BlockStructure.Add(0, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
496 Вызывает It("should ignore zero size block right of tail.", [this, Dir]() { BlockStructure.Add(100, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
502 Вызывает It("should ignore zero size block in empty space.", [this, Dir]() { BlockStructure.Add(28, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
508 Вызывает It("should insert a new head.", [this, Dir]() { BlockStructure.Add(0, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(0, 6) + SetupBlocks); })
514 Вызывает It("should grow left an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(8, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); })
520 Вызывает It("should grow left an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(8, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); })
526 Вызывает It("should grow left an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7))); })
532 Вызывает It("should grow right an existing head with adjacent block.", [this, Dir]() { BlockStructure.Add(15, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); })
538 Вызывает It("should grow right an existing head with partial overlapped block.", [this, Dir]() { BlockStructure.Add(12, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); })
544 Вызывает It("should grow right an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(10, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9))); })
550 Вызывает It("should grow outwards an existing head with fully overlapped block.", [this, Dir]() { BlockStructure.Add(8, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 9))); })
556 Вызывает It("should combine an existing head with second block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(15, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); })
562 Вызывает It("should combine an existing head with second block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(13, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4)); })
568 Вызывает It("should swallow a block enclosed in existing head from left edge to inside.", [this, Dir]() { BlockStructure.Add(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
574 Вызывает It("should swallow a block enclosed in existing head from inside to right edge.", [this, Dir]() { BlockStructure.Add(12, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
580 Вызывает It("should swallow a block fully enclosed in existing head.", [this, Dir]() { BlockStructure.Add(11, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
586 Вызывает It("should swallow a block perfectly matching an existing head.", [this, Dir]() { BlockStructure.Add(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
592 Вызывает It("should insert a new tail.", [this, Dir]() { BlockStructure.Add(50, 6, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks + ARRAYU64(50, 6)); })
598 Вызывает It("should grow left an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(38, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); })
604 Вызывает It("should grow left an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(38, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); })
610 Вызывает It("should grow left an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7))); })
616 Вызывает It("should grow right an existing tail with adjacent block.", [this, Dir]() { BlockStructure.Add(45, 4, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); })
622 Вызывает It("should grow right an existing tail with partial overlapped block.", [this, Dir]() { BlockStructure.Add(42, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); })
628 Вызывает It("should grow right an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(40, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9))); })
634 Вызывает It("should grow outwards an existing tail with fully overlapped block.", [this, Dir]() { BlockStructure.Add(38, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 9))); })
640 Вызывает It("should combine an existing tail with second last block when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(33, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); })
646 Вызывает It("should combine an existing tail with second last block when overlapping the gap.", [this, Dir]() { BlockStructure.Add(31, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15)); })
652 Вызывает It("should swallow a block enclosed in existing tail from left edge to inside.", [this, Dir]() { BlockStructure.Add(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
658 Вызывает It("should swallow a block enclosed in existing tail from inside to right edge.", [this, Dir]() { BlockStructure.Add(42, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
664 Вызывает It("should swallow a block fully enclosed in existing tail.", [this, Dir]() { BlockStructure.Add(41, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
670 Вызывает It("should swallow a block perfectly matching an existing tail.", [this, Dir]() { BlockStructure.Add(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
676 Вызывает It("should insert a new middle block.", [this, Dir]() { BlockStructure.Add(16, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 2) + ArrayChopLeft(SetupBlocks, 2)); })
682 Вызывает It("should grow left an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(18, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); })
688 Вызывает It("should grow left an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(18, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); })
694 Вызывает It("should grow left an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9))); })
700 Вызывает It("should grow right an existing middle block with adjacent block.", [this, Dir]() { BlockStructure.Add(27, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); })
706 Вызывает It("should grow right an existing middle block with partial overlapped block.", [this, Dir]() { BlockStructure.Add(26, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); })
712 Вызывает It("should grow right an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(20, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9))); })
718 Вызывает It("should grow outwards an existing middle block with fully overlapped block.", [this, Dir]() { BlockStructure.Add(18, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 11))); })
724 Вызывает It("should combine existing blocks when exactly filling the gap.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); })
730 Вызывает It("should combine existing blocks when overlapping the gap.", [this, Dir]() { BlockStructure.Add(26, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); })
736 Вызывает It("should swallow a block enclosed in existing middle block from left edge to inside.", [this, Dir]() { BlockStructure.Add(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
742 Вызывает It("should swallow a block enclosed in existing middle block from inside to right edge.", [this, Dir]() { BlockStructure.Add(24, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
748 Вызывает It("should swallow a block fully enclosed in existing middle block.", [this, Dir]() { BlockStructure.Add(21, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
754 Вызывает It("should swallow a block perfectly matching an existing middle block.", [this, Dir]() { BlockStructure.Add(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
760 Вызывает It("should combine blocks when left of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(5, 25, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 28) + ArrayTail(SetupBlocks)); })
766 Вызывает It("should combine blocks when start of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(10, 20, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); })
772 Вызывает It("should combine blocks when inside of head up to edge of middle block.", [this, Dir]() { BlockStructure.Add(12, 18, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks)); })
778 Вызывает It("should combine blocks when left of second block up to right of second last block.", [this, Dir]() { BlockStructure.Add(16, 23, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 23) + ArrayTail(SetupBlocks)); })
784 Вызывает It("should combine blocks when start of second block up to end of second last block.", [this, Dir]() { BlockStructure.Add(20, 13, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); })
790 Вызывает It("should combine blocks when inside of second block up to inside of second last block.", [this, Dir]() { BlockStructure.Add(22, 10, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); })
796 Вызывает It("should combine blocks when end of second block up to start of second last block.", [this, Dir]() { BlockStructure.Add(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks)); })
802 Вызывает It("should combine blocks when overlapping whole structure.", [this, Dir]() { BlockStructure.Add(5, 45, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 45)); })
808 Вызывает Describe("when adding another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); })
825 Вызывает Describe("when adding a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 3, 10, 5, 16, 3, 20, 7, 28, 1, 30, 3, 35, 4, 40, 5, 50, 6)); }); })
843 Вызывает Describe("when adding a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 5, Dir); OtherStructure.Add(19, 9, Dir); OtherStructure.Add(33, 7, Dir); }); It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 10, 19, 9, 30, 15)); }); })
```

<a id="sym-1501051"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 483 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004702()
```

Лямбда AST · строки 483–488

```
482 Захват лямбды — [this, Dir]
484 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
486   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir)
```

<a id="sym-1501052"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 491 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004802()
```

Лямбда AST · строки 491–494

```
490 Захват лямбды — [this, Dir]
492 Вызывает BlockStructure.Add(0, 0, Dir)
493 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501053"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 497 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004902()
```

Лямбда AST · строки 497–500

```
496 Захват лямбды — [this, Dir]
498 Вызывает BlockStructure.Add(100, 0, Dir)
499 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501054"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 503 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004a02()
```

Лямбда AST · строки 503–506

```
502 Захват лямбды — [this, Dir]
504 Вызывает BlockStructure.Add(28, 0, Dir)
505 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501055"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 509 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004b02()
```

Лямбда AST · строки 509–512

```
508 Захват лямбды — [this, Dir]
510 Вызывает BlockStructure.Add(0, 6, Dir)
511 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(0, 6) + SetupBlocks)
```

<a id="sym-1501056"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 515 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004c02()
```

Лямбда AST · строки 515–518

```
514 Захват лямбды — [this, Dir]
516 Вызывает BlockStructure.Add(8, 2, Dir)
517 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7)))
```

<a id="sym-1501057"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 521 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004d02()
```

Лямбда AST · строки 521–524

```
520 Захват лямбды — [this, Dir]
522 Вызывает BlockStructure.Add(8, 4, Dir)
523 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7)))
```

<a id="sym-1501058"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 527 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004e02()
```

Лямбда AST · строки 527–530

```
526 Захват лямбды — [this, Dir]
528 Вызывает BlockStructure.Add(8, 7, Dir)
529 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 7)))
```

<a id="sym-1501059"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 533 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065004f02()
```

Лямбда AST · строки 533–536

```
532 Захват лямбды — [this, Dir]
534 Вызывает BlockStructure.Add(15, 4, Dir)
535 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9)))
```

<a id="sym-1501060"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 539 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005002()
```

Лямбда AST · строки 539–542

```
538 Захват лямбды — [this, Dir]
540 Вызывает BlockStructure.Add(12, 7, Dir)
541 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9)))
```

<a id="sym-1501061"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 545 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005102()
```

Лямбда AST · строки 545–548

```
544 Захват лямбды — [this, Dir]
546 Вызывает BlockStructure.Add(10, 9, Dir)
547 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 9)))
```

<a id="sym-1501062"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 551 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005202()
```

Лямбда AST · строки 551–554

```
550 Захват лямбды — [this, Dir]
552 Вызывает BlockStructure.Add(8, 9, Dir)
553 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(8, 9)))
```

<a id="sym-1501063"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 557 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005302()
```

Лямбда AST · строки 557–560

```
556 Захват лямбды — [this, Dir]
558 Вызывает BlockStructure.Add(15, 5, Dir)
559 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4))
```

<a id="sym-1501064"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 563 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005402()
```

Лямбда AST · строки 563–566

```
562 Захват лямбды — [this, Dir]
564 Вызывает BlockStructure.Add(13, 9, Dir)
565 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 17) + ArrayChopLeft(SetupBlocks, 4))
```

<a id="sym-1501065"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 569 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005502()
```

Лямбда AST · строки 569–572

```
568 Захват лямбды — [this, Dir]
570 Вызывает BlockStructure.Add(10, 2, Dir)
571 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501066"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 575 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005602()
```

Лямбда AST · строки 575–578

```
574 Захват лямбды — [this, Dir]
576 Вызывает BlockStructure.Add(12, 3, Dir)
577 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501067"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 581 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005702()
```

Лямбда AST · строки 581–584

```
580 Захват лямбды — [this, Dir]
582 Вызывает BlockStructure.Add(11, 3, Dir)
583 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501068"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 587 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005802()
```

Лямбда AST · строки 587–590

```
586 Захват лямбды — [this, Dir]
588 Вызывает BlockStructure.Add(10, 5, Dir)
589 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501069"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 593 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005902()
```

Лямбда AST · строки 593–596

```
592 Захват лямбды — [this, Dir]
594 Вызывает BlockStructure.Add(50, 6, Dir)
595 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks + ARRAYU64(50, 6))
```

<a id="sym-1501070"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 599 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005a02()
```

Лямбда AST · строки 599–602

```
598 Захват лямбды — [this, Dir]
600 Вызывает BlockStructure.Add(38, 2, Dir)
601 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7)))
```

<a id="sym-1501071"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 605 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005b02()
```

Лямбда AST · строки 605–608

```
604 Захват лямбды — [this, Dir]
606 Вызывает BlockStructure.Add(38, 4, Dir)
607 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7)))
```

<a id="sym-1501072"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 611 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005c02()
```

Лямбда AST · строки 611–614

```
610 Захват лямбды — [this, Dir]
612 Вызывает BlockStructure.Add(38, 7, Dir)
613 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 7)))
```

<a id="sym-1501073"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 617 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005d02()
```

Лямбда AST · строки 617–620

```
616 Захват лямбды — [this, Dir]
618 Вызывает BlockStructure.Add(45, 4, Dir)
619 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9)))
```

<a id="sym-1501074"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 623 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005e02()
```

Лямбда AST · строки 623–626

```
622 Захват лямбды — [this, Dir]
624 Вызывает BlockStructure.Add(42, 7, Dir)
625 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9)))
```

<a id="sym-1501075"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 629 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065005f02()
```

Лямбда AST · строки 629–632

```
628 Захват лямбды — [this, Dir]
630 Вызывает BlockStructure.Add(40, 9, Dir)
631 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 9)))
```

<a id="sym-1501076"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 635 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006002()
```

Лямбда AST · строки 635–638

```
634 Захват лямбды — [this, Dir]
636 Вызывает BlockStructure.Add(38, 9, Dir)
637 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(38, 9)))
```

<a id="sym-1501077"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 641 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006102()
```

Лямбда AST · строки 641–644

```
640 Захват лямбды — [this, Dir]
642 Вызывает BlockStructure.Add(33, 7, Dir)
643 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15))
```

<a id="sym-1501078"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 647 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006202()
```

Лямбда AST · строки 647–650

```
646 Захват лямбды — [this, Dir]
648 Вызывает BlockStructure.Add(31, 11, Dir)
649 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 4) + ARRAYU64(30, 15))
```

<a id="sym-1501079"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 653 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006302()
```

Лямбда AST · строки 653–656

```
652 Захват лямбды — [this, Dir]
654 Вызывает BlockStructure.Add(40, 2, Dir)
655 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501080"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 659 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006402()
```

Лямбда AST · строки 659–662

```
658 Захват лямбды — [this, Dir]
660 Вызывает BlockStructure.Add(42, 3, Dir)
661 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501081"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 665 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006502()
```

Лямбда AST · строки 665–668

```
664 Захват лямбды — [this, Dir]
666 Вызывает BlockStructure.Add(41, 3, Dir)
667 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501082"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 671 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006602()
```

Лямбда AST · строки 671–674

```
670 Захват лямбды — [this, Dir]
672 Вызывает BlockStructure.Add(40, 5, Dir)
673 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501083"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 677 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006702()
```

Лямбда AST · строки 677–680

```
676 Захват лямбды — [this, Dir]
678 Вызывает BlockStructure.Add(16, 2, Dir)
679 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 2) + ArrayChopLeft(SetupBlocks, 2))
```

<a id="sym-1501084"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 683 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006802()
```

Лямбда AST · строки 683–686

```
682 Захват лямбды — [this, Dir]
684 Вызывает BlockStructure.Add(18, 2, Dir)
685 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9)))
```

<a id="sym-1501085"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 689 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006902()
```

Лямбда AST · строки 689–692

```
688 Захват лямбды — [this, Dir]
690 Вызывает BlockStructure.Add(18, 3, Dir)
691 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9)))
```

<a id="sym-1501086"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 695 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006a02()
```

Лямбда AST · строки 695–698

```
694 Захват лямбды — [this, Dir]
696 Вызывает BlockStructure.Add(18, 9, Dir)
697 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 9)))
```

<a id="sym-1501087"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 701 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006b02()
```

Лямбда AST · строки 701–704

```
700 Захват лямбды — [this, Dir]
702 Вызывает BlockStructure.Add(27, 2, Dir)
703 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9)))
```

<a id="sym-1501088"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 707 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006c02()
```

Лямбда AST · строки 707–710

```
706 Захват лямбды — [this, Dir]
708 Вызывает BlockStructure.Add(26, 3, Dir)
709 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9)))
```

<a id="sym-1501089"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 713 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006d02()
```

Лямбда AST · строки 713–716

```
712 Захват лямбды — [this, Dir]
714 Вызывает BlockStructure.Add(20, 9, Dir)
715 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 9)))
```

<a id="sym-1501090"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 719 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006e02()
```

Лямбда AST · строки 719–722

```
718 Захват лямбды — [this, Dir]
720 Вызывает BlockStructure.Add(18, 11, Dir)
721 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(18, 11)))
```

<a id="sym-1501091"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 725 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065006f02()
```

Лямбда AST · строки 725–728

```
724 Захват лямбды — [this, Dir]
726 Вызывает BlockStructure.Add(27, 3, Dir)
727 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks))
```

<a id="sym-1501092"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 731 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007002()
```

Лямбда AST · строки 731–734

```
730 Захват лямбды — [this, Dir]
732 Вызывает BlockStructure.Add(26, 5, Dir)
733 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks))
```

<a id="sym-1501093"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 737 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007102()
```

Лямбда AST · строки 737–740

```
736 Захват лямбды — [this, Dir]
738 Вызывает BlockStructure.Add(20, 2, Dir)
739 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501094"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 743 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007202()
```

Лямбда AST · строки 743–746

```
742 Захват лямбды — [this, Dir]
744 Вызывает BlockStructure.Add(24, 3, Dir)
745 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501095"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 749 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007302()
```

Лямбда AST · строки 749–752

```
748 Захват лямбды — [this, Dir]
750 Вызывает BlockStructure.Add(21, 5, Dir)
751 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501096"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 755 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007402()
```

Лямбда AST · строки 755–758

```
754 Захват лямбды — [this, Dir]
756 Вызывает BlockStructure.Add(20, 7, Dir)
757 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501097"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 761 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007502()
```

Лямбда AST · строки 761–764

```
760 Захват лямбды — [this, Dir]
762 Вызывает BlockStructure.Add(5, 25, Dir)
763 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 28) + ArrayTail(SetupBlocks))
```

<a id="sym-1501098"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 767 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007602()
```

Лямбда AST · строки 767–770

```
766 Захват лямбды — [this, Dir]
768 Вызывает BlockStructure.Add(10, 20, Dir)
769 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks))
```

<a id="sym-1501099"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 773 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007702()
```

Лямбда AST · строки 773–776

```
772 Захват лямбды — [this, Dir]
774 Вызывает BlockStructure.Add(12, 18, Dir)
775 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 23) + ArrayTail(SetupBlocks))
```

<a id="sym-1501100"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 779 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007802()
```

Лямбда AST · строки 779–782

```
778 Захват лямбды — [this, Dir]
780 Вызывает BlockStructure.Add(16, 23, Dir)
781 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(16, 23) + ArrayTail(SetupBlocks))
```

<a id="sym-1501101"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 785 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007902()
```

Лямбда AST · строки 785–788

```
784 Захват лямбды — [this, Dir]
786 Вызывает BlockStructure.Add(20, 13, Dir)
787 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks))
```

<a id="sym-1501102"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 791 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007a02()
```

Лямбда AST · строки 791–794

```
790 Захват лямбды — [this, Dir]
792 Вызывает BlockStructure.Add(22, 10, Dir)
793 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks))
```

<a id="sym-1501103"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 797 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007b02()
```

Лямбда AST · строки 797–800

```
796 Захват лямбды — [this, Dir]
798 Вызывает BlockStructure.Add(27, 3, Dir)
799 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 13) + ArrayTail(SetupBlocks))
```

<a id="sym-1501104"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 803 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007c02()
```

Лямбда AST · строки 803–806

```
802 Захват лямбды — [this, Dir]
804 Вызывает BlockStructure.Add(5, 45, Dir)
805 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 45))
```

<a id="sym-1501105"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 809 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007d02()
```

Лямбда AST · строки 809–823

```
808 Захват лямбды — [this, Dir]
810 Вызывает BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } })
818 Вызывает It("should result in the same structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
```

<a id="sym-1501106"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007d02::__anonc8e065007e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 811 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007d02::__anonc8e065007e02()
```

Лямбда AST · строки 811–816

```
810 Захват лямбды — [this, Dir]
812 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
814   Вызывает OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir)
```

<a id="sym-1501107"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007d02::__anonc8e065007f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 819 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065007d02::__anonc8e065007f02()
```

Лямбда AST · строки 819–822

```
818 Захват лямбды — [this, Dir]
820 Вызывает BlockStructure.Add(OtherStructure, Dir)
821 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501108"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 826 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008002()
```

Лямбда AST · строки 826–841

```
825 Захват лямбды — [this, Dir]
827 Вызывает BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); })
836 Вызывает It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 3, 10, 5, 16, 3, 20, 7, 28, 1, 30, 3, 35, 4, 40, 5, 50, 6)); })
```

<a id="sym-1501109"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008002::__anonc8e065008102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 828 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008002::__anonc8e065008102()
```

Лямбда AST · строки 828–834

```
827 Захват лямбды — [this, Dir]
829 Вызывает OtherStructure.Add(5, 3, Dir)
830 Вызывает OtherStructure.Add(16, 3, Dir)
831 Вызывает OtherStructure.Add(28, 1, Dir)
832 Вызывает OtherStructure.Add(35, 4, Dir)
833 Вызывает OtherStructure.Add(50, 6, Dir)
```

<a id="sym-1501110"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008002::__anonc8e065008202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 837 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008002::__anonc8e065008202()
```

Лямбда AST · строки 837–840

```
836 Захват лямбды — [this, Dir]
838 Вызывает BlockStructure.Add(OtherStructure, Dir)
839 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 3, 10, 5, 16, 3, 20, 7, 28, 1, 30, 3, 35, 4, 40, 5, 50, 6))
```

<a id="sym-1501111"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 844 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008302()
```

Лямбда AST · строки 844–857

```
843 Захват лямбды — [this, Dir]
845 Вызывает BeforeEach([this, Dir]() { OtherStructure.Add(5, 5, Dir); OtherStructure.Add(19, 9, Dir); OtherStructure.Add(33, 7, Dir); })
852 Вызывает It("should result in the combined structure.", [this, Dir]() { BlockStructure.Add(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 10, 19, 9, 30, 15)); })
```

<a id="sym-1501112"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008302::__anonc8e065008402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 846 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008302::__anonc8e065008402()
```

Лямбда AST · строки 846–850

```
845 Захват лямбды — [this, Dir]
847 Вызывает OtherStructure.Add(5, 5, Dir)
848 Вызывает OtherStructure.Add(19, 9, Dir)
849 Вызывает OtherStructure.Add(33, 7, Dir)
```

<a id="sym-1501113"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008302::__anonc8e065008502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 853 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065003902::__anonc8e065003a02::__anonc8e065004602::__anonc8e065008302::__anonc8e065008502()
```

Лямбда AST · строки 853–856

```
852 Захват лямбды — [this, Dir]
854 Вызывает BlockStructure.Add(OtherStructure, Dir)
855 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(5, 10, 19, 9, 30, 15))
```

<a id="sym-1501114"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 864 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602()
```

Лямбда AST · строки 864–1117

```
863 Захват лямбды — [this]
865 Цикл — for (int32 DirIdx = 0; DirIdx < DirTypes.Num(); ++DirIdx)
867   Объявляет — ESearchDir::Type Dir = DirTypes[DirIdx];
868   Вызывает Describe(FString::Printf(TEXT("when called with %s"), *DirNames[DirIdx]), [this, Dir]() { Describe("when currently an empty structure", [this, Dir]() { Describe("when removing a block", [this, Dir]() { It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when removing another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); }); Describe("when some blocks already exist", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should ignore zero size block on head.", [this, Dir]() { BlockStructure.Remove(11, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block on tail.", [this, Dir]() { BlockStructure.Remove(41, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block on middle block.", [this, Dir]() { BlockStructure.Remove(21, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block before head.", [this, Dir]() { BlockStructure.Remove(5, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block after tail.", [this, Dir]() { BlockStructure.Remove(45, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block inside gap.", [this, Dir]() { BlockStructure.Remove(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should remove head when exact match.", [this, Dir]() { BlockStructure.Remove(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); }); It("should remove head when overlapping.", [this, Dir]() { BlockStructure.Remove(9, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); }); It("should shrink start of head.", [this, Dir]() { BlockStructure.Remove(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(12, 3))); }); It("should shrink end of head.", [this, Dir]() { BlockStructure.Remove(13, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 3))); }); It("should split head.", [this, Dir]() { BlockStructure.Remove(12, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2) + ArrayClobber(SetupBlocks, 0, ARRAYU64(13, 2))); }); It("should remove tail when exact match.", [this, Dir]() { BlockStructure.Remove(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); }); It("should remove tail when overlapping.", [this, Dir]() { BlockStructure.Remove(39, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); }); It("should shrink start of tail.", [this, Dir]() { BlockStructure.Remove(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(42, 3))); }); It("should shrink end of tail.", [this, Dir]() { BlockStructure.Remove(43, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 3))); }); It("should split tail.", [this, Dir]() { BlockStructure.Remove(42, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 2)) + ARRAYU64(43, 2)); }); It("should remove block when exact match.", [this, Dir]() { BlockStructure.Remove(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); }); It("should remove block when overlapping.", [this, Dir]() { BlockStructure.Remove(19, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); }); It("should shrink start of block.", [this, Dir]() { BlockStructure.Remove(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(22, 5))); }); It("should shrink end of block.", [this, Dir]() { BlockStructure.Remove(25, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 5))); }); It("should split block.", [this, Dir]() { BlockStructure.Remove(22, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ARRAYU64(20, 2, 25, 2) + ArrayRight(SetupBlocks, 4)); }); It("should remove all blocks with exact overlap.", [this, Dir]() { BlockStructure.Remove(10, 35, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); It("should remove all blocks with extra overlap.", [this, Dir]() { BlockStructure.Remove(0, 100, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); It("should shrink semi overlapped head and tail, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(12, 31, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2, 43, 2)); }); It("should shrink semi overlapped blocks, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(21, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 1, 32, 1) + ArrayTail(SetupBlocks)); }); Describe("when removing another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in an empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when removing a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the original structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); }); Describe("when removing a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 7, Dir); OtherStructure.Add(19, 12, Dir); OtherStructure.Add(42, 2, Dir); }); It("should result in the chopped structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(12, 3, 31, 2, 40, 2, 44, 1)); }); }); }); })
```

<a id="sym-1501115"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 869 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702()
```

Лямбда AST · строки 869–1115

```
868 Захват лямбды — [this, Dir]
870 Вызывает Describe("when currently an empty structure", [this, Dir]() { Describe("when removing a block", [this, Dir]() { It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when removing another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); })
901 Вызывает Describe("when some blocks already exist", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should ignore zero size block on head.", [this, Dir]() { BlockStructure.Remove(11, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block on tail.", [this, Dir]() { BlockStructure.Remove(41, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore zero size block on middle block.", [this, Dir]() { BlockStructure.Remove(21, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block before head.", [this, Dir]() { BlockStructure.Remove(5, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block after tail.", [this, Dir]() { BlockStructure.Remove(45, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should ignore block inside gap.", [this, Dir]() { BlockStructure.Remove(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); It("should remove head when exact match.", [this, Dir]() { BlockStructure.Remove(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); }); It("should remove head when overlapping.", [this, Dir]() { BlockStructure.Remove(9, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); }); It("should shrink start of head.", [this, Dir]() { BlockStructure.Remove(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(12, 3))); }); It("should shrink end of head.", [this, Dir]() { BlockStructure.Remove(13, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 3))); }); It("should split head.", [this, Dir]() { BlockStructure.Remove(12, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2) + ArrayClobber(SetupBlocks, 0, ARRAYU64(13, 2))); }); It("should remove tail when exact match.", [this, Dir]() { BlockStructure.Remove(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); }); It("should remove tail when overlapping.", [this, Dir]() { BlockStructure.Remove(39, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); }); It("should shrink start of tail.", [this, Dir]() { BlockStructure.Remove(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(42, 3))); }); It("should shrink end of tail.", [this, Dir]() { BlockStructure.Remove(43, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 3))); }); It("should split tail.", [this, Dir]() { BlockStructure.Remove(42, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 2)) + ARRAYU64(43, 2)); }); It("should remove block when exact match.", [this, Dir]() { BlockStructure.Remove(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); }); It("should remove block when overlapping.", [this, Dir]() { BlockStructure.Remove(19, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); }); It("should shrink start of block.", [this, Dir]() { BlockStructure.Remove(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(22, 5))); }); It("should shrink end of block.", [this, Dir]() { BlockStructure.Remove(25, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 5))); }); It("should split block.", [this, Dir]() { BlockStructure.Remove(22, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ARRAYU64(20, 2, 25, 2) + ArrayRight(SetupBlocks, 4)); }); It("should remove all blocks with exact overlap.", [this, Dir]() { BlockStructure.Remove(10, 35, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); It("should remove all blocks with extra overlap.", [this, Dir]() { BlockStructure.Remove(0, 100, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); It("should shrink semi overlapped head and tail, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(12, 31, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2, 43, 2)); }); It("should shrink semi overlapped blocks, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(21, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 1, 32, 1) + ArrayTail(SetupBlocks)); }); Describe("when removing another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in an empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); }); Describe("when removing a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the original structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); }); Describe("when removing a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 7, Dir); OtherStructure.Add(19, 12, Dir); OtherStructure.Add(42, 2, Dir); }); It("should result in the chopped structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(12, 3, 31, 2, 40, 2, 44, 1)); }); }); })
```

<a id="sym-1501116"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 871 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802()
```

Лямбда AST · строки 871–899

```
870 Захват лямбды — [this, Dir]
872 Вызывает Describe("when removing a block", [this, Dir]() { It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
882 Вызывает Describe("when removing another structure", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
```

<a id="sym-1501117"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 873 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008902()
```

Лямбда AST · строки 873–880

```
872 Захват лямбды — [this, Dir]
874 Вызывает It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(70, 0, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1501118"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008902::__anonc8e065008a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 875 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008902::__anonc8e065008a02()
```

Лямбда AST · строки 875–879

```
874 Захват лямбды — [this, Dir]
876 Вызывает BlockStructure.Remove(70, 0, Dir)
877 Вызывает TEST_NULL(BlockStructure.GetHead())
878 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501119"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 883 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008b02()
```

Лямбда AST · строки 883–898

```
882 Захват лямбды — [this, Dir]
884 Вызывает BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } })
892 Вызывает It("should result in empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1501120"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008b02::__anonc8e065008c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 885 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008b02::__anonc8e065008c02()
```

Лямбда AST · строки 885–890

```
884 Захват лямбды — [this, Dir]
886 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
888   Вызывает OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir)
```

<a id="sym-1501121"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008b02::__anonc8e065008d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 893 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008802::__anonc8e065008b02::__anonc8e065008d02()
```

Лямбда AST · строки 893–897

```
892 Захват лямбды — [this, Dir]
894 Вызывает BlockStructure.Remove(OtherStructure, Dir)
895 Вызывает TEST_NULL(BlockStructure.GetHead())
896 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501122"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 902 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02()
```

Лямбда AST · строки 902–1114

```
901 Захват лямбды — [this, Dir]
903 Вызывает BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } })
911 Вызывает It("should ignore zero size block on head.", [this, Dir]() { BlockStructure.Remove(11, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
917 Вызывает It("should ignore zero size block on tail.", [this, Dir]() { BlockStructure.Remove(41, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
923 Вызывает It("should ignore zero size block on middle block.", [this, Dir]() { BlockStructure.Remove(21, 0, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
929 Вызывает It("should ignore block before head.", [this, Dir]() { BlockStructure.Remove(5, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
935 Вызывает It("should ignore block after tail.", [this, Dir]() { BlockStructure.Remove(45, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
941 Вызывает It("should ignore block inside gap.", [this, Dir]() { BlockStructure.Remove(27, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
947 Вызывает It("should remove head when exact match.", [this, Dir]() { BlockStructure.Remove(10, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); })
953 Вызывает It("should remove head when overlapping.", [this, Dir]() { BlockStructure.Remove(9, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2)); })
959 Вызывает It("should shrink start of head.", [this, Dir]() { BlockStructure.Remove(10, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(12, 3))); })
965 Вызывает It("should shrink end of head.", [this, Dir]() { BlockStructure.Remove(13, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 3))); })
971 Вызывает It("should split head.", [this, Dir]() { BlockStructure.Remove(12, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2) + ArrayClobber(SetupBlocks, 0, ARRAYU64(13, 2))); })
977 Вызывает It("should remove tail when exact match.", [this, Dir]() { BlockStructure.Remove(40, 5, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); })
983 Вызывает It("should remove tail when overlapping.", [this, Dir]() { BlockStructure.Remove(39, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2)); })
989 Вызывает It("should shrink start of tail.", [this, Dir]() { BlockStructure.Remove(40, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(42, 3))); })
995 Вызывает It("should shrink end of tail.", [this, Dir]() { BlockStructure.Remove(43, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 3))); })
1001 Вызывает It("should split tail.", [this, Dir]() { BlockStructure.Remove(42, 1, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 2)) + ARRAYU64(43, 2)); })
1007 Вызывает It("should remove block when exact match.", [this, Dir]() { BlockStructure.Remove(20, 7, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); })
1013 Вызывает It("should remove block when overlapping.", [this, Dir]() { BlockStructure.Remove(19, 9, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4)); })
1019 Вызывает It("should shrink start of block.", [this, Dir]() { BlockStructure.Remove(20, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(22, 5))); })
1025 Вызывает It("should shrink end of block.", [this, Dir]() { BlockStructure.Remove(25, 2, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 5))); })
1031 Вызывает It("should split block.", [this, Dir]() { BlockStructure.Remove(22, 3, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ARRAYU64(20, 2, 25, 2) + ArrayRight(SetupBlocks, 4)); })
1037 Вызывает It("should remove all blocks with exact overlap.", [this, Dir]() { BlockStructure.Remove(10, 35, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
1044 Вызывает It("should remove all blocks with extra overlap.", [this, Dir]() { BlockStructure.Remove(0, 100, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
1051 Вызывает It("should shrink semi overlapped head and tail, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(12, 31, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2, 43, 2)); })
1057 Вызывает It("should shrink semi overlapped blocks, removing fully overlapped block.", [this, Dir]() { BlockStructure.Remove(21, 11, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 1, 32, 1) + ArrayTail(SetupBlocks)); })
1063 Вызывает Describe("when removing another structure the same", [this, Dir]() { BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } }); It("should result in an empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); }); })
1081 Вызывает Describe("when removing a different structure with no overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); }); It("should result in the original structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); }); })
1099 Вызывает Describe("when removing a different structure with some overlap", [this, Dir]() { BeforeEach([this, Dir]() { OtherStructure.Add(5, 7, Dir); OtherStructure.Add(19, 12, Dir); OtherStructure.Add(42, 2, Dir); }); It("should result in the chopped structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(12, 3, 31, 2, 40, 2, 44, 1)); }); })
```

<a id="sym-1501123"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065008f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 904 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065008f02()
```

Лямбда AST · строки 904–909

```
903 Захват лямбды — [this, Dir]
905 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
907   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir)
```

<a id="sym-1501124"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 912 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009002()
```

Лямбда AST · строки 912–915

```
911 Захват лямбды — [this, Dir]
913 Вызывает BlockStructure.Remove(11, 0, Dir)
914 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501125"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 918 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009102()
```

Лямбда AST · строки 918–921

```
917 Захват лямбды — [this, Dir]
919 Вызывает BlockStructure.Remove(41, 0, Dir)
920 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501126"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 924 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009202()
```

Лямбда AST · строки 924–927

```
923 Захват лямбды — [this, Dir]
925 Вызывает BlockStructure.Remove(21, 0, Dir)
926 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501127"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 930 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009302()
```

Лямбда AST · строки 930–933

```
929 Захват лямбды — [this, Dir]
931 Вызывает BlockStructure.Remove(5, 5, Dir)
932 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501128"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 936 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009402()
```

Лямбда AST · строки 936–939

```
935 Захват лямбды — [this, Dir]
937 Вызывает BlockStructure.Remove(45, 5, Dir)
938 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501129"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 942 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009502()
```

Лямбда AST · строки 942–945

```
941 Захват лямбды — [this, Dir]
943 Вызывает BlockStructure.Remove(27, 3, Dir)
944 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501130"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 948 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009602()
```

Лямбда AST · строки 948–951

```
947 Захват лямбды — [this, Dir]
949 Вызывает BlockStructure.Remove(10, 5, Dir)
950 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2))
```

<a id="sym-1501131"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 954 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009702()
```

Лямбда AST · строки 954–957

```
953 Захват лямбды — [this, Dir]
955 Вызывает BlockStructure.Remove(9, 7, Dir)
956 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopLeft(SetupBlocks, 2))
```

<a id="sym-1501132"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 960 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009802()
```

Лямбда AST · строки 960–963

```
959 Захват лямбды — [this, Dir]
961 Вызывает BlockStructure.Remove(10, 2, Dir)
962 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(12, 3)))
```

<a id="sym-1501133"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 966 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009902()
```

Лямбда AST · строки 966–969

```
965 Захват лямбды — [this, Dir]
967 Вызывает BlockStructure.Remove(13, 2, Dir)
968 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 0, ARRAYU64(10, 3)))
```

<a id="sym-1501134"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 972 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009a02()
```

Лямбда AST · строки 972–975

```
971 Захват лямбды — [this, Dir]
973 Вызывает BlockStructure.Remove(12, 1, Dir)
974 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2) + ArrayClobber(SetupBlocks, 0, ARRAYU64(13, 2)))
```

<a id="sym-1501135"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 978 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009b02()
```

Лямбда AST · строки 978–981

```
977 Захват лямбды — [this, Dir]
979 Вызывает BlockStructure.Remove(40, 5, Dir)
980 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2))
```

<a id="sym-1501136"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 984 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009c02()
```

Лямбда AST · строки 984–987

```
983 Захват лямбды — [this, Dir]
985 Вызывает BlockStructure.Remove(39, 7, Dir)
986 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayChopRight(SetupBlocks, 2))
```

<a id="sym-1501137"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 990 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009d02()
```

Лямбда AST · строки 990–993

```
989 Захват лямбды — [this, Dir]
991 Вызывает BlockStructure.Remove(40, 2, Dir)
992 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(42, 3)))
```

<a id="sym-1501138"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 996 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009e02()
```

Лямбда AST · строки 996–999

```
995 Захват лямбды — [this, Dir]
997 Вызывает BlockStructure.Remove(43, 2, Dir)
998 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 3)))
```

<a id="sym-1501139"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1002 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e065009f02()
```

Лямбда AST · строки 1002–1005

```
1001 Захват лямбды — [this, Dir]
1003 Вызывает BlockStructure.Remove(42, 1, Dir)
1004 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, SetupBlocks.Num() - 2, ARRAYU64(40, 2)) + ARRAYU64(43, 2))
```

<a id="sym-1501140"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1008 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a002()
```

Лямбда AST · строки 1008–1011

```
1007 Захват лямбды — [this, Dir]
1009 Вызывает BlockStructure.Remove(20, 7, Dir)
1010 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4))
```

<a id="sym-1501141"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1014 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a102()
```

Лямбда AST · строки 1014–1017

```
1013 Захват лямбды — [this, Dir]
1015 Вызывает BlockStructure.Remove(19, 9, Dir)
1016 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ArrayRight(SetupBlocks, 4))
```

<a id="sym-1501142"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1020 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a202()
```

Лямбда AST · строки 1020–1023

```
1019 Захват лямбды — [this, Dir]
1021 Вызывает BlockStructure.Remove(20, 2, Dir)
1022 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(22, 5)))
```

<a id="sym-1501143"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1026 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a302()
```

Лямбда AST · строки 1026–1029

```
1025 Захват лямбды — [this, Dir]
1027 Вызывает BlockStructure.Remove(25, 2, Dir)
1028 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayClobber(SetupBlocks, 2, ARRAYU64(20, 5)))
```

<a id="sym-1501144"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1032 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a402()
```

Лямбда AST · строки 1032–1035

```
1031 Захват лямбды — [this, Dir]
1033 Вызывает BlockStructure.Remove(22, 3, Dir)
1034 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayLeft(SetupBlocks, 2) + ARRAYU64(20, 2, 25, 2) + ArrayRight(SetupBlocks, 4))
```

<a id="sym-1501145"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1038 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a502()
```

Лямбда AST · строки 1038–1042

```
1037 Захват лямбды — [this, Dir]
1039 Вызывает BlockStructure.Remove(10, 35, Dir)
1040 Вызывает TEST_NULL(BlockStructure.GetHead())
1041 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501146"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1045 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a602()
```

Лямбда AST · строки 1045–1049

```
1044 Захват лямбды — [this, Dir]
1046 Вызывает BlockStructure.Remove(0, 100, Dir)
1047 Вызывает TEST_NULL(BlockStructure.GetHead())
1048 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501147"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1052 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a702()
```

Лямбда AST · строки 1052–1055

```
1051 Захват лямбды — [this, Dir]
1053 Вызывает BlockStructure.Remove(12, 31, Dir)
1054 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(10, 2, 43, 2))
```

<a id="sym-1501148"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1058 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a802()
```

Лямбда AST · строки 1058–1061

```
1057 Захват лямбды — [this, Dir]
1059 Вызывает BlockStructure.Remove(21, 11, Dir)
1060 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ArrayHead(SetupBlocks) + ARRAYU64(20, 1, 32, 1) + ArrayTail(SetupBlocks))
```

<a id="sym-1501149"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1064 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a902()
```

Лямбда AST · строки 1064–1079

```
1063 Захват лямбды — [this, Dir]
1065 Вызывает BeforeEach([this, Dir]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir); } })
1073 Вызывает It("should result in an empty structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_NULL(BlockStructure.GetHead()); TEST_NULL(BlockStructure.GetTail()); })
```

<a id="sym-1501150"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a902::__anonc8e06500aa02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1066 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a902::__anonc8e06500aa02()
```

Лямбда AST · строки 1066–1071

```
1065 Захват лямбды — [this, Dir]
1067 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1069   Вызывает OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1], Dir)
```

<a id="sym-1501151"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a902::__anonc8e06500ab02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1074 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500a902::__anonc8e06500ab02()
```

Лямбда AST · строки 1074–1078

```
1073 Захват лямбды — [this, Dir]
1075 Вызывает BlockStructure.Remove(OtherStructure, Dir)
1076 Вызывает TEST_NULL(BlockStructure.GetHead())
1077 Вызывает TEST_NULL(BlockStructure.GetTail())
```

<a id="sym-1501152"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500ac02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1082 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500ac02()
```

Лямбда AST · строки 1082–1097

```
1081 Захват лямбды — [this, Dir]
1083 Вызывает BeforeEach([this, Dir]() { OtherStructure.Add(5, 3, Dir); OtherStructure.Add(16, 3, Dir); OtherStructure.Add(28, 1, Dir); OtherStructure.Add(35, 4, Dir); OtherStructure.Add(50, 6, Dir); })
1092 Вызывает It("should result in the original structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks); })
```

<a id="sym-1501153"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500ac02::__anonc8e06500ad02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1084 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500ac02::__anonc8e06500ad02()
```

Лямбда AST · строки 1084–1090

```
1083 Захват лямбды — [this, Dir]
1085 Вызывает OtherStructure.Add(5, 3, Dir)
1086 Вызывает OtherStructure.Add(16, 3, Dir)
1087 Вызывает OtherStructure.Add(28, 1, Dir)
1088 Вызывает OtherStructure.Add(35, 4, Dir)
1089 Вызывает OtherStructure.Add(50, 6, Dir)
```

<a id="sym-1501154"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500ac02::__anonc8e06500ae02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1093 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500ac02::__anonc8e06500ae02()
```

Лямбда AST · строки 1093–1096

```
1092 Захват лямбды — [this, Dir]
1094 Вызывает BlockStructure.Remove(OtherStructure, Dir)
1095 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), SetupBlocks)
```

<a id="sym-1501155"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500af02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1100 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500af02()
```

Лямбда AST · строки 1100–1113

```
1099 Захват лямбды — [this, Dir]
1101 Вызывает BeforeEach([this, Dir]() { OtherStructure.Add(5, 7, Dir); OtherStructure.Add(19, 12, Dir); OtherStructure.Add(42, 2, Dir); })
1108 Вызывает It("should result in the chopped structure.", [this, Dir]() { BlockStructure.Remove(OtherStructure, Dir); TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(12, 3, 31, 2, 40, 2, 44, 1)); })
```

<a id="sym-1501156"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500af02::__anonc8e06500b002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1102 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500af02::__anonc8e06500b002()
```

Лямбда AST · строки 1102–1106

```
1101 Захват лямбды — [this, Dir]
1103 Вызывает OtherStructure.Add(5, 7, Dir)
1104 Вызывает OtherStructure.Add(19, 12, Dir)
1105 Вызывает OtherStructure.Add(42, 2, Dir)
```

<a id="sym-1501157"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500af02::__anonc8e06500b102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1109 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e065008602::__anonc8e065008702::__anonc8e065008e02::__anonc8e06500af02::__anonc8e06500b102()
```

Лямбда AST · строки 1109–1112

```
1108 Захват лямбды — [this, Dir]
1110 Вызывает BlockStructure.Remove(OtherStructure, Dir)
1111 Вызывает TEST_EQUAL(ToArrayU64(BlockStructure), ARRAYU64(12, 3, 31, 2, 40, 2, 44, 1))
```

<a id="sym-1501158"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1120 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202()
```

Лямбда AST · строки 1120–1219

```
1119 Захват лямбды — [this]
1121 Вызывает Describe("when the structure is empty", [this]() { It("should return 0.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 100, OtherStructure), 0); }); It("should not effect OutputStructure.", [this]() { BlockStructure.SelectSerialBytes(0, 100, OtherStructure); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); })
1136 Вызывает Describe("when the structure has enough bytes", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should supply exactly selected entire structure.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 20, OtherStructure), 20); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should supply exactly selected serial blocks.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 10, OtherStructure), 10); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3)); }); It("should supply partially selected serial blocks, shrinking head and tail.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(2, 15, OtherStructure), 15); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(12, 3, 20, 7, 30, 3, 40, 2)); }); It("should supply partially selected serial blocks, shrinking two blocks.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(7, 6, OtherStructure), 6); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(22, 5, 30, 1)); }); It("should supply single portion of one block.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 5, OtherStructure), 5); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 5)); }); It("should supply partially selected serial blocks, skipping head by adjacent index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 15, OtherStructure), 15); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3, 40, 5)); }); It("should supply empty structure for selecting nothing, with intersecting index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 0, OtherStructure), 0); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); It("should supply empty structure for selecting nothing, with blank index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(100, 0, OtherStructure), 0); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); }); })
1197 Вызывает Describe("when the structure has less bytes than requested", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should supply entire structure.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 1000, OtherStructure), 20); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); }); It("should supply last part of structure, with intersecting index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 1000, OtherStructure), 14); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 6, 30, 3, 40, 5)); }); })
```

<a id="sym-1501159"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1122 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b302()
```

Лямбда AST · строки 1122–1134

```
1121 Захват лямбды — [this]
1123 Вызывает It("should return 0.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 100, OtherStructure), 0); })
1128 Вызывает It("should not effect OutputStructure.", [this]() { BlockStructure.SelectSerialBytes(0, 100, OtherStructure); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); })
```

<a id="sym-1501160"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b302::__anonc8e06500b402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1124 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b302::__anonc8e06500b402()
```

Лямбда AST · строки 1124–1126

```
1123 Захват лямбды — [this]
1125 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 100, OtherStructure), 0)
```

<a id="sym-1501161"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b302::__anonc8e06500b502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1129 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b302::__anonc8e06500b502()
```

Лямбда AST · строки 1129–1133

```
1128 Захват лямбды — [this]
1130 Вызывает BlockStructure.SelectSerialBytes(0, 100, OtherStructure)
1131 Вызывает TEST_NULL(OtherStructure.GetHead())
1132 Вызывает TEST_NULL(OtherStructure.GetTail())
```

<a id="sym-1501162"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1137 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602()
```

Лямбда AST · строки 1137–1195

```
1136 Захват лямбды — [this]
1138 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
1146 Вызывает It("should supply exactly selected entire structure.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 20, OtherStructure), 20); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); })
1152 Вызывает It("should supply exactly selected serial blocks.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 10, OtherStructure), 10); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3)); })
1158 Вызывает It("should supply partially selected serial blocks, shrinking head and tail.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(2, 15, OtherStructure), 15); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(12, 3, 20, 7, 30, 3, 40, 2)); })
1164 Вызывает It("should supply partially selected serial blocks, shrinking two blocks.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(7, 6, OtherStructure), 6); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(22, 5, 30, 1)); })
1170 Вызывает It("should supply single portion of one block.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 5, OtherStructure), 5); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 5)); })
1176 Вызывает It("should supply partially selected serial blocks, skipping head by adjacent index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 15, OtherStructure), 15); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3, 40, 5)); })
1182 Вызывает It("should supply empty structure for selecting nothing, with intersecting index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 0, OtherStructure), 0); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); })
1189 Вызывает It("should supply empty structure for selecting nothing, with blank index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(100, 0, OtherStructure), 0); TEST_NULL(OtherStructure.GetHead()); TEST_NULL(OtherStructure.GetTail()); })
```

<a id="sym-1501163"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500b702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1139 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500b702()
```

Лямбда AST · строки 1139–1144

```
1138 Захват лямбды — [this]
1140 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1142   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501164"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500b802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1147 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500b802()
```

Лямбда AST · строки 1147–1150

```
1146 Захват лямбды — [this]
1148 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 20, OtherStructure), 20)
1149 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks)
```

<a id="sym-1501165"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500b902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1153 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500b902()
```

Лямбда AST · строки 1153–1156

```
1152 Захват лямбды — [this]
1154 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 10, OtherStructure), 10)
1155 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3))
```

<a id="sym-1501166"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500ba02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1159 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500ba02()
```

Лямбда AST · строки 1159–1162

```
1158 Захват лямбды — [this]
1160 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(2, 15, OtherStructure), 15)
1161 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(12, 3, 20, 7, 30, 3, 40, 2))
```

<a id="sym-1501167"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500bb02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1165 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500bb02()
```

Лямбда AST · строки 1165–1168

```
1164 Захват лямбды — [this]
1166 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(7, 6, OtherStructure), 6)
1167 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(22, 5, 30, 1))
```

<a id="sym-1501168"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500bc02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1171 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500bc02()
```

Лямбда AST · строки 1171–1174

```
1170 Захват лямбды — [this]
1172 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 5, OtherStructure), 5)
1173 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 5))
```

<a id="sym-1501169"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500bd02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1177 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500bd02()
```

Лямбда AST · строки 1177–1180

```
1176 Захват лямбды — [this]
1178 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 15, OtherStructure), 15)
1179 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(20, 7, 30, 3, 40, 5))
```

<a id="sym-1501170"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500be02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1183 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500be02()
```

Лямбда AST · строки 1183–1187

```
1182 Захват лямбды — [this]
1184 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(5, 0, OtherStructure), 0)
1185 Вызывает TEST_NULL(OtherStructure.GetHead())
1186 Вызывает TEST_NULL(OtherStructure.GetTail())
```

<a id="sym-1501171"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500bf02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1190 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500b602::__anonc8e06500bf02()
```

Лямбда AST · строки 1190–1194

```
1189 Захват лямбды — [this]
1191 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(100, 0, OtherStructure), 0)
1192 Вызывает TEST_NULL(OtherStructure.GetHead())
1193 Вызывает TEST_NULL(OtherStructure.GetTail())
```

<a id="sym-1501172"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500c002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1198 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500c002()
```

Лямбда AST · строки 1198–1218

```
1197 Захват лямбды — [this]
1199 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
1207 Вызывает It("should supply entire structure.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 1000, OtherStructure), 20); TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks); })
1213 Вызывает It("should supply last part of structure, with intersecting index.", [this]() { TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 1000, OtherStructure), 14); TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 6, 30, 3, 40, 5)); })
```

<a id="sym-1501173"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500c002::__anonc8e06500c102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1200 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500c002::__anonc8e06500c102()
```

Лямбда AST · строки 1200–1205

```
1199 Захват лямбды — [this]
1201 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1203   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501174"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500c002::__anonc8e06500c202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1208 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500c002::__anonc8e06500c202()
```

Лямбда AST · строки 1208–1211

```
1207 Захват лямбды — [this]
1209 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(0, 1000, OtherStructure), 20)
1210 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), SetupBlocks)
```

<a id="sym-1501175"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500c002::__anonc8e06500c302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1214 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500b202::__anonc8e06500c002::__anonc8e06500c302()
```

Лямбда AST · строки 1214–1217

```
1213 Захват лямбды — [this]
1215 Вызывает TEST_EQUAL(BlockStructure.SelectSerialBytes(6, 1000, OtherStructure), 14)
1216 Вызывает TEST_EQUAL(ToArrayU64(OtherStructure), ARRAYU64(21, 6, 30, 3, 40, 5))
```

<a id="sym-1501176"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1222 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402()
```

Лямбда AST · строки 1222–1384

```
1221 Захват лямбды — [this]
1223 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
1231 Вызывает Describe("when the given an empty structure", [this]() { It("should return an empty structure.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); })
1241 Вызывает Describe("when given the same structure", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return a structure of the same blocks.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); })
1258 Вызывает Describe("when given an inverted structure", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Remove(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return an empty structure.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); }); })
1277 Вызывает Describe("when given an fully overlapping structure", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); }); It("should return a structure of the same blocks.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); })
1291 Вызывает Describe("when given a structure with just the same head", [this]() { BeforeEach([this]() { OtherStructure.Add(ArrayHead(SetupBlocks)[0], ArrayHead(SetupBlocks)[1]); }); It("should return a structure with just the same head.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayHead(SetupBlocks)); }); })
1305 Вызывает Describe("when given a structure with just the same tail", [this]() { BeforeEach([this]() { OtherStructure.Add(ArrayTail(SetupBlocks)[0], ArrayTail(SetupBlocks)[1]); }); It("should return a structure with just the same tail.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayTail(SetupBlocks)); }); })
1319 Вызывает Describe("when given a structure with a single matching block", [this]() { BeforeEach([this]() { OtherStructure.Add(30, 3); }); It("should return a structure with the single matching block.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(30, 3)); }); })
1333 Вызывает Describe("when given a structure with every block slightly shrunk", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2); } }); It("should return a structure with every block slightly shrunk.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(11, 3, 21, 5, 31, 1, 41, 3)); }); })
1350 Вызывает Describe("when given a structure with every block slightly grown", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx] - 1, SetupBlocks[Idx + 1] + 2); } }); It("should return a structure with every original block.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); }); })
1367 Вызывает Describe("when given a structure with start and end overlaps for all blocks", [this]() { BeforeEach([this]() { OtherStructure.Add(0, 50); for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Remove(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2); } }); It("should return a structure with just the start and end bytes.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(10, 1, 14, 1, 20, 1, 26, 1, 30, 1, 32, 1, 40, 1, 44, 1)); }); })
```

<a id="sym-1501177"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1224 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c502()
```

Лямбда AST · строки 1224–1229

```
1223 Захват лямбды — [this]
1225 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1227   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501178"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1232 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c602()
```

Лямбда AST · строки 1232–1239

```
1231 Захват лямбды — [this]
1233 Вызывает It("should return an empty structure.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); })
```

<a id="sym-1501179"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c602::__anonc8e06500c702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1234 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c602::__anonc8e06500c702()
```

Лямбда AST · строки 1234–1238

```
1233 Захват лямбды — [this]
1235 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1236 Вызывает TEST_NULL(NewBlockStructure.GetHead())
1237 Вызывает TEST_NULL(NewBlockStructure.GetTail())
```

<a id="sym-1501180"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1242 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c802()
```

Лямбда AST · строки 1242–1256

```
1241 Захват лямбды — [this]
1243 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
1251 Вызывает It("should return a structure of the same blocks.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); })
```

<a id="sym-1501181"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c802::__anonc8e06500c902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1244 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c802::__anonc8e06500c902()
```

Лямбда AST · строки 1244–1249

```
1243 Захват лямбды — [this]
1245 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1247   Вызывает OtherStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501182"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c802::__anonc8e06500ca02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1252 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500c802::__anonc8e06500ca02()
```

Лямбда AST · строки 1252–1255

```
1251 Захват лямбды — [this]
1253 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1254 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks)
```

<a id="sym-1501183"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500cb02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1259 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500cb02()
```

Лямбда AST · строки 1259–1275

```
1258 Захват лямбды — [this]
1260 Вызывает BeforeEach([this]() { OtherStructure.Add(0, 50); for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Remove(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
1269 Вызывает It("should return an empty structure.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_NULL(NewBlockStructure.GetHead()); TEST_NULL(NewBlockStructure.GetTail()); })
```

<a id="sym-1501184"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500cb02::__anonc8e06500cc02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1261 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500cb02::__anonc8e06500cc02()
```

Лямбда AST · строки 1261–1267

```
1260 Захват лямбды — [this]
1262 Вызывает OtherStructure.Add(0, 50)
1263 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1265   Вызывает OtherStructure.Remove(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501185"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500cb02::__anonc8e06500cd02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1270 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500cb02::__anonc8e06500cd02()
```

Лямбда AST · строки 1270–1274

```
1269 Захват лямбды — [this]
1271 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1272 Вызывает TEST_NULL(NewBlockStructure.GetHead())
1273 Вызывает TEST_NULL(NewBlockStructure.GetTail())
```

<a id="sym-1501186"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500ce02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1278 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500ce02()
```

Лямбда AST · строки 1278–1289

```
1277 Захват лямбды — [this]
1279 Вызывает BeforeEach([this]() { OtherStructure.Add(0, 50); })
1284 Вызывает It("should return a structure of the same blocks.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); })
```

<a id="sym-1501187"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500ce02::__anonc8e06500cf02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1280 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500ce02::__anonc8e06500cf02()
```

Лямбда AST · строки 1280–1282

```
1279 Захват лямбды — [this]
1281 Вызывает OtherStructure.Add(0, 50)
```

<a id="sym-1501188"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500ce02::__anonc8e06500d002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1285 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500ce02::__anonc8e06500d002()
```

Лямбда AST · строки 1285–1288

```
1284 Захват лямбды — [this]
1286 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1287 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks)
```

<a id="sym-1501189"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1292 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d102()
```

Лямбда AST · строки 1292–1303

```
1291 Захват лямбды — [this]
1293 Вызывает BeforeEach([this]() { OtherStructure.Add(ArrayHead(SetupBlocks)[0], ArrayHead(SetupBlocks)[1]); })
1298 Вызывает It("should return a structure with just the same head.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayHead(SetupBlocks)); })
```

<a id="sym-1501190"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d102::__anonc8e06500d202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1294 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d102::__anonc8e06500d202()
```

Лямбда AST · строки 1294–1296

```
1293 Захват лямбды — [this]
1295 Вызывает OtherStructure.Add(ArrayHead(SetupBlocks)[0], ArrayHead(SetupBlocks)[1])
```

<a id="sym-1501191"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d102::__anonc8e06500d302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1299 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d102::__anonc8e06500d302()
```

Лямбда AST · строки 1299–1302

```
1298 Захват лямбды — [this]
1300 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1301 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayHead(SetupBlocks))
```

<a id="sym-1501192"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1306 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d402()
```

Лямбда AST · строки 1306–1317

```
1305 Захват лямбды — [this]
1307 Вызывает BeforeEach([this]() { OtherStructure.Add(ArrayTail(SetupBlocks)[0], ArrayTail(SetupBlocks)[1]); })
1312 Вызывает It("should return a structure with just the same tail.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayTail(SetupBlocks)); })
```

<a id="sym-1501193"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d402::__anonc8e06500d502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1308 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d402::__anonc8e06500d502()
```

Лямбда AST · строки 1308–1310

```
1307 Захват лямбды — [this]
1309 Вызывает OtherStructure.Add(ArrayTail(SetupBlocks)[0], ArrayTail(SetupBlocks)[1])
```

<a id="sym-1501194"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d402::__anonc8e06500d602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1313 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d402::__anonc8e06500d602()
```

Лямбда AST · строки 1313–1316

```
1312 Захват лямбды — [this]
1314 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1315 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), ArrayTail(SetupBlocks))
```

<a id="sym-1501195"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1320 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d702()
```

Лямбда AST · строки 1320–1331

```
1319 Захват лямбды — [this]
1321 Вызывает BeforeEach([this]() { OtherStructure.Add(30, 3); })
1326 Вызывает It("should return a structure with the single matching block.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(30, 3)); })
```

<a id="sym-1501196"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d702::__anonc8e06500d802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1322 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d702::__anonc8e06500d802()
```

Лямбда AST · строки 1322–1324

```
1321 Захват лямбды — [this]
1323 Вызывает OtherStructure.Add(30, 3)
```

<a id="sym-1501197"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d702::__anonc8e06500d902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1327 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500d702::__anonc8e06500d902()
```

Лямбда AST · строки 1327–1330

```
1326 Захват лямбды — [this]
1328 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1329 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(30, 3))
```

<a id="sym-1501198"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500da02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1334 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500da02()
```

Лямбда AST · строки 1334–1348

```
1333 Захват лямбды — [this]
1335 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2); } })
1343 Вызывает It("should return a structure with every block slightly shrunk.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(11, 3, 21, 5, 31, 1, 41, 3)); })
```

<a id="sym-1501199"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500da02::__anonc8e06500db02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1336 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500da02::__anonc8e06500db02()
```

Лямбда AST · строки 1336–1341

```
1335 Захват лямбды — [this]
1337 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1339   Вызывает OtherStructure.Add(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2)
```

<a id="sym-1501200"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500da02::__anonc8e06500dc02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1344 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500da02::__anonc8e06500dc02()
```

Лямбда AST · строки 1344–1347

```
1343 Захват лямбды — [this]
1345 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1346 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(11, 3, 21, 5, 31, 1, 41, 3))
```

<a id="sym-1501201"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500dd02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1351 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500dd02()
```

Лямбда AST · строки 1351–1365

```
1350 Захват лямбды — [this]
1352 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Add(SetupBlocks[Idx] - 1, SetupBlocks[Idx + 1] + 2); } })
1360 Вызывает It("should return a structure with every original block.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks); })
```

<a id="sym-1501202"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500dd02::__anonc8e06500de02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1353 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500dd02::__anonc8e06500de02()
```

Лямбда AST · строки 1353–1358

```
1352 Захват лямбды — [this]
1354 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1356   Вызывает OtherStructure.Add(SetupBlocks[Idx] - 1, SetupBlocks[Idx + 1] + 2)
```

<a id="sym-1501203"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500dd02::__anonc8e06500df02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1361 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500dd02::__anonc8e06500df02()
```

Лямбда AST · строки 1361–1364

```
1360 Захват лямбды — [this]
1362 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1363 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), SetupBlocks)
```

<a id="sym-1501204"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500e002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1368 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500e002()
```

Лямбда AST · строки 1368–1383

```
1367 Захват лямбды — [this]
1369 Вызывает BeforeEach([this]() { OtherStructure.Add(0, 50); for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { OtherStructure.Remove(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2); } })
1378 Вызывает It("should return a structure with just the start and end bytes.", [this]() { FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure); TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(10, 1, 14, 1, 20, 1, 26, 1, 30, 1, 32, 1, 40, 1, 44, 1)); })
```

<a id="sym-1501205"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500e002::__anonc8e06500e102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1370 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500e002::__anonc8e06500e102()
```

Лямбда AST · строки 1370–1376

```
1369 Захват лямбды — [this]
1371 Вызывает OtherStructure.Add(0, 50)
1372 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1374   Вызывает OtherStructure.Remove(SetupBlocks[Idx] + 1, SetupBlocks[Idx + 1] - 2)
```

<a id="sym-1501206"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500e002::__anonc8e06500e202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1379 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500c402::__anonc8e06500e002::__anonc8e06500e202()
```

Лямбда AST · строки 1379–1382

```
1378 Захват лямбды — [this]
1380 Объявляет — FBlockStructure NewBlockStructure = BlockStructure.Intersect(OtherStructure);
1381 Вызывает TEST_EQUAL(ToArrayU64(NewBlockStructure), ARRAYU64(10, 1, 14, 1, 20, 1, 26, 1, 30, 1, 32, 1, 40, 1, 44, 1))
```

<a id="sym-1501207"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1387 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302()
```

Лямбда AST · строки 1387–1416

```
1386 Захват лямбды — [this]
1388 Вызывает Describe("when the structure is empty", [this]() { It("should return empty string.", [this]() { TEST_EQUAL(BlockStructure.ToString(), TEXT("")); }); })
1396 Вызывает Describe("when the structure has blocks", [this]() { BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } }); It("should return full string representation.", [this]() { TEST_EQUAL(BlockStructure.ToString(), TEXT("[10,5]-[20,7]-[30,3]-[40,5].")); }); It("should return clamped string representation.", [this]() { TEST_EQUAL(BlockStructure.ToString(2), TEXT("[10,5]-[20,7].. 2 more.")); }); })
```

<a id="sym-1501208"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1389 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e402()
```

Лямбда AST · строки 1389–1394

```
1388 Захват лямбды — [this]
1390 Вызывает It("should return empty string.", [this]() { TEST_EQUAL(BlockStructure.ToString(), TEXT("")); })
```

<a id="sym-1501209"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e402::__anonc8e06500e502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1391 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e402::__anonc8e06500e502()
```

Лямбда AST · строки 1391–1393

```
1390 Захват лямбды — [this]
1392 Вызывает TEST_EQUAL(BlockStructure.ToString(), TEXT(""))
```

<a id="sym-1501210"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1397 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e602()
```

Лямбда AST · строки 1397–1415

```
1396 Захват лямбды — [this]
1398 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2) { BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1]); } })
1406 Вызывает It("should return full string representation.", [this]() { TEST_EQUAL(BlockStructure.ToString(), TEXT("[10,5]-[20,7]-[30,3]-[40,5].")); })
1411 Вызывает It("should return clamped string representation.", [this]() { TEST_EQUAL(BlockStructure.ToString(2), TEXT("[10,5]-[20,7].. 2 more.")); })
```

<a id="sym-1501211"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e602::__anonc8e06500e702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1399 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e602::__anonc8e06500e702()
```

Лямбда AST · строки 1399–1404

```
1398 Захват лямбды — [this]
1400 Цикл — for (int32 Idx = 0; Idx < SetupBlocks.Num(); Idx += 2)
1402   Вызывает BlockStructure.Add(SetupBlocks[Idx], SetupBlocks[Idx + 1])
```

<a id="sym-1501212"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e602::__anonc8e06500e802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1407 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e602::__anonc8e06500e802()
```

Лямбда AST · строки 1407–1409

```
1406 Захват лямбды — [this]
1408 Вызывает TEST_EQUAL(BlockStructure.ToString(), TEXT("[10,5]-[20,7]-[30,3]-[40,5]."))
```

<a id="sym-1501213"></a>

## END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e602::__anonc8e06500e902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1412 · function

```
END_DEFINE_SPEC::__anonc8e065000302::__anonc8e06500e302::__anonc8e06500e602::__anonc8e06500e902()
```

Лямбда AST · строки 1412–1414

```
1411 Захват лямбды — [this]
1413 Вызывает TEST_EQUAL(BlockStructure.ToString(2), TEXT("[10,5]-[20,7].. 2 more."))
```

<a id="sym-1501214"></a>

## FBlockStructureSpec::IsLooping

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1420 · function

```
bool FBlockStructureSpec::IsLooping(const BuildPatchServices::FBlockStructure & Structure)
```

AST · строки 1420–1449

```
1422 Объявляет — const BuildPatchServices::FBlockEntry* Slow = Structure.GetHead();
1423 Объявляет — const BuildPatchServices::FBlockEntry* Fast = Structure.GetHead();
1424 Цикл с условием — while (Slow != nullptr && Fast != nullptr && Fast->GetNext() != nullptr)
1426   Записывает в Slow значение Slow->GetNext()
1427   Записывает в Fast значение Fast->GetNext()->GetNext()
1428   Объявляет — bool bIsLooping = Slow == Fast;
1429   Вызывает TEST_FALSE(bIsLooping)
1430   Если (bIsLooping)
1432     Возвращает true
1435 Записывает в Slow значение Structure.GetTail()
1436 Записывает в Fast значение Structure.GetTail()
1437 Цикл с условием — while (Slow != nullptr && Fast != nullptr && Fast->GetPrevious() != nullptr)
1439   Записывает в Slow значение Slow->GetPrevious()
1440   Записывает в Fast значение Fast->GetPrevious()->GetPrevious()
1441   Объявляет — bool bIsLooping = Slow == Fast;
1442   Вызывает TEST_FALSE(bIsLooping)
1443   Если (bIsLooping)
1445     Возвращает true
1448 Возвращает false
```

<a id="sym-1501215"></a>

## FBlockStructureSpec::IsMirrored

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1451 · function

```
bool FBlockStructureSpec::IsMirrored(const BuildPatchServices::FBlockStructure & Structure)
```

AST · строки 1451–1475

```
1453 Объявляет — bool bMirrored = false;
1454 Если (!IsLooping(Structure))
1456   Объявляет — TArray<const BuildPatchServices::FBlockEntry*> Forward;
1457   Объявляет — const BuildPatchServices::FBlockEntry* Block = Structure.GetHead();
1458   Цикл с условием — while (Block != nullptr)
1460     Вызывает Forward.Add(Block)
1461     Записывает в Block значение Block->GetNext()
1463   Объявляет — TArray<const BuildPatchServices::FBlockEntry*> Backward;
1464   Записывает в Block значение Structure.GetTail()
1465   Цикл с условием — while (Block != nullptr)
1467     Вызывает Backward.Add(Block)
1468     Записывает в Block значение Block->GetPrevious()
1470   Вызывает Algo::Reverse(Backward)
1471   Записывает в bMirrored значение Forward == Backward
1473 Вызывает TEST_TRUE(bMirrored)
1474 Возвращает bMirrored
```

<a id="sym-1501216"></a>

## FBlockStructureSpec::ToArrayU64

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1477 · function

```
TArray<uint64> FBlockStructureSpec::ToArrayU64(const BuildPatchServices::FBlockStructure & Structure)
```

AST · строки 1477–1491

```
1479 Объявляет — TArray<uint64> Result;
1480 Если (!IsLooping(Structure) && IsMirrored(Structure))
1482   Объявляет — const BuildPatchServices::FBlockEntry* Block = Structure.GetHead();
1483   Цикл с условием — while (Block != nullptr)
1485     Вызывает Result.Add(Block->GetOffset())
1486     Вызывает Result.Add(Block->GetSize())
1487     Записывает в Block значение Block->GetNext()
1490 Возвращает Result
```

<a id="sym-1501217"></a>

## FBlockStructureSpec::EnumeratePtrs

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BlockStructure.spec.cpp, строка 1493 · function

```
TSet<const BuildPatchServices::FBlockEntry * > FBlockStructureSpec::EnumeratePtrs(const BuildPatchServices::FBlockStructure & Structure)
```

AST · строки 1493–1506

```
1495 Объявляет — TSet<const BuildPatchServices::FBlockEntry*> Result;
1496 Если (!IsLooping(Structure) && IsMirrored(Structure))
1498   Объявляет — const BuildPatchServices::FBlockEntry* Block = Structure.GetHead();
1499   Цикл с условием — while (Block != nullptr)
1501     Вызывает Result.Add(Block)
1502     Записывает в Block значение Block->GetNext()
1505 Возвращает Result
```

<a id="sym-1501218"></a>

## PatchGenerationHelpers::StripIgnoredFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 17 · prototype

```
void PatchGenerationHelpers::StripIgnoredFiles(const TSet<FString> & IgnoreFiles,const TSet<FString> & IgnorePatterns,TArray<FString> & AllFiles)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497267)

<a id="sym-1501219"></a>

## PatchGenerationHelpers::ReadIgnoreFileList

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 18 · prototype

```
void PatchGenerationHelpers::ReadIgnoreFileList(const FString & IgnoreFile,const FString & BuildRoot,TSet<FString> & IgnoreFiles,TSet<FString> & IgnorePatterns)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497265)

<a id="sym-1501220"></a>

## __anonad9d3e610111::TempFile::TempFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 24 · function

```
__anonad9d3e610111::TempFile::TempFile(const char ** Attributes,int32 Size)
```

AST · строки 24–31

```
26 Объявляет — TUniquePtr<IFileHandle> Handle{ PlatformFile.OpenWrite(*Filename) };
27 Цикл — for (int32 i = 0; i < Size; i++)
29   Вызывает Handle->Write((uint8*)Attributes[i], strlen(Attributes[i]))
```

<a id="sym-1501221"></a>

## __anonad9d3e610111::TempFile::~TempFile

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 32 · function

```
__anonad9d3e610111::TempFile::~TempFile()
```

Передаёт управление PlatformFile.DeleteFile с аргументами *Filename. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает PlatformFile.DeleteFile(*Filename)
```

<a id="sym-1501222"></a>

## FBuildPatchGenerationUtilsSpec::Define

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 41 · function

```
void FBuildPatchGenerationUtilsSpec::Define()
```

AST · строки 41–399

```
43 Объявляет — auto CheckIfDebugging = [](bool bSucceeded) { if (FPlatformMisc::IsDebuggerPresent()) { check(bSucceeded); } };
50 Объявляет — using namespace BuildPatchServices;
52 Вызывает Describe("TMatchingType", [&]() { Describe("when using ExtractPattern", [&]() { It("should extract pattern.", [&]() { CheckIfDebugging(TEST_EQUAL(FRegexPatternType::ExtractPattern(TEXT("R\"mypattern\"")), TEXT("mypattern"))); CheckIfDebugging(TEST_EQUAL(FWildcardPatternType::ExtractPattern(TEXT("W\"mypattern\"")), TEXT("mypattern"))); CheckIfDebugging(TEST_EQUAL(FRegexPatternType::ExtractPattern(TEXT("R\"^[a-z]+\\W+$\"")), TEXT("^[a-z]+\\W+$"))); CheckIfDebugging(TEST_EQUAL(FWildcardPatternType::ExtractPattern(TEXT("W\"\\d+?.*{3,}\"")), TEXT("\\d+?.*{3,}"))); }); }); Describe("when using IsPattern", [&]() { It("should find pattern.", [&]() { CheckIfDebugging(TEST_TRUE(FRegexPatternType::IsPattern(TEXT("R\"mypattern\"")))); CheckIfDebugging(TEST_TRUE(FWildcardPatternType::IsPattern(TEXT("W\"mypattern\"")))); }); It("should not find pattern.", [&]() { CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("Rmypattern\"")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("R\"mypattern")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("Rmypattern\\")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("X\"mypattern\"")))); CheckIfDebugging(TEST_FALSE(FWildcardPatternType::IsPattern(TEXT("Wmypattern\"")))); CheckIfDebugging(TEST_FALSE(FWildcardPatternType::IsPattern(TEXT("W\"mypattern")))); }); }); })
83 Вызывает Describe("FRegexFinder", [&]() { Describe("when using ExactMatch", [&]() { #define REGEX_TEST_TRUE(Pattern, Value) CheckIfDebugging(TEST_TRUE(FRegexFinder::Match(Pattern, Value))) #define REGEX_TEST_FALSE(Pattern, Value) CheckIfDebugging(TEST_FALSE(FRegexFinder::Match(Pattern, Value))) It("should match.", [&]() { // regex REGEX_TEST_TRUE(TEXT("R\"^bus.png$\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\"bus.png\""), TEXT("busApng")); // . - is any symbol REGEX_TEST_TRUE(TEXT("R\".*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\"bus.pn.\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\".*.png\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\".*bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/.*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/.*\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/[0-9].txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/[0-9]+.txt\""), TEXT("/foo/0222.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\d+.txt\""), TEXT("/foo/0222.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\w+.txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\d.txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\w+.txt\""), TEXT("/foo/absc.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/a{3,}.txt\""), TEXT("/foo/aaa.txt")); REGEX_TEST_TRUE(TEXT("R\"bus.*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/bar/my.txt\""), TEXT("/foo/bar/my.txt.o")); REGEX_TEST_TRUE(TEXT("R\"foo/bar/my.txt\""), TEXT("/foo/bar/my.txt")); // wildcard REGEX_TEST_TRUE(TEXT("W\"*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"*.png\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"bus.pn*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"*bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/*/bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/*\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/fa*/*png\""), TEXT("/foo/fake/bus.png")); REGEX_TEST_TRUE(TEXT("W\"$*.png\""), TEXT("$my.png")); REGEX_TEST_TRUE(TEXT("W\"$*.png\""), TEXT("$myasdasdasdasdsa.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/$*\""), TEXT("/foo/$myasdasdasdasdsa.png2")); }); It("should not match.", [&]() { REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("BuS-?*12_?()#@&*$^@#*&^%!).png"), TEXT("bUs-?*12_?()#@&*$^@#*&^%!).png")); REGEX_TEST_FALSE(TEXT("$bus.png"), TEXT("$bus.png")); REGEX_TEST_FALSE(TEXT("R\"^bus.png"), TEXT("bus.png2")); REGEX_TEST_FALSE(TEXT("2bus.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus2.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus.png2"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("mybus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("busmy.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("bus.pngmy")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("busApngz")); REGEX_TEST_FALSE(TEXT("bus.pn1*"), TEXT("mybus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("/foo/bus.png")); REGEX_TEST_FALSE(TEXT("R\"/foo/[0-9].txt\""), TEXT("/foo/01.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/fake/*\""), TEXT("/foo/bus.png")); REGEX_TEST_FALSE(TEXT("R\"/foo/a{3,}.txt\""), TEXT("/foo/aaabsc.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/\\d+.txt\""), TEXT("/foo/a0.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/[0-9a-y].txt\""), TEXT("/foo/zzzz.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("my.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("/bar/my.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("bar/my.txt")); REGEX_TEST_FALSE(TEXT("R\"$.*.png\""), TEXT("$myasdasdasdasdsa.png2")); REGEX_TEST_FALSE(TEXT("R\"/foo/$.*\""), TEXT("/foo/$myasdasdasdasdsa.png2")); }); #undef REGEX_TEST_TRUE #undef REGEX_TEST_FALSE }); })
158 Вызывает Describe("PatchGenerationHelpers", [&]() { Describe("when using ReadIgnoreFileList", [&]() { It("should find patterns and files.", [&]() { static const char* IgnoreList[] = { "mybus.png\n" "R\"foo/\\w+.png\"\n", "W\"*foo/bar*\"\n" }; TSet<FString> IgnoreFiles, IgnorePatterns; int32 Size = sizeof(IgnoreList) / sizeof(IgnoreList[0]); TempFile File(IgnoreList, Size); PatchGenerationHelpers::ReadIgnoreFileList(File.Filename, TEXT("/root"), IgnoreFiles, IgnorePatterns); CheckIfDebugging(TEST_SIZE(IgnoreFiles, 1)); CheckIfDebugging(TEST_SIZE(IgnorePatterns, 2)); }); }); Describe("when using StripIgnoredFiles", [&]() { It("should work ok with empty arrays.", [&]() { TArray<FString> AllFiles; PatchGenerationHelpers::StripIgnoredFiles({}, {}, AllFiles); CheckIfDebugging(TEST_EMPTY(AllFiles)); }); It("should work ok with empty ignore files.", [&]() { TArray<FString> AllFiles{ TEXT("mybus.png"), TEXT("mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles({}, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("mybus.png"))); }); It("should work ok with empty all files.", [&]() { TArray<FString> AllFiles; TSet<FString> IgnoreFiles{ TEXT("mybus.png"), TEXT("mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 0)); }); It("should filter ok without regexes.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus2.png"), TEXT("/root/1mybus.png") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2") }; TSet<FString> IgnoreFiles{ TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar/mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 1)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 4)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo2/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar/mybus.png"))); } }); It("should filter ok with regexes.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2") }; TSet<FString> IgnorePatterns{ TEXT("R\"mybus.png\""), TEXT("R\"mybus.png2\"") }; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 0)); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnorePatterns{TEXT("R\".*mybus.png$\"")}; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 3)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png.0"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnorePatterns{TEXT("R\"foo/\\w+/.*.png\"")}; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 4)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo2/mybus.png"))); } }); It("should filter ok with wildcards.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{TEXT("/root/foo2/mybus.png")}; TSet<FString> IgnorePatterns{TEXT("W\"*foo/*\"")}; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus.png"), TEXT("/root/foo2/mybus.png") }; TSet<FString> IgnorePatterns{ TEXT("W\"*foo/bar*\""), }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); } }); }); })
329 Объявляет — static const char* AttributesList[] = { "\"mybus.png\" tag:foo\n", "R\"foo/\\w+.png\" executable tag:foo2\n", "W\"*foo/bar*\" tag:foo3\n", "W\"*foo/*\" readonly tag:foo5\n", "\"foomybus2.png\" tag:foo6\n", "\"foo/mybus2.png\" tag:foo7\n", "\"foo\\mybus3.png\" tag:foo8\n", };
338 Вызывает Describe("FFileAttributesParser", [&]() { Describe("when using ParseFileAttributes", [&]() { It("should parse file ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); TMap<FString, FFileAttributes> FileAttributes; FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributes); CheckIfDebugging(TEST_TRUE(bSucceeded)); CheckIfDebugging(TEST_SIZE(FileAttributes, Size)); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("mybus.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("R\"foo/\\w+.png\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("W\"*foo/bar*\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("W\"*foo/*\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foomybus2.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foo/mybus2.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foo\\mybus3.png"))); }); }); Describe("when using ParseFileAttributes with FFileAttributesMap", [&]() { It("should sort patterns and filenames ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); TMap<FString, FFileAttributes> FileAttributesMap; bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributesMap); FFileAttributesMap FileAttributes(MoveTemp(FileAttributesMap)); CheckIfDebugging(TEST_SIZE(FileAttributes.Raw(), 4)); CheckIfDebugging(TEST_SIZE(FileAttributes.RawPatterns(), Size - FileAttributes.Raw().Num())); CheckIfDebugging(TEST_CONTAINS(FileAttributes.Raw(), TEXT("foo/mybus3.png"))); }); It("should sort find attributes ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); TMap<FString, FFileAttributes> FileAttributesMap; bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributesMap); FFileAttributesMap FileAttributes(MoveTemp(FileAttributesMap)); { FFileAttributes Attributes = FileAttributes.Find("mybus2.png"); CheckIfDebugging(TEST_FALSE(Attributes.bReadOnly)); CheckIfDebugging(TEST_FALSE(Attributes.bCompressed)); CheckIfDebugging(TEST_FALSE(Attributes.bUnixExecutable)); CheckIfDebugging(TEST_EMPTY(Attributes.InstallTags)); } { FFileAttributes Attributes = FileAttributes.Find("foo/mybus2.png"); CheckIfDebugging(TEST_TRUE(Attributes.bReadOnly)); CheckIfDebugging(TEST_FALSE(Attributes.bCompressed)); CheckIfDebugging(TEST_TRUE(Attributes.bUnixExecutable)); CheckIfDebugging(TEST_SIZE(Attributes.InstallTags, 3)); } }); }); })
```

<a id="sym-1501223"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 43 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610202(bool bSucceeded)
```

Лямбда AST · строки 43–48

```
43 Захват лямбды — []
44 Если (FPlatformMisc::IsDebuggerPresent())
46   Вызывает check(bSucceeded)
```

<a id="sym-1501224"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 53 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302()
```

Лямбда AST · строки 53–81

```
52 Захват лямбды — [&]
54 Вызывает Describe("when using ExtractPattern", [&]() { It("should extract pattern.", [&]() { CheckIfDebugging(TEST_EQUAL(FRegexPatternType::ExtractPattern(TEXT("R\"mypattern\"")), TEXT("mypattern"))); CheckIfDebugging(TEST_EQUAL(FWildcardPatternType::ExtractPattern(TEXT("W\"mypattern\"")), TEXT("mypattern"))); CheckIfDebugging(TEST_EQUAL(FRegexPatternType::ExtractPattern(TEXT("R\"^[a-z]+\\W+$\"")), TEXT("^[a-z]+\\W+$"))); CheckIfDebugging(TEST_EQUAL(FWildcardPatternType::ExtractPattern(TEXT("W\"\\d+?.*{3,}\"")), TEXT("\\d+?.*{3,}"))); }); })
64 Вызывает Describe("when using IsPattern", [&]() { It("should find pattern.", [&]() { CheckIfDebugging(TEST_TRUE(FRegexPatternType::IsPattern(TEXT("R\"mypattern\"")))); CheckIfDebugging(TEST_TRUE(FWildcardPatternType::IsPattern(TEXT("W\"mypattern\"")))); }); It("should not find pattern.", [&]() { CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("Rmypattern\"")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("R\"mypattern")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("Rmypattern\\")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("X\"mypattern\"")))); CheckIfDebugging(TEST_FALSE(FWildcardPatternType::IsPattern(TEXT("Wmypattern\"")))); CheckIfDebugging(TEST_FALSE(FWildcardPatternType::IsPattern(TEXT("W\"mypattern")))); }); })
```

<a id="sym-1501225"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 55 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610402()
```

Лямбда AST · строки 55–63

```
54 Захват лямбды — [&]
56 Вызывает It("should extract pattern.", [&]() { CheckIfDebugging(TEST_EQUAL(FRegexPatternType::ExtractPattern(TEXT("R\"mypattern\"")), TEXT("mypattern"))); CheckIfDebugging(TEST_EQUAL(FWildcardPatternType::ExtractPattern(TEXT("W\"mypattern\"")), TEXT("mypattern"))); CheckIfDebugging(TEST_EQUAL(FRegexPatternType::ExtractPattern(TEXT("R\"^[a-z]+\\W+$\"")), TEXT("^[a-z]+\\W+$"))); CheckIfDebugging(TEST_EQUAL(FWildcardPatternType::ExtractPattern(TEXT("W\"\\d+?.*{3,}\"")), TEXT("\\d+?.*{3,}"))); })
```

<a id="sym-1501226"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610402::__anonad9d3e610502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 57 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610402::__anonad9d3e610502()
```

Лямбда AST · строки 57–62

```
56 Захват лямбды — [&]
58 Вызывает CheckIfDebugging(TEST_EQUAL(FRegexPatternType::ExtractPattern(TEXT("R\"mypattern\"")), TEXT("mypattern")))
59 Вызывает CheckIfDebugging(TEST_EQUAL(FWildcardPatternType::ExtractPattern(TEXT("W\"mypattern\"")), TEXT("mypattern")))
60 Вызывает CheckIfDebugging(TEST_EQUAL(FRegexPatternType::ExtractPattern(TEXT("R\"^[a-z]+\\W+$\"")), TEXT("^[a-z]+\\W+$")))
61 Вызывает CheckIfDebugging(TEST_EQUAL(FWildcardPatternType::ExtractPattern(TEXT("W\"\\d+?.*{3,}\"")), TEXT("\\d+?.*{3,}")))
```

<a id="sym-1501227"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 65 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610602()
```

Лямбда AST · строки 65–80

```
64 Захват лямбды — [&]
66 Вызывает It("should find pattern.", [&]() { CheckIfDebugging(TEST_TRUE(FRegexPatternType::IsPattern(TEXT("R\"mypattern\"")))); CheckIfDebugging(TEST_TRUE(FWildcardPatternType::IsPattern(TEXT("W\"mypattern\"")))); })
71 Вызывает It("should not find pattern.", [&]() { CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("Rmypattern\"")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("R\"mypattern")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("Rmypattern\\")))); CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("X\"mypattern\"")))); CheckIfDebugging(TEST_FALSE(FWildcardPatternType::IsPattern(TEXT("Wmypattern\"")))); CheckIfDebugging(TEST_FALSE(FWildcardPatternType::IsPattern(TEXT("W\"mypattern")))); })
```

<a id="sym-1501228"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610602::__anonad9d3e610702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 67 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610602::__anonad9d3e610702()
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [&]
68 Вызывает CheckIfDebugging(TEST_TRUE(FRegexPatternType::IsPattern(TEXT("R\"mypattern\""))))
69 Вызывает CheckIfDebugging(TEST_TRUE(FWildcardPatternType::IsPattern(TEXT("W\"mypattern\""))))
```

<a id="sym-1501229"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610602::__anonad9d3e610802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 72 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610302::__anonad9d3e610602::__anonad9d3e610802()
```

Лямбда AST · строки 72–79

```
71 Захват лямбды — [&]
73 Вызывает CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("Rmypattern\""))))
74 Вызывает CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("R\"mypattern"))))
75 Вызывает CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("Rmypattern\\"))))
76 Вызывает CheckIfDebugging(TEST_FALSE(FRegexPatternType::IsPattern(TEXT("X\"mypattern\""))))
77 Вызывает CheckIfDebugging(TEST_FALSE(FWildcardPatternType::IsPattern(TEXT("Wmypattern\""))))
78 Вызывает CheckIfDebugging(TEST_FALSE(FWildcardPatternType::IsPattern(TEXT("W\"mypattern"))))
```

<a id="sym-1501230"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 84 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610902()
```

Лямбда AST · строки 84–156

```
83 Захват лямбды — [&]
85 Вызывает Describe("when using ExactMatch", [&]() { #define REGEX_TEST_TRUE(Pattern, Value) CheckIfDebugging(TEST_TRUE(FRegexFinder::Match(Pattern, Value))) #define REGEX_TEST_FALSE(Pattern, Value) CheckIfDebugging(TEST_FALSE(FRegexFinder::Match(Pattern, Value))) It("should match.", [&]() { // regex REGEX_TEST_TRUE(TEXT("R\"^bus.png$\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\"bus.png\""), TEXT("busApng")); // . - is any symbol REGEX_TEST_TRUE(TEXT("R\".*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\"bus.pn.\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\".*.png\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\".*bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/.*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/.*\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/[0-9].txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/[0-9]+.txt\""), TEXT("/foo/0222.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\d+.txt\""), TEXT("/foo/0222.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\w+.txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\d.txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\w+.txt\""), TEXT("/foo/absc.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/a{3,}.txt\""), TEXT("/foo/aaa.txt")); REGEX_TEST_TRUE(TEXT("R\"bus.*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/bar/my.txt\""), TEXT("/foo/bar/my.txt.o")); REGEX_TEST_TRUE(TEXT("R\"foo/bar/my.txt\""), TEXT("/foo/bar/my.txt")); // wildcard REGEX_TEST_TRUE(TEXT("W\"*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"*.png\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"bus.pn*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"*bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/*/bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/*\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/fa*/*png\""), TEXT("/foo/fake/bus.png")); REGEX_TEST_TRUE(TEXT("W\"$*.png\""), TEXT("$my.png")); REGEX_TEST_TRUE(TEXT("W\"$*.png\""), TEXT("$myasdasdasdasdsa.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/$*\""), TEXT("/foo/$myasdasdasdasdsa.png2")); }); It("should not match.", [&]() { REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("BuS-?*12_?()#@&*$^@#*&^%!).png"), TEXT("bUs-?*12_?()#@&*$^@#*&^%!).png")); REGEX_TEST_FALSE(TEXT("$bus.png"), TEXT("$bus.png")); REGEX_TEST_FALSE(TEXT("R\"^bus.png"), TEXT("bus.png2")); REGEX_TEST_FALSE(TEXT("2bus.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus2.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus.png2"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("mybus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("busmy.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("bus.pngmy")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("busApngz")); REGEX_TEST_FALSE(TEXT("bus.pn1*"), TEXT("mybus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("/foo/bus.png")); REGEX_TEST_FALSE(TEXT("R\"/foo/[0-9].txt\""), TEXT("/foo/01.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/fake/*\""), TEXT("/foo/bus.png")); REGEX_TEST_FALSE(TEXT("R\"/foo/a{3,}.txt\""), TEXT("/foo/aaabsc.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/\\d+.txt\""), TEXT("/foo/a0.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/[0-9a-y].txt\""), TEXT("/foo/zzzz.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("my.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("/bar/my.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("bar/my.txt")); REGEX_TEST_FALSE(TEXT("R\"$.*.png\""), TEXT("$myasdasdasdasdsa.png2")); REGEX_TEST_FALSE(TEXT("R\"/foo/$.*\""), TEXT("/foo/$myasdasdasdasdsa.png2")); }); #undef REGEX_TEST_TRUE #undef REGEX_TEST_FALSE })
```

<a id="sym-1501231"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610902::__anonad9d3e610a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 86 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610902::__anonad9d3e610a02()
```

Лямбда AST · строки 86–155

```
85 Захват лямбды — [&]
87 Операция — #define REGEX_TEST_TRUE(Pattern, Value) CheckIfDebugging(TEST_TRUE(FRegexFinder::Match(Pattern, Value)))
88 Операция — #define REGEX_TEST_FALSE(Pattern, Value) CheckIfDebugging(TEST_FALSE(FRegexFinder::Match(Pattern, Value)))
90 Вызывает It("should match.", [&]() { // regex REGEX_TEST_TRUE(TEXT("R\"^bus.png$\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\"bus.png\""), TEXT("busApng")); // . - is any symbol REGEX_TEST_TRUE(TEXT("R\".*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\"bus.pn.\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\".*.png\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("R\".*bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/.*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/.*\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/[0-9].txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/[0-9]+.txt\""), TEXT("/foo/0222.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\d+.txt\""), TEXT("/foo/0222.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\w+.txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\d.txt\""), TEXT("/foo/0.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/\\w+.txt\""), TEXT("/foo/absc.txt")); REGEX_TEST_TRUE(TEXT("R\"/foo/a{3,}.txt\""), TEXT("/foo/aaa.txt")); REGEX_TEST_TRUE(TEXT("R\"bus.*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("R\"/foo/bar/my.txt\""), TEXT("/foo/bar/my.txt.o")); REGEX_TEST_TRUE(TEXT("R\"foo/bar/my.txt\""), TEXT("/foo/bar/my.txt")); // wildcard REGEX_TEST_TRUE(TEXT("W\"*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"*.png\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"bus.pn*\""), TEXT("bus.png")); REGEX_TEST_TRUE(TEXT("W\"*bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/*/bus.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/*.png\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/*\""), TEXT("/foo/bus.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/fa*/*png\""), TEXT("/foo/fake/bus.png")); REGEX_TEST_TRUE(TEXT("W\"$*.png\""), TEXT("$my.png")); REGEX_TEST_TRUE(TEXT("W\"$*.png\""), TEXT("$myasdasdasdasdsa.png")); REGEX_TEST_TRUE(TEXT("W\"/foo/$*\""), TEXT("/foo/$myasdasdasdasdsa.png2")); })
125 Вызывает It("should not match.", [&]() { REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("BuS-?*12_?()#@&*$^@#*&^%!).png"), TEXT("bUs-?*12_?()#@&*$^@#*&^%!).png")); REGEX_TEST_FALSE(TEXT("$bus.png"), TEXT("$bus.png")); REGEX_TEST_FALSE(TEXT("R\"^bus.png"), TEXT("bus.png2")); REGEX_TEST_FALSE(TEXT("2bus.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus2.png"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus.png2"), TEXT("bus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("mybus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("busmy.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("bus.pngmy")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("busApngz")); REGEX_TEST_FALSE(TEXT("bus.pn1*"), TEXT("mybus.png")); REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("/foo/bus.png")); REGEX_TEST_FALSE(TEXT("R\"/foo/[0-9].txt\""), TEXT("/foo/01.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/fake/*\""), TEXT("/foo/bus.png")); REGEX_TEST_FALSE(TEXT("R\"/foo/a{3,}.txt\""), TEXT("/foo/aaabsc.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/\\d+.txt\""), TEXT("/foo/a0.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/[0-9a-y].txt\""), TEXT("/foo/zzzz.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("my.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("/bar/my.txt")); REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("bar/my.txt")); REGEX_TEST_FALSE(TEXT("R\"$.*.png\""), TEXT("$myasdasdasdasdsa.png2")); REGEX_TEST_FALSE(TEXT("R\"/foo/$.*\""), TEXT("/foo/$myasdasdasdasdsa.png2")); })
153 Операция — #undef REGEX_TEST_TRUE
154 Операция — #undef REGEX_TEST_FALSE
```

<a id="sym-1501232"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610902::__anonad9d3e610a02::__anonad9d3e610b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 91 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610902::__anonad9d3e610a02::__anonad9d3e610b02()
```

Лямбда AST · строки 91–123

```
90 Захват лямбды — [&]
93 Вызывает REGEX_TEST_TRUE(TEXT("R\"^bus.png$\""), TEXT("bus.png"))
94 Вызывает REGEX_TEST_TRUE(TEXT("R\"bus.png\""), TEXT("busApng"))
95 Вызывает REGEX_TEST_TRUE(TEXT("R\".*\""), TEXT("bus.png"))
96 Вызывает REGEX_TEST_TRUE(TEXT("R\"bus.pn.\""), TEXT("bus.png"))
97 Вызывает REGEX_TEST_TRUE(TEXT("R\".*.png\""), TEXT("bus.png"))
98 Вызывает REGEX_TEST_TRUE(TEXT("R\".*bus.png\""), TEXT("/foo/bus.png"))
99 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/.*.png\""), TEXT("/foo/bus.png"))
100 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/.*\""), TEXT("/foo/bus.png"))
101 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/[0-9].txt\""), TEXT("/foo/0.txt"))
102 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/[0-9]+.txt\""), TEXT("/foo/0222.txt"))
103 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/\\d+.txt\""), TEXT("/foo/0222.txt"))
104 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/\\w+.txt\""), TEXT("/foo/0.txt"))
105 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/\\d.txt\""), TEXT("/foo/0.txt"))
106 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/\\w+.txt\""), TEXT("/foo/absc.txt"))
107 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/a{3,}.txt\""), TEXT("/foo/aaa.txt"))
108 Вызывает REGEX_TEST_TRUE(TEXT("R\"bus.*.png\""), TEXT("/foo/bus.png"))
109 Вызывает REGEX_TEST_TRUE(TEXT("R\"/foo/bar/my.txt\""), TEXT("/foo/bar/my.txt.o"))
110 Вызывает REGEX_TEST_TRUE(TEXT("R\"foo/bar/my.txt\""), TEXT("/foo/bar/my.txt"))
112 Вызывает REGEX_TEST_TRUE(TEXT("W\"*\""), TEXT("bus.png"))
113 Вызывает REGEX_TEST_TRUE(TEXT("W\"*.png\""), TEXT("bus.png"))
114 Вызывает REGEX_TEST_TRUE(TEXT("W\"bus.pn*\""), TEXT("bus.png"))
115 Вызывает REGEX_TEST_TRUE(TEXT("W\"*bus.png\""), TEXT("/foo/bus.png"))
116 Вызывает REGEX_TEST_TRUE(TEXT("W\"/*/bus.png\""), TEXT("/foo/bus.png"))
117 Вызывает REGEX_TEST_TRUE(TEXT("W\"/foo/*.png\""), TEXT("/foo/bus.png"))
118 Вызывает REGEX_TEST_TRUE(TEXT("W\"/foo/*\""), TEXT("/foo/bus.png"))
119 Вызывает REGEX_TEST_TRUE(TEXT("W\"/foo/fa*/*png\""), TEXT("/foo/fake/bus.png"))
120 Вызывает REGEX_TEST_TRUE(TEXT("W\"$*.png\""), TEXT("$my.png"))
121 Вызывает REGEX_TEST_TRUE(TEXT("W\"$*.png\""), TEXT("$myasdasdasdasdsa.png"))
122 Вызывает REGEX_TEST_TRUE(TEXT("W\"/foo/$*\""), TEXT("/foo/$myasdasdasdasdsa.png2"))
```

<a id="sym-1501233"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610902::__anonad9d3e610a02::__anonad9d3e610c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 126 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610902::__anonad9d3e610a02::__anonad9d3e610c02()
```

Лямбда AST · строки 126–151

```
125 Захват лямбды — [&]
127 Вызывает REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("bus.png"))
128 Вызывает REGEX_TEST_FALSE(TEXT("BuS-?*12_?()#@&*$^@#*&^%!).png"), TEXT("bUs-?*12_?()#@&*$^@#*&^%!).png"))
129 Вызывает REGEX_TEST_FALSE(TEXT("$bus.png"), TEXT("$bus.png"))
131 Вызывает REGEX_TEST_FALSE(TEXT("R\"^bus.png"), TEXT("bus.png2"))
132 Вызывает REGEX_TEST_FALSE(TEXT("2bus.png"), TEXT("bus.png"))
133 Вызывает REGEX_TEST_FALSE(TEXT("bus2.png"), TEXT("bus.png"))
134 Вызывает REGEX_TEST_FALSE(TEXT("bus.png2"), TEXT("bus.png"))
135 Вызывает REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("mybus.png"))
136 Вызывает REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("busmy.png"))
137 Вызывает REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("bus.pngmy"))
138 Вызывает REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("busApngz"))
139 Вызывает REGEX_TEST_FALSE(TEXT("bus.pn1*"), TEXT("mybus.png"))
140 Вызывает REGEX_TEST_FALSE(TEXT("bus.png"), TEXT("/foo/bus.png"))
141 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/[0-9].txt\""), TEXT("/foo/01.txt"))
142 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/fake/*\""), TEXT("/foo/bus.png"))
143 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/a{3,}.txt\""), TEXT("/foo/aaabsc.txt"))
144 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/\\d+.txt\""), TEXT("/foo/a0.txt"))
145 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/[0-9a-y].txt\""), TEXT("/foo/zzzz.txt"))
146 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("my.txt"))
147 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("/bar/my.txt"))
148 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/bar/my.txt\""), TEXT("bar/my.txt"))
149 Вызывает REGEX_TEST_FALSE(TEXT("R\"$.*.png\""), TEXT("$myasdasdasdasdsa.png2"))
150 Вызывает REGEX_TEST_FALSE(TEXT("R\"/foo/$.*\""), TEXT("/foo/$myasdasdasdasdsa.png2"))
```

<a id="sym-1501234"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 159 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02()
```

Лямбда AST · строки 159–327

```
158 Захват лямбды — [&]
160 Вызывает Describe("when using ReadIgnoreFileList", [&]() { It("should find patterns and files.", [&]() { static const char* IgnoreList[] = { "mybus.png\n" "R\"foo/\\w+.png\"\n", "W\"*foo/bar*\"\n" }; TSet<FString> IgnoreFiles, IgnorePatterns; int32 Size = sizeof(IgnoreList) / sizeof(IgnoreList[0]); TempFile File(IgnoreList, Size); PatchGenerationHelpers::ReadIgnoreFileList(File.Filename, TEXT("/root"), IgnoreFiles, IgnorePatterns); CheckIfDebugging(TEST_SIZE(IgnoreFiles, 1)); CheckIfDebugging(TEST_SIZE(IgnorePatterns, 2)); }); })
177 Вызывает Describe("when using StripIgnoredFiles", [&]() { It("should work ok with empty arrays.", [&]() { TArray<FString> AllFiles; PatchGenerationHelpers::StripIgnoredFiles({}, {}, AllFiles); CheckIfDebugging(TEST_EMPTY(AllFiles)); }); It("should work ok with empty ignore files.", [&]() { TArray<FString> AllFiles{ TEXT("mybus.png"), TEXT("mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles({}, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("mybus.png"))); }); It("should work ok with empty all files.", [&]() { TArray<FString> AllFiles; TSet<FString> IgnoreFiles{ TEXT("mybus.png"), TEXT("mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 0)); }); It("should filter ok without regexes.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus2.png"), TEXT("/root/1mybus.png") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2") }; TSet<FString> IgnoreFiles{ TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar/mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 1)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 4)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo2/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar/mybus.png"))); } }); It("should filter ok with regexes.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2") }; TSet<FString> IgnorePatterns{ TEXT("R\"mybus.png\""), TEXT("R\"mybus.png2\"") }; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 0)); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnorePatterns{TEXT("R\".*mybus.png$\"")}; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 3)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png.0"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnorePatterns{TEXT("R\"foo/\\w+/.*.png\"")}; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 4)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo2/mybus.png"))); } }); It("should filter ok with wildcards.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{TEXT("/root/foo2/mybus.png")}; TSet<FString> IgnorePatterns{TEXT("W\"*foo/*\"")}; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus.png"), TEXT("/root/foo2/mybus.png") }; TSet<FString> IgnorePatterns{ TEXT("W\"*foo/bar*\""), }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); } }); })
```

<a id="sym-1501235"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e610e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 161 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e610e02()
```

Лямбда AST · строки 161–176

```
160 Захват лямбды — [&]
162 Вызывает It("should find patterns and files.", [&]() { static const char* IgnoreList[] = { "mybus.png\n" "R\"foo/\\w+.png\"\n", "W\"*foo/bar*\"\n" }; TSet<FString> IgnoreFiles, IgnorePatterns; int32 Size = sizeof(IgnoreList) / sizeof(IgnoreList[0]); TempFile File(IgnoreList, Size); PatchGenerationHelpers::ReadIgnoreFileList(File.Filename, TEXT("/root"), IgnoreFiles, IgnorePatterns); CheckIfDebugging(TEST_SIZE(IgnoreFiles, 1)); CheckIfDebugging(TEST_SIZE(IgnorePatterns, 2)); })
```

<a id="sym-1501236"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e610e02::__anonad9d3e610f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 163 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e610e02::__anonad9d3e610f02()
```

Лямбда AST · строки 163–175

```
162 Захват лямбды — [&]
164 Объявляет — static const char* IgnoreList[] = { "mybus.png\n" "R\"foo/\\w+.png\"\n", "W\"*foo/bar*\"\n" };
169 Объявляет — TSet<FString> IgnoreFiles, IgnorePatterns;
170 Объявляет — int32 Size = sizeof(IgnoreList) / sizeof(IgnoreList[0]);
171 Объявляет — TempFile File(IgnoreList, Size);
172 Вызывает PatchGenerationHelpers::ReadIgnoreFileList(File.Filename, TEXT("/root"), IgnoreFiles, IgnorePatterns)
173 Вызывает CheckIfDebugging(TEST_SIZE(IgnoreFiles, 1))
174 Вызывает CheckIfDebugging(TEST_SIZE(IgnorePatterns, 2))
```

<a id="sym-1501237"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 178 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002()
```

Лямбда AST · строки 178–326

```
177 Захват лямбды — [&]
179 Вызывает It("should work ok with empty arrays.", [&]() { TArray<FString> AllFiles; PatchGenerationHelpers::StripIgnoredFiles({}, {}, AllFiles); CheckIfDebugging(TEST_EMPTY(AllFiles)); })
185 Вызывает It("should work ok with empty ignore files.", [&]() { TArray<FString> AllFiles{ TEXT("mybus.png"), TEXT("mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles({}, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("mybus.png"))); })
193 Вызывает It("should work ok with empty all files.", [&]() { TArray<FString> AllFiles; TSet<FString> IgnoreFiles{ TEXT("mybus.png"), TEXT("mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 0)); })
200 Вызывает It("should filter ok without regexes.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus2.png"), TEXT("/root/1mybus.png") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2") }; TSet<FString> IgnoreFiles{ TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar/mybus.png2") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 1)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 4)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo2/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar/mybus.png"))); } })
240 Вызывает It("should filter ok with regexes.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2") }; TSet<FString> IgnorePatterns{ TEXT("R\"mybus.png\""), TEXT("R\"mybus.png2\"") }; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 0)); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnorePatterns{TEXT("R\".*mybus.png$\"")}; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 3)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png.0"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnorePatterns{TEXT("R\"foo/\\w+/.*.png\"")}; PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 4)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo2/mybus.png"))); } })
284 Вызывает It("should filter ok with wildcards.", [&]() { { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{TEXT("/root/foo2/mybus.png")}; TSet<FString> IgnorePatterns{TEXT("W\"*foo/*\"")}; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); } { TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") }; TSet<FString> IgnoreFiles{ TEXT("/root/mybus.png"), TEXT("/root/foo2/mybus.png") }; TSet<FString> IgnorePatterns{ TEXT("W\"*foo/bar*\""), }; PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, AllFiles); CheckIfDebugging(TEST_SIZE(AllFiles, 2)); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2"))); CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png"))); } })
```

<a id="sym-1501238"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 180 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611102()
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [&]
181 Объявляет — TArray<FString> AllFiles;
182 Вызывает PatchGenerationHelpers::StripIgnoredFiles({}, {}, AllFiles)
183 Вызывает CheckIfDebugging(TEST_EMPTY(AllFiles))
```

<a id="sym-1501239"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 186 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611202()
```

Лямбда AST · строки 186–192

```
185 Захват лямбды — [&]
187 Объявляет — TArray<FString> AllFiles{ TEXT("mybus.png"), TEXT("mybus.png2") };
188 Вызывает PatchGenerationHelpers::StripIgnoredFiles({}, {}, AllFiles)
189 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 2))
190 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("mybus.png2")))
191 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("mybus.png")))
```

<a id="sym-1501240"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 194 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611302()
```

Лямбда AST · строки 194–199

```
193 Захват лямбды — [&]
195 Объявляет — TArray<FString> AllFiles;
196 Объявляет — TSet<FString> IgnoreFiles{ TEXT("mybus.png"), TEXT("mybus.png2") };
197 Вызывает PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles)
198 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 0))
```

<a id="sym-1501241"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 201 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611402()
```

Лямбда AST · строки 201–239

```
200 Захват лямбды — [&]
203 Объявляет — TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2") };
204 Объявляет — TSet<FString> IgnoreFiles{ TEXT("/root/mybus2.png"), TEXT("/root/1mybus.png") };
205 Вызывает PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles)
206 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 2))
207 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png")))
208 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2")))
211 Объявляет — TArray<FString> AllFiles{ TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2") };
212 Объявляет — TSet<FString> IgnoreFiles{ TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar/mybus.png2") };
213 Вызывает PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles)
214 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 1))
215 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png2")))
218 Объявляет — TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") };
227 Объявляет — TSet<FString> IgnoreFiles{ TEXT("/root/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") };
232 Вызывает PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, {}, AllFiles)
233 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 4))
234 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2")))
235 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png")))
236 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo2/mybus.png")))
237 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar/mybus.png")))
```

<a id="sym-1501242"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 241 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611502()
```

Лямбда AST · строки 241–283

```
240 Захват лямбды — [&]
243 Объявляет — TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2") };
244 Объявляет — TSet<FString> IgnorePatterns{ TEXT("R\"mybus.png\""), TEXT("R\"mybus.png2\"") };
245 Вызывает PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles)
246 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 0))
249 Объявляет — TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") };
258 Объявляет — TSet<FString> IgnorePatterns{TEXT("R\".*mybus.png$\"")};
259 Вызывает PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles)
260 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 3))
261 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2")))
262 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png2")))
263 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/bar2/mybus.png.0")))
266 Объявляет — TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") };
275 Объявляет — TSet<FString> IgnorePatterns{TEXT("R\"foo/\\w+/.*.png\"")};
276 Вызывает PatchGenerationHelpers::StripIgnoredFiles({}, IgnorePatterns, AllFiles)
277 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 4))
278 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png")))
279 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2")))
280 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png")))
281 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo2/mybus.png")))
```

<a id="sym-1501243"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 285 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e610d02::__anonad9d3e611002::__anonad9d3e611602()
```

Лямбда AST · строки 285–325

```
284 Захват лямбды — [&]
287 Объявляет — TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") };
296 Объявляет — TSet<FString> IgnoreFiles{TEXT("/root/foo2/mybus.png")};
297 Объявляет — TSet<FString> IgnorePatterns{TEXT("W\"*foo/*\"")};
298 Вызывает PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, AllFiles)
299 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 2))
300 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png")))
301 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2")))
304 Объявляет — TArray<FString> AllFiles{ TEXT("/root/mybus.png"), TEXT("/root/mybus.png2"), TEXT("/root/foo/mybus.png"), TEXT("/root/foo2/mybus.png"), TEXT("/root/foo/bar/mybus.png"), TEXT("/root/foo/bar2/mybus.png2"), TEXT("/root/foo/bar2/mybus.png.0") };
313 Объявляет — TSet<FString> IgnoreFiles{ TEXT("/root/mybus.png"), TEXT("/root/foo2/mybus.png") };
317 Объявляет — TSet<FString> IgnorePatterns{ TEXT("W\"*foo/bar*\""), };
320 Вызывает PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, AllFiles)
321 Вызывает CheckIfDebugging(TEST_SIZE(AllFiles, 2))
322 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/mybus.png2")))
323 Вызывает CheckIfDebugging(TEST_CONTAINS(AllFiles, TEXT("/root/foo/mybus.png")))
```

<a id="sym-1501244"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 339 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702()
```

Лямбда AST · строки 339–398

```
338 Захват лямбды — [&]
340 Вызывает Describe("when using ParseFileAttributes", [&]() { It("should parse file ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); TMap<FString, FFileAttributes> FileAttributes; FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributes); CheckIfDebugging(TEST_TRUE(bSucceeded)); CheckIfDebugging(TEST_SIZE(FileAttributes, Size)); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("mybus.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("R\"foo/\\w+.png\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("W\"*foo/bar*\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("W\"*foo/*\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foomybus2.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foo/mybus2.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foo\\mybus3.png"))); }); })
360 Вызывает Describe("when using ParseFileAttributes with FFileAttributesMap", [&]() { It("should sort patterns and filenames ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); TMap<FString, FFileAttributes> FileAttributesMap; bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributesMap); FFileAttributesMap FileAttributes(MoveTemp(FileAttributesMap)); CheckIfDebugging(TEST_SIZE(FileAttributes.Raw(), 4)); CheckIfDebugging(TEST_SIZE(FileAttributes.RawPatterns(), Size - FileAttributes.Raw().Num())); CheckIfDebugging(TEST_CONTAINS(FileAttributes.Raw(), TEXT("foo/mybus3.png"))); }); It("should sort find attributes ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); TMap<FString, FFileAttributes> FileAttributesMap; bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributesMap); FFileAttributesMap FileAttributes(MoveTemp(FileAttributesMap)); { FFileAttributes Attributes = FileAttributes.Find("mybus2.png"); CheckIfDebugging(TEST_FALSE(Attributes.bReadOnly)); CheckIfDebugging(TEST_FALSE(Attributes.bCompressed)); CheckIfDebugging(TEST_FALSE(Attributes.bUnixExecutable)); CheckIfDebugging(TEST_EMPTY(Attributes.InstallTags)); } { FFileAttributes Attributes = FileAttributes.Find("foo/mybus2.png"); CheckIfDebugging(TEST_TRUE(Attributes.bReadOnly)); CheckIfDebugging(TEST_FALSE(Attributes.bCompressed)); CheckIfDebugging(TEST_TRUE(Attributes.bUnixExecutable)); CheckIfDebugging(TEST_SIZE(Attributes.InstallTags, 3)); } }); })
```

<a id="sym-1501245"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 341 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611802()
```

Лямбда AST · строки 341–359

```
340 Захват лямбды — [&]
342 Вызывает It("should parse file ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); TMap<FString, FFileAttributes> FileAttributes; FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributes); CheckIfDebugging(TEST_TRUE(bSucceeded)); CheckIfDebugging(TEST_SIZE(FileAttributes, Size)); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("mybus.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("R\"foo/\\w+.png\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("W\"*foo/bar*\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("W\"*foo/*\""))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foomybus2.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foo/mybus2.png"))); CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foo\\mybus3.png"))); })
```

<a id="sym-1501246"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611802::__anonad9d3e611902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 343 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611802::__anonad9d3e611902()
```

Лямбда AST · строки 343–358

```
342 Захват лямбды — [&]
344 Объявляет — int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]);
345 Объявляет — TempFile File(AttributesList, Size);
346 Объявляет — TMap<FString, FFileAttributes> FileAttributes;
347 Объявляет — FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create();
348 Объявляет — bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributes);
349 Вызывает CheckIfDebugging(TEST_TRUE(bSucceeded))
350 Вызывает CheckIfDebugging(TEST_SIZE(FileAttributes, Size))
351 Вызывает CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("mybus.png")))
352 Вызывает CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("R\"foo/\\w+.png\"")))
353 Вызывает CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("W\"*foo/bar*\"")))
354 Вызывает CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("W\"*foo/*\"")))
355 Вызывает CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foomybus2.png")))
356 Вызывает CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foo/mybus2.png")))
357 Вызывает CheckIfDebugging(TEST_CONTAINS(FileAttributes, TEXT("foo\\mybus3.png")))
```

<a id="sym-1501247"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 361 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611a02()
```

Лямбда AST · строки 361–397

```
360 Захват лямбды — [&]
362 Вызывает It("should sort patterns and filenames ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); TMap<FString, FFileAttributes> FileAttributesMap; bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributesMap); FFileAttributesMap FileAttributes(MoveTemp(FileAttributesMap)); CheckIfDebugging(TEST_SIZE(FileAttributes.Raw(), 4)); CheckIfDebugging(TEST_SIZE(FileAttributes.RawPatterns(), Size - FileAttributes.Raw().Num())); CheckIfDebugging(TEST_CONTAINS(FileAttributes.Raw(), TEXT("foo/mybus3.png"))); })
374 Вызывает It("should sort find attributes ok.", [&]() { int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]); TempFile File(AttributesList, Size); FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create(); TMap<FString, FFileAttributes> FileAttributesMap; bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributesMap); FFileAttributesMap FileAttributes(MoveTemp(FileAttributesMap)); { FFileAttributes Attributes = FileAttributes.Find("mybus2.png"); CheckIfDebugging(TEST_FALSE(Attributes.bReadOnly)); CheckIfDebugging(TEST_FALSE(Attributes.bCompressed)); CheckIfDebugging(TEST_FALSE(Attributes.bUnixExecutable)); CheckIfDebugging(TEST_EMPTY(Attributes.InstallTags)); } { FFileAttributes Attributes = FileAttributes.Find("foo/mybus2.png"); CheckIfDebugging(TEST_TRUE(Attributes.bReadOnly)); CheckIfDebugging(TEST_FALSE(Attributes.bCompressed)); CheckIfDebugging(TEST_TRUE(Attributes.bUnixExecutable)); CheckIfDebugging(TEST_SIZE(Attributes.InstallTags, 3)); } })
```

<a id="sym-1501248"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611a02::__anonad9d3e611b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 363 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611a02::__anonad9d3e611b02()
```

Лямбда AST · строки 363–373

```
362 Захват лямбды — [&]
364 Объявляет — int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]);
365 Объявляет — TempFile File(AttributesList, Size);
366 Объявляет — FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create();
367 Объявляет — TMap<FString, FFileAttributes> FileAttributesMap;
368 Объявляет — bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributesMap);
369 Объявляет — FFileAttributesMap FileAttributes(MoveTemp(FileAttributesMap));
370 Вызывает CheckIfDebugging(TEST_SIZE(FileAttributes.Raw(), 4))
371 Вызывает CheckIfDebugging(TEST_SIZE(FileAttributes.RawPatterns(), Size - FileAttributes.Raw().Num()))
372 Вызывает CheckIfDebugging(TEST_CONTAINS(FileAttributes.Raw(), TEXT("foo/mybus3.png")))
```

<a id="sym-1501249"></a>

## FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611a02::__anonad9d3e611c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/BuildPatchGenerationUtils.spec.cpp, строка 375 · function

```
FBuildPatchGenerationUtilsSpec::Define::__anonad9d3e611702::__anonad9d3e611a02::__anonad9d3e611c02()
```

Лямбда AST · строки 375–396

```
374 Захват лямбды — [&]
376 Объявляет — int32 Size = sizeof(AttributesList) / sizeof(AttributesList[0]);
377 Объявляет — TempFile File(AttributesList, Size);
378 Объявляет — FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create();
379 Объявляет — TMap<FString, FFileAttributes> FileAttributesMap;
380 Объявляет — bool bSucceeded = FileAttributesParser->ParseFileAttributes(*File.Filename, FileAttributesMap);
381 Объявляет — FFileAttributesMap FileAttributes(MoveTemp(FileAttributesMap));
383 Объявляет — FFileAttributes Attributes = FileAttributes.Find("mybus2.png");
384 Вызывает CheckIfDebugging(TEST_FALSE(Attributes.bReadOnly))
385 Вызывает CheckIfDebugging(TEST_FALSE(Attributes.bCompressed))
386 Вызывает CheckIfDebugging(TEST_FALSE(Attributes.bUnixExecutable))
387 Вызывает CheckIfDebugging(TEST_EMPTY(Attributes.InstallTags))
390 Объявляет — FFileAttributes Attributes = FileAttributes.Find("foo/mybus2.png");
391 Вызывает CheckIfDebugging(TEST_TRUE(Attributes.bReadOnly))
392 Вызывает CheckIfDebugging(TEST_FALSE(Attributes.bCompressed))
393 Вызывает CheckIfDebugging(TEST_TRUE(Attributes.bUnixExecutable))
394 Вызывает CheckIfDebugging(TEST_SIZE(Attributes.InstallTags, 3))
```

<a id="sym-1501250"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 24 · function

```
END_DEFINE_SPEC(FChunkEvictionPolicySpec)
```

Границы Ctags · строки 24–165

```
28 Объявляет — using namespace BuildPatchServices;
31 Цикл — for (int32 Idx = 0; Idx < 50; ++Idx)
33   Вызывает NextReferences.Add(FGuid::NewGuid())
35 Цикл — for (int32 Idx = 0; Idx < 25; ++Idx)
37   Вызывает NextReferences.Add(FGuid(NextReferences[Idx]))
39 Перебор — for (const FGuid& NextReference : NextReferences)
41   Вызывает ReferencedChunks.Add(NextReference)
42   Операция — ++ReferenceCounts.FindOrAdd(NextReference)
44 Вызывает ChunkData.SetNumUninitialized(TestChunkSize)
45 Вызывает MockChunkDataAccess.Reset(new FFakeChunkDataAccess())
46 Записывает в MockChunkDataAccess->ChunkData значение ChunkData.GetData()
49 Вызывает BeforeEach([this]() { for (int32 Idx = 0; Idx < 10; ++Idx) { CurrentMap.Emplace(NextReferences[Idx], new FFakeChunkDataAccess(*MockChunkDataAccess.Get())); } MockChunkReferenceTracker.Reset(new FFakeChunkReferenceTracker()); MockChunkReferenceTracker->ReferencedChunks = ReferencedChunks; MockChunkReferenceTracker->ReferenceCounts = ReferenceCounts; MockChunkReferenceTracker->NextReferences = NextReferences; ChunkEvictionPolicy.Reset(FChunkEvictionPolicyFactory::Create(MockChunkReferenceTracker.Get())); })
62 Вызывает Describe("ChunkEvictionPolicy", [this]() { Describe("Query", [this]() { Describe("when chunk map has free space", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide no chunks if all chunks are referenced.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable); TEST_EQUAL(Cleanable.Num(), 0); TEST_EQUAL(Bootable.Num(), 0); }); }); Describe("when chunk map is exact desired size", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide no chunks if all chunks are referenced.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable); TEST_EQUAL(Cleanable.Num(), 0); TEST_EQUAL(Bootable.Num(), 0); }); }); Describe("when chunk map is full", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide minimum number of bootable chunks.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_EQUAL(Bootable.Num(), 3); }); It("should provide cleanable chunks over bootable chunks.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, ExpectedBootable, Bootable; MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[0]); ExpectedCleanable.Add(NextReferences[0]); MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[1]); ExpectedCleanable.Add(NextReferences[1]); ExpectedBootable.Add(NextReferences[9]); ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable)); }); It("should provide bootable chunks which are needed the latest.", [this]() { TSet<FGuid> Cleanable, ExpectedBootable, Bootable; ExpectedBootable.Add(NextReferences[9]); ExpectedBootable.Add(NextReferences[8]); ExpectedBootable.Add(NextReferences[7]); ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable)); }); }); }); })
159 Вызывает AfterEach([this]() { ChunkEvictionPolicy.Reset(); MockChunkReferenceTracker.Reset(); CurrentMap.Reset(); })
```

<a id="sym-1501251"></a>

## END_DEFINE_SPEC::__anon663c058e0102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 50 · function

```
END_DEFINE_SPEC::__anon663c058e0102()
```

Лямбда AST · строки 50–60

```
49 Захват лямбды — [this]
51 Цикл — for (int32 Idx = 0; Idx < 10; ++Idx)
53   Вызывает CurrentMap.Emplace(NextReferences[Idx], new FFakeChunkDataAccess(*MockChunkDataAccess.Get()))
55 Вызывает MockChunkReferenceTracker.Reset(new FFakeChunkReferenceTracker())
56 Записывает в MockChunkReferenceTracker->ReferencedChunks значение ReferencedChunks
57 Записывает в MockChunkReferenceTracker->ReferenceCounts значение ReferenceCounts
58 Записывает в MockChunkReferenceTracker->NextReferences значение NextReferences
59 Вызывает ChunkEvictionPolicy.Reset(FChunkEvictionPolicyFactory::Create(MockChunkReferenceTracker.Get()))
```

<a id="sym-1501252"></a>

## END_DEFINE_SPEC::__anon663c058e0202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 63 · function

```
END_DEFINE_SPEC::__anon663c058e0202()
```

Лямбда AST · строки 63–157

```
62 Захват лямбды — [this]
64 Вызывает Describe("Query", [this]() { Describe("when chunk map has free space", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide no chunks if all chunks are referenced.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable); TEST_EQUAL(Cleanable.Num(), 0); TEST_EQUAL(Bootable.Num(), 0); }); }); Describe("when chunk map is exact desired size", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide no chunks if all chunks are referenced.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable); TEST_EQUAL(Cleanable.Num(), 0); TEST_EQUAL(Bootable.Num(), 0); }); }); Describe("when chunk map is full", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide minimum number of bootable chunks.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_EQUAL(Bootable.Num(), 3); }); It("should provide cleanable chunks over bootable chunks.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, ExpectedBootable, Bootable; MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[0]); ExpectedCleanable.Add(NextReferences[0]); MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[1]); ExpectedCleanable.Add(NextReferences[1]); ExpectedBootable.Add(NextReferences[9]); ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable)); }); It("should provide bootable chunks which are needed the latest.", [this]() { TSet<FGuid> Cleanable, ExpectedBootable, Bootable; ExpectedBootable.Add(NextReferences[9]); ExpectedBootable.Add(NextReferences[8]); ExpectedBootable.Add(NextReferences[7]); ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable)); }); }); })
```

<a id="sym-1501253"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 65 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302()
```

Лямбда AST · строки 65–156

```
64 Захват лямбды — [this]
66 Вызывает Describe("when chunk map has free space", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide no chunks if all chunks are referenced.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable); TEST_EQUAL(Cleanable.Num(), 0); TEST_EQUAL(Bootable.Num(), 0); }); })
89 Вызывает Describe("when chunk map is exact desired size", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide no chunks if all chunks are referenced.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable); TEST_EQUAL(Cleanable.Num(), 0); TEST_EQUAL(Bootable.Num(), 0); }); })
112 Вызывает Describe("when chunk map is full", [this]() { It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); }); It("should provide minimum number of bootable chunks.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_EQUAL(Bootable.Num(), 3); }); It("should provide cleanable chunks over bootable chunks.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, ExpectedBootable, Bootable; MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[0]); ExpectedCleanable.Add(NextReferences[0]); MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[1]); ExpectedCleanable.Add(NextReferences[1]); ExpectedBootable.Add(NextReferences[9]); ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable)); }); It("should provide bootable chunks which are needed the latest.", [this]() { TSet<FGuid> Cleanable, ExpectedBootable, Bootable; ExpectedBootable.Add(NextReferences[9]); ExpectedBootable.Add(NextReferences[8]); ExpectedBootable.Add(NextReferences[7]); ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable)); }); })
```

<a id="sym-1501254"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 67 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0402()
```

Лямбда AST · строки 67–87

```
66 Захват лямбды — [this]
68 Вызывает It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); })
80 Вызывает It("should provide no chunks if all chunks are referenced.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable); TEST_EQUAL(Cleanable.Num(), 0); TEST_EQUAL(Bootable.Num(), 0); })
```

<a id="sym-1501255"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0402::__anon663c058e0502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 69 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0402::__anon663c058e0502()
```

Лямбда AST · строки 69–78

```
68 Захват лямбды — [this]
70 Объявляет — TSet<FGuid> ExpectedCleanable, Cleanable, Bootable;
71 Цикл — for (int32 Idx = 0; Idx < 5; ++Idx)
73   Вызывает MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx])
74   Вызывает ExpectedCleanable.Add(NextReferences[Idx])
76 Вызывает ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable)
77 Вызывает TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable))
```

<a id="sym-1501256"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0402::__anon663c058e0602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 81 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0402::__anon663c058e0602()
```

Лямбда AST · строки 81–86

```
80 Захват лямбды — [this]
82 Объявляет — TSet<FGuid> Cleanable, Bootable;
83 Вызывает ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() + 10, Cleanable, Bootable)
84 Вызывает TEST_EQUAL(Cleanable.Num(), 0)
85 Вызывает TEST_EQUAL(Bootable.Num(), 0)
```

<a id="sym-1501257"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0702()
```

Лямбда AST · строки 90–110

```
89 Захват лямбды — [this]
91 Вызывает It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); })
103 Вызывает It("should provide no chunks if all chunks are referenced.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable); TEST_EQUAL(Cleanable.Num(), 0); TEST_EQUAL(Bootable.Num(), 0); })
```

<a id="sym-1501258"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0702::__anon663c058e0802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0702::__anon663c058e0802()
```

Лямбда AST · строки 92–101

```
91 Захват лямбды — [this]
93 Объявляет — TSet<FGuid> ExpectedCleanable, Cleanable, Bootable;
94 Цикл — for (int32 Idx = 0; Idx < 5; ++Idx)
96   Вызывает MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx])
97   Вызывает ExpectedCleanable.Add(NextReferences[Idx])
99 Вызывает ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable)
100 Вызывает TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable))
```

<a id="sym-1501259"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0702::__anon663c058e0902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 104 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0702::__anon663c058e0902()
```

Лямбда AST · строки 104–109

```
103 Захват лямбды — [this]
105 Объявляет — TSet<FGuid> Cleanable, Bootable;
106 Вызывает ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num(), Cleanable, Bootable)
107 Вызывает TEST_EQUAL(Cleanable.Num(), 0)
108 Вызывает TEST_EQUAL(Bootable.Num(), 0)
```

<a id="sym-1501260"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02()
```

Лямбда AST · строки 113–155

```
112 Захват лямбды — [this]
114 Вызывает It("should provide cleanable chunks which have refcount 0.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, Bootable; for (int32 Idx = 0; Idx < 5; ++Idx) { MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx]); ExpectedCleanable.Add(NextReferences[Idx]); } ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); })
126 Вызывает It("should provide minimum number of bootable chunks.", [this]() { TSet<FGuid> Cleanable, Bootable; ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_EQUAL(Bootable.Num(), 3); })
133 Вызывает It("should provide cleanable chunks over bootable chunks.", [this]() { TSet<FGuid> ExpectedCleanable, Cleanable, ExpectedBootable, Bootable; MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[0]); ExpectedCleanable.Add(NextReferences[0]); MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[1]); ExpectedCleanable.Add(NextReferences[1]); ExpectedBootable.Add(NextReferences[9]); ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable)); TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable)); })
146 Вызывает It("should provide bootable chunks which are needed the latest.", [this]() { TSet<FGuid> Cleanable, ExpectedBootable, Bootable; ExpectedBootable.Add(NextReferences[9]); ExpectedBootable.Add(NextReferences[8]); ExpectedBootable.Add(NextReferences[7]); ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable); TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable)); })
```

<a id="sym-1501261"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02::__anon663c058e0b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 115 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02::__anon663c058e0b02()
```

Лямбда AST · строки 115–124

```
114 Захват лямбды — [this]
116 Объявляет — TSet<FGuid> ExpectedCleanable, Cleanable, Bootable;
117 Цикл — for (int32 Idx = 0; Idx < 5; ++Idx)
119   Вызывает MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[Idx])
120   Вызывает ExpectedCleanable.Add(NextReferences[Idx])
122 Вызывает ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable)
123 Вызывает TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable))
```

<a id="sym-1501262"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02::__anon663c058e0c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 127 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02::__anon663c058e0c02()
```

Лямбда AST · строки 127–131

```
126 Захват лямбды — [this]
128 Объявляет — TSet<FGuid> Cleanable, Bootable;
129 Вызывает ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable)
130 Вызывает TEST_EQUAL(Bootable.Num(), 3)
```

<a id="sym-1501263"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02::__anon663c058e0d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 134 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02::__anon663c058e0d02()
```

Лямбда AST · строки 134–144

```
133 Захват лямбды — [this]
135 Объявляет — TSet<FGuid> ExpectedCleanable, Cleanable, ExpectedBootable, Bootable;
136 Вызывает MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[0])
137 Вызывает ExpectedCleanable.Add(NextReferences[0])
138 Вызывает MockChunkReferenceTracker->ReferenceCounts.Remove(NextReferences[1])
139 Вызывает ExpectedCleanable.Add(NextReferences[1])
140 Вызывает ExpectedBootable.Add(NextReferences[9])
141 Вызывает ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable)
142 Вызывает TEST_TRUE(SetsAreEqual(Cleanable, ExpectedCleanable))
143 Вызывает TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable))
```

<a id="sym-1501264"></a>

## END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02::__anon663c058e0e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 147 · function

```
END_DEFINE_SPEC::__anon663c058e0202::__anon663c058e0302::__anon663c058e0a02::__anon663c058e0e02()
```

Лямбда AST · строки 147–154

```
146 Захват лямбды — [this]
148 Объявляет — TSet<FGuid> Cleanable, ExpectedBootable, Bootable;
149 Вызывает ExpectedBootable.Add(NextReferences[9])
150 Вызывает ExpectedBootable.Add(NextReferences[8])
151 Вызывает ExpectedBootable.Add(NextReferences[7])
152 Вызывает ChunkEvictionPolicy->Query(CurrentMap, CurrentMap.Num() - 3, Cleanable, Bootable)
153 Вызывает TEST_TRUE(SetsAreEqual(Bootable, ExpectedBootable))
```

<a id="sym-1501265"></a>

## END_DEFINE_SPEC::__anon663c058e0f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkEvictionPolicy.spec.cpp, строка 160 · function

```
END_DEFINE_SPEC::__anon663c058e0f02()
```

Лямбда AST · строки 160–164

```
159 Захват лямбды — [this]
161 Вызывает ChunkEvictionPolicy.Reset()
162 Вызывает MockChunkReferenceTracker.Reset()
163 Вызывает CurrentMap.Reset()
```

<a id="sym-1501266"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 30 · function

```
END_DEFINE_SPEC(FChunkReferenceTrackerSpec)
```

Границы Ctags · строки 30–436

```
34 Объявляет — using namespace BuildPatchServices;
37 Цикл — for (int32 Idx = 0; Idx < 50; ++Idx)
39   Вызывает FileList.Add(FString::Printf(TEXT("Some/Install/File%d.exe"), Idx))
40   Вызывает FileList.Add(FString::Printf(TEXT("Other/Install/File%d.exe"), Idx))
42 Вызывает FileList.Sort(TLess<FString>())
43 Записывает в SubsetFileList значение FileList.FilterByPredicate([](const FString& Element) { return Element.StartsWith(TEXT("Some")); })
44 Перебор — for (const FString& Filename : FileList)
46   Объявляет — FFileManifest& FileManifest = FileManifests.Add(Filename, FFileManifest());
47   Записывает в FileManifest.Filename значение Filename
48   Объявляет — FChunkPart ChunkPartData;
50   Записывает в ChunkPartData.Guid значение FGuid::NewGuid()
51   Вызывает AllChunks.Add(ChunkPartData.Guid)
52   Записывает в ChunkPartData.Offset значение 0
53   Записывает в ChunkPartData.Size значение TestChunkSize
54   Вызывает FileManifest.ChunkParts.Add(ChunkPartData)
56   Записывает в ChunkPartData.Guid значение FGuid::NewGuid()
57   Вызывает AllChunks.Add(ChunkPartData.Guid)
58   Обновляет ChunkPartData.Offset операцией += с ChunkPartData.Size
59   Записывает в ChunkPartData.Size значение TestChunkSize
60   Вызывает FileManifest.ChunkParts.Add(ChunkPartData)
62   Обновляет ChunkPartData.Offset операцией += с ChunkPartData.Size
63   Записывает в ChunkPartData.Size значение TestChunkSize
64   Вызывает FileManifest.ChunkParts.Add(ChunkPartData)
66 Перебор — for (const FString& File : SubsetFileList)
68   Перебор — for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts)
70     Вызывает SubsetReferencedChunks.Add(FileChunkPart.Guid)
71     Вызывает UseOrderForwardSortedSubsetArray.Add(FileChunkPart.Guid)
72     Вызывает UseOrderForwardSortedSubsetUniqueArray.AddUnique(FileChunkPart.Guid)
73     Вызывает UseOrderReverseSortedSubsetArray.Insert(FileChunkPart.Guid, 0)
76 Перебор — for (const FString& File : FileList)
78   Перебор — for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts)
80     Операция — ++ChunkRefCounts.FindOrAdd(FileChunkPart.Guid)
85 Вызывает Describe("ChunkReferenceTracker", [this]() { Describe("GetReferencedChunks", [this]() { Describe("when constructing all files in the manifest", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return all chunks before any are popped.", [this]() { TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(AllChunks.Difference(ReferencedChunks).Num(), 0); TEST_EQUAL(AllChunks.Num(), ReferencedChunks.Num()); }); It("should return all chunks that are still referenced.", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkRefCounts[FirstChunk], 1); ChunkReferenceTracker->PopReference(FirstChunk); TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TSet<FGuid> UnreferencedChunks = AllChunks.Difference(ReferencedChunks); TEST_EQUAL(UnreferencedChunks.Num(), 1); TEST_TRUE(UnreferencedChunks.Contains(FirstChunk)); }); It("should return no chunks if all references are popped.", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(ReferencedChunks.Num(), 0); }); }); Describe("when constructing a subset of files in the manifest", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(SubsetFileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return only chunks referenced by subset of files.", [this]() { TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(SubsetReferencedChunks.Difference(ReferencedChunks).Num(), 0); TEST_EQUAL(SubsetReferencedChunks.Num(), ReferencedChunks.Num()); }); It("should return all chunks that are still referenced.", [this]() { FGuid FirstChunk = FileManifests[SubsetFileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkRefCounts[FirstChunk], 1); ChunkReferenceTracker->PopReference(FirstChunk); TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TSet<FGuid> UnreferencedChunks = SubsetReferencedChunks.Difference(ReferencedChunks); TEST_EQUAL(UnreferencedChunks.Num(), 1); TEST_TRUE(UnreferencedChunks.Contains(FirstChunk)); }); It("should return no chunks if all references are popped.", [this]() { for (const FString& File : SubsetFileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(ReferencedChunks.Num(), 0); }); }); }); Describe("GetReferenceCount", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return original counts before anything is popped.", [this]() { for (const FGuid& ChunkId : AllChunks) { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(ChunkId), ChunkRefCounts[ChunkId]); } }); It("should return 0 for unknown chunks.", [this]() { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FGuid::NewGuid()), 0); }); It("should return adjusted count for popped references.", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FirstChunk), ChunkRefCounts[FirstChunk]); ChunkReferenceTracker->PopReference(FirstChunk); TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FirstChunk), ChunkRefCounts[FirstChunk]-1); }); It("should return 0 for all chunks once all references popped.", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } for (const FGuid& ChunkId : AllChunks) { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(ChunkId), 0); } }); }); Describe("SortByUseOrder", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); Describe("when used with ESortDirection::Ascending", [this]() { It("should place soonest required chunks first.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending); TEST_EQUAL(SortedArray, ArrayToSort); }); It("should place unused chunks last.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray; SortedArray.Add(FGuid::NewGuid()); ArrayToSort.Insert(SortedArray.Last(), ArrayToSort.Num() / 2); ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending); TEST_EQUAL(SortedArray, ArrayToSort); }); }); Describe("when used with ESortDirection::Descending", [this]() { It("should place soonest required chunks last.", [this]() { TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending); TEST_EQUAL(SortedArray, ArrayToSort); }); It("should place unused chunks first.", [this]() { TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray; SortedArray.Insert(FGuid::NewGuid(), 0); ArrayToSort.Insert(SortedArray[0], ArrayToSort.Num() / 2); ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending); TEST_EQUAL(SortedArray, ArrayToSort); }); }); Describe("when used with an invalid ESortDirection", [this]() { It("should leave the array unchanged.", [this]() { TArray<FGuid> ArrayToSort, ArrayToSortDupe; ArrayToSort = UseOrderForwardSortedSubsetArray; ArrayToSort.Insert(FGuid::NewGuid(), ArrayToSort.Num() / 2); ArrayToSortDupe = ArrayToSort; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, static_cast<IChunkReferenceTracker::ESortDirection>(255)); TEST_EQUAL(ArrayToSortDupe, ArrayToSort); }); }); }); Describe("GetNextReferences", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return the correct number of selected references.", [this]() { int32 NumChunks = SubsetReferencedChunks.Num() / 2; TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(NumChunks, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks.Num(), NumChunks); TEST_EQUAL(TSet<FGuid>(SelectedChunks).Difference(SubsetReferencedChunks).Num(), 0); }); It("should return the selected references in the correct order.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetUniqueArray; int32 NumChunks = SortedArray.Num() / 2; SortedArray.SetNum(NumChunks); TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(NumChunks, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks, SortedArray); }); It("should return up to the given count if there are less available.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks.Num(), SubsetReferencedChunks.Num()); TEST_EQUAL(TSet<FGuid>(SelectedChunks).Difference(SubsetReferencedChunks).Num(), 0); }); It("should return no ids if none were selected.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return false; }); TEST_EQUAL(SelectedChunks.Num(), 0); }); It("should not return duplicates.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return true; }); TSet<FGuid> SelectedChunksSet(SelectedChunks); TEST_EQUAL(SelectedChunks.Num(), SelectedChunksSet.Num()); }); }); Describe("PopReference", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return true when popping the top chunk", [this]() { FGuid TopChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_TRUE(ChunkReferenceTracker->PopReference(TopChunk)); }); It("should return false when popping unknown chunk", [this]() { TEST_FALSE(ChunkReferenceTracker->PopReference(FGuid::NewGuid())); }); It("should always return true for popping the chunks in order", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { TEST_TRUE(ChunkReferenceTracker->PopReference(FileChunkPart.Guid)); } } }); It("should return false for all except the top chunk", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; for (const FGuid& ChunkId : AllChunks) { if (ChunkId != FirstChunk) { TEST_FALSE(ChunkReferenceTracker->PopReference(ChunkId)); } } }); It("should return true for correct pop following many incorrect pops", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; for (const FGuid& ChunkId : AllChunks) { if (ChunkId != FirstChunk) { ChunkReferenceTracker->PopReference(ChunkId); } } TEST_TRUE(ChunkReferenceTracker->PopReference(FirstChunk)); }); }); })
430 Вызывает AfterEach([this]() { ChunkReferenceTracker.Reset(); MockManifest.Reset(); ManifestSet.Reset(); })
```

<a id="sym-1501267"></a>

## END_DEFINE_SPEC::__anonb123ae580102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 43 · function

```
END_DEFINE_SPEC::__anonb123ae580102(const FString& Element)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает Element.StartsWith(TEXT("Some"))
```

<a id="sym-1501268"></a>

## END_DEFINE_SPEC::__anonb123ae580202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 86 · function

```
END_DEFINE_SPEC::__anonb123ae580202()
```

Лямбда AST · строки 86–428

```
85 Захват лямбды — [this]
87 Вызывает Describe("GetReferencedChunks", [this]() { Describe("when constructing all files in the manifest", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return all chunks before any are popped.", [this]() { TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(AllChunks.Difference(ReferencedChunks).Num(), 0); TEST_EQUAL(AllChunks.Num(), ReferencedChunks.Num()); }); It("should return all chunks that are still referenced.", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkRefCounts[FirstChunk], 1); ChunkReferenceTracker->PopReference(FirstChunk); TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TSet<FGuid> UnreferencedChunks = AllChunks.Difference(ReferencedChunks); TEST_EQUAL(UnreferencedChunks.Num(), 1); TEST_TRUE(UnreferencedChunks.Contains(FirstChunk)); }); It("should return no chunks if all references are popped.", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(ReferencedChunks.Num(), 0); }); }); Describe("when constructing a subset of files in the manifest", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(SubsetFileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return only chunks referenced by subset of files.", [this]() { TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(SubsetReferencedChunks.Difference(ReferencedChunks).Num(), 0); TEST_EQUAL(SubsetReferencedChunks.Num(), ReferencedChunks.Num()); }); It("should return all chunks that are still referenced.", [this]() { FGuid FirstChunk = FileManifests[SubsetFileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkRefCounts[FirstChunk], 1); ChunkReferenceTracker->PopReference(FirstChunk); TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TSet<FGuid> UnreferencedChunks = SubsetReferencedChunks.Difference(ReferencedChunks); TEST_EQUAL(UnreferencedChunks.Num(), 1); TEST_TRUE(UnreferencedChunks.Contains(FirstChunk)); }); It("should return no chunks if all references are popped.", [this]() { for (const FString& File : SubsetFileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(ReferencedChunks.Num(), 0); }); }); })
186 Вызывает Describe("GetReferenceCount", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return original counts before anything is popped.", [this]() { for (const FGuid& ChunkId : AllChunks) { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(ChunkId), ChunkRefCounts[ChunkId]); } }); It("should return 0 for unknown chunks.", [this]() { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FGuid::NewGuid()), 0); }); It("should return adjusted count for popped references.", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FirstChunk), ChunkRefCounts[FirstChunk]); ChunkReferenceTracker->PopReference(FirstChunk); TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FirstChunk), ChunkRefCounts[FirstChunk]-1); }); It("should return 0 for all chunks once all references popped.", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } for (const FGuid& ChunkId : AllChunks) { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(ChunkId), 0); } }); })
239 Вызывает Describe("SortByUseOrder", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); Describe("when used with ESortDirection::Ascending", [this]() { It("should place soonest required chunks first.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending); TEST_EQUAL(SortedArray, ArrayToSort); }); It("should place unused chunks last.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray; SortedArray.Add(FGuid::NewGuid()); ArrayToSort.Insert(SortedArray.Last(), ArrayToSort.Num() / 2); ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending); TEST_EQUAL(SortedArray, ArrayToSort); }); }); Describe("when used with ESortDirection::Descending", [this]() { It("should place soonest required chunks last.", [this]() { TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending); TEST_EQUAL(SortedArray, ArrayToSort); }); It("should place unused chunks first.", [this]() { TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray; SortedArray.Insert(FGuid::NewGuid(), 0); ArrayToSort.Insert(SortedArray[0], ArrayToSort.Num() / 2); ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending); TEST_EQUAL(SortedArray, ArrayToSort); }); }); Describe("when used with an invalid ESortDirection", [this]() { It("should leave the array unchanged.", [this]() { TArray<FGuid> ArrayToSort, ArrayToSortDupe; ArrayToSort = UseOrderForwardSortedSubsetArray; ArrayToSort.Insert(FGuid::NewGuid(), ArrayToSort.Num() / 2); ArrayToSortDupe = ArrayToSort; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, static_cast<IChunkReferenceTracker::ESortDirection>(255)); TEST_EQUAL(ArrayToSortDupe, ArrayToSort); }); }); })
311 Вызывает Describe("GetNextReferences", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return the correct number of selected references.", [this]() { int32 NumChunks = SubsetReferencedChunks.Num() / 2; TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(NumChunks, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks.Num(), NumChunks); TEST_EQUAL(TSet<FGuid>(SelectedChunks).Difference(SubsetReferencedChunks).Num(), 0); }); It("should return the selected references in the correct order.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetUniqueArray; int32 NumChunks = SortedArray.Num() / 2; SortedArray.SetNum(NumChunks); TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(NumChunks, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks, SortedArray); }); It("should return up to the given count if there are less available.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks.Num(), SubsetReferencedChunks.Num()); TEST_EQUAL(TSet<FGuid>(SelectedChunks).Difference(SubsetReferencedChunks).Num(), 0); }); It("should return no ids if none were selected.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return false; }); TEST_EQUAL(SelectedChunks.Num(), 0); }); It("should not return duplicates.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return true; }); TSet<FGuid> SelectedChunksSet(SelectedChunks); TEST_EQUAL(SelectedChunks.Num(), SelectedChunksSet.Num()); }); })
365 Вызывает Describe("PopReference", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return true when popping the top chunk", [this]() { FGuid TopChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_TRUE(ChunkReferenceTracker->PopReference(TopChunk)); }); It("should return false when popping unknown chunk", [this]() { TEST_FALSE(ChunkReferenceTracker->PopReference(FGuid::NewGuid())); }); It("should always return true for popping the chunks in order", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { TEST_TRUE(ChunkReferenceTracker->PopReference(FileChunkPart.Guid)); } } }); It("should return false for all except the top chunk", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; for (const FGuid& ChunkId : AllChunks) { if (ChunkId != FirstChunk) { TEST_FALSE(ChunkReferenceTracker->PopReference(ChunkId)); } } }); It("should return true for correct pop following many incorrect pops", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; for (const FGuid& ChunkId : AllChunks) { if (ChunkId != FirstChunk) { ChunkReferenceTracker->PopReference(ChunkId); } } TEST_TRUE(ChunkReferenceTracker->PopReference(FirstChunk)); }); })
```

<a id="sym-1501269"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 88 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302()
```

Лямбда AST · строки 88–184

```
87 Захват лямбды — [this]
89 Вызывает Describe("when constructing all files in the manifest", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return all chunks before any are popped.", [this]() { TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(AllChunks.Difference(ReferencedChunks).Num(), 0); TEST_EQUAL(AllChunks.Num(), ReferencedChunks.Num()); }); It("should return all chunks that are still referenced.", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkRefCounts[FirstChunk], 1); ChunkReferenceTracker->PopReference(FirstChunk); TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TSet<FGuid> UnreferencedChunks = AllChunks.Difference(ReferencedChunks); TEST_EQUAL(UnreferencedChunks.Num(), 1); TEST_TRUE(UnreferencedChunks.Contains(FirstChunk)); }); It("should return no chunks if all references are popped.", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(ReferencedChunks.Num(), 0); }); })
137 Вызывает Describe("when constructing a subset of files in the manifest", [this]() { BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(SubsetFileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); }); It("should return only chunks referenced by subset of files.", [this]() { TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(SubsetReferencedChunks.Difference(ReferencedChunks).Num(), 0); TEST_EQUAL(SubsetReferencedChunks.Num(), ReferencedChunks.Num()); }); It("should return all chunks that are still referenced.", [this]() { FGuid FirstChunk = FileManifests[SubsetFileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkRefCounts[FirstChunk], 1); ChunkReferenceTracker->PopReference(FirstChunk); TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TSet<FGuid> UnreferencedChunks = SubsetReferencedChunks.Difference(ReferencedChunks); TEST_EQUAL(UnreferencedChunks.Num(), 1); TEST_TRUE(UnreferencedChunks.Contains(FirstChunk)); }); It("should return no chunks if all references are popped.", [this]() { for (const FString& File : SubsetFileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(ReferencedChunks.Num(), 0); }); })
```

<a id="sym-1501270"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402()
```

Лямбда AST · строки 90–135

```
89 Захват лямбды — [this]
91 Вызывает BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); })
105 Вызывает It("should return all chunks before any are popped.", [this]() { TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(AllChunks.Difference(ReferencedChunks).Num(), 0); TEST_EQUAL(AllChunks.Num(), ReferencedChunks.Num()); })
112 Вызывает It("should return all chunks that are still referenced.", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkRefCounts[FirstChunk], 1); ChunkReferenceTracker->PopReference(FirstChunk); TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TSet<FGuid> UnreferencedChunks = AllChunks.Difference(ReferencedChunks); TEST_EQUAL(UnreferencedChunks.Num(), 1); TEST_TRUE(UnreferencedChunks.Contains(FirstChunk)); })
123 Вызывает It("should return no chunks if all references are popped.", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(ReferencedChunks.Num(), 0); })
```

<a id="sym-1501271"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402::__anonb123ae580502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402::__anonb123ae580502()
```

Лямбда AST · строки 92–103

```
91 Захват лямбды — [this]
93 Записывает в MockManifest значение MakeShareable(new FMockManifest())
94 Записывает в MockManifest->FileManifests значение FileManifests
95 Записывает в MockManifest->BuildFileList значение FileList
96 Записывает в MockManifest->TaggedFileList значение TSet<FString>(FileList)
97 Вызывает MockManifest->SyncInternalManifestStructures()
99 Объявляет — TSet<FString> FilesToConstruct(FileList);
100 Вызывает FilesToConstruct.Sort(TLess<FString>())
101 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) }))
102 Вызывает ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct)))
```

<a id="sym-1501272"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402::__anonb123ae580602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402::__anonb123ae580602()
```

Лямбда AST · строки 106–110

```
105 Захват лямбды — [this]
107 Объявляет — TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks();
108 Вызывает TEST_EQUAL(AllChunks.Difference(ReferencedChunks).Num(), 0)
109 Вызывает TEST_EQUAL(AllChunks.Num(), ReferencedChunks.Num())
```

<a id="sym-1501273"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402::__anonb123ae580702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402::__anonb123ae580702()
```

Лямбда AST · строки 113–121

```
112 Захват лямбды — [this]
114 Объявляет — FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid;
115 Вызывает TEST_EQUAL(ChunkRefCounts[FirstChunk], 1)
116 Вызывает ChunkReferenceTracker->PopReference(FirstChunk)
117 Объявляет — TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks();
118 Объявляет — TSet<FGuid> UnreferencedChunks = AllChunks.Difference(ReferencedChunks);
119 Вызывает TEST_EQUAL(UnreferencedChunks.Num(), 1)
120 Вызывает TEST_TRUE(UnreferencedChunks.Contains(FirstChunk))
```

<a id="sym-1501274"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402::__anonb123ae580802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 124 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580402::__anonb123ae580802()
```

Лямбда AST · строки 124–134

```
123 Захват лямбды — [this]
125 Перебор — for (const FString& File : FileList)
127   Перебор — for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts)
129     Вызывает ChunkReferenceTracker->PopReference(FileChunkPart.Guid)
132 Объявляет — TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks();
133 Вызывает TEST_EQUAL(ReferencedChunks.Num(), 0)
```

<a id="sym-1501275"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 138 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902()
```

Лямбда AST · строки 138–183

```
137 Захват лямбды — [this]
139 Вызывает BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(SubsetFileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); })
153 Вызывает It("should return only chunks referenced by subset of files.", [this]() { TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(SubsetReferencedChunks.Difference(ReferencedChunks).Num(), 0); TEST_EQUAL(SubsetReferencedChunks.Num(), ReferencedChunks.Num()); })
160 Вызывает It("should return all chunks that are still referenced.", [this]() { FGuid FirstChunk = FileManifests[SubsetFileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkRefCounts[FirstChunk], 1); ChunkReferenceTracker->PopReference(FirstChunk); TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TSet<FGuid> UnreferencedChunks = SubsetReferencedChunks.Difference(ReferencedChunks); TEST_EQUAL(UnreferencedChunks.Num(), 1); TEST_TRUE(UnreferencedChunks.Contains(FirstChunk)); })
171 Вызывает It("should return no chunks if all references are popped.", [this]() { for (const FString& File : SubsetFileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks(); TEST_EQUAL(ReferencedChunks.Num(), 0); })
```

<a id="sym-1501276"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902::__anonb123ae580a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 140 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902::__anonb123ae580a02()
```

Лямбда AST · строки 140–151

```
139 Захват лямбды — [this]
141 Записывает в MockManifest значение MakeShareable(new FMockManifest())
142 Записывает в MockManifest->FileManifests значение FileManifests
143 Записывает в MockManifest->BuildFileList значение FileList
144 Записывает в MockManifest->TaggedFileList значение TSet<FString>(FileList)
145 Вызывает MockManifest->SyncInternalManifestStructures()
147 Объявляет — TSet<FString> FilesToConstruct(SubsetFileList);
148 Вызывает FilesToConstruct.Sort(TLess<FString>())
149 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) }))
150 Вызывает ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct)))
```

<a id="sym-1501277"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902::__anonb123ae580b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 154 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902::__anonb123ae580b02()
```

Лямбда AST · строки 154–158

```
153 Захват лямбды — [this]
155 Объявляет — TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks();
156 Вызывает TEST_EQUAL(SubsetReferencedChunks.Difference(ReferencedChunks).Num(), 0)
157 Вызывает TEST_EQUAL(SubsetReferencedChunks.Num(), ReferencedChunks.Num())
```

<a id="sym-1501278"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902::__anonb123ae580c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 161 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902::__anonb123ae580c02()
```

Лямбда AST · строки 161–169

```
160 Захват лямбды — [this]
162 Объявляет — FGuid FirstChunk = FileManifests[SubsetFileList[0]].ChunkParts[0].Guid;
163 Вызывает TEST_EQUAL(ChunkRefCounts[FirstChunk], 1)
164 Вызывает ChunkReferenceTracker->PopReference(FirstChunk)
165 Объявляет — TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks();
166 Объявляет — TSet<FGuid> UnreferencedChunks = SubsetReferencedChunks.Difference(ReferencedChunks);
167 Вызывает TEST_EQUAL(UnreferencedChunks.Num(), 1)
168 Вызывает TEST_TRUE(UnreferencedChunks.Contains(FirstChunk))
```

<a id="sym-1501279"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902::__anonb123ae580d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 172 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580302::__anonb123ae580902::__anonb123ae580d02()
```

Лямбда AST · строки 172–182

```
171 Захват лямбды — [this]
173 Перебор — for (const FString& File : SubsetFileList)
175   Перебор — for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts)
177     Вызывает ChunkReferenceTracker->PopReference(FileChunkPart.Guid)
180 Объявляет — TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks();
181 Вызывает TEST_EQUAL(ReferencedChunks.Num(), 0)
```

<a id="sym-1501280"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 187 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02()
```

Лямбда AST · строки 187–237

```
186 Захват лямбды — [this]
188 Вызывает BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); })
202 Вызывает It("should return original counts before anything is popped.", [this]() { for (const FGuid& ChunkId : AllChunks) { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(ChunkId), ChunkRefCounts[ChunkId]); } })
210 Вызывает It("should return 0 for unknown chunks.", [this]() { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FGuid::NewGuid()), 0); })
215 Вызывает It("should return adjusted count for popped references.", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FirstChunk), ChunkRefCounts[FirstChunk]); ChunkReferenceTracker->PopReference(FirstChunk); TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FirstChunk), ChunkRefCounts[FirstChunk]-1); })
223 Вызывает It("should return 0 for all chunks once all references popped.", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { ChunkReferenceTracker->PopReference(FileChunkPart.Guid); } } for (const FGuid& ChunkId : AllChunks) { TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(ChunkId), 0); } })
```

<a id="sym-1501281"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae580f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 189 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae580f02()
```

Лямбда AST · строки 189–200

```
188 Захват лямбды — [this]
190 Записывает в MockManifest значение MakeShareable(new FMockManifest())
191 Записывает в MockManifest->FileManifests значение FileManifests
192 Записывает в MockManifest->BuildFileList значение FileList
193 Записывает в MockManifest->TaggedFileList значение TSet<FString>(FileList)
194 Вызывает MockManifest->SyncInternalManifestStructures()
196 Объявляет — TSet<FString> FilesToConstruct(FileList);
197 Вызывает FilesToConstruct.Sort(TLess<FString>())
198 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) }))
199 Вызывает ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct)))
```

<a id="sym-1501282"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae581002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 203 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae581002()
```

Лямбда AST · строки 203–208

```
202 Захват лямбды — [this]
204 Перебор — for (const FGuid& ChunkId : AllChunks)
206   Вызывает TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(ChunkId), ChunkRefCounts[ChunkId])
```

<a id="sym-1501283"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae581102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 211 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae581102()
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this]
212 Вызывает TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FGuid::NewGuid()), 0)
```

<a id="sym-1501284"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae581202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 216 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae581202()
```

Лямбда AST · строки 216–221

```
215 Захват лямбды — [this]
217 Объявляет — FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid;
218 Вызывает TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FirstChunk), ChunkRefCounts[FirstChunk])
219 Вызывает ChunkReferenceTracker->PopReference(FirstChunk)
220 Вызывает TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(FirstChunk), ChunkRefCounts[FirstChunk]-1)
```

<a id="sym-1501285"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae581302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 224 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae580e02::__anonb123ae581302()
```

Лямбда AST · строки 224–236

```
223 Захват лямбды — [this]
225 Перебор — for (const FString& File : FileList)
227   Перебор — for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts)
229     Вызывает ChunkReferenceTracker->PopReference(FileChunkPart.Guid)
232 Перебор — for (const FGuid& ChunkId : AllChunks)
234   Вызывает TEST_EQUAL(ChunkReferenceTracker->GetReferenceCount(ChunkId), 0)
```

<a id="sym-1501286"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 240 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402()
```

Лямбда AST · строки 240–309

```
239 Захват лямбды — [this]
241 Вызывает BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); })
255 Вызывает Describe("when used with ESortDirection::Ascending", [this]() { It("should place soonest required chunks first.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending); TEST_EQUAL(SortedArray, ArrayToSort); }); It("should place unused chunks last.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray; SortedArray.Add(FGuid::NewGuid()); ArrayToSort.Insert(SortedArray.Last(), ArrayToSort.Num() / 2); ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending); TEST_EQUAL(SortedArray, ArrayToSort); }); })
276 Вызывает Describe("when used with ESortDirection::Descending", [this]() { It("should place soonest required chunks last.", [this]() { TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending); TEST_EQUAL(SortedArray, ArrayToSort); }); It("should place unused chunks first.", [this]() { TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray; SortedArray.Insert(FGuid::NewGuid(), 0); ArrayToSort.Insert(SortedArray[0], ArrayToSort.Num() / 2); ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending); TEST_EQUAL(SortedArray, ArrayToSort); }); })
297 Вызывает Describe("when used with an invalid ESortDirection", [this]() { It("should leave the array unchanged.", [this]() { TArray<FGuid> ArrayToSort, ArrayToSortDupe; ArrayToSort = UseOrderForwardSortedSubsetArray; ArrayToSort.Insert(FGuid::NewGuid(), ArrayToSort.Num() / 2); ArrayToSortDupe = ArrayToSort; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, static_cast<IChunkReferenceTracker::ESortDirection>(255)); TEST_EQUAL(ArrayToSortDupe, ArrayToSort); }); })
```

<a id="sym-1501287"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 242 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581502()
```

Лямбда AST · строки 242–253

```
241 Захват лямбды — [this]
243 Записывает в MockManifest значение MakeShareable(new FMockManifest())
244 Записывает в MockManifest->FileManifests значение FileManifests
245 Записывает в MockManifest->BuildFileList значение FileList
246 Записывает в MockManifest->TaggedFileList значение TSet<FString>(FileList)
247 Вызывает MockManifest->SyncInternalManifestStructures()
249 Объявляет — TSet<FString> FilesToConstruct(FileList);
250 Вызывает FilesToConstruct.Sort(TLess<FString>())
251 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) }))
252 Вызывает ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct)))
```

<a id="sym-1501288"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 256 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581602()
```

Лямбда AST · строки 256–274

```
255 Захват лямбды — [this]
257 Вызывает It("should place soonest required chunks first.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending); TEST_EQUAL(SortedArray, ArrayToSort); })
265 Вызывает It("should place unused chunks last.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray; SortedArray.Add(FGuid::NewGuid()); ArrayToSort.Insert(SortedArray.Last(), ArrayToSort.Num() / 2); ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending); TEST_EQUAL(SortedArray, ArrayToSort); })
```

<a id="sym-1501289"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581602::__anonb123ae581702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 258 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581602::__anonb123ae581702()
```

Лямбда AST · строки 258–263

```
257 Захват лямбды — [this]
259 Объявляет — TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray;
260 Объявляет — TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray;
261 Вызывает ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending)
262 Вызывает TEST_EQUAL(SortedArray, ArrayToSort)
```

<a id="sym-1501290"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581602::__anonb123ae581802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 266 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581602::__anonb123ae581802()
```

Лямбда AST · строки 266–273

```
265 Захват лямбды — [this]
267 Объявляет — TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetArray;
268 Объявляет — TArray<FGuid> ArrayToSort = UseOrderReverseSortedSubsetArray;
269 Вызывает SortedArray.Add(FGuid::NewGuid())
270 Вызывает ArrayToSort.Insert(SortedArray.Last(), ArrayToSort.Num() / 2)
271 Вызывает ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Ascending)
272 Вызывает TEST_EQUAL(SortedArray, ArrayToSort)
```

<a id="sym-1501291"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 277 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581902()
```

Лямбда AST · строки 277–295

```
276 Захват лямбды — [this]
278 Вызывает It("should place soonest required chunks last.", [this]() { TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending); TEST_EQUAL(SortedArray, ArrayToSort); })
286 Вызывает It("should place unused chunks first.", [this]() { TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray; TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray; SortedArray.Insert(FGuid::NewGuid(), 0); ArrayToSort.Insert(SortedArray[0], ArrayToSort.Num() / 2); ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending); TEST_EQUAL(SortedArray, ArrayToSort); })
```

<a id="sym-1501292"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581902::__anonb123ae581a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 279 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581902::__anonb123ae581a02()
```

Лямбда AST · строки 279–284

```
278 Захват лямбды — [this]
280 Объявляет — TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray;
281 Объявляет — TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray;
282 Вызывает ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending)
283 Вызывает TEST_EQUAL(SortedArray, ArrayToSort)
```

<a id="sym-1501293"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581902::__anonb123ae581b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 287 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581902::__anonb123ae581b02()
```

Лямбда AST · строки 287–294

```
286 Захват лямбды — [this]
288 Объявляет — TArray<FGuid> SortedArray = UseOrderReverseSortedSubsetArray;
289 Объявляет — TArray<FGuid> ArrayToSort = UseOrderForwardSortedSubsetArray;
290 Вызывает SortedArray.Insert(FGuid::NewGuid(), 0)
291 Вызывает ArrayToSort.Insert(SortedArray[0], ArrayToSort.Num() / 2)
292 Вызывает ChunkReferenceTracker->SortByUseOrder(ArrayToSort, IChunkReferenceTracker::ESortDirection::Descending)
293 Вызывает TEST_EQUAL(SortedArray, ArrayToSort)
```

<a id="sym-1501294"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 298 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581c02()
```

Лямбда AST · строки 298–308

```
297 Захват лямбды — [this]
299 Вызывает It("should leave the array unchanged.", [this]() { TArray<FGuid> ArrayToSort, ArrayToSortDupe; ArrayToSort = UseOrderForwardSortedSubsetArray; ArrayToSort.Insert(FGuid::NewGuid(), ArrayToSort.Num() / 2); ArrayToSortDupe = ArrayToSort; ChunkReferenceTracker->SortByUseOrder(ArrayToSort, static_cast<IChunkReferenceTracker::ESortDirection>(255)); TEST_EQUAL(ArrayToSortDupe, ArrayToSort); })
```

<a id="sym-1501295"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581c02::__anonb123ae581d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 300 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581402::__anonb123ae581c02::__anonb123ae581d02()
```

Лямбда AST · строки 300–307

```
299 Захват лямбды — [this]
301 Объявляет — TArray<FGuid> ArrayToSort, ArrayToSortDupe;
302 Записывает в ArrayToSort значение UseOrderForwardSortedSubsetArray
303 Вызывает ArrayToSort.Insert(FGuid::NewGuid(), ArrayToSort.Num() / 2)
304 Записывает в ArrayToSortDupe значение ArrayToSort
305 Вызывает ChunkReferenceTracker->SortByUseOrder(ArrayToSort, static_cast<IChunkReferenceTracker::ESortDirection>(255))
306 Вызывает TEST_EQUAL(ArrayToSortDupe, ArrayToSort)
```

<a id="sym-1501296"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 312 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02()
```

Лямбда AST · строки 312–363

```
311 Захват лямбды — [this]
313 Вызывает BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); })
327 Вызывает It("should return the correct number of selected references.", [this]() { int32 NumChunks = SubsetReferencedChunks.Num() / 2; TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(NumChunks, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks.Num(), NumChunks); TEST_EQUAL(TSet<FGuid>(SelectedChunks).Difference(SubsetReferencedChunks).Num(), 0); })
335 Вызывает It("should return the selected references in the correct order.", [this]() { TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetUniqueArray; int32 NumChunks = SortedArray.Num() / 2; SortedArray.SetNum(NumChunks); TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(NumChunks, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks, SortedArray); })
344 Вызывает It("should return up to the given count if there are less available.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); }); TEST_EQUAL(SelectedChunks.Num(), SubsetReferencedChunks.Num()); TEST_EQUAL(TSet<FGuid>(SelectedChunks).Difference(SubsetReferencedChunks).Num(), 0); })
351 Вызывает It("should return no ids if none were selected.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return false; }); TEST_EQUAL(SelectedChunks.Num(), 0); })
357 Вызывает It("should not return duplicates.", [this]() { TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return true; }); TSet<FGuid> SelectedChunksSet(SelectedChunks); TEST_EQUAL(SelectedChunks.Num(), SelectedChunksSet.Num()); })
```

<a id="sym-1501297"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae581f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 314 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae581f02()
```

Лямбда AST · строки 314–325

```
313 Захват лямбды — [this]
315 Записывает в MockManifest значение MakeShareable(new FMockManifest())
316 Записывает в MockManifest->FileManifests значение FileManifests
317 Записывает в MockManifest->BuildFileList значение FileList
318 Записывает в MockManifest->TaggedFileList значение TSet<FString>(FileList)
319 Вызывает MockManifest->SyncInternalManifestStructures()
321 Объявляет — TSet<FString> FilesToConstruct(FileList);
322 Вызывает FilesToConstruct.Sort(TLess<FString>())
323 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) }))
324 Вызывает ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct)))
```

<a id="sym-1501298"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 328 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582002()
```

Лямбда AST · строки 328–333

```
327 Захват лямбды — [this]
329 Объявляет — int32 NumChunks = SubsetReferencedChunks.Num() / 2;
330 Объявляет — TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(NumChunks, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); });
331 Вызывает TEST_EQUAL(SelectedChunks.Num(), NumChunks)
332 Вызывает TEST_EQUAL(TSet<FGuid>(SelectedChunks).Difference(SubsetReferencedChunks).Num(), 0)
```

<a id="sym-1501299"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582002::__anonb123ae582102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 330 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582002::__anonb123ae582102(const FGuid& ChunkID)
```

Лямбда AST · строки 330–330

```
330 Захват лямбды — [this]
330 Возвращает SubsetReferencedChunks.Contains(ChunkID)
```

<a id="sym-1501300"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 336 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582202()
```

Лямбда AST · строки 336–342

```
335 Захват лямбды — [this]
337 Объявляет — TArray<FGuid> SortedArray = UseOrderForwardSortedSubsetUniqueArray;
338 Объявляет — int32 NumChunks = SortedArray.Num() / 2;
339 Вызывает SortedArray.SetNum(NumChunks)
340 Объявляет — TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(NumChunks, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); });
341 Вызывает TEST_EQUAL(SelectedChunks, SortedArray)
```

<a id="sym-1501301"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582202::__anonb123ae582302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 340 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582202::__anonb123ae582302(const FGuid& ChunkID)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — [this]
340 Возвращает SubsetReferencedChunks.Contains(ChunkID)
```

<a id="sym-1501302"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 345 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582402()
```

Лямбда AST · строки 345–349

```
344 Захват лямбды — [this]
346 Объявляет — TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return SubsetReferencedChunks.Contains(ChunkID); });
347 Вызывает TEST_EQUAL(SelectedChunks.Num(), SubsetReferencedChunks.Num())
348 Вызывает TEST_EQUAL(TSet<FGuid>(SelectedChunks).Difference(SubsetReferencedChunks).Num(), 0)
```

<a id="sym-1501303"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582402::__anonb123ae582502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 346 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582402::__anonb123ae582502(const FGuid& ChunkID)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — [this]
346 Возвращает SubsetReferencedChunks.Contains(ChunkID)
```

<a id="sym-1501304"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 352 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582602()
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — [this]
353 Объявляет — TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return false; });
354 Вызывает TEST_EQUAL(SelectedChunks.Num(), 0)
```

<a id="sym-1501305"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582602::__anonb123ae582702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 353 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582602::__anonb123ae582702(const FGuid& ChunkID)
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [this]
353 Возвращает false
```

<a id="sym-1501306"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 358 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582802()
```

Лямбда AST · строки 358–362

```
357 Захват лямбды — [this]
359 Объявляет — TArray<FGuid> SelectedChunks = ChunkReferenceTracker->GetNextReferences(MAX_int32, [this](const FGuid& ChunkID) { return true; });
360 Объявляет — TSet<FGuid> SelectedChunksSet(SelectedChunks);
361 Вызывает TEST_EQUAL(SelectedChunks.Num(), SelectedChunksSet.Num())
```

<a id="sym-1501307"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582802::__anonb123ae582902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 359 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae581e02::__anonb123ae582802::__anonb123ae582902(const FGuid& ChunkID)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [this]
359 Возвращает true
```

<a id="sym-1501308"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 366 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02()
```

Лямбда AST · строки 366–427

```
365 Захват лямбды — [this]
367 Вызывает BeforeEach([this]() { MockManifest = MakeShareable(new FMockManifest()); MockManifest->FileManifests = FileManifests; MockManifest->BuildFileList = FileList; MockManifest->TaggedFileList = TSet<FString>(FileList); MockManifest->SyncInternalManifestStructures(); TSet<FString> FilesToConstruct(FileList); FilesToConstruct.Sort(TLess<FString>()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct))); })
381 Вызывает It("should return true when popping the top chunk", [this]() { FGuid TopChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; TEST_TRUE(ChunkReferenceTracker->PopReference(TopChunk)); })
387 Вызывает It("should return false when popping unknown chunk", [this]() { TEST_FALSE(ChunkReferenceTracker->PopReference(FGuid::NewGuid())); })
392 Вызывает It("should always return true for popping the chunks in order", [this]() { for (const FString& File : FileList) { for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts) { TEST_TRUE(ChunkReferenceTracker->PopReference(FileChunkPart.Guid)); } } })
403 Вызывает It("should return false for all except the top chunk", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; for (const FGuid& ChunkId : AllChunks) { if (ChunkId != FirstChunk) { TEST_FALSE(ChunkReferenceTracker->PopReference(ChunkId)); } } })
415 Вызывает It("should return true for correct pop following many incorrect pops", [this]() { FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid; for (const FGuid& ChunkId : AllChunks) { if (ChunkId != FirstChunk) { ChunkReferenceTracker->PopReference(ChunkId); } } TEST_TRUE(ChunkReferenceTracker->PopReference(FirstChunk)); })
```

<a id="sym-1501309"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 368 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582b02()
```

Лямбда AST · строки 368–379

```
367 Захват лямбды — [this]
369 Записывает в MockManifest значение MakeShareable(new FMockManifest())
370 Записывает в MockManifest->FileManifests значение FileManifests
371 Записывает в MockManifest->BuildFileList значение FileList
372 Записывает в MockManifest->TaggedFileList значение TSet<FString>(FileList)
373 Вызывает MockManifest->SyncInternalManifestStructures()
375 Объявляет — TSet<FString> FilesToConstruct(FileList);
376 Вызывает FilesToConstruct.Sort(TLess<FString>())
377 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) }))
378 Вызывает ChunkReferenceTracker.Reset(FChunkReferenceTrackerFactory::Create(ManifestSet.Get(), MoveTemp(FilesToConstruct)))
```

<a id="sym-1501310"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 382 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582c02()
```

Лямбда AST · строки 382–385

```
381 Захват лямбды — [this]
383 Объявляет — FGuid TopChunk = FileManifests[FileList[0]].ChunkParts[0].Guid;
384 Вызывает TEST_TRUE(ChunkReferenceTracker->PopReference(TopChunk))
```

<a id="sym-1501311"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 388 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582d02()
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — [this]
389 Вызывает TEST_FALSE(ChunkReferenceTracker->PopReference(FGuid::NewGuid()))
```

<a id="sym-1501312"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 393 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582e02()
```

Лямбда AST · строки 393–401

```
392 Захват лямбды — [this]
394 Перебор — for (const FString& File : FileList)
396   Перебор — for (const FChunkPart& FileChunkPart : FileManifests[File].ChunkParts)
398     Вызывает TEST_TRUE(ChunkReferenceTracker->PopReference(FileChunkPart.Guid))
```

<a id="sym-1501313"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 404 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae582f02()
```

Лямбда AST · строки 404–413

```
403 Захват лямбды — [this]
405 Объявляет — FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid;
406 Перебор — for (const FGuid& ChunkId : AllChunks)
408   Если (ChunkId != FirstChunk)
410     Вызывает TEST_FALSE(ChunkReferenceTracker->PopReference(ChunkId))
```

<a id="sym-1501314"></a>

## END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae583002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 416 · function

```
END_DEFINE_SPEC::__anonb123ae580202::__anonb123ae582a02::__anonb123ae583002()
```

Лямбда AST · строки 416–426

```
415 Захват лямбды — [this]
417 Объявляет — FGuid FirstChunk = FileManifests[FileList[0]].ChunkParts[0].Guid;
418 Перебор — for (const FGuid& ChunkId : AllChunks)
420   Если (ChunkId != FirstChunk)
422     Вызывает ChunkReferenceTracker->PopReference(ChunkId)
425 Вызывает TEST_TRUE(ChunkReferenceTracker->PopReference(FirstChunk))
```

<a id="sym-1501315"></a>

## END_DEFINE_SPEC::__anonb123ae583102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ChunkReferenceTracker.spec.cpp, строка 431 · function

```
END_DEFINE_SPEC::__anonb123ae583102()
```

Лямбда AST · строки 431–435

```
430 Захват лямбды — [this]
432 Вызывает ChunkReferenceTracker.Reset()
433 Вызывает MockManifest.Reset()
434 Вызывает ManifestSet.Reset()
```

<a id="sym-1501316"></a>

## MakeUnit

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 62 · prototype

```
void MakeUnit(TSet<FGuid> DownloadSet)
```

Комментарий исходника

```
Helper functions for specs.
```

<a id="sym-1501317"></a>

## CheckForChunkRequests

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 63 · prototype

```
TArray<FGuid> CheckForChunkRequests(TArray<FGuid> ExpectedChunks,float SecondsLimit=10.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501318"></a>

## GetAllChunks

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 64 · prototype

```
TArray<FGuid> GetAllChunks(TArray<FGuid> Chunks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501319"></a>

## PauseFor

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 65 · prototype

```
TFuture<void> PauseFor(float Seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501320"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 66 · function

```
END_DEFINE_SPEC(FCloudChunkSourceSpec)
```

Границы Ctags · строки 66–580

```
70 Объявляет — using namespace BuildPatchServices;
73 Записывает в PausePadding значение 1.1f
74 Вызывает FRollingHashConst::Init()
75 Записывает в SomeChunk значение FGuid::NewGuid()
76 Вызывает FMemory::Memcpy(SomeShaData.Hash, TEXT("At least enough data for SHA!"), FSHA1::DigestSize)
77 Вызывает InitialDownloadSet.Empty()
78 Цикл — for (int32 Idx = 0; Idx < 25; ++Idx)
80   Вызывает InitialDownloadSet.Add(FGuid::NewGuid())
82 Записывает в LargeInitialDownloadSet значение InitialDownloadSet
83 Цикл — for (int32 Idx = 0; Idx < 75; ++Idx)
85   Вызывает LargeInitialDownloadSet.Add(FGuid::NewGuid())
89 Вызывает BeforeEach([this]() { MockPlatform.Reset(new FMockPlatform()); InstallerSharedContext.Reset(new FBuildInstallerSharedContext(TEXT("CloudChunkSourceSpec"))); CloudSourceConfig.Reset(new FCloudSourceConfig({ "http://download.mydomain.com/clouddata" })); FakeChunkStore.Reset(new FFakeChunkStore()); FakeDownloadService.Reset(new FFakeDownloadService()); MockChunkReferenceTracker.Reset(new FFakeChunkReferenceTracker()); FakeChunkDataSerialization.Reset(new FFakeChunkDataSerialization()); MockMessagePump.Reset(new FMockMessagePump()); MockConnectionCount.Reset(new FMockDownloadConnectionCount()); MockInstallerError.Reset(new FFakeInstallerError()); MockCloudChunkSourceStat.Reset(new FMockCloudChunkSourceStat()); MockManifest = MakeShareable(new FMockManifest()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); for (const FGuid& Guid : InitialDownloadSet) { MockChunkReferenceTracker->ReferencedChunks.Add(Guid); MockChunkReferenceTracker->ReferenceCounts.Add(Guid, 1); MockChunkReferenceTracker->NextReferences.Add(Guid); } FirstChunk = MockChunkReferenceTracker->NextReferences[0]; FirstHeader.Guid = FirstChunk; FirstHeader.DataSizeCompressed = 128; FirstHeader.DataSizeUncompressed = 128; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->DefaultChunkHeader = FirstHeader; FakeDownloadService->ThreadLock.Unlock(); ForceConnectionCount = 8U; })
120 Вызывает xDescribe("CloudChunkSource", [this]() { Describe("Get", [this]() { Describe("when source is given no chunks to fetch upfront", [this]() { BeforeEach([this]() { MakeUnit(EmptyInitialDownloadSet); }); Describe("when a chunk is already in the store", [this]() { BeforeEach([this]() { FGuid NewId = FGuid::NewGuid(); FFakeChunkDataAccess* ChunkDataAccess = new FFakeChunkDataAccess(); ChunkDataAccess->ChunkHeader.Guid = NewId; FakeChunkStore->Store.Emplace(NewId, ChunkDataAccess); ChunkDataAccess = nullptr; }); It("should not call into download service.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); CloudChunkSource->Get(StoreKeys[0]); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 0); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); }); It("should return the chunk.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); TEST_EQUAL(CloudChunkSource->Get(StoreKeys[0]), FakeChunkStore->Store[StoreKeys[0]].Get()); }); }); Describe("when a chunk is not already in the store", [this]() { BeforeEach([this]() { FakeDownloadService->StartService(); }); It("should retrieve it using the download service.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 1); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } }); It("should deserialize using the chunk data serialization.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromMemory.Num(), 1); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxSaveToFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } }); It("should have placed it in the chunk store.", [this]() { FGuid ChunkToGet = FGuid::NewGuid(); CloudChunkSource->Get(ChunkToGet); TEST_TRUE(FakeChunkStore->Store.Contains(ChunkToGet)); }); }); }); Describe("when a chunk is always failing to download", [this]() { BeforeEach([this]() { CloudSourceConfig->MaxRetryCount = 4; CloudSourceConfig->RetryDelayTimes = { 0 }; FakeDownloadService->ThreadLock.Lock(); for (int32 Idx = 0; Idx < CloudSourceConfig->MaxRetryCount + 5; ++Idx) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FChunkHeader()); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); }); It("should return nullptr after retrying the number of times according to the config.", [this]() { TEST_NULL(CloudChunkSource->Get(FGuid::NewGuid())); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), CloudSourceConfig->MaxRetryCount + 1); }); }); }); Describe("SetPaused", [this]() { BeforeEach([this]() { CallCount = 0; PauseTime = 0.5f; CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = 1; FakeDownloadService->RequestFileFunc = [this](const FString&, const FDownloadCompleteDelegate&, const FDownloadProgressDelegate&, int32* OutRequestId) -> bool { if (++CallCount == 2) { PauseFor(PauseTime); } const int32 NewRequestId = ++FakeDownloadService->Count; if (OutRequestId) { *OutRequestId = NewRequestId; } return true; }; MakeUnit(InitialDownloadSet); FakeDownloadService->StartService(); }); xIt("should delay the download requests.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); if (Unrequested.Num() == 0) { double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < FakeDownloadService->RxRequestFile.Num(); ++Idx) { double ThisDelay = FakeDownloadService->RxRequestFile[Idx].Get<0>() - FakeDownloadService->RxRequestFile[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); } }); }); Describe("when a chunk download is corrupt", [this]() { BeforeEach([this]() { FakeChunkDataSerialization->TxLoadFromMemory.Emplace(nullptr, EChunkLoadResult::HashCheckFailed); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); }); It("should report and retry the chunk.", [this]() { TEST_NOT_NULL(CloudChunkSource->Get(FGuid::NewGuid())); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 2); TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadCorrupt.Num(), 1); }); }); Describe("when some chunk SHA is in the manifest", [this]() { BeforeEach([this]() { FChunkInfo ChunkInfo; ChunkInfo.ShaHash = SomeShaData; MockManifest->ChunkInfos.Add(SomeChunk, ChunkInfo); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); }); xIt("should inject the SHA to the downloaded chunk.", [this]() { TEST_NOT_NULL(CloudChunkSource->Get(SomeChunk)); TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 1); if (FakeChunkDataSerialization->RxInjectShaToChunkData.Num() == 1) { TEST_EQUAL(FMemory::Memcmp(SomeShaData.Hash, FakeChunkDataSerialization->RxInjectShaToChunkData[0].Get<1>().Hash, FSHA1::DigestSize), 0); } }); }); Describe("when set up with initial download list", [this]() { Describe("Abort", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); It("should halt requests and stop processing.", [this]() { CloudChunkSource->Abort(); TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array()); TEST_TRUE(Succeeded.Num() < InitialDownloadSet.Num()); }); }); Describe("when no download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Excellent download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Excellent); } }); }); Describe("when up to 1% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.0f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Good download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Good); } }); }); Describe("when up to 10% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.05f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with OK download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::OK); } }); }); Describe("when over 10% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.1f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Poor download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Poor); } }); }); Describe("when all downloads are failing", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; CloudSourceConfig->MaxRetryCount = 1; CloudSourceConfig->DisconnectedDelay = 0.0f; ForceConnectionCount = InitialDownloadSet.Num() / 3; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; Count < OneMoreChunk; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); It("should end with Disconnected download health.", [this]() { GetAllChunks(InitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Disconnected); } }); }); Describe("when config says to prefetch more than initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request all chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); }); }); Describe("when config says to prefetch equal number of chunks to initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num(); CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num(); CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request all chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); }); }); Describe("when config says to prefetch 5 of the initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = 5; CloudSourceConfig->PreFetchMaximum = 5; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request 5 chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array(), 1.0f); TEST_EQUAL(Unrequested.Num(), InitialDownloadSet.Num() - 5); }); }); Describe("when a chunk takes longer that the expected limit", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = 100; CloudSourceConfig->PreFetchMaximum = 100; CloudSourceConfig->TcpZeroWindowMinimumSeconds = 0.5f; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->TxRequestFile.Emplace(1.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should abort the chunk and retry it.", [this]() { TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array()); TEST_EQUAL(Succeeded.Num(), InitialDownloadSet.Num()); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 1); TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadAborted.Num(), 1); }); }); }); })
563 Вызывает AfterEach([this]() { FakeDownloadService->StopService(); CloudChunkSource.Reset(); CloudSourceConfig.Reset(); FakeChunkStore.Reset(); FakeDownloadService.Reset(); MockChunkReferenceTracker.Reset(); FakeChunkDataSerialization.Reset(); MockMessagePump.Reset(); MockConnectionCount.Reset(); MockInstallerError.Reset(); MockCloudChunkSourceStat.Reset(); ManifestSet.Reset(); MockManifest.Reset(); GLog->FlushThreadedLogs(); })
```

<a id="sym-1501321"></a>

## END_DEFINE_SPEC::__anoncd6ffe850102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anoncd6ffe850102()
```

Лямбда AST · строки 90–118

```
89 Захват лямбды — [this]
91 Вызывает MockPlatform.Reset(new FMockPlatform())
92 Вызывает InstallerSharedContext.Reset(new FBuildInstallerSharedContext(TEXT("CloudChunkSourceSpec")))
93 Вызывает CloudSourceConfig.Reset(new FCloudSourceConfig({ "http://download.mydomain.com/clouddata" }))
94 Вызывает FakeChunkStore.Reset(new FFakeChunkStore())
95 Вызывает FakeDownloadService.Reset(new FFakeDownloadService())
96 Вызывает MockChunkReferenceTracker.Reset(new FFakeChunkReferenceTracker())
97 Вызывает FakeChunkDataSerialization.Reset(new FFakeChunkDataSerialization())
98 Вызывает MockMessagePump.Reset(new FMockMessagePump())
99 Вызывает MockConnectionCount.Reset(new FMockDownloadConnectionCount())
100 Вызывает MockInstallerError.Reset(new FFakeInstallerError())
101 Вызывает MockCloudChunkSourceStat.Reset(new FMockCloudChunkSourceStat())
102 Записывает в MockManifest значение MakeShareable(new FMockManifest())
103 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) }))
104 Перебор — for (const FGuid& Guid : InitialDownloadSet)
106   Вызывает MockChunkReferenceTracker->ReferencedChunks.Add(Guid)
107   Вызывает MockChunkReferenceTracker->ReferenceCounts.Add(Guid, 1)
108   Вызывает MockChunkReferenceTracker->NextReferences.Add(Guid)
110 Записывает в FirstChunk значение MockChunkReferenceTracker->NextReferences[0]
111 Записывает в FirstHeader.Guid значение FirstChunk
112 Записывает в FirstHeader.DataSizeCompressed значение 128
113 Записывает в FirstHeader.DataSizeUncompressed значение 128
114 Вызывает FakeDownloadService->ThreadLock.Lock()
115 Записывает в FakeDownloadService->DefaultChunkHeader значение FirstHeader
116 Вызывает FakeDownloadService->ThreadLock.Unlock()
117 Записывает в ForceConnectionCount значение 8U
```

<a id="sym-1501322"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 121 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202()
```

Лямбда AST · строки 121–561

```
120 Захват лямбды — [this]
122 Вызывает Describe("Get", [this]() { Describe("when source is given no chunks to fetch upfront", [this]() { BeforeEach([this]() { MakeUnit(EmptyInitialDownloadSet); }); Describe("when a chunk is already in the store", [this]() { BeforeEach([this]() { FGuid NewId = FGuid::NewGuid(); FFakeChunkDataAccess* ChunkDataAccess = new FFakeChunkDataAccess(); ChunkDataAccess->ChunkHeader.Guid = NewId; FakeChunkStore->Store.Emplace(NewId, ChunkDataAccess); ChunkDataAccess = nullptr; }); It("should not call into download service.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); CloudChunkSource->Get(StoreKeys[0]); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 0); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); }); It("should return the chunk.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); TEST_EQUAL(CloudChunkSource->Get(StoreKeys[0]), FakeChunkStore->Store[StoreKeys[0]].Get()); }); }); Describe("when a chunk is not already in the store", [this]() { BeforeEach([this]() { FakeDownloadService->StartService(); }); It("should retrieve it using the download service.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 1); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } }); It("should deserialize using the chunk data serialization.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromMemory.Num(), 1); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxSaveToFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } }); It("should have placed it in the chunk store.", [this]() { FGuid ChunkToGet = FGuid::NewGuid(); CloudChunkSource->Get(ChunkToGet); TEST_TRUE(FakeChunkStore->Store.Contains(ChunkToGet)); }); }); }); Describe("when a chunk is always failing to download", [this]() { BeforeEach([this]() { CloudSourceConfig->MaxRetryCount = 4; CloudSourceConfig->RetryDelayTimes = { 0 }; FakeDownloadService->ThreadLock.Lock(); for (int32 Idx = 0; Idx < CloudSourceConfig->MaxRetryCount + 5; ++Idx) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FChunkHeader()); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); }); It("should return nullptr after retrying the number of times according to the config.", [this]() { TEST_NULL(CloudChunkSource->Get(FGuid::NewGuid())); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), CloudSourceConfig->MaxRetryCount + 1); }); }); })
226 Вызывает Describe("SetPaused", [this]() { BeforeEach([this]() { CallCount = 0; PauseTime = 0.5f; CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = 1; FakeDownloadService->RequestFileFunc = [this](const FString&, const FDownloadCompleteDelegate&, const FDownloadProgressDelegate&, int32* OutRequestId) -> bool { if (++CallCount == 2) { PauseFor(PauseTime); } const int32 NewRequestId = ++FakeDownloadService->Count; if (OutRequestId) { *OutRequestId = NewRequestId; } return true; }; MakeUnit(InitialDownloadSet); FakeDownloadService->StartService(); }); xIt("should delay the download requests.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); if (Unrequested.Num() == 0) { double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < FakeDownloadService->RxRequestFile.Num(); ++Idx) { double ThisDelay = FakeDownloadService->RxRequestFile[Idx].Get<0>() - FakeDownloadService->RxRequestFile[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); } }); })
273 Вызывает Describe("when a chunk download is corrupt", [this]() { BeforeEach([this]() { FakeChunkDataSerialization->TxLoadFromMemory.Emplace(nullptr, EChunkLoadResult::HashCheckFailed); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); }); It("should report and retry the chunk.", [this]() { TEST_NOT_NULL(CloudChunkSource->Get(FGuid::NewGuid())); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 2); TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadCorrupt.Num(), 1); }); })
290 Вызывает Describe("when some chunk SHA is in the manifest", [this]() { BeforeEach([this]() { FChunkInfo ChunkInfo; ChunkInfo.ShaHash = SomeShaData; MockManifest->ChunkInfos.Add(SomeChunk, ChunkInfo); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); }); xIt("should inject the SHA to the downloaded chunk.", [this]() { TEST_NOT_NULL(CloudChunkSource->Get(SomeChunk)); TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 1); if (FakeChunkDataSerialization->RxInjectShaToChunkData.Num() == 1) { TEST_EQUAL(FMemory::Memcmp(SomeShaData.Hash, FakeChunkDataSerialization->RxInjectShaToChunkData[0].Get<1>().Hash, FSHA1::DigestSize), 0); } }); })
312 Вызывает Describe("when set up with initial download list", [this]() { Describe("Abort", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); It("should halt requests and stop processing.", [this]() { CloudChunkSource->Abort(); TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array()); TEST_TRUE(Succeeded.Num() < InitialDownloadSet.Num()); }); }); Describe("when no download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Excellent download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Excellent); } }); }); Describe("when up to 1% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.0f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Good download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Good); } }); }); Describe("when up to 10% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.05f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with OK download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::OK); } }); }); Describe("when over 10% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.1f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Poor download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Poor); } }); }); Describe("when all downloads are failing", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; CloudSourceConfig->MaxRetryCount = 1; CloudSourceConfig->DisconnectedDelay = 0.0f; ForceConnectionCount = InitialDownloadSet.Num() / 3; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; Count < OneMoreChunk; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); It("should end with Disconnected download health.", [this]() { GetAllChunks(InitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Disconnected); } }); }); Describe("when config says to prefetch more than initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request all chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); }); }); Describe("when config says to prefetch equal number of chunks to initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num(); CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num(); CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request all chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); }); }); Describe("when config says to prefetch 5 of the initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = 5; CloudSourceConfig->PreFetchMaximum = 5; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request 5 chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array(), 1.0f); TEST_EQUAL(Unrequested.Num(), InitialDownloadSet.Num() - 5); }); }); Describe("when a chunk takes longer that the expected limit", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = 100; CloudSourceConfig->PreFetchMaximum = 100; CloudSourceConfig->TcpZeroWindowMinimumSeconds = 0.5f; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->TxRequestFile.Emplace(1.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should abort the chunk and retry it.", [this]() { TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array()); TEST_EQUAL(Succeeded.Num(), InitialDownloadSet.Num()); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 1); TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadAborted.Num(), 1); }); }); })
```

<a id="sym-1501323"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 123 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302()
```

Лямбда AST · строки 123–225

```
122 Захват лямбды — [this]
124 Вызывает Describe("when source is given no chunks to fetch upfront", [this]() { BeforeEach([this]() { MakeUnit(EmptyInitialDownloadSet); }); Describe("when a chunk is already in the store", [this]() { BeforeEach([this]() { FGuid NewId = FGuid::NewGuid(); FFakeChunkDataAccess* ChunkDataAccess = new FFakeChunkDataAccess(); ChunkDataAccess->ChunkHeader.Guid = NewId; FakeChunkStore->Store.Emplace(NewId, ChunkDataAccess); ChunkDataAccess = nullptr; }); It("should not call into download service.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); CloudChunkSource->Get(StoreKeys[0]); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 0); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); }); It("should return the chunk.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); TEST_EQUAL(CloudChunkSource->Get(StoreKeys[0]), FakeChunkStore->Store[StoreKeys[0]].Get()); }); }); Describe("when a chunk is not already in the store", [this]() { BeforeEach([this]() { FakeDownloadService->StartService(); }); It("should retrieve it using the download service.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 1); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } }); It("should deserialize using the chunk data serialization.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromMemory.Num(), 1); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxSaveToFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } }); It("should have placed it in the chunk store.", [this]() { FGuid ChunkToGet = FGuid::NewGuid(); CloudChunkSource->Get(ChunkToGet); TEST_TRUE(FakeChunkStore->Store.Contains(ChunkToGet)); }); }); })
203 Вызывает Describe("when a chunk is always failing to download", [this]() { BeforeEach([this]() { CloudSourceConfig->MaxRetryCount = 4; CloudSourceConfig->RetryDelayTimes = { 0 }; FakeDownloadService->ThreadLock.Lock(); for (int32 Idx = 0; Idx < CloudSourceConfig->MaxRetryCount + 5; ++Idx) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FChunkHeader()); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); }); It("should return nullptr after retrying the number of times according to the config.", [this]() { TEST_NULL(CloudChunkSource->Get(FGuid::NewGuid())); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), CloudSourceConfig->MaxRetryCount + 1); }); })
```

<a id="sym-1501324"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402()
```

Лямбда AST · строки 125–201

```
124 Захват лямбды — [this]
126 Вызывает BeforeEach([this]() { MakeUnit(EmptyInitialDownloadSet); })
131 Вызывает Describe("when a chunk is already in the store", [this]() { BeforeEach([this]() { FGuid NewId = FGuid::NewGuid(); FFakeChunkDataAccess* ChunkDataAccess = new FFakeChunkDataAccess(); ChunkDataAccess->ChunkHeader.Guid = NewId; FakeChunkStore->Store.Emplace(NewId, ChunkDataAccess); ChunkDataAccess = nullptr; }); It("should not call into download service.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); CloudChunkSource->Get(StoreKeys[0]); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 0); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); }); It("should return the chunk.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); TEST_EQUAL(CloudChunkSource->Get(StoreKeys[0]), FakeChunkStore->Store[StoreKeys[0]].Get()); }); })
159 Вызывает Describe("when a chunk is not already in the store", [this]() { BeforeEach([this]() { FakeDownloadService->StartService(); }); It("should retrieve it using the download service.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 1); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } }); It("should deserialize using the chunk data serialization.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromMemory.Num(), 1); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxSaveToFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } }); It("should have placed it in the chunk store.", [this]() { FGuid ChunkToGet = FGuid::NewGuid(); CloudChunkSource->Get(ChunkToGet); TEST_TRUE(FakeChunkStore->Store.Contains(ChunkToGet)); }); })
```

<a id="sym-1501325"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 127 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850502()
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [this]
128 Вызывает MakeUnit(EmptyInitialDownloadSet)
```

<a id="sym-1501326"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 132 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850602()
```

Лямбда AST · строки 132–157

```
131 Захват лямбды — [this]
133 Вызывает BeforeEach([this]() { FGuid NewId = FGuid::NewGuid(); FFakeChunkDataAccess* ChunkDataAccess = new FFakeChunkDataAccess(); ChunkDataAccess->ChunkHeader.Guid = NewId; FakeChunkStore->Store.Emplace(NewId, ChunkDataAccess); ChunkDataAccess = nullptr; })
142 Вызывает It("should not call into download service.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); CloudChunkSource->Get(StoreKeys[0]); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 0); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); })
151 Вызывает It("should return the chunk.", [this]() { TArray<FGuid> StoreKeys; FakeChunkStore->Store.GetKeys(StoreKeys); TEST_EQUAL(CloudChunkSource->Get(StoreKeys[0]), FakeChunkStore->Store[StoreKeys[0]].Get()); })
```

<a id="sym-1501327"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850602::__anoncd6ffe850702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 134 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850602::__anoncd6ffe850702()
```

Лямбда AST · строки 134–140

```
133 Захват лямбды — [this]
135 Объявляет — FGuid NewId = FGuid::NewGuid();
136 Объявляет — FFakeChunkDataAccess* ChunkDataAccess = new FFakeChunkDataAccess();
137 Записывает в ChunkDataAccess->ChunkHeader.Guid значение NewId
138 Вызывает FakeChunkStore->Store.Emplace(NewId, ChunkDataAccess)
139 Записывает в ChunkDataAccess значение nullptr
```

<a id="sym-1501328"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850602::__anoncd6ffe850802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 143 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850602::__anoncd6ffe850802()
```

Лямбда AST · строки 143–149

```
142 Захват лямбды — [this]
144 Объявляет — TArray<FGuid> StoreKeys;
145 Вызывает FakeChunkStore->Store.GetKeys(StoreKeys)
146 Вызывает CloudChunkSource->Get(StoreKeys[0])
147 Вызывает TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 0)
148 Вызывает TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0)
```

<a id="sym-1501329"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850602::__anoncd6ffe850902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 152 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850602::__anoncd6ffe850902()
```

Лямбда AST · строки 152–156

```
151 Захват лямбды — [this]
153 Объявляет — TArray<FGuid> StoreKeys;
154 Вызывает FakeChunkStore->Store.GetKeys(StoreKeys)
155 Вызывает TEST_EQUAL(CloudChunkSource->Get(StoreKeys[0]), FakeChunkStore->Store[StoreKeys[0]].Get())
```

<a id="sym-1501330"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 160 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02()
```

Лямбда AST · строки 160–200

```
159 Захват лямбды — [this]
161 Вызывает BeforeEach([this]() { FakeDownloadService->StartService(); })
166 Вызывает It("should retrieve it using the download service.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 1); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } })
179 Вызывает It("should deserialize using the chunk data serialization.", [this]() { IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromMemory.Num(), 1); TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxSaveToFile.Num(), 0); TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 0); TEST_NOT_NULL(ChunkDataAccess); if (ChunkDataAccess != nullptr) { FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess); TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk); } })
194 Вызывает It("should have placed it in the chunk store.", [this]() { FGuid ChunkToGet = FGuid::NewGuid(); CloudChunkSource->Get(ChunkToGet); TEST_TRUE(FakeChunkStore->Store.Contains(ChunkToGet)); })
```

<a id="sym-1501331"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02::__anoncd6ffe850b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 162 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02::__anoncd6ffe850b02()
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [this]
163 Вызывает FakeDownloadService->StartService()
```

<a id="sym-1501332"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02::__anoncd6ffe850c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02::__anoncd6ffe850c02()
```

Лямбда AST · строки 167–177

```
166 Захват лямбды — [this]
168 Объявляет — IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk);
169 Вызывает TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 1)
170 Вызывает TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 0)
171 Вызывает TEST_NOT_NULL(ChunkDataAccess)
172 Если (ChunkDataAccess != nullptr)
174   Объявляет — FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess);
175   Вызывает TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk)
```

<a id="sym-1501333"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02::__anoncd6ffe850d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 180 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02::__anoncd6ffe850d02()
```

Лямбда AST · строки 180–192

```
179 Захват лямбды — [this]
181 Объявляет — IChunkDataAccess* ChunkDataAccess = CloudChunkSource->Get(FirstChunk);
182 Вызывает TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromMemory.Num(), 1)
183 Вызывает TEST_EQUAL(FakeChunkDataSerialization->RxLoadFromFile.Num(), 0)
184 Вызывает TEST_EQUAL(FakeChunkDataSerialization->RxSaveToFile.Num(), 0)
185 Вызывает TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 0)
186 Вызывает TEST_NOT_NULL(ChunkDataAccess)
187 Если (ChunkDataAccess != nullptr)
189   Объявляет — FFakeChunkDataAccess* MockChunkDataAccess = static_cast<FFakeChunkDataAccess*>(ChunkDataAccess);
190   Вызывает TEST_EQUAL(MockChunkDataAccess->ChunkHeader.Guid, FirstChunk)
```

<a id="sym-1501334"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02::__anoncd6ffe850e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 195 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850402::__anoncd6ffe850a02::__anoncd6ffe850e02()
```

Лямбда AST · строки 195–199

```
194 Захват лямбды — [this]
196 Объявляет — FGuid ChunkToGet = FGuid::NewGuid();
197 Вызывает CloudChunkSource->Get(ChunkToGet)
198 Вызывает TEST_TRUE(FakeChunkStore->Store.Contains(ChunkToGet))
```

<a id="sym-1501335"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 204 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850f02()
```

Лямбда AST · строки 204–224

```
203 Захват лямбды — [this]
205 Вызывает BeforeEach([this]() { CloudSourceConfig->MaxRetryCount = 4; CloudSourceConfig->RetryDelayTimes = { 0 }; FakeDownloadService->ThreadLock.Lock(); for (int32 Idx = 0; Idx < CloudSourceConfig->MaxRetryCount + 5; ++Idx) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FChunkHeader()); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); })
219 Вызывает It("should return nullptr after retrying the number of times according to the config.", [this]() { TEST_NULL(CloudChunkSource->Get(FGuid::NewGuid())); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), CloudSourceConfig->MaxRetryCount + 1); })
```

<a id="sym-1501336"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850f02::__anoncd6ffe851002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 206 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850f02::__anoncd6ffe851002()
```

Лямбда AST · строки 206–217

```
205 Захват лямбды — [this]
207 Записывает в CloudSourceConfig->MaxRetryCount значение 4
208 Записывает в CloudSourceConfig->RetryDelayTimes значение { 0 }
209 Вызывает FakeDownloadService->ThreadLock.Lock()
210 Цикл — for (int32 Idx = 0; Idx < CloudSourceConfig->MaxRetryCount + 5; ++Idx)
212   Вызывает FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FChunkHeader())
214 Вызывает FakeDownloadService->ThreadLock.Unlock()
215 Вызывает FakeDownloadService->StartService()
216 Вызывает MakeUnit(EmptyInitialDownloadSet)
```

<a id="sym-1501337"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850f02::__anoncd6ffe851102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 220 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe850302::__anoncd6ffe850f02::__anoncd6ffe851102()
```

Лямбда AST · строки 220–223

```
219 Захват лямбды — [this]
221 Вызывает TEST_NULL(CloudChunkSource->Get(FGuid::NewGuid()))
222 Вызывает TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), CloudSourceConfig->MaxRetryCount + 1)
```

<a id="sym-1501338"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 227 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851202()
```

Лямбда AST · строки 227–271

```
226 Захват лямбды — [this]
228 Вызывает BeforeEach([this]() { CallCount = 0; PauseTime = 0.5f; CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = 1; FakeDownloadService->RequestFileFunc = [this](const FString&, const FDownloadCompleteDelegate&, const FDownloadProgressDelegate&, int32* OutRequestId) -> bool { if (++CallCount == 2) { PauseFor(PauseTime); } const int32 NewRequestId = ++FakeDownloadService->Count; if (OutRequestId) { *OutRequestId = NewRequestId; } return true; }; MakeUnit(InitialDownloadSet); FakeDownloadService->StartService(); })
253 Вызывает xIt("should delay the download requests.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); if (Unrequested.Num() == 0) { double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < FakeDownloadService->RxRequestFile.Num(); ++Idx) { double ThisDelay = FakeDownloadService->RxRequestFile[Idx].Get<0>() - FakeDownloadService->RxRequestFile[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); } })
```

<a id="sym-1501339"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851202::__anoncd6ffe851302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 229 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851202::__anoncd6ffe851302()
```

Лямбда AST · строки 229–251

```
228 Захват лямбды — [this]
230 Записывает в CallCount значение 0
231 Записывает в PauseTime значение 0.5f
232 Записывает в CloudSourceConfig->PreFetchMinimum значение InitialDownloadSet.Num() + 1
233 Записывает в CloudSourceConfig->PreFetchMaximum значение InitialDownloadSet.Num() + 1
234 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
235 Записывает в ForceConnectionCount значение 1
236 Записывает в FakeDownloadService->RequestFileFunc значение [this](const FString&, const FDownloadCompleteDelegate&, const FDownloadProgressDelegate&, int32* OutRequestId) -> bool { if (++CallCount == 2) { PauseFor(PauseTime); } const int32 NewRequestId = ++FakeDownloadService->Count; if (OutRequestId) { *OutRequestId = NewRequestId; } return true; }
249 Вызывает MakeUnit(InitialDownloadSet)
250 Вызывает FakeDownloadService->StartService()
```

<a id="sym-1501340"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851202::__anoncd6ffe851302::__anoncd6ffe851402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 237 · function

```
bool END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851202::__anoncd6ffe851302::__anoncd6ffe851402(const FString&, const FDownloadCompleteDelegate&, const FDownloadProgressDelegate&, int32* OutRequestId)
```

Лямбда AST · строки 237–248

```
236 Захват лямбды — [this]
238 Если (++CallCount == 2)
240   Вызывает PauseFor(PauseTime)
242 Объявляет — const int32 NewRequestId = ++FakeDownloadService->Count;
243 Если (OutRequestId)
245   Записывает в *OutRequestId значение NewRequestId
247 Возвращает true
```

<a id="sym-1501341"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851202::__anoncd6ffe851502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 254 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851202::__anoncd6ffe851502()
```

Лямбда AST · строки 254–270

```
253 Захват лямбды — [this]
255 Объявляет — TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array());
256 Вызывает TEST_EQUAL(Unrequested.Num(), 0)
257 Если (Unrequested.Num() == 0)
259   Объявляет — double LongestDelay = 0.0f;
260   Цикл — for (int32 Idx = 1; Idx < FakeDownloadService->RxRequestFile.Num(); ++Idx)
262     Объявляет — double ThisDelay = FakeDownloadService->RxRequestFile[Idx].Get<0>() - FakeDownloadService->RxRequestFile[Idx - 1].Get<0>();
263     Если (ThisDelay > LongestDelay)
265       Записывает в LongestDelay значение ThisDelay
268   Вызывает TEST_TRUE(LongestDelay >= PauseTime)
```

<a id="sym-1501342"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 274 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851602()
```

Лямбда AST · строки 274–288

```
273 Захват лямбды — [this]
275 Вызывает BeforeEach([this]() { FakeChunkDataSerialization->TxLoadFromMemory.Emplace(nullptr, EChunkLoadResult::HashCheckFailed); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); })
282 Вызывает It("should report and retry the chunk.", [this]() { TEST_NOT_NULL(CloudChunkSource->Get(FGuid::NewGuid())); TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 2); TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadCorrupt.Num(), 1); })
```

<a id="sym-1501343"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851602::__anoncd6ffe851702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 276 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851602::__anoncd6ffe851702()
```

Лямбда AST · строки 276–280

```
275 Захват лямбды — [this]
277 Вызывает FakeChunkDataSerialization->TxLoadFromMemory.Emplace(nullptr, EChunkLoadResult::HashCheckFailed)
278 Вызывает FakeDownloadService->StartService()
279 Вызывает MakeUnit(EmptyInitialDownloadSet)
```

<a id="sym-1501344"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851602::__anoncd6ffe851802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 283 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851602::__anoncd6ffe851802()
```

Лямбда AST · строки 283–287

```
282 Захват лямбды — [this]
284 Вызывает TEST_NOT_NULL(CloudChunkSource->Get(FGuid::NewGuid()))
285 Вызывает TEST_EQUAL(FakeDownloadService->RxRequestFile.Num(), 2)
286 Вызывает TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadCorrupt.Num(), 1)
```

<a id="sym-1501345"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 291 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851902()
```

Лямбда AST · строки 291–310

```
290 Захват лямбды — [this]
292 Вызывает BeforeEach([this]() { FChunkInfo ChunkInfo; ChunkInfo.ShaHash = SomeShaData; MockManifest->ChunkInfos.Add(SomeChunk, ChunkInfo); FakeDownloadService->StartService(); MakeUnit(EmptyInitialDownloadSet); })
301 Вызывает xIt("should inject the SHA to the downloaded chunk.", [this]() { TEST_NOT_NULL(CloudChunkSource->Get(SomeChunk)); TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 1); if (FakeChunkDataSerialization->RxInjectShaToChunkData.Num() == 1) { TEST_EQUAL(FMemory::Memcmp(SomeShaData.Hash, FakeChunkDataSerialization->RxInjectShaToChunkData[0].Get<1>().Hash, FSHA1::DigestSize), 0); } })
```

<a id="sym-1501346"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851902::__anoncd6ffe851a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 293 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851902::__anoncd6ffe851a02()
```

Лямбда AST · строки 293–299

```
292 Захват лямбды — [this]
294 Объявляет — FChunkInfo ChunkInfo;
295 Записывает в ChunkInfo.ShaHash значение SomeShaData
296 Вызывает MockManifest->ChunkInfos.Add(SomeChunk, ChunkInfo)
297 Вызывает FakeDownloadService->StartService()
298 Вызывает MakeUnit(EmptyInitialDownloadSet)
```

<a id="sym-1501347"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851902::__anoncd6ffe851b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 302 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851902::__anoncd6ffe851b02()
```

Лямбда AST · строки 302–309

```
301 Захват лямбды — [this]
303 Вызывает TEST_NOT_NULL(CloudChunkSource->Get(SomeChunk))
304 Вызывает TEST_EQUAL(FakeChunkDataSerialization->RxInjectShaToChunkData.Num(), 1)
305 Если (FakeChunkDataSerialization->RxInjectShaToChunkData.Num() == 1)
307   Вызывает TEST_EQUAL(FMemory::Memcmp(SomeShaData.Hash, FakeChunkDataSerialization->RxInjectShaToChunkData[0].Get<1>().Hash, FSHA1::DigestSize), 0)
```

<a id="sym-1501348"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 313 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02()
```

Лямбда AST · строки 313–560

```
312 Захват лямбды — [this]
314 Вызывает Describe("Abort", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); It("should halt requests and stop processing.", [this]() { CloudChunkSource->Abort(); TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array()); TEST_TRUE(Succeeded.Num() < InitialDownloadSet.Num()); }); })
338 Вызывает Describe("when no download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Excellent download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Excellent); } }); })
361 Вызывает Describe("when up to 1% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.0f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Good download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Good); } }); })
391 Вызывает Describe("when up to 10% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.05f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with OK download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::OK); } }); })
421 Вызывает Describe("when over 10% download failures are occurring", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.1f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); }); It("should end with Poor download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Poor); } }); })
451 Вызывает Describe("when all downloads are failing", [this]() { BeforeEach([this]() { const int32 OneMoreChunk = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; CloudSourceConfig->MaxRetryCount = 1; CloudSourceConfig->DisconnectedDelay = 0.0f; ForceConnectionCount = InitialDownloadSet.Num() / 3; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; Count < OneMoreChunk; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); It("should end with Disconnected download health.", [this]() { GetAllChunks(InitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Disconnected); } }); })
483 Вызывает Describe("when config says to prefetch more than initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request all chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); }); })
501 Вызывает Describe("when config says to prefetch equal number of chunks to initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num(); CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num(); CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request all chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); }); })
519 Вызывает Describe("when config says to prefetch 5 of the initial list", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = 5; CloudSourceConfig->PreFetchMaximum = 5; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should automatically request 5 chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array(), 1.0f); TEST_EQUAL(Unrequested.Num(), InitialDownloadSet.Num() - 5); }); })
537 Вызывает Describe("when a chunk takes longer that the expected limit", [this]() { BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = 100; CloudSourceConfig->PreFetchMaximum = 100; CloudSourceConfig->TcpZeroWindowMinimumSeconds = 0.5f; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->TxRequestFile.Emplace(1.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); }); xIt("should abort the chunk and retry it.", [this]() { TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array()); TEST_EQUAL(Succeeded.Num(), InitialDownloadSet.Num()); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 1); TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadAborted.Num(), 1); }); })
```

<a id="sym-1501349"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe851d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 315 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe851d02()
```

Лямбда AST · строки 315–336

```
314 Захват лямбды — [this]
316 Вызывает BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); })
330 Вызывает It("should halt requests and stop processing.", [this]() { CloudChunkSource->Abort(); TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array()); TEST_TRUE(Succeeded.Num() < InitialDownloadSet.Num()); })
```

<a id="sym-1501350"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe851d02::__anoncd6ffe851e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 317 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe851d02::__anoncd6ffe851e02()
```

Лямбда AST · строки 317–328

```
316 Захват лямбды — [this]
318 Записывает в CloudSourceConfig->PreFetchMinimum значение InitialDownloadSet.Num() + 1
319 Записывает в CloudSourceConfig->PreFetchMaximum значение InitialDownloadSet.Num() + 1
320 Вызывает FakeDownloadService->ThreadLock.Lock()
321 Вызывает FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader)
322 Вызывает FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader)
323 Вызывает FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader)
324 Вызывает FakeDownloadService->TxRequestFile.Emplace(10.0f, true, EHttpResponseCodes::Ok, FirstHeader)
325 Вызывает FakeDownloadService->ThreadLock.Unlock()
326 Вызывает FakeDownloadService->StartService()
327 Вызывает MakeUnit(InitialDownloadSet)
```

<a id="sym-1501351"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe851d02::__anoncd6ffe851f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 331 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe851d02::__anoncd6ffe851f02()
```

Лямбда AST · строки 331–335

```
330 Захват лямбды — [this]
332 Вызывает CloudChunkSource->Abort()
333 Объявляет — TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array());
334 Вызывает TEST_TRUE(Succeeded.Num() < InitialDownloadSet.Num())
```

<a id="sym-1501352"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 339 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852002()
```

Лямбда AST · строки 339–360

```
338 Захват лямбды — [this]
340 Вызывает BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); })
351 Вызывает It("should end with Excellent download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Excellent); } })
```

<a id="sym-1501353"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852002::__anoncd6ffe852102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 341 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852002::__anoncd6ffe852102()
```

Лямбда AST · строки 341–349

```
340 Захват лямбды — [this]
342 Объявляет — const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1;
343 Записывает в CloudSourceConfig->PreFetchMinimum значение OneMoreChunk
344 Записывает в CloudSourceConfig->PreFetchMaximum значение OneMoreChunk
345 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
346 Записывает в ForceConnectionCount значение OneMoreChunk
347 Вызывает FakeDownloadService->StartService()
348 Вызывает MakeUnit(LargeInitialDownloadSet)
```

<a id="sym-1501354"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852002::__anoncd6ffe852202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 352 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852002::__anoncd6ffe852202()
```

Лямбда AST · строки 352–359

```
351 Захват лямбды — [this]
353 Вызывает GetAllChunks(LargeInitialDownloadSet.Array())
354 Вызывает TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
355 Если (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
357   Вызывает TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Excellent)
```

<a id="sym-1501355"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 362 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852302()
```

Лямбда AST · строки 362–389

```
361 Захват лямбды — [this]
363 Вызывает BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.0f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); })
380 Вызывает It("should end with Good download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Good); } })
```

<a id="sym-1501356"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852302::__anoncd6ffe852402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 364 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852302::__anoncd6ffe852402()
```

Лямбда AST · строки 364–378

```
363 Захват лямбды — [this]
365 Объявляет — const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1;
366 Записывает в CloudSourceConfig->PreFetchMinimum значение OneMoreChunk
367 Записывает в CloudSourceConfig->PreFetchMaximum значение OneMoreChunk
368 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
369 Записывает в ForceConnectionCount значение OneMoreChunk
370 Вызывает FakeDownloadService->ThreadLock.Lock()
371 Цикл — for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.0f; ++Count)
373   Вызывает FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader)
375 Вызывает FakeDownloadService->ThreadLock.Unlock()
376 Вызывает FakeDownloadService->StartService()
377 Вызывает MakeUnit(LargeInitialDownloadSet)
```

<a id="sym-1501357"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852302::__anoncd6ffe852502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 381 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852302::__anoncd6ffe852502()
```

Лямбда AST · строки 381–388

```
380 Захват лямбды — [this]
382 Вызывает GetAllChunks(LargeInitialDownloadSet.Array())
383 Вызывает TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
384 Если (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
386   Вызывает TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Good)
```

<a id="sym-1501358"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 392 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852602()
```

Лямбда AST · строки 392–419

```
391 Захват лямбды — [this]
393 Вызывает BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.05f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); })
410 Вызывает It("should end with OK download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::OK); } })
```

<a id="sym-1501359"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852602::__anoncd6ffe852702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 394 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852602::__anoncd6ffe852702()
```

Лямбда AST · строки 394–408

```
393 Захват лямбды — [this]
395 Объявляет — const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1;
396 Записывает в CloudSourceConfig->PreFetchMinimum значение OneMoreChunk
397 Записывает в CloudSourceConfig->PreFetchMaximum значение OneMoreChunk
398 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
399 Записывает в ForceConnectionCount значение OneMoreChunk
400 Вызывает FakeDownloadService->ThreadLock.Lock()
401 Цикл — for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.05f; ++Count)
403   Вызывает FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader)
405 Вызывает FakeDownloadService->ThreadLock.Unlock()
406 Вызывает FakeDownloadService->StartService()
407 Вызывает MakeUnit(LargeInitialDownloadSet)
```

<a id="sym-1501360"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852602::__anoncd6ffe852802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 411 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852602::__anoncd6ffe852802()
```

Лямбда AST · строки 411–418

```
410 Захват лямбды — [this]
412 Вызывает GetAllChunks(LargeInitialDownloadSet.Array())
413 Вызывает TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
414 Если (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
416   Вызывает TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::OK)
```

<a id="sym-1501361"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 422 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852902()
```

Лямбда AST · строки 422–449

```
421 Захват лямбды — [this]
423 Вызывает BeforeEach([this]() { const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; ForceConnectionCount = OneMoreChunk; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.1f; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(LargeInitialDownloadSet); })
440 Вызывает It("should end with Poor download health.", [this]() { GetAllChunks(LargeInitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Poor); } })
```

<a id="sym-1501362"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852902::__anoncd6ffe852a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 424 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852902::__anoncd6ffe852a02()
```

Лямбда AST · строки 424–438

```
423 Захват лямбды — [this]
425 Объявляет — const int32 OneMoreChunk = LargeInitialDownloadSet.Num() + 1;
426 Записывает в CloudSourceConfig->PreFetchMinimum значение OneMoreChunk
427 Записывает в CloudSourceConfig->PreFetchMaximum значение OneMoreChunk
428 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
429 Записывает в ForceConnectionCount значение OneMoreChunk
430 Вызывает FakeDownloadService->ThreadLock.Lock()
431 Цикл — for (int32 Count = 0; (float(Count) / float(Count + LargeInitialDownloadSet.Num())) <= 0.1f; ++Count)
433   Вызывает FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader)
435 Вызывает FakeDownloadService->ThreadLock.Unlock()
436 Вызывает FakeDownloadService->StartService()
437 Вызывает MakeUnit(LargeInitialDownloadSet)
```

<a id="sym-1501363"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852902::__anoncd6ffe852b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 441 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852902::__anoncd6ffe852b02()
```

Лямбда AST · строки 441–448

```
440 Захват лямбды — [this]
442 Вызывает GetAllChunks(LargeInitialDownloadSet.Array())
443 Вызывает TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
444 Если (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
446   Вызывает TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Poor)
```

<a id="sym-1501364"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 452 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852c02()
```

Лямбда AST · строки 452–481

```
451 Захват лямбды — [this]
453 Вызывает BeforeEach([this]() { const int32 OneMoreChunk = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMinimum = OneMoreChunk; CloudSourceConfig->PreFetchMaximum = OneMoreChunk; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; CloudSourceConfig->MaxRetryCount = 1; CloudSourceConfig->DisconnectedDelay = 0.0f; ForceConnectionCount = InitialDownloadSet.Num() / 3; FakeDownloadService->ThreadLock.Lock(); for (int32 Count = 0; Count < OneMoreChunk; ++Count) { FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader); } FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); })
472 Вызывает It("should end with Disconnected download health.", [this]() { GetAllChunks(InitialDownloadSet.Array()); TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0); if (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0) { TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Disconnected); } })
```

<a id="sym-1501365"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852c02::__anoncd6ffe852d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 454 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852c02::__anoncd6ffe852d02()
```

Лямбда AST · строки 454–470

```
453 Захват лямбды — [this]
455 Объявляет — const int32 OneMoreChunk = InitialDownloadSet.Num() + 1;
456 Записывает в CloudSourceConfig->PreFetchMinimum значение OneMoreChunk
457 Записывает в CloudSourceConfig->PreFetchMaximum значение OneMoreChunk
458 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
459 Записывает в CloudSourceConfig->MaxRetryCount значение 1
460 Записывает в CloudSourceConfig->DisconnectedDelay значение 0.0f
461 Записывает в ForceConnectionCount значение InitialDownloadSet.Num() / 3
462 Вызывает FakeDownloadService->ThreadLock.Lock()
463 Цикл — for (int32 Count = 0; Count < OneMoreChunk; ++Count)
465   Вызывает FakeDownloadService->TxRequestFile.Emplace(0.0f, false, EHttpResponseCodes::Unknown, FirstHeader)
467 Вызывает FakeDownloadService->ThreadLock.Unlock()
468 Вызывает FakeDownloadService->StartService()
469 Вызывает MakeUnit(InitialDownloadSet)
```

<a id="sym-1501366"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852c02::__anoncd6ffe852e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 473 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852c02::__anoncd6ffe852e02()
```

Лямбда AST · строки 473–480

```
472 Захват лямбды — [this]
474 Вызывает GetAllChunks(InitialDownloadSet.Array())
475 Вызывает TEST_TRUE(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
476 Если (MockCloudChunkSourceStat->RxDownloadHealthUpdated.Num() > 0)
478   Вызывает TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadHealthUpdated.Last().Get<1>(), EBuildPatchDownloadHealth::Disconnected)
```

<a id="sym-1501367"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 484 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852f02()
```

Лямбда AST · строки 484–499

```
483 Захват лямбды — [this]
485 Вызывает BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num() + 1; CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num() + 1; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); })
494 Вызывает xIt("should automatically request all chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); })
```

<a id="sym-1501368"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852f02::__anoncd6ffe853002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 486 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852f02::__anoncd6ffe853002()
```

Лямбда AST · строки 486–492

```
485 Захват лямбды — [this]
487 Записывает в CloudSourceConfig->PreFetchMinimum значение InitialDownloadSet.Num() + 1
488 Записывает в CloudSourceConfig->PreFetchMaximum значение InitialDownloadSet.Num() + 1
489 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
490 Вызывает FakeDownloadService->StartService()
491 Вызывает MakeUnit(InitialDownloadSet)
```

<a id="sym-1501369"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852f02::__anoncd6ffe853102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 495 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe852f02::__anoncd6ffe853102()
```

Лямбда AST · строки 495–498

```
494 Захват лямбды — [this]
496 Объявляет — TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array());
497 Вызывает TEST_EQUAL(Unrequested.Num(), 0)
```

<a id="sym-1501370"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 502 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853202()
```

Лямбда AST · строки 502–517

```
501 Захват лямбды — [this]
503 Вызывает BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = InitialDownloadSet.Num(); CloudSourceConfig->PreFetchMaximum = InitialDownloadSet.Num(); CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); })
512 Вызывает xIt("should automatically request all chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array()); TEST_EQUAL(Unrequested.Num(), 0); })
```

<a id="sym-1501371"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853202::__anoncd6ffe853302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 504 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853202::__anoncd6ffe853302()
```

Лямбда AST · строки 504–510

```
503 Захват лямбды — [this]
505 Записывает в CloudSourceConfig->PreFetchMinimum значение InitialDownloadSet.Num()
506 Записывает в CloudSourceConfig->PreFetchMaximum значение InitialDownloadSet.Num()
507 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
508 Вызывает FakeDownloadService->StartService()
509 Вызывает MakeUnit(InitialDownloadSet)
```

<a id="sym-1501372"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853202::__anoncd6ffe853402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 513 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853202::__anoncd6ffe853402()
```

Лямбда AST · строки 513–516

```
512 Захват лямбды — [this]
514 Объявляет — TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array());
515 Вызывает TEST_EQUAL(Unrequested.Num(), 0)
```

<a id="sym-1501373"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 520 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853502()
```

Лямбда AST · строки 520–535

```
519 Захват лямбды — [this]
521 Вызывает BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = 5; CloudSourceConfig->PreFetchMaximum = 5; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); })
530 Вызывает xIt("should automatically request 5 chunks.", [this]() { TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array(), 1.0f); TEST_EQUAL(Unrequested.Num(), InitialDownloadSet.Num() - 5); })
```

<a id="sym-1501374"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853502::__anoncd6ffe853602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 522 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853502::__anoncd6ffe853602()
```

Лямбда AST · строки 522–528

```
521 Захват лямбды — [this]
523 Записывает в CloudSourceConfig->PreFetchMinimum значение 5
524 Записывает в CloudSourceConfig->PreFetchMaximum значение 5
525 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
526 Вызывает FakeDownloadService->StartService()
527 Вызывает MakeUnit(InitialDownloadSet)
```

<a id="sym-1501375"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853502::__anoncd6ffe853702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 531 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853502::__anoncd6ffe853702()
```

Лямбда AST · строки 531–534

```
530 Захват лямбды — [this]
532 Объявляет — TArray<FGuid> Unrequested = CheckForChunkRequests(InitialDownloadSet.Array(), 1.0f);
533 Вызывает TEST_EQUAL(Unrequested.Num(), InitialDownloadSet.Num() - 5)
```

<a id="sym-1501376"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 538 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853802()
```

Лямбда AST · строки 538–559

```
537 Захват лямбды — [this]
539 Вызывает BeforeEach([this]() { CloudSourceConfig->PreFetchMinimum = 100; CloudSourceConfig->PreFetchMaximum = 100; CloudSourceConfig->TcpZeroWindowMinimumSeconds = 0.5f; CloudSourceConfig->bBeginDownloadsOnFirstGet = false; FakeDownloadService->ThreadLock.Lock(); FakeDownloadService->TxRequestFile.Emplace(1.0f, true, EHttpResponseCodes::Ok, FirstHeader); FakeDownloadService->ThreadLock.Unlock(); FakeDownloadService->StartService(); MakeUnit(InitialDownloadSet); })
552 Вызывает xIt("should abort the chunk and retry it.", [this]() { TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array()); TEST_EQUAL(Succeeded.Num(), InitialDownloadSet.Num()); TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 1); TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadAborted.Num(), 1); })
```

<a id="sym-1501377"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853802::__anoncd6ffe853902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 540 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853802::__anoncd6ffe853902()
```

Лямбда AST · строки 540–550

```
539 Захват лямбды — [this]
541 Записывает в CloudSourceConfig->PreFetchMinimum значение 100
542 Записывает в CloudSourceConfig->PreFetchMaximum значение 100
543 Записывает в CloudSourceConfig->TcpZeroWindowMinimumSeconds значение 0.5f
544 Записывает в CloudSourceConfig->bBeginDownloadsOnFirstGet значение false
545 Вызывает FakeDownloadService->ThreadLock.Lock()
546 Вызывает FakeDownloadService->TxRequestFile.Emplace(1.0f, true, EHttpResponseCodes::Ok, FirstHeader)
547 Вызывает FakeDownloadService->ThreadLock.Unlock()
548 Вызывает FakeDownloadService->StartService()
549 Вызывает MakeUnit(InitialDownloadSet)
```

<a id="sym-1501378"></a>

## END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853802::__anoncd6ffe853a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 553 · function

```
END_DEFINE_SPEC::__anoncd6ffe850202::__anoncd6ffe851c02::__anoncd6ffe853802::__anoncd6ffe853a02()
```

Лямбда AST · строки 553–558

```
552 Захват лямбды — [this]
554 Объявляет — TArray<FGuid> Succeeded = GetAllChunks(InitialDownloadSet.Array());
555 Вызывает TEST_EQUAL(Succeeded.Num(), InitialDownloadSet.Num())
556 Вызывает TEST_EQUAL(FakeDownloadService->RxRequestCancel.Num(), 1)
557 Вызывает TEST_EQUAL(MockCloudChunkSourceStat->RxDownloadAborted.Num(), 1)
```

<a id="sym-1501379"></a>

## END_DEFINE_SPEC::__anoncd6ffe853b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 564 · function

```
END_DEFINE_SPEC::__anoncd6ffe853b02()
```

Лямбда AST · строки 564–579

```
563 Захват лямбды — [this]
565 Вызывает FakeDownloadService->StopService()
566 Вызывает CloudChunkSource.Reset()
567 Вызывает CloudSourceConfig.Reset()
568 Вызывает FakeChunkStore.Reset()
569 Вызывает FakeDownloadService.Reset()
570 Вызывает MockChunkReferenceTracker.Reset()
571 Вызывает FakeChunkDataSerialization.Reset()
572 Вызывает MockMessagePump.Reset()
573 Вызывает MockConnectionCount.Reset()
574 Вызывает MockInstallerError.Reset()
575 Вызывает MockCloudChunkSourceStat.Reset()
576 Вызывает ManifestSet.Reset()
577 Вызывает MockManifest.Reset()
578 Вызывает GLog->FlushThreadedLogs()
```

<a id="sym-1501380"></a>

## FCloudChunkSourceSpec::MakeUnit

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 582 · function

```
void FCloudChunkSourceSpec::MakeUnit(TSet<FGuid> DownloadSet)
```

AST · строки 582–598

```
584 Вызывает MockConnectionCount.Reset(new BuildPatchServices::FMockDownloadConnectionCount(ForceConnectionCount))
585 Вызывает CloudChunkSource.Reset(BuildPatchServices::FCloudChunkSourceFactory::Create( *CloudSourceConfig.Get(), MockPlatform.Get(), FakeChunkStore.Get(), FakeDownloadService.Get(), MockChunkReferenceTracker.Get(), FakeChunkDataSerialization.Get(), MockMessagePump.Get(), MockInstallerError.Get(), MockConnectionCount.Get(), MockCloudChunkSourceStat.Get(), ManifestSet.Get(), DownloadSet))
```

<a id="sym-1501381"></a>

## FCloudChunkSourceSpec::CheckForChunkRequests

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 600 · function

```
TArray<FGuid> FCloudChunkSourceSpec::CheckForChunkRequests(TArray<FGuid> ExpectedChunks,float SecondsLimit)
```

AST · строки 600–626

```
602 Объявляет — const double TimeStarted = BuildPatchServices::FStatsCollector::GetSeconds();
603 Объявляет — bool bWaiting = true;
604 Цикл с условием — while (bWaiting)
606   Объявляет — TArray<BuildPatchServices::FMockDownloadService::FRequestFile> CopyCalls;
607   Вызывает FakeDownloadService->ThreadLock.Lock()
608   Записывает в CopyCalls значение FakeDownloadService->RxRequestFile
609   Вызывает FakeDownloadService->ThreadLock.Unlock()
610   Вызывает ExpectedChunks.RemoveAll([&CopyCalls](const FGuid& Element) { for (const BuildPatchServices::FMockDownloadService::FRequestFile& RequestFile : CopyCalls) { if (RequestFile.Get<2>().Contains(Element.ToString())) { return true; } } return false; })
621   Объявляет — const double TimeWaiting = BuildPatchServices::FStatsCollector::GetSeconds() - TimeStarted;
622   Записывает в bWaiting значение ExpectedChunks.Num() > 0 && TimeWaiting < SecondsLimit
623   Вызывает FPlatformProcess::Sleep(0)
625 Возвращает ExpectedChunks
```

<a id="sym-1501382"></a>

## FCloudChunkSourceSpec::CheckForChunkRequests::__anoncd6ffe853c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 611 · function

```
FCloudChunkSourceSpec::CheckForChunkRequests::__anoncd6ffe853c02(const FGuid& Element)
```

Лямбда AST · строки 611–620

```
610 Захват лямбды — [&CopyCalls]
612 Перебор — for (const BuildPatchServices::FMockDownloadService::FRequestFile& RequestFile : CopyCalls)
614   Если (RequestFile.Get<2>().Contains(Element.ToString()))
616     Возвращает true
619 Возвращает false
```

<a id="sym-1501383"></a>

## FCloudChunkSourceSpec::GetAllChunks

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 628 · function

```
TArray<FGuid> FCloudChunkSourceSpec::GetAllChunks(TArray<FGuid> Chunks)
```

AST · строки 628–639

```
630 Объявляет — TArray<FGuid> Successes;
631 Перебор — for (const FGuid& Chunk : Chunks)
633   Если (CloudChunkSource->Get(Chunk) != nullptr)
635     Вызывает Successes.Add(Chunk)
638 Возвращает Successes
```

<a id="sym-1501384"></a>

## FCloudChunkSourceSpec::PauseFor

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 641 · function

```
TFuture<void> FCloudChunkSourceSpec::PauseFor(float Seconds)
```

AST · строки 641–655

```
643 Обновляет Seconds операцией *= с PausePadding
644 Объявляет — double PauseAt = BuildPatchServices::FStatsCollector::GetSeconds();
645 Вызывает CloudChunkSource->SetPaused(true)
646 Объявляет — TFunction<void()> Task = [this, PauseAt, Seconds]() { while ((BuildPatchServices::FStatsCollector::GetSeconds() - PauseAt) < Seconds) { FPlatformProcess::Sleep(0.01f); } CloudChunkSource->SetPaused(false); };
654 Возвращает Async(EAsyncExecution::Thread, MoveTemp(Task))
```

<a id="sym-1501385"></a>

## FCloudChunkSourceSpec::PauseFor::__anoncd6ffe853d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/CloudChunkSource.spec.cpp, строка 647 · function

```
FCloudChunkSourceSpec::PauseFor::__anoncd6ffe853d02()
```

Лямбда AST · строки 647–653

```
646 Захват лямбды — [this, PauseAt, Seconds]
648 Цикл с условием — while ((BuildPatchServices::FStatsCollector::GetSeconds() - PauseAt) < Seconds)
650   Вызывает FPlatformProcess::Sleep(0.01f)
652 Вызывает CloudChunkSource->SetPaused(false)
```

<a id="sym-1501386"></a>

## DoTick

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 34 · prototype

```
void DoTick()
```

Комментарий исходника

```
Ticker helpers.
```

<a id="sym-1501387"></a>

## DoTicksUntilCreated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 35 · prototype

```
bool DoTicksUntilCreated(float Seconds=5.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501388"></a>

## DoTicksUntilComplete

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 36 · prototype

```
bool DoTicksUntilComplete(float Seconds=5.0,int32 CompleteCount=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501389"></a>

## DoTicksUntil

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 37 · prototype

```
bool DoTicksUntil(float Seconds,const TFunction<bool ()> & pred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501390"></a>

## RxCreateFileReaderNum

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 38 · prototype

```
int RxCreateFileReaderNum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1501391"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 40 · function

```
END_DEFINE_SPEC(FDownloadServiceSpec)
```

Границы Ctags · строки 40–269

```
44 Объявляет — using namespace BuildPatchServices;
47 Вызывает FRollingHashConst::Init()
48 Вызывает DownloadProgress.BindLambda([this](int32 RequestId, int32 BytesSoFar) { RxDownloadProgress.Emplace(FStatsCollector::GetSeconds(), RequestId, BytesSoFar); })
52 Вызывает DownloadComplete.BindLambda([this](int32 RequestId, const FDownloadRef& Download) { RxDownloadComplete.Emplace(FStatsCollector::GetSeconds(), RequestId, Download); })
56 Записывает в HttpFileUrl значение TEXT("http://download.tests.com/file.dat")
57 Записывает в HttpsFileUrl значение TEXT("https://download.tests.com/file.dat")
58 Записывает в NetworkFileUrl значение TEXT("\\\\somenetwork\\somefolder\\file.dat")
61 Вызывает BeforeEach([this]() { Ticker.Reset(); FakeHttpModule = MakeShared<FFakeHttpManager>(Ticker); MockFileSystem = MakeShared<FMockFileSystem>(); MockDownloadServiceStat = MakeShared<FMockDownloadServiceStat>(); MockInstallerAnalytics = MakeShared<FMockInstallerAnalytics>(); DownloadService.Reset(FDownloadServiceFactory::Create( FakeHttpModule, MockFileSystem, MockDownloadServiceStat, MockInstallerAnalytics)); })
75 Вызывает xDescribe("DownloadService", [this]() { Describe("RequestFile", [this]() { Describe("when given a FileUri starting with http", [this]() { It("should use the http module to process the request.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); }); }); Describe("when given a FileUri starting with https", [this]() { It("should use the http module to process the request.", [this]() { DownloadService->RequestFile(HttpsFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); }); }); Describe("when given a FileUri not starting with http", [this]() { xIt("should use the file manager to process the request.", [this]() { DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 1); }); }); Describe("when the http request results in success", [this]() { BeforeEach([this]() { FakeHttpModule->DataServed.Add(HttpFileUrl, {1,2,3,4,5,6,7,8,9,10}); }); It("should provide an IDownload with access to success status.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_TRUE(Download->ResponseSuccessful()); TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok); TEST_EQUAL(Download->GetData(), FakeHttpModule->DataServed[HttpFileUrl]); } }); }); Describe("when the file request results in success", [this]() { BeforeEach([this]() { MockFileSystem->ReadFile = {1,2,3,4,5,6,7,8,9,10}; }); xIt("should provide an IDownload with access to success status.", [this]() { DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_TRUE(Download->ResponseSuccessful()); TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok); TEST_EQUAL(Download->GetData(), MockFileSystem->ReadFile); } }); }); }); Describe("RequestCancel", [this]() { Describe("when a file request was made", [this]() { BeforeEach([this]() { MockFileSystem->ReadFile.AddUninitialized(1024 * 1024 * 50); DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId); }); It("should cancel if it was not started yet.", [this]() { DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); xIt("should cancel if it had already started.", [this]() { TEST_TRUE(DoTicksUntilCreated()); DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); }); Describe("when a HTTP request was made", [this]() { BeforeEach([this]() { FakeHttpModule->DataServed.FindOrAdd(HttpFileUrl).AddUninitialized(1024*1024*50); DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId); }); It("should cancel if it was not started yet.", [this]() { DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); It("should cancel if it had already started.", [this]() { TEST_TRUE(DoTicksUntilCreated()); DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); }); }); Describe("Destructor", [this]() { Describe("when there are currently active http requests", [this]() { It("should cancel the request.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilCreated()); DownloadService.Reset(); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); }); }); })
259 Вызывает AfterEach([this]() { DownloadService.Reset(); RxDownloadProgress.Reset(); RxDownloadComplete.Reset(); FakeHttpModule.Reset(); MockFileSystem.Reset(); MockDownloadServiceStat.Reset(); MockInstallerAnalytics.Reset(); })
```

<a id="sym-1501392"></a>

## END_DEFINE_SPEC::__anonae71084d0102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anonae71084d0102(int32 RequestId, int32 BytesSoFar)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Вызывает RxDownloadProgress.Emplace(FStatsCollector::GetSeconds(), RequestId, BytesSoFar)
```

<a id="sym-1501393"></a>

## END_DEFINE_SPEC::__anonae71084d0202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anonae71084d0202(int32 RequestId, const FDownloadRef& Download)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Вызывает RxDownloadComplete.Emplace(FStatsCollector::GetSeconds(), RequestId, Download)
```

<a id="sym-1501394"></a>

## END_DEFINE_SPEC::__anonae71084d0302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 62 · function

```
END_DEFINE_SPEC::__anonae71084d0302()
```

Лямбда AST · строки 62–73

```
61 Захват лямбды — [this]
63 Вызывает Ticker.Reset()
64 Записывает в FakeHttpModule значение MakeShared<FFakeHttpManager>(Ticker)
65 Записывает в MockFileSystem значение MakeShared<FMockFileSystem>()
66 Записывает в MockDownloadServiceStat значение MakeShared<FMockDownloadServiceStat>()
67 Записывает в MockInstallerAnalytics значение MakeShared<FMockInstallerAnalytics>()
68 Вызывает DownloadService.Reset(FDownloadServiceFactory::Create( FakeHttpModule, MockFileSystem, MockDownloadServiceStat, MockInstallerAnalytics))
```

<a id="sym-1501395"></a>

## END_DEFINE_SPEC::__anonae71084d0402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 76 · function

```
END_DEFINE_SPEC::__anonae71084d0402()
```

Лямбда AST · строки 76–257

```
75 Захват лямбды — [this]
77 Вызывает Describe("RequestFile", [this]() { Describe("when given a FileUri starting with http", [this]() { It("should use the http module to process the request.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); }); }); Describe("when given a FileUri starting with https", [this]() { It("should use the http module to process the request.", [this]() { DownloadService->RequestFile(HttpsFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); }); }); Describe("when given a FileUri not starting with http", [this]() { xIt("should use the file manager to process the request.", [this]() { DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 1); }); }); Describe("when the http request results in success", [this]() { BeforeEach([this]() { FakeHttpModule->DataServed.Add(HttpFileUrl, {1,2,3,4,5,6,7,8,9,10}); }); It("should provide an IDownload with access to success status.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_TRUE(Download->ResponseSuccessful()); TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok); TEST_EQUAL(Download->GetData(), FakeHttpModule->DataServed[HttpFileUrl]); } }); }); Describe("when the file request results in success", [this]() { BeforeEach([this]() { MockFileSystem->ReadFile = {1,2,3,4,5,6,7,8,9,10}; }); xIt("should provide an IDownload with access to success status.", [this]() { DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_TRUE(Download->ResponseSuccessful()); TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok); TEST_EQUAL(Download->GetData(), MockFileSystem->ReadFile); } }); }); })
158 Вызывает Describe("RequestCancel", [this]() { Describe("when a file request was made", [this]() { BeforeEach([this]() { MockFileSystem->ReadFile.AddUninitialized(1024 * 1024 * 50); DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId); }); It("should cancel if it was not started yet.", [this]() { DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); xIt("should cancel if it had already started.", [this]() { TEST_TRUE(DoTicksUntilCreated()); DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); }); Describe("when a HTTP request was made", [this]() { BeforeEach([this]() { FakeHttpModule->DataServed.FindOrAdd(HttpFileUrl).AddUninitialized(1024*1024*50); DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId); }); It("should cancel if it was not started yet.", [this]() { DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); It("should cancel if it had already started.", [this]() { TEST_TRUE(DoTicksUntilCreated()); DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); }); })
236 Вызывает Describe("Destructor", [this]() { Describe("when there are currently active http requests", [this]() { It("should cancel the request.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilCreated()); DownloadService.Reset(); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); }); })
```

<a id="sym-1501396"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 78 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502()
```

Лямбда AST · строки 78–156

```
77 Захват лямбды — [this]
79 Вызывает Describe("when given a FileUri starting with http", [this]() { It("should use the http module to process the request.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); }); })
90 Вызывает Describe("when given a FileUri starting with https", [this]() { It("should use the http module to process the request.", [this]() { DownloadService->RequestFile(HttpsFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); }); })
101 Вызывает Describe("when given a FileUri not starting with http", [this]() { xIt("should use the file manager to process the request.", [this]() { DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 1); }); })
113 Вызывает Describe("when the http request results in success", [this]() { BeforeEach([this]() { FakeHttpModule->DataServed.Add(HttpFileUrl, {1,2,3,4,5,6,7,8,9,10}); }); It("should provide an IDownload with access to success status.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_TRUE(Download->ResponseSuccessful()); TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok); TEST_EQUAL(Download->GetData(), FakeHttpModule->DataServed[HttpFileUrl]); } }); })
135 Вызывает Describe("when the file request results in success", [this]() { BeforeEach([this]() { MockFileSystem->ReadFile = {1,2,3,4,5,6,7,8,9,10}; }); xIt("should provide an IDownload with access to success status.", [this]() { DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_TRUE(Download->ResponseSuccessful()); TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok); TEST_EQUAL(Download->GetData(), MockFileSystem->ReadFile); } }); })
```

<a id="sym-1501397"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 80 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0602()
```

Лямбда AST · строки 80–88

```
79 Захват лямбды — [this]
81 Вызывает It("should use the http module to process the request.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); })
```

<a id="sym-1501398"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0602::__anonae71084d0702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0602::__anonae71084d0702()
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [this]
83 Вызывает DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress)
84 Вызывает TEST_TRUE(DoTicksUntilComplete())
85 Вызывает TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1)
86 Вызывает TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0)
```

<a id="sym-1501399"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 91 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0802()
```

Лямбда AST · строки 91–99

```
90 Захват лямбды — [this]
92 Вызывает It("should use the http module to process the request.", [this]() { DownloadService->RequestFile(HttpsFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); })
```

<a id="sym-1501400"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0802::__anonae71084d0902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 93 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0802::__anonae71084d0902()
```

Лямбда AST · строки 93–98

```
92 Захват лямбды — [this]
94 Вызывает DownloadService->RequestFile(HttpsFileUrl, DownloadComplete, DownloadProgress)
95 Вызывает TEST_TRUE(DoTicksUntilComplete())
96 Вызывает TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1)
97 Вызывает TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0)
```

<a id="sym-1501401"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 102 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0a02()
```

Лямбда AST · строки 102–111

```
101 Захват лямбды — [this]
103 Вызывает xIt("should use the file manager to process the request.", [this]() { DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 1); })
```

<a id="sym-1501402"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0a02::__anonae71084d0b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 104 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0a02::__anonae71084d0b02()
```

Лямбда AST · строки 104–110

```
103 Захват лямбды — [this]
105 Вызывает DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress)
106 Вызывает TEST_TRUE(DoTicksUntilComplete())
107 Вызывает TEST_TRUE(DoTicksUntilComplete())
108 Вызывает TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0)
109 Вызывает TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 1)
```

<a id="sym-1501403"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0c02()
```

Лямбда AST · строки 114–133

```
113 Захват лямбды — [this]
115 Вызывает BeforeEach([this]() { FakeHttpModule->DataServed.Add(HttpFileUrl, {1,2,3,4,5,6,7,8,9,10}); })
120 Вызывает It("should provide an IDownload with access to success status.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_TRUE(Download->ResponseSuccessful()); TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok); TEST_EQUAL(Download->GetData(), FakeHttpModule->DataServed[HttpFileUrl]); } })
```

<a id="sym-1501404"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0c02::__anonae71084d0d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 116 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0c02::__anonae71084d0d02()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this]
117 Вызывает FakeHttpModule->DataServed.Add(HttpFileUrl, {1,2,3,4,5,6,7,8,9,10})
```

<a id="sym-1501405"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0c02::__anonae71084d0e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 121 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0c02::__anonae71084d0e02()
```

Лямбда AST · строки 121–132

```
120 Захват лямбды — [this]
122 Вызывает DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress)
123 Вызывает TEST_TRUE(DoTicksUntilComplete())
124 Вызывает TEST_EQUAL(RxDownloadComplete.Num(), 1)
125 Если (RxDownloadComplete.Num() == 1)
127   Объявляет — const FDownloadRef& Download = RxDownloadComplete[0].Get<2>();
128   Вызывает TEST_TRUE(Download->ResponseSuccessful())
129   Вызывает TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok)
130   Вызывает TEST_EQUAL(Download->GetData(), FakeHttpModule->DataServed[HttpFileUrl])
```

<a id="sym-1501406"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 136 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0f02()
```

Лямбда AST · строки 136–155

```
135 Захват лямбды — [this]
137 Вызывает BeforeEach([this]() { MockFileSystem->ReadFile = {1,2,3,4,5,6,7,8,9,10}; })
142 Вызывает xIt("should provide an IDownload with access to success status.", [this]() { DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_TRUE(Download->ResponseSuccessful()); TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok); TEST_EQUAL(Download->GetData(), MockFileSystem->ReadFile); } })
```

<a id="sym-1501407"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0f02::__anonae71084d1002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 138 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0f02::__anonae71084d1002()
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [this]
139 Записывает в MockFileSystem->ReadFile значение {1,2,3,4,5,6,7,8,9,10}
```

<a id="sym-1501408"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0f02::__anonae71084d1102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 143 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d0502::__anonae71084d0f02::__anonae71084d1102()
```

Лямбда AST · строки 143–154

```
142 Захват лямбды — [this]
144 Вызывает DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress)
145 Вызывает TEST_TRUE(DoTicksUntilComplete())
146 Вызывает TEST_EQUAL(RxDownloadComplete.Num(), 1)
147 Если (RxDownloadComplete.Num() == 1)
149   Объявляет — const FDownloadRef& Download = RxDownloadComplete[0].Get<2>();
150   Вызывает TEST_TRUE(Download->ResponseSuccessful())
151   Вызывает TEST_EQUAL(Download->GetResponseCode(), EHttpResponseCodes::Ok)
152   Вызывает TEST_EQUAL(Download->GetData(), MockFileSystem->ReadFile)
```

<a id="sym-1501409"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 159 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202()
```

Лямбда AST · строки 159–234

```
158 Захват лямбды — [this]
160 Вызывает Describe("when a file request was made", [this]() { BeforeEach([this]() { MockFileSystem->ReadFile.AddUninitialized(1024 * 1024 * 50); DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId); }); It("should cancel if it was not started yet.", [this]() { DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); xIt("should cancel if it had already started.", [this]() { TEST_TRUE(DoTicksUntilCreated()); DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); })
197 Вызывает Describe("when a HTTP request was made", [this]() { BeforeEach([this]() { FakeHttpModule->DataServed.FindOrAdd(HttpFileUrl).AddUninitialized(1024*1024*50); DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId); }); It("should cancel if it was not started yet.", [this]() { DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); It("should cancel if it had already started.", [this]() { TEST_TRUE(DoTicksUntilCreated()); DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); })
```

<a id="sym-1501410"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 161 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1302()
```

Лямбда AST · строки 161–195

```
160 Захват лямбды — [this]
162 Вызывает BeforeEach([this]() { MockFileSystem->ReadFile.AddUninitialized(1024 * 1024 * 50); DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId); })
168 Вызывает It("should cancel if it was not started yet.", [this]() { DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } })
182 Вызывает xIt("should cancel if it had already started.", [this]() { TEST_TRUE(DoTicksUntilCreated()); DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } })
```

<a id="sym-1501411"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1302::__anonae71084d1402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 163 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1302::__anonae71084d1402()
```

Лямбда AST · строки 163–166

```
162 Захват лямбды — [this]
164 Вызывает MockFileSystem->ReadFile.AddUninitialized(1024 * 1024 * 50)
165 Вызывает DownloadService->RequestFile(NetworkFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId)
```

<a id="sym-1501412"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1302::__anonae71084d1502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 169 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1302::__anonae71084d1502()
```

Лямбда AST · строки 169–180

```
168 Захват лямбды — [this]
170 Вызывает DownloadService->RequestCancel(MadeRequestId)
171 Вызывает TEST_TRUE(DoTicksUntilComplete())
172 Вызывает TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0)
173 Вызывает TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0)
174 Вызывает TEST_EQUAL(RxDownloadComplete.Num(), 1)
175 Если (RxDownloadComplete.Num() == 1)
177   Объявляет — const FDownloadRef& Download = RxDownloadComplete[0].Get<2>();
178   Вызывает TEST_FALSE(Download->ResponseSuccessful())
```

<a id="sym-1501413"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1302::__anonae71084d1602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 183 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1302::__anonae71084d1602()
```

Лямбда AST · строки 183–194

```
182 Захват лямбды — [this]
184 Вызывает TEST_TRUE(DoTicksUntilCreated())
185 Вызывает DownloadService->RequestCancel(MadeRequestId)
186 Вызывает TEST_TRUE(DoTicksUntilComplete())
187 Вызывает TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0)
188 Вызывает TEST_EQUAL(RxDownloadComplete.Num(), 1)
189 Если (RxDownloadComplete.Num() == 1)
191   Объявляет — const FDownloadRef& Download = RxDownloadComplete[0].Get<2>();
192   Вызывает TEST_FALSE(Download->ResponseSuccessful())
```

<a id="sym-1501414"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 198 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1702()
```

Лямбда AST · строки 198–233

```
197 Захват лямбды — [this]
199 Вызывает BeforeEach([this]() { FakeHttpModule->DataServed.FindOrAdd(HttpFileUrl).AddUninitialized(1024*1024*50); DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId); })
205 Вызывает It("should cancel if it was not started yet.", [this]() { DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } })
219 Вызывает It("should cancel if it had already started.", [this]() { TEST_TRUE(DoTicksUntilCreated()); DownloadService->RequestCancel(MadeRequestId); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } })
```

<a id="sym-1501415"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1702::__anonae71084d1802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 200 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1702::__anonae71084d1802()
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — [this]
201 Вызывает FakeHttpModule->DataServed.FindOrAdd(HttpFileUrl).AddUninitialized(1024*1024*50)
202 Вызывает DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress, &MadeRequestId)
```

<a id="sym-1501416"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1702::__anonae71084d1902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 206 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1702::__anonae71084d1902()
```

Лямбда AST · строки 206–217

```
205 Захват лямбды — [this]
207 Вызывает DownloadService->RequestCancel(MadeRequestId)
208 Вызывает TEST_TRUE(DoTicksUntilComplete())
209 Вызывает TEST_EQUAL(FakeHttpModule->RxCreateRequest, 0)
210 Вызывает TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0)
211 Вызывает TEST_EQUAL(RxDownloadComplete.Num(), 1)
212 Если (RxDownloadComplete.Num() == 1)
214   Объявляет — const FDownloadRef& Download = RxDownloadComplete[0].Get<2>();
215   Вызывает TEST_FALSE(Download->ResponseSuccessful())
```

<a id="sym-1501417"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1702::__anonae71084d1a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 220 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1202::__anonae71084d1702::__anonae71084d1a02()
```

Лямбда AST · строки 220–232

```
219 Захват лямбды — [this]
221 Вызывает TEST_TRUE(DoTicksUntilCreated())
222 Вызывает DownloadService->RequestCancel(MadeRequestId)
223 Вызывает TEST_TRUE(DoTicksUntilComplete())
224 Вызывает TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1)
225 Вызывает TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0)
226 Вызывает TEST_EQUAL(RxDownloadComplete.Num(), 1)
227 Если (RxDownloadComplete.Num() == 1)
229   Объявляет — const FDownloadRef& Download = RxDownloadComplete[0].Get<2>();
230   Вызывает TEST_FALSE(Download->ResponseSuccessful())
```

<a id="sym-1501418"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 237 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1b02()
```

Лямбда AST · строки 237–256

```
236 Захват лямбды — [this]
238 Вызывает Describe("when there are currently active http requests", [this]() { It("should cancel the request.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilCreated()); DownloadService.Reset(); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } }); })
```

<a id="sym-1501419"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1b02::__anonae71084d1c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 239 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1b02::__anonae71084d1c02()
```

Лямбда AST · строки 239–255

```
238 Захват лямбды — [this]
240 Вызывает It("should cancel the request.", [this]() { DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress); TEST_TRUE(DoTicksUntilCreated()); DownloadService.Reset(); TEST_TRUE(DoTicksUntilComplete()); TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1); TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0); TEST_EQUAL(RxDownloadComplete.Num(), 1); if (RxDownloadComplete.Num() == 1) { const FDownloadRef& Download = RxDownloadComplete[0].Get<2>(); TEST_FALSE(Download->ResponseSuccessful()); } })
```

<a id="sym-1501420"></a>

## END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1b02::__anonae71084d1c02::__anonae71084d1d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 241 · function

```
END_DEFINE_SPEC::__anonae71084d0402::__anonae71084d1b02::__anonae71084d1c02::__anonae71084d1d02()
```

Лямбда AST · строки 241–254

```
240 Захват лямбды — [this]
242 Вызывает DownloadService->RequestFile(HttpFileUrl, DownloadComplete, DownloadProgress)
243 Вызывает TEST_TRUE(DoTicksUntilCreated())
244 Вызывает DownloadService.Reset()
245 Вызывает TEST_TRUE(DoTicksUntilComplete())
246 Вызывает TEST_EQUAL(FakeHttpModule->RxCreateRequest, 1)
247 Вызывает TEST_EQUAL(MockFileSystem->RxCreateFileReader.Num(), 0)
248 Вызывает TEST_EQUAL(RxDownloadComplete.Num(), 1)
249 Если (RxDownloadComplete.Num() == 1)
251   Объявляет — const FDownloadRef& Download = RxDownloadComplete[0].Get<2>();
252   Вызывает TEST_FALSE(Download->ResponseSuccessful())
```

<a id="sym-1501421"></a>

## END_DEFINE_SPEC::__anonae71084d1e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 260 · function

```
END_DEFINE_SPEC::__anonae71084d1e02()
```

Лямбда AST · строки 260–268

```
259 Захват лямбды — [this]
261 Вызывает DownloadService.Reset()
262 Вызывает RxDownloadProgress.Reset()
263 Вызывает RxDownloadComplete.Reset()
264 Вызывает FakeHttpModule.Reset()
265 Вызывает MockFileSystem.Reset()
266 Вызывает MockDownloadServiceStat.Reset()
267 Вызывает MockInstallerAnalytics.Reset()
```

<a id="sym-1501422"></a>

## FDownloadServiceSpec::DoTick

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 271 · function

```
void FDownloadServiceSpec::DoTick()
```

Передаёт управление Ticker.Tick с аргументами 0.1f. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает Ticker.Tick(0.1f)
```

<a id="sym-1501423"></a>

## FDownloadServiceSpec::DoTicksUntilComplete

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 276 · function

```
bool FDownloadServiceSpec::DoTicksUntilComplete(float Seconds,int32 CompleteCount)
```

AST · строки 276–279

```
278 Возвращает DoTicksUntil(Seconds, [this, CompleteCount]() {return RxDownloadComplete.Num() == CompleteCount; })
```

<a id="sym-1501424"></a>

## FDownloadServiceSpec::DoTicksUntilComplete::__anonae71084d1f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 278 · function

```
FDownloadServiceSpec::DoTicksUntilComplete::__anonae71084d1f02()
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [this, CompleteCount]
278 Возвращает RxDownloadComplete.Num() == CompleteCount
```

<a id="sym-1501425"></a>

## FDownloadServiceSpec::DoTicksUntil

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 281 · function

```
bool FDownloadServiceSpec::DoTicksUntil(float Seconds,const TFunction<bool ()> & pred)
```

AST · строки 281–295

```
283 Объявляет — FDateTime Start = FDateTime::UtcNow();
284 Тело цикла — do
286   Если (pred())
288     Возвращает true
290   Вызывает DoTick()
291   Вызывает FPlatformProcess::Sleep(.005f)
284 Условие продолжения — ((FDateTime::UtcNow() - Start) < FTimespan::FromSeconds(Seconds))
294 Возвращает pred()
```

<a id="sym-1501426"></a>

## FDownloadServiceSpec::DoTicksUntilCreated

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 297 · function

```
bool FDownloadServiceSpec::DoTicksUntilCreated(float Seconds)
```

AST · строки 297–300

```
299 Возвращает DoTicksUntil(Seconds, [this]() { return FakeHttpModule->RxCreateRequest == 1 || RxCreateFileReaderNum() == 1; })
```

<a id="sym-1501427"></a>

## FDownloadServiceSpec::DoTicksUntilCreated::__anonae71084d2002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 299 · function

```
FDownloadServiceSpec::DoTicksUntilCreated::__anonae71084d2002()
```

Лямбда AST · строки 299–299

```
299 Захват лямбды — [this]
299 Возвращает FakeHttpModule->RxCreateRequest == 1 || RxCreateFileReaderNum() == 1
```

<a id="sym-1501428"></a>

## FDownloadServiceSpec::RxCreateFileReaderNum

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/DownloadService.spec.cpp, строка 302 · function

```
int FDownloadServiceSpec::RxCreateFileReaderNum() const
```

AST · строки 302–306

```
304 Объявляет — FScopeLock Lock(&MockFileSystem->ThreadLock);
305 Возвращает MockFileSystem->RxCreateFileReader.Num()
```

<a id="sym-1501429"></a>

## MakeUnit

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 40 · prototype

```
void MakeUnit()
```

Комментарий исходника

```
Test helpers.
```

<a id="sym-1501430"></a>

## PauseFor

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 41 · prototype

```
TFuture<void> PauseFor(float Seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501431"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 42 · function

```
END_DEFINE_SPEC(FFileAttributionSpec)
```

Границы Ctags · строки 42–322

```
46 Объявляет — using namespace BuildPatchServices;
49 Записывает в InstallDirectory значение TEXT("InstallDir/")
50 Записывает в StagedFileDirectory значение TEXT("StagedFileDir/")
51 Вызывает ExeFiles.Add(NewFiles[NewFiles.Add(TEXT("New/Exe"))])
52 Вызывает ReadOnlyFiles.Add(NewFiles[NewFiles.Add(TEXT("New/ReadOnly"))])
53 Вызывает CompressedFiles.Add(NewFiles[NewFiles.Add(TEXT("New/Compressed"))])
54 Вызывает ExeFiles.Add(ChangedFiles[ChangedFiles.Add(TEXT("Changed/Exe"))])
55 Вызывает ReadOnlyFiles.Add(ChangedFiles[ChangedFiles.Add(TEXT("Changed/ReadOnly"))])
56 Вызывает CompressedFiles.Add(ChangedFiles[ChangedFiles.Add(TEXT("Changed/Compressed"))])
57 Вызывает ExeFiles.Add(SameFiles[SameFiles.Add(TEXT("Same/Exe"))])
58 Вызывает ReadOnlyFiles.Add(SameFiles[SameFiles.Add(TEXT("Same/ReadOnly"))])
59 Вызывает CompressedFiles.Add(SameFiles[SameFiles.Add(TEXT("Same/Compressed"))])
60 Записывает в TouchedFiles значение NewFiles.Union(ChangedFiles)
61 Записывает в AllFiles значение NewFiles.Union(ChangedFiles).Union(SameFiles)
62 Записывает в MissingFile значение TEXT("MissingFile.dat")
65 Вызывает BeforeEach([this]() { MockFileSystem.Reset(new FMockFileSystem()); MockBuildProgress.Reset(new FMockBuildPatchProgress()); MakeUnit(); })
72 Вызывает Describe("FileAttribution", [this]() { Describe("Construction", [this]() { It("should initialize progress to 0.", [this]() { TEST_EQUAL(MockBuildProgress->RxSetStateProgress.Num(), 1); if (MockBuildProgress->RxSetStateProgress.Num() == 1) { TEST_EQUAL(MockBuildProgress->RxSetStateProgress[0].Get<1>(), EBuildPatchState::SettingAttributes); TEST_EQUAL(MockBuildProgress->RxSetStateProgress[0].Get<2>(), 0.0f); } }); }); Describe("ApplyAttributes", [this]() { Describe("when some files were staged only", [this]() { BeforeEach([this]() { for (const FString& File : NewFiles) { MockFileSystem->FileSizes.Add(StagedFileDirectory / File, 64); MockFileSystem->FileAttributes.Add(StagedFileDirectory / File, EAttributeFlags::Exists); } }); xIt("should select staged files instead of installed files if they exist.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> StagedFiles; for (const FString& File : NewFiles) { StagedFiles.Add(StagedFileDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } // TODO: fix this the correct way auto StagedFileTest = AppliedFiles.Intersect(StagedFiles); TEST_TRUE(StagedFileTest.Num() == 1); //TEST_EQUAL(StagedFileTest, StagedFiles); }); }); Describe("when a file is known missing", [this]() { BeforeEach([this]() { FFileManifest FileManifest; FileManifest.Filename = MissingFile; MockFileSystem->FileSizes.Add(StagedFileDirectory / MissingFile, INDEX_NONE); MockFileSystem->FileAttributes.Add(StagedFileDirectory / MissingFile, EAttributeFlags::None); MockFileSystem->FileSizes.Add(InstallDirectory / MissingFile, INDEX_NONE); MockFileSystem->FileAttributes.Add(InstallDirectory / MissingFile, EAttributeFlags::None); MockNewManifest->BuildFileList.Add(MissingFile); MockNewManifest->FileManifests.Add(MissingFile, FileManifest); }); It("should skip making calls to set attributes on that file.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_FALSE(AppliedFiles.Contains(StagedFileDirectory / MissingFile)); TEST_FALSE(AppliedFiles.Contains(InstallDirectory / MissingFile)); }); }); xDescribe("when called with bForce set to false", [this]() { xIt("should apply compressed attributes to new or changed compressed files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedCompressedFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(CompressedFiles)) { NewOrChangedCompressedFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedCompressedFiles)); }); xIt("should apply readonly attributes to new or changed readonly files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedReadOnlyFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ReadOnlyFiles)) { NewOrChangedReadOnlyFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedReadOnlyFiles)); }); xIt("should apply executable attributes to new or changed executable files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedExecutableFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ExeFiles)) { NewOrChangedExecutableFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedExecutableFiles)); }); }); xDescribe("when called with bForce set to true", [this]() { xIt("should apply compressed attribute to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); xIt("should apply readonly attributes to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); xIt("should apply executable attributes to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); }); }); Describe("SetPaused", [this]() { BeforeEach([this]() { bHasPaused = false; PauseTime = 0.1f; MockBuildProgress->SetStateProgressFunc = [this](const EBuildPatchState& State, const float& Value) { if (!bHasPaused && Value > 0.1f) { bHasPaused = true; PauseFor(PauseTime); } }; }); xIt("should delay the attribution process.", [this]() { FileAttribution->ApplyAttributes(); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockFileSystem->RxSetReadOnly.Num(); ++Idx) { double ThisDelay = MockFileSystem->RxSetReadOnly[Idx].Get<0>() - MockFileSystem->RxSetReadOnly[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); }); }); Describe("Abort", [this]() { BeforeEach([this]() { MockBuildProgress->SetStateProgressFunc = [this](const EBuildPatchState&, const float&) { FileAttribution->Abort(); }; }); It("should halt process and stop.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(AppliedFiles.Num() < AllFiles.Num()); }); }); })
313 Вызывает AfterEach([this]() { FileAttribution.Reset(); ManifestSet.Reset(); MockBuildProgress.Reset(); MockOldManifest.Reset(); MockNewManifest.Reset(); MockFileSystem.Reset(); })
```

<a id="sym-1501432"></a>

## END_DEFINE_SPEC::__anon4bd97eb90102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 66 · function

```
END_DEFINE_SPEC::__anon4bd97eb90102()
```

Лямбда AST · строки 66–70

```
65 Захват лямбды — [this]
67 Вызывает MockFileSystem.Reset(new FMockFileSystem())
68 Вызывает MockBuildProgress.Reset(new FMockBuildPatchProgress())
69 Вызывает MakeUnit()
```

<a id="sym-1501433"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 73 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202()
```

Лямбда AST · строки 73–311

```
72 Захват лямбды — [this]
74 Вызывает Describe("Construction", [this]() { It("should initialize progress to 0.", [this]() { TEST_EQUAL(MockBuildProgress->RxSetStateProgress.Num(), 1); if (MockBuildProgress->RxSetStateProgress.Num() == 1) { TEST_EQUAL(MockBuildProgress->RxSetStateProgress[0].Get<1>(), EBuildPatchState::SettingAttributes); TEST_EQUAL(MockBuildProgress->RxSetStateProgress[0].Get<2>(), 0.0f); } }); })
87 Вызывает Describe("ApplyAttributes", [this]() { Describe("when some files were staged only", [this]() { BeforeEach([this]() { for (const FString& File : NewFiles) { MockFileSystem->FileSizes.Add(StagedFileDirectory / File, 64); MockFileSystem->FileAttributes.Add(StagedFileDirectory / File, EAttributeFlags::Exists); } }); xIt("should select staged files instead of installed files if they exist.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> StagedFiles; for (const FString& File : NewFiles) { StagedFiles.Add(StagedFileDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } // TODO: fix this the correct way auto StagedFileTest = AppliedFiles.Intersect(StagedFiles); TEST_TRUE(StagedFileTest.Num() == 1); //TEST_EQUAL(StagedFileTest, StagedFiles); }); }); Describe("when a file is known missing", [this]() { BeforeEach([this]() { FFileManifest FileManifest; FileManifest.Filename = MissingFile; MockFileSystem->FileSizes.Add(StagedFileDirectory / MissingFile, INDEX_NONE); MockFileSystem->FileAttributes.Add(StagedFileDirectory / MissingFile, EAttributeFlags::None); MockFileSystem->FileSizes.Add(InstallDirectory / MissingFile, INDEX_NONE); MockFileSystem->FileAttributes.Add(InstallDirectory / MissingFile, EAttributeFlags::None); MockNewManifest->BuildFileList.Add(MissingFile); MockNewManifest->FileManifests.Add(MissingFile, FileManifest); }); It("should skip making calls to set attributes on that file.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_FALSE(AppliedFiles.Contains(StagedFileDirectory / MissingFile)); TEST_FALSE(AppliedFiles.Contains(InstallDirectory / MissingFile)); }); }); xDescribe("when called with bForce set to false", [this]() { xIt("should apply compressed attributes to new or changed compressed files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedCompressedFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(CompressedFiles)) { NewOrChangedCompressedFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedCompressedFiles)); }); xIt("should apply readonly attributes to new or changed readonly files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedReadOnlyFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ReadOnlyFiles)) { NewOrChangedReadOnlyFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedReadOnlyFiles)); }); xIt("should apply executable attributes to new or changed executable files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedExecutableFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ExeFiles)) { NewOrChangedExecutableFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedExecutableFiles)); }); }); xDescribe("when called with bForce set to true", [this]() { xIt("should apply compressed attribute to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); xIt("should apply readonly attributes to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); xIt("should apply executable attributes to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); }); })
258 Вызывает Describe("SetPaused", [this]() { BeforeEach([this]() { bHasPaused = false; PauseTime = 0.1f; MockBuildProgress->SetStateProgressFunc = [this](const EBuildPatchState& State, const float& Value) { if (!bHasPaused && Value > 0.1f) { bHasPaused = true; PauseFor(PauseTime); } }; }); xIt("should delay the attribution process.", [this]() { FileAttribution->ApplyAttributes(); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockFileSystem->RxSetReadOnly.Num(); ++Idx) { double ThisDelay = MockFileSystem->RxSetReadOnly[Idx].Get<0>() - MockFileSystem->RxSetReadOnly[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); }); })
290 Вызывает Describe("Abort", [this]() { BeforeEach([this]() { MockBuildProgress->SetStateProgressFunc = [this](const EBuildPatchState&, const float&) { FileAttribution->Abort(); }; }); It("should halt process and stop.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(AppliedFiles.Num() < AllFiles.Num()); }); })
```

<a id="sym-1501434"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90302()
```

Лямбда AST · строки 75–85

```
74 Захват лямбды — [this]
76 Вызывает It("should initialize progress to 0.", [this]() { TEST_EQUAL(MockBuildProgress->RxSetStateProgress.Num(), 1); if (MockBuildProgress->RxSetStateProgress.Num() == 1) { TEST_EQUAL(MockBuildProgress->RxSetStateProgress[0].Get<1>(), EBuildPatchState::SettingAttributes); TEST_EQUAL(MockBuildProgress->RxSetStateProgress[0].Get<2>(), 0.0f); } })
```

<a id="sym-1501435"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90302::__anon4bd97eb90402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 77 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90302::__anon4bd97eb90402()
```

Лямбда AST · строки 77–84

```
76 Захват лямбды — [this]
78 Вызывает TEST_EQUAL(MockBuildProgress->RxSetStateProgress.Num(), 1)
79 Если (MockBuildProgress->RxSetStateProgress.Num() == 1)
81   Вызывает TEST_EQUAL(MockBuildProgress->RxSetStateProgress[0].Get<1>(), EBuildPatchState::SettingAttributes)
82   Вызывает TEST_EQUAL(MockBuildProgress->RxSetStateProgress[0].Get<2>(), 0.0f)
```

<a id="sym-1501436"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 88 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502()
```

Лямбда AST · строки 88–256

```
87 Захват лямбды — [this]
89 Вызывает Describe("when some files were staged only", [this]() { BeforeEach([this]() { for (const FString& File : NewFiles) { MockFileSystem->FileSizes.Add(StagedFileDirectory / File, 64); MockFileSystem->FileAttributes.Add(StagedFileDirectory / File, EAttributeFlags::Exists); } }); xIt("should select staged files instead of installed files if they exist.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> StagedFiles; for (const FString& File : NewFiles) { StagedFiles.Add(StagedFileDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } // TODO: fix this the correct way auto StagedFileTest = AppliedFiles.Intersect(StagedFiles); TEST_TRUE(StagedFileTest.Num() == 1); //TEST_EQUAL(StagedFileTest, StagedFiles); }); })
120 Вызывает Describe("when a file is known missing", [this]() { BeforeEach([this]() { FFileManifest FileManifest; FileManifest.Filename = MissingFile; MockFileSystem->FileSizes.Add(StagedFileDirectory / MissingFile, INDEX_NONE); MockFileSystem->FileAttributes.Add(StagedFileDirectory / MissingFile, EAttributeFlags::None); MockFileSystem->FileSizes.Add(InstallDirectory / MissingFile, INDEX_NONE); MockFileSystem->FileAttributes.Add(InstallDirectory / MissingFile, EAttributeFlags::None); MockNewManifest->BuildFileList.Add(MissingFile); MockNewManifest->FileManifests.Add(MissingFile, FileManifest); }); It("should skip making calls to set attributes on that file.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_FALSE(AppliedFiles.Contains(StagedFileDirectory / MissingFile)); TEST_FALSE(AppliedFiles.Contains(InstallDirectory / MissingFile)); }); })
155 Вызывает xDescribe("when called with bForce set to false", [this]() { xIt("should apply compressed attributes to new or changed compressed files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedCompressedFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(CompressedFiles)) { NewOrChangedCompressedFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedCompressedFiles)); }); xIt("should apply readonly attributes to new or changed readonly files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedReadOnlyFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ReadOnlyFiles)) { NewOrChangedReadOnlyFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedReadOnlyFiles)); }); xIt("should apply executable attributes to new or changed executable files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedExecutableFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ExeFiles)) { NewOrChangedExecutableFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedExecutableFiles)); }); })
206 Вызывает xDescribe("when called with bForce set to true", [this]() { xIt("should apply compressed attribute to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); xIt("should apply readonly attributes to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); xIt("should apply executable attributes to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); }); })
```

<a id="sym-1501437"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90602()
```

Лямбда AST · строки 90–118

```
89 Захват лямбды — [this]
91 Вызывает BeforeEach([this]() { for (const FString& File : NewFiles) { MockFileSystem->FileSizes.Add(StagedFileDirectory / File, 64); MockFileSystem->FileAttributes.Add(StagedFileDirectory / File, EAttributeFlags::Exists); } })
100 Вызывает xIt("should select staged files instead of installed files if they exist.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> StagedFiles; for (const FString& File : NewFiles) { StagedFiles.Add(StagedFileDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } // TODO: fix this the correct way auto StagedFileTest = AppliedFiles.Intersect(StagedFiles); TEST_TRUE(StagedFileTest.Num() == 1); //TEST_EQUAL(StagedFileTest, StagedFiles); })
```

<a id="sym-1501438"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90602::__anon4bd97eb90702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90602::__anon4bd97eb90702()
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — [this]
93 Перебор — for (const FString& File : NewFiles)
95   Вызывает MockFileSystem->FileSizes.Add(StagedFileDirectory / File, 64)
96   Вызывает MockFileSystem->FileAttributes.Add(StagedFileDirectory / File, EAttributeFlags::Exists)
```

<a id="sym-1501439"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90602::__anon4bd97eb90802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 101 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90602::__anon4bd97eb90802()
```

Лямбда AST · строки 101–117

```
100 Захват лямбды — [this]
102 Вызывает FileAttribution->ApplyAttributes()
103 Объявляет — TSet<FString> StagedFiles;
104 Перебор — for (const FString& File : NewFiles)
106   Вызывает StagedFiles.Add(StagedFileDirectory / File)
108 Объявляет — TSet<FString> AppliedFiles;
109 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly)
111   Вызывает AppliedFiles.Add(Call.Get<1>())
114 Объявляет — auto StagedFileTest = AppliedFiles.Intersect(StagedFiles);
115 Вызывает TEST_TRUE(StagedFileTest.Num() == 1)
```

<a id="sym-1501440"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 121 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90902()
```

Лямбда AST · строки 121–153

```
120 Захват лямбды — [this]
122 Вызывает BeforeEach([this]() { FFileManifest FileManifest; FileManifest.Filename = MissingFile; MockFileSystem->FileSizes.Add(StagedFileDirectory / MissingFile, INDEX_NONE); MockFileSystem->FileAttributes.Add(StagedFileDirectory / MissingFile, EAttributeFlags::None); MockFileSystem->FileSizes.Add(InstallDirectory / MissingFile, INDEX_NONE); MockFileSystem->FileAttributes.Add(InstallDirectory / MissingFile, EAttributeFlags::None); MockNewManifest->BuildFileList.Add(MissingFile); MockNewManifest->FileManifests.Add(MissingFile, FileManifest); })
134 Вызывает It("should skip making calls to set attributes on that file.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_FALSE(AppliedFiles.Contains(StagedFileDirectory / MissingFile)); TEST_FALSE(AppliedFiles.Contains(InstallDirectory / MissingFile)); })
```

<a id="sym-1501441"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90902::__anon4bd97eb90a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 123 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90902::__anon4bd97eb90a02()
```

Лямбда AST · строки 123–132

```
122 Захват лямбды — [this]
124 Объявляет — FFileManifest FileManifest;
125 Записывает в FileManifest.Filename значение MissingFile
126 Вызывает MockFileSystem->FileSizes.Add(StagedFileDirectory / MissingFile, INDEX_NONE)
127 Вызывает MockFileSystem->FileAttributes.Add(StagedFileDirectory / MissingFile, EAttributeFlags::None)
128 Вызывает MockFileSystem->FileSizes.Add(InstallDirectory / MissingFile, INDEX_NONE)
129 Вызывает MockFileSystem->FileAttributes.Add(InstallDirectory / MissingFile, EAttributeFlags::None)
130 Вызывает MockNewManifest->BuildFileList.Add(MissingFile)
131 Вызывает MockNewManifest->FileManifests.Add(MissingFile, FileManifest)
```

<a id="sym-1501442"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90902::__anon4bd97eb90b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 135 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90902::__anon4bd97eb90b02()
```

Лямбда AST · строки 135–152

```
134 Захват лямбды — [this]
136 Вызывает FileAttribution->ApplyAttributes()
137 Объявляет — TSet<FString> AppliedFiles;
138 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed)
140   Вызывает AppliedFiles.Add(Call.Get<1>())
142 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable)
144   Вызывает AppliedFiles.Add(Call.Get<1>())
146 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly)
148   Вызывает AppliedFiles.Add(Call.Get<1>())
150 Вызывает TEST_FALSE(AppliedFiles.Contains(StagedFileDirectory / MissingFile))
151 Вызывает TEST_FALSE(AppliedFiles.Contains(InstallDirectory / MissingFile))
```

<a id="sym-1501443"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 156 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90c02()
```

Лямбда AST · строки 156–204

```
155 Захват лямбды — [this]
157 Вызывает xIt("should apply compressed attributes to new or changed compressed files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedCompressedFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(CompressedFiles)) { NewOrChangedCompressedFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedCompressedFiles)); })
173 Вызывает xIt("should apply readonly attributes to new or changed readonly files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedReadOnlyFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ReadOnlyFiles)) { NewOrChangedReadOnlyFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedReadOnlyFiles)); })
189 Вызывает xIt("should apply executable attributes to new or changed executable files.", [this]() { FileAttribution->ApplyAttributes(/*false*/); TSet<FString> NewOrChangedExecutableFiles; for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ExeFiles)) { NewOrChangedExecutableFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedExecutableFiles)); })
```

<a id="sym-1501444"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90c02::__anon4bd97eb90d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 158 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90c02::__anon4bd97eb90d02()
```

Лямбда AST · строки 158–171

```
157 Захват лямбды — [this]
159 Вызывает FileAttribution->ApplyAttributes(/*false*/)
160 Объявляет — TSet<FString> NewOrChangedCompressedFiles;
161 Перебор — for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(CompressedFiles))
163   Вызывает NewOrChangedCompressedFiles.Add(InstallDirectory / File)
165 Объявляет — TSet<FString> AppliedFiles;
166 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed)
168   Вызывает AppliedFiles.Add(Call.Get<1>())
170 Вызывает TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedCompressedFiles))
```

<a id="sym-1501445"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90c02::__anon4bd97eb90e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 174 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90c02::__anon4bd97eb90e02()
```

Лямбда AST · строки 174–187

```
173 Захват лямбды — [this]
175 Вызывает FileAttribution->ApplyAttributes(/*false*/)
176 Объявляет — TSet<FString> NewOrChangedReadOnlyFiles;
177 Перебор — for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ReadOnlyFiles))
179   Вызывает NewOrChangedReadOnlyFiles.Add(InstallDirectory / File)
181 Объявляет — TSet<FString> AppliedFiles;
182 Перебор — for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly)
184   Вызывает AppliedFiles.Add(Call.Get<1>())
186 Вызывает TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedReadOnlyFiles))
```

<a id="sym-1501446"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90c02::__anon4bd97eb90f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 190 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb90c02::__anon4bd97eb90f02()
```

Лямбда AST · строки 190–203

```
189 Захват лямбды — [this]
191 Вызывает FileAttribution->ApplyAttributes(/*false*/)
192 Объявляет — TSet<FString> NewOrChangedExecutableFiles;
193 Перебор — for (const FString& File : NewFiles.Union(ChangedFiles).Intersect(ExeFiles))
195   Вызывает NewOrChangedExecutableFiles.Add(InstallDirectory / File)
197 Объявляет — TSet<FString> AppliedFiles;
198 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable)
200   Вызывает AppliedFiles.Add(Call.Get<1>())
202 Вызывает TEST_TRUE(SetsAreEqual(AppliedFiles, NewOrChangedExecutableFiles))
```

<a id="sym-1501447"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb91002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 207 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb91002()
```

Лямбда AST · строки 207–255

```
206 Захват лямбды — [this]
208 Вызывает xIt("should apply compressed attribute to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); })
224 Вызывает xIt("should apply readonly attributes to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); })
240 Вызывает xIt("should apply executable attributes to all files.", [this]() { FileAttribution->ApplyAttributes(/*true*/); TSet<FString> FullAllFiles; for (const FString& File : AllFiles) { FullAllFiles.Add(InstallDirectory / File); } TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles)); })
```

<a id="sym-1501448"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb91002::__anon4bd97eb91102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 209 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb91002::__anon4bd97eb91102()
```

Лямбда AST · строки 209–222

```
208 Захват лямбды — [this]
210 Вызывает FileAttribution->ApplyAttributes(/*true*/)
211 Объявляет — TSet<FString> FullAllFiles;
212 Перебор — for (const FString& File : AllFiles)
214   Вызывает FullAllFiles.Add(InstallDirectory / File)
216 Объявляет — TSet<FString> AppliedFiles;
217 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetCompressed)
219   Вызывает AppliedFiles.Add(Call.Get<1>())
221 Вызывает TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles))
```

<a id="sym-1501449"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb91002::__anon4bd97eb91202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 225 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb91002::__anon4bd97eb91202()
```

Лямбда AST · строки 225–238

```
224 Захват лямбды — [this]
226 Вызывает FileAttribution->ApplyAttributes(/*true*/)
227 Объявляет — TSet<FString> FullAllFiles;
228 Перебор — for (const FString& File : AllFiles)
230   Вызывает FullAllFiles.Add(InstallDirectory / File)
232 Объявляет — TSet<FString> AppliedFiles;
233 Перебор — for (const FMockFileSystem::FSetReadOnly& Call : MockFileSystem->RxSetReadOnly)
235   Вызывает AppliedFiles.Add(Call.Get<1>())
237 Вызывает TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles))
```

<a id="sym-1501450"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb91002::__anon4bd97eb91302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 241 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb90502::__anon4bd97eb91002::__anon4bd97eb91302()
```

Лямбда AST · строки 241–254

```
240 Захват лямбды — [this]
242 Вызывает FileAttribution->ApplyAttributes(/*true*/)
243 Объявляет — TSet<FString> FullAllFiles;
244 Перебор — for (const FString& File : AllFiles)
246   Вызывает FullAllFiles.Add(InstallDirectory / File)
248 Объявляет — TSet<FString> AppliedFiles;
249 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetExecutable)
251   Вызывает AppliedFiles.Add(Call.Get<1>())
253 Вызывает TEST_TRUE(SetsAreEqual(AppliedFiles, FullAllFiles))
```

<a id="sym-1501451"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 259 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91402()
```

Лямбда AST · строки 259–288

```
258 Захват лямбды — [this]
260 Вызывает BeforeEach([this]() { bHasPaused = false; PauseTime = 0.1f; MockBuildProgress->SetStateProgressFunc = [this](const EBuildPatchState& State, const float& Value) { if (!bHasPaused && Value > 0.1f) { bHasPaused = true; PauseFor(PauseTime); } }; })
274 Вызывает xIt("should delay the attribution process.", [this]() { FileAttribution->ApplyAttributes(); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockFileSystem->RxSetReadOnly.Num(); ++Idx) { double ThisDelay = MockFileSystem->RxSetReadOnly[Idx].Get<0>() - MockFileSystem->RxSetReadOnly[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); })
```

<a id="sym-1501452"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91402::__anon4bd97eb91502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 261 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91402::__anon4bd97eb91502()
```

Лямбда AST · строки 261–272

```
260 Захват лямбды — [this]
262 Записывает в bHasPaused значение false
263 Записывает в PauseTime значение 0.1f
264 Записывает в MockBuildProgress->SetStateProgressFunc значение [this](const EBuildPatchState& State, const float& Value) { if (!bHasPaused && Value > 0.1f) { bHasPaused = true; PauseFor(PauseTime); } }
```

<a id="sym-1501453"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91402::__anon4bd97eb91502::__anon4bd97eb91602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 265 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91402::__anon4bd97eb91502::__anon4bd97eb91602(const EBuildPatchState& State, const float& Value)
```

Лямбда AST · строки 265–271

```
264 Захват лямбды — [this]
266 Если (!bHasPaused && Value > 0.1f)
268   Записывает в bHasPaused значение true
269   Вызывает PauseFor(PauseTime)
```

<a id="sym-1501454"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91402::__anon4bd97eb91702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 275 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91402::__anon4bd97eb91702()
```

Лямбда AST · строки 275–287

```
274 Захват лямбды — [this]
276 Вызывает FileAttribution->ApplyAttributes()
277 Объявляет — double LongestDelay = 0.0f;
278 Цикл — for (int32 Idx = 1; Idx < MockFileSystem->RxSetReadOnly.Num(); ++Idx)
280   Объявляет — double ThisDelay = MockFileSystem->RxSetReadOnly[Idx].Get<0>() - MockFileSystem->RxSetReadOnly[Idx - 1].Get<0>();
281   Если (ThisDelay > LongestDelay)
283     Записывает в LongestDelay значение ThisDelay
286 Вызывает TEST_TRUE(LongestDelay >= PauseTime)
```

<a id="sym-1501455"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 291 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91802()
```

Лямбда AST · строки 291–310

```
290 Захват лямбды — [this]
292 Вызывает BeforeEach([this]() { MockBuildProgress->SetStateProgressFunc = [this](const EBuildPatchState&, const float&) { FileAttribution->Abort(); }; })
300 Вызывает It("should halt process and stop.", [this]() { FileAttribution->ApplyAttributes(); TSet<FString> AppliedFiles; for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly) { AppliedFiles.Add(Call.Get<1>()); } TEST_TRUE(AppliedFiles.Num() < AllFiles.Num()); })
```

<a id="sym-1501456"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91802::__anon4bd97eb91902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 293 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91802::__anon4bd97eb91902()
```

Лямбда AST · строки 293–298

```
292 Захват лямбды — [this]
294 Записывает в MockBuildProgress->SetStateProgressFunc значение [this](const EBuildPatchState&, const float&) { FileAttribution->Abort(); }
```

<a id="sym-1501457"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91802::__anon4bd97eb91902::__anon4bd97eb91a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 295 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91802::__anon4bd97eb91902::__anon4bd97eb91a02(const EBuildPatchState&, const float&)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [this]
296 Вызывает FileAttribution->Abort()
```

<a id="sym-1501458"></a>

## END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91802::__anon4bd97eb91b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 301 · function

```
END_DEFINE_SPEC::__anon4bd97eb90202::__anon4bd97eb91802::__anon4bd97eb91b02()
```

Лямбда AST · строки 301–309

```
300 Захват лямбды — [this]
302 Вызывает FileAttribution->ApplyAttributes()
303 Объявляет — TSet<FString> AppliedFiles;
304 Перебор — for (const FMockFileSystem::FSetCompressed& Call : MockFileSystem->RxSetReadOnly)
306   Вызывает AppliedFiles.Add(Call.Get<1>())
308 Вызывает TEST_TRUE(AppliedFiles.Num() < AllFiles.Num())
```

<a id="sym-1501459"></a>

## END_DEFINE_SPEC::__anon4bd97eb91c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 314 · function

```
END_DEFINE_SPEC::__anon4bd97eb91c02()
```

Лямбда AST · строки 314–321

```
313 Захват лямбды — [this]
315 Вызывает FileAttribution.Reset()
316 Вызывает ManifestSet.Reset()
317 Вызывает MockBuildProgress.Reset()
318 Вызывает MockOldManifest.Reset()
319 Вызывает MockNewManifest.Reset()
320 Вызывает MockFileSystem.Reset()
```

<a id="sym-1501460"></a>

## FFileAttributionSpec::MakeUnit

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 324 · function

```
void FFileAttributionSpec::MakeUnit()
```

AST · строки 324–370

```
326 Объявляет — using namespace BuildPatchServices;
328 Записывает в MockNewManifest значение MakeShareable(new FMockManifest())
329 Записывает в MockOldManifest значение MakeShareable(new FMockManifest())
330 Перебор — for (const FString& File : AllFiles)
332   Объявляет — FChunkPart ChunkPart;
333   Записывает в ChunkPart.Guid значение FGuid::NewGuid()
334   Записывает в ChunkPart.Offset значение 0
335   Записывает в ChunkPart.Size значение 64
336   Объявляет — FFileManifest FileManifest;
337   Записывает в FileManifest.Filename значение File
338   Вызывает FSHA1::HashBuffer(*FGuid::NewGuid().ToString(), sizeof(TCHAR) * 32, FileManifest.SHA1Hash.Hash)
339   Вызывает FileManifest.ChunkParts.Add(ChunkPart)
340   Обновляет FileManifest.FileMetaFlags операцией |= с ReadOnlyFiles.Contains(File) ? EFileMetaFlags::ReadOnly : EFileMetaFlags::None
341   Обновляет FileManifest.FileMetaFlags операцией |= с CompressedFiles.Contains(File) ? EFileMetaFlags::Compressed : EFileMetaFlags::None
342   Обновляет FileManifest.FileMetaFlags операцией |= с ExeFiles.Contains(File) ? EFileMetaFlags::UnixExecutable : EFileMetaFlags::None
343   Записывает в FileManifest.FileSize значение Algo::Accumulate<int64>(FileManifest.ChunkParts, 0, [] (int64 Count, const FChunkPart& Element) { return Count + Element.Size; })
344   Вызывает MockNewManifest->BuildFileList.Add(File)
345   Вызывает MockNewManifest->FileManifests.Add(File, FileManifest)
346   Если (SameFiles.Contains(File))
348     Вызывает MockOldManifest->BuildFileList.Add(File)
349     Вызывает MockOldManifest->FileManifests.Add(File, FileManifest)
351   Иначе
351     Если (ChangedFiles.Contains(File))
353       Вызывает FSHA1::HashBuffer(*FGuid::NewGuid().ToString(), sizeof(TCHAR) * 32, FileManifest.SHA1Hash.Hash)
354       Вызывает MockOldManifest->BuildFileList.Add(File)
355       Вызывает MockOldManifest->FileManifests.Add(File, FileManifest)
357   Вызывает MockFileSystem->FileSizes.Add(InstallDirectory / File, FileManifest.FileSize)
358   Вызывает MockFileSystem->FileAttributes.Add(InstallDirectory / File, EAttributeFlags::Exists)
360 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstallOrUpdate(MockOldManifest, MockNewManifest.ToSharedRef()) }))
361 Объявляет — TMap<FString, FString> EmptyPerFileSubdirectories;
362 Вызывает FileAttribution.Reset(BuildPatchServices::FFileAttributionFactory::Create( MockFileSystem.Get(), ManifestSet.Get(), TouchedFiles, InstallDirectory, StagedFileDirectory, MockBuildProgress.Get(), EmptyPerFileSubdirectories))
```

<a id="sym-1501461"></a>

## FFileAttributionSpec::MakeUnit::__anon4bd97eb91d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 343 · function

```
FFileAttributionSpec::MakeUnit::__anon4bd97eb91d02(int64 Count, const FChunkPart& Element)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — []
343 Возвращает Count + Element.Size
```

<a id="sym-1501462"></a>

## FFileAttributionSpec::PauseFor

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 372 · function

```
TFuture<void> FFileAttributionSpec::PauseFor(float Seconds)
```

AST · строки 372–385

```
374 Объявляет — double PauseAt = BuildPatchServices::FStatsCollector::GetSeconds();
375 Вызывает FileAttribution->SetPaused(true)
376 Объявляет — TFunction<void()> Task = [this, PauseAt, Seconds]() { while ((BuildPatchServices::FStatsCollector::GetSeconds() - PauseAt) < Seconds) { FPlatformProcess::Sleep(0.01f); } FileAttribution->SetPaused(false); };
384 Возвращает Async(EAsyncExecution::Thread, MoveTemp(Task))
```

<a id="sym-1501463"></a>

## FFileAttributionSpec::PauseFor::__anon4bd97eb91e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/FileAttribution.spec.cpp, строка 377 · function

```
FFileAttributionSpec::PauseFor::__anon4bd97eb91e02()
```

Лямбда AST · строки 377–383

```
376 Захват лямбды — [this, PauseAt, Seconds]
378 Цикл с условием — while ((BuildPatchServices::FStatsCollector::GetSeconds() - PauseAt) < Seconds)
380   Вызывает FPlatformProcess::Sleep(0.01f)
382 Вызывает FileAttribution->SetPaused(false)
```

<a id="sym-1501464"></a>

## MakeUnit

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 37 · prototype

```
void MakeUnit()
```

Комментарий исходника

```
Test helpers.
```

<a id="sym-1501465"></a>

## InventUsableChunkData

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 38 · prototype

```
void InventUsableChunkData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501466"></a>

## SomeChunkAvailable

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 39 · prototype

```
void SomeChunkAvailable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501467"></a>

## SomeChunkUnavailable

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 40 · prototype

```
void SomeChunkUnavailable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501468"></a>

## SomeChunkCorrupted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 41 · prototype

```
void SomeChunkCorrupted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501469"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 42 · function

```
END_DEFINE_SPEC(FInstallChunkSourceSpec)
```

Границы Ctags · строки 42–325

```
46 Объявляет — using namespace BuildPatchServices;
49 Вызывает FRollingHashConst::Init()
50 Записывает в SomeChunk значение FGuid::NewGuid()
53 Вызывает BeforeEach([this]() { FakeFileSystem.Reset(new FFakeFileSystem()); MockInstallChunkSourceStat.Reset(new FMockInstallChunkSourceStat()); MockManifest = MakeShareable(new FMockManifest()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) })); })
61 Вызывает Describe("InstallChunkSource", [this]() { Describe("GetAvailableChunks", [this]() { Describe("when there are no chunks available", [this]() { BeforeEach([this]() { MakeUnit(); }); It("should return an empty set.", [this]() { TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks(); TEST_TRUE(AvailableChunks.Num() == 0); }); }); Describe("when there are some available chunks", [this]() { BeforeEach([this]() { InventUsableChunkData(); MakeUnit(); }); It("should return the available chunks.", [this]() { TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks(); TEST_TRUE(SetsAreEqual(AvailableChunks, SomeAvailableChunks)); }); }); }); Describe("Get", [this]() { Describe("when some chunk is not available", [this]() { BeforeEach([this]() { InventUsableChunkData(); SomeChunkUnavailable(); MakeUnit(); }); Describe("when some chunk is not in the store", [this]() { It("should fail.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, {}, 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); }); }); }); Describe("when some chunk is available", [this]() { BeforeEach([this]() { InventUsableChunkData(); SomeChunkAvailable(); MakeUnit(); }); Describe("when some chunk is not in the store", [this]() { It("should return some chunk loading from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when some chunk hashes are not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); MockInstallationManifest->ChunkInfos.Remove(SomeChunk); } }); It("should not have attempted to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(FakeFileSystem->RxCreateFileReader.Num(), 0); }); }); Describe("when some chunk sha is not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); if (MockInstallationManifest->ChunkInfos.Contains(SomeChunk)) { FMemory::Memzero(MockInstallationManifest->ChunkInfos[SomeChunk].ShaHash.Hash, FSHA1::DigestSize); } } }); It("should still succeed to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); }); }); }); })
316 Вызывает AfterEach([this]() { FakeFileSystem.Reset(); MockInstallChunkSourceStat.Reset(); ManifestSet.Reset(); MockManifest.Reset(); InstallationSources.Reset(); SomeAvailableChunks.Reset(); })
```

<a id="sym-1501470"></a>

## END_DEFINE_SPEC::__anondb3253c50102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 54 · function

```
END_DEFINE_SPEC::__anondb3253c50102()
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [this]
55 Вызывает FakeFileSystem.Reset(new FFakeFileSystem())
56 Вызывает MockInstallChunkSourceStat.Reset(new FMockInstallChunkSourceStat())
57 Записывает в MockManifest значение MakeShareable(new FMockManifest())
58 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef()) }))
```

<a id="sym-1501471"></a>

## END_DEFINE_SPEC::__anondb3253c50202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 62 · function

```
END_DEFINE_SPEC::__anondb3253c50202()
```

Лямбда AST · строки 62–314

```
61 Захват лямбды — [this]
63 Вызывает Describe("GetAvailableChunks", [this]() { Describe("when there are no chunks available", [this]() { BeforeEach([this]() { MakeUnit(); }); It("should return an empty set.", [this]() { TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks(); TEST_TRUE(AvailableChunks.Num() == 0); }); }); Describe("when there are some available chunks", [this]() { BeforeEach([this]() { InventUsableChunkData(); MakeUnit(); }); It("should return the available chunks.", [this]() { TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks(); TEST_TRUE(SetsAreEqual(AvailableChunks, SomeAvailableChunks)); }); }); })
95 Вызывает Describe("Get", [this]() { Describe("when some chunk is not available", [this]() { BeforeEach([this]() { InventUsableChunkData(); SomeChunkUnavailable(); MakeUnit(); }); Describe("when some chunk is not in the store", [this]() { It("should fail.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, {}, 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); }); }); }); Describe("when some chunk is available", [this]() { BeforeEach([this]() { InventUsableChunkData(); SomeChunkAvailable(); MakeUnit(); }); Describe("when some chunk is not in the store", [this]() { It("should return some chunk loading from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when some chunk hashes are not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); MockInstallationManifest->ChunkInfos.Remove(SomeChunk); } }); It("should not have attempted to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(FakeFileSystem->RxCreateFileReader.Num(), 0); }); }); Describe("when some chunk sha is not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); if (MockInstallationManifest->ChunkInfos.Contains(SomeChunk)) { FMemory::Memzero(MockInstallationManifest->ChunkInfos[SomeChunk].ShaHash.Hash, FSHA1::DigestSize); } } }); It("should still succeed to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); }); }); })
```

<a id="sym-1501472"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 64 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302()
```

Лямбда AST · строки 64–93

```
63 Захват лямбды — [this]
65 Вызывает Describe("when there are no chunks available", [this]() { BeforeEach([this]() { MakeUnit(); }); It("should return an empty set.", [this]() { TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks(); TEST_TRUE(AvailableChunks.Num() == 0); }); })
79 Вызывает Describe("when there are some available chunks", [this]() { BeforeEach([this]() { InventUsableChunkData(); MakeUnit(); }); It("should return the available chunks.", [this]() { TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks(); TEST_TRUE(SetsAreEqual(AvailableChunks, SomeAvailableChunks)); }); })
```

<a id="sym-1501473"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 66 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50402()
```

Лямбда AST · строки 66–77

```
65 Захват лямбды — [this]
67 Вызывает BeforeEach([this]() { MakeUnit(); })
72 Вызывает It("should return an empty set.", [this]() { TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks(); TEST_TRUE(AvailableChunks.Num() == 0); })
```

<a id="sym-1501474"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50402::__anondb3253c50502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 68 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50402::__anondb3253c50502()
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Вызывает MakeUnit()
```

<a id="sym-1501475"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50402::__anondb3253c50602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 73 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50402::__anondb3253c50602()
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [this]
74 Объявляет — TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks();
75 Вызывает TEST_TRUE(AvailableChunks.Num() == 0)
```

<a id="sym-1501476"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 80 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50702()
```

Лямбда AST · строки 80–92

```
79 Захват лямбды — [this]
81 Вызывает BeforeEach([this]() { InventUsableChunkData(); MakeUnit(); })
87 Вызывает It("should return the available chunks.", [this]() { TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks(); TEST_TRUE(SetsAreEqual(AvailableChunks, SomeAvailableChunks)); })
```

<a id="sym-1501477"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50702::__anondb3253c50802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50702::__anondb3253c50802()
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [this]
83 Вызывает InventUsableChunkData()
84 Вызывает MakeUnit()
```

<a id="sym-1501478"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50702::__anondb3253c50902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 88 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50302::__anondb3253c50702::__anondb3253c50902()
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [this]
89 Объявляет — TSet<FGuid> AvailableChunks = InstallChunkSource->GetAvailableChunks();
90 Вызывает TEST_TRUE(SetsAreEqual(AvailableChunks, SomeAvailableChunks))
```

<a id="sym-1501479"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 96 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02()
```

Лямбда AST · строки 96–312

```
95 Захват лямбды — [this]
97 Вызывает Describe("when some chunk is not available", [this]() { BeforeEach([this]() { InventUsableChunkData(); SomeChunkUnavailable(); MakeUnit(); }); Describe("when some chunk is not in the store", [this]() { It("should fail.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, {}, 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); }); }); })
129 Вызывает Describe("when some chunk is available", [this]() { BeforeEach([this]() { InventUsableChunkData(); SomeChunkAvailable(); MakeUnit(); }); Describe("when some chunk is not in the store", [this]() { It("should return some chunk loading from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when some chunk hashes are not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); MockInstallationManifest->ChunkInfos.Remove(SomeChunk); } }); It("should not have attempted to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(FakeFileSystem->RxCreateFileReader.Num(), 0); }); }); Describe("when some chunk sha is not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); if (MockInstallationManifest->ChunkInfos.Contains(SomeChunk)) { FMemory::Memzero(MockInstallationManifest->ChunkInfos[SomeChunk].ShaHash.Hash, FSHA1::DigestSize); } } }); It("should still succeed to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); }); })
```

<a id="sym-1501480"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 98 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02()
```

Лямбда AST · строки 98–127

```
97 Захват лямбды — [this]
99 Вызывает BeforeEach([this]() { InventUsableChunkData(); SomeChunkUnavailable(); MakeUnit(); })
106 Вызывает Describe("when some chunk is not in the store", [this]() { It("should fail.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, {}, 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); }); })
```

<a id="sym-1501481"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02::__anondb3253c50c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 100 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02::__anondb3253c50c02()
```

Лямбда AST · строки 100–104

```
99 Захват лямбды — [this]
101 Вызывает InventUsableChunkData()
102 Вызывает SomeChunkUnavailable()
103 Вызывает MakeUnit()
```

<a id="sym-1501482"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02::__anondb3253c50d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 107 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02::__anondb3253c50d02()
```

Лямбда AST · строки 107–126

```
106 Захват лямбды — [this]
108 Вызывает It("should fail.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, {}, 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); })
```

<a id="sym-1501483"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02::__anondb3253c50d02::__anondb3253c50e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02::__anondb3253c50d02::__anondb3253c50e02()
```

Лямбда AST · строки 109–125

```
108 Захват лямбды — [this]
110 Объявляет — FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true);
111 Объявляет — bool bFailed = false;
112 Объявляет — TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, {}, 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } ));
120 Вызывает Request(false)
121 Вызывает DoneEvent->Wait()
122 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
124 Вызывает TEST_TRUE(bFailed)
```

<a id="sym-1501484"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02::__anondb3253c50d02::__anondb3253c50e02::__anondb3253c50f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c50b02::__anondb3253c50d02::__anondb3253c50e02::__anondb3253c50f02(const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [&bFailed, DoneEvent]
115 Записывает в bFailed значение bFailedToRead
116 Вызывает DoneEvent->Trigger()
```

<a id="sym-1501485"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 130 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002()
```

Лямбда AST · строки 130–311

```
129 Захват лямбды — [this]
131 Вызывает BeforeEach([this]() { InventUsableChunkData(); SomeChunkAvailable(); MakeUnit(); })
138 Вызывает Describe("when some chunk is not in the store", [this]() { It("should return some chunk loading from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when some chunk hashes are not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); MockInstallationManifest->ChunkInfos.Remove(SomeChunk); } }); It("should not have attempted to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(FakeFileSystem->RxCreateFileReader.Num(), 0); }); }); Describe("when some chunk sha is not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); if (MockInstallationManifest->ChunkInfos.Contains(SomeChunk)) { FMemory::Memzero(MockInstallationManifest->ChunkInfos[SomeChunk].ShaHash.Hash, FSHA1::DigestSize); } } }); It("should still succeed to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); })
```

<a id="sym-1501486"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 132 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51102()
```

Лямбда AST · строки 132–136

```
131 Захват лямбды — [this]
133 Вызывает InventUsableChunkData()
134 Вызывает SomeChunkAvailable()
135 Вызывает MakeUnit()
```

<a id="sym-1501487"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 139 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202()
```

Лямбда AST · строки 139–310

```
138 Захват лямбды — [this]
140 Вызывает It("should return some chunk loading from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); })
165 Вызывает Describe("when some chunk hashes are not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); MockInstallationManifest->ChunkInfos.Remove(SomeChunk); } }); It("should not have attempted to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(FakeFileSystem->RxCreateFileReader.Num(), 0); }); })
200 Вызывает Describe("when some chunk sha is not known", [this]() { BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); if (MockInstallationManifest->ChunkInfos.Contains(SomeChunk)) { FMemory::Memzero(MockInstallationManifest->ChunkInfos[SomeChunk].ShaHash.Hash, FSHA1::DigestSize); } } }); It("should still succeed to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); }); Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); }); })
276 Вызывает Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); })
```

<a id="sym-1501488"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 141 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51302()
```

Лямбда AST · строки 141–163

```
140 Захват лямбды — [this]
142 Объявляет — FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true);
143 Объявляет — bool bFailed = false;
144 Объявляет — TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } ));
155 Вызывает Request(false)
156 Вызывает DoneEvent->Wait()
157 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
159 Вызывает TEST_FALSE(bFailed)
160 Вызывает TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1)
161 Вызывает TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1)
162 Вызывает TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0)
```

<a id="sym-1501489"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51302::__anondb3253c51402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 149 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51302::__anondb3253c51402(const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr)
```

Лямбда AST · строки 149–152

```
148 Захват лямбды — [&bFailed, DoneEvent]
150 Записывает в bFailed значение bFailedToRead
151 Вызывает DoneEvent->Trigger()
```

<a id="sym-1501490"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 166 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51502()
```

Лямбда AST · строки 166–198

```
165 Захват лямбды — [this]
167 Вызывает BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); MockInstallationManifest->ChunkInfos.Remove(SomeChunk); } })
176 Вызывает It("should not have attempted to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(FakeFileSystem->RxCreateFileReader.Num(), 0); })
```

<a id="sym-1501491"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51502::__anondb3253c51602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 168 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51502::__anondb3253c51602()
```

Лямбда AST · строки 168–174

```
167 Захват лямбды — [this]
169 Перебор — for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources)
171   Объявляет — FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get();
172   Вызывает MockInstallationManifest->ChunkInfos.Remove(SomeChunk)
```

<a id="sym-1501492"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51502::__anondb3253c51702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 177 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51502::__anondb3253c51702()
```

Лямбда AST · строки 177–197

```
176 Захват лямбды — [this]
178 Объявляет — FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true);
179 Объявляет — bool bFailed = false;
180 Объявляет — TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } ));
191 Вызывает Request(false)
192 Вызывает DoneEvent->Wait()
193 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
195 Вызывает TEST_TRUE(bFailed)
196 Вызывает TEST_EQUAL(FakeFileSystem->RxCreateFileReader.Num(), 0)
```

<a id="sym-1501493"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51502::__anondb3253c51702::__anondb3253c51802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 185 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51502::__anondb3253c51702::__anondb3253c51802(const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr)
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — [&bFailed, DoneEvent]
186 Записывает в bFailed значение bFailedToRead
187 Вызывает DoneEvent->Trigger()
```

<a id="sym-1501494"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 201 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902()
```

Лямбда AST · строки 201–274

```
200 Захват лямбды — [this]
202 Вызывает BeforeEach([this]() { for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources) { FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get(); if (MockInstallationManifest->ChunkInfos.Contains(SomeChunk)) { FMemory::Memzero(MockInstallationManifest->ChunkInfos[SomeChunk].ShaHash.Hash, FSHA1::DigestSize); } } })
214 Вызывает It("should still succeed to load some chunk from disk.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_FALSE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0); })
239 Вызывает Describe("when data required for some chunk is corrupt", [this]() { BeforeEach([this]() { SomeChunkCorrupted(); }); It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } }); })
```

<a id="sym-1501495"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 203 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51a02()
```

Лямбда AST · строки 203–212

```
202 Захват лямбды — [this]
204 Перебор — for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources)
206   Объявляет — FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get();
207   Если (MockInstallationManifest->ChunkInfos.Contains(SomeChunk))
209     Вызывает FMemory::Memzero(MockInstallationManifest->ChunkInfos[SomeChunk].ShaHash.Hash, FSHA1::DigestSize)
```

<a id="sym-1501496"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 215 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51b02()
```

Лямбда AST · строки 215–237

```
214 Захват лямбды — [this]
216 Объявляет — FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true);
217 Объявляет — bool bFailed = false;
218 Объявляет — TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } ));
229 Вызывает Request(false)
230 Вызывает DoneEvent->Wait()
231 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
233 Вызывает TEST_FALSE(bFailed)
234 Вызывает TEST_EQUAL(MockInstallChunkSourceStat->RxLoadStarted.Num(), 1)
235 Вызывает TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1)
236 Вызывает TEST_TRUE(FakeFileSystem->RxCreateFileReader.Num() > 0)
```

<a id="sym-1501497"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51b02::__anondb3253c51c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 223 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51b02::__anondb3253c51c02(const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr)
```

Лямбда AST · строки 223–226

```
222 Захват лямбды — [&bFailed, DoneEvent]
224 Записывает в bFailed значение bFailedToRead
225 Вызывает DoneEvent->Trigger()
```

<a id="sym-1501498"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 240 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51d02()
```

Лямбда AST · строки 240–273

```
239 Захват лямбды — [this]
241 Вызывает BeforeEach([this]() { SomeChunkCorrupted(); })
246 Вызывает It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } })
```

<a id="sym-1501499"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51d02::__anondb3253c51e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 242 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51d02::__anondb3253c51e02()
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — [this]
243 Вызывает SomeChunkCorrupted()
```

<a id="sym-1501500"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51d02::__anondb3253c51f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 247 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51d02::__anondb3253c51f02()
```

Лямбда AST · строки 247–272

```
246 Захват лямбды — [this]
248 Объявляет — FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true);
249 Объявляет — bool bFailed = false;
250 Объявляет — TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } ));
261 Вызывает Request(false)
262 Вызывает DoneEvent->Wait()
263 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
265 Вызывает TEST_TRUE(bFailed)
267 Вызывает TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1)
268 Если (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1)
270   Вызывает TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed)
```

<a id="sym-1501501"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51d02::__anondb3253c51f02::__anondb3253c52002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 255 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c51902::__anondb3253c51d02::__anondb3253c51f02::__anondb3253c52002(const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr)
```

Лямбда AST · строки 255–258

```
254 Захват лямбды — [&bFailed, DoneEvent]
256 Записывает в bFailed значение bFailedToRead
257 Вызывает DoneEvent->Trigger()
```

<a id="sym-1501502"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c52102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 277 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c52102()
```

Лямбда AST · строки 277–309

```
276 Захват лямбды — [this]
278 Вызывает BeforeEach([this]() { SomeChunkCorrupted(); })
283 Вызывает It("should fail to load some chunk from disk, reporting IInstallChunkSourceStat::ELoadResult::HashCheckFailed.", [this]() { FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true); bool bFailed = false; TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } )); Request(false); DoneEvent->Wait(); FPlatformProcess::ReturnSynchEventToPool(DoneEvent); TEST_TRUE(bFailed); TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1); if (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1) { TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed); } })
```

<a id="sym-1501503"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c52102::__anondb3253c52202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 279 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c52102::__anondb3253c52202()
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [this]
280 Вызывает SomeChunkCorrupted()
```

<a id="sym-1501504"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c52102::__anondb3253c52302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 284 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c52102::__anondb3253c52302()
```

Лямбда AST · строки 284–308

```
283 Захват лямбды — [this]
285 Объявляет — FEvent* DoneEvent = FPlatformProcess::GetSynchEventFromPool(true);
286 Объявляет — bool bFailed = false;
287 Объявляет — TUniqueFunction<void(bool)> Request = InstallChunkSource->CreateRequest(SomeChunk, FMutableMemoryView(ReadDestination.GetData(), ReadDestination.Num()), 0, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateLambda( [&bFailed, DoneEvent](const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr) { bFailed = bFailedToRead; DoneEvent->Trigger(); } ));
298 Вызывает Request(false)
299 Вызывает DoneEvent->Wait()
300 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
302 Вызывает TEST_TRUE(bFailed)
303 Вызывает TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete.Num(), 1)
304 Если (MockInstallChunkSourceStat->RxLoadComplete.Num() == 1)
306   Вызывает TEST_EQUAL(MockInstallChunkSourceStat->RxLoadComplete[0].Get<2>(), IInstallChunkSourceStat::ELoadResult::HashCheckFailed)
```

<a id="sym-1501505"></a>

## END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c52102::__anondb3253c52302::__anondb3253c52402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 292 · function

```
END_DEFINE_SPEC::__anondb3253c50202::__anondb3253c50a02::__anondb3253c51002::__anondb3253c51202::__anondb3253c52102::__anondb3253c52302::__anondb3253c52402(const FGuid& DataId, bool bAborted, bool bFailedToRead, void* UserPtr)
```

Лямбда AST · строки 292–295

```
291 Захват лямбды — [&bFailed, DoneEvent]
293 Записывает в bFailed значение bFailedToRead
294 Вызывает DoneEvent->Trigger()
```

<a id="sym-1501506"></a>

## END_DEFINE_SPEC::__anondb3253c52502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 317 · function

```
END_DEFINE_SPEC::__anondb3253c52502()
```

Лямбда AST · строки 317–324

```
316 Захват лямбды — [this]
318 Вызывает FakeFileSystem.Reset()
319 Вызывает MockInstallChunkSourceStat.Reset()
320 Вызывает ManifestSet.Reset()
321 Вызывает MockManifest.Reset()
322 Вызывает InstallationSources.Reset()
323 Вызывает SomeAvailableChunks.Reset()
```

<a id="sym-1501507"></a>

## FInstallChunkSourceSpec::MakeUnit

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 327 · function

```
void FInstallChunkSourceSpec::MakeUnit()
```

AST · строки 327–340

```
329 Объявляет — using namespace BuildPatchServices;
330 Объявляет — TSet<FGuid> ChunksThatWillBeNeeded;
331 Вызывает ManifestSet->GetReferencedChunks(ChunksThatWillBeNeeded)
332 Объявляет — static TMap<FString, FString> EmptyPerFileSubdirectories;
333 Вызывает InstallChunkSource.Reset(IConstructorInstallChunkSource::CreateInstallSource( FakeFileSystem.Get(), MockInstallChunkSourceStat.Get(), InstallationSources, ChunksThatWillBeNeeded, false, EmptyPerFileSubdirectories))
```

<a id="sym-1501508"></a>

## FInstallChunkSourceSpec::InventUsableChunkData

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 342 · function

```
void FInstallChunkSourceSpec::InventUsableChunkData()
```

AST · строки 342–435

```
344 Вызывает ReadDestination.SetNumUninitialized(TestChunkSize)
350 Объявляет — using namespace BuildPatchServices;
351 Объявляет — const int32 ChunkCountPerSource = 50;
352 Цикл — for (int32 Count = 0; Count < ChunkCountPerSource*2; ++Count)
354   Вызывает MockManifest->DataList.Add(FGuid::NewGuid())
357 Объявляет — TArray<uint8> ChunkData;
358 Вызывает ChunkData.SetNumUninitialized(TestChunkSize)
359 Объявляет — FRandomStream RandomData(0);
361 Объявляет — int32 FileCounter = 0;
363 Объявляет — FMockManifest* MockInstallationManifestA = new FMockManifest();
364 Объявляет — FMockManifest* MockInstallationManifestB = new FMockManifest();
366 Вызывает InstallationSources.Add(TEXT("LocationA/"), MakeShareable(MockInstallationManifestA))
367 Вызывает InstallationSources.Add(TEXT("LocationB/"), MakeShareable(MockInstallationManifestB))
369 Цикл — for (int32 ManifestIndex = 0; ManifestIndex < 2; ManifestIndex++)
371   Объявляет — FMockManifest* ThisMockManifest = ManifestIndex ? MockInstallationManifestB : MockInstallationManifestA;
372   Объявляет — FString InstallLocation = ManifestIndex ? TEXT("LocationB/") : TEXT("LocationA/");
374   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < ChunkCountPerSource; ChunkIndex++)
376     Объявляет — const FGuid& TheChunk = MockManifest->DataList[ChunkIndex + ChunkCountPerSource*ManifestIndex];
377     Вызывает SomeAvailableChunks.Add(TheChunk)
378     Вызывает ThisMockManifest->ProducibleChunks.Add(TheChunk)
379     Вызывает ThisMockManifest->ChunksRequiredForFiles.Add(TheChunk)
380     Вызывает MockManifest->ChunksRequiredForFiles.Add(TheChunk)
384     Вызывает check((TestChunkSize % 4) == 0)
386     Объявляет — uint32 ChunkSizeCounter = 0;
387     Цикл — for (int32 FileIdx = 0; FileIdx < 4; ++FileIdx)
389       Объявляет — FFileManifest FileManifest;
390       Записывает в FileManifest.Filename значение FString::Printf(TEXT("File%d.dat"), FileCounter++)
391       Объявляет — FChunkPart& ChunkPart = FileManifest.ChunkParts.AddDefaulted_GetRef();
392       Записывает в ChunkPart.Guid значение TheChunk
393       Записывает в ChunkPart.Offset значение ChunkSizeCounter
394       Записывает в ChunkPart.Size значение TestChunkSize / 4
395       Обновляет ChunkSizeCounter операцией += с ChunkPart.Size
397       Записывает в FileManifest.FileSize значение TestChunkSize / 4
400       Объявляет — TArray<uint8>& FileData = FakeFileSystem->DiskData.FindOrAdd(InstallLocation / FileManifest.Filename);
401       Вызывает FileData.SetNumUninitialized(ChunkPart.Size)
403       Объявляет — uint8* Data = FileData.GetData();
404       Цикл — for (int32 DataIdx = 0; DataIdx <= (FileData.Num()-4); DataIdx += 4)
406         Записывает в *((uint32*)(Data + DataIdx)) значение RandomData.GetUnsignedInt()
409       Вызывает FSHA1::HashBuffer(Data, FileManifest.FileSize, FileManifest.SHA1Hash.Hash)
412       Вызывает FMemory::Memcpy(&ChunkData[ChunkPart.Offset], Data, ChunkPart.Size)
414       Вызывает ThisMockManifest->BuildFileList.Add(FileManifest.Filename)
415       Вызывает ThisMockManifest->FileNameToFileSize.Add(FileManifest.Filename, FileManifest.FileSize)
416       Вызывает ThisMockManifest->FileNameToHashes.Add(FileManifest.Filename,FileManifest.SHA1Hash)
417       Вызывает ThisMockManifest->FileManifests.Add(FileManifest.Filename, MoveTemp(FileManifest))
420     Объявляет — uint64 ChunkPolyHash;
421     Объявляет — FSHAHash ChunkShaHash;
422     Записывает в ChunkPolyHash значение FRollingHash::GetHashForDataSet(ChunkData.GetData(), ChunkData.Num())
423     Вызывает FSHA1::HashBuffer(ChunkData.GetData(), TestChunkSize, ChunkShaHash.Hash)
425     Объявляет — FChunkInfo ChunkInfo;
426     Записывает в ChunkInfo.Guid значение TheChunk
427     Записывает в ChunkInfo.Hash значение ChunkPolyHash
428     Записывает в ChunkInfo.ShaHash значение ChunkShaHash
429     Записывает в ChunkInfo.GroupNumber значение 0
430     Записывает в ChunkInfo.DataSizeUncompressed значение TestChunkSize
431     Записывает в ChunkInfo.FileSize значение TestChunkSize
432     Вызывает ThisMockManifest->ChunkInfos.Add(TheChunk, ChunkInfo)
```

<a id="sym-1501509"></a>

## FInstallChunkSourceSpec::SomeChunkAvailable

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 437 · function

```
void FInstallChunkSourceSpec::SomeChunkAvailable()
```

AST · строки 437–440

```
439 Записывает в SomeChunk значение *SomeAvailableChunks.CreateConstIterator()
```

<a id="sym-1501510"></a>

## FInstallChunkSourceSpec::SomeChunkUnavailable

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 442 · function

```
void FInstallChunkSourceSpec::SomeChunkUnavailable()
```

AST · строки 442–445

```
444 Записывает в SomeChunk значение FGuid::NewGuid()
```

<a id="sym-1501511"></a>

## FInstallChunkSourceSpec::SomeChunkCorrupted

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/InstallChunkSource.spec.cpp, строка 447 · function

```
void FInstallChunkSourceSpec::SomeChunkCorrupted()
```

AST · строки 447–466

```
450 Объявляет — using namespace BuildPatchServices;
451 Перебор — for (TPair<FString, FBuildPatchAppManifestRef>& InstallationSourcePair : InstallationSources)
453   Объявляет — FMockManifest* MockInstallationManifest = (FMockManifest*)&InstallationSourcePair.Value.Get();
454   Перебор — for (TPair<FString, FFileManifest>& File : MockInstallationManifest->FileManifests)
456     Перебор — for (FChunkPart& ChunkPart : File.Value.ChunkParts)
458       Если (ChunkPart.Guid == SomeChunk)
460         Объявляет — TArray<uint8>& FileData = FakeFileSystem->DiskData[InstallationSourcePair.Key / File.Value.Filename];
461         Вызывает FMemory::Memzero(FileData.GetData(), FileData.Num())
```

<a id="sym-1501512"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 27 · function

```
END_DEFINE_SPEC(FMemoryChunkStoreSpec)
```

Границы Ctags · строки 27–278

```
31 Объявляет — using namespace BuildPatchServices;
34 Записывает в StoreSize значение 15
35 Цикл — for (int32 Count = 0; Count < 30; ++Count)
37   Объявляет — FGuid NewGuid = FGuid::NewGuid();
38   Вызывает SomeChunks.Add(NewGuid)
39   Выбор ветви — switch (Count % 5)
41     Ветка 0
42       Вызывает CleanableChunks.Add(NewGuid)
43       Выходит из ближайшего цикла или switch — break;
44     Ветка 1
45       Вызывает BootableChunks.Add(NewGuid)
46       Выходит из ближайшего цикла или switch — break;
47     Ветка default
48       Выходит из ближайшего цикла или switch — break;
51 Записывает в SomeChunk значение *SomeChunks.CreateConstIterator()
54 Вызывает BeforeEach([this]() { MockChunkEvictionPolicy.Reset(new FMockChunkEvictionPolicy()); FakeChunkStore.Reset(new FFakeChunkStore()); MockMemoryChunkStoreStat.Reset(new FMockMemoryChunkStoreStat()); MemoryChunkStore.Reset(FMemoryChunkStoreFactory::Create( StoreSize, MockChunkEvictionPolicy.Get(), FakeChunkStore.Get(), MockMemoryChunkStoreStat.Get(), nullptr)); })
67 Вызывает Describe("MemoryChunkStore", [this]() { Describe("DumpToOverflow", [this]() { Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); }); Describe("when a chunks was previously Get", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); }); It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); }); }); }); }); Describe("Put", [this]() { It("should query the chunk eviction policy.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TEST_EQUAL(MockChunkEvictionPolicy->RxQuery.Num(), 1); }); Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); Describe("when there are cleanable chunks", [this]() { BeforeEach([this]() { MockChunkEvictionPolicy->Cleanable = CleanableChunks; }); It("should release them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> ReleasedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkReleased, ReleasedChunks, [](const FMockMemoryChunkStoreStat::FChunkReleased& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(CleanableChunks, ReleasedChunks)); }); }); Describe("when there are bootable chunks", [this]() { BeforeEach([this]() { MockChunkEvictionPolicy->Bootable = BootableChunks; }); It("should boot them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> BootedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkBooted, BootedChunks, [](const FMockMemoryChunkStoreStat::FChunkBooted& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, BootedChunks)); }); It("should Put them to the overflow store.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, PutChunks)); }); }); }); }); Describe("Get", [this]() { Describe("when no chunks were previously Put", [this]() { It("should return nullptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_NULL(MemoryChunkStore->Get(Chunk)); } }); }); Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should successfully return some chunks.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_NOT_NULL(MemoryChunkStore->Get(Chunk)); } }); Describe("when some chunk was previously Get", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); }); It("should return the chunk.", [this]() { TEST_NOT_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); Describe("when some chunk was previously Removed", [this]() { BeforeEach([this]() { MemoryChunkStore->Remove(SomeChunk); }); It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); Describe("when some chunk was previously Get and Removed", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); MemoryChunkStore->Remove(SomeChunk); }); It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); }); }); Describe("Remove", [this]() { Describe("when no chunks were previously Put", [this]() { It("should return invalid ptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_FALSE(MemoryChunkStore->Remove(Chunk).IsValid()); } }); }); Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should return valid ptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_TRUE(MemoryChunkStore->Remove(Chunk).IsValid()); } }); }); }); })
274 Вызывает AfterEach([this]() { MemoryChunkStore.Reset(); })
```

<a id="sym-1501513"></a>

## END_DEFINE_SPEC::__anon604b10e30102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 55 · function

```
END_DEFINE_SPEC::__anon604b10e30102()
```

Лямбда AST · строки 55–65

```
54 Захват лямбды — [this]
56 Вызывает MockChunkEvictionPolicy.Reset(new FMockChunkEvictionPolicy())
57 Вызывает FakeChunkStore.Reset(new FFakeChunkStore())
58 Вызывает MockMemoryChunkStoreStat.Reset(new FMockMemoryChunkStoreStat())
59 Вызывает MemoryChunkStore.Reset(FMemoryChunkStoreFactory::Create( StoreSize, MockChunkEvictionPolicy.Get(), FakeChunkStore.Get(), MockMemoryChunkStoreStat.Get(), nullptr))
```

<a id="sym-1501514"></a>

## END_DEFINE_SPEC::__anon604b10e30202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 68 · function

```
END_DEFINE_SPEC::__anon604b10e30202()
```

Лямбда AST · строки 68–272

```
67 Захват лямбды — [this]
69 Вызывает Describe("DumpToOverflow", [this]() { Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); }); Describe("when a chunks was previously Get", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); }); It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); }); }); }); })
107 Вызывает Describe("Put", [this]() { It("should query the chunk eviction policy.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TEST_EQUAL(MockChunkEvictionPolicy->RxQuery.Num(), 1); }); Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); Describe("when there are cleanable chunks", [this]() { BeforeEach([this]() { MockChunkEvictionPolicy->Cleanable = CleanableChunks; }); It("should release them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> ReleasedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkReleased, ReleasedChunks, [](const FMockMemoryChunkStoreStat::FChunkReleased& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(CleanableChunks, ReleasedChunks)); }); }); Describe("when there are bootable chunks", [this]() { BeforeEach([this]() { MockChunkEvictionPolicy->Bootable = BootableChunks; }); It("should boot them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> BootedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkBooted, BootedChunks, [](const FMockMemoryChunkStoreStat::FChunkBooted& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, BootedChunks)); }); It("should Put them to the overflow store.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, PutChunks)); }); }); }); })
167 Вызывает Describe("Get", [this]() { Describe("when no chunks were previously Put", [this]() { It("should return nullptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_NULL(MemoryChunkStore->Get(Chunk)); } }); }); Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should successfully return some chunks.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_NOT_NULL(MemoryChunkStore->Get(Chunk)); } }); Describe("when some chunk was previously Get", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); }); It("should return the chunk.", [this]() { TEST_NOT_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); Describe("when some chunk was previously Removed", [this]() { BeforeEach([this]() { MemoryChunkStore->Remove(SomeChunk); }); It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); Describe("when some chunk was previously Get and Removed", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); MemoryChunkStore->Remove(SomeChunk); }); It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); }); })
240 Вызывает Describe("Remove", [this]() { Describe("when no chunks were previously Put", [this]() { It("should return invalid ptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_FALSE(MemoryChunkStore->Remove(Chunk).IsValid()); } }); }); Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should return valid ptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_TRUE(MemoryChunkStore->Remove(Chunk).IsValid()); } }); }); })
```

<a id="sym-1501515"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 70 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302()
```

Лямбда AST · строки 70–105

```
69 Захват лямбды — [this]
71 Вызывает Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); }); Describe("when a chunks was previously Get", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); }); It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); }); }); })
```

<a id="sym-1501516"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 72 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402()
```

Лямбда AST · строки 72–104

```
71 Захват лямбды — [this]
73 Вызывает BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } })
81 Вызывает It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); })
89 Вызывает Describe("when a chunks was previously Get", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); }); It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); }); })
```

<a id="sym-1501517"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 74 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30502()
```

Лямбда AST · строки 74–79

```
73 Захват лямбды — [this]
75 Перебор — for (const FGuid& Chunk : SomeChunks)
77   Вызывает MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess()))
```

<a id="sym-1501518"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30602()
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [this]
83 Вызывает MemoryChunkStore->DumpToOverflow()
84 Объявляет — TSet<FGuid> PutChunks;
85 Вызывает Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); })
86 Вызывает TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks))
```

<a id="sym-1501519"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30602::__anon604b10e30702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 85 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30602::__anon604b10e30702(const FMockChunkStore::FPut& Call)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — []
85 Возвращает Call.Get<1>()
```

<a id="sym-1501520"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30802()
```

Лямбда AST · строки 90–103

```
89 Захват лямбды — [this]
91 Вызывает BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); })
96 Вызывает It("should Put all chunks to the overflow store.", [this]() { MemoryChunkStore->DumpToOverflow(); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks)); })
```

<a id="sym-1501521"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30802::__anon604b10e30902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30802::__anon604b10e30902()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [this]
93 Вызывает MemoryChunkStore->Get(SomeChunk)
```

<a id="sym-1501522"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30802::__anon604b10e30a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 97 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30802::__anon604b10e30a02()
```

Лямбда AST · строки 97–102

```
96 Захват лямбды — [this]
98 Вызывает MemoryChunkStore->DumpToOverflow()
99 Объявляет — TSet<FGuid> PutChunks;
100 Вызывает Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); })
101 Вызывает TEST_TRUE(SetsAreEqual(SomeChunks, PutChunks))
```

<a id="sym-1501523"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30802::__anon604b10e30a02::__anon604b10e30b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 100 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30302::__anon604b10e30402::__anon604b10e30802::__anon604b10e30a02::__anon604b10e30b02(const FMockChunkStore::FPut& Call)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает Call.Get<1>()
```

<a id="sym-1501524"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 108 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02()
```

Лямбда AST · строки 108–165

```
107 Захват лямбды — [this]
109 Вызывает It("should query the chunk eviction policy.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TEST_EQUAL(MockChunkEvictionPolicy->RxQuery.Num(), 1); })
115 Вызывает Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); Describe("when there are cleanable chunks", [this]() { BeforeEach([this]() { MockChunkEvictionPolicy->Cleanable = CleanableChunks; }); It("should release them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> ReleasedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkReleased, ReleasedChunks, [](const FMockMemoryChunkStoreStat::FChunkReleased& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(CleanableChunks, ReleasedChunks)); }); }); Describe("when there are bootable chunks", [this]() { BeforeEach([this]() { MockChunkEvictionPolicy->Bootable = BootableChunks; }); It("should boot them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> BootedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkBooted, BootedChunks, [](const FMockMemoryChunkStoreStat::FChunkBooted& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, BootedChunks)); }); It("should Put them to the overflow store.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, PutChunks)); }); }); })
```

<a id="sym-1501525"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 110 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30d02()
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this]
111 Вызывает MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess()))
112 Вызывает TEST_EQUAL(MockChunkEvictionPolicy->RxQuery.Num(), 1)
```

<a id="sym-1501526"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 116 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02()
```

Лямбда AST · строки 116–164

```
115 Захват лямбды — [this]
117 Вызывает BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } })
125 Вызывает Describe("when there are cleanable chunks", [this]() { BeforeEach([this]() { MockChunkEvictionPolicy->Cleanable = CleanableChunks; }); It("should release them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> ReleasedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkReleased, ReleasedChunks, [](const FMockMemoryChunkStoreStat::FChunkReleased& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(CleanableChunks, ReleasedChunks)); }); })
141 Вызывает Describe("when there are bootable chunks", [this]() { BeforeEach([this]() { MockChunkEvictionPolicy->Bootable = BootableChunks; }); It("should boot them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> BootedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkBooted, BootedChunks, [](const FMockMemoryChunkStoreStat::FChunkBooted& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, BootedChunks)); }); It("should Put them to the overflow store.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, PutChunks)); }); })
```

<a id="sym-1501527"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e30f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 118 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e30f02()
```

Лямбда AST · строки 118–123

```
117 Захват лямбды — [this]
119 Перебор — for (const FGuid& Chunk : SomeChunks)
121   Вызывает MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess()))
```

<a id="sym-1501528"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 126 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31002()
```

Лямбда AST · строки 126–139

```
125 Захват лямбды — [this]
127 Вызывает BeforeEach([this]() { MockChunkEvictionPolicy->Cleanable = CleanableChunks; })
132 Вызывает It("should release them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> ReleasedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkReleased, ReleasedChunks, [](const FMockMemoryChunkStoreStat::FChunkReleased& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(CleanableChunks, ReleasedChunks)); })
```

<a id="sym-1501529"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31002::__anon604b10e31102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 128 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31002::__anon604b10e31102()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Записывает в MockChunkEvictionPolicy->Cleanable значение CleanableChunks
```

<a id="sym-1501530"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31002::__anon604b10e31202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 133 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31002::__anon604b10e31202()
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [this]
134 Вызывает MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess()))
135 Объявляет — TSet<FGuid> ReleasedChunks;
136 Вызывает Algo::Transform(MockMemoryChunkStoreStat->RxChunkReleased, ReleasedChunks, [](const FMockMemoryChunkStoreStat::FChunkReleased& Call) { return Call.Get<1>(); })
137 Вызывает TEST_TRUE(SetsAreEqual(CleanableChunks, ReleasedChunks))
```

<a id="sym-1501531"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31002::__anon604b10e31202::__anon604b10e31302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 136 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31002::__anon604b10e31202::__anon604b10e31302(const FMockMemoryChunkStoreStat::FChunkReleased& Call)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Возвращает Call.Get<1>()
```

<a id="sym-1501532"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 142 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402()
```

Лямбда AST · строки 142–163

```
141 Захват лямбды — [this]
143 Вызывает BeforeEach([this]() { MockChunkEvictionPolicy->Bootable = BootableChunks; })
148 Вызывает It("should boot them.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> BootedChunks; Algo::Transform(MockMemoryChunkStoreStat->RxChunkBooted, BootedChunks, [](const FMockMemoryChunkStoreStat::FChunkBooted& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, BootedChunks)); })
156 Вызывает It("should Put them to the overflow store.", [this]() { MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); TSet<FGuid> PutChunks; Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); }); TEST_TRUE(SetsAreEqual(BootableChunks, PutChunks)); })
```

<a id="sym-1501533"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 144 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31502()
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [this]
145 Записывает в MockChunkEvictionPolicy->Bootable значение BootableChunks
```

<a id="sym-1501534"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 149 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31602()
```

Лямбда AST · строки 149–154

```
148 Захват лямбды — [this]
150 Вызывает MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess()))
151 Объявляет — TSet<FGuid> BootedChunks;
152 Вызывает Algo::Transform(MockMemoryChunkStoreStat->RxChunkBooted, BootedChunks, [](const FMockMemoryChunkStoreStat::FChunkBooted& Call) { return Call.Get<1>(); })
153 Вызывает TEST_TRUE(SetsAreEqual(BootableChunks, BootedChunks))
```

<a id="sym-1501535"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31602::__anon604b10e31702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 152 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31602::__anon604b10e31702(const FMockMemoryChunkStoreStat::FChunkBooted& Call)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Возвращает Call.Get<1>()
```

<a id="sym-1501536"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 157 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31802()
```

Лямбда AST · строки 157–162

```
156 Захват лямбды — [this]
158 Вызывает MemoryChunkStore->Put(SomeChunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess()))
159 Объявляет — TSet<FGuid> PutChunks;
160 Вызывает Algo::Transform(FakeChunkStore->RxPut, PutChunks, [](const FMockChunkStore::FPut& Call) { return Call.Get<1>(); })
161 Вызывает TEST_TRUE(SetsAreEqual(BootableChunks, PutChunks))
```

<a id="sym-1501537"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31802::__anon604b10e31902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 160 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e30c02::__anon604b10e30e02::__anon604b10e31402::__anon604b10e31802::__anon604b10e31902(const FMockChunkStore::FPut& Call)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает Call.Get<1>()
```

<a id="sym-1501538"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 168 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02()
```

Лямбда AST · строки 168–238

```
167 Захват лямбды — [this]
169 Вызывает Describe("when no chunks were previously Put", [this]() { It("should return nullptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_NULL(MemoryChunkStore->Get(Chunk)); } }); })
180 Вызывает Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should successfully return some chunks.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_NOT_NULL(MemoryChunkStore->Get(Chunk)); } }); Describe("when some chunk was previously Get", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); }); It("should return the chunk.", [this]() { TEST_NOT_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); Describe("when some chunk was previously Removed", [this]() { BeforeEach([this]() { MemoryChunkStore->Remove(SomeChunk); }); It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); Describe("when some chunk was previously Get and Removed", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); MemoryChunkStore->Remove(SomeChunk); }); It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); }); }); })
```

<a id="sym-1501539"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 170 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31b02()
```

Лямбда AST · строки 170–178

```
169 Захват лямбды — [this]
171 Вызывает It("should return nullptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_NULL(MemoryChunkStore->Get(Chunk)); } })
```

<a id="sym-1501540"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31b02::__anon604b10e31c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 172 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31b02::__anon604b10e31c02()
```

Лямбда AST · строки 172–177

```
171 Захват лямбды — [this]
173 Перебор — for (const FGuid& Chunk : SomeChunks)
175   Вызывает TEST_NULL(MemoryChunkStore->Get(Chunk))
```

<a id="sym-1501541"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 181 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02()
```

Лямбда AST · строки 181–237

```
180 Захват лямбды — [this]
182 Вызывает BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } })
190 Вызывает It("should successfully return some chunks.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_NOT_NULL(MemoryChunkStore->Get(Chunk)); } })
198 Вызывает Describe("when some chunk was previously Get", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); }); It("should return the chunk.", [this]() { TEST_NOT_NULL(MemoryChunkStore->Get(SomeChunk)); }); })
211 Вызывает Describe("when some chunk was previously Removed", [this]() { BeforeEach([this]() { MemoryChunkStore->Remove(SomeChunk); }); It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); }); })
224 Вызывает Describe("when some chunk was previously Get and Removed", [this]() { BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); MemoryChunkStore->Remove(SomeChunk); }); It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); }); })
```

<a id="sym-1501542"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e31e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 183 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e31e02()
```

Лямбда AST · строки 183–188

```
182 Захват лямбды — [this]
184 Перебор — for (const FGuid& Chunk : SomeChunks)
186   Вызывает MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess()))
```

<a id="sym-1501543"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e31f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 191 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e31f02()
```

Лямбда AST · строки 191–196

```
190 Захват лямбды — [this]
192 Перебор — for (const FGuid& Chunk : SomeChunks)
194   Вызывает TEST_NOT_NULL(MemoryChunkStore->Get(Chunk))
```

<a id="sym-1501544"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 199 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32002()
```

Лямбда AST · строки 199–209

```
198 Захват лямбды — [this]
200 Вызывает BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); })
205 Вызывает It("should return the chunk.", [this]() { TEST_NOT_NULL(MemoryChunkStore->Get(SomeChunk)); })
```

<a id="sym-1501545"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32002::__anon604b10e32102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 201 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32002::__anon604b10e32102()
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [this]
202 Вызывает MemoryChunkStore->Get(SomeChunk)
```

<a id="sym-1501546"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32002::__anon604b10e32202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 206 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32002::__anon604b10e32202()
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [this]
207 Вызывает TEST_NOT_NULL(MemoryChunkStore->Get(SomeChunk))
```

<a id="sym-1501547"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 212 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32302()
```

Лямбда AST · строки 212–222

```
211 Захват лямбды — [this]
213 Вызывает BeforeEach([this]() { MemoryChunkStore->Remove(SomeChunk); })
218 Вызывает It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); })
```

<a id="sym-1501548"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32302::__anon604b10e32402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 214 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32302::__anon604b10e32402()
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [this]
215 Вызывает MemoryChunkStore->Remove(SomeChunk)
```

<a id="sym-1501549"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32302::__anon604b10e32502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 219 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32302::__anon604b10e32502()
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [this]
220 Вызывает TEST_NULL(MemoryChunkStore->Get(SomeChunk))
```

<a id="sym-1501550"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 225 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32602()
```

Лямбда AST · строки 225–236

```
224 Захват лямбды — [this]
226 Вызывает BeforeEach([this]() { MemoryChunkStore->Get(SomeChunk); MemoryChunkStore->Remove(SomeChunk); })
232 Вызывает It("should return nullptr.", [this]() { TEST_NULL(MemoryChunkStore->Get(SomeChunk)); })
```

<a id="sym-1501551"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32602::__anon604b10e32702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 227 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32602::__anon604b10e32702()
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [this]
228 Вызывает MemoryChunkStore->Get(SomeChunk)
229 Вызывает MemoryChunkStore->Remove(SomeChunk)
```

<a id="sym-1501552"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32602::__anon604b10e32802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 233 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e31a02::__anon604b10e31d02::__anon604b10e32602::__anon604b10e32802()
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this]
234 Вызывает TEST_NULL(MemoryChunkStore->Get(SomeChunk))
```

<a id="sym-1501553"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 241 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902()
```

Лямбда AST · строки 241–271

```
240 Захват лямбды — [this]
242 Вызывает Describe("when no chunks were previously Put", [this]() { It("should return invalid ptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_FALSE(MemoryChunkStore->Remove(Chunk).IsValid()); } }); })
253 Вызывает Describe("when some chunks were previously Put", [this]() { BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } }); It("should return valid ptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_TRUE(MemoryChunkStore->Remove(Chunk).IsValid()); } }); })
```

<a id="sym-1501554"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 243 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32a02()
```

Лямбда AST · строки 243–251

```
242 Захват лямбды — [this]
244 Вызывает It("should return invalid ptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_FALSE(MemoryChunkStore->Remove(Chunk).IsValid()); } })
```

<a id="sym-1501555"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32a02::__anon604b10e32b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 245 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32a02::__anon604b10e32b02()
```

Лямбда AST · строки 245–250

```
244 Захват лямбды — [this]
246 Перебор — for (const FGuid& Chunk : SomeChunks)
248   Вызывает TEST_FALSE(MemoryChunkStore->Remove(Chunk).IsValid())
```

<a id="sym-1501556"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 254 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32c02()
```

Лямбда AST · строки 254–270

```
253 Захват лямбды — [this]
255 Вызывает BeforeEach([this]() { for (const FGuid& Chunk : SomeChunks) { MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess())); } })
263 Вызывает It("should return valid ptr for each call.", [this]() { for (const FGuid& Chunk : SomeChunks) { TEST_TRUE(MemoryChunkStore->Remove(Chunk).IsValid()); } })
```

<a id="sym-1501557"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32c02::__anon604b10e32d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 256 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32c02::__anon604b10e32d02()
```

Лямбда AST · строки 256–261

```
255 Захват лямбды — [this]
257 Перебор — for (const FGuid& Chunk : SomeChunks)
259   Вызывает MemoryChunkStore->Put(Chunk, TUniquePtr<IChunkDataAccess>(new FFakeChunkDataAccess()))
```

<a id="sym-1501558"></a>

## END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32c02::__anon604b10e32e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 264 · function

```
END_DEFINE_SPEC::__anon604b10e30202::__anon604b10e32902::__anon604b10e32c02::__anon604b10e32e02()
```

Лямбда AST · строки 264–269

```
263 Захват лямбды — [this]
265 Перебор — for (const FGuid& Chunk : SomeChunks)
267   Вызывает TEST_TRUE(MemoryChunkStore->Remove(Chunk).IsValid())
```

<a id="sym-1501559"></a>

## END_DEFINE_SPEC::__anon604b10e32f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/MemoryChunkStore.spec.cpp, строка 275 · function

```
END_DEFINE_SPEC::__anon604b10e32f02()
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [this]
276 Вызывает MemoryChunkStore.Reset()
```

<a id="sym-1501560"></a>

## AdvanceTime

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 15 · prototype

```
void AdvanceTime(double Seconds)
```

Комментарий исходника

```
Test helpers.
```

<a id="sym-1501561"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 16 · function

```
END_DEFINE_SPEC(FProcessTimerSpec)
```

Границы Ctags · строки 16–257

```
20 Объявляет — using namespace BuildPatchServices;
23 Вызывает BeforeEach([this]() { FMockCyclesProvider::Reset(); ProcessTimer.Reset(new FTestProcessTimer()); })
29 Вызывает Describe("ProcessTimer", [this]() { Describe("GetSeconds", [this]() { It("should initially return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); Describe("when started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(true); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); }); }); }); }); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("and 4 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(4.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); }); }); }); }); }); }); }); Describe("when paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(true); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 2.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0); }); }); }); }); }); }); }); })
252 Вызывает AfterEach([this]() { FMockCyclesProvider::Reset(); ProcessTimer.Reset(); })
```

<a id="sym-1501562"></a>

## END_DEFINE_SPEC::__anon90cceca40102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 24 · function

```
END_DEFINE_SPEC::__anon90cceca40102()
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — [this]
25 Вызывает FMockCyclesProvider::Reset()
26 Вызывает ProcessTimer.Reset(new FTestProcessTimer())
```

<a id="sym-1501563"></a>

## END_DEFINE_SPEC::__anon90cceca40202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 30 · function

```
END_DEFINE_SPEC::__anon90cceca40202()
```

Лямбда AST · строки 30–250

```
29 Захват лямбды — [this]
31 Вызывает Describe("GetSeconds", [this]() { It("should initially return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); Describe("when started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(true); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); }); }); }); }); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("and 4 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(4.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); }); }); }); }); }); }); }); Describe("when paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(true); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 2.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0); }); }); }); }); }); }); })
```

<a id="sym-1501564"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 32 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302()
```

Лямбда AST · строки 32–249

```
31 Захват лямбды — [this]
33 Вызывает It("should initially return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); })
38 Вызывает Describe("when started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(true); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); }); }); }); }); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("and 4 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(4.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); }); }); }); }); }); }); })
187 Вызывает Describe("when paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(true); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 2.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0); }); }); }); }); }); })
```

<a id="sym-1501565"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 34 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40402()
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [this]
35 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0)
```

<a id="sym-1501566"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 39 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502()
```

Лямбда AST · строки 39–185

```
38 Захват лямбды — [this]
40 Вызывает BeforeEach([this]() { ProcessTimer->Start(); })
45 Вызывает Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(true); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); }); }); }); }); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("and 4 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(4.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); }); }); }); }); }); })
```

<a id="sym-1501567"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 41 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40602()
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this]
42 Вызывает ProcessTimer->Start()
```

<a id="sym-1501568"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 46 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702()
```

Лямбда AST · строки 46–184

```
45 Захват лямбды — [this]
47 Вызывает BeforeEach([this]() { AdvanceTime(3.0); })
52 Вызывает It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); })
57 Вызывает Describe("then paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(true); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); }); }); }); }); })
125 Вызывает Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("and 4 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(4.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); }); }); }); }); })
```

<a id="sym-1501569"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 48 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40802()
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [this]
49 Вызывает AdvanceTime(3.0)
```

<a id="sym-1501570"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40902()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0)
```

<a id="sym-1501571"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 58 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02()
```

Лямбда AST · строки 58–123

```
57 Захват лямбды — [this]
59 Вызывает BeforeEach([this]() { ProcessTimer->SetPause(true); })
64 Вызывает Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); }); }); }); })
```

<a id="sym-1501572"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 60 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40b02()
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Вызывает ProcessTimer->SetPause(true)
```

<a id="sym-1501573"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 65 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02()
```

Лямбда AST · строки 65–122

```
64 Захват лямбды — [this]
66 Вызывает BeforeEach([this]() { AdvanceTime(2.0); })
71 Вызывает It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); })
76 Вызывает Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); })
89 Вызывает Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); }); }); })
```

<a id="sym-1501574"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 67 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40d02()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [this]
68 Вызывает AdvanceTime(2.0)
```

<a id="sym-1501575"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 72 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40e02()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0)
```

<a id="sym-1501576"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 77 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40f02()
```

Лямбда AST · строки 77–87

```
76 Захват лямбды — [this]
78 Вызывает BeforeEach([this]() { ProcessTimer->Stop(); })
83 Вызывает It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); })
```

<a id="sym-1501577"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40f02::__anon90cceca41002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40f02::__anon90cceca41002()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Вызывает ProcessTimer->Stop()
```

<a id="sym-1501578"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40f02::__anon90cceca41102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 84 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca40f02::__anon90cceca41102()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0)
```

<a id="sym-1501579"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202()
```

Лямбда AST · строки 90–121

```
89 Захват лямбды — [this]
91 Вызывает BeforeEach([this]() { ProcessTimer->SetPause(false); })
96 Вызывает Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); }); })
```

<a id="sym-1501580"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41302()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [this]
93 Вызывает ProcessTimer->SetPause(false)
```

<a id="sym-1501581"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 97 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402()
```

Лямбда AST · строки 97–120

```
96 Захват лямбды — [this]
98 Вызывает BeforeEach([this]() { AdvanceTime(2.0); })
103 Вызывает It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); })
108 Вызывает Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); }); })
```

<a id="sym-1501582"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 99 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41502()
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this]
100 Вызывает AdvanceTime(2.0)
```

<a id="sym-1501583"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 104 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41602()
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this]
105 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0)
```

<a id="sym-1501584"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41702()
```

Лямбда AST · строки 109–119

```
108 Захват лямбды — [this]
110 Вызывает BeforeEach([this]() { ProcessTimer->Stop(); })
115 Вызывает It("should return 5.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0); })
```

<a id="sym-1501585"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41702::__anon90cceca41802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 111 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41702::__anon90cceca41802()
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this]
112 Вызывает ProcessTimer->Stop()
```

<a id="sym-1501586"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41702::__anon90cceca41902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 116 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca40a02::__anon90cceca40c02::__anon90cceca41202::__anon90cceca41402::__anon90cceca41702::__anon90cceca41902()
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this]
117 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 5.0)
```

<a id="sym-1501587"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 126 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02()
```

Лямбда AST · строки 126–183

```
125 Захват лямбды — [this]
127 Вызывает BeforeEach([this]() { ProcessTimer->Stop(); })
132 Вызывает It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); })
137 Вызывает Describe("and 4 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(4.0); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); }); Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); }); }); }); })
```

<a id="sym-1501588"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 128 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41b02()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Вызывает ProcessTimer->Stop()
```

<a id="sym-1501589"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 133 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41c02()
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [this]
134 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0)
```

<a id="sym-1501590"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 138 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02()
```

Лямбда AST · строки 138–182

```
137 Захват лямбды — [this]
139 Вызывает BeforeEach([this]() { AdvanceTime(4.0); })
144 Вызывает It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); })
149 Вызывает Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); }); })
162 Вызывает Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); }); }); })
```

<a id="sym-1501591"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca41e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 140 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca41e02()
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this]
141 Вызывает AdvanceTime(4.0)
```

<a id="sym-1501592"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca41f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 145 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca41f02()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
146 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0)
```

<a id="sym-1501593"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 150 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42002()
```

Лямбда AST · строки 150–160

```
149 Захват лямбды — [this]
151 Вызывает BeforeEach([this]() { ProcessTimer->Stop(); })
156 Вызывает It("should return 3.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0); })
```

<a id="sym-1501594"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42002::__anon90cceca42102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 152 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42002::__anon90cceca42102()
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [this]
153 Вызывает ProcessTimer->Stop()
```

<a id="sym-1501595"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42002::__anon90cceca42202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 157 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42002::__anon90cceca42202()
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [this]
158 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 3.0)
```

<a id="sym-1501596"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 163 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302()
```

Лямбда AST · строки 163–181

```
162 Захват лямбды — [this]
164 Вызывает BeforeEach([this]() { ProcessTimer->Start(); })
169 Вызывает Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); }); })
```

<a id="sym-1501597"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302::__anon90cceca42402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 165 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302::__anon90cceca42402()
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this]
166 Вызывает ProcessTimer->Start()
```

<a id="sym-1501598"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302::__anon90cceca42502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 170 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302::__anon90cceca42502()
```

Лямбда AST · строки 170–180

```
169 Захват лямбды — [this]
171 Вызывает BeforeEach([this]() { AdvanceTime(3.0); })
176 Вызывает It("should return 6.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0); })
```

<a id="sym-1501599"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302::__anon90cceca42502::__anon90cceca42602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 172 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302::__anon90cceca42502::__anon90cceca42602()
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [this]
173 Вызывает AdvanceTime(3.0)
```

<a id="sym-1501600"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302::__anon90cceca42502::__anon90cceca42702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 177 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca40502::__anon90cceca40702::__anon90cceca41a02::__anon90cceca41d02::__anon90cceca42302::__anon90cceca42502::__anon90cceca42702()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [this]
178 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 6.0)
```

<a id="sym-1501601"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 188 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802()
```

Лямбда AST · строки 188–248

```
187 Захват лямбды — [this]
189 Вызывает BeforeEach([this]() { ProcessTimer->SetPause(true); })
194 Вызывает Describe("then started", [this]() { BeforeEach([this]() { ProcessTimer->Start(); }); Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 2.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0); }); }); }); }); })
```

<a id="sym-1501602"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 190 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42902()
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this]
191 Вызывает ProcessTimer->SetPause(true)
```

<a id="sym-1501603"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 195 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02()
```

Лямбда AST · строки 195–247

```
194 Захват лямбды — [this]
196 Вызывает BeforeEach([this]() { ProcessTimer->Start(); })
201 Вызывает Describe("and 3 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(3.0); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); }); Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 2.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0); }); }); }); })
```

<a id="sym-1501604"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 197 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42b02()
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [this]
198 Вызывает ProcessTimer->Start()
```

<a id="sym-1501605"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 202 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02()
```

Лямбда AST · строки 202–246

```
201 Захват лямбды — [this]
203 Вызывает BeforeEach([this]() { AdvanceTime(3.0); })
208 Вызывает It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); })
213 Вызывает Describe("then stopped", [this]() { BeforeEach([this]() { ProcessTimer->Stop(); }); It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); }); })
226 Вызывает Describe("then un-paused", [this]() { BeforeEach([this]() { ProcessTimer->SetPause(false); }); Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 2.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0); }); }); })
```

<a id="sym-1501606"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 204 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42d02()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this]
205 Вызывает AdvanceTime(3.0)
```

<a id="sym-1501607"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 209 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42e02()
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this]
210 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0)
```

<a id="sym-1501608"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 214 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42f02()
```

Лямбда AST · строки 214–224

```
213 Захват лямбды — [this]
215 Вызывает BeforeEach([this]() { ProcessTimer->Stop(); })
220 Вызывает It("should return 0.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0); })
```

<a id="sym-1501609"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42f02::__anon90cceca43002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 216 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42f02::__anon90cceca43002()
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [this]
217 Вызывает ProcessTimer->Stop()
```

<a id="sym-1501610"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42f02::__anon90cceca43102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 221 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca42f02::__anon90cceca43102()
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [this]
222 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 0.0)
```

<a id="sym-1501611"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 227 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202()
```

Лямбда AST · строки 227–245

```
226 Захват лямбды — [this]
228 Вызывает BeforeEach([this]() { ProcessTimer->SetPause(false); })
233 Вызывает Describe("and 2 seconds have passed", [this]() { BeforeEach([this]() { AdvanceTime(2.0); }); It("should return 2.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0); }); })
```

<a id="sym-1501612"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202::__anon90cceca43302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 229 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202::__anon90cceca43302()
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [this]
230 Вызывает ProcessTimer->SetPause(false)
```

<a id="sym-1501613"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202::__anon90cceca43402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 234 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202::__anon90cceca43402()
```

Лямбда AST · строки 234–244

```
233 Захват лямбды — [this]
235 Вызывает BeforeEach([this]() { AdvanceTime(2.0); })
240 Вызывает It("should return 2.", [this]() { TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0); })
```

<a id="sym-1501614"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202::__anon90cceca43402::__anon90cceca43502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 236 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202::__anon90cceca43402::__anon90cceca43502()
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [this]
237 Вызывает AdvanceTime(2.0)
```

<a id="sym-1501615"></a>

## END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202::__anon90cceca43402::__anon90cceca43602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 241 · function

```
END_DEFINE_SPEC::__anon90cceca40202::__anon90cceca40302::__anon90cceca42802::__anon90cceca42a02::__anon90cceca42c02::__anon90cceca43202::__anon90cceca43402::__anon90cceca43602()
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Вызывает TEST_EQUAL(ProcessTimer->GetSeconds(), 2.0)
```

<a id="sym-1501616"></a>

## END_DEFINE_SPEC::__anon90cceca43702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 253 · function

```
END_DEFINE_SPEC::__anon90cceca43702()
```

Лямбда AST · строки 253–256

```
252 Захват лямбды — [this]
254 Вызывает FMockCyclesProvider::Reset()
255 Вызывает ProcessTimer.Reset()
```

<a id="sym-1501617"></a>

## FProcessTimerSpec::AdvanceTime

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/ProcessTimer.spec.cpp, строка 259 · function

```
void FProcessTimerSpec::AdvanceTime(double Seconds)
```

AST · строки 259–264

```
261 Объявляет — using namespace BuildPatchServices;
263 Обновляет FMockCyclesProvider::CurrentCycles операцией += с Seconds / FMockCyclesProvider::SecondsPerCycle
```

<a id="sym-1501618"></a>

## PauseFor

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 39 · prototype

```
TFuture<void> PauseFor(float Seconds)
```

Комментарий исходника

```
Test helpers.
```

<a id="sym-1501619"></a>

## MakeFileData

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 40 · prototype

```
void MakeFileData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501620"></a>

## TouchAllFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 41 · prototype

```
void TouchAllFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501621"></a>

## TouchSomeFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 42 · prototype

```
void TouchSomeFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501622"></a>

## CorruptSomeFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 43 · prototype

```
void CorruptSomeFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501623"></a>

## ResizeSomeFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 44 · prototype

```
void ResizeSomeFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501624"></a>

## StageSomeFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 45 · prototype

```
void StageSomeFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501625"></a>

## MakeUnit

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 46 · prototype

```
void MakeUnit(BuildPatchServices::EVerifyMode Mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501626"></a>

## LoadedFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 47 · prototype

```
TSet<FString> LoadedFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501627"></a>

## FilesSizeCheckedFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 48 · prototype

```
TSet<FString> FilesSizeCheckedFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1501628"></a>

## END_DEFINE_SPEC

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 49 · function

```
END_DEFINE_SPEC(FVerifierSpec)
```

Границы Ctags · строки 49–448

```
53 Объявляет — using namespace BuildPatchServices;
56 Вызывает FRollingHashConst::Init()
57 Записывает в VerifyDirectory значение TEXT("VerDir")
58 Записывает в StagedFileDirectory значение TEXT("StaFilDir")
59 Записывает в bHasPaused значение false
62 Вызывает BeforeEach([this]() { FakeFileSystem.Reset(new FFakeFileSystem()); FakeInstallerError.Reset(new FFakeInstallerError()); MockVerificationStat.Reset(new FMockVerifierStat()); MockManifest = MakeShareable(new FMockManifest()); ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef(), Tags) })); MakeFileData(); })
72 Вызывает xDescribe("Verifier", [this]() { Describe("Verify", [this]() { BeforeEach([this]() { TouchSomeFiles(); }); Describe("when SHA verifying all files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should load and SHA check all files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles)); }); }); Describe("when SHA verifying only touched files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::ShaVerifyTouchedFiles); }); It("should load and SHA check touched files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_TRUE(SetsAreEqual(LoadedFiles(), TouchedFiles)); }); }); Describe("when file size verifying all files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should check file size of all files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_EQUAL(LoadedFiles().Num(), 0); TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), AllFiles)); }); }); Describe("when file size verifying touched files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::FileSizeCheckTouchedFiles); }); It("should check file size of touched files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_EQUAL(LoadedFiles().Num(), 0); TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), TouchedFiles)); }); }); Describe("when verifying with SHA and some files are corrupt", [this]() { BeforeEach([this]() { TouchAllFiles(); CorruptSomeFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should provide some files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles)); }); }); Describe("when verifying by size and some files are corrupt", [this]() { BeforeEach([this]() { TouchAllFiles(); ResizeSomeFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should provide some files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles)); }); }); Describe("when some files were only staged", [this]() { BeforeEach([this]() { TouchAllFiles(); StageSomeFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("load staged files instead of installed files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles)); }); }); Describe("when there are multiple types of file errors", [this]() { Describe("when we are using SHA verify mode", [this]() { Describe("when the first error is a corruption", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return HashCheckFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::HashCheckFailed); }); }); Describe("the first error is missing file", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); }); Describe("the first error is a file failed to open", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskDataOpenFailure.Add(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return OpenFileFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::OpenFileFailed); }); }); Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); }); }); Describe("when we are using file size verify mode", [this]() { Describe("the first error is missing file", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); }); Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); }); }); }); }); Describe("SetPaused", [this]() { Describe("when verifying with SHA", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should delay the verification process.", [this]() { const float PauseTime = 0.15f; MockVerificationStat->OnFileCompletedFunc = [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }; Verifier->Verify(OutDatedFiles); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx) { double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); }); }); Describe("when verifying with size", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should delay the verification process.", [this]() { const float PauseTime = 0.15f; MockVerificationStat->OnFileCompletedFunc = [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }; Verifier->Verify(OutDatedFiles); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx) { double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); }); }); }); Describe("Abort", [this]() { Describe("when verifying with SHA", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should halt process and stop.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; Verifier->Verify(OutDatedFiles); TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num()); }); It("should return aborted.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::Aborted); }); }); Describe("when verifying by size", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should halt process and stop.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; Verifier->Verify(OutDatedFiles); TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num()); }); It("should return aborted.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::Aborted); }); }); }); })
434 Вызывает AfterEach([this]() { Verifier.Reset(); ManifestSet.Reset(); MockManifest.Reset(); MockVerificationStat.Reset(); FakeFileSystem.Reset(); AllFiles.Reset(); TouchedFiles.Reset(); Tags.Reset(); OutDatedFiles.Reset(); DiskFileToManifestFile.Reset(); bHasPaused = false; })
```

<a id="sym-1501629"></a>

## END_DEFINE_SPEC::__anon97d061400102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 63 · function

```
END_DEFINE_SPEC::__anon97d061400102()
```

Лямбда AST · строки 63–70

```
62 Захват лямбды — [this]
64 Вызывает FakeFileSystem.Reset(new FFakeFileSystem())
65 Вызывает FakeInstallerError.Reset(new FFakeInstallerError())
66 Вызывает MockVerificationStat.Reset(new FMockVerifierStat())
67 Записывает в MockManifest значение MakeShareable(new FMockManifest())
68 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create({ BuildPatchServices::FInstallerAction::MakeInstall(MockManifest.ToSharedRef(), Tags) }))
69 Вызывает MakeFileData()
```

<a id="sym-1501630"></a>

## END_DEFINE_SPEC::__anon97d061400202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 73 · function

```
END_DEFINE_SPEC::__anon97d061400202()
```

Лямбда AST · строки 73–432

```
72 Захват лямбды — [this]
74 Вызывает Describe("Verify", [this]() { BeforeEach([this]() { TouchSomeFiles(); }); Describe("when SHA verifying all files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should load and SHA check all files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles)); }); }); Describe("when SHA verifying only touched files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::ShaVerifyTouchedFiles); }); It("should load and SHA check touched files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_TRUE(SetsAreEqual(LoadedFiles(), TouchedFiles)); }); }); Describe("when file size verifying all files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should check file size of all files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_EQUAL(LoadedFiles().Num(), 0); TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), AllFiles)); }); }); Describe("when file size verifying touched files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::FileSizeCheckTouchedFiles); }); It("should check file size of touched files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_EQUAL(LoadedFiles().Num(), 0); TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), TouchedFiles)); }); }); Describe("when verifying with SHA and some files are corrupt", [this]() { BeforeEach([this]() { TouchAllFiles(); CorruptSomeFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should provide some files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles)); }); }); Describe("when verifying by size and some files are corrupt", [this]() { BeforeEach([this]() { TouchAllFiles(); ResizeSomeFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should provide some files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles)); }); }); Describe("when some files were only staged", [this]() { BeforeEach([this]() { TouchAllFiles(); StageSomeFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("load staged files instead of installed files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles)); }); }); Describe("when there are multiple types of file errors", [this]() { Describe("when we are using SHA verify mode", [this]() { Describe("when the first error is a corruption", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return HashCheckFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::HashCheckFailed); }); }); Describe("the first error is missing file", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); }); Describe("the first error is a file failed to open", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskDataOpenFailure.Add(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return OpenFileFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::OpenFileFailed); }); }); Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); }); }); Describe("when we are using file size verify mode", [this]() { Describe("the first error is missing file", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); }); Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); }); }); }); })
303 Вызывает Describe("SetPaused", [this]() { Describe("when verifying with SHA", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should delay the verification process.", [this]() { const float PauseTime = 0.15f; MockVerificationStat->OnFileCompletedFunc = [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }; Verifier->Verify(OutDatedFiles); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx) { double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); }); }); Describe("when verifying with size", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should delay the verification process.", [this]() { const float PauseTime = 0.15f; MockVerificationStat->OnFileCompletedFunc = [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }; Verifier->Verify(OutDatedFiles); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx) { double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); }); }); })
372 Вызывает Describe("Abort", [this]() { Describe("when verifying with SHA", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should halt process and stop.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; Verifier->Verify(OutDatedFiles); TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num()); }); It("should return aborted.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::Aborted); }); }); Describe("when verifying by size", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should halt process and stop.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; Verifier->Verify(OutDatedFiles); TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num()); }); It("should return aborted.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::Aborted); }); }); })
```

<a id="sym-1501631"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302()
```

Лямбда AST · строки 75–301

```
74 Захват лямбды — [this]
76 Вызывает BeforeEach([this]() { TouchSomeFiles(); })
81 Вызывает Describe("when SHA verifying all files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should load and SHA check all files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles)); }); })
96 Вызывает Describe("when SHA verifying only touched files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::ShaVerifyTouchedFiles); }); It("should load and SHA check touched files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_TRUE(SetsAreEqual(LoadedFiles(), TouchedFiles)); }); })
111 Вызывает Describe("when file size verifying all files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should check file size of all files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_EQUAL(LoadedFiles().Num(), 0); TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), AllFiles)); }); })
127 Вызывает Describe("when file size verifying touched files", [this]() { BeforeEach([this]() { MakeUnit(EVerifyMode::FileSizeCheckTouchedFiles); }); It("should check file size of touched files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_EQUAL(LoadedFiles().Num(), 0); TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), TouchedFiles)); }); })
143 Вызывает Describe("when verifying with SHA and some files are corrupt", [this]() { BeforeEach([this]() { TouchAllFiles(); CorruptSomeFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should provide some files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles)); }); })
159 Вызывает Describe("when verifying by size and some files are corrupt", [this]() { BeforeEach([this]() { TouchAllFiles(); ResizeSomeFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should provide some files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles)); }); })
175 Вызывает Describe("when some files were only staged", [this]() { BeforeEach([this]() { TouchAllFiles(); StageSomeFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("load staged files instead of installed files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles)); }); })
191 Вызывает Describe("when there are multiple types of file errors", [this]() { Describe("when we are using SHA verify mode", [this]() { Describe("when the first error is a corruption", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return HashCheckFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::HashCheckFailed); }); }); Describe("the first error is missing file", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); }); Describe("the first error is a file failed to open", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskDataOpenFailure.Add(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return OpenFileFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::OpenFileFailed); }); }); Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); }); }); Describe("when we are using file size verify mode", [this]() { Describe("the first error is missing file", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); }); Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); }); }); })
```

<a id="sym-1501632"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 77 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400402()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Вызывает TouchSomeFiles()
```

<a id="sym-1501633"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400502()
```

Лямбда AST · строки 82–94

```
81 Захват лямбды — [this]
83 Вызывает BeforeEach([this]() { MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
88 Вызывает It("should load and SHA check all files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles)); })
```

<a id="sym-1501634"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400502::__anon97d061400602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 84 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400502::__anon97d061400602()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501635"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400502::__anon97d061400702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 89 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400502::__anon97d061400702()
```

Лямбда AST · строки 89–93

```
88 Захват лямбды — [this]
90 Вызывает Verifier->Verify(OutDatedFiles)
91 Вызывает TEST_EQUAL(OutDatedFiles.Num(), 0)
92 Вызывает TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles))
```

<a id="sym-1501636"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 97 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400802()
```

Лямбда AST · строки 97–109

```
96 Захват лямбды — [this]
98 Вызывает BeforeEach([this]() { MakeUnit(EVerifyMode::ShaVerifyTouchedFiles); })
103 Вызывает It("should load and SHA check touched files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_TRUE(SetsAreEqual(LoadedFiles(), TouchedFiles)); })
```

<a id="sym-1501637"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400802::__anon97d061400902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 99 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400802::__anon97d061400902()
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this]
100 Вызывает MakeUnit(EVerifyMode::ShaVerifyTouchedFiles)
```

<a id="sym-1501638"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400802::__anon97d061400a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 104 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400802::__anon97d061400a02()
```

Лямбда AST · строки 104–108

```
103 Захват лямбды — [this]
105 Вызывает Verifier->Verify(OutDatedFiles)
106 Вызывает TEST_EQUAL(OutDatedFiles.Num(), 0)
107 Вызывает TEST_TRUE(SetsAreEqual(LoadedFiles(), TouchedFiles))
```

<a id="sym-1501639"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 112 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400b02()
```

Лямбда AST · строки 112–125

```
111 Захват лямбды — [this]
113 Вызывает BeforeEach([this]() { MakeUnit(EVerifyMode::FileSizeCheckAllFiles); })
118 Вызывает It("should check file size of all files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_EQUAL(LoadedFiles().Num(), 0); TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), AllFiles)); })
```

<a id="sym-1501640"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400b02::__anon97d061400c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400b02::__anon97d061400c02()
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [this]
115 Вызывает MakeUnit(EVerifyMode::FileSizeCheckAllFiles)
```

<a id="sym-1501641"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400b02::__anon97d061400d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 119 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400b02::__anon97d061400d02()
```

Лямбда AST · строки 119–124

```
118 Захват лямбды — [this]
120 Вызывает Verifier->Verify(OutDatedFiles)
121 Вызывает TEST_EQUAL(OutDatedFiles.Num(), 0)
122 Вызывает TEST_EQUAL(LoadedFiles().Num(), 0)
123 Вызывает TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), AllFiles))
```

<a id="sym-1501642"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 128 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400e02()
```

Лямбда AST · строки 128–141

```
127 Захват лямбды — [this]
129 Вызывает BeforeEach([this]() { MakeUnit(EVerifyMode::FileSizeCheckTouchedFiles); })
134 Вызывает It("should check file size of touched files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_EQUAL(OutDatedFiles.Num(), 0); TEST_EQUAL(LoadedFiles().Num(), 0); TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), TouchedFiles)); })
```

<a id="sym-1501643"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400e02::__anon97d061400f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 130 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400e02::__anon97d061400f02()
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this]
131 Вызывает MakeUnit(EVerifyMode::FileSizeCheckTouchedFiles)
```

<a id="sym-1501644"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400e02::__anon97d061401002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 135 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061400e02::__anon97d061401002()
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — [this]
136 Вызывает Verifier->Verify(OutDatedFiles)
137 Вызывает TEST_EQUAL(OutDatedFiles.Num(), 0)
138 Вызывает TEST_EQUAL(LoadedFiles().Num(), 0)
139 Вызывает TEST_TRUE(SetsAreEqual(FilesSizeCheckedFiles(), TouchedFiles))
```

<a id="sym-1501645"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 144 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401102()
```

Лямбда AST · строки 144–157

```
143 Захват лямбды — [this]
145 Вызывает BeforeEach([this]() { TouchAllFiles(); CorruptSomeFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
152 Вызывает It("should provide some files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles)); })
```

<a id="sym-1501646"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401102::__anon97d061401202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 146 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401102::__anon97d061401202()
```

Лямбда AST · строки 146–150

```
145 Захват лямбды — [this]
147 Вызывает TouchAllFiles()
148 Вызывает CorruptSomeFiles()
149 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501647"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401102::__anon97d061401302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 153 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401102::__anon97d061401302()
```

Лямбда AST · строки 153–156

```
152 Захват лямбды — [this]
154 Вызывает Verifier->Verify(OutDatedFiles)
155 Вызывает TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles))
```

<a id="sym-1501648"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 160 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401402()
```

Лямбда AST · строки 160–173

```
159 Захват лямбды — [this]
161 Вызывает BeforeEach([this]() { TouchAllFiles(); ResizeSomeFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); })
168 Вызывает It("should provide some files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles)); })
```

<a id="sym-1501649"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401402::__anon97d061401502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 162 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401402::__anon97d061401502()
```

Лямбда AST · строки 162–166

```
161 Захват лямбды — [this]
163 Вызывает TouchAllFiles()
164 Вызывает ResizeSomeFiles()
165 Вызывает MakeUnit(EVerifyMode::FileSizeCheckAllFiles)
```

<a id="sym-1501650"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401402::__anon97d061401602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 169 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401402::__anon97d061401602()
```

Лямбда AST · строки 169–172

```
168 Захват лямбды — [this]
170 Вызывает Verifier->Verify(OutDatedFiles)
171 Вызывает TEST_TRUE(SetsAreEqual(TSet<FString>(OutDatedFiles), SomeFiles))
```

<a id="sym-1501651"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 176 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401702()
```

Лямбда AST · строки 176–189

```
175 Захват лямбды — [this]
177 Вызывает BeforeEach([this]() { TouchAllFiles(); StageSomeFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
184 Вызывает It("load staged files instead of installed files.", [this]() { Verifier->Verify(OutDatedFiles); TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles)); })
```

<a id="sym-1501652"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401702::__anon97d061401802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401702::__anon97d061401802()
```

Лямбда AST · строки 178–182

```
177 Захват лямбды — [this]
179 Вызывает TouchAllFiles()
180 Вызывает StageSomeFiles()
181 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501653"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401702::__anon97d061401902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 185 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401702::__anon97d061401902()
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — [this]
186 Вызывает Verifier->Verify(OutDatedFiles)
187 Вызывает TEST_TRUE(SetsAreEqual(LoadedFiles(), AllFiles))
```

<a id="sym-1501654"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 192 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02()
```

Лямбда AST · строки 192–300

```
191 Захват лямбды — [this]
193 Вызывает Describe("when we are using SHA verify mode", [this]() { Describe("when the first error is a corruption", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return HashCheckFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::HashCheckFailed); }); }); Describe("the first error is missing file", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); }); Describe("the first error is a file failed to open", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskDataOpenFailure.Add(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return OpenFileFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::OpenFileFailed); }); }); Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); }); })
264 Вызывает Describe("when we are using file size verify mode", [this]() { Describe("the first error is missing file", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); }); Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); }); })
```

<a id="sym-1501655"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 194 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02()
```

Лямбда AST · строки 194–262

```
193 Захват лямбды — [this]
195 Вызывает Describe("when the first error is a corruption", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return HashCheckFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::HashCheckFailed); }); })
212 Вызывает Describe("the first error is missing file", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); })
229 Вызывает Describe("the first error is a file failed to open", [this]() { BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskDataOpenFailure.Add(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return OpenFileFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::OpenFileFailed); }); })
246 Вызывает Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); })
```

<a id="sym-1501656"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 196 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401c02()
```

Лямбда AST · строки 196–210

```
195 Захват лямбды — [this]
197 Вызывает BeforeEach([this]() { CorruptSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
205 Вызывает It("will return HashCheckFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::HashCheckFailed); })
```

<a id="sym-1501657"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401c02::__anon97d061401d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 198 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401c02::__anon97d061401d02()
```

Лямбда AST · строки 198–203

```
197 Захват лямбды — [this]
199 Вызывает CorruptSomeFiles()
200 Объявляет — const FString LastFile = VerifyDirectory / SomeFiles.Array().Last();
201 Вызывает FakeFileSystem->DiskData.Remove(LastFile)
202 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501658"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401c02::__anon97d061401e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 206 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401c02::__anon97d061401e02()
```

Лямбда AST · строки 206–209

```
205 Захват лямбды — [this]
207 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles);
208 Вызывает TEST_EQUAL(VerifyResult, EVerifyResult::HashCheckFailed)
```

<a id="sym-1501659"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 213 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401f02()
```

Лямбда AST · строки 213–227

```
212 Захват лямбды — [this]
214 Вызывает BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
222 Вызывает It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); })
```

<a id="sym-1501660"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401f02::__anon97d061402002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 215 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401f02::__anon97d061402002()
```

Лямбда AST · строки 215–220

```
214 Захват лямбды — [this]
216 Вызывает CorruptSomeFiles()
217 Объявляет — const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator();
218 Вызывает FakeFileSystem->DiskData.Remove(FirstFile)
219 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501661"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401f02::__anon97d061402102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 223 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061401f02::__anon97d061402102()
```

Лямбда AST · строки 223–226

```
222 Захват лямбды — [this]
224 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles);
225 Вызывает TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing)
```

<a id="sym-1501662"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 230 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402202()
```

Лямбда AST · строки 230–244

```
229 Захват лямбды — [this]
231 Вызывает BeforeEach([this]() { CorruptSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskDataOpenFailure.Add(FirstFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
239 Вызывает It("will return OpenFileFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::OpenFileFailed); })
```

<a id="sym-1501663"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402202::__anon97d061402302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 232 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402202::__anon97d061402302()
```

Лямбда AST · строки 232–237

```
231 Захват лямбды — [this]
233 Вызывает CorruptSomeFiles()
234 Объявляет — const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator();
235 Вызывает FakeFileSystem->DiskDataOpenFailure.Add(FirstFile)
236 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501664"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402202::__anon97d061402402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 240 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402202::__anon97d061402402()
```

Лямбда AST · строки 240–243

```
239 Захват лямбды — [this]
241 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles);
242 Вызывает TEST_EQUAL(VerifyResult, EVerifyResult::OpenFileFailed)
```

<a id="sym-1501665"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 247 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402502()
```

Лямбда AST · строки 247–261

```
246 Захват лямбды — [this]
248 Вызывает BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
256 Вызывает It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); })
```

<a id="sym-1501666"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402502::__anon97d061402602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 249 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402502::__anon97d061402602()
```

Лямбда AST · строки 249–254

```
248 Захват лямбды — [this]
250 Вызывает ResizeSomeFiles()
251 Объявляет — const FString LastFile = VerifyDirectory / SomeFiles.Array().Last();
252 Вызывает FakeFileSystem->DiskData.Remove(LastFile)
253 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501667"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402502::__anon97d061402702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 257 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061401b02::__anon97d061402502::__anon97d061402702()
```

Лямбда AST · строки 257–260

```
256 Захват лямбды — [this]
258 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles);
259 Вызывает TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed)
```

<a id="sym-1501668"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 265 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802()
```

Лямбда AST · строки 265–299

```
264 Захват лямбды — [this]
266 Вызывает Describe("the first error is missing file", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); }); })
283 Вызывает Describe("the first error is file was the wrong size", [this]() { BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); }); })
```

<a id="sym-1501669"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 267 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402902()
```

Лямбда AST · строки 267–281

```
266 Захват лямбды — [this]
268 Вызывает BeforeEach([this]() { ResizeSomeFiles(); const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator(); FakeFileSystem->DiskData.Remove(FirstFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); })
276 Вызывает It("will return FileMissing.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing); })
```

<a id="sym-1501670"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402902::__anon97d061402a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 269 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402902::__anon97d061402a02()
```

Лямбда AST · строки 269–274

```
268 Захват лямбды — [this]
270 Вызывает ResizeSomeFiles()
271 Объявляет — const FString FirstFile = VerifyDirectory / *SomeFiles.CreateIterator();
272 Вызывает FakeFileSystem->DiskData.Remove(FirstFile)
273 Вызывает MakeUnit(EVerifyMode::FileSizeCheckAllFiles)
```

<a id="sym-1501671"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402902::__anon97d061402b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 277 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402902::__anon97d061402b02()
```

Лямбда AST · строки 277–280

```
276 Захват лямбды — [this]
278 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles);
279 Вызывает TEST_EQUAL(VerifyResult, EVerifyResult::FileMissing)
```

<a id="sym-1501672"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 284 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402c02()
```

Лямбда AST · строки 284–298

```
283 Захват лямбды — [this]
285 Вызывает BeforeEach([this]() { ResizeSomeFiles(); const FString LastFile = VerifyDirectory / SomeFiles.Array().Last(); FakeFileSystem->DiskData.Remove(LastFile); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); })
293 Вызывает It("will return FileSizeFailed.", [this]() { EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed); })
```

<a id="sym-1501673"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402c02::__anon97d061402d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 286 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402c02::__anon97d061402d02()
```

Лямбда AST · строки 286–291

```
285 Захват лямбды — [this]
287 Вызывает ResizeSomeFiles()
288 Объявляет — const FString LastFile = VerifyDirectory / SomeFiles.Array().Last();
289 Вызывает FakeFileSystem->DiskData.Remove(LastFile)
290 Вызывает MakeUnit(EVerifyMode::FileSizeCheckAllFiles)
```

<a id="sym-1501674"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402c02::__anon97d061402e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 294 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061400302::__anon97d061401a02::__anon97d061402802::__anon97d061402c02::__anon97d061402e02()
```

Лямбда AST · строки 294–297

```
293 Захват лямбды — [this]
295 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles);
296 Вызывает TEST_EQUAL(VerifyResult, EVerifyResult::FileSizeFailed)
```

<a id="sym-1501675"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 304 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02()
```

Лямбда AST · строки 304–370

```
303 Захват лямбды — [this]
305 Вызывает Describe("when verifying with SHA", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should delay the verification process.", [this]() { const float PauseTime = 0.15f; MockVerificationStat->OnFileCompletedFunc = [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }; Verifier->Verify(OutDatedFiles); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx) { double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); }); })
338 Вызывает Describe("when verifying with size", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should delay the verification process.", [this]() { const float PauseTime = 0.15f; MockVerificationStat->OnFileCompletedFunc = [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }; Verifier->Verify(OutDatedFiles); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx) { double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); }); })
```

<a id="sym-1501676"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 306 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403002()
```

Лямбда AST · строки 306–336

```
305 Захват лямбды — [this]
307 Вызывает BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
313 Вызывает It("should delay the verification process.", [this]() { const float PauseTime = 0.15f; MockVerificationStat->OnFileCompletedFunc = [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }; Verifier->Verify(OutDatedFiles); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx) { double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); })
```

<a id="sym-1501677"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403002::__anon97d061403102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 308 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403002::__anon97d061403102()
```

Лямбда AST · строки 308–311

```
307 Захват лямбды — [this]
309 Вызывает TouchAllFiles()
310 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501678"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403002::__anon97d061403202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 314 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403002::__anon97d061403202()
```

Лямбда AST · строки 314–335

```
313 Захват лямбды — [this]
315 Объявляет — const float PauseTime = 0.15f;
316 Записывает в MockVerificationStat->OnFileCompletedFunc значение [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }
324 Вызывает Verifier->Verify(OutDatedFiles)
325 Объявляет — double LongestDelay = 0.0f;
326 Цикл — for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx)
328   Объявляет — double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>();
329   Если (ThisDelay > LongestDelay)
331     Записывает в LongestDelay значение ThisDelay
334 Вызывает TEST_TRUE(LongestDelay >= PauseTime)
```

<a id="sym-1501679"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403002::__anon97d061403202::__anon97d061403302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 317 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403002::__anon97d061403202::__anon97d061403302(const FString&, EVerifyResult)
```

Лямбда AST · строки 317–323

```
316 Захват лямбды — [this, PauseTime]
318 Если (!bHasPaused)
320   Записывает в bHasPaused значение true
321   Вызывает PauseFor(PauseTime)
```

<a id="sym-1501680"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 339 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403402()
```

Лямбда AST · строки 339–369

```
338 Захват лямбды — [this]
340 Вызывает BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); })
346 Вызывает It("should delay the verification process.", [this]() { const float PauseTime = 0.15f; MockVerificationStat->OnFileCompletedFunc = [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }; Verifier->Verify(OutDatedFiles); double LongestDelay = 0.0f; for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx) { double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>(); if (ThisDelay > LongestDelay) { LongestDelay = ThisDelay; } } TEST_TRUE(LongestDelay >= PauseTime); })
```

<a id="sym-1501681"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403402::__anon97d061403502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 341 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403402::__anon97d061403502()
```

Лямбда AST · строки 341–344

```
340 Захват лямбды — [this]
342 Вызывает TouchAllFiles()
343 Вызывает MakeUnit(EVerifyMode::FileSizeCheckAllFiles)
```

<a id="sym-1501682"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403402::__anon97d061403602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 347 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403402::__anon97d061403602()
```

Лямбда AST · строки 347–368

```
346 Захват лямбды — [this]
348 Объявляет — const float PauseTime = 0.15f;
349 Записывает в MockVerificationStat->OnFileCompletedFunc значение [this, PauseTime](const FString&, EVerifyResult) { if (!bHasPaused) { bHasPaused = true; PauseFor(PauseTime); } }
357 Вызывает Verifier->Verify(OutDatedFiles)
358 Объявляет — double LongestDelay = 0.0f;
359 Цикл — for (int32 Idx = 1; Idx < MockVerificationStat->RxOnFileStarted.Num(); ++Idx)
361   Объявляет — double ThisDelay = MockVerificationStat->RxOnFileStarted[Idx].Get<0>() - MockVerificationStat->RxOnFileStarted[Idx - 1].Get<0>();
362   Если (ThisDelay > LongestDelay)
364     Записывает в LongestDelay значение ThisDelay
367 Вызывает TEST_TRUE(LongestDelay >= PauseTime)
```

<a id="sym-1501683"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403402::__anon97d061403602::__anon97d061403702

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 350 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061402f02::__anon97d061403402::__anon97d061403602::__anon97d061403702(const FString&, EVerifyResult)
```

Лямбда AST · строки 350–356

```
349 Захват лямбды — [this, PauseTime]
351 Если (!bHasPaused)
353   Записывает в bHasPaused значение true
354   Вызывает PauseFor(PauseTime)
```

<a id="sym-1501684"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 373 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802()
```

Лямбда AST · строки 373–431

```
372 Захват лямбды — [this]
374 Вызывает Describe("when verifying with SHA", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); }); It("should halt process and stop.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; Verifier->Verify(OutDatedFiles); TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num()); }); It("should return aborted.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::Aborted); }); })
403 Вызывает Describe("when verifying by size", [this]() { BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); }); It("should halt process and stop.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; Verifier->Verify(OutDatedFiles); TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num()); }); It("should return aborted.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::Aborted); }); })
```

<a id="sym-1501685"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 375 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902()
```

Лямбда AST · строки 375–401

```
374 Захват лямбды — [this]
376 Вызывает BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::ShaVerifyAllFiles); })
382 Вызывает It("should halt process and stop.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; Verifier->Verify(OutDatedFiles); TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num()); })
392 Вызывает It("should return aborted.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::Aborted); })
```

<a id="sym-1501686"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403a02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 377 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403a02()
```

Лямбда AST · строки 377–380

```
376 Захват лямбды — [this]
378 Вызывает TouchAllFiles()
379 Вызывает MakeUnit(EVerifyMode::ShaVerifyAllFiles)
```

<a id="sym-1501687"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403b02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 383 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403b02()
```

Лямбда AST · строки 383–390

```
382 Захват лямбды — [this]
384 Записывает в MockVerificationStat->OnFileCompletedFunc значение [this](const FString&, EVerifyResult) { Verifier->Abort(); }
388 Вызывает Verifier->Verify(OutDatedFiles)
389 Вызывает TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num())
```

<a id="sym-1501688"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403b02::__anon97d061403c02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 385 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403b02::__anon97d061403c02(const FString&, EVerifyResult)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — [this]
386 Вызывает Verifier->Abort()
```

<a id="sym-1501689"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403d02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 393 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403d02()
```

Лямбда AST · строки 393–400

```
392 Захват лямбды — [this]
394 Записывает в MockVerificationStat->OnFileCompletedFunc значение [this](const FString&, EVerifyResult) { Verifier->Abort(); }
398 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles);
399 Вызывает TEST_EQUAL(VerifyResult, EVerifyResult::Aborted)
```

<a id="sym-1501690"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403d02::__anon97d061403e02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 395 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403902::__anon97d061403d02::__anon97d061403e02(const FString&, EVerifyResult)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [this]
396 Вызывает Verifier->Abort()
```

<a id="sym-1501691"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 404 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02()
```

Лямбда AST · строки 404–430

```
403 Захват лямбды — [this]
405 Вызывает BeforeEach([this]() { TouchAllFiles(); MakeUnit(EVerifyMode::FileSizeCheckAllFiles); })
411 Вызывает It("should halt process and stop.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; Verifier->Verify(OutDatedFiles); TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num()); })
421 Вызывает It("should return aborted.", [this]() { MockVerificationStat->OnFileCompletedFunc = [this](const FString&, EVerifyResult) { Verifier->Abort(); }; EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles); TEST_EQUAL(VerifyResult, EVerifyResult::Aborted); })
```

<a id="sym-1501692"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404002

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 406 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404002()
```

Лямбда AST · строки 406–409

```
405 Захват лямбды — [this]
407 Вызывает TouchAllFiles()
408 Вызывает MakeUnit(EVerifyMode::FileSizeCheckAllFiles)
```

<a id="sym-1501693"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404102

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 412 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404102()
```

Лямбда AST · строки 412–419

```
411 Захват лямбды — [this]
413 Записывает в MockVerificationStat->OnFileCompletedFunc значение [this](const FString&, EVerifyResult) { Verifier->Abort(); }
417 Вызывает Verifier->Verify(OutDatedFiles)
418 Вызывает TEST_TRUE(LoadedFiles().Num() < MockManifest->BuildFileList.Num())
```

<a id="sym-1501694"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404102::__anon97d061404202

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 414 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404102::__anon97d061404202(const FString&, EVerifyResult)
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — [this]
415 Вызывает Verifier->Abort()
```

<a id="sym-1501695"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404302

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 422 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404302()
```

Лямбда AST · строки 422–429

```
421 Захват лямбды — [this]
423 Записывает в MockVerificationStat->OnFileCompletedFunc значение [this](const FString&, EVerifyResult) { Verifier->Abort(); }
427 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(OutDatedFiles);
428 Вызывает TEST_EQUAL(VerifyResult, EVerifyResult::Aborted)
```

<a id="sym-1501696"></a>

## END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404302::__anon97d061404402

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 424 · function

```
END_DEFINE_SPEC::__anon97d061400202::__anon97d061403802::__anon97d061403f02::__anon97d061404302::__anon97d061404402(const FString&, EVerifyResult)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [this]
425 Вызывает Verifier->Abort()
```

<a id="sym-1501697"></a>

## END_DEFINE_SPEC::__anon97d061404502

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 435 · function

```
END_DEFINE_SPEC::__anon97d061404502()
```

Лямбда AST · строки 435–447

```
434 Захват лямбды — [this]
436 Вызывает Verifier.Reset()
437 Вызывает ManifestSet.Reset()
438 Вызывает MockManifest.Reset()
439 Вызывает MockVerificationStat.Reset()
440 Вызывает FakeFileSystem.Reset()
441 Вызывает AllFiles.Reset()
442 Вызывает TouchedFiles.Reset()
443 Вызывает Tags.Reset()
444 Вызывает OutDatedFiles.Reset()
445 Вызывает DiskFileToManifestFile.Reset()
446 Записывает в bHasPaused значение false
```

<a id="sym-1501698"></a>

## FVerifierSpec::PauseFor

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 450 · function

```
TFuture<void> FVerifierSpec::PauseFor(float Seconds)
```

AST · строки 450–465

```
452 Объявляет — using namespace BuildPatchServices;
454 Объявляет — double PauseAt = FStatsCollector::GetSeconds();
455 Вызывает Verifier->SetPaused(true)
456 Объявляет — TFunction<void()> Task = [this, PauseAt, Seconds]() { while ((FStatsCollector::GetSeconds() - PauseAt) < Seconds) { FPlatformProcess::Sleep(0.01f); } Verifier->SetPaused(false); };
464 Возвращает Async(EAsyncExecution::Thread, MoveTemp(Task))
```

<a id="sym-1501699"></a>

## FVerifierSpec::PauseFor::__anon97d061404602

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 457 · function

```
FVerifierSpec::PauseFor::__anon97d061404602()
```

Лямбда AST · строки 457–463

```
456 Захват лямбды — [this, PauseAt, Seconds]
458 Цикл с условием — while ((FStatsCollector::GetSeconds() - PauseAt) < Seconds)
460   Вызывает FPlatformProcess::Sleep(0.01f)
462 Вызывает Verifier->SetPaused(false)
```

<a id="sym-1501700"></a>

## FVerifierSpec::MakeFileData

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 467 · function

```
void FVerifierSpec::MakeFileData()
```

AST · строки 467–499

```
469 Объявляет — using namespace BuildPatchServices;
471 Цикл — for (int32 Idx = 0; Idx < 25; ++Idx)
473   Вызывает MockManifest->BuildFileList.Add(FString::Printf(TEXT("Some/Install/File%d.exe"), Idx))
474   Вызывает DiskFileToManifestFile.Add(VerifyDirectory / MockManifest->BuildFileList.Last(), MockManifest->BuildFileList.Last())
475   Вызывает DiskFileToManifestFile.Add(StagedFileDirectory / MockManifest->BuildFileList.Last(), MockManifest->BuildFileList.Last())
476   Вызывает SomeFiles.Add(MockManifest->BuildFileList.Last())
477   Вызывает MockManifest->BuildFileList.Add(FString::Printf(TEXT("Other/Install/File%d.exe"), Idx))
478   Вызывает DiskFileToManifestFile.Add(VerifyDirectory / MockManifest->BuildFileList.Last(), MockManifest->BuildFileList.Last())
479   Вызывает DiskFileToManifestFile.Add(StagedFileDirectory / MockManifest->BuildFileList.Last(), MockManifest->BuildFileList.Last())
481 Записывает в AllFiles значение TSet<FString>(MockManifest->BuildFileList)
482 Записывает в MockManifest->TaggedFileList значение AllFiles
483 Объявляет — FRandomStream RandomData(0);
484 Объявляет — FSHAHash SHAHashData;
485 Перебор — for (const FString& Filename : MockManifest->BuildFileList)
487   Объявляет — FString FullFilename = VerifyDirectory / Filename;
488   Объявляет — TArray<uint8>& FileData = FakeFileSystem->DiskData.Add(FullFilename);
489   Вызывает FileData.AddUninitialized(100)
490   Объявляет — uint8* Data = FileData.GetData();
491   Цикл — for (int32 DataIdx = 0; DataIdx <= (FileData.Num() - 4); DataIdx += 4)
493     Записывает в *((uint32*)(Data + DataIdx)) значение RandomData.GetUnsignedInt()
495   Вызывает FSHA1::HashBuffer(Data, FileData.Num(), SHAHashData.Hash)
496   Вызывает MockManifest->FileNameToHashes.Add(Filename, SHAHashData)
497   Вызывает MockManifest->FileNameToFileSize.Add(Filename, FileData.Num())
```

<a id="sym-1501701"></a>

## FVerifierSpec::TouchAllFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 501 · function

```
void FVerifierSpec::TouchAllFiles()
```

AST · строки 501–504

```
503 Записывает в TouchedFiles значение TSet<FString>(MockManifest->BuildFileList)
```

<a id="sym-1501702"></a>

## FVerifierSpec::TouchSomeFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 506 · function

```
void FVerifierSpec::TouchSomeFiles()
```

AST · строки 506–513

```
508 Вызывает TouchedFiles.Reset()
509 Перебор — for (const FString& Filename : SomeFiles)
511   Вызывает TouchedFiles.Add(Filename)
```

<a id="sym-1501703"></a>

## FVerifierSpec::CorruptSomeFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 515 · function

```
void FVerifierSpec::CorruptSomeFiles()
```

AST · строки 515–526

```
517 Перебор — for (const FString& Filename : SomeFiles)
519   Объявляет — FString FullFilename = VerifyDirectory / Filename;
520   Объявляет — TArray<uint8>& FileData = FakeFileSystem->DiskData[FullFilename];
521   Цикл — for (int32 DataIdx = 0; DataIdx < 10; ++DataIdx)
523     Записывает в FileData[DataIdx] значение FileData[DataIdx + 1]
```

<a id="sym-1501704"></a>

## FVerifierSpec::ResizeSomeFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 528 · function

```
void FVerifierSpec::ResizeSomeFiles()
```

AST · строки 528–537

```
530 Перебор — for (const FString& Filename : SomeFiles)
532   Объявляет — FString FullFilename = VerifyDirectory / Filename;
533   Объявляет — TArray<uint8>& FileData = FakeFileSystem->DiskData[FullFilename];
534   Вызывает FileData.Add(123)
535   Вызывает FSHA1::HashBuffer(FileData.GetData(), FileData.Num(), MockManifest->FileNameToHashes[Filename].Hash)
```

<a id="sym-1501705"></a>

## FVerifierSpec::StageSomeFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 539 · function

```
void FVerifierSpec::StageSomeFiles()
```

AST · строки 539–549

```
541 Перебор — for (const FString& Filename : SomeFiles)
543   Объявляет — FString OldFilename = VerifyDirectory / Filename;
544   Объявляет — FString NewFilename = StagedFileDirectory / Filename;
545   Вызывает FakeFileSystem->DiskData.Add(NewFilename, FakeFileSystem->DiskData[OldFilename])
546   Вызывает FakeFileSystem->DiskData.Remove(OldFilename)
547   Записывает в DiskFileToManifestFile[OldFilename] значение TEXT("Break")
```

<a id="sym-1501706"></a>

## FVerifierSpec::MakeUnit

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 551 · function

```
void FVerifierSpec::MakeUnit(BuildPatchServices::EVerifyMode Mode)
```

AST · строки 551–572

```
553 Объявляет — using namespace BuildPatchServices;
555 Объявляет — TMap<FString, FString> PerFileSubdirectories;
556 Вызывает Verifier.Reset(FVerifierFactory::Create( FakeFileSystem.Get(), MockVerificationStat.Get(), Mode, nullptr, /*TouchedFiles,*/ ManifestSet.Get(), VerifyDirectory, StagedFileDirectory, false, PerFileSubdirectories))
568 Если (EVerifyMode::FileSizeCheckTouchedFiles == Mode || EVerifyMode::ShaVerifyTouchedFiles == Mode)
570   Вызывает Verifier->AddTouchedFiles(TouchedFiles)
```

<a id="sym-1501707"></a>

## FVerifierSpec::LoadedFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 574 · function

```
TSet<FString> FVerifierSpec::LoadedFiles()
```

AST · строки 574–584

```
576 Объявляет — using namespace BuildPatchServices;
578 Объявляет — TSet<FString> Result;
579 Перебор — for (const FMockFileSystem::FCreateFileReader& Call : FakeFileSystem->RxCreateFileReader)
581   Вызывает Result.Add(DiskFileToManifestFile[Call.Get<2>()])
583 Возвращает Result
```

<a id="sym-1501708"></a>

## FVerifierSpec::FilesSizeCheckedFiles

Source/Runtime/Online/BuildPatchServices/Private/Tests/Unit/Verifier.spec.cpp, строка 586 · function

```
TSet<FString> FVerifierSpec::FilesSizeCheckedFiles()
```

AST · строки 586–596

```
588 Объявляет — using namespace BuildPatchServices;
590 Объявляет — TSet<FString> Result;
591 Перебор — for (const FMockFileSystem::FGetFileSize& Call : FakeFileSystem->RxGetFileSize)
593   Вызывает Result.Add(DiskFileToManifestFile[Call.Get<1>()])
595 Возвращает Result
```

<a id="sym-1501709"></a>

## BuildPatchServices::GetChunkDeltaFilename

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchDelta.h, строка 35 · prototype

```
FString BuildPatchServices::GetChunkDeltaFilename(const IBuildManifestRef & SourceManifest,const IBuildManifestRef & DestinationManifest,const FString & FilenameTrailer)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497107)

Комментарий исходника

```
Based on the source and destination manifests, get the filename for the delta that optimises patching from source to destination.
@param SourceManifest        The source manifest.
@param DestinationManifest   The destination manifest.
@param FilenameTrailer       This is an optional parameter to allow for multiple optimized deltas for the same build pairing. If unneeded, leave as "".
@return the CloudDir relative delta filename.
```

<a id="sym-1501710"></a>

## BuildPatchServices::MergeDeltaManifest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchDelta.h, строка 37 · prototype

```
IBuildManifestPtr BuildPatchServices::MergeDeltaManifest(const IBuildManifestRef & Manifest,const IBuildManifestRef & Delta)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497108)

<a id="sym-1501711"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchDelta.h, строка 42 · function

```
const TCHAR * LexToString(BuildPatchServices::EDeltaPolicy DeltaPolicy)
```

AST · строки 42–53

```
44 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::EDeltaPolicy::Value: return TEXT(#Value)
45 Выбор ветви — switch (DeltaPolicy)
47   Вызывает CASE_ENUM_TO_STR(TryFetchContinueWithout)
48   Вызывает CASE_ENUM_TO_STR(Expect)
49   Вызывает CASE_ENUM_TO_STR(Skip)
50   Ветка default
50     Возвращает TEXT("InvalidOrMax")
52 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501712"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchDelta.h, строка 55 · function

```
void LexFromString(BuildPatchServices::EDeltaPolicy & DeltaPolicy,const TCHAR * Buffer)
```

AST · строки 55–70

```
57 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { DeltaPolicy = BuildPatchServices::EDeltaPolicy::Value; return; }
58 Объявляет — const TCHAR* const Prefix = TEXT("EDeltaPolicy::");
59 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
60 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
62   Обновляет Buffer операцией += с PrefixLen
64 Вызывает RETURN_IF_EQUAL(TryFetchContinueWithout)
65 Вызывает RETURN_IF_EQUAL(Expect)
66 Вызывает RETURN_IF_EQUAL(Skip)
68 Записывает в DeltaPolicy значение BuildPatchServices::EDeltaPolicy::InvalidOrMax
69 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501713"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchFeatureLevel.h, строка 91 · function

```
const TCHAR * LexToString(BuildPatchServices::EFeatureLevel FeatureLevel)
```

AST · строки 91–126

```
93 Операция — static_assert((int32)BuildPatchServices::EFeatureLevel::Latest == 24, "Please add support for the extra values below.");
94 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::EFeatureLevel::Value: return TEXT(#Value)
95 Выбор ветви — switch (FeatureLevel)
97   Вызывает CASE_ENUM_TO_STR(Original)
98   Вызывает CASE_ENUM_TO_STR(CustomFields)
99   Вызывает CASE_ENUM_TO_STR(StartStoringVersion)
100   Вызывает CASE_ENUM_TO_STR(DataFileRenames)
101   Вызывает CASE_ENUM_TO_STR(StoresIfChunkOrFileData)
102   Вызывает CASE_ENUM_TO_STR(StoresDataGroupNumbers)
103   Вызывает CASE_ENUM_TO_STR(ChunkCompressionSupport)
104   Вызывает CASE_ENUM_TO_STR(StoresPrerequisitesInfo)
105   Вызывает CASE_ENUM_TO_STR(StoresChunkFileSizes)
106   Вызывает CASE_ENUM_TO_STR(StoredAsCompressedUClass)
107   Вызывает CASE_ENUM_TO_STR(UNUSED_0)
108   Вызывает CASE_ENUM_TO_STR(UNUSED_1)
109   Вызывает CASE_ENUM_TO_STR(StoresChunkDataShaHashes)
110   Вызывает CASE_ENUM_TO_STR(StoresPrerequisiteIds)
111   Вызывает CASE_ENUM_TO_STR(StoredAsBinaryData)
112   Вызывает CASE_ENUM_TO_STR(VariableSizeChunksWithoutWindowSizeChunkInfo)
113   Вызывает CASE_ENUM_TO_STR(VariableSizeChunks)
114   Вызывает CASE_ENUM_TO_STR(UsesRuntimeGeneratedBuildId)
115   Вызывает CASE_ENUM_TO_STR(UsesBuildTimeGeneratedBuildId)
116   Вызывает CASE_ENUM_TO_STR(StoresFileMD5HashesAndMIMEType)
117   Вызывает CASE_ENUM_TO_STR(StoresFileSHA256Hashes)
118   Вызывает CASE_ENUM_TO_STR(StoresUninstallActions)
119   Вызывает CASE_ENUM_TO_STR(ChunkEncryptionSupport)
120   Вызывает CASE_ENUM_TO_STR(ChunksStoredBySecret)
121   Вызывает CASE_ENUM_TO_STR(ManifestEncryptionSupport)
122   Вызывает CASE_ENUM_TO_STR(BrokenJsonVersion)
123   Ветка default
123     Возвращает TEXT("InvalidOrMax")
125 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501714"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchFeatureLevel.h, строка 128 · function

```
void LexFromString(BuildPatchServices::EFeatureLevel & FeatureLevel,const TCHAR * Buffer)
```

AST · строки 128–174

```
130 Операция — static_assert((int32)BuildPatchServices::EFeatureLevel::Latest == 24, "Please add support for the extra values below.");
131 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { FeatureLevel = BuildPatchServices::EFeatureLevel::Value; return; }
132 Объявляет — const TCHAR* const Prefix = TEXT("EFeatureLevel::");
133 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
134 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
136   Обновляет Buffer операцией += с PrefixLen
138 Вызывает RETURN_IF_EQUAL(Original)
139 Вызывает RETURN_IF_EQUAL(CustomFields)
140 Вызывает RETURN_IF_EQUAL(StartStoringVersion)
141 Вызывает RETURN_IF_EQUAL(DataFileRenames)
142 Вызывает RETURN_IF_EQUAL(StoresIfChunkOrFileData)
143 Вызывает RETURN_IF_EQUAL(StoresDataGroupNumbers)
144 Вызывает RETURN_IF_EQUAL(ChunkCompressionSupport)
145 Вызывает RETURN_IF_EQUAL(StoresPrerequisitesInfo)
146 Вызывает RETURN_IF_EQUAL(StoresChunkFileSizes)
147 Вызывает RETURN_IF_EQUAL(StoredAsCompressedUClass)
148 Вызывает RETURN_IF_EQUAL(UNUSED_0)
149 Вызывает RETURN_IF_EQUAL(UNUSED_1)
150 Вызывает RETURN_IF_EQUAL(StoresChunkDataShaHashes)
151 Вызывает RETURN_IF_EQUAL(StoresPrerequisiteIds)
152 Вызывает RETURN_IF_EQUAL(StoredAsBinaryData)
153 Вызывает RETURN_IF_EQUAL(VariableSizeChunksWithoutWindowSizeChunkInfo)
154 Вызывает RETURN_IF_EQUAL(VariableSizeChunks)
155 Вызывает RETURN_IF_EQUAL(UsesRuntimeGeneratedBuildId)
156 Вызывает RETURN_IF_EQUAL(UsesBuildTimeGeneratedBuildId)
157 Вызывает RETURN_IF_EQUAL(StoresFileMD5HashesAndMIMEType)
158 Вызывает RETURN_IF_EQUAL(StoresFileSHA256Hashes)
159 Вызывает RETURN_IF_EQUAL(StoresUninstallActions)
160 Вызывает RETURN_IF_EQUAL(ChunkEncryptionSupport)
161 Вызывает RETURN_IF_EQUAL(ChunksStoredBySecret)
162 Вызывает RETURN_IF_EQUAL(ManifestEncryptionSupport)
163 Вызывает RETURN_IF_EQUAL(LatestPlusOne)
164 Вызывает RETURN_IF_EQUAL(Latest)
165 Вызывает RETURN_IF_EQUAL(LatestNoChunks)
166 Вызывает RETURN_IF_EQUAL(LatestJson)
167 Вызывает RETURN_IF_EQUAL(LatestUnencryptedChunks)
168 Вызывает RETURN_IF_EQUAL(FirstOptimisedDelta)
169 Вызывает RETURN_IF_EQUAL(StoresUniqueBuildId)
170 Вызывает RETURN_IF_EQUAL(BrokenJsonVersion)
172 Записывает в FeatureLevel значение BuildPatchServices::EFeatureLevel::Invalid
173 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501715"></a>

## BuildPatchServices::CalculateRequiredDiskSpace

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchInstall.h, строка 35 · prototype

```
uint64 BuildPatchServices::CalculateRequiredDiskSpace(const IBuildManifestPtr & CurrentManifest,const IBuildManifestRef & BuildManifest,const EInstallMode & InstallMode,const TSet<FString> & InstallTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501716"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchInstall.h, строка 40 · function

```
const TCHAR * LexToString(BuildPatchServices::EInstallMode InstallMode)
```

AST · строки 40–53

```
42 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::EInstallMode::Value: return TEXT(#Value)
43 Выбор ветви — switch (InstallMode)
45   Вызывает CASE_ENUM_TO_STR(StageFiles)
46   Вызывает CASE_ENUM_TO_STR(DestructiveInstall)
47   Вызывает CASE_ENUM_TO_STR(NonDestructiveInstall)
48   Вызывает CASE_ENUM_TO_STR(PrereqOnly)
49   Вызывает CASE_ENUM_TO_STR(Preload)
50   Ветка default
50     Возвращает TEXT("InvalidOrMax")
52 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501717"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchInstall.h, строка 55 · function

```
void LexFromString(BuildPatchServices::EInstallMode & InstallMode,const TCHAR * Buffer)
```

AST · строки 55–72

```
57 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { InstallMode = BuildPatchServices::EInstallMode::Value; return; }
58 Объявляет — const TCHAR* const Prefix = TEXT("EInstallMode::");
59 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
60 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
62   Обновляет Buffer операцией += с PrefixLen
64 Вызывает RETURN_IF_EQUAL(StageFiles)
65 Вызывает RETURN_IF_EQUAL(DestructiveInstall)
66 Вызывает RETURN_IF_EQUAL(NonDestructiveInstall)
67 Вызывает RETURN_IF_EQUAL(PrereqOnly)
68 Вызывает RETURN_IF_EQUAL(Preload)
70 Записывает в InstallMode значение BuildPatchServices::EInstallMode::InvalidOrMax
71 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501718"></a>

## BuildPatchServices::ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 133 · prototype

```
BuildPatchServices::ENUM_CLASS_FLAGS(EMessageRequests)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1501719"></a>

## BuildPatchServices::FMessageHandler::FMessageHandler

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 159 · function

```
BuildPatchServices::FMessageHandler::FMessageHandler(EMessageRequests InMessageRequests)
```

AST · строки 159–161

```
160 Инициализирует — : MessageRequests(InMessageRequests)
161 Пустое тело функции.
```

<a id="sym-1501720"></a>

## BuildPatchServices::FMessageHandler::~FMessageHandler

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 163 · prototype

```
BuildPatchServices::FMessageHandler::~FMessageHandler()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501721"></a>

## BuildPatchServices::FMessageHandler::HandleMessage

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 170 · function

```
void BuildPatchServices::FMessageHandler::HandleMessage(const FGenericMessage & Message)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1501722"></a>

## BuildPatchServices::FMessageHandler::HandleMessage

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 176 · function

```
void BuildPatchServices::FMessageHandler::HandleMessage(const FChunkSourceEvent & Message)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1501723"></a>

## BuildPatchServices::FMessageHandler::HandleMessage

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 182 · function

```
void BuildPatchServices::FMessageHandler::HandleMessage(const FInstallationFileAction & Message)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1501724"></a>

## BuildPatchServices::FMessageHandler::HandleRequest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 190 · function

```
bool BuildPatchServices::FMessageHandler::HandleRequest(const FChunkUriRequest & Request,TFunction<void (FChunkUriResponse)> OnResponse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–190

```
190 Возвращает false
```

<a id="sym-1501725"></a>

## BuildPatchServices::FMessageHandler::HandleRequest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 197 · function

```
bool BuildPatchServices::FMessageHandler::HandleRequest(const FDeltaUriRequest & Request,TFunction<void (FExpiratedUrisResponse)> OnResponse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–197

```
197 Возвращает false
```

<a id="sym-1501726"></a>

## BuildPatchServices::FMessageHandler::GetMessageRequests

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 202 · function

```
EMessageRequests BuildPatchServices::FMessageHandler::GetMessageRequests() const
```

AST · строки 202–202

```
202 Возвращает MessageRequests
```

<a id="sym-1501727"></a>

## BuildPatchServices::FDefaultMessageHandler::FDefaultMessageHandler

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 213 · function

```
BuildPatchServices::FDefaultMessageHandler::FDefaultMessageHandler()
```

AST · строки 213–215

```
214 Инициализирует — : FMessageHandler(static_cast<EMessageRequests>(0xFFFFFFFF))
215 Пустое тело функции.
```

<a id="sym-1501728"></a>

## BuildPatchServices::FDefaultMessageHandler::HandleRequest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 219 · function

```
bool BuildPatchServices::FDefaultMessageHandler::HandleRequest(const FChunkUriRequest & Request,TFunction<void (FChunkUriResponse)> OnResponse)
```

AST · строки 219–225

```
221 Объявляет — FChunkUriResponse Response;
222 Записывает в Response.Uri значение Request.CloudDirectory / Request.ChunkCloudSubdirectory / Request.ChunkPath
223 Вызывает OnResponse(MoveTemp(Response))
224 Возвращает true
```

<a id="sym-1501729"></a>

## BuildPatchServices::FDefaultMessageHandler::HandleRequest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 227 · function

```
bool BuildPatchServices::FDefaultMessageHandler::HandleRequest(const FDeltaUriRequest & Request,TFunction<void (FExpiratedUrisResponse)> OnResponse)
```

AST · строки 227–234

```
229 Объявляет — FExpiratedUrisResponse Response;
231 Вызывает Response.ExpiratedUri.Add({ Request.CloudDirectory / Request.DeltaCloudSubdirectory / Request.DeltaPath, "" })
232 Вызывает OnResponse(MoveTemp(Response))
233 Возвращает true
```

<a id="sym-1501730"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 239 · function

```
const TCHAR * LexToString(BuildPatchServices::FChunkSourceEvent::EType ChunkSourceEventType)
```

AST · строки 239–251

```
241 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::FChunkSourceEvent::EType::Value: return TEXT(#Value)
242 Выбор ветви — switch (ChunkSourceEventType)
244   Вызывает CASE_ENUM_TO_STR(AccessLost)
245   Вызывает CASE_ENUM_TO_STR(AccessRegained)
246   Вызывает CASE_ENUM_TO_STR(HttpRequestFailed)
247   Вызывает CASE_ENUM_TO_STR(Retired)
248   Ветка default
248     Возвращает TEXT("InvalidOrMax")
250 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501731"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 253 · function

```
void LexFromString(BuildPatchServices::FChunkSourceEvent::EType & ChunkSourceEventType,const TCHAR * Buffer)
```

AST · строки 253–269

```
255 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { ChunkSourceEventType = BuildPatchServices::FChunkSourceEvent::EType::Value; return; }
256 Объявляет — const TCHAR* const Prefix = TEXT("FChunkSourceEvent::EType::");
257 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
258 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
260   Обновляет Buffer операцией += с PrefixLen
262 Вызывает RETURN_IF_EQUAL(AccessLost)
263 Вызывает RETURN_IF_EQUAL(AccessRegained)
264 Вызывает RETURN_IF_EQUAL(HttpRequestFailed)
265 Вызывает RETURN_IF_EQUAL(Retired)
267 Записывает в ChunkSourceEventType значение BuildPatchServices::FChunkSourceEvent::EType::InvalidOrMax
268 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501732"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 271 · function

```
const TCHAR * LexToString(BuildPatchServices::FInstallationFileAction::EType InstallationFileActionType)
```

AST · строки 271–284

```
273 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::FInstallationFileAction::EType::Value: return TEXT(#Value)
274 Операция — static_assert((uint32)BuildPatchServices::FInstallationFileAction::EType::InvalidOrMax == 4, "Please add support for the extra values below.");
275 Выбор ветви — switch (InstallationFileActionType)
277   Вызывает CASE_ENUM_TO_STR(Staged)
278   Вызывает CASE_ENUM_TO_STR(Added)
279   Вызывает CASE_ENUM_TO_STR(Updated)
280   Вызывает CASE_ENUM_TO_STR(Removed)
281   Ветка default
281     Возвращает TEXT("InvalidOrMax")
283 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501733"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchMessage.h, строка 286 · function

```
void LexFromString(BuildPatchServices::FInstallationFileAction::EType & InstallationFileActionType,const TCHAR * Buffer)
```

AST · строки 286–303

```
288 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { InstallationFileActionType = BuildPatchServices::FInstallationFileAction::EType::Value; return; }
289 Объявляет — const TCHAR* const Prefix = TEXT("FInstallationFileAction::EType::");
290 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
291 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
293   Обновляет Buffer операцией += с PrefixLen
295 Операция — static_assert((uint32)BuildPatchServices::FInstallationFileAction::EType::InvalidOrMax == 4, "Please add support for the extra values below.");
296 Вызывает RETURN_IF_EQUAL(Staged)
297 Вызывает RETURN_IF_EQUAL(Added)
298 Вызывает RETURN_IF_EQUAL(Updated)
299 Вызывает RETURN_IF_EQUAL(Removed)
301 Записывает в InstallationFileActionType значение BuildPatchServices::FInstallationFileAction::EType::InvalidOrMax
302 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501734"></a>

## FBuildPatchServices::IsAvailable

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchServicesSingleton.h, строка 13 · function

```
bool FBuildPatchServices::IsAvailable()
```

AST · строки 13–16

```
15 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-1501735"></a>

## FBuildPatchServices::Get

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchServicesSingleton.h, строка 18 · function

```
IBuildPatchServicesModule & FBuildPatchServices::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает FModuleManager::Get().GetModuleChecked<IBuildPatchServicesModule>(ModuleName)
```

<a id="sym-1501736"></a>

## FBuildPatchServices::GetSettings

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchServicesSingleton.h, строка 23 · function

```
const BuildPatchServices::FBuildPatchServicesInitSettings & FBuildPatchServices::GetSettings()
```

Границы Ctags · строки 23–26

```
25 Возвращает InitSettings
```

<a id="sym-1501737"></a>

## FBuildPatchServices::Set

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchServicesSingleton.h, строка 28 · function

```
void FBuildPatchServices::Set(const FName & Value,const BuildPatchServices::FBuildPatchServicesInitSettings & BuildPatchServicesInitSettings=BuildPatchServices::FBuildPatchServicesInitSettings ())
```

AST · строки 28–39

```
32 Если (IsAvailable())
34   Вызывает Shutdown()
36 Записывает в ModuleName значение Value
37 Записывает в InitSettings значение BuildPatchServicesInitSettings
38 Вызывает FModuleManager::Get().LoadModuleChecked<IBuildPatchServicesModule>(ModuleName)
```

<a id="sym-1501738"></a>

## FBuildPatchServices::Shutdown

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchServicesSingleton.h, строка 41 · function

```
void FBuildPatchServices::Shutdown()
```

AST · строки 41–47

```
43 Если (IsAvailable())
45   Вызывает FModuleManager::Get().UnloadModule(ModuleName)
```

<a id="sym-1501739"></a>

## BuildPatchServices::DECLARE_DELEGATE_RetVal

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 30 · prototype

```
BuildPatchServices::DECLARE_DELEGATE_RetVal(bool,FChunkBuildBooleanDelegate)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FChunkBuildBooleanDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1501740"></a>

## BuildPatchServices::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 31 · prototype

```
BuildPatchServices::DECLARE_DELEGATE_RetVal_OneParam(bool,FChunkBuildFilesEnumeratedDelegate,const TArray<FString> &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FChunkBuildFilesEnumeratedDelegate,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1501741"></a>

## BuildPatchServices::FBuildPatchServicesInitSettings::FBuildPatchServicesInitSettings

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 52 · prototype

```
BuildPatchServices::FBuildPatchServicesInitSettings::FBuildPatchServicesInitSettings()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497964)

Комментарий исходника

```
Default constructor. Initializes all members with default behavior values.
```

<a id="sym-1501742"></a>

## BuildPatchServices::FInstallerAction::MakeInstall

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 75 · prototype

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeInstall(const IBuildManifestRef & Manifest,TSet<FString> InstallTags=TSet<FString> (),FString InstallSubdirectory=FString (),FString CloudSubdirectory=FString ())
```

[Разбор связанной реализации](symbols-1498.md#sym-1497965)

Комментарий исходника

```
Creates an install action.
@param Manifest          The manifest for the build to be installed.
@param InstallTags       The install tags to use if selectively installing files. If empty set, all files will be installed.
@param InstallSubdirectory  The subdirectory to install this data to inside of the main install directory.
@param CloudSubdirectory    The subdirectory of the cloud distribution root that this patch data should be sourced.
@return the action setup for performing an installation.
```

<a id="sym-1501743"></a>

## BuildPatchServices::FInstallerAction::MakeUpdate

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 86 · prototype

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeUpdate(const IBuildManifestRef & CurrentManifest,const IBuildManifestRef & InstallManifest,TSet<FString> InstallTags=TSet<FString> (),FString InstallSubdirectory=FString (),FString CloudSubdirectory=FString ())
```

[Разбор связанной реализации](symbols-1498.md#sym-1497966)

Комментарий исходника

```
Creates an update action.
@param CurrentManifest   The manifest for the build currently installed.
@param InstallManifest   The manifest for the build to be installed.
@param InstallTags       The install tags to use if selectively installing files. If empty set, all files will be updated, or added if missing.
@param InstallSubdirectory  The subdirectory to install this data to inside of the main install directory.
@param CloudSubdirectory    The subdirectory of the cloud distribution root that this patch data should be sourced.
@return the action setup for performing an update.
```

<a id="sym-1501744"></a>

## BuildPatchServices::FInstallerAction::MakeRepair

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 96 · prototype

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeRepair(const IBuildManifestRef & Manifest,TSet<FString> InstallTags=TSet<FString> (),FString InstallSubdirectory=FString (),FString CloudSubdirectory=FString ())
```

[Разбор связанной реализации](symbols-1498.md#sym-1497967)

Комментарий исходника

```
Creates a verify and repair action.
@param Manifest          The manifest for the build being repaired.
@param InstallTags       The install tags to use if selectively installing files. If empty set, all files will be repaired.
@param InstallSubdirectory  The subdirectory to install this data to inside of the main install directory.
@param CloudSubdirectory    The subdirectory of the cloud distribution root that this patch data should be sourced.
@return the action setup forcing an SHA check, and repair of all tagged files.
```

<a id="sym-1501745"></a>

## BuildPatchServices::FInstallerAction::MakeVerifyOnly

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 107 · prototype

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeVerifyOnly(const IBuildManifestRef & Manifest,TSet<FString> InstallTags=TSet<FString> (),FString InstallSubdirectory=FString (),FString CloudSubdirectory=FString ())
```

[Разбор связанной реализации](symbols-1498.md#sym-1497968)

Комментарий исходника

```
Creates a verify only action. Note that MakeRepair should be used usually, which will verify and try to repair any issues right away.
This action will only check integrity and fail or succeed based on results.
@param Manifest          The manifest for the build being verified.
@param InstallTags       The install tags to use if selectively installing files. If empty set, all files will be repaired.
@param InstallSubdirectory  The subdirectory to install this data to inside of the main install directory.
@param CloudSubdirectory    The subdirectory of the cloud distribution root that this patch data should be sourced.
@return the action setup forcing an SHA check, and repair of all tagged files.
```

<a id="sym-1501746"></a>

## BuildPatchServices::FInstallerAction::MakeUninstall

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 116 · prototype

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeUninstall(const IBuildManifestRef & Manifest,FString InstallSubdirectory=FString (),FString CloudSubdirectory=FString ())
```

[Разбор связанной реализации](symbols-1498.md#sym-1497969)

Комментарий исходника

```
Creates an uninstall action.
@param Manifest          The manifest for the build currently installed.
@param InstallSubdirectory  The subdirectory to install this data to inside of the main install directory.
@param CloudSubdirectory    The subdirectory of the cloud distribution root that this patch data should be sourced.
@return the action setup for performing an uninstall, deleting all files referenced by the manifest.
```

<a id="sym-1501747"></a>

## BuildPatchServices::FInstallerAction::MakeInstallOrUpdate

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 127 · function

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeInstallOrUpdate(const IBuildManifestPtr & CurrentManifest,const IBuildManifestRef & InstallManifest,TSet<FString> InstallTags=TSet<FString> (),FString InstallSubdirectory=FString (),FString CloudSubdirectory=FString ())
```

AST · строки 127–137

```
129 Если (!CurrentManifest.IsValid())
131   Возвращает MakeInstall(InstallManifest, MoveTemp(InstallTags), MoveTemp(InstallSubdirectory), MoveTemp(CloudSubdirectory))
133 Иначе
135   Возвращает MakeUpdate(CurrentManifest.ToSharedRef(), InstallManifest, MoveTemp(InstallTags), MoveTemp(InstallSubdirectory), MoveTemp(CloudSubdirectory))
```

<a id="sym-1501748"></a>

## BuildPatchServices::FInstallerAction::IsInstall

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 143 · prototype

```
bool BuildPatchServices::FInstallerAction::IsInstall() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497971)

Комментарий исходника

```
@return true if this action intent is to perform a fresh installation.
```

<a id="sym-1501749"></a>

## BuildPatchServices::FInstallerAction::IsUpdate

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 148 · prototype

```
bool BuildPatchServices::FInstallerAction::IsUpdate() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497972)

Комментарий исходника

```
@return true if this action intent is to update an existing installation.
```

<a id="sym-1501750"></a>

## BuildPatchServices::FInstallerAction::IsRepair

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 153 · prototype

```
bool BuildPatchServices::FInstallerAction::IsRepair() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497973)

Комментарий исходника

```
@return true if this action intent is to repair an existing installation.
```

<a id="sym-1501751"></a>

## BuildPatchServices::FInstallerAction::IsVerifyOnly

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 158 · prototype

```
bool BuildPatchServices::FInstallerAction::IsVerifyOnly() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497974)

Комментарий исходника

```
@return true if this action intent is to only verify an existing installation, without repair or modification.
```

<a id="sym-1501752"></a>

## BuildPatchServices::FInstallerAction::IsUninstall

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 163 · prototype

```
bool BuildPatchServices::FInstallerAction::IsUninstall() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497975)

Комментарий исходника

```
@return true if this action intent is to uninstall an installation.
```

<a id="sym-1501753"></a>

## BuildPatchServices::FInstallerAction::GetInstallTags

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 168 · prototype

```
const TSet<FString> & BuildPatchServices::FInstallerAction::GetInstallTags() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497976)

Комментарий исходника

```
@return the install tags for the action.
```

<a id="sym-1501754"></a>

## BuildPatchServices::FInstallerAction::GetInstallSubdirectory

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 173 · prototype

```
const FString & BuildPatchServices::FInstallerAction::GetInstallSubdirectory() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497977)

Комментарий исходника

```
@return the install subdirectory for the action.
```

<a id="sym-1501755"></a>

## BuildPatchServices::FInstallerAction::GetCloudSubdirectory

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 178 · prototype

```
const FString & BuildPatchServices::FInstallerAction::GetCloudSubdirectory() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497978)

Комментарий исходника

```
@return the cloud subdirectory for the action.
```

<a id="sym-1501756"></a>

## BuildPatchServices::FInstallerAction::GetCurrentManifest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 183 · prototype

```
IBuildManifestRef BuildPatchServices::FInstallerAction::GetCurrentManifest() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497980)

Комментарий исходника

```
@return the manifest for the current installation, this will runtime assert if called invalidly (see TryGetCurrentManifest).
```

<a id="sym-1501757"></a>

## BuildPatchServices::FInstallerAction::GetInstallManifest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 188 · prototype

```
IBuildManifestRef BuildPatchServices::FInstallerAction::GetInstallManifest() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497979)

Комментарий исходника

```
@return the manifest for the desired installation, this will runtime assert if called invalidly (see TryGetInstallManifest).
```

<a id="sym-1501758"></a>

## BuildPatchServices::FInstallerAction::TryGetCurrentManifest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 195 · function

```
IBuildManifestPtr BuildPatchServices::FInstallerAction::TryGetCurrentManifest() const
```

AST · строки 195–202

```
197 Если (IsUpdate() || IsRepair() || IsVerifyOnly() || IsUninstall())
199   Возвращает GetCurrentManifest()
201 Возвращает nullptr
```

<a id="sym-1501759"></a>

## BuildPatchServices::FInstallerAction::TryGetInstallManifest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 208 · function

```
IBuildManifestPtr BuildPatchServices::FInstallerAction::TryGetInstallManifest() const
```

AST · строки 208–215

```
210 Если (IsInstall() || IsUpdate() || IsRepair() || IsVerifyOnly())
212   Возвращает GetInstallManifest()
214 Возвращает nullptr
```

<a id="sym-1501760"></a>

## BuildPatchServices::FInstallerAction::GetCurrentOrInstallManifest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 221 · function

```
IBuildManifestRef BuildPatchServices::FInstallerAction::GetCurrentOrInstallManifest() const
```

AST · строки 221–224

```
223 Возвращает (CurrentManifest.IsValid() ? CurrentManifest : InstallManifest).ToSharedRef()
```

<a id="sym-1501761"></a>

## BuildPatchServices::FInstallerAction::GetInstallOrCurrentManifest

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 230 · function

```
IBuildManifestRef BuildPatchServices::FInstallerAction::GetInstallOrCurrentManifest() const
```

AST · строки 230–233

```
232 Возвращает (InstallManifest.IsValid() ? InstallManifest : CurrentManifest).ToSharedRef()
```

<a id="sym-1501762"></a>

## BuildPatchServices::FInstallerAction::FInstallerAction

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 236 · prototype

```
BuildPatchServices::FInstallerAction::FInstallerAction()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497970)

<a id="sym-1501763"></a>

## BuildPatchServices::FInstallerConfiguration::FInstallerConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 250 · prototype

```
BuildPatchServices::FInstallerConfiguration::FInstallerConfiguration(const IBuildManifestRef & InInstallManifest)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497986)

<a id="sym-1501764"></a>

## BuildPatchServices::FInstallerConfiguration::FInstallerConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 251 · prototype

```
BuildPatchServices::FInstallerConfiguration::FInstallerConfiguration(const FInstallerConfiguration & CopyFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501765"></a>

## BuildPatchServices::FInstallerConfiguration::FInstallerConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 252 · prototype

```
BuildPatchServices::FInstallerConfiguration::FInstallerConfiguration(FInstallerConfiguration && MoveFrom)
```

Реализация для этой записи пока не установлена.

<a id="sym-1501766"></a>

## BuildPatchServices::FBuildInstallerConfiguration::FBuildInstallerConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 279 · prototype

```
BuildPatchServices::FBuildInstallerConfiguration::FBuildInstallerConfiguration(TArray<FInstallerAction> InstallerActions)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497981)

Комментарий исходника

```
Construct with an array of action objects
```

<a id="sym-1501767"></a>

## BuildPatchServices::FDirectoryChunkerConfiguration::__anon7efedd340102

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 427 · function

```
BuildPatchServices::FDirectoryChunkerConfiguration::__anon7efedd340102(const IBuildManifest&)
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — []
427 Возвращает true
```

<a id="sym-1501768"></a>

## BuildPatchServices::FChunkDeltaOptimiserConfiguration::FChunkDeltaOptimiserConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 503 · prototype

```
BuildPatchServices::FChunkDeltaOptimiserConfiguration::FChunkDeltaOptimiserConfiguration()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497982)

Комментарий исходника

```
Default constructor
```

<a id="sym-1501769"></a>

## BuildPatchServices::FPatchDataEnumerationConfiguration::FPatchDataEnumerationConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 555 · prototype

```
BuildPatchServices::FPatchDataEnumerationConfiguration::FPatchDataEnumerationConfiguration()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497983)

Комментарий исходника

```
Default constructor
```

<a id="sym-1501770"></a>

## BuildPatchServices::FCompactifyConfiguration::FCompactifyConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 620 · prototype

```
BuildPatchServices::FCompactifyConfiguration::FCompactifyConfiguration()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497984)

Комментарий исходника

```
Default constructor
```

<a id="sym-1501771"></a>

## BuildPatchServices::FPackageChunksConfiguration::FPackageChunksConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 642 · prototype

```
BuildPatchServices::FPackageChunksConfiguration::FPackageChunksConfiguration()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497985)

Комментарий исходника

```
Default constructor
```

<a id="sym-1501772"></a>

## BuildPatchServices::FChunkHarvesterConfiguration::FChunkHarvesterConfiguration

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 681 · prototype

```
BuildPatchServices::FChunkHarvesterConfiguration::FChunkHarvesterConfiguration()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497987)

Комментарий исходника

```
Default constructor
```

<a id="sym-1501773"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 699 · function

```
const TCHAR * LexToString(BuildPatchServices::EFileSortOrder FileSortOrder)
```

AST · строки 699–709

```
701 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::EFileSortOrder::Value: return TEXT(#Value)
702 Выбор ветви — switch (FileSortOrder)
704   Вызывает CASE_ENUM_TO_STR(AlphabeticalFilename)
705   Вызывает CASE_ENUM_TO_STR(AlphabeticalTagThenFilename)
706   Ветка default
706     Возвращает TEXT("InvalidOrMax")
708 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501774"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 711 · function

```
void LexFromString(BuildPatchServices::EFileSortOrder & FileSortOrder,const TCHAR * Buffer)
```

AST · строки 711–725

```
713 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { FileSortOrder = BuildPatchServices::EFileSortOrder::Value; return; }
714 Объявляет — const TCHAR* const Prefix = TEXT("EFileSortOrder::");
715 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
716 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
718   Обновляет Buffer операцией += с PrefixLen
720 Вызывает RETURN_IF_EQUAL(AlphabeticalFilename)
721 Вызывает RETURN_IF_EQUAL(AlphabeticalTagThenFilename)
723 Записывает в FileSortOrder значение BuildPatchServices::EFileSortOrder::InvalidOrMax
724 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501775"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 726 · function

```
FString LexToString(const TOptional<BuildPatchServices::FDiffAbortThreshold> & DiffAbortThreshold)
```

AST · строки 726–746

```
728 Объявляет — constexpr auto* DiffAbortThresholdString = TEXT("Never Abort");
729 Если (!DiffAbortThreshold.IsSet())
731   Возвращает DiffAbortThresholdString
734 Выбор ветви — switch (DiffAbortThreshold.GetValue().Unit)
736   Ветка BuildPatchServices::EDiffAbortThresholdUnits::Absolute
737     Возвращает FString::FormatAsNumber(int32(DiffAbortThreshold.GetValue().Value / (1024 * 1024))) + TEXT(" MiB")
738   Ветка BuildPatchServices::EDiffAbortThresholdUnits::Percentage
739     Возвращает FString::FormatAsNumber(int32(DiffAbortThreshold.GetValue().Value)) + TEXT("%")
740   Ветка default
741     Вызывает checkf(false, TEXT("Unexpected EDiffAbortThresholdUnits value: %hhu"), EnumToUnderlyingType(DiffAbortThreshold.GetValue().Unit))
742     Выходит из ближайшего цикла или switch — break;
745 Возвращает DiffAbortThresholdString
```

<a id="sym-1501776"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchSettings.h, строка 748 · function

```
FString LexToString(BuildPatchServices::EDiffAbortThresholdUnits Unit)
```

AST · строки 748–760

```
750 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::EDiffAbortThresholdUnits::Value: return TEXT(#Value)
752 Выбор ветви — switch (Unit)
754   Вызывает CASE_ENUM_TO_STR(Absolute)
755   Вызывает CASE_ENUM_TO_STR(Percentage)
756   Ветка default
756     Возвращает FString::Printf(TEXT("Unexpected value: %hhu"), EnumToUnderlyingType(Unit))
759 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501777"></a>

## BuildPatchServices::StateToText

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchState.h, строка 66 · prototype

```
const FText & BuildPatchServices::StateToText(const EBuildPatchState & State)
```

Комментарий исходника

```
Returns the FText representation of the specified EBuildPatchState value. Used for displaying to the user.
@param State - The error type value.
@return The display text associated with the progress step.
```

<a id="sym-1501778"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchState.h, строка 71 · function

```
const TCHAR * LexToString(BuildPatchServices::EBuildPatchState State)
```

AST · строки 71–92

```
73 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::EBuildPatchState::Value: return TEXT(#Value)
74 Выбор ветви — switch (State)
76   Вызывает CASE_ENUM_TO_STR(Queued)
77   Вызывает CASE_ENUM_TO_STR(Initializing)
78   Вызывает CASE_ENUM_TO_STR(Resuming)
79   Вызывает CASE_ENUM_TO_STR(Downloading)
80   Вызывает CASE_ENUM_TO_STR(Installing)
81   Вызывает CASE_ENUM_TO_STR(RunningCustomUninstallAction)
82   Вызывает CASE_ENUM_TO_STR(MovingToInstall)
83   Вызывает CASE_ENUM_TO_STR(SettingAttributes)
84   Вызывает CASE_ENUM_TO_STR(BuildVerification)
85   Вызывает CASE_ENUM_TO_STR(CleanUp)
86   Вызывает CASE_ENUM_TO_STR(PrerequisitesInstall)
87   Вызывает CASE_ENUM_TO_STR(Completed)
88   Вызывает CASE_ENUM_TO_STR(Paused)
89   Ветка default
89     Возвращает TEXT("InvalidOrMax")
91 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501779"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchState.h, строка 94 · function

```
void LexFromString(BuildPatchServices::EBuildPatchState & Error,const TCHAR * Buffer)
```

AST · строки 94–120

```
96 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { Error = BuildPatchServices::EBuildPatchState::Value; return; }
97 Объявляет — const TCHAR* const Prefix = TEXT("EBuildPatchState::");
98 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
99 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
101   Обновляет Buffer операцией += с PrefixLen
103 Вызывает RETURN_IF_EQUAL(Queued)
104 Вызывает RETURN_IF_EQUAL(Initializing)
105 Вызывает RETURN_IF_EQUAL(Resuming)
106 Вызывает RETURN_IF_EQUAL(Downloading)
107 Вызывает RETURN_IF_EQUAL(Installing)
108 Вызывает RETURN_IF_EQUAL(RunningCustomUninstallAction)
109 Вызывает RETURN_IF_EQUAL(MovingToInstall)
110 Вызывает RETURN_IF_EQUAL(SettingAttributes)
111 Вызывает RETURN_IF_EQUAL(BuildVerification)
112 Вызывает RETURN_IF_EQUAL(CleanUp)
113 Вызывает RETURN_IF_EQUAL(PrerequisitesInstall)
114 Вызывает RETURN_IF_EQUAL(Completed)
115 Вызывает RETURN_IF_EQUAL(Paused)
117 Записывает в Error значение BuildPatchServices::EBuildPatchState::NUM_PROGRESS_STATES
118 Завершает вызов без значения
119 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501780"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchVerify.h, строка 50 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(BuildPatchServices::EVerifyError,BuildPatchServices::EVerifyError::FileMissing,BuildPatchServices::EVerifyError::FileSizeFailed)
```

[Одноимённые определения макроса](macros.md#macro-512)

<a id="sym-1501781"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchVerify.h, строка 54 · function

```
const TCHAR * LexToString(BuildPatchServices::EVerifyMode VerifyMode)
```

AST · строки 54–66

```
56 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::EVerifyMode::Value: return TEXT(#Value)
57 Выбор ветви — switch (VerifyMode)
59   Вызывает CASE_ENUM_TO_STR(ShaVerifyAllFiles)
60   Вызывает CASE_ENUM_TO_STR(ShaVerifyTouchedFiles)
61   Вызывает CASE_ENUM_TO_STR(FileSizeCheckAllFiles)
62   Вызывает CASE_ENUM_TO_STR(FileSizeCheckTouchedFiles)
63   Ветка default
63     Возвращает TEXT("InvalidOrMax")
65 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501782"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchVerify.h, строка 68 · function

```
void LexFromString(BuildPatchServices::EVerifyMode & VerifyMode,const TCHAR * Buffer)
```

AST · строки 68–84

```
70 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { VerifyMode = BuildPatchServices::EVerifyMode::Value; return; }
71 Объявляет — const TCHAR* const Prefix = TEXT("EVerifyMode::");
72 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
73 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
75   Обновляет Buffer операцией += с PrefixLen
77 Вызывает RETURN_IF_EQUAL(ShaVerifyAllFiles)
78 Вызывает RETURN_IF_EQUAL(ShaVerifyTouchedFiles)
79 Вызывает RETURN_IF_EQUAL(FileSizeCheckAllFiles)
80 Вызывает RETURN_IF_EQUAL(FileSizeCheckTouchedFiles)
82 Записывает в VerifyMode значение BuildPatchServices::EVerifyMode::InvalidOrMax
83 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501783"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchVerify.h, строка 88 · function

```
const TCHAR * LexToString(BuildPatchServices::EVerifyError VerifyError)
```

AST · строки 88–100

```
90 Операция — #define CASE_ENUM_TO_STR(Value) case BuildPatchServices::EVerifyError::Value: return TEXT(#Value)
91 Выбор ветви — switch (VerifyError)
93   Вызывает CASE_ENUM_TO_STR(FileMissing)
94   Вызывает CASE_ENUM_TO_STR(OpenFileFailed)
95   Вызывает CASE_ENUM_TO_STR(HashCheckFailed)
96   Вызывает CASE_ENUM_TO_STR(FileSizeFailed)
97   Ветка default
97     Возвращает TEXT("InvalidOrMax")
99 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501784"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/BuildPatchVerify.h, строка 102 · function

```
void LexFromString(BuildPatchServices::EVerifyError & VerifyError,const TCHAR * Buffer)
```

AST · строки 102–118

```
104 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { VerifyError = BuildPatchServices::EVerifyError::Value; return; }
105 Объявляет — const TCHAR* const Prefix = TEXT("EVerifyError::");
106 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
107 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
109   Обновляет Buffer операцией += с PrefixLen
111 Вызывает RETURN_IF_EQUAL(FileMissing)
112 Вызывает RETURN_IF_EQUAL(OpenFileFailed)
113 Вызывает RETURN_IF_EQUAL(HashCheckFailed)
114 Вызывает RETURN_IF_EQUAL(FileSizeFailed)
116 Записывает в VerifyError значение BuildPatchServices::EVerifyError::InvalidOrMax
117 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501785"></a>

## FBuildInstallStats::FBuildInstallStats

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 144 · function

```
FBuildInstallStats::FBuildInstallStats()
```

AST · строки 144–204

```
145 Инициализирует — : NumFilesInBuild(0) , NumFilesOutdated(0) , NumFilesToRemove(0) , NumChunksRequired(0) , ChunksQueuedForDownload(0) , ChunksLocallyAvailable(0) , ChunksInChunkDbs(0) , NumChunksDownloaded(0) , NumChunksRecycled(0) , NumChunksReadFromChunkDbs(0) , NumFailedDownloads(0) , NumBadDownloads(0) , NumAbortedDownloads(0) , NumRecycleFailures(0) , NumDriveStoreChunkLoads(0) , NumDriveStoreLoadFailures(0) , NumChunkDbChunksFailed(0) , TotalDownloadedData(0) , ActiveRequestCountPeak(0) , AverageDownloadSpeed(0.0) , PeakDownloadSpeed(0.0) , FinalDownloadSpeed(-1.0) , TheoreticalDownloadTime(0.0f) , TotalReadData(0) , AverageDiskReadSpeed(0.0) , PeakDiskReadSpeed(0.0) , TotalWrittenData(0) , AverageDiskWriteSpeed(0.0) , PeakDiskWriteSpeed(0.0) , NumFilesConstructed(0) , InitializeTime(0.0f) , ConstructTime(0.0f) , UninstallActionTime(0.0f) , MoveFromStageTime(0.0f) , FileAttributesTime(0.0f) , VerifyTime(0.0f) , CleanUpTime(0.0f) , PrereqTime(0.0f) , ProcessPausedTime(0.0f) , ProcessActiveTime(0.0f) , ProcessExecuteTime(0.0f) , ProcessSuccess(false) , NumInstallRetries(0) , FailureType(EBuildPatchInstallError::InitializationError) , RetryFailureTypes() , ErrorCode() , RetryErrorCodes() , FailureReasonText() , FinalProgress(0.0f) , OverallRequestSuccessRate(0.0f) , ExcellentDownloadHealthTime(0.0f) , GoodDownloadHealthTime(0.0f) , OkDownloadHealthTime(0.0f) , PoorDownloadHealthTime(0.0f) , DisconnectedDownloadHealthTime(0.0f) , ProcessRequiredDiskSpace(0) , ProcessAvailableDiskSpace(0) , CloudDirectoryStats() , ActionsStats()
204 Пустое тело функции.
```

<a id="sym-1501786"></a>

## IBuildInstaller::~IBuildInstaller

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 361 · prototype

```
IBuildInstaller::~IBuildInstaller()
```

Явное объявление · строки 361–361

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501787"></a>

## IBuildInstaller::StartInstallation

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 367 · prototype

```
bool IBuildInstaller::StartInstallation()
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501788"></a>

## IBuildInstaller::IsComplete

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 373 · prototype

```
bool IBuildInstaller::IsComplete() const
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501789"></a>

## IBuildInstaller::IsCanceled

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 379 · prototype

```
bool IBuildInstaller::IsCanceled() const
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501790"></a>

## IBuildInstaller::IsPaused

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 385 · prototype

```
bool IBuildInstaller::IsPaused() const
```

Явное объявление · строки 385–385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501791"></a>

## IBuildInstaller::IsResumable

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 391 · prototype

```
bool IBuildInstaller::IsResumable() const
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501792"></a>

## IBuildInstaller::IsUpdate

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 397 · prototype

```
bool IBuildInstaller::IsUpdate() const
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501793"></a>

## IBuildInstaller::IsRepair

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 403 · prototype

```
bool IBuildInstaller::IsRepair() const
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501794"></a>

## IBuildInstaller::IsVerifyOnly

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 409 · prototype

```
bool IBuildInstaller::IsVerifyOnly() const
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501795"></a>

## IBuildInstaller::IsUninstall

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 415 · prototype

```
bool IBuildInstaller::IsUninstall() const
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501796"></a>

## IBuildInstaller::CompletedSuccessfully

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 421 · prototype

```
bool IBuildInstaller::CompletedSuccessfully() const
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501797"></a>

## IBuildInstaller::HasError

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 427 · prototype

```
bool IBuildInstaller::HasError() const
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501798"></a>

## IBuildInstaller::GetErrorType

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 433 · prototype

```
EBuildPatchInstallError IBuildInstaller::GetErrorType() const
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501799"></a>

## IBuildInstaller::GetPercentageText

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 436 · prototype

```
FText IBuildInstaller::GetPercentageText() const
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501800"></a>

## IBuildInstaller::GetDownloadSpeedText

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 439 · prototype

```
FText IBuildInstaller::GetDownloadSpeedText() const
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501801"></a>

## IBuildInstaller::GetDownloadSpeed

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 445 · prototype

```
double IBuildInstaller::GetDownloadSpeed() const
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501802"></a>

## IBuildInstaller::GetInitialDownloadSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 448 · function

```
int64 IBuildInstaller::GetInitialDownloadSize() const
```

Возвращает результат GetTotalDownloadRequired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает GetTotalDownloadRequired()
```

<a id="sym-1501803"></a>

## IBuildInstaller::GetTotalDownloadRequired

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 454 · prototype

```
int64 IBuildInstaller::GetTotalDownloadRequired() const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501804"></a>

## IBuildInstaller::GetTotalDownloaded

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 460 · prototype

```
int64 IBuildInstaller::GetTotalDownloaded() const
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501805"></a>

## IBuildInstaller::GetState

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 466 · prototype

```
BuildPatchServices::EBuildPatchState IBuildInstaller::GetState() const
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501806"></a>

## IBuildInstaller::GetStatusText

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 469 · prototype

```
FText IBuildInstaller::GetStatusText() const
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501807"></a>

## IBuildInstaller::GetUpdateProgress

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 475 · prototype

```
float IBuildInstaller::GetUpdateProgress() const
```

Явное объявление · строки 475–475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501808"></a>

## IBuildInstaller::GetBuildStatistics

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 481 · prototype

```
FBuildInstallStats IBuildInstaller::GetBuildStatistics() const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501809"></a>

## IBuildInstaller::GetDownloadHealth

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 487 · prototype

```
EBuildPatchDownloadHealth IBuildInstaller::GetDownloadHealth() const
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501810"></a>

## IBuildInstaller::GetErrorText

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 493 · prototype

```
FText IBuildInstaller::GetErrorText() const
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501811"></a>

## IBuildInstaller::GetErrorCode

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 500 · prototype

```
FString IBuildInstaller::GetErrorCode() const
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501812"></a>

## IBuildInstaller::CancelInstall

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 505 · prototype

```
void IBuildInstaller::CancelInstall()
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501813"></a>

## IBuildInstaller::TogglePauseInstall

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 511 · prototype

```
bool IBuildInstaller::TogglePauseInstall()
```

Явное объявление · строки 511–511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501814"></a>

## IBuildInstaller::RegisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 517 · prototype

```
void IBuildInstaller::RegisterMessageHandler(BuildPatchServices::FMessageHandler * MessageHandler)
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501815"></a>

## IBuildInstaller::UnregisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 523 · prototype

```
void IBuildInstaller::UnregisterMessageHandler(BuildPatchServices::FMessageHandler * MessageHandler)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501816"></a>

## IBuildInstaller::GetConfiguration

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 530 · prototype

```
const BuildPatchServices::FBuildInstallerConfiguration & IBuildInstaller::GetConfiguration() const
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501817"></a>

## IBuildInstaller::SetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 536 · prototype

```
void IBuildInstaller::SetDownloadBytesPerSecondLimit(uint64 InDownloadRateLimitBps)
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501818"></a>

## IBuildInstaller::GetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 542 · prototype

```
uint64 IBuildInstaller::GetDownloadBytesPerSecondLimit() const
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501819"></a>

## IBuildInstaller::GetDebugText

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 547 · function

```
void IBuildInstaller::GetDebugText(TArray<FString> & Output)
```

AST · строки 547–547

```
547 Пустое тело функции.
```

<a id="sym-1501820"></a>

## IBuildInstaller::GetFilesInstalledToMemory

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 555 · prototype

```
TMap<FString,TArray64<uint8>> & IBuildInstaller::GetFilesInstalledToMemory()
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501821"></a>

## IBuildInstaller::SetPerFileSubdirectories

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 563 · prototype

```
void IBuildInstaller::SetPerFileSubdirectories(TMap<FString,FString> && InOldPerFileSubdirectories,TMap<FString,FString> && InNewPerFileSubdirectories)
```

Явное объявление · строки 563–563

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501822"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 568 · function

```
const TCHAR * LexToString(EBuildPatchInstallError Error)
```

AST · строки 568–589

```
570 Операция — #define CASE_ENUM_TO_STR(Value) case EBuildPatchInstallError::Value: return TEXT(#Value)
571 Выбор ветви — switch (Error)
573   Вызывает CASE_ENUM_TO_STR(NoError)
574   Вызывает CASE_ENUM_TO_STR(DownloadError)
575   Вызывает CASE_ENUM_TO_STR(FileConstructionFail)
576   Вызывает CASE_ENUM_TO_STR(MoveFileToInstall)
577   Вызывает CASE_ENUM_TO_STR(BuildVerifyFail)
578   Вызывает CASE_ENUM_TO_STR(ApplicationClosing)
579   Вызывает CASE_ENUM_TO_STR(ApplicationError)
580   Вызывает CASE_ENUM_TO_STR(UserCanceled)
581   Вызывает CASE_ENUM_TO_STR(PrerequisiteError)
582   Вызывает CASE_ENUM_TO_STR(InitializationError)
583   Вызывает CASE_ENUM_TO_STR(PathLengthExceeded)
584   Вызывает CASE_ENUM_TO_STR(OutOfDiskSpace)
585   Вызывает CASE_ENUM_TO_STR(CustomUninstallActionError)
586   Ветка default
586     Возвращает TEXT("InvalidOrMax")
588 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501823"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 591 · function

```
void LexFromString(EBuildPatchInstallError & Error,const TCHAR * Buffer)
```

AST · строки 591–617

```
593 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { Error = EBuildPatchInstallError::Value; return; }
594 Объявляет — const TCHAR* const Prefix = TEXT("EBuildPatchInstallError::");
595 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
596 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
598   Обновляет Buffer операцией += с PrefixLen
600 Вызывает RETURN_IF_EQUAL(NoError)
601 Вызывает RETURN_IF_EQUAL(DownloadError)
602 Вызывает RETURN_IF_EQUAL(FileConstructionFail)
603 Вызывает RETURN_IF_EQUAL(MoveFileToInstall)
604 Вызывает RETURN_IF_EQUAL(BuildVerifyFail)
605 Вызывает RETURN_IF_EQUAL(ApplicationClosing)
606 Вызывает RETURN_IF_EQUAL(ApplicationError)
607 Вызывает RETURN_IF_EQUAL(UserCanceled)
608 Вызывает RETURN_IF_EQUAL(PrerequisiteError)
609 Вызывает RETURN_IF_EQUAL(InitializationError)
610 Вызывает RETURN_IF_EQUAL(PathLengthExceeded)
611 Вызывает RETURN_IF_EQUAL(OutOfDiskSpace)
612 Вызывает RETURN_IF_EQUAL(CustomUninstallActionError)
614 Записывает в Error значение EBuildPatchInstallError::InvalidOrMax
615 Завершает вызов без значения
616 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501824"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 621 · function

```
const TCHAR * LexToString(EBuildPatchDownloadHealth Error)
```

AST · строки 621–634

```
623 Операция — #define CASE_ENUM_TO_STR(Value) case EBuildPatchDownloadHealth::Value: return TEXT(#Value)
624 Выбор ветви — switch (Error)
626   Вызывает CASE_ENUM_TO_STR(Disconnected)
627   Вызывает CASE_ENUM_TO_STR(Poor)
628   Вызывает CASE_ENUM_TO_STR(OK)
629   Вызывает CASE_ENUM_TO_STR(Good)
630   Вызывает CASE_ENUM_TO_STR(Excellent)
631   Ветка default
631     Возвращает TEXT("InvalidOrMax")
633 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501825"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstaller.h, строка 636 · function

```
void LexFromString(EBuildPatchDownloadHealth & Error,const TCHAR * Buffer)
```

AST · строки 636–654

```
638 Операция — #define RETURN_IF_EQUAL(Value) if (FCString::Stricmp(Buffer, TEXT(#Value)) == 0) { Error = EBuildPatchDownloadHealth::Value; return; }
639 Объявляет — const TCHAR* const Prefix = TEXT("EBuildPatchDownloadHealth::");
640 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
641 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
643   Обновляет Buffer операцией += с PrefixLen
645 Вызывает RETURN_IF_EQUAL(Disconnected)
646 Вызывает RETURN_IF_EQUAL(Poor)
647 Вызывает RETURN_IF_EQUAL(OK)
648 Вызывает RETURN_IF_EQUAL(Good)
649 Вызывает RETURN_IF_EQUAL(Excellent)
651 Записывает в Error значение EBuildPatchDownloadHealth::NUM_Values
652 Завершает вызов без значения
653 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501826"></a>

## BuildPatchServices::IBuildInstallerThread::~IBuildInstallerThread

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstallerSharedContext.h, строка 19 · prototype

```
BuildPatchServices::IBuildInstallerThread::~IBuildInstallerThread()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501827"></a>

## BuildPatchServices::IBuildInstallerThread::RunTask

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstallerSharedContext.h, строка 25 · prototype

```
void BuildPatchServices::IBuildInstallerThread::RunTask(TUniqueFunction<void ()> Task)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501828"></a>

## IBuildInstallerSharedContext::~IBuildInstallerSharedContext

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstallerSharedContext.h, строка 38 · prototype

```
IBuildInstallerSharedContext::~IBuildInstallerSharedContext()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501829"></a>

## IBuildInstallerSharedContext::CreateThread

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstallerSharedContext.h, строка 44 · prototype

```
BuildPatchServices::IBuildInstallerThread * IBuildInstallerSharedContext::CreateThread()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501830"></a>

## IBuildInstallerSharedContext::ReleaseThread

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstallerSharedContext.h, строка 49 · prototype

```
void IBuildInstallerSharedContext::ReleaseThread(BuildPatchServices::IBuildInstallerThread * Thread)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501831"></a>

## IBuildInstallerSharedContext::PreallocateThreads

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstallerSharedContext.h, строка 55 · prototype

```
void IBuildInstallerSharedContext::PreallocateThreads(uint32 NumThreads)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501832"></a>

## IBuildInstallerSharedContext::NumThreadsPerInstaller

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildInstallerSharedContext.h, строка 60 · prototype

```
uint32 IBuildInstallerSharedContext::NumThreadsPerInstaller(bool bUseChunkDBs,bool bHasInstallSource) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501833"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 36 · prototype

```
ENUM_CLASS_FLAGS(EFileMetaFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1501834"></a>

## IManifestField::~IManifestField

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 47 · prototype

```
IManifestField::~IManifestField()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501835"></a>

## IManifestField::AsString

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 53 · prototype

```
FString IManifestField::AsString() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501836"></a>

## IManifestField::AsDouble

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 59 · prototype

```
double IManifestField::AsDouble() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501837"></a>

## IManifestField::AsInteger

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 65 · prototype

```
int64 IManifestField::AsInteger() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501838"></a>

## IBuildManifest::~IBuildManifest

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 77 · prototype

```
IBuildManifest::~IBuildManifest()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501839"></a>

## IBuildManifest::GetFeatureLevel

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 83 · prototype

```
BuildPatchServices::EFeatureLevel IBuildManifest::GetFeatureLevel() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501840"></a>

## IBuildManifest::GetAppID

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 89 · prototype

```
uint32 IBuildManifest::GetAppID() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501841"></a>

## IBuildManifest::GetAppName

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 95 · prototype

```
const FString & IBuildManifest::GetAppName() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501842"></a>

## IBuildManifest::GetVersionString

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 101 · prototype

```
const FString & IBuildManifest::GetVersionString() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501843"></a>

## IBuildManifest::GetUniqueBuildId

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 107 · prototype

```
const FString & IBuildManifest::GetUniqueBuildId() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501844"></a>

## IBuildManifest::GetEncryptionSecretId

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 114 · prototype

```
const FGuid & IBuildManifest::GetEncryptionSecretId(bool * bOutIsManifestEncrypted=nullptr) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501845"></a>

## IBuildManifest::IsManifestEncrypted

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 120 · prototype

```
bool IBuildManifest::IsManifestEncrypted() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501846"></a>

## IBuildManifest::IsOriginallyFullyEncrypted

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 127 · prototype

```
bool IBuildManifest::IsOriginallyFullyEncrypted() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501847"></a>

## IBuildManifest::GetNecessaryEncryptionSecretIds

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 133 · prototype

```
TSet<FGuid> IBuildManifest::GetNecessaryEncryptionSecretIds() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501848"></a>

## IBuildManifest::GetLaunchExe

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 139 · prototype

```
const FString & IBuildManifest::GetLaunchExe() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501849"></a>

## IBuildManifest::GetLaunchCommand

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 145 · prototype

```
const FString & IBuildManifest::GetLaunchCommand() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501850"></a>

## IBuildManifest::GetPrereqIds

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 151 · prototype

```
const TSet<FString> & IBuildManifest::GetPrereqIds() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501851"></a>

## IBuildManifest::GetPrereqName

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 157 · prototype

```
const FString & IBuildManifest::GetPrereqName() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501852"></a>

## IBuildManifest::GetPrereqPath

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 163 · prototype

```
const FString & IBuildManifest::GetPrereqPath() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501853"></a>

## IBuildManifest::GetPrereqArgs

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 169 · prototype

```
const FString & IBuildManifest::GetPrereqArgs() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501854"></a>

## IBuildManifest::GetUninstallActionPath

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 175 · prototype

```
const FString & IBuildManifest::GetUninstallActionPath() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501855"></a>

## IBuildManifest::GetUninstallActionArgs

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 181 · prototype

```
const FString & IBuildManifest::GetUninstallActionArgs() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501856"></a>

## IBuildManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 187 · prototype

```
int64 IBuildManifest::GetDownloadSize() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501857"></a>

## IBuildManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 194 · prototype

```
int64 IBuildManifest::GetDownloadSize(const TSet<FString> & Tags) const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501858"></a>

## IBuildManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 202 · prototype

```
int64 IBuildManifest::GetDeltaDownloadSize(const TSet<FString> & Tags,const IBuildManifestRef & PreviousVersion) const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501859"></a>

## IBuildManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 211 · prototype

```
int64 IBuildManifest::GetDeltaDownloadSize(const TSet<FString> & Tags,const IBuildManifestRef & PreviousVersion,const TSet<FString> & PreviousTags) const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501860"></a>

## IBuildManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 217 · prototype

```
int64 IBuildManifest::GetBuildSize() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501861"></a>

## IBuildManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 224 · prototype

```
int64 IBuildManifest::GetBuildSize(const TSet<FString> & Tags) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501862"></a>

## IBuildManifest::GetBuildFileList

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 230 · prototype

```
TArray<FString> IBuildManifest::GetBuildFileList() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501863"></a>

## IBuildManifest::GetBuildFileListView

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 237 · prototype

```
TArray<FStringView> IBuildManifest::GetBuildFileListView() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501864"></a>

## IBuildManifest::GetBuildFileList

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 244 · prototype

```
TArray<FString> IBuildManifest::GetBuildFileList(const TSet<FString> & Tags) const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501865"></a>

## IBuildManifest::GetBuildFileListView

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 251 · prototype

```
TArray<FStringView> IBuildManifest::GetBuildFileListView(const TSet<FString> & Tags) const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501866"></a>

## IBuildManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 258 · prototype

```
int64 IBuildManifest::GetFileSize(FStringView Filename) const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501867"></a>

## IBuildManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 265 · prototype

```
int64 IBuildManifest::GetFileSize(const TArray<FString> & Filenames) const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501868"></a>

## IBuildManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 272 · prototype

```
int64 IBuildManifest::GetFileSize(const TSet<FString> & Filenames) const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501869"></a>

## IBuildManifest::GetFileMetaFlags

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 279 · prototype

```
EFileMetaFlags IBuildManifest::GetFileMetaFlags(const FString & Filename) const
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501870"></a>

## IBuildManifest::GetFileMD5Hash

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 286 · prototype

```
const FMD5Hash * IBuildManifest::GetFileMD5Hash(const FString & Filename) const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501871"></a>

## IBuildManifest::GetFileSHA1Hash

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 293 · prototype

```
const FSHAHash * IBuildManifest::GetFileSHA1Hash(const FString & Filename) const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501872"></a>

## IBuildManifest::GetFileSHA256Hash

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 300 · prototype

```
const FSHA256Signature * IBuildManifest::GetFileSHA256Hash(const FString & Filename) const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501873"></a>

## IBuildManifest::GetFileMIMEType

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 307 · prototype

```
const FString * IBuildManifest::GetFileMIMEType(const FString & Filename) const
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501874"></a>

## IBuildManifest::GetFileTagList

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 313 · prototype

```
TSet<FString> IBuildManifest::GetFileTagList() const
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501875"></a>

## IBuildManifest::GetFileTagList

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 319 · prototype

```
void IBuildManifest::GetFileTagList(TSet<FString> & Tags) const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501876"></a>

## IBuildManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 326 · prototype

```
void IBuildManifest::GetOutdatedFiles(const IBuildManifestRef & OldManifest,TSet<FString> & OutdatedFiles) const
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501877"></a>

## IBuildManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 333 · prototype

```
void IBuildManifest::GetRemovableFiles(const IBuildManifestRef & OldManifest,TArray<FString> & RemovableFiles) const
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501878"></a>

## IBuildManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 340 · prototype

```
void IBuildManifest::GetRemovableFiles(const TCHAR * InstallPath,TArray<FString> & RemovableFiles) const
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501879"></a>

## IBuildManifest::GetChunksRequiredForFiles

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 347 · prototype

```
void IBuildManifest::GetChunksRequiredForFiles(const TSet<FString> & Filenames,TSet<FGuid> & RequiredChunks) const
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501880"></a>

## IBuildManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 354 · prototype

```
int64 IBuildManifest::GetDataSize(const FGuid & DataGuid) const
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501881"></a>

## IBuildManifest::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 362 · prototype

```
bool IBuildManifest::GetChunkShaHash(const FGuid & ChunkGuid,FSHAHash & OutHash) const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501882"></a>

## IBuildManifest::GetChunkEncryptionSecretId

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 370 · prototype

```
bool IBuildManifest::GetChunkEncryptionSecretId(const FGuid & ChunkGuid,FGuid & OutEncryptionSecretId) const
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501883"></a>

## IBuildManifest::NeedsResaving

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 376 · prototype

```
bool IBuildManifest::NeedsResaving() const
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501884"></a>

## IBuildManifest::CopyCustomFields

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 383 · prototype

```
void IBuildManifest::CopyCustomFields(const IBuildManifestRef & Other,bool bClobber)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501885"></a>

## IBuildManifest::GetCustomFieldNames

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 389 · prototype

```
TArray<FString> IBuildManifest::GetCustomFieldNames() const
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501886"></a>

## IBuildManifest::GetCustomField

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 396 · prototype

```
const IManifestFieldPtr IBuildManifest::GetCustomField(const FString & FieldName) const
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501887"></a>

## IBuildManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 404 · prototype

```
const IManifestFieldPtr IBuildManifest::SetCustomField(const FString & FieldName,const FString & Value)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501888"></a>

## IBuildManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 405 · prototype

```
const IManifestFieldPtr IBuildManifest::SetCustomField(const FString & FieldName,const double & Value)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501889"></a>

## IBuildManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 406 · prototype

```
const IManifestFieldPtr IBuildManifest::SetCustomField(const FString & FieldName,const int64 & Value)
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501890"></a>

## IBuildManifest::RemoveCustomField

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 412 · prototype

```
void IBuildManifest::RemoveCustomField(const FString & FieldName)
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501891"></a>

## IBuildManifest::Duplicate

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildManifest.h, строка 419 · prototype

```
IBuildManifestRef IBuildManifest::Duplicate() const
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501892"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FBuildPatchInstallerDelegate,const IBuildInstallerRef &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FBuildPatchInstallerDelegate,const IBuildInstallerRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1501893"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FBuildPatchBoolManifestDelegate,bool,IBuildManifestRef)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FBuildPatchBoolManifestDelegate,bool,IBuildManifestRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1501894"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FSingleChunkWrittenDelegate,FString,FString)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FSingleChunkWrittenDelegate,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1501895"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FManifestCreatedDelegate,FString,FString,FString)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FManifestCreatedDelegate,FString,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1501896"></a>

## IBuildPatchServicesModule::~IBuildPatchServicesModule

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 43 · prototype

```
IBuildPatchServicesModule::~IBuildPatchServicesModule()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501897"></a>

## IBuildPatchServicesModule::CreateBuildInstaller

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 51 · prototype

```
IBuildInstallerRef IBuildPatchServicesModule::CreateBuildInstaller(BuildPatchServices::FBuildInstallerConfiguration Configuration,FBuildPatchInstallerDelegate OnComplete) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501898"></a>

## IBuildPatchServicesModule::CreateBuildInstallerSharedContext

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 58 · prototype

```
IBuildInstallerSharedContextRef IBuildPatchServicesModule::CreateBuildInstallerSharedContext(const TCHAR * DebugName) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501899"></a>

## IBuildPatchServicesModule::CreateBuildStatistics

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 65 · prototype

```
BuildPatchServices::IBuildStatisticsRef IBuildPatchServicesModule::CreateBuildStatistics(const IBuildInstallerRef & Installer) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501900"></a>

## IBuildPatchServicesModule::CreateDirectoryChunker

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 72 · prototype

```
BuildPatchServices::IDirectoryChunkerRef IBuildPatchServicesModule::CreateDirectoryChunker(BuildPatchServices::FDirectoryChunkerConfiguration Configuration) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501901"></a>

## IBuildPatchServicesModule::CreatePatchDataEnumeration

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 79 · prototype

```
BuildPatchServices::IPatchDataEnumerationRef IBuildPatchServicesModule::CreatePatchDataEnumeration(BuildPatchServices::FPatchDataEnumerationConfiguration Configuration) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501902"></a>

## IBuildPatchServicesModule::CreateChunkDeltaOptimiser

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 86 · prototype

```
BuildPatchServices::IChunkDeltaOptimiserRef IBuildPatchServicesModule::CreateChunkDeltaOptimiser(BuildPatchServices::FChunkDeltaOptimiserConfiguration Configuration) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501903"></a>

## IBuildPatchServicesModule::CreateChunkHarvester

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 93 · prototype

```
BuildPatchServices::IChunkHarvesterRef IBuildPatchServicesModule::CreateChunkHarvester(BuildPatchServices::FChunkHarvesterConfiguration Configuration) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501904"></a>

## IBuildPatchServicesModule::LoadManifestFromFile

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 100 · prototype

```
IBuildManifestPtr IBuildPatchServicesModule::LoadManifestFromFile(const FString & Filename)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501905"></a>

## IBuildPatchServicesModule::MakeManifestFromData

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 107 · prototype

```
IBuildManifestPtr IBuildPatchServicesModule::MakeManifestFromData(const TArray<uint8> & ManifestData)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501906"></a>

## IBuildPatchServicesModule::SaveManifestToFile

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 115 · prototype

```
bool IBuildPatchServicesModule::SaveManifestToFile(const FString & Filename,IBuildManifestRef Manifest)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501907"></a>

## IBuildPatchServicesModule::GetInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 121 · prototype

```
TSet<FString> IBuildPatchServicesModule::GetInstalledPrereqIds() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501908"></a>

## IBuildPatchServicesModule::GetInstallers

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 127 · prototype

```
const TArray<IBuildInstallerRef> & IBuildPatchServicesModule::GetInstallers() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501909"></a>

## IBuildPatchServicesModule::SetStagingDirectory

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 133 · prototype

```
void IBuildPatchServicesModule::SetStagingDirectory(const FString & StagingDir)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501910"></a>

## IBuildPatchServicesModule::SetCloudDirectory

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 139 · prototype

```
void IBuildPatchServicesModule::SetCloudDirectory(FString CloudDir)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501911"></a>

## IBuildPatchServicesModule::SetCloudDirectories

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 146 · prototype

```
void IBuildPatchServicesModule::SetCloudDirectories(TArray<FString> CloudDirs)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501912"></a>

## IBuildPatchServicesModule::SetBackupDirectory

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 152 · prototype

```
void IBuildPatchServicesModule::SetBackupDirectory(const FString & BackupDir)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501913"></a>

## IBuildPatchServicesModule::SetAnalyticsProvider

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 158 · prototype

```
void IBuildPatchServicesModule::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501914"></a>

## IBuildPatchServicesModule::RegisterAppInstallation

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 165 · prototype

```
void IBuildPatchServicesModule::RegisterAppInstallation(IBuildManifestRef AppManifest,const FString AppInstallDirectory)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501915"></a>

## IBuildPatchServicesModule::UnregisterAppInstallation

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 172 · prototype

```
bool IBuildPatchServicesModule::UnregisterAppInstallation(const FString AppInstallDirectory)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501916"></a>

## IBuildPatchServicesModule::RegisterEncryptionSecret

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 179 · prototype

```
void IBuildPatchServicesModule::RegisterEncryptionSecret(const FGuid & EncryptionSecretId,TArray<uint8> EncryptionSecretKey)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501917"></a>

## IBuildPatchServicesModule::UnregisterEncryptionSecret

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 186 · prototype

```
bool IBuildPatchServicesModule::UnregisterEncryptionSecret(const FGuid & EncryptionSecretId)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501918"></a>

## IBuildPatchServicesModule::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 193 · prototype

```
bool IBuildPatchServicesModule::CreateRandomBytes(const TArrayView<uint8> OutData)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501919"></a>

## IBuildPatchServicesModule::CancelAllInstallers

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 199 · prototype

```
void IBuildPatchServicesModule::CancelAllInstallers(bool WaitForThreads)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501920"></a>

## IBuildPatchServicesModule::CompactifyCloudDirectory

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 207 · prototype

```
bool IBuildPatchServicesModule::CompactifyCloudDirectory(const BuildPatchServices::FCompactifyConfiguration & Configuration)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501921"></a>

## IBuildPatchServicesModule::VerifyChunkData

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 216 · prototype

```
bool IBuildPatchServicesModule::VerifyChunkData(const FString & SearchPath,const FString & OutputFile)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501922"></a>

## IBuildPatchServicesModule::PackageChunkData

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 224 · prototype

```
bool IBuildPatchServicesModule::PackageChunkData(const BuildPatchServices::FPackageChunksConfiguration & Configuration)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501923"></a>

## IBuildPatchServicesModule::MergeManifests

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 239 · prototype

```
bool IBuildPatchServicesModule::MergeManifests(const FString & ManifestFilePathA,const FString & ManifestFilePathB,const FString & ManifestFilePathC,const FString & NewVersionString,const FString & SelectionDetailFilePath)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501924"></a>

## IBuildPatchServicesModule::MergeManifests

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 251 · prototype

```
IBuildManifestPtr IBuildPatchServicesModule::MergeManifests(const IBuildManifestRef & ManifestA,const IBuildManifestRef & ManifestB,const FString & NewVersionString,const TSet<FString> & FilesFromA,const TSet<FString> & FilesFromB)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501925"></a>

## IBuildPatchServicesModule::DiffManifests

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 259 · prototype

```
bool IBuildPatchServicesModule::DiffManifests(const BuildPatchServices::FDiffManifestsConfiguration & Configuration)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501926"></a>

## IBuildPatchServicesModule::DECLARE_EVENT

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 264 · prototype

```
IBuildPatchServicesModule::DECLARE_EVENT(IBuildPatchServicesModule,FSimpleEvent)
```

Явное объявление · строки 264–264

```
Объявляет событие. Аргументы объявления — (IBuildPatchServicesModule,FSimpleEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1501927"></a>

## IBuildPatchServicesModule::MakeManifestFromJSON

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 271 · prototype

```
IBuildManifestPtr IBuildPatchServicesModule::MakeManifestFromJSON(const FString & ManifestJSON)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501928"></a>

## IBuildPatchServicesModule::EnumerateManifestData

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 274 · function

```
bool IBuildPatchServicesModule::EnumerateManifestData(const FString & ManifestFilePath,const FString & OutputFile,bool bIncludeSizes)
```

AST · строки 274–282

```
276 Объявляет — BuildPatchServices::FPatchDataEnumerationConfiguration Configuration;
277 Записывает в Configuration.InputFile значение ManifestFilePath
278 Записывает в Configuration.OutputFile значение OutputFile
279 Записывает в Configuration.bIncludeSizes значение bIncludeSizes
280 Объявляет — BuildPatchServices::IPatchDataEnumerationRef PatchDataEnumeration = CreatePatchDataEnumeration(MoveTemp(Configuration));
281 Возвращает PatchDataEnumeration->Run()
```

<a id="sym-1501929"></a>

## IBuildPatchServicesModule::ChunkBuildDirectory

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 285 · function

```
bool IBuildPatchServicesModule::ChunkBuildDirectory(const BuildPatchServices::FChunkBuildConfiguration & Configuration)
```

AST · строки 285–289

```
287 Объявляет — BuildPatchServices::IDirectoryChunkerRef DirectoryChunker = CreateDirectoryChunker(Configuration);
288 Возвращает DirectoryChunker->Run()
```

<a id="sym-1501930"></a>

## IBuildPatchServicesModule::EnumeratePatchData

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 292 · function

```
bool IBuildPatchServicesModule::EnumeratePatchData(const BuildPatchServices::FPatchDataEnumerationConfiguration & Configuration)
```

AST · строки 292–296

```
294 Объявляет — BuildPatchServices::IPatchDataEnumerationRef PatchDataEnumeration = CreatePatchDataEnumeration(Configuration);
295 Возвращает PatchDataEnumeration->Run()
```

<a id="sym-1501931"></a>

## IBuildPatchServicesModule::OptimiseChunkDelta

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 299 · function

```
bool IBuildPatchServicesModule::OptimiseChunkDelta(const BuildPatchServices::FChunkDeltaOptimiserConfiguration & Configuration)
```

AST · строки 299–303

```
301 Объявляет — BuildPatchServices::IChunkDeltaOptimiserRef ChunkDeltaOptimiser = CreateChunkDeltaOptimiser(Configuration);
302 Возвращает ChunkDeltaOptimiser->Run()
```

<a id="sym-1501932"></a>

## IBuildPatchServicesModule::GenerateChunksManifestFromDirectory

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 306 · function

```
bool IBuildPatchServicesModule::GenerateChunksManifestFromDirectory(const BuildPatchServices::FGenerationConfiguration & Configuration)
```

AST · строки 306–310

```
308 Объявляет — BuildPatchServices::IDirectoryChunkerRef DirectoryChunker = CreateDirectoryChunker(Configuration);
309 Возвращает DirectoryChunker->Run()
```

<a id="sym-1501933"></a>

## IBuildPatchServicesModule::StartBuildInstall

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 313 · function

```
IBuildInstallerPtr IBuildPatchServicesModule::StartBuildInstall(IBuildManifestPtr CurrentManifest,IBuildManifestPtr InstallManifest,const FString & InstallDirectory,FBuildPatchBoolManifestDelegate OnCompleteDelegate,bool bIsRepair=false,TSet<FString> InstallTags=TSet<FString> ())
```

AST · строки 313–323

```
315 Объявляет — BuildPatchServices::FBuildInstallerConfiguration InstallerConfiguration({ BuildPatchServices::FInstallerAction::MakeInstallOrUpdate(CurrentManifest, InstallManifest.ToSharedRef(), InstallTags) });
316 Объявляет — FBuildPatchInstallerDelegate CompleteDelegate = FBuildPatchInstallerDelegate::CreateLambda([OnCompleteDelegate, InstallManifest](const IBuildInstallerRef& Installer) { OnCompleteDelegate.ExecuteIfBound(Installer->CompletedSuccessfully(), InstallManifest.ToSharedRef()); });
320 Объявляет — IBuildInstallerRef Installer = CreateBuildInstaller(InstallerConfiguration, CompleteDelegate);
321 Вызывает Installer->StartInstallation()
322 Возвращает Installer
```

<a id="sym-1501934"></a>

## IBuildPatchServicesModule::StartBuildInstall::__anon5ee7e2690102

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 317 · function

```
IBuildPatchServicesModule::StartBuildInstall::__anon5ee7e2690102(const IBuildInstallerRef& Installer)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [OnCompleteDelegate, InstallManifest]
318 Вызывает OnCompleteDelegate.ExecuteIfBound(Installer->CompletedSuccessfully(), InstallManifest.ToSharedRef())
```

<a id="sym-1501935"></a>

## IBuildPatchServicesModule::StartBuildInstallStageOnly

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 326 · function

```
IBuildInstallerPtr IBuildPatchServicesModule::StartBuildInstallStageOnly(IBuildManifestPtr CurrentManifest,IBuildManifestPtr InstallManifest,const FString & InstallDirectory,FBuildPatchBoolManifestDelegate OnCompleteDelegate,bool bIsRepair=false,TSet<FString> InstallTags=TSet<FString> ())
```

AST · строки 326–337

```
328 Объявляет — BuildPatchServices::FBuildInstallerConfiguration InstallerConfiguration({ BuildPatchServices::FInstallerAction::MakeInstallOrUpdate(CurrentManifest, InstallManifest.ToSharedRef(), InstallTags) });
329 Записывает в InstallerConfiguration.InstallMode значение BuildPatchServices::EInstallMode::StageFiles
330 Объявляет — FBuildPatchInstallerDelegate CompleteDelegate = FBuildPatchInstallerDelegate::CreateLambda([OnCompleteDelegate, InstallManifest](const IBuildInstallerRef& Installer) { OnCompleteDelegate.ExecuteIfBound(Installer->CompletedSuccessfully(), InstallManifest.ToSharedRef()); });
334 Объявляет — IBuildInstallerRef Installer = CreateBuildInstaller(InstallerConfiguration, CompleteDelegate);
335 Вызывает Installer->StartInstallation()
336 Возвращает Installer
```

<a id="sym-1501936"></a>

## IBuildPatchServicesModule::StartBuildInstallStageOnly::__anon5ee7e2690202

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 331 · function

```
IBuildPatchServicesModule::StartBuildInstallStageOnly::__anon5ee7e2690202(const IBuildInstallerRef& Installer)
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — [OnCompleteDelegate, InstallManifest]
332 Вызывает OnCompleteDelegate.ExecuteIfBound(Installer->CompletedSuccessfully(), InstallManifest.ToSharedRef())
```

<a id="sym-1501937"></a>

## IBuildPatchServicesModule::StartBuildInstall

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 340 · function

```
IBuildInstallerRef IBuildPatchServicesModule::StartBuildInstall(BuildPatchServices::FInstallerConfiguration Configuration,FBuildPatchBoolManifestDelegate OnCompleteDelegate)
```

AST · строки 340–369

```
342 Объявляет — FBuildPatchInstallerDelegate CompleteDelegate = FBuildPatchInstallerDelegate::CreateLambda([Configuration, OnCompleteDelegate](const IBuildInstallerRef& Installer) { OnCompleteDelegate.ExecuteIfBound(Installer->CompletedSuccessfully(), Configuration.InstallManifest); });
346 Объявляет — TArray<BuildPatchServices::FInstallerAction> Actions;
347 Если (Configuration.bIsRepair)
349   Вызывает Actions.Add(BuildPatchServices::FInstallerAction::MakeRepair(Configuration.InstallManifest, Configuration.InstallTags))
351 Иначе
353   Вызывает Actions.Add(BuildPatchServices::FInstallerAction::MakeInstallOrUpdate(Configuration.CurrentManifest, Configuration.InstallManifest, Configuration.InstallTags))
355 Объявляет — BuildPatchServices::FBuildInstallerConfiguration BuildInstallerConfiguration(MoveTemp(Actions));
356 Записывает в BuildInstallerConfiguration.InstallDirectory значение Configuration.InstallDirectory
357 Записывает в BuildInstallerConfiguration.StagingDirectory значение Configuration.StagingDirectory
358 Записывает в BuildInstallerConfiguration.BackupDirectory значение Configuration.BackupDirectory
359 Записывает в BuildInstallerConfiguration.ChunkDatabaseFiles значение Configuration.ChunkDatabaseFiles
360 Записывает в BuildInstallerConfiguration.CloudDirectories значение Configuration.CloudDirectories
361 Записывает в BuildInstallerConfiguration.InstallMode значение Configuration.InstallMode
362 Записывает в BuildInstallerConfiguration.VerifyMode значение Configuration.VerifyMode
363 Записывает в BuildInstallerConfiguration.DeltaPolicy значение Configuration.DeltaPolicy
364 Записывает в BuildInstallerConfiguration.bRunRequiredPrereqs значение Configuration.bRunRequiredPrereqs
365 Записывает в BuildInstallerConfiguration.bAllowConcurrentExecution значение Configuration.bAllowConcurrentExecution
366 Объявляет — IBuildInstallerRef Installer = CreateBuildInstaller(BuildInstallerConfiguration, CompleteDelegate);
367 Вызывает Installer->StartInstallation()
368 Возвращает Installer
```

<a id="sym-1501938"></a>

## IBuildPatchServicesModule::StartBuildInstall::__anon5ee7e2690302

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildPatchServicesModule.h, строка 343 · function

```
IBuildPatchServicesModule::StartBuildInstall::__anon5ee7e2690302(const IBuildInstallerRef& Installer)
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [Configuration, OnCompleteDelegate]
344 Вызывает OnCompleteDelegate.ExecuteIfBound(Installer->CompletedSuccessfully(), Configuration.InstallManifest)
```

<a id="sym-1501939"></a>

## BuildPatchServices::FFileOperation::FFileOperation

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 73 · prototype

```
BuildPatchServices::FFileOperation::FFileOperation(FString Filename,const FGuid & DataId,uint64 Offest,uint64 Size,EFileOperationState CurrentState)
```

[Разбор связанной реализации](symbols-1500.md#sym-1499442)

<a id="sym-1501940"></a>

## BuildPatchServices::FFileOperation::~FFileOperation

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 74 · prototype

```
BuildPatchServices::FFileOperation::~FFileOperation()
```

[Разбор связанной реализации](symbols-1500.md#sym-1499443)

<a id="sym-1501941"></a>

## BuildPatchServices::IBuildStatistics::~IBuildStatistics

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 111 · prototype

```
BuildPatchServices::IBuildStatistics::~IBuildStatistics()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501942"></a>

## BuildPatchServices::IBuildStatistics::GetConfiguration

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 116 · prototype

```
const FBuildInstallerConfiguration & BuildPatchServices::IBuildStatistics::GetConfiguration() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501943"></a>

## BuildPatchServices::IBuildStatistics::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 121 · prototype

```
int64 BuildPatchServices::IBuildStatistics::GetDownloadSize() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501944"></a>

## BuildPatchServices::IBuildStatistics::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 126 · prototype

```
int64 BuildPatchServices::IBuildStatistics::GetBuildSize() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501945"></a>

## BuildPatchServices::IBuildStatistics::GetMemoryChunkStoreSize

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 131 · function

```
int32 BuildPatchServices::IBuildStatistics::GetMemoryChunkStoreSize() const
```

AST · строки 131–131

```
131 Возвращает 0
```

<a id="sym-1501946"></a>

## BuildPatchServices::IBuildStatistics::GetMemoryChunksInStore

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 136 · function

```
int32 BuildPatchServices::IBuildStatistics::GetMemoryChunksInStore() const
```

AST · строки 136–136

```
136 Возвращает 0
```

<a id="sym-1501947"></a>

## BuildPatchServices::IBuildStatistics::GetMemoryChunksBooted

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 141 · function

```
int32 BuildPatchServices::IBuildStatistics::GetMemoryChunksBooted() const
```

AST · строки 141–141

```
141 Возвращает 0
```

<a id="sym-1501948"></a>

## BuildPatchServices::IBuildStatistics::GetMemoryChunksRetained

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 146 · function

```
int32 BuildPatchServices::IBuildStatistics::GetMemoryChunksRetained() const
```

AST · строки 146–146

```
146 Возвращает 0
```

<a id="sym-1501949"></a>

## BuildPatchServices::IBuildStatistics::GetCurrentWorkingFileName

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 151 · prototype

```
FString BuildPatchServices::IBuildStatistics::GetCurrentWorkingFileName() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501950"></a>

## BuildPatchServices::IBuildStatistics::GetCurrentWorkingFileProgress

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 156 · prototype

```
float BuildPatchServices::IBuildStatistics::GetCurrentWorkingFileProgress() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501951"></a>

## BuildPatchServices::IBuildStatistics::GetCurrentWorkingData

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 161 · prototype

```
FGuid BuildPatchServices::IBuildStatistics::GetCurrentWorkingData() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501952"></a>

## BuildPatchServices::IBuildStatistics::GetCurrentDownloads

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 166 · prototype

```
TArray<FDownload> BuildPatchServices::IBuildStatistics::GetCurrentDownloads() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501953"></a>

## BuildPatchServices::IBuildStatistics::IsDownloadActive

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 171 · prototype

```
bool BuildPatchServices::IBuildStatistics::IsDownloadActive() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501954"></a>

## BuildPatchServices::IBuildStatistics::IsHardDiskActiveAdministering

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 176 · prototype

```
bool BuildPatchServices::IBuildStatistics::IsHardDiskActiveAdministering() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501955"></a>

## BuildPatchServices::IBuildStatistics::IsHardDiskActiveWrite

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 181 · prototype

```
bool BuildPatchServices::IBuildStatistics::IsHardDiskActiveWrite() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501956"></a>

## BuildPatchServices::IBuildStatistics::IsHardDiskActiveRead

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 186 · prototype

```
bool BuildPatchServices::IBuildStatistics::IsHardDiskActiveRead() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501957"></a>

## BuildPatchServices::IBuildStatistics::GetFileOperationStates

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 191 · prototype

```
const TArray<FFileOperation> & BuildPatchServices::IBuildStatistics::GetFileOperationStates() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501958"></a>

## BuildPatchServices::IBuildStatistics::GetDownloadByteSpeed

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 196 · prototype

```
double BuildPatchServices::IBuildStatistics::GetDownloadByteSpeed() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501959"></a>

## BuildPatchServices::IBuildStatistics::GetDiskReadByteSpeed

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 201 · prototype

```
double BuildPatchServices::IBuildStatistics::GetDiskReadByteSpeed() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501960"></a>

## BuildPatchServices::IBuildStatistics::GetChunkDbReadByteSpeed

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 207 · function

```
double BuildPatchServices::IBuildStatistics::GetChunkDbReadByteSpeed() const
```

AST · строки 207–207

```
207 Возвращает 0
```

<a id="sym-1501961"></a>

## BuildPatchServices::IBuildStatistics::GetDiskWriteByteSpeed

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 212 · prototype

```
double BuildPatchServices::IBuildStatistics::GetDiskWriteByteSpeed() const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501962"></a>

## BuildPatchServices::IBuildStatistics::GetDownloadedBytes

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 217 · prototype

```
int64 BuildPatchServices::IBuildStatistics::GetDownloadedBytes() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501963"></a>

## BuildPatchServices::IBuildStatistics::GetDiskReadBytes

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 222 · prototype

```
int64 BuildPatchServices::IBuildStatistics::GetDiskReadBytes() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501964"></a>

## BuildPatchServices::IBuildStatistics::GetDiskWrittenBytes

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 227 · prototype

```
int64 BuildPatchServices::IBuildStatistics::GetDiskWrittenBytes() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501965"></a>

## BuildPatchServices::IBuildStatistics::GetNumVerifyErrors

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 232 · prototype

```
int32 BuildPatchServices::IBuildStatistics::GetNumVerifyErrors() const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501966"></a>

## BuildPatchServices::IBuildStatistics::GetVerifyErrorCounts

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 237 · prototype

```
TMap<EVerifyError,int32> BuildPatchServices::IBuildStatistics::GetVerifyErrorCounts() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501967"></a>

## LexToString

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 244 · function

```
const TCHAR * LexToString(BuildPatchServices::EFileOperationState Value)
```

AST · строки 244–270

```
246 Объявляет — using namespace BuildPatchServices;
247 Операция — static_assert(int32(EFileOperationState::NUM_States) == int32(EFileOperationState::VerifiedSuccess) + 1, "Please add support for the extra values below.");
248 Операция — #define CASE_ENUM_TO_STR(_X_) case EFileOperationState::_X_: return TEXT(#_X_)
249 Выбор ветви — switch (Value)
251   Вызывает CASE_ENUM_TO_STR(Unknown)
252   Вызывает CASE_ENUM_TO_STR(PendingLocalChunkDbData)
253   Вызывает CASE_ENUM_TO_STR(RetrievingLocalChunkDbData)
254   Вызывает CASE_ENUM_TO_STR(PendingLocalInstallData)
255   Вызывает CASE_ENUM_TO_STR(RetrievingLocalInstallData)
256   Вызывает CASE_ENUM_TO_STR(PendingRemoteCloudData)
257   Вызывает CASE_ENUM_TO_STR(RetrievingRemoteCloudData)
258   Вызывает CASE_ENUM_TO_STR(PendingLocalDataStore)
259   Вызывает CASE_ENUM_TO_STR(RetrievingLocalDataStore)
260   Вызывает CASE_ENUM_TO_STR(DataInMemoryStore)
261   Вызывает CASE_ENUM_TO_STR(Staged)
262   Вызывает CASE_ENUM_TO_STR(Installed)
263   Вызывает CASE_ENUM_TO_STR(Verifying)
264   Вызывает CASE_ENUM_TO_STR(VerifiedFail)
265   Вызывает CASE_ENUM_TO_STR(VerifiedSuccess)
266   Вызывает CASE_ENUM_TO_STR(NUM_States)
267   Ветка default
267     Возвращает TEXT("InvalidOrMax")
269 Операция — #undef CASE_ENUM_TO_STR
```

<a id="sym-1501968"></a>

## LexFromString

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IBuildStatistics.h, строка 272 · function

```
void LexFromString(BuildPatchServices::EFileOperationState & Value,const TCHAR * Buffer)
```

AST · строки 272–302

```
274 Объявляет — using namespace BuildPatchServices;
275 Операция — static_assert(int32(EFileOperationState::NUM_States) == int32(EFileOperationState::VerifiedSuccess) + 1, "Please add support for the extra values below.");
276 Операция — #define RETURN_IF_EQUAL(_X_) if (FCString::Stricmp(Buffer, TEXT(#_X_)) == 0) { Value = EFileOperationState::_X_; return; }
277 Объявляет — const TCHAR* const Prefix = TEXT("EFileOperationState::");
278 Объявляет — const SIZE_T PrefixLen = FCString::Strlen(Prefix);
279 Если (FCString::Strnicmp(Buffer, Prefix, PrefixLen) == 0)
281   Обновляет Buffer операцией += с PrefixLen
283 Вызывает RETURN_IF_EQUAL(Unknown)
284 Вызывает RETURN_IF_EQUAL(PendingLocalChunkDbData)
285 Вызывает RETURN_IF_EQUAL(RetrievingLocalChunkDbData)
286 Вызывает RETURN_IF_EQUAL(PendingLocalInstallData)
287 Вызывает RETURN_IF_EQUAL(RetrievingLocalInstallData)
288 Вызывает RETURN_IF_EQUAL(PendingRemoteCloudData)
289 Вызывает RETURN_IF_EQUAL(RetrievingRemoteCloudData)
290 Вызывает RETURN_IF_EQUAL(PendingLocalDataStore)
291 Вызывает RETURN_IF_EQUAL(RetrievingLocalDataStore)
292 Вызывает RETURN_IF_EQUAL(DataInMemoryStore)
293 Вызывает RETURN_IF_EQUAL(Staged)
294 Вызывает RETURN_IF_EQUAL(Installed)
295 Вызывает RETURN_IF_EQUAL(Verifying)
296 Вызывает RETURN_IF_EQUAL(VerifiedFail)
297 Вызывает RETURN_IF_EQUAL(VerifiedSuccess)
298 Вызывает RETURN_IF_EQUAL(NUM_States)
300 Записывает в Value значение EFileOperationState::Unknown
301 Операция — #undef RETURN_IF_EQUAL
```

<a id="sym-1501969"></a>

## BuildPatchServices::IChunkDeltaOptimiser::~IChunkDeltaOptimiser

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkDeltaOptimiser.h, строка 12 · function

```
BuildPatchServices::IChunkDeltaOptimiser::~IChunkDeltaOptimiser()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1501970"></a>

## BuildPatchServices::IChunkDeltaOptimiser::DECLARE_EVENT_TwoParams

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkDeltaOptimiser.h, строка 20 · prototype

```
BuildPatchServices::IChunkDeltaOptimiser::DECLARE_EVENT_TwoParams(IChunkDeltaOptimiser,FOnChunkFileWritten,const FString &,const FMD5Hash &)
```

Явное объявление · строки 20–20

```
Объявляет событие. Аргументы объявления — (IChunkDeltaOptimiser,FOnChunkFileWritten,const FString &,const FMD5Hash &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1501971"></a>

## BuildPatchServices::IChunkDeltaOptimiser::DECLARE_EVENT_ThreeParams

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkDeltaOptimiser.h, строка 29 · prototype

```
BuildPatchServices::IChunkDeltaOptimiser::DECLARE_EVENT_ThreeParams(IChunkDeltaOptimiser,FOnDeltaFileWritten,const FString &,const FMD5Hash &,const FSHAHash &)
```

Явное объявление · строки 29–29

```
Объявляет событие. Аргументы объявления — (IChunkDeltaOptimiser,FOnDeltaFileWritten,const FString &,const FMD5Hash &,const FSHAHash &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1501972"></a>

## BuildPatchServices::IChunkDeltaOptimiser::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkDeltaOptimiser.h, строка 34 · prototype

```
FOnChunkFileWritten & BuildPatchServices::IChunkDeltaOptimiser::OnChunkFileWritten()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501973"></a>

## BuildPatchServices::IChunkDeltaOptimiser::OnDeltaFileWritten

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkDeltaOptimiser.h, строка 39 · prototype

```
FOnDeltaFileWritten & BuildPatchServices::IChunkDeltaOptimiser::OnDeltaFileWritten()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501974"></a>

## BuildPatchServices::IChunkDeltaOptimiser::Run

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkDeltaOptimiser.h, строка 46 · prototype

```
bool BuildPatchServices::IChunkDeltaOptimiser::Run()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501975"></a>

## BuildPatchServices::IChunkHarvester::~IChunkHarvester

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkHarvester.h, строка 13 · function

```
BuildPatchServices::IChunkHarvester::~IChunkHarvester()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1501976"></a>

## BuildPatchServices::IChunkHarvester::DECLARE_EVENT_TwoParams

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkHarvester.h, строка 21 · prototype

```
BuildPatchServices::IChunkHarvester::DECLARE_EVENT_TwoParams(IChunkHarvester,FOnChunkFileWritten,const FString &,const FMD5Hash &)
```

Явное объявление · строки 21–21

```
Объявляет событие. Аргументы объявления — (IChunkHarvester,FOnChunkFileWritten,const FString &,const FMD5Hash &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1501977"></a>

## BuildPatchServices::IChunkHarvester::DECLARE_EVENT_OneParam

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkHarvester.h, строка 27 · prototype

```
BuildPatchServices::IChunkHarvester::DECLARE_EVENT_OneParam(IChunkHarvester,FOnManifestLoaded,const IBuildManifest &)
```

Явное объявление · строки 27–27

```
Объявляет событие. Аргументы объявления — (IChunkHarvester,FOnManifestLoaded,const IBuildManifest &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1501978"></a>

## BuildPatchServices::IChunkHarvester::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkHarvester.h, строка 32 · prototype

```
FOnChunkFileWritten & BuildPatchServices::IChunkHarvester::OnChunkFileWritten()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501979"></a>

## BuildPatchServices::IChunkHarvester::OnManifestLoaded

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkHarvester.h, строка 37 · prototype

```
FOnManifestLoaded & BuildPatchServices::IChunkHarvester::OnManifestLoaded()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501980"></a>

## BuildPatchServices::IChunkHarvester::Run

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkHarvester.h, строка 44 · prototype

```
bool BuildPatchServices::IChunkHarvester::Run()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501981"></a>

## BuildPatchServices::IChunkHarvester::Abort

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IChunkHarvester.h, строка 49 · prototype

```
void BuildPatchServices::IChunkHarvester::Abort()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501982"></a>

## BuildPatchServices::IDirectoryChunker::~IDirectoryChunker

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 14 · function

```
BuildPatchServices::IDirectoryChunker::~IDirectoryChunker()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1501983"></a>

## BuildPatchServices::IDirectoryChunker::DECLARE_EVENT_OneParam

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 20 · prototype

```
BuildPatchServices::IDirectoryChunker::DECLARE_EVENT_OneParam(IDirectoryChunker,FOnBuildFilesEnumerated,const TArray<FString> &)
```

Явное объявление · строки 20–20

```
Объявляет событие. Аргументы объявления — (IDirectoryChunker,FOnBuildFilesEnumerated,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1501984"></a>

## BuildPatchServices::IDirectoryChunker::DECLARE_EVENT_OneParam

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 34 · prototype

```
BuildPatchServices::IDirectoryChunker::DECLARE_EVENT_OneParam(IDirectoryChunker,FOnChunkMatch,const FGuid &)
```

Явное объявление · строки 34–34

```
Объявляет событие. Аргументы объявления — (IDirectoryChunker,FOnChunkMatch,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1501985"></a>

## BuildPatchServices::IDirectoryChunker::DECLARE_EVENT_OneParam

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 40 · prototype

```
BuildPatchServices::IDirectoryChunker::DECLARE_EVENT_OneParam(IDirectoryChunker,FOnManifestGenerated,const IBuildManifest &)
```

Явное объявление · строки 40–40

```
Объявляет событие. Аргументы объявления — (IDirectoryChunker,FOnManifestGenerated,const IBuildManifest &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1501986"></a>

## BuildPatchServices::IDirectoryChunker::DECLARE_EVENT_ThreeParams

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 49 · prototype

```
BuildPatchServices::IDirectoryChunker::DECLARE_EVENT_ThreeParams(IDirectoryChunker,FOnManifestFileWritten,const FString &,const FMD5Hash &,const FSHAHash &)
```

Явное объявление · строки 49–49

```
Объявляет событие. Аргументы объявления — (IDirectoryChunker,FOnManifestFileWritten,const FString &,const FMD5Hash &,const FSHAHash &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1501987"></a>

## BuildPatchServices::IDirectoryChunker::OnBuildFilesEnumerated

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 54 · prototype

```
FOnBuildFilesEnumerated & BuildPatchServices::IDirectoryChunker::OnBuildFilesEnumerated()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501988"></a>

## BuildPatchServices::IDirectoryChunker::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 59 · prototype

```
FOnChunkFileWritten & BuildPatchServices::IDirectoryChunker::OnChunkFileWritten()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501989"></a>

## BuildPatchServices::IDirectoryChunker::OnChunkMatch

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 64 · prototype

```
FOnChunkMatch & BuildPatchServices::IDirectoryChunker::OnChunkMatch()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501990"></a>

## BuildPatchServices::IDirectoryChunker::OnManifestGenerated

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 69 · prototype

```
FOnManifestGenerated & BuildPatchServices::IDirectoryChunker::OnManifestGenerated()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501991"></a>

## BuildPatchServices::IDirectoryChunker::OnManifestGeneratedDecrypted

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 74 · prototype

```
FOnManifestGenerated & BuildPatchServices::IDirectoryChunker::OnManifestGeneratedDecrypted()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501992"></a>

## BuildPatchServices::IDirectoryChunker::OnManifestFileWritten

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 79 · prototype

```
FOnManifestFileWritten & BuildPatchServices::IDirectoryChunker::OnManifestFileWritten()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501993"></a>

## BuildPatchServices::IDirectoryChunker::Run

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 86 · prototype

```
bool BuildPatchServices::IDirectoryChunker::Run()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501994"></a>

## BuildPatchServices::IDirectoryChunker::Abort

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IDirectoryChunker.h, строка 91 · prototype

```
void BuildPatchServices::IDirectoryChunker::Abort()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501995"></a>

## BuildPatchServices::IPatchDataEnumeration::~IPatchDataEnumeration

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IPatchDataEnumeration.h, строка 11 · prototype

```
BuildPatchServices::IPatchDataEnumeration::~IPatchDataEnumeration()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1501996"></a>

## BuildPatchServices::IPatchDataEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IPatchDataEnumeration.h, строка 18 · prototype

```
bool BuildPatchServices::IPatchDataEnumeration::Run()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501997"></a>

## BuildPatchServices::IPatchDataEnumeration::Run

Source/Runtime/Online/BuildPatchServices/Public/Interfaces/IPatchDataEnumeration.h, строка 26 · prototype

```
bool BuildPatchServices::IPatchDataEnumeration::Run(TArray<FString> & OutFiles)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1501998"></a>

## closesocket

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/BSDSocketTypesPrivate.h, строка 61 · function

```
int32 closesocket(SOCKET Socket)
```

AST · строки 61–65

```
63 Вызывает shutdown(Socket, SHUT_RDWR)
64 Возвращает close(Socket)
```

<a id="sym-1501999"></a>

## GetLastErrorString

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/BSDSocketTypesPrivate.h, строка 69 · function

```
FString GetLastErrorString()
```

AST · строки 69–78

```
71 Объявляет — constexpr uint32 BufferSize = 256;
72 Объявляет — ANSICHAR Buffer[BufferSize];
73 Записывает в Buffer[0] значение 0
75 Вызывает strerror_r(errno, Buffer, BufferSize)
77 Возвращает FString::Printf(TEXT("%s: (%d)"), StringCast<TCHAR>(Buffer).Get(), errno)
```

<a id="sym-1502000"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::FIOManagerBSDSocketSelectImpl

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 19 · prototype

```
UE::EventLoop::FIOManagerBSDSocketSelectImpl::FIOManagerBSDSocketSelectImpl(IEventLoop & EventLoop)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502010)

