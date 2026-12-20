# Записи 1237001–1238000

[По модулям](README.md) · [Предыдущий том](symbols-1237.md) · [Следующий том](symbols-1239.md)

<a id="sym-1237001"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 241 · prototype

```
const FCbAttachment Attachment(FCbObject{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1237002"></a>

## __anonbd7757e80202

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 253 · function

```
__anonbd7757e80202(const FCbPackage& Package)
```

Лямбда AST · строки 253–274

```
252 Захват лямбды — []
254 Объявляет — TCbWriter<256> Writer;
255 Объявляет — FBufferArchive WriteAr;
256 Вызывает Package.Save(Writer)
257 Вызывает Package.Save(WriteAr)
258 Объявляет — FCbFieldIterator Fields = Writer.Save();
260 Вызывает CHECK(MakeMemoryView(WriteAr).EqualBytes(Fields.GetOuterBuffer().GetView()))
261 Вызывает CHECK(ValidateCompactBinaryRange(MakeMemoryView(WriteAr), ECbValidateMode::All) == ECbValidateError::None)
262 Вызывает CHECK(ValidateCompactBinaryPackage(MakeMemoryView(WriteAr), ECbValidateMode::All) == ECbValidateError::None)
264 Объявляет — FCbPackage FromFields;
265 Вызывает CHECK(FromFields.TryLoad(Fields))
266 Вызывает CHECK_FALSE(Fields)
267 Вызывает CHECK(FromFields == Package)
269 Объявляет — FCbPackage FromArchive;
270 Объявляет — FMemoryReader ReadAr(WriteAr);
271 Вызывает CHECK(FromArchive.TryLoad(ReadAr))
272 Вызывает CHECK(ReadAr.AtEnd())
273 Вызывает CHECK(FromArchive == Package)
```

<a id="sym-1237003"></a>

## CHECK_FALSE

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 280 · prototype

```
CHECK_FALSE(Package)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1237004"></a>

## TestSaveLoadValidate

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 282 · prototype

```
TestSaveLoadValidate(Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237005"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 288 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237006"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 290 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237007"></a>

## Package

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 293 · prototype

```
FCbPackage Package(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237008"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 295 · prototype

```
CHECK(Package)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1237009"></a>

## TestSaveLoadValidate

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 300 · prototype

```
TestSaveLoadValidate(Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237010"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 306 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237011"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 308 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237012"></a>

## Package

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 311 · prototype

```
FCbPackage Package(FCbObject::MakeView (Object))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237013"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 313 · prototype

```
CHECK(Package)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1237014"></a>

## TestSaveLoadValidate

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 318 · prototype

```
TestSaveLoadValidate(Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237015"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 326 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237016"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 328 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237017"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 334 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237018"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 336 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237019"></a>

## AddAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 341 · prototype

```
Package. AddAttachment(FCbAttachment (Object1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237020"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 345 · prototype

```
CHECK(Package)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1237021"></a>

## TestSaveLoadValidate

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 349 · prototype

```
TestSaveLoadValidate(Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237022"></a>

## AddAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 358 · prototype

```
Package. AddAttachment(FCbAttachment (Object1ClonedBuffer))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237023"></a>

## AddAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 359 · prototype

```
Package. AddAttachment(FCbAttachment (FCbObject::Clone (Object2)))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237024"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 379 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237025"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 381 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237026"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 389 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237027"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 391 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237028"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 399 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237029"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 401 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237030"></a>

## __anonbd7757e80302

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 408 · function

```
FSharedBuffer __anonbd7757e80302(const FIoHash& Hash)
```

Лямбда AST · строки 408–414

```
406 Захват лямбды — [&Level2, &Level2Hash, &Level3, &Level3Hash, &Level4, &Level4Hash]
409 Возвращает Hash == Level2Hash ? Level2.GetOuterBuffer() : Hash == Level3Hash ? Level3.GetOuterBuffer() : Hash == Level4Hash ? Level4 : FSharedBuffer()
```

<a id="sym-1237031"></a>

## SetObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 419 · prototype

```
Package. SetObject(Level1,Level1Hash,Resolver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237032"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 422 · prototype

```
CHECK(Package)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1237033"></a>

## TestSaveLoadValidate

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 426 · prototype

```
TestSaveLoadValidate(Package)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237034"></a>

## SetObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 453 · prototype

```
Package. SetObject(FCbObject ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1237035"></a>

## Attachment2

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 461 · prototype

```
FCbAttachment Attachment2(Level2,Level2Hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237036"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 462 · prototype

```
Attachment2. Save(Writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237037"></a>

## Attachment4

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 463 · prototype

```
FCbAttachment Attachment4(Level4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237038"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 464 · prototype

```
Attachment4. Save(Writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237039"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 465 · prototype

```
Writer. AddHash(Level1Hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237040"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 466 · prototype

```
Writer. AddObject(Level1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237041"></a>

## Attachment3

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 467 · prototype

```
FCbAttachment Attachment3(Level3,Level3Hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237042"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 468 · prototype

```
Attachment3. Save(Writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237043"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 469 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237044"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 494 · prototype

```
Writer. Save(WriteAr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237045"></a>

## ReadAr

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 496 · prototype

```
FMemoryReader ReadAr(WriteAr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237046"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 499 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237047"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 500 · prototype

```
FromArchive. Save(Writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237048"></a>

## CHECK_FALSE

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 522 · prototype

```
CHECK_FALSE(Saved)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1237049"></a>

## AddAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 529 · prototype

```
Package. AddAttachment(NullAttachment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237050"></a>

## CHECK_FALSE

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 531 · prototype

```
CHECK_FALSE(Package)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1237051"></a>

## __anonbd7757e80402

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 543 · function

```
FSharedBuffer __anonbd7757e80402(const FIoHash& Hash)
```

Лямбда AST · строки 543–546

```
542 Захват лямбды — [&bResolved]
544 Записывает в bResolved значение true
545 Возвращает FSharedBuffer()
```

<a id="sym-1237052"></a>

## FCbAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 541 · prototype

```
Package.AddAttachment (,[& bResolved](const FIoHash & Hash)->FSharedBuffer{}) FCbAttachment(Level3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237053"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 547 · prototype

```
CHECK(bResolved)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1237054"></a>

## __anonbd7757e80502

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 554 · function

```
__anonbd7757e80502(std::initializer_list<uint8> RawData, FCbBufferAllocator Allocator = FUniqueBuffer::Alloc)
```

Лямбда AST · строки 554–559

```
553 Захват лямбды — []
555 Объявляет — const FMemoryView RawView = MakeMemoryView(RawData);
556 Объявляет — FCbPackage FromArchive;
557 Объявляет — FMemoryReaderView ReadAr(RawView);
558 Вызывает CHECK_FALSE(FromArchive.TryLoad(ReadAr, Allocator))
```

<a id="sym-1237055"></a>

## __anonbd7757e80602

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 562 · function

```
FUniqueBuffer __anonbd7757e80602(uint64)
```

Лямбда AST · строки 562–565

```
561 Захват лямбды — []
563 Вызывает FAIL_CHECK("Allocation is not expected")
564 Возвращает FUniqueBuffer()
```

<a id="sym-1237056"></a>

## __anonf155901a0102

Source/Runtime/Core/Tests/Serialization/CompactBinarySerializationTest.cpp, строка 22 · function

```
void __anonf155901a0102( const TCHAR* Test, std::initializer_list<uint8> Data, bool bExpectedValue, uint64 ExpectedSize, ECbFieldType ExpectedType, ECbFieldType ExternalType = ECbFieldType::HasFieldType)
```

Лямбда AST · строки 22–34

```
15 Захват лямбды — [&]
23 Объявляет — ECbFieldType ActualType = ECbFieldType(255);
24 Объявляет — uint64 ActualSize = ~uint64(0);
25 Объявляет — const bool bActualValue = TryMeasureCompactBinary(MakeMemoryView(Data), ActualType, ActualSize, ExternalType);
26 Вызывает CHECK_EQUALS(FString::Printf(TEXT("TryMeasureCompactBinary(%s)"), Test), bActualValue, bExpectedValue)
27 Вызывает CHECK_EQUALS(FString::Printf(TEXT("TryMeasureCompactBinary(%s)->Type"), Test), ActualType, ExpectedType)
28 Вызывает CHECK_EQUALS(FString::Printf(TEXT("TryMeasureCompactBinary(%s)->Size"), Test), ActualSize, ExpectedSize)
29 Если (ActualSize == ExpectedSize)
31   Объявляет — const uint64 MeasureSize = MeasureCompactBinary(MakeMemoryView(Data), ExternalType);
32   Вызывает CHECK_EQUALS(FString::Printf(TEXT("MeasureCompactBinary(%s)"), Test), MeasureSize, bExpectedValue ? ExpectedSize : 0)
```

<a id="sym-1237057"></a>

## __anonf155901a0202

Source/Runtime/Core/Tests/Serialization/CompactBinarySerializationTest.cpp, строка 142 · function

```
__anonf155901a0202(const TCHAR* Test, auto Value, FMemoryView ExpectedData)
```

Лямбда AST · строки 142–177

```
141 Захват лямбды — [&]
144 Объявляет — FBufferArchive WriteAr;
145 Вызывает SaveCompactBinary(WriteAr, Value)
146 Если (TestEqual(FString::Printf(TEXT("SaveCompactBinary(%s)->Size"), Test), uint64(WriteAr.Num()), ExpectedData.GetSize()) && TestTrue(FString::Printf(TEXT("SaveCompactBinary(%s)->EqualBytes"), Test), ExpectedData.EqualBytes(MakeMemoryView(WriteAr))))
150   Объявляет — FMemoryReader ReadAr(WriteAr);
151   Объявляет — FCbField Field = LoadCompactBinary(ReadAr);
152   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("LoadCompactBinary(%s)->EqualBytes"), Test), ExpectedData.EqualBytes(Field.GetOuterBuffer().GetView()))
155   Объявляет — TArray<uint8, TInlineAllocator<256>> FieldBuffer;
156   Объявляет — FMemoryReader ReadAr(WriteAr);
157   Объявляет — FCbFieldView FieldView = LoadCompactBinaryView(ReadAr, [&FieldBuffer](uint64 Size) { FieldBuffer.SetNumUninitialized(IntCastChecked<int32>(Size)); return MakeMemoryView(FieldBuffer); });
162   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("LoadCompactBinaryView(%s)->EqualBytes"), Test), ExpectedData.EqualBytes(MakeMemoryView(FieldBuffer)))
167 Объявляет — FBufferArchive WriteAr;
168 Операция — WriteAr << Value
169 Если (TestEqual(FString::Printf(TEXT("Ar << CompactBinary Save(%s)->Size"), Test), uint64(WriteAr.Num()), ExpectedData.GetSize()) && TestTrue(FString::Printf(TEXT("Ar << CompactBinary Save(%s)->EqualBytes"), Test), ExpectedData.EqualBytes(MakeMemoryView(WriteAr))))
172   Объявляет — FMemoryReader ReadAr(WriteAr);
173   Операция — ReadAr << Value
174   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("Ar << CompactBinary Load(%s)->EqualBytes"), Test), ExpectedData.EqualBytes(Value.GetOuterBuffer().GetView()))
```

<a id="sym-1237058"></a>

## __anonf155901a0202::__anonf155901a0302

Source/Runtime/Core/Tests/Serialization/CompactBinarySerializationTest.cpp, строка 158 · function

```
__anonf155901a0202::__anonf155901a0302(uint64 Size)
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [&FieldBuffer]
159 Вызывает FieldBuffer.SetNumUninitialized(IntCastChecked<int32>(Size))
160 Возвращает MakeMemoryView(FieldBuffer)
```

<a id="sym-1237059"></a>

## __anon777f96a70102

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 18 · function

```
ECbValidateError __anon777f96a70102(std::initializer_list<uint8> Data, ECbFieldType Type = ECbFieldType::HasFieldType)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Возвращает ValidateCompactBinary(MakeMemoryView(Data), ECbValidateMode::All, Type)
```

<a id="sym-1237060"></a>

## __anon777f96a70202

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 22 · function

```
ECbValidateError __anon777f96a70202(std::initializer_list<uint8> Data, ECbValidateMode Mode, ECbFieldType Type = ECbFieldType::HasFieldType)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает ValidateCompactBinary(MakeMemoryView(Data), Mode, Type)
```

<a id="sym-1237061"></a>

## __anon777f96a70302

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 26 · function

```
uint8 __anon777f96a70302(ECbFieldType Type)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Возвращает uint8(Type | ECbFieldType::HasFieldName)
```

<a id="sym-1237062"></a>

## __anon777f96a70402

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 301 · function

```
ECbValidateError __anon777f96a70402(std::initializer_list<uint8> Data, ECbValidateMode Mode = ECbValidateMode::All)
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — []
302 Возвращает ValidateCompactBinaryRange(MakeMemoryView(Data), Mode)
```

<a id="sym-1237063"></a>

## __anon777f96a70502

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 321 · function

```
ECbValidateError __anon777f96a70502(std::initializer_list<uint8> Data, ECbValidateMode Mode = ECbValidateMode::All)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — []
322 Возвращает ValidateCompactBinaryAttachment(MakeMemoryView(Data), Mode)
```

<a id="sym-1237064"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 338 · prototype

```
FCbAttachment (FSharedBuffer::MakeView (MakeMemoryView<uint8> ({ 0 }))). Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237065"></a>

## Pop

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 347 · prototype

```
Buffer. Pop(EAllowShrinking::No)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237066"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 356 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237067"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 358 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237068"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 360 · prototype

```
FCbAttachment (Writer.Save ().AsObject ()). Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237069"></a>

## Pop

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 369 · prototype

```
Buffer. Pop(EAllowShrinking::No)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237070"></a>

## FCbObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 378 · prototype

```
FCbFieldIterator::MakeSingle (.AsField ()).CopyRangeTo (Buffer) FCbObject()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 407](symbols-1203.md#sym-1202644)

<a id="sym-1237071"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 390 · prototype

```
Writer. AddBinaryAttachment(FIoHash::HashBuffer (BinaryView))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237072"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 391 · prototype

```
Writer.SetName (ANSITEXTVIEW ("Name")). AddBinary(BinaryView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237073"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 392 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237074"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 399 · prototype

```
Writer.SetName (ANSITEXTVIEW ("Name")). AddBinaryAttachment(FIoHash::HashBuffer (BinaryView))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237075"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 400 · prototype

```
Writer. AddBinary(BinaryView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237076"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 401 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237077"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 418 · prototype

```
CommonRootObjectWriter. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237078"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 420 · prototype

```
CommonRootObjectWriter. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237079"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 435 · prototype

```
Writer. AddHash(CommonRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237080"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 436 · prototype

```
Writer. AddObject(CommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237081"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 437 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237082"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 438 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237083"></a>

## Pop

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 451 · prototype

```
Buffer. Pop(EAllowShrinking::No)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237084"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 461 · prototype

```
Writer. AddHash(CommonRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237085"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 462 · prototype

```
Writer. AddObject(CommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237086"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 464 · prototype

```
Writer. AddBinaryAttachment(BinaryBufferHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237087"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 465 · prototype

```
Writer. AddBinary(BinaryBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237088"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 466 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237089"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 467 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237090"></a>

## Pop

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 478 · prototype

```
Buffer. Pop(EAllowShrinking::No)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237091"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 488 · prototype

```
Writer. AddHash(CommonRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237092"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 489 · prototype

```
Writer. AddObject(CommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237093"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 492 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237094"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 493 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237095"></a>

## Pop

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 504 · prototype

```
Buffer. Pop(EAllowShrinking::No)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237096"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 518 · prototype

```
Writer. AddHash(CommonRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237097"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 520 · prototype

```
Writer. AddObject(CommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237098"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 521 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237099"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 522 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237100"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 530 · prototype

```
Writer. AddHash(CommonRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237101"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 531 · prototype

```
Writer. AddObject(CommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237102"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 532 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237103"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 533 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237104"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 540 · prototype

```
Writer. AddHash(CommonRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237105"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 541 · prototype

```
Writer. AddObject(CommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237106"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 542 · prototype

```
Writer. AddBinaryAttachment(BinaryBufferHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237107"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 543 · prototype

```
Writer.SetName (ANSITEXTVIEW ("Name")). AddBinary(BinaryBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237108"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 544 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237109"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 545 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237110"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 552 · prototype

```
Writer. AddHash(CommonRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237111"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 553 · prototype

```
Writer. AddObject(CommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237112"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 554 · prototype

```
Writer. AddHash(CommonRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237113"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 555 · prototype

```
Writer. AddObject(CommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237114"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 556 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237115"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 557 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237116"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 564 · prototype

```
Writer. AddBinaryAttachment(BinaryBufferHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237117"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 565 · prototype

```
Writer. AddBinary(BinaryBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237118"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 566 · prototype

```
Writer. AddBinaryAttachment(BinaryBufferHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237119"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 567 · prototype

```
Writer. AddBinary(BinaryBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237120"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 568 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237121"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 569 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237122"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 578 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237123"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 579 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237124"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 586 · prototype

```
Writer. AddBinaryAttachment(BinaryBufferHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237125"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 587 · prototype

```
Writer. AddBinary(BinaryBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237126"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 589 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237127"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 590 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237128"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 596 · prototype

```
RootObjectWriter. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237129"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 597 · prototype

```
RootObjectWriter. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237130"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 603 · prototype

```
Writer. AddHash(NullRootObjectHash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237131"></a>

## AddObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 604 · prototype

```
Writer. AddObject(NullRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237132"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 605 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237133"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 606 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237134"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 613 · prototype

```
Writer. AddBinaryAttachment(FIoHash::HashBuffer (FMemoryView ()))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237135"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 614 · prototype

```
Writer. AddBinary(FMemoryView ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1237136"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 615 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237137"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryValidationTest.cpp, строка 616 · prototype

```
Writer. Save(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237138"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 25 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237139"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 26 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237140"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 27 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237141"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 38 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237142"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 40 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237143"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 41 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237144"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 52 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237145"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 53 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237146"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 56 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237147"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 69 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237148"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 70 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237149"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 73 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237150"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 93 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237151"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 94 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237152"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 95 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237153"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 106 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237154"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 108 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237155"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 109 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237156"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 120 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237157"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 121 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237158"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 124 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237159"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 140 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237160"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 141 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237161"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 144 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237162"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 167 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237163"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 168 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237164"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 179 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237165"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 181 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237166"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 193 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237167"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 195 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237168"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 196 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237169"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 197 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237170"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 198 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237171"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 199 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237172"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 201 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237173"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 202 · prototype

```
Writer.SetName (ANSITEXTVIEW ("N1")). AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237174"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 203 · prototype

```
Writer.SetName (ANSITEXTVIEW ("N2")). AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237175"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 204 · prototype

```
Writer.SetName (ANSITEXTVIEW ("N3")). AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237176"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 205 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237177"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 213 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237178"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 217 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237179"></a>

## TestEqual

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 237 · function

```
void TestEqual(const TCHAR * What,TArrayView<T,Size> Actual,TArrayView<T,Size> Expected)
```

AST · строки 237–240

```
239 Вызывает CHECK_MESSAGE(What, Actual.Num() == Expected.Num() && CompareItems(Actual.GetData(), Expected.GetData(), Actual.Num()))
```

<a id="sym-1237180"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 248 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237181"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 261 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237182"></a>

## AddBinary

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 264 · prototype

```
Writer. AddBinary(BinaryValue,sizeof (BinaryValue))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237183"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 284 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237184"></a>

## AddString

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 285 · prototype

```
Writer. AddString(FAnsiStringView ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1237185"></a>

## AddString

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 286 · prototype

```
Writer. AddString(FWideStringView ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1237186"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 301 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237187"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 319 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237188"></a>

## AddString

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 326 · prototype

```
Writer. AddString(Dots)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237189"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 340 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237190"></a>

## AddString

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 343 · prototype

```
Writer. AddString(FWideStringView (Value,UE_ARRAY_COUNT (Value)))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237191"></a>

## __anon200ce4590102

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 362 · function

```
__anon200ce4590102(int32 Value)
```

Лямбда AST · строки 362–372

```
361 Захват лямбды — [&]
363 Объявляет — FCbWriter Writer;
364 Вызывает Writer.Reset()
365 Вызывает Writer.AddInteger(Value)
366 Объявляет — FCbField Field = Writer.Save();
367 Если (TestEqual(TEXT("FCbWriter(Integer, Int32) Validate"), ValidateCompactBinary(Field.GetOuterBuffer(), ECbValidateMode::All), ECbValidateError::None))
369   Вызывает CHECK_EQUALS(TEXT("FCbWriter(Integer, Int32) Value"), Field.AsInt32(), Value)
370   Вызывает CHECK_FALSE_MESSAGE(TEXT("FCbWriter(Integer, Int32) Error"), Field.HasError())
```

<a id="sym-1237192"></a>

## __anon200ce4590202

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 375 · function

```
__anon200ce4590202(uint32 Value)
```

Лямбда AST · строки 375–385

```
374 Захват лямбды — [&]
376 Объявляет — FCbWriter Writer;
377 Вызывает Writer.Reset()
378 Вызывает Writer.AddInteger(Value)
379 Объявляет — FCbField Field = Writer.Save();
380 Если (TestEqual(TEXT("FCbWriter(Integer, UInt32) Validate"), ValidateCompactBinary(Field.GetOuterBuffer(), ECbValidateMode::All), ECbValidateError::None))
382   Вызывает CHECK_EQUALS(TEXT("FCbWriter(Integer, UInt32) Value"), Field.AsUInt32(), Value)
383   Вызывает CHECK_FALSE_MESSAGE(TEXT("FCbWriter(Integer, UInt32) Error"), Field.HasError())
```

<a id="sym-1237193"></a>

## __anon200ce4590302

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 388 · function

```
__anon200ce4590302(int64 Value)
```

Лямбда AST · строки 388–398

```
387 Захват лямбды — [&]
389 Объявляет — FCbWriter Writer;
390 Вызывает Writer.Reset()
391 Вызывает Writer.AddInteger(Value)
392 Объявляет — FCbField Field = Writer.Save();
393 Если (TestEqual(TEXT("FCbWriter(Integer, Int64) Validate"), ValidateCompactBinary(Field.GetOuterBuffer(), ECbValidateMode::All), ECbValidateError::None))
395   Вызывает CHECK_EQUALS(TEXT("FCbWriter(Integer, Int64) Value"), Field.AsInt64(), Value)
396   Вызывает CHECK_FALSE_MESSAGE(TEXT("FCbWriter(Integer, Int64) Error"), Field.HasError())
```

<a id="sym-1237194"></a>

## __anon200ce4590402

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 401 · function

```
__anon200ce4590402(uint64 Value)
```

Лямбда AST · строки 401–411

```
400 Захват лямбды — [&]
402 Объявляет — FCbWriter Writer;
403 Вызывает Writer.Reset()
404 Вызывает Writer.AddInteger(Value)
405 Объявляет — FCbField Field = Writer.Save();
406 Если (TestEqual(TEXT("FCbWriter(Integer, UInt64) Validate"), ValidateCompactBinary(Field.GetOuterBuffer(), ECbValidateMode::All), ECbValidateError::None))
408   Вызывает CHECK_EQUALS(TEXT("FCbWriter(Integer, UInt64) Value"), Field.AsUInt64(), Value)
409   Вызывает CHECK_FALSE_MESSAGE(TEXT("FCbWriter(Integer, UInt64) Error"), Field.HasError())
```

<a id="sym-1237195"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 455 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237196"></a>

## AddFloat

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 459 · prototype

```
Writer. AddFloat(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237197"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 475 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237198"></a>

## AddFloat

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 479 · prototype

```
Writer. AddFloat(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237199"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 502 · prototype

```
Writer. AddBool(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237200"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 503 · prototype

```
Writer. AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237201"></a>

## Reset

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 518 · prototype

```
Writer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237202"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 520 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237203"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 521 · prototype

```
Writer. AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237204"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 522 · prototype

```
Writer. AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237205"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 523 · prototype

```
Writer. AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237206"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 524 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237207"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 526 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237208"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 527 · prototype

```
Writer.SetName (ANSITEXTVIEW ("B1")). AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237209"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 528 · prototype

```
Writer.SetName (ANSITEXTVIEW ("B2")). AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237210"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 529 · prototype

```
Writer.SetName (ANSITEXTVIEW ("B3")). AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237211"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 530 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237212"></a>

## AddObjectAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 549 · prototype

```
Writer. AddObjectAttachment(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237213"></a>

## AddBinaryAttachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 576 · prototype

```
Writer. AddBinaryAttachment(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237214"></a>

## AddHash

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 603 · prototype

```
Writer. AddHash(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237215"></a>

## AddUuid

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 627 · prototype

```
Writer. AddUuid(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237216"></a>

## AddDateTime

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 651 · prototype

```
Writer. AddDateTime(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237217"></a>

## AddTimeSpan

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 675 · prototype

```
Writer. AddTimeSpan(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237218"></a>

## AddObjectId

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 699 · prototype

```
Writer. AddObjectId(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237219"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 792 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237220"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 818 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237221"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 830 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237222"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 838 · prototype

```
Writer. AddInteger(MIN_int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237223"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 839 · prototype

```
Writer. AddInteger(MAX_int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237224"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 840 · prototype

```
Writer. AddInteger(MAX_uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237225"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 841 · prototype

```
Writer. AddInteger(MIN_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237226"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 842 · prototype

```
Writer. AddInteger(MAX_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237227"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 843 · prototype

```
Writer. AddInteger(MAX_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237228"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 845 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237229"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 850 · prototype

```
Writer. AddInteger(MAX_int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237230"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 851 · prototype

```
Writer. AddInteger(MAX_uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237231"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 852 · prototype

```
Writer. AddInteger(MAX_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237232"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 853 · prototype

```
Writer. AddInteger(MAX_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237233"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 855 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237234"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 883 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237235"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 887 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237236"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 889 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237237"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 893 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237238"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 894 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237239"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 896 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237240"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 897 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237241"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 898 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237242"></a>

## AddNull

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 899 · prototype

```
Writer. AddNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237243"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 900 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237244"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 902 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237245"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 903 · prototype

```
Writer. AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237246"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 904 · prototype

```
Writer. AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237247"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 905 · prototype

```
Writer. AddBool(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237248"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 906 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237249"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 908 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237250"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 909 · prototype

```
Writer. AddBool(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237251"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 910 · prototype

```
Writer. AddBool(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237252"></a>

## AddBool

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 911 · prototype

```
Writer. AddBool(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237253"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 912 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237254"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 914 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237255"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 918 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237256"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 919 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237257"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 921 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237258"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 923 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237259"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 925 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237260"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 932 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237261"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 937 · prototype

```
Writer. AddInteger(Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237262"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 939 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237263"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 944 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237264"></a>

## AddInteger

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 947 · prototype

```
Writer. AddInteger(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237265"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 949 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237266"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 951 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237267"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 953 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237268"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 956 · prototype

```
Writer. Save(Archive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237269"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 972 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237270"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 973 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237271"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 985 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237272"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 1002 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237273"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 1008 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237274"></a>

## BeginArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 1011 · prototype

```
Writer. BeginArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237275"></a>

## EndArray

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 1014 · prototype

```
Writer. EndArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237276"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryWriterTest.cpp, строка 1034 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237277"></a>

## AddUninitialized

Source/Runtime/Core/Tests/Serialization/MemoryReaderTest.cpp, строка 18 · prototype

```
Bytes. AddUninitialized(sizeof (uint64))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237278"></a>

## Reader

Source/Runtime/Core/Tests/Serialization/MemoryReaderTest.cpp, строка 21 · prototype

```
FMemoryReader Reader(Bytes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 592](symbols-1200.md#sym-1199798)

<a id="sym-1237279"></a>

## SetByteSwapping

Source/Runtime/Core/Tests/Serialization/MemoryReaderTest.cpp, строка 22 · prototype

```
Reader. SetByteSwapping(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237280"></a>

## Writer

Source/Runtime/Core/Tests/Serialization/MemoryReaderTest.cpp, строка 48 · prototype

```
FMemoryWriter Writer(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237281"></a>

## SetByteSwapping

Source/Runtime/Core/Tests/Serialization/MemoryReaderTest.cpp, строка 81 · prototype

```
Writer. SetByteSwapping(true)
```

Комментарий исходника

```
Write again, but write the bytes swapped.
```

<a id="sym-1237282"></a>

## Reader

Source/Runtime/Core/Tests/Serialization/MemoryReaderTest.cpp, строка 115 · prototype

```
FMemoryReader Reader(Bytes)
```

Употребления имени в той же области · [строка 592](symbols-1200.md#sym-1199798)

Комментарий исходника

```
Read the first set of values written in this platform endianness.
```

<a id="sym-1237283"></a>

## SetByteSwapping

Source/Runtime/Core/Tests/Serialization/MemoryReaderTest.cpp, строка 132 · prototype

```
Reader. SetByteSwapping(true)
```

Комментарий исходника

```
Read the swapped values, swapping them back to their original value (Assuming that MemoryWriterTest tests don't fail)
```

<a id="sym-1237284"></a>

## MemoryWriterTestUtil::MemoryWriterTester::MemoryWriterTester

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 19 · function

```
MemoryWriterTestUtil::MemoryWriterTester::MemoryWriterTester()
```

AST · строки 19–22

```
20 Инициализирует — : Writer(Bytes)
21 Пустое тело функции.
```

<a id="sym-1237285"></a>

## MemoryWriterTestUtil::MemoryWriterTester::TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 25 · function

```
void MemoryWriterTestUtil::MemoryWriterTester::TestWritePlatformByteOrder(T Value)
```

AST · строки 25–32

```
27 Объявляет — const T Original = Value;
28 Операция — Writer << Value
29 Вызывает CheckWrittenByteCount<T>(Bytes.Num())
30 Вызывает checkf(Value == Original, TEXT("The writer unexpectedly modified the input value"))
31 Вызывает checkf(FMemory::Memcmp(Bytes.GetData(), &Original, sizeof(Original)) == 0, TEXT("The written value doesn't match the expected one."))
```

<a id="sym-1237286"></a>

## MemoryWriterTestUtil::MemoryWriterTester::TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 35 · function

```
void MemoryWriterTestUtil::MemoryWriterTester::TestWriteSwappedByteOrder(T Value,T Swapped)
```

AST · строки 35–43

```
37 Объявляет — const T Original = Value;
38 Вызывает Writer.SetByteSwapping(true)
39 Операция — Writer << Value
40 Вызывает CheckWrittenByteCount<T>(Bytes.Num())
41 Вызывает checkf(Value == Original, TEXT("The writer unexpectedly modified the input value"))
42 Вызывает checkf(FMemory::Memcmp(Bytes.GetData(), &Swapped, sizeof(Swapped)) == 0, TEXT("The written value doesn't match the swapped value."))
```

<a id="sym-1237287"></a>

## MemoryWriterTestUtil::MemoryWriterTester::CheckWrittenByteCount

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 46 · function

```
void MemoryWriterTestUtil::MemoryWriterTester::CheckWrittenByteCount(int32 WrittenCount)
```

AST · строки 46–57

```
48 Если (TIsBoolean<T>::Value)
51   Вызывает checkf(WrittenCount == sizeof(int32), TEXT("Unexpected number of bytes written by the writer"))
53 Иначе
55   Вызывает checkf(WrittenCount == sizeof(T), TEXT("Unexpected number of bytes written by the writer"))
```

<a id="sym-1237288"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 85 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueU8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237289"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 90 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueS8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237290"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 95 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueU16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237291"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 100 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueS16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237292"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 105 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueU32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237293"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 110 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueS32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237294"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 115 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueU64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237295"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 120 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueS64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237296"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 125 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueF)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237297"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 130 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237298"></a>

## TestWritePlatformByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 135 · prototype

```
Tester. TestWritePlatformByteOrder(TestValueB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237299"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 141 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueU8,TestValueU8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237300"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 146 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueS8,TestValueS8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237301"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 151 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueU16,ByteSwap (TestValueU16))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237302"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 156 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueS16,ByteSwap (TestValueS16))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237303"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 161 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueU32,ByteSwap (TestValueU32))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237304"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 166 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueS32,ByteSwap (TestValueS32))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237305"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 171 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueU64,ByteSwap (TestValueU64))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237306"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 176 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueS64,ByteSwap (TestValueS64))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237307"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 181 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueF,ByteSwap (TestValueF))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237308"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 186 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueD,ByteSwap (TestValueD))
```

Реализация для этой записи пока не установлена.

<a id="sym-1237309"></a>

## TestWriteSwappedByteOrder

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 191 · prototype

```
Tester. TestWriteSwappedByteOrder(TestValueB,TestValueB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237310"></a>

## Writer

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 208 · prototype

```
FMemoryWriter Writer(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237311"></a>

## Writer

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 220 · prototype

```
FMemoryWriter Writer(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237312"></a>

## SetByteSwapping

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 221 · prototype

```
Writer. SetByteSwapping(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237313"></a>

## Writer

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 249 · prototype

```
FMemoryWriter Writer(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237314"></a>

## Writer

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 261 · prototype

```
FMemoryWriter Writer(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237315"></a>

## SetByteSwapping

Source/Runtime/Core/Tests/Serialization/MemoryWriterTest.cpp, строка 262 · prototype

```
Writer. SetByteSwapping(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237316"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 31 · prototype

```
CAPTURE(Value,Size)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237317"></a>

## MeasureVarInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 32 · prototype

```
CHECK (==Size) MeasureVarInt(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237318"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 46 · prototype

```
CAPTURE(Value,Size)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237319"></a>

## MeasureVarUInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 47 · prototype

```
CHECK (==Size) MeasureVarUInt(Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-1231.md#sym-1230599) · [строка 107](symbols-1231.md#sym-1230602) · [строка 113](symbols-1231.md#sym-1230603)

<a id="sym-1237320"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 74 · prototype

```
CAPTURE(Value,Size)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237321"></a>

## MeasureVarInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 75 · prototype

```
CHECK (==Size) MeasureVarInt(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237322"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 93 · prototype

```
CAPTURE(Value,Size)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237323"></a>

## MeasureVarUInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 94 · prototype

```
CHECK (==Size) MeasureVarUInt(Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-1231.md#sym-1230599) · [строка 107](symbols-1231.md#sym-1230602) · [строка 113](symbols-1231.md#sym-1230603)

<a id="sym-1237324"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 111 · prototype

```
CAPTURE(FirstByte,Size)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237325"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 129 · prototype

```
CAPTURE(FirstByte,Size)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237326"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 150 · prototype

```
CAPTURE(Value)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237327"></a>

## ReadVarInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 158 · prototype

```
CHECK (==Value) ReadVarInt(Buffer,ReadByteCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237328"></a>

## WriteAr

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 162 · prototype

```
FBufferWriter WriteAr(ArBuffer,BufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237329"></a>

## WriteVarIntToArchive

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 163 · prototype

```
WriteVarIntToArchive(WriteAr,Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 27](symbols-1203.md#sym-1202999)

<a id="sym-1237330"></a>

## ReadAr

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 165 · prototype

```
FBufferReader ReadAr(ArBuffer,BufferSize,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237331"></a>

## ReadVarIntFromArchive

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 166 · prototype

```
CHECK (==Value) ReadVarIntFromArchive(ReadAr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237332"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 180 · prototype

```
CAPTURE(Value)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237333"></a>

## ReadVarUInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 188 · prototype

```
CHECK (==Value) ReadVarUInt(Buffer,ReadByteCount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 40](symbols-1203.md#sym-1203000)

<a id="sym-1237334"></a>

## WriteAr

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 192 · prototype

```
FBufferWriter WriteAr(ArBuffer,BufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237335"></a>

## WriteVarUIntToArchive

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 193 · prototype

```
WriteVarUIntToArchive(WriteAr,Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 16](symbols-1203.md#sym-1202998) · [строка 58](symbols-1204.md#sym-1203002)

<a id="sym-1237336"></a>

## ReadAr

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 195 · prototype

```
FBufferReader ReadAr(ArBuffer,BufferSize,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237337"></a>

## ReadVarUIntFromArchive

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 196 · prototype

```
CHECK (==Value) ReadVarUIntFromArchive(ReadAr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237338"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 222 · prototype

```
CAPTURE(Value)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237339"></a>

## ReadVarInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 230 · prototype

```
CHECK (==Value) ReadVarInt(Buffer,ReadByteCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237340"></a>

## WriteAr

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 234 · prototype

```
FBufferWriter WriteAr(ArBuffer,BufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237341"></a>

## SerializeVarInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 236 · prototype

```
SerializeVarInt(WriteAr,WriteValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237342"></a>

## ReadAr

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 239 · prototype

```
FBufferReader ReadAr(ArBuffer,BufferSize,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237343"></a>

## SerializeVarInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 241 · prototype

```
SerializeVarInt(ReadAr,ReadValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237344"></a>

## CAPTURE

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 261 · prototype

```
CAPTURE(Value)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 1430](symbols-1192.md#sym-1191621) · [строка 194](symbols-1237.md#sym-1236073)

<a id="sym-1237345"></a>

## ReadVarUInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 269 · prototype

```
CHECK (==Value) ReadVarUInt(Buffer,ReadByteCount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 40](symbols-1203.md#sym-1203000)

<a id="sym-1237346"></a>

## WriteAr

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 273 · prototype

```
FBufferWriter WriteAr(ArBuffer,BufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237347"></a>

## SerializeVarUInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 275 · prototype

```
SerializeVarUInt(WriteAr,WriteValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237348"></a>

## ReadAr

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 278 · prototype

```
FBufferReader ReadAr(ArBuffer,BufferSize,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237349"></a>

## SerializeVarUInt

Source/Runtime/Core/Tests/Serialization/VarIntTest.cpp, строка 280 · prototype

```
SerializeVarUInt(ReadAr,ReadValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237350"></a>

## UE::String::FindFirst

Source/Runtime/Core/Tests/String/FindTest.cpp, строка 48 · prototype

```
CHECK (==0) UE::String::FindFirst(FStringView (),FStringView ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1237351"></a>

## UE::String::FindLast

Source/Runtime/Core/Tests/String/FindTest.cpp, строка 82 · prototype

```
CHECK (==0) UE::String::FindLast(FStringView (),FStringView ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1237352"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 394 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype("Raw CString") >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237353"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 395 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(TEXT ("Raw WString")) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237354"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 399 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(Array) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237355"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 404 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(Array) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237356"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 409 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(ConstPtr) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237357"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 414 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(ConstPtr) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237358"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 419 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(ConstPtrConst) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237359"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 424 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(ConstPtrConst) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237360"></a>

## UE::FImplicitConvertToChar::operator const char*

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 430 · function

```
UE::FImplicitConvertToChar::operator const char*() const
```

Границы Ctags · строки 430–430

```
430 Возвращает (const char*)this
```

<a id="sym-1237361"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 433 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(ToChar) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237362"></a>

## UE::FImplicitConvertToTChar::operator const TCHAR*

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 439 · function

```
UE::FImplicitConvertToTChar::operator const TCHAR*() const
```

Границы Ctags · строки 439–439

```
439 Возвращает (const TCHAR*)this
```

<a id="sym-1237363"></a>

## UE::STATIC_CHECK

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 442 · prototype

```
UE::STATIC_CHECK(bIsAConstString<decltype(ToTChar) >)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1237364"></a>

## UE::STATIC_CHECK_FALSE

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 449 · prototype

```
UE::STATIC_CHECK_FALSE(bIsAConstString<decltype(bBool) >)
```

[Одноимённые определения макроса](macros.md#macro-1832)

<a id="sym-1237365"></a>

## UE::STATIC_CHECK_FALSE

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 453 · prototype

```
UE::STATIC_CHECK_FALSE(bIsAConstString<decltype(Ptr) >)
```

[Одноимённые определения макроса](macros.md#macro-1832)

<a id="sym-1237366"></a>

## UE::STATIC_CHECK_FALSE

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 458 · prototype

```
UE::STATIC_CHECK_FALSE(bIsAConstString<decltype(Ptr) >)
```

[Одноимённые определения макроса](macros.md#macro-1832)

<a id="sym-1237367"></a>

## UE::STATIC_CHECK_FALSE

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 463 · prototype

```
UE::STATIC_CHECK_FALSE(bIsAConstString<decltype(Ptr) >)
```

[Одноимённые определения макроса](macros.md#macro-1832)

<a id="sym-1237368"></a>

## UE::STATIC_CHECK_FALSE

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 468 · prototype

```
UE::STATIC_CHECK_FALSE(bIsAConstString<decltype(Ptr) >)
```

[Одноимённые определения макроса](macros.md#macro-1832)

<a id="sym-1237369"></a>

## UE::FExplicitConvertToChar::operator const char*

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 474 · function

```
UE::FExplicitConvertToChar::operator const char*() const
```

Границы Ctags · строки 474–474

```
474 Возвращает (const char*)this
```

<a id="sym-1237370"></a>

## UE::STATIC_CHECK_FALSE

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 477 · prototype

```
UE::STATIC_CHECK_FALSE(bIsAConstString<decltype(ToChar) >)
```

[Одноимённые определения макроса](macros.md#macro-1832)

<a id="sym-1237371"></a>

## UE::FExplicitConvertToTChar::operator const TCHAR*

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 483 · function

```
UE::FExplicitConvertToTChar::operator const TCHAR*() const
```

Границы Ctags · строки 483–483

```
483 Возвращает (const TCHAR*)this
```

<a id="sym-1237372"></a>

## UE::STATIC_CHECK_FALSE

Source/Runtime/Core/Tests/String/FormatStringSanTest.cpp, строка 486 · prototype

```
UE::STATIC_CHECK_FALSE(bIsAConstString<decltype(ToTChar) >)
```

[Одноимённые определения макроса](macros.md#macro-1832)

<a id="sym-1237373"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 12 · prototype

```
STATIC_REQUIRE(std::is_copy_constructible_v<FStringFormatArg>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1237374"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 13 · prototype

```
STATIC_REQUIRE(std::is_move_constructible_v<FStringFormatArg>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1237375"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 14 · prototype

```
STATIC_REQUIRE(std::is_copy_assignable_v<FStringFormatArg>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1237376"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 15 · prototype

```
STATIC_REQUIRE(std::is_move_assignable_v<FStringFormatArg>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1237377"></a>

## Add

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 189 · prototype

```
Args. Add(Value1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237378"></a>

## Add

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 190 · prototype

```
Args. Add(Value2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237379"></a>

## Add

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 191 · prototype

```
Args. Add(Value3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237380"></a>

## Add

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 192 · prototype

```
Args. Add(Value4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237381"></a>

## Add

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 193 · prototype

```
Args. Add(Value5)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237382"></a>

## Add

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 194 · prototype

```
Args. Add(Value6)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237383"></a>

## Add

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 195 · prototype

```
Args. Add(Value7)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237384"></a>

## Add

Source/Runtime/Core/Tests/String/FormatTest.cpp, строка 196 · prototype

```
Args. Add(Value8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237385"></a>

## UE::String::__anon07cbf7b80102

Source/Runtime/Core/Tests/String/MatchesWildcardTest.cpp, строка 57 · function

```
UE::String::__anon07cbf7b80102(auto EmptyStringWithCorrectType)
```

Лямбда AST · строки 57–79

```
56 Захват лямбды — []
58 Объявляет — auto Target = EmptyStringWithCorrectType;
59 Объявляет — auto Pattern = EmptyStringWithCorrectType;
61 Перебор — for (const FTestCase& Test : TestCases)
63   Записывает в Target значение Test.Target
64   Записывает в Pattern значение Test.Pattern
65   Объявляет — bool bResultCaseSensitive = Target.MatchesWildcard(Pattern, ESearchCase::CaseSensitive);
66   Объявляет — bool bResultIgnoreCase = Target.MatchesWildcard(Pattern, ESearchCase::IgnoreCase);
68   Если (bResultCaseSensitive != Test.bResultCaseSensitive || bResultIgnoreCase != Test.bResultIgnoreCase)
71     Вызывает CAPTURE(Test.Target, Test.Pattern)
72     Вызывает CAPTURE(bResultCaseSensitive, Test.bResultCaseSensitive)
73     Вызывает CAPTURE(bResultIgnoreCase, Test.bResultIgnoreCase)
76   Объявляет — bool bResultsMatch = (bResultCaseSensitive == Test.bResultCaseSensitive) && (bResultIgnoreCase == Test.bResultIgnoreCase);
77   Вызывает CHECK(bResultsMatch)
```

<a id="sym-1237386"></a>

## UE::String::RunTests

Source/Runtime/Core/Tests/String/MatchesWildcardTest.cpp, строка 83 · prototype

```
UE::String::RunTests(FAnsiString{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1237387"></a>

## UE::String::RunTests

Source/Runtime/Core/Tests/String/MatchesWildcardTest.cpp, строка 88 · prototype

```
UE::String::RunTests(FString{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1237388"></a>

## UE::String::RunTests

Source/Runtime/Core/Tests/String/MatchesWildcardTest.cpp, строка 93 · prototype

```
UE::String::RunTests(FUtf8String{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1237389"></a>

## UE::String::ParseLines

Source/Runtime/Core/Tests/String/ParseLinesTest.cpp, строка 69 · prototype

```
UE::String::ParseLines(View,ActualLines,Options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237390"></a>

## UE::String::CAPTURE

Source/Runtime/Core/Tests/String/ParseLinesTest.cpp, строка 77 · prototype

```
UE::String::CAPTURE(Input,Expected,Actual)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 71](symbols-1238.md#sym-1237385)

<a id="sym-1237391"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/ParseLinesTest.cpp, строка 78 · prototype

```
UE::String::CHECK(bEqual)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

<a id="sym-1237392"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/ParseLinesTest.cpp, строка 82 · prototype

```
UE::String::CHECK(bEqual)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

<a id="sym-1237393"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 75 · prototype

```
UE::String::ParseTokens(View,GetData (DelimiterArray)[0],ActualTokens,Options)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1365](symbols-1190.md#sym-1189431) · [строка 1532](symbols-1201.md#sym-1200378) · [строка 379](symbols-1202.md#sym-1201877) · [строка 110](symbols-1204.md#sym-1203008)

<a id="sym-1237394"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 79 · prototype

```
UE::String::ParseTokensMultiple(View,DelimiterArray,ActualTokens,Options)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 234](symbols-1201.md#sym-1200235)

<a id="sym-1237395"></a>

## UE::String::CAPTURE

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 90 · prototype

```
UE::String::CAPTURE(Input,Delimiters,Expected,Actual)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 71](symbols-1238.md#sym-1237385)

<a id="sym-1237396"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 91 · prototype

```
UE::String::CHECK(bEqual)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

<a id="sym-1237397"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 95 · prototype

```
UE::String::CHECK(bEqual)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

<a id="sym-1237398"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 147 · prototype

```
UE::String::ParseTokens(View,GetData (DelimiterArray)[0],ActualTokens,Options)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1365](symbols-1190.md#sym-1189431) · [строка 1532](symbols-1201.md#sym-1200378) · [строка 379](symbols-1202.md#sym-1201877) · [строка 110](symbols-1204.md#sym-1203008)

<a id="sym-1237399"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 151 · prototype

```
UE::String::ParseTokensMultiple(View,DelimiterArray,ActualTokens,Options)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 234](symbols-1201.md#sym-1200235)

<a id="sym-1237400"></a>

## UE::String::CAPTURE

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 162 · prototype

```
UE::String::CAPTURE(Input,Delimiters,Expected,Actual)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 71](symbols-1238.md#sym-1237385)

<a id="sym-1237401"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 163 · prototype

```
UE::String::CHECK(bEqual)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

<a id="sym-1237402"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/ParseTokensTest.cpp, строка 167 · prototype

```
UE::String::CHECK(bEqual)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

<a id="sym-1237403"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/SplitTest.cpp, строка 24 · prototype

```
UE::String::CHECK(SplitFirst (View,Search,ActualLeft,ActualRight,SearchCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

Комментарий исходника

```
CAPTURE(View, Search, SearchCase);
```

<a id="sym-1237404"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/SplitTest.cpp, строка 67 · prototype

```
UE::String::CHECK(SplitLast (View,Search,ActualLeft,ActualRight,SearchCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

Комментарий исходника

```
CAPTURE(View, Search, SearchCase);
```

<a id="sym-1237405"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/SplitTest.cpp, строка 107 · prototype

```
UE::String::CHECK(SplitFirstOfAny (View,Search,ActualLeft,ActualRight,SearchCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

Комментарий исходника

```
CAPTURE(View, Search, SearchCase);
```

<a id="sym-1237406"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/SplitTest.cpp, строка 150 · prototype

```
UE::String::CHECK(SplitLastOfAny (View,Search,ActualLeft,ActualRight,SearchCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

Комментарий исходника

```
CAPTURE(View, Search, SearchCase);
```

<a id="sym-1237407"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/SplitTest.cpp, строка 193 · prototype

```
UE::String::CHECK(SplitFirstChar (View,Search,ActualLeft,ActualRight,SearchCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

Комментарий исходника

```
CAPTURE(View, Search, SearchCase);
```

<a id="sym-1237408"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/SplitTest.cpp, строка 223 · prototype

```
UE::String::CHECK(SplitLastChar (View,Search,ActualLeft,ActualRight,SearchCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

Комментарий исходника

```
CAPTURE(View, Search, SearchCase);
```

<a id="sym-1237409"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/SplitTest.cpp, строка 253 · prototype

```
UE::String::CHECK(SplitFirstOfAnyChar (View,Search,ActualLeft,ActualRight,SearchCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

Комментарий исходника

```
CAPTURE(View, Search, SearchCase);
```

<a id="sym-1237410"></a>

## UE::String::CHECK

Source/Runtime/Core/Tests/String/SplitTest.cpp, строка 283 · prototype

```
UE::String::CHECK(SplitLastOfAnyChar (View,Search,ActualLeft,ActualRight,SearchCase))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 77](symbols-1238.md#sym-1237385)

Комментарий исходника

```
CAPTURE(View, Search, SearchCase);
```

<a id="sym-1237411"></a>

## UE::TasksTests::DummyFunc

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 24 · function

```
void UE::TasksTests::DummyFunc()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1237412"></a>

## UE::TasksTests::__anon8d81a79e0102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 39 · function

```
UE::TasksTests::__anon8d81a79e0102
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Пустое тело функции.
```

<a id="sym-1237413"></a>

## UE::TasksTests::__anon8d81a79e0202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 45 · function

```
UE::TasksTests::__anon8d81a79e0202
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Пустое тело функции.
```

<a id="sym-1237414"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 45 · prototype

```
Launch (UE_SOURCE_LOCATION,[]{}). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237415"></a>

## UE::TasksTests::__anon8d81a79e0302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 57 · function

```
UE::TasksTests::__anon8d81a79e0302
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [&Event]
57 Вызывает Event.Wait()
```

<a id="sym-1237416"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 61 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237417"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 68 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237418"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 70 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237419"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 71 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237420"></a>

## UE::TasksTests::__anon8d81a79e0402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 80 · function

```
UE::TasksTests::__anon8d81a79e0402()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [Event]
80 Вызывает Event.Wait()
```

<a id="sym-1237421"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 84 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237422"></a>

## UE::TasksTests::__anon8d81a79e0502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 92 · function

```
UE::TasksTests::__anon8d81a79e0502
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Пустое тело функции.
```

<a id="sym-1237423"></a>

## UE::TasksTests::__anon8d81a79e0602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 93 · function

```
UE::TasksTests::__anon8d81a79e0602
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Пустое тело функции.
```

<a id="sym-1237424"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 95 · prototype

```
UE::TasksTests::Wait(Tasks)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237425"></a>

## UE::TasksTests::__anon8d81a79e0702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 100 · function

```
UE::TasksTests::__anon8d81a79e0702
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [&Done]
100 Записывает в Done значение true
```

<a id="sym-1237426"></a>

## UE::TasksTests::FPlatformProcess::Yield

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 103 · prototype

```
UE::TasksTests::FPlatformProcess::Yield()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237427"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 105 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237428"></a>

## UE::TasksTests::check

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 106 · prototype

```
UE::TasksTests::check(Done)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 984](symbols-1237.md#sym-1236943) · [строка 209](symbols-1238.md#sym-1237451) · [строка 336](symbols-1238.md#sym-1237475) · [строка 357](symbols-1238.md#sym-1237477)

<a id="sym-1237429"></a>

## UE::TasksTests::__anon8d81a79e0802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 110 · function

```
UE::TasksTests::__anon8d81a79e0802
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Вызывает FPlatformProcess::Sleep(0.1f)
110 Возвращает 42
```

<a id="sym-1237430"></a>

## UE::TasksTests::__anon8d81a79e0902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 115 · function

```
UE::TasksTests::__anon8d81a79e0902
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Возвращает 42
```

<a id="sym-1237431"></a>

## UE::TasksTests::FPlatformProcess::Yield

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 118 · prototype

```
UE::TasksTests::FPlatformProcess::Yield()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237432"></a>

## UE::TasksTests::__anon8d81a79e0a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 125 · function

```
UE::TasksTests::__anon8d81a79e0a02
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — []
125 Пустое тело функции.
```

<a id="sym-1237433"></a>

## UE::TasksTests::__anon8d81a79e0b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 126 · function

```
UE::TasksTests::__anon8d81a79e0b02
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Пустое тело функции.
```

<a id="sym-1237434"></a>

## UE::TasksTests::FMoveConstructable::FMoveConstructable

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 136 · function

```
FORCENOINLINE UE::TasksTests::FMoveConstructable::FMoveConstructable()
```

Передаёт управление ConstructionsNum.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает ConstructionsNum.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1237435"></a>

## UE::TasksTests::FMoveConstructable::FMoveConstructable

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 141 · function

```
UE::TasksTests::FMoveConstructable::FMoveConstructable(FMoveConstructable &&)
```

AST · строки 141–144

```
142 Инициализирует — : FMoveConstructable()
143 Пустое тело функции.
```

<a id="sym-1237436"></a>

## UE::TasksTests::FMoveConstructable::FMoveConstructable

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 146 · prototype

```
UE::TasksTests::FMoveConstructable::FMoveConstructable(const FMoveConstructable &)
```

Явное объявление · строки 146–146

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1237437"></a>

## UE::TasksTests::FMoveConstructable::operator =

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 147 · prototype

```
FMoveConstructable & UE::TasksTests::FMoveConstructable::operator =(FMoveConstructable &&)
```

Явное объявление · строки 147–147

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1237438"></a>

## UE::TasksTests::FMoveConstructable::operator =

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 148 · prototype

```
FMoveConstructable & UE::TasksTests::FMoveConstructable::operator =(const FMoveConstructable &)
```

Явное объявление · строки 148–148

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1237439"></a>

## UE::TasksTests::FMoveConstructable::~FMoveConstructable

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 150 · function

```
FORCENOINLINE UE::TasksTests::FMoveConstructable::~FMoveConstructable()
```

Передаёт управление DestructionsNum.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает DestructionsNum.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1237440"></a>

## UE::TasksTests::__anon8d81a79e0c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 157 · function

```
UE::TasksTests::__anon8d81a79e0c02
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — []
157 Возвращает FMoveConstructable{}
```

<a id="sym-1237441"></a>

## UE::TasksTests::GetResult

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 157 · prototype

```
Launch (UE_SOURCE_LOCATION,[]{}). UE::TasksTests::GetResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237442"></a>

## UE::TasksTests::__anon8d81a79e0d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 171 · function

```
UE::TasksTests::__anon8d81a79e0d02
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Возвращает FMoveConstructable{}
```

<a id="sym-1237443"></a>

## UE::TasksTests::__anon8d81a79e0e02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 189 · function

```
UE::TasksTests::__anon8d81a79e0e02
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [&bDone]
189 Записывает в bDone значение true
```

<a id="sym-1237444"></a>

## UE::TasksTests::FPlatformProcess::Yield

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 192 · prototype

```
UE::TasksTests::FPlatformProcess::Yield()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237445"></a>

## UE::TasksTests::__anon8d81a79e0f02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 197 · function

```
UE::TasksTests::__anon8d81a79e0f02()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — []
197 Пустое тело функции.
```

<a id="sym-1237446"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 197 · prototype

```
Launch (UE_SOURCE_LOCATION,[]()mutable{}). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237447"></a>

## UE::TasksTests::__anon8d81a79e1002

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 198 · function

```
UE::TasksTests::__anon8d81a79e1002()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — []
198 Возвращает false
```

<a id="sym-1237448"></a>

## UE::TasksTests::GetResult

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 198 · prototype

```
Launch (UE_SOURCE_LOCATION,[]()mutable{}). UE::TasksTests::GetResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237449"></a>

## UE::TasksTests::__anon8d81a79e1102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 202 · function

```
UE::TasksTests::__anon8d81a79e1102
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Пустое тело функции.
```

<a id="sym-1237450"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 203 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237451"></a>

## UE::TasksTests::__anon8d81a79e1202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 209 · function

```
UE::TasksTests::__anon8d81a79e1202
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [&Task]
209 Вызывает check(!Task.IsCompleted())
```

<a id="sym-1237452"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 210 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237453"></a>

## UE::TasksTests::__anon8d81a79e1302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 222 · function

```
UE::TasksTests::__anon8d81a79e1302
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — [&FinishSignal, &ExecutedSignal]
223 Вызывает AddNested(FinishSignal)
224 Вызывает ExecutedSignal.Trigger()
```

<a id="sym-1237454"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 230 · prototype

```
FinishSignal. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237455"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 231 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237456"></a>

## UE::TasksTests::__anon8d81a79e1402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 237 · function

```
UE::TasksTests::__anon8d81a79e1402
```

Лямбда AST · строки 237–241

```
236 Захват лямбды — []
238 Объявляет — FTask NestedTask = Launch(UE_SOURCE_LOCATION, [] {});
239 Вызывает AddNested(NestedTask)
240 Вызывает NestedTask.Wait()
```

<a id="sym-1237457"></a>

## UE::TasksTests::__anon8d81a79e1402::__anon8d81a79e1502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 238 · function

```
UE::TasksTests::__anon8d81a79e1402::__anon8d81a79e1502
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — []
238 Пустое тело функции.
```

<a id="sym-1237458"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 242 · prototype

```
Launch (UE_SOURCE_LOCATION,[]{}). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237459"></a>

## UE::TasksTests::__anon8d81a79e1602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 252 · function

```
UE::TasksTests::__anon8d81a79e1602
```

Лямбда AST · строки 252–256

```
251 Захват лямбды — [&Signal1, &Signal2, &Signal3]
253 Вызывает AddNested(Signal1)
254 Вызывает AddNested(Signal2)
255 Вызывает AddNested(Signal3)
```

<a id="sym-1237460"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 260 · prototype

```
Signal1. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237461"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 262 · prototype

```
Signal2. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237462"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 264 · prototype

```
Signal3. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237463"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 265 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237464"></a>

## UE::TasksTests::__anon8d81a79e1702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 272 · function

```
UE::TasksTests::__anon8d81a79e1702
```

Лямбда AST · строки 272–286

```
271 Захват лямбды — [&Signal]
273 Вызывает AddNested(Signal)
275 Объявляет — FTaskEvent NestedSignal{ UE_SOURCE_LOCATION };
276 Объявляет — FTask NestedTask{ Launch(UE_SOURCE_LOCATION, [&NestedSignal] { AddNested(NestedSignal); } ) };
283 Вызывает verify(!NestedTask.Wait(FTimespan::FromMilliseconds(100)))
284 Вызывает NestedSignal.Trigger()
285 Вызывает NestedTask.Wait()
```

<a id="sym-1237465"></a>

## UE::TasksTests::__anon8d81a79e1702::__anon8d81a79e1802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 278 · function

```
UE::TasksTests::__anon8d81a79e1702::__anon8d81a79e1802
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [&NestedSignal]
279 Вызывает AddNested(NestedSignal)
```

<a id="sym-1237466"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 290 · prototype

```
Signal. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237467"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 291 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237468"></a>

## UE::TasksTests::FPipeSuspensionScope::FPipeSuspensionScope

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 298 · function

```
UE::TasksTests::FPipeSuspensionScope::FPipeSuspensionScope(FPipe & Pipe)
```

AST · строки 298–309

```
300 Вызывает Pipe.Launch(UE_SOURCE_LOCATION, [this] { AddNested(ResumeSignal); SuspendSignal.Trigger(); } )
308 Вызывает SuspendSignal.Wait()
```

<a id="sym-1237469"></a>

## UE::TasksTests::FPipeSuspensionScope::FPipeSuspensionScope::__anon8d81a79e1902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 302 · function

```
UE::TasksTests::FPipeSuspensionScope::FPipeSuspensionScope::__anon8d81a79e1902
```

Лямбда AST · строки 302–305

```
301 Захват лямбды — [this]
303 Вызывает AddNested(ResumeSignal)
304 Вызывает SuspendSignal.Trigger()
```

<a id="sym-1237470"></a>

## UE::TasksTests::FPipeSuspensionScope::~FPipeSuspensionScope

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 311 · function

```
UE::TasksTests::FPipeSuspensionScope::~FPipeSuspensionScope()
```

Передаёт управление ResumeSignal.Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает ResumeSignal.Trigger()
```

<a id="sym-1237471"></a>

## UE::TasksTests::Suspension

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 323 · prototype

```
FPipeSuspensionScope UE::TasksTests::Suspension(Pipe)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237472"></a>

## UE::TasksTests::__anon8d81a79e1a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 324 · function

```
UE::TasksTests::__anon8d81a79e1a02
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — []
324 Пустое тело функции.
```

<a id="sym-1237473"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 327 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237474"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 328 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237475"></a>

## UE::TasksTests::__anon8d81a79e1b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 335 · function

```
UE::TasksTests::__anon8d81a79e1b02
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [&Task]
336 Вызывает check(!Task.IsAwaitable())
```

<a id="sym-1237476"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 340 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237477"></a>

## UE::TasksTests::__anon8d81a79e1c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 348 · function

```
UE::TasksTests::__anon8d81a79e1c02
```

Лямбда AST · строки 348–358

```
347 Захват лямбды — [&Outer]
350 Объявляет — FTask Inner = Launch ( UE_SOURCE_LOCATION, [&Outer] { check(!Outer.IsAwaitable()); /* still inside `Outer` execution */ }, ETaskPriority::Default, EExtendedTaskPriority::Inline );
357 Вызывает check(Inner.IsCompleted())
```

<a id="sym-1237478"></a>

## UE::TasksTests::__anon8d81a79e1c02::__anon8d81a79e1d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 353 · function

```
UE::TasksTests::__anon8d81a79e1c02::__anon8d81a79e1d02
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [&Outer]
353 Вызывает check(!Outer.IsAwaitable())
```

<a id="sym-1237479"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 360 · prototype

```
Outer. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237480"></a>

## UE::TasksTests::Prerequisites

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 364 · prototype

```
UE::TasksTests::Prerequisites(TArray<FTask>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1237481"></a>

## UE::TasksTests::Prerequisites

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 365 · prototype

```
UE::TasksTests::Prerequisites(TArrayView<FTask>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1237482"></a>

## UE::TasksTests::__anon8d81a79e1e02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 372 · function

```
UE::TasksTests::__anon8d81a79e1e02
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — []
372 Вызывает check(IsInGameThread())
```

<a id="sym-1237483"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 376 · prototype

```
GTTask. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237484"></a>

## UE::TasksTests::__anon8d81a79e1f02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 387 · function

```
UE::TasksTests::__anon8d81a79e1f02
```

Лямбда AST · строки 387–387

```
387 Захват лямбды — []
387 Вызывает check(IsInGameThread())
```

<a id="sym-1237485"></a>

## UE::TasksTests::UE::Tasks::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 392 · prototype

```
UE::TasksTests::UE::Tasks::Wait(GTTasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237486"></a>

## UE::TasksTests::BasicStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 418 · function

```
void UE::TasksTests::BasicStressTest()
```

AST · строки 418–469

```
420 Объявляет — TArray<FTask> SpawnerGroups;
421 Вызывает SpawnerGroups.Reserve(SpawnerGroupsNum)
423 Объявляет — constexpr uint32 TasksNum = SpawnerGroupsNum * SpawnersPerGroupNum;
424 Объявляет — TArray<FTask> Spawners;
425 Вызывает Spawners.AddDefaulted(TasksNum)
426 Объявляет — TArray<FTask> Tasks;
427 Вызывает Tasks.AddDefaulted(TasksNum)
429 Цикл — for (uint32 RepeatIt = 0; RepeatIt != RepeatNum; ++RepeatIt)
431   Объявляет — std::atomic<uint32> TasksExecutedNum{ 0 };
433   Цикл — for (uint32 GroupIndex = 0; GroupIndex != SpawnerGroupsNum; ++GroupIndex)
435     Вызывает SpawnerGroups.Add(Launch(UE_SOURCE_LOCATION, [ Spawners = &Spawners[GroupIndex * SpawnersPerGroupNum], Tasks = &Tasks[GroupIndex * SpawnersPerGroupNum], &TasksExecutedNum ] { for (uint32 SpawnerIndex = 0; SpawnerIndex != SpawnersPerGroupNum; ++SpawnerIndex) { Spawners[SpawnerIndex] = Launch(UE_SOURCE_LOCATION, [ Task = &Tasks[SpawnerIndex], &TasksExecutedNum ] { *Task = Launch(UE_SOURCE_LOCATION, [&TasksExecutedNum] { ++TasksExecutedNum; } ); } ); } } ))
463   Вызывает Wait(SpawnerGroups)
464   Вызывает Wait(Spawners)
465   Вызывает Wait(Tasks)
467   Вызывает check(TasksExecutedNum == TasksNum)
```

<a id="sym-1237487"></a>

## UE::TasksTests::BasicStressTest::__anon8d81a79e2002

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 441 · function

```
UE::TasksTests::BasicStressTest::__anon8d81a79e2002
```

Лямбда AST · строки 441–459

```
436 Захват лямбды — [ Spawners = &Spawners[GroupIndex * SpawnersPerGroupNum], Tasks = &Tasks[GroupIndex * SpawnersPerGroupNum], &TasksExecutedNum ]
442 Цикл — for (uint32 SpawnerIndex = 0; SpawnerIndex != SpawnersPerGroupNum; ++SpawnerIndex)
444   Записывает в Spawners[SpawnerIndex] значение Launch(UE_SOURCE_LOCATION, [ Task = &Tasks[SpawnerIndex], &TasksExecutedNum ] { *Task = Launch(UE_SOURCE_LOCATION, [&TasksExecutedNum] { ++TasksExecutedNum; } ); } )
```

<a id="sym-1237488"></a>

## UE::TasksTests::BasicStressTest::__anon8d81a79e2002::__anon8d81a79e2102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 449 · function

```
UE::TasksTests::BasicStressTest::__anon8d81a79e2002::__anon8d81a79e2102
```

Лямбда AST · строки 449–456

```
445 Захват лямбды — [ Task = &Tasks[SpawnerIndex], &TasksExecutedNum ]
450 Записывает в *Task значение Launch(UE_SOURCE_LOCATION, [&TasksExecutedNum] { ++TasksExecutedNum; } )
```

<a id="sym-1237489"></a>

## UE::TasksTests::BasicStressTest::__anon8d81a79e2002::__anon8d81a79e2102::__anon8d81a79e2202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 452 · function

```
UE::TasksTests::BasicStressTest::__anon8d81a79e2002::__anon8d81a79e2102::__anon8d81a79e2202
```

Лямбда AST · строки 452–454

```
451 Захват лямбды — [&TasksExecutedNum]
453 Операция — ++TasksExecutedNum
```

<a id="sym-1237490"></a>

## UE::TasksTests::PipeStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 477 · prototype

```
void UE::TasksTests::PipeStressTest()
```

[Разбор связанной реализации](symbols-1238.md#sym-1237530)

<a id="sym-1237491"></a>

## UE::TasksTests::__anon8d81a79e2302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 492 · function

```
UE::TasksTests::__anon8d81a79e2302
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — []
492 Пустое тело функции.
```

<a id="sym-1237492"></a>

## UE::TasksTests::__anon8d81a79e2402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 493 · function

```
UE::TasksTests::__anon8d81a79e2402
```

Лямбда AST · строки 493–493

```
493 Захват лямбды — []
493 Пустое тело функции.
```

<a id="sym-1237493"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 494 · prototype

```
Task2. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237494"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 495 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237495"></a>

## UE::TasksTests::FAsyncClass::DoSomething

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 502 · function

```
TTask<bool> UE::TasksTests::FAsyncClass::DoSomething()
```

AST · строки 502–505

```
504 Возвращает Pipe.Launch(TEXT("DoSomething()"), [this] { return DoSomethingImpl(); })
```

<a id="sym-1237496"></a>

## UE::TasksTests::FAsyncClass::DoSomething::__anon8d81a79e2502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 504 · function

```
UE::TasksTests::FAsyncClass::DoSomething::__anon8d81a79e2502
```

Лямбда AST · строки 504–504

```
504 Захват лямбды — [this]
504 Возвращает DoSomethingImpl()
```

<a id="sym-1237497"></a>

## UE::TasksTests::FAsyncClass::DoSomethingElse

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 507 · function

```
FTask UE::TasksTests::FAsyncClass::DoSomethingElse()
```

AST · строки 507–510

```
509 Возвращает Pipe.Launch(TEXT("DoSomethingElse()"), [this] { DoSomethingElseImpl(); })
```

<a id="sym-1237498"></a>

## UE::TasksTests::FAsyncClass::DoSomethingElse::__anon8d81a79e2602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 509 · function

```
UE::TasksTests::FAsyncClass::DoSomethingElse::__anon8d81a79e2602
```

Лямбда AST · строки 509–509

```
509 Захват лямбды — [this]
509 Вызывает DoSomethingElseImpl()
```

<a id="sym-1237499"></a>

## UE::TasksTests::FAsyncClass::DoSomethingImpl

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 513 · function

```
bool UE::TasksTests::FAsyncClass::DoSomethingImpl()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 513–513

```
513 Возвращает false
```

<a id="sym-1237500"></a>

## UE::TasksTests::FAsyncClass::DoSomethingElseImpl

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 514 · function

```
void UE::TasksTests::FAsyncClass::DoSomethingElseImpl()
```

AST · строки 514–514

```
514 Пустое тело функции.
```

<a id="sym-1237501"></a>

## UE::TasksTests::DoSomethingElse

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 523 · prototype

```
AsyncInstance. UE::TasksTests::DoSomethingElse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237502"></a>

## UE::TasksTests::__anon8d81a79e2702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 528 · function

```
UE::TasksTests::__anon8d81a79e2702
```

Лямбда AST · строки 528–528

```
528 Захват лямбды — []
528 Пустое тело функции.
```

<a id="sym-1237503"></a>

## UE::TasksTests::__anon8d81a79e2802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 529 · function

```
UE::TasksTests::__anon8d81a79e2802
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — []
529 Пустое тело функции.
```

<a id="sym-1237504"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 529 · prototype

```
Pipe.Launch (UE_SOURCE_LOCATION,[]{}). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237505"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 530 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237506"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 535 · prototype

```
Pipe.Launch (UE_SOURCE_LOCATION,& DummyFunc). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237507"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 536 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237508"></a>

## UE::TasksTests::FFunctor::operator ()

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 542 · function

```
void UE::TasksTests::FFunctor::operator ()()
```

AST · строки 542–544

```
543 Пустое тело функции.
```

<a id="sym-1237509"></a>

## UE::TasksTests::Launch

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 548 · prototype

```
Pipe. UE::TasksTests::Launch(UE_SOURCE_LOCATION,FFunctor{})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1265](symbols-1238.md#sym-1237642) · [строка 1314](symbols-1238.md#sym-1237646) · [строка 1876](symbols-1238.md#sym-1237713)

<a id="sym-1237510"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 549 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237511"></a>

## UE::TasksTests::__anon8d81a79e2902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 557 · function

```
UE::TasksTests::__anon8d81a79e2902
```

Лямбда AST · строки 557–560

```
556 Захват лямбды — [&bTask1Done]
558 Вызывает FPlatformProcess::Sleep(0.1f)
559 Записывает в bTask1Done значение true
```

<a id="sym-1237512"></a>

## UE::TasksTests::__anon8d81a79e2a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 564 · function

```
UE::TasksTests::__anon8d81a79e2a02
```

Лямбда AST · строки 564–564

```
564 Захват лямбды — [&bTask1Done]
564 Вызывает check(bTask1Done)
```

<a id="sym-1237513"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 564 · prototype

```
Pipe.Launch (UE_SOURCE_LOCATION,[& bTask1Done]{}). UE::TasksTests::Wait()
```

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

Комментарий исходника

```
we can't just check if `Task1` is completed because pipe gets unblocked and so the next piped task can start execution before the
previous piped task's comlpetion flag is set
```

<a id="sym-1237514"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 565 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237515"></a>

## UE::TasksTests::__anon8d81a79e2b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 571 · function

```
UE::TasksTests::__anon8d81a79e2b02
```

Лямбда AST · строки 571–571

```
571 Захват лямбды — []
571 Пустое тело функции.
```

<a id="sym-1237516"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 571 · prototype

```
Pipe.Launch (UE_SOURCE_LOCATION,[]{}). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237517"></a>

## UE::TasksTests::__anon8d81a79e2c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 572 · function

```
UE::TasksTests::__anon8d81a79e2c02
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — []
572 Пустое тело функции.
```

<a id="sym-1237518"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 572 · prototype

```
Pipe.Launch (UE_SOURCE_LOCATION,[]{}). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237519"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 573 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237520"></a>

## UE::TasksTests::__anon8d81a79e2d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 582 · function

```
UE::TasksTests::__anon8d81a79e2d02
```

Лямбда AST · строки 582–585

```
581 Захват лямбды — [&bBlocked, &Event]
583 Записывает в bBlocked значение true
584 Вызывает Event.Wait()
```

<a id="sym-1237521"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 593 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237522"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 594 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237523"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 595 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237524"></a>

## UE::TasksTests::__anon8d81a79e2e02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 603 · function

```
UE::TasksTests::__anon8d81a79e2e02
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — [&]
603 Вызывает check(!bSecondDone)
603 Записывает в bFirstDone значение true
```

<a id="sym-1237525"></a>

## UE::TasksTests::__anon8d81a79e2f02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 604 · function

```
UE::TasksTests::__anon8d81a79e2f02
```

Лямбда AST · строки 604–604

```
604 Захват лямбды — [&]
604 Вызывает check(bFirstDone)
604 Записывает в bSecondDone значение true
```

<a id="sym-1237526"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 605 · prototype

```
Block. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237527"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 606 · prototype

```
UE::TasksTests::Wait(TArray{ Task1, Task2 })
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237528"></a>

## UE::TasksTests::check

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 607 · prototype

```
UE::TasksTests::check(bFirstDone && bSecondDone)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 984](symbols-1237.md#sym-1236943) · [строка 209](symbols-1238.md#sym-1237451) · [строка 336](symbols-1238.md#sym-1237475) · [строка 357](symbols-1238.md#sym-1237477)

<a id="sym-1237529"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 608 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237530"></a>

## UE::TasksTests::PipeStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 617 · function

```
void UE::TasksTests::PipeStressTest()
```

AST · строки 617–676

```
619 Объявляет — TArray<FTask> SpawnerGroups;
620 Вызывает SpawnerGroups.Reserve(SpawnerGroupsNum)
622 Объявляет — constexpr uint32 TasksNum = SpawnerGroupsNum * SpawnersPerGroupNum;
623 Объявляет — TArray<FTask> Spawners;
624 Вызывает Spawners.AddDefaulted(TasksNum)
625 Объявляет — TArray<FTask> Tasks;
626 Вызывает Tasks.AddDefaulted(TasksNum)
628 Объявляет — std::atomic<bool> bExecuting{ false };
629 Объявляет — std::atomic<uint32> TasksExecutedNum{ 0 };
631 Объявляет — FPipe Pipe{ UE_SOURCE_LOCATION };
633 Цикл — for (uint32 GroupIndex = 0; GroupIndex != SpawnerGroupsNum; ++GroupIndex)
635   Вызывает SpawnerGroups.Add(Launch(UE_SOURCE_LOCATION, [ Spawners = &Spawners[GroupIndex * SpawnersPerGroupNum], Tasks = &Tasks[GroupIndex * SpawnersPerGroupNum], &bExecuting, &TasksExecutedNum, &Pipe ] { for (uint32 SpawnerIndex = 0; SpawnerIndex != SpawnersPerGroupNum; ++SpawnerIndex) { Spawners[SpawnerIndex] = Launch(UE_SOURCE_LOCATION, [ Task = &Tasks[SpawnerIndex], &bExecuting, &TasksExecutedNum, &Pipe ] { *Task = Pipe.Launch(UE_SOURCE_LOCATION, [&bExecuting, &TasksExecutedNum] { check(!bExecuting); bExecuting = true; ++TasksExecutedNum; bExecuting = false; } ); } ); } } ))
670 Вызывает Wait(SpawnerGroups)
671 Вызывает Wait(Spawners)
672 Вызывает Wait(Tasks)
674 Вызывает check(TasksExecutedNum == TasksNum)
675 Вызывает Pipe.WaitUntilEmpty()
```

<a id="sym-1237531"></a>

## UE::TasksTests::PipeStressTest::__anon8d81a79e3002

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 643 · function

```
UE::TasksTests::PipeStressTest::__anon8d81a79e3002
```

Лямбда AST · строки 643–666

```
636 Захват лямбды — [ Spawners = &Spawners[GroupIndex * SpawnersPerGroupNum], Tasks = &Tasks[GroupIndex * SpawnersPerGroupNum], &bExecuting, &TasksExecutedNum, &Pipe ]
644 Цикл — for (uint32 SpawnerIndex = 0; SpawnerIndex != SpawnersPerGroupNum; ++SpawnerIndex)
646   Записывает в Spawners[SpawnerIndex] значение Launch(UE_SOURCE_LOCATION, [ Task = &Tasks[SpawnerIndex], &bExecuting, &TasksExecutedNum, &Pipe ] { *Task = Pipe.Launch(UE_SOURCE_LOCATION, [&bExecuting, &TasksExecutedNum] { check(!bExecuting); bExecuting = true; ++TasksExecutedNum; bExecuting = false; } ); } )
```

<a id="sym-1237532"></a>

## UE::TasksTests::PipeStressTest::__anon8d81a79e3002::__anon8d81a79e3102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 653 · function

```
UE::TasksTests::PipeStressTest::__anon8d81a79e3002::__anon8d81a79e3102
```

Лямбда AST · строки 653–663

```
647 Захват лямбды — [ Task = &Tasks[SpawnerIndex], &bExecuting, &TasksExecutedNum, &Pipe ]
654 Записывает в *Task значение Pipe.Launch(UE_SOURCE_LOCATION, [&bExecuting, &TasksExecutedNum] { check(!bExecuting); bExecuting = true; ++TasksExecutedNum; bExecuting = false; } )
```

<a id="sym-1237533"></a>

## UE::TasksTests::PipeStressTest::__anon8d81a79e3002::__anon8d81a79e3102::__anon8d81a79e3202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 656 · function

```
UE::TasksTests::PipeStressTest::__anon8d81a79e3002::__anon8d81a79e3102::__anon8d81a79e3202
```

Лямбда AST · строки 656–661

```
655 Захват лямбды — [&bExecuting, &TasksExecutedNum]
657 Вызывает check(!bExecuting)
658 Записывает в bExecuting значение true
659 Операция — ++TasksExecutedNum
660 Записывает в bExecuting значение false
```

<a id="sym-1237534"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 683 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237535"></a>

## UE::TasksTests::__anon8d81a79e3302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 693 · function

```
UE::TasksTests::__anon8d81a79e3302
```

Лямбда AST · строки 693–693

```
693 Захват лямбды — []
693 Пустое тело функции.
```

<a id="sym-1237536"></a>

## UE::TasksTests::__anon8d81a79e3402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 702 · function

```
UE::TasksTests::__anon8d81a79e3402
```

Лямбда AST · строки 702–702

```
702 Захват лямбды — []
702 Пустое тело функции.
```

<a id="sym-1237537"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 710 · prototype

```
Prereq. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237538"></a>

## UE::TasksTests::__anon8d81a79e3502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 719 · function

```
UE::TasksTests::__anon8d81a79e3502
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — []
719 Пустое тело функции.
```

<a id="sym-1237539"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 720 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237540"></a>

## UE::TasksTests::__anon8d81a79e3602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 733 · function

```
void UE::TasksTests::__anon8d81a79e3602(auto& TaskBodyRef)
```

Лямбда AST · строки 733–738

```
732 Захват лямбды — [&Pipe, &bQuit]
734 Если (!bQuit)
736   Вызывает Pipe.Launch(UE_SOURCE_LOCATION, [&TaskBodyRef] { TaskBodyRef(TaskBodyRef); })
```

<a id="sym-1237541"></a>

## UE::TasksTests::__anon8d81a79e3602::__anon8d81a79e3702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 736 · function

```
UE::TasksTests::__anon8d81a79e3602::__anon8d81a79e3702
```

Лямбда AST · строки 736–736

```
736 Захват лямбды — [&TaskBodyRef]
736 Вызывает TaskBodyRef(TaskBodyRef)
```

<a id="sym-1237542"></a>

## UE::TasksTests::TaskBody

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 741 · prototype

```
UE::TasksTests::TaskBody(TaskBody)
```

Комментарий исходника

```
start the chain
```

<a id="sym-1237543"></a>

## UE::TasksTests::FAutoTlsSlot::FAutoTlsSlot

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 756 · function

```
UE::TasksTests::FAutoTlsSlot::FAutoTlsSlot()
```

AST · строки 756–759

```
757 Инициализирует — : Slot(FPlatformTLS::AllocTlsSlot())
758 Пустое тело функции.
```

<a id="sym-1237544"></a>

## UE::TasksTests::FAutoTlsSlot::~FAutoTlsSlot

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 761 · function

```
UE::TasksTests::FAutoTlsSlot::~FAutoTlsSlot()
```

Передаёт управление FPlatformTLS::FreeTlsSlot с аргументами Slot. Сам вызов записан как отдельная инструкция.

AST · строки 761–764

```
763 Вызывает FPlatformTLS::FreeTlsSlot(Slot)
```

<a id="sym-1237545"></a>

## UE::TasksTests::UeTlsStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 768 · function

```
void UE::TasksTests::UeTlsStressTest()
```

AST · строки 768–779

```
770 Объявляет — static FAutoTlsSlot Slot;
771 Объявляет — double Dummy = 0;
772 Цикл — for (uint64 i = 0; i != Num; ++i)
774   Обновляет Dummy операцией += с (double)(uintptr_t)(FPlatformTLS::GetTlsValue(Slot.Slot))
775   Объявляет — double Now = FPlatformTime::Seconds();
776   Вызывает FPlatformTLS::SetTlsValue(Slot.Slot, (void*)(uintptr_t)(Now))
778 Вызывает FPlatformTLS::SetTlsValue(Slot.Slot, (void*)(uintptr_t)(Dummy))
```

<a id="sym-1237546"></a>

## UE::TasksTests::ThreadLocalStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 782 · function

```
void UE::TasksTests::ThreadLocalStressTest()
```

AST · строки 782–793

```
784 Объявляет — static thread_local double TlsValue;
785 Объявляет — double Dummy = 0;
786 Цикл — for (uint64 i = 0; i != Num; ++i)
788   Обновляет Dummy операцией += с TlsValue
789   Объявляет — double Now = FPlatformTime::Seconds();
790   Записывает в TlsValue значение Now
792 Записывает в TlsValue значение Dummy
```

<a id="sym-1237547"></a>

## UE::TasksTests::DependenciesPerfTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 802 · function

```
void UE::TasksTests::DependenciesPerfTest()
```

AST · строки 802–832

```
805 Объявляет — TArray<TTask<FTaskEvent>> Branches;
806 Вызывает Branches.Reserve(NumBranches)
807 Цикл — for (uint64 BranchIndex = 0; BranchIndex != NumBranches; ++BranchIndex)
809   Объявляет — auto Branch = [] { TArray<FTask> Tasks; Tasks.Reserve(NumTasks); for (uint64 TaskIndex = 0; TaskIndex != NumTasks; ++TaskIndex) { Tasks.Add(Launch(UE_SOURCE_LOCATION, [] { /*FPlatformProcess::YieldCycles(100000);*/ })); } FTaskEvent Joiner{ UE_SOURCE_LOCATION }; Joiner.AddPrerequisites(Tasks); Joiner.Trigger(); return Joiner; };
823   Вызывает Branches.Add(Launch(UE_SOURCE_LOCATION, MoveTemp(Branch)))
825 Объявляет — TArray<FTaskEvent> BranchTasks;
826 Вызывает BranchTasks.Reserve(NumBranches)
827 Перебор — for (TTask<FTaskEvent>& Task : Branches)
829   Вызывает BranchTasks.Add(Task.GetResult())
831 Вызывает Wait(BranchTasks)
```

<a id="sym-1237548"></a>

## UE::TasksTests::DependenciesPerfTest::__anon8d81a79e3802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 810 · function

```
UE::TasksTests::DependenciesPerfTest::__anon8d81a79e3802
```

Лямбда AST · строки 810–821

```
809 Захват лямбды — []
811 Объявляет — TArray<FTask> Tasks;
812 Вызывает Tasks.Reserve(NumTasks)
813 Цикл — for (uint64 TaskIndex = 0; TaskIndex != NumTasks; ++TaskIndex)
815   Вызывает Tasks.Add(Launch(UE_SOURCE_LOCATION, [] { /*FPlatformProcess::YieldCycles(100000);*/ }))
817 Объявляет — FTaskEvent Joiner{ UE_SOURCE_LOCATION };
818 Вызывает Joiner.AddPrerequisites(Tasks)
819 Вызывает Joiner.Trigger()
820 Возвращает Joiner
```

<a id="sym-1237549"></a>

## UE::TasksTests::DependenciesPerfTest::__anon8d81a79e3802::__anon8d81a79e3902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 815 · function

```
UE::TasksTests::DependenciesPerfTest::__anon8d81a79e3802::__anon8d81a79e3902
```

Лямбда AST · строки 815–815

```
815 Захват лямбды — []
815 Пустое тело функции.
```

<a id="sym-1237550"></a>

## UE::TasksTests::__anon8d81a79e3a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 840 · function

```
UE::TasksTests::__anon8d81a79e3a02
```

Лямбда AST · строки 840–840

```
840 Захват лямбды — []
840 Пустое тело функции.
```

<a id="sym-1237551"></a>

## UE::TasksTests::__anon8d81a79e3b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 842 · function

```
UE::TasksTests::__anon8d81a79e3b02(int32)
```

Лямбда AST · строки 842–845

```
841 Захват лямбды — [Event, DeferredTask]
843 Вызывает Event.Trigger()
844 Вызывает DeferredTask.Wait()
```

<a id="sym-1237552"></a>

## UE::TasksTests::__anon8d81a79e3c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 854 · function

```
UE::TasksTests::__anon8d81a79e3c02
```

Лямбда AST · строки 854–854

```
854 Захват лямбды — []
854 Пустое тело функции.
```

<a id="sym-1237553"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 858 · prototype

```
Prereq. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237554"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 859 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237555"></a>

## UE::TasksTests::__anon8d81a79e3d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 865 · function

```
UE::TasksTests::__anon8d81a79e3d02
```

Лямбда AST · строки 865–865

```
865 Захват лямбды — []
865 Пустое тело функции.
```

<a id="sym-1237556"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 869 · prototype

```
Prereq. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237557"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 870 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237558"></a>

## UE::TasksTests::__anon8d81a79e3e02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 875 · function

```
UE::TasksTests::__anon8d81a79e3e02
```

Лямбда AST · строки 875–875

```
875 Захват лямбды — [&Event]
875 Вызывает Event.Wait()
```

<a id="sym-1237559"></a>

## UE::TasksTests::__anon8d81a79e3f02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 876 · function

```
UE::TasksTests::__anon8d81a79e3f02
```

Лямбда AST · строки 876–876

```
876 Захват лямбды — []
876 Пустое тело функции.
```

<a id="sym-1237560"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 880 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237561"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 881 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237562"></a>

## UE::TasksTests::__anon8d81a79e4002

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 885 · function

```
UE::TasksTests::__anon8d81a79e4002
```

Лямбда AST · строки 885–885

```
885 Захват лямбды — []
885 Пустое тело функции.
```

<a id="sym-1237563"></a>

## UE::TasksTests::__anon8d81a79e4102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 887 · function

```
UE::TasksTests::__anon8d81a79e4102
```

Лямбда AST · строки 887–887

```
887 Захват лямбды — []
887 Пустое тело функции.
```

<a id="sym-1237564"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 889 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237565"></a>

## UE::TasksTests::__anon8d81a79e4202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 893 · function

```
UE::TasksTests::__anon8d81a79e4202
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1237565)

<a id="sym-1237566"></a>

## UE::TasksTests::__anon8d81a79e4302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 893 · function

```
UE::TasksTests::__anon8d81a79e4302
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1237566)

<a id="sym-1237567"></a>

## UE::TasksTests::__anon8d81a79e4402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 894 · function

```
UE::TasksTests::__anon8d81a79e4402
```

Лямбда AST · строки 894–894

```
894 Захват лямбды — []
894 Пустое тело функции.
```

<a id="sym-1237568"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 894 · prototype

```
Launch (UE_SOURCE_LOCATION,[]{},Prereqs). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237569"></a>

## UE::TasksTests::__anon8d81a79e4502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 902 · function

```
UE::TasksTests::__anon8d81a79e4502
```

Лямбда AST · строки 902–902

```
902 Захват лямбды — [&Event]
902 Вызывает Event.Wait()
```

<a id="sym-1237570"></a>

## UE::TasksTests::__anon8d81a79e4602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 904 · function

```
UE::TasksTests::__anon8d81a79e4602
```

Лямбда AST · строки 904–904

```
904 Захват лямбды — []
904 Пустое тело функции.
```

<a id="sym-1237571"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 908 · prototype

```
Prereq1. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237572"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 912 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237573"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 913 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237574"></a>

## UE::TasksTests::__anon8d81a79e4702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 919 · function

```
UE::TasksTests::__anon8d81a79e4702
```

Лямбда AST · строки 919–919

```
919 Захват лямбды — [&Event]
919 Вызывает Event.Wait()
```

<a id="sym-1237575"></a>

## UE::TasksTests::__anon8d81a79e4802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 922 · function

```
UE::TasksTests::__anon8d81a79e4802
```

Лямбда AST · строки 922–922

```
922 Захват лямбды — []
922 Пустое тело функции.
```

<a id="sym-1237576"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 926 · prototype

```
Prereq1. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237577"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 930 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237578"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 931 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237579"></a>

## UE::TasksTests::__anon8d81a79e4902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 938 · function

```
UE::TasksTests::__anon8d81a79e4902
```

Лямбда AST · строки 938–938

```
938 Захват лямбды — []
938 Пустое тело функции.
```

<a id="sym-1237580"></a>

## UE::TasksTests::__anon8d81a79e4a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 942 · function

```
UE::TasksTests::__anon8d81a79e4a02
```

Лямбда AST · строки 942–942

```
942 Захват лямбды — []
942 Пустое тело функции.
```

<a id="sym-1237581"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 943 · prototype

```
Task2. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237582"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 945 · prototype

```
Prereq. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237583"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 946 · prototype

```
Task1. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237584"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 948 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237585"></a>

## UE::TasksTests::__anon8d81a79e4b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 955 · function

```
UE::TasksTests::__anon8d81a79e4b02
```

Лямбда AST · строки 955–955

```
955 Захват лямбды — [&Event]
955 Вызывает Event.Wait()
```

<a id="sym-1237586"></a>

## UE::TasksTests::__anon8d81a79e4c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 957 · function

```
UE::TasksTests::__anon8d81a79e4c02
```

Лямбда AST · строки 957–957

```
957 Захват лямбды — []
957 Пустое тело функции.
```

<a id="sym-1237587"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 961 · prototype

```
Prereq1. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237588"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 965 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237589"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 966 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237590"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 968 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237591"></a>

## UE::TasksTests::__anon8d81a79e4d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 975 · function

```
UE::TasksTests::__anon8d81a79e4d02
```

Лямбда AST · строки 975–975

```
975 Захват лямбды — [&Event]
975 Вызывает Event.Wait()
```

<a id="sym-1237592"></a>

## UE::TasksTests::__anon8d81a79e4e02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 977 · function

```
UE::TasksTests::__anon8d81a79e4e02
```

Лямбда AST · строки 977–977

```
977 Захват лямбды — []
977 Пустое тело функции.
```

<a id="sym-1237593"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 981 · prototype

```
Prereq1. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237594"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 985 · prototype

```
Event. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237595"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 986 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237596"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 988 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237597"></a>

## UE::TasksTests::BlockWorkers

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 995 · function

```
TArray<FTask> UE::TasksTests::BlockWorkers(FTaskEvent & ResumeEvent,uint32 NumWorkers=LowLevelTasks::FScheduler::Get ().GetNumWorkers ())
```

AST · строки 995–1026

```
997 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlockWorkers)
999 Объявляет — TArray<FTask> WorkerBlockers;
1000 Вызывает WorkerBlockers.Reserve(NumWorkers)
1002 Объявляет — std::atomic<uint32> NumWorkersBlocked{ 0 };
1003 Объявляет — UE::FManualResetEvent AllWorkersBlocked;
1005 Цикл — for (int32 Index = 0; Index != NumWorkers; ++Index)
1007   Вызывает WorkerBlockers.Emplace( UE::Tasks::Launch( TEXT("WorkerBlocker"), [&NumWorkersBlocked, &NumWorkers, &ResumeEvent, &AllWorkersBlocked] { if (++NumWorkersBlocked == NumWorkers) { AllWorkersBlocked.Notify(); } TRACE_CPUPROFILER_EVENT_SCOPE(BlockWorkers_Blocked); ResumeEvent.Wait(); } ))
1022 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitingUntilAllWorkersBlocked)
1023 Вызывает check(AllWorkersBlocked.WaitFor(UE::FMonotonicTimeSpan::FromSeconds(1)))
1025 Возвращает WorkerBlockers
```

<a id="sym-1237598"></a>

## UE::TasksTests::BlockWorkers::__anon8d81a79e4f02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1011 · function

```
UE::TasksTests::BlockWorkers::__anon8d81a79e4f02
```

Лямбда AST · строки 1011–1018

```
1010 Захват лямбды — [&NumWorkersBlocked, &NumWorkers, &ResumeEvent, &AllWorkersBlocked]
1012 Если (++NumWorkersBlocked == NumWorkers)
1014   Вызывает AllWorkersBlocked.Notify()
1016 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlockWorkers_Blocked)
1017 Вызывает ResumeEvent.Wait()
```

<a id="sym-1237599"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1029 · function

```
void UE::TasksTests::TwoLevelsDeepRetractionTest()
```

AST · строки 1029–1053

```
1031 Объявляет — FTask P11{ Launch(TEXT("P11"), [] {}) };
1032 Объявляет — FTask P12{ Launch(TEXT("P12"), [] {}) };
1033 Объявляет — FTask P21{ Launch(TEXT("P21"), [] {}, Prerequisites(P11, P12)) };
1034 Объявляет — FTask P22{ Launch(TEXT("P22"), [] {}) };
1035 Объявляет — FTask N11, N12, N21, N22;
1036 Объявляет — FTask Task = Launch(UE_SOURCE_LOCATION, [&N11, &N12, &N21, &N22] { AddNested(N11 = Launch(TEXT("N11"), [&N21, &N22] { AddNested(N21 = Launch(TEXT("N21"), [] {})); AddNested(N22 = Launch(TEXT("N22"), [] {})); } )); AddNested(N12 = Launch(TEXT("N12"), [] {})); }, Prerequisites(P21, P22) );
1050 Вызывает Task.Wait()
1051 Вызывает check(P11.IsCompleted() && P12.IsCompleted() && P21.IsCompleted() && P22.IsCompleted() && N11.IsCompleted() && N12.IsCompleted() && N21.IsCompleted() && N22.IsCompleted())
```

<a id="sym-1237600"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5002

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1031 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5002
```

Лямбда AST · строки 1031–1031

```
1031 Захват лямбды — []
1031 Пустое тело функции.
```

<a id="sym-1237601"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1032 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5102
```

Лямбда AST · строки 1032–1032

```
1032 Захват лямбды — []
1032 Пустое тело функции.
```

<a id="sym-1237602"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1033 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5202
```

Лямбда AST · строки 1033–1033

```
1033 Захват лямбды — []
1033 Пустое тело функции.
```

<a id="sym-1237603"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1034 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5302
```

Лямбда AST · строки 1034–1034

```
1034 Захват лямбды — []
1034 Пустое тело функции.
```

<a id="sym-1237604"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1038 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402
```

Лямбда AST · строки 1038–1047

```
1037 Захват лямбды — [&N11, &N12, &N21, &N22]
1039 Вызывает AddNested(N11 = Launch(TEXT("N11"), [&N21, &N22] { AddNested(N21 = Launch(TEXT("N21"), [] {})); AddNested(N22 = Launch(TEXT("N22"), [] {})); } ))
1046 Вызывает AddNested(N12 = Launch(TEXT("N12"), [] {}))
```

<a id="sym-1237605"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402::__anon8d81a79e5502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1041 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402::__anon8d81a79e5502
```

Лямбда AST · строки 1041–1044

```
1040 Захват лямбды — [&N21, &N22]
1042 Вызывает AddNested(N21 = Launch(TEXT("N21"), [] {}))
1043 Вызывает AddNested(N22 = Launch(TEXT("N22"), [] {}))
```

<a id="sym-1237606"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402::__anon8d81a79e5502::__anon8d81a79e5602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1042 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402::__anon8d81a79e5502::__anon8d81a79e5602
```

Лямбда AST · строки 1042–1042

```
1042 Захват лямбды — []
1042 Пустое тело функции.
```

<a id="sym-1237607"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402::__anon8d81a79e5502::__anon8d81a79e5702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1043 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402::__anon8d81a79e5502::__anon8d81a79e5702
```

Лямбда AST · строки 1043–1043

```
1043 Захват лямбды — []
1043 Пустое тело функции.
```

<a id="sym-1237608"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402::__anon8d81a79e5802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1046 · function

```
UE::TasksTests::TwoLevelsDeepRetractionTest::__anon8d81a79e5402::__anon8d81a79e5802
```

Лямбда AST · строки 1046–1046

```
1046 Захват лямбды — []
1046 Пустое тело функции.
```

<a id="sym-1237609"></a>

## UE::TasksTests::__anon8d81a79e5902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1064 · function

```
UE::TasksTests::__anon8d81a79e5902
```

Лямбда AST · строки 1064–1064

```
1064 Захват лямбды — [&bDone]
1064 Записывает в bDone значение true
```

<a id="sym-1237610"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1064 · prototype

```
Launch (UE_SOURCE_LOCATION,[& bDone]{}). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237611"></a>

## UE::TasksTests::check

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1065 · prototype

```
UE::TasksTests::check(bDone)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 984](symbols-1237.md#sym-1236943) · [строка 209](symbols-1238.md#sym-1237451) · [строка 336](symbols-1238.md#sym-1237475) · [строка 357](symbols-1238.md#sym-1237477)

<a id="sym-1237612"></a>

## UE::TasksTests::__anon8d81a79e5a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1073 · function

```
UE::TasksTests::__anon8d81a79e5a02
```

Лямбда AST · строки 1073–1077

```
1072 Захват лямбды — [&bPrerequisiteDone, &bTaskDone]
1074 Вызывает check(!bPrerequisiteDone)
1075 Вызывает check(!bTaskDone)
1076 Записывает в bPrerequisiteDone значение true
```

<a id="sym-1237613"></a>

## UE::TasksTests::__anon8d81a79e5b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1081 · function

```
UE::TasksTests::__anon8d81a79e5b02
```

Лямбда AST · строки 1081–1085

```
1080 Захват лямбды — [&bPrerequisiteDone, &bTaskDone]
1082 Вызывает check(bPrerequisiteDone)
1083 Вызывает check(!bTaskDone)
1084 Записывает в bTaskDone значение true
```

<a id="sym-1237614"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1087 · prototype

```
Launch (UE_SOURCE_LOCATION,[& bPrerequisiteDone,& bTaskDone]{},Prerequisite). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237615"></a>

## UE::TasksTests::check

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1088 · prototype

```
UE::TasksTests::check(bPrerequisiteDone)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 984](symbols-1237.md#sym-1236943) · [строка 209](symbols-1238.md#sym-1237451) · [строка 336](symbols-1238.md#sym-1237475) · [строка 357](symbols-1238.md#sym-1237477)

<a id="sym-1237616"></a>

## UE::TasksTests::check

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1089 · prototype

```
UE::TasksTests::check(bTaskDone)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 984](symbols-1237.md#sym-1236943) · [строка 209](symbols-1238.md#sym-1237451) · [строка 336](symbols-1238.md#sym-1237475) · [строка 357](symbols-1238.md#sym-1237477)

<a id="sym-1237617"></a>

## UE::TasksTests::__anon8d81a79e5c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1098 · function

```
UE::TasksTests::__anon8d81a79e5c02
```

Лямбда AST · строки 1098–1113

```
1097 Захват лямбды — [&bParentDone, &bNestedDone, &NestedTask]
1099 Вызывает check(!bParentDone)
1100 Вызывает check(!bNestedDone)
1101 Записывает в NestedTask значение Launch(UE_SOURCE_LOCATION, [&bParentDone, &bNestedDone] { check(bParentDone); // due to single-threaded execution (cos all workers are blocked), nested task can't be executed // until the parent is check(!bNestedDone); bNestedDone = true; } )
1110 Вызывает AddNested(NestedTask)
1111 Вызывает check(!bNestedDone)
1112 Записывает в bParentDone значение true
```

<a id="sym-1237618"></a>

## UE::TasksTests::__anon8d81a79e5c02::__anon8d81a79e5d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1103 · function

```
UE::TasksTests::__anon8d81a79e5c02::__anon8d81a79e5d02
```

Лямбда AST · строки 1103–1108

```
1102 Захват лямбды — [&bParentDone, &bNestedDone]
1104 Вызывает check(bParentDone)
1106 Вызывает check(!bNestedDone)
1107 Записывает в bNestedDone значение true
```

<a id="sym-1237619"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1114 · prototype

```
Launch (UE_SOURCE_LOCATION,[& bParentDone,& bNestedDone,& NestedTask]{}). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237620"></a>

## UE::TasksTests::check

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1115 · prototype

```
UE::TasksTests::check(bParentDone)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 984](symbols-1237.md#sym-1236943) · [строка 209](symbols-1238.md#sym-1237451) · [строка 336](symbols-1238.md#sym-1237475) · [строка 357](symbols-1238.md#sym-1237477)

<a id="sym-1237621"></a>

## UE::TasksTests::check

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1116 · prototype

```
UE::TasksTests::check(bNestedDone)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 984](symbols-1237.md#sym-1236943) · [строка 209](symbols-1238.md#sym-1237451) · [строка 336](symbols-1238.md#sym-1237475) · [строка 357](symbols-1238.md#sym-1237477)

<a id="sym-1237622"></a>

## UE::TasksTests::TwoLevelsDeepRetractionTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1120 · prototype

```
UE::TasksTests::TwoLevelsDeepRetractionTest()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1158](symbols-1238.md#sym-1237631)

<a id="sym-1237623"></a>

## UE::TasksTests::__anon8d81a79e5e02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1124 · function

```
UE::TasksTests::__anon8d81a79e5e02
```

Лямбда AST · строки 1124–1124

```
1124 Захват лямбды — []
1124 Пустое тело функции.
```

<a id="sym-1237624"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1125 · prototype

```
PipedTask. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237625"></a>

## UE::TasksTests::__anon8d81a79e5f02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1130 · function

```
UE::TasksTests::__anon8d81a79e5f02
```

Лямбда AST · строки 1130–1130

```
1130 Захват лямбды — []
1130 Пустое тело функции.
```

<a id="sym-1237626"></a>

## UE::TasksTests::__anon8d81a79e6002

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1131 · function

```
UE::TasksTests::__anon8d81a79e6002
```

Лямбда AST · строки 1131–1131

```
1131 Захват лямбды — []
1131 Пустое тело функции.
```

<a id="sym-1237627"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1132 · prototype

```
PipedTask2. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237628"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1133 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237629"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1149 · prototype

```
ResumeEvent. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237630"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1150 · prototype

```
UE::TasksTests::Wait(WorkerBlockers)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237631"></a>

## UE::TasksTests::DeepRetractionStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1154 · function

```
void UE::TasksTests::DeepRetractionStressTest()
```

AST · строки 1154–1160

```
1156 Цикл — for (uint32 i = 0; i != Num; ++i)
1158   Вызывает TwoLevelsDeepRetractionTest()
```

<a id="sym-1237632"></a>

## UE::TasksTests::NestedTasksStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1168 · function

```
void UE::TasksTests::NestedTasksStressTest()
```

AST · строки 1168–1182

```
1170 Цикл — for (uint64 i = 0; i != Num; ++i)
1172   Объявляет — FTask Nested;
1173   Объявляет — FTask Parent = Launch(TEXT("Parent"), [&Nested] { AddNested(Nested = Launch(TEXT("Nested"), [] {})); } );
1179   Вызывает Parent.Wait()
1180   Вызывает check(Nested.IsCompleted() && Parent.IsCompleted())
```

<a id="sym-1237633"></a>

## UE::TasksTests::NestedTasksStressTest::__anon8d81a79e6102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1175 · function

```
UE::TasksTests::NestedTasksStressTest::__anon8d81a79e6102
```

Лямбда AST · строки 1175–1177

```
1174 Захват лямбды — [&Nested]
1176 Вызывает AddNested(Nested = Launch(TEXT("Nested"), [] {}))
```

<a id="sym-1237634"></a>

## UE::TasksTests::NestedTasksStressTest::__anon8d81a79e6102::__anon8d81a79e6202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1176 · function

```
UE::TasksTests::NestedTasksStressTest::__anon8d81a79e6102::__anon8d81a79e6202
```

Лямбда AST · строки 1176–1176

```
1176 Захват лямбды — []
1176 Пустое тело функции.
```

<a id="sym-1237635"></a>

## UE::TasksTests::TestPerfBasic

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1190 · function

```
void UE::TasksTests::TestPerfBasic()
```

AST · строки 1190–1201

```
1192 Объявляет — TArray<FTask> Tasks;
1193 Вызывает Tasks.Reserve(NumTasks)
1195 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
1197   Вызывает Tasks.Emplace(Launch(UE_SOURCE_LOCATION, [] {}))
1200 Вызывает Wait(Tasks)
```

<a id="sym-1237636"></a>

## UE::TasksTests::TestPerfBasic::__anon8d81a79e6302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1197 · function

```
UE::TasksTests::TestPerfBasic::__anon8d81a79e6302
```

Лямбда AST · строки 1197–1197

```
1197 Захват лямбды — []
1197 Пустое тело функции.
```

<a id="sym-1237637"></a>

## UE::TasksTests::TestPerfBatch

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1204 · function

```
void UE::TasksTests::TestPerfBatch()
```

AST · строки 1204–1229

```
1206 Операция — static_assert(NumTasks % BatchSize == 0, "`NumTasks` must be divisible by `BatchSize`");
1207 Объявляет — constexpr int32 NumBatches = NumTasks / BatchSize;
1209 Объявляет — TArray<FTask> Batches;
1210 Вызывает Batches.Reserve(NumBatches)
1211 Объявляет — TArray<FTask> Tasks;
1212 Вызывает Tasks.AddDefaulted(NumTasks)
1214 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
1216   Вызывает Batches.Add(Launch(UE_SOURCE_LOCATION, [&Tasks, BatchIndex] { for (int32 TaskIndex = 0; TaskIndex < BatchSize; ++TaskIndex) { Tasks[BatchIndex * BatchSize + TaskIndex] = Launch(UE_SOURCE_LOCATION, [] {}); } } ))
1227 Вызывает Wait(Batches)
1228 Вызывает Wait(Tasks)
```

<a id="sym-1237638"></a>

## UE::TasksTests::TestPerfBatch::__anon8d81a79e6402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1218 · function

```
UE::TasksTests::TestPerfBatch::__anon8d81a79e6402
```

Лямбда AST · строки 1218–1223

```
1217 Захват лямбды — [&Tasks, BatchIndex]
1219 Цикл — for (int32 TaskIndex = 0; TaskIndex < BatchSize; ++TaskIndex)
1221   Записывает в Tasks[BatchIndex * BatchSize + TaskIndex] значение Launch(UE_SOURCE_LOCATION, [] {})
```

<a id="sym-1237639"></a>

## UE::TasksTests::TestPerfBatch::__anon8d81a79e6402::__anon8d81a79e6502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1221 · function

```
UE::TasksTests::TestPerfBatch::__anon8d81a79e6402::__anon8d81a79e6502
```

Лямбда AST · строки 1221–1221

```
1221 Захват лямбды — []
1221 Пустое тело функции.
```

<a id="sym-1237640"></a>

## UE::TasksTests::TestPerfBatchOptimised

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1232 · function

```
void UE::TasksTests::TestPerfBatchOptimised()
```

AST · строки 1232–1258

```
1234 Операция — static_assert(NumTasks % BatchSize == 0, "`NumTasks` must be divisible by `BatchSize`");
1235 Объявляет — constexpr int32 NumBatches = NumTasks / BatchSize;
1237 Объявляет — FTaskEvent SpawnSignal{ UE_SOURCE_LOCATION };
1238 Объявляет — TArray<FTask> AllDone;
1240 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
1242   Вызывает AllDone.Add(Launch(UE_SOURCE_LOCATION, [] { FTaskEvent RunSignal{ UE_SOURCE_LOCATION }; for (int32 TaskIndex = 0; TaskIndex < BatchSize; ++TaskIndex) { //AddNested(Launch(UE_SOURCE_LOCATION, [] {}, RunSignal)); } RunSignal.Trigger(); }, SpawnSignal ))
1256 Вызывает SpawnSignal.Trigger()
1257 Вызывает Wait(AllDone)
```

<a id="sym-1237641"></a>

## UE::TasksTests::TestPerfBatchOptimised::__anon8d81a79e6602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1244 · function

```
UE::TasksTests::TestPerfBatchOptimised::__anon8d81a79e6602
```

Лямбда AST · строки 1244–1251

```
1243 Захват лямбды — []
1245 Объявляет — FTaskEvent RunSignal{ UE_SOURCE_LOCATION };
1246 Цикл — for (int32 TaskIndex = 0; TaskIndex < BatchSize; ++TaskIndex)
1250 Вызывает RunSignal.Trigger()
```

<a id="sym-1237642"></a>

## UE::TasksTests::TestLatency

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1261 · function

```
void UE::TasksTests::TestLatency()
```

AST · строки 1261–1267

```
1263 Цикл — for (uint32 TaskIndex = 0; TaskIndex != NumTasks; ++TaskIndex)
1265   Вызывает Launch(UE_SOURCE_LOCATION, [] {}).Wait()
```

<a id="sym-1237643"></a>

## UE::TasksTests::TestLatency::__anon8d81a79e6702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1265 · function

```
UE::TasksTests::TestLatency::__anon8d81a79e6702
```

Лямбда AST · строки 1265–1265

```
1265 Захват лямбды — []
1265 Пустое тело функции.
```

<a id="sym-1237644"></a>

## UE::TasksTests::TestFGraphEventPerf

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1270 · function

```
void UE::TasksTests::TestFGraphEventPerf()
```

AST · строки 1270–1291

```
1272 Объявляет — FTaskEvent Prereq{ UE_SOURCE_LOCATION };
1273 Объявляет — std::atomic<uint32> CompletedTasks{ 0 };
1275 Объявляет — TArray<FTask> Tasks;
1276 Цикл — for (int i = 0; i != NumTasks; ++i)
1278   Вызывает Tasks.Add(Launch(UE_SOURCE_LOCATION, [&Prereq, &CompletedTasks]() { Prereq.Wait(); ++CompletedTasks; } ))
1287 Вызывает Prereq.Trigger()
1288 Вызывает Wait(Tasks)
1290 Вызывает check(CompletedTasks == NumTasks)
```

<a id="sym-1237645"></a>

## UE::TasksTests::TestFGraphEventPerf::__anon8d81a79e6802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1280 · function

```
UE::TasksTests::TestFGraphEventPerf::__anon8d81a79e6802()
```

Лямбда AST · строки 1280–1283

```
1279 Захват лямбды — [&Prereq, &CompletedTasks]
1281 Вызывает Prereq.Wait()
1282 Операция — ++CompletedTasks
```

<a id="sym-1237646"></a>

## UE::TasksTests::TestSpawning

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1294 · function

```
void UE::TasksTests::TestSpawning()
```

AST · строки 1294–1320

```
1297 Объявляет — TArray<FTask> Tasks;
1298 Вызывает Tasks.Reserve(NumTasks)
1300 Цикл — for (uint32 TaskNo = 0; TaskNo != NumTasks; ++TaskNo)
1302   Вызывает Tasks.Add(Launch(UE_SOURCE_LOCATION, [] {}))
1308 Вызывает Wait(Tasks)
1311 Объявляет — double StartTime = FPlatformTime::Seconds();
1312 Цикл — for (uint32 TaskNo = 0; TaskNo != NumTasks; ++TaskNo)
1314   Вызывает Launch(UE_SOURCE_LOCATION, [] {})
```

<a id="sym-1237647"></a>

## UE::TasksTests::TestSpawning::__anon8d81a79e6902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1302 · function

```
UE::TasksTests::TestSpawning::__anon8d81a79e6902
```

Лямбда AST · строки 1302–1302

```
1302 Захват лямбды — []
1302 Пустое тело функции.
```

<a id="sym-1237648"></a>

## UE::TasksTests::TestSpawning::__anon8d81a79e6a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1314 · function

```
UE::TasksTests::TestSpawning::__anon8d81a79e6a02
```

Лямбда AST · строки 1314–1314

```
1314 Захват лямбды — []
1314 Пустое тело функции.
```

<a id="sym-1237649"></a>

## UE::TasksTests::TestBatchSpawning

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1323 · function

```
void UE::TasksTests::TestBatchSpawning()
```

AST · строки 1323–1341

```
1326 Объявляет — FTaskEvent Prereq{ UE_SOURCE_LOCATION };
1327 Объявляет — TArray<FTask> Tasks;
1328 Вызывает Tasks.Reserve(NumTasks)
1329 Цикл — for (uint32 TaskNo = 0; TaskNo != NumTasks; ++TaskNo)
1331   Вызывает Tasks.Add(Launch(UE_SOURCE_LOCATION, [] {}, Prereq))
1335 Вызывает Prereq.Trigger()
1340 Вызывает Wait(Tasks)
```

<a id="sym-1237650"></a>

## UE::TasksTests::TestBatchSpawning::__anon8d81a79e6b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1331 · function

```
UE::TasksTests::TestBatchSpawning::__anon8d81a79e6b02
```

Лямбда AST · строки 1331–1331

```
1331 Захват лямбды — []
1331 Пустое тело функции.
```

<a id="sym-1237651"></a>

## UE::TasksTests::TestWorkStealing

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1344 · function

```
void UE::TasksTests::TestWorkStealing()
```

AST · строки 1344–1369

```
1346 Объявляет — TArray<FTask> Batches;
1347 Вызывает Batches.Reserve(NumBatches)
1349 Объявляет — TArray<FTask> Tasks[NumBatches];
1350 Цикл — for (int32 BatchIndex = 0; BatchIndex != NumBatches; ++BatchIndex)
1352   Вызывает Tasks[BatchIndex].Reserve(NumTasksPerBatch)
1353   Вызывает Batches.Add(Launch(UE_SOURCE_LOCATION, [&Tasks, BatchIndex]() { for (int32 TaskIndex = 0; TaskIndex < NumTasksPerBatch; ++TaskIndex) { Tasks[BatchIndex].Add(Launch(UE_SOURCE_LOCATION, [] {})); } } ))
1364 Вызывает Wait(Batches)
1365 Цикл — for (int32 BatchIndex = 0; BatchIndex != NumBatches; ++BatchIndex)
1367   Вызывает Wait(Tasks[BatchIndex])
```

<a id="sym-1237652"></a>

## UE::TasksTests::TestWorkStealing::__anon8d81a79e6c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1355 · function

```
UE::TasksTests::TestWorkStealing::__anon8d81a79e6c02()
```

Лямбда AST · строки 1355–1360

```
1354 Захват лямбды — [&Tasks, BatchIndex]
1356 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasksPerBatch; ++TaskIndex)
1358   Вызывает Tasks[BatchIndex].Add(Launch(UE_SOURCE_LOCATION, [] {}))
```

<a id="sym-1237653"></a>

## UE::TasksTests::TestWorkStealing::__anon8d81a79e6c02::__anon8d81a79e6d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1358 · function

```
UE::TasksTests::TestWorkStealing::__anon8d81a79e6c02::__anon8d81a79e6d02
```

Лямбда AST · строки 1358–1358

```
1358 Захват лямбды — []
1358 Пустое тело функции.
```

<a id="sym-1237654"></a>

## UE::TasksTests::TRACE_CPUPROFILER_EVENT_SCOPE

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1373 · prototype

```
UE::TasksTests::TRACE_CPUPROFILER_EVENT_SCOPE(TaskGraphTests_PerfTest)
```

[Одноимённые определения макроса](macros.md#macro-1876)

Употребления имени в той же области · [строка 997](symbols-1238.md#sym-1237597) · [строка 1745](symbols-1238.md#sym-1237697)

<a id="sym-1237655"></a>

## UE::TasksTests::__anon8d81a79e6e02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1416 · function

```
UE::TasksTests::__anon8d81a79e6e02
```

Лямбда AST · строки 1416–1416

```
1416 Захват лямбды — []
1416 Пустое тело функции.
```

<a id="sym-1237656"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1416 · prototype

```
Launch (UE_SOURCE_LOCATION,[]{},CVar.GetTaskPriority (),CVar.GetExtendedTaskPriority ()). UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237657"></a>

## UE::TasksTests::__anon8d81a79e6f02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1429 · function

```
UE::TasksTests::__anon8d81a79e6f02
```

Лямбда AST · строки 1429–1429

```
1429 Захват лямбды — []
1429 Пустое тело функции.
```

<a id="sym-1237658"></a>

## UE::TasksTests::__anon8d81a79e7002

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1430 · function

```
UE::TasksTests::__anon8d81a79e7002
```

Лямбда AST · строки 1430–1430

```
1430 Захват лямбды — []
1430 Пустое тело функции.
```

<a id="sym-1237659"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1432 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237660"></a>

## UE::TasksTests::FCopyOnly::FCopyOnly

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1451 · prototype

```
UE::TasksTests::FCopyOnly::FCopyOnly()
```

Явное объявление · строки 1451–1451

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237661"></a>

## UE::TasksTests::FCopyOnly::FCopyOnly

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1452 · prototype

```
UE::TasksTests::FCopyOnly::FCopyOnly(const FCopyOnly &)
```

Явное объявление · строки 1452–1452

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237662"></a>

## UE::TasksTests::FCopyOnly::operator =

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1453 · prototype

```
FCopyOnly & UE::TasksTests::FCopyOnly::operator =(const FCopyOnly &)
```

Явное объявление · строки 1453–1453

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1237663"></a>

## UE::TasksTests::FNonMovable::UE_NONCOPYABLE

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1462 · prototype

```
UE::TasksTests::FNonMovable::UE_NONCOPYABLE(FNonMovable)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1237664"></a>

## UE::TasksTests::FNonMovable::FNonMovable

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1463 · prototype

```
UE::TasksTests::FNonMovable::FNonMovable()
```

Явное объявление · строки 1463–1463

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237665"></a>

## UE::TasksTests::FDummy::FDummy

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1475 · function

```
UE::TasksTests::FDummy::FDummy(int InInt,const FString & InStr)
```

AST · строки 1475–1478

```
1476 Инициализирует — : Int(InInt) , Str(InStr)
1478 Пустое тело функции.
```

<a id="sym-1237666"></a>

## UE::TasksTests::__anon8d81a79e7102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1495 · function

```
UE::TasksTests::__anon8d81a79e7102
```

Лямбда AST · строки 1495–1498

```
1494 Захват лямбды — [&CancellationToken, BlockExecution]
1496 Вызывает BlockExecution.Wait()
1497 Вызывает verify(CancellationToken.IsCanceled())
```

<a id="sym-1237667"></a>

## UE::TasksTests::__anon8d81a79e7202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1502 · function

```
UE::TasksTests::__anon8d81a79e7202
```

Лямбда AST · строки 1502–1502

```
1502 Захват лямбды — [&CancellationToken]
1502 Пустое тело функции.
```

<a id="sym-1237668"></a>

## UE::TasksTests::Cancel

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1504 · prototype

```
CancellationToken. UE::TasksTests::Cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237669"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1505 · prototype

```
BlockExecution. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237670"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1507 · prototype

```
UE::TasksTests::Wait(TArray{ Task1, Task2 })
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237671"></a>

## UE::TasksTests::__anon8d81a79e7302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1518 · function

```
UE::TasksTests::__anon8d81a79e7302
```

Лямбда AST · строки 1518–1518

```
1518 Захват лямбды — []
1518 Пустое тело функции.
```

<a id="sym-1237672"></a>

## UE::TasksTests::__anon8d81a79e7402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1519 · function

```
UE::TasksTests::__anon8d81a79e7402
```

Лямбда AST · строки 1519–1519

```
1519 Захват лямбды — []
1519 Пустое тело функции.
```

<a id="sym-1237673"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1524 · prototype

```
Blocker. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237674"></a>

## UE::TasksTests::WaitAny

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1526 · prototype

```
verify (!=INDEX_NONE) UE::TasksTests::WaitAny(Tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237675"></a>

## UE::TasksTests::__anon8d81a79e7502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1534 · function

```
UE::TasksTests::__anon8d81a79e7502
```

Лямбда AST · строки 1534–1534

```
1534 Захват лямбды — []
1534 Пустое тело функции.
```

<a id="sym-1237676"></a>

## UE::TasksTests::__anon8d81a79e7602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1535 · function

```
UE::TasksTests::__anon8d81a79e7602
```

Лямбда AST · строки 1535–1535

```
1535 Захват лямбды — []
1535 Пустое тело функции.
```

<a id="sym-1237677"></a>

## UE::TasksTests::WaitAny

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1538 · prototype

```
verify (==0) UE::TasksTests::WaitAny(Tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237678"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1540 · prototype

```
Blocker. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237679"></a>

## UE::TasksTests::__anon8d81a79e7702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1551 · function

```
UE::TasksTests::__anon8d81a79e7702
```

Лямбда AST · строки 1551–1551

```
1551 Захват лямбды — []
1551 Пустое тело функции.
```

<a id="sym-1237680"></a>

## UE::TasksTests::__anon8d81a79e7802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1552 · function

```
UE::TasksTests::__anon8d81a79e7802
```

Лямбда AST · строки 1552–1552

```
1552 Захват лямбды — []
1552 Пустое тело функции.
```

<a id="sym-1237681"></a>

## UE::TasksTests::Any

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1555 · prototype

```
verify (!.Wait (FTimespan::FromMilliseconds (0.1))) UE::TasksTests::Any(Tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237682"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1557 · prototype

```
Blocker. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237683"></a>

## UE::TasksTests::Any

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1559 · prototype

```
UE::TasksTests::Any(Tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237684"></a>

## UE::TasksTests::__anon8d81a79e7902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1567 · function

```
UE::TasksTests::__anon8d81a79e7902
```

Лямбда AST · строки 1567–1567

```
1567 Захват лямбды — []
1567 Пустое тело функции.
```

<a id="sym-1237685"></a>

## UE::TasksTests::__anon8d81a79e7a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1568 · function

```
UE::TasksTests::__anon8d81a79e7a02
```

Лямбда AST · строки 1568–1568

```
1568 Захват лямбды — []
1568 Пустое тело функции.
```

<a id="sym-1237686"></a>

## UE::TasksTests::Any

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1571 · prototype

```
UE::TasksTests::Any(Tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237687"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1573 · prototype

```
Blocker. UE::TasksTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237688"></a>

## UE::TasksTests::TaskConcurrencyLimiterStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1582 · function

```
void UE::TasksTests::TaskConcurrencyLimiterStressTest()
```

AST · строки 1582–1643

```
1584 Операция — static_assert(NumItems % NumPushingTasks == 0);
1586 Объявляет — std::atomic<uint32> CurrentConcurrency = 0;
1587 Объявляет — std::atomic<uint32> ActualMaxConcurrency = 0;
1588 Объявляет — std::atomic<uint32> NumProcessed = 0;
1590 Объявляет — std::atomic<bool> Slots[MaxConcurrency] = {};
1592 Объявляет — TArray<FTask> PushingTasks;
1593 Вызывает PushingTasks.Reserve(NumPushingTasks)
1595 Объявляет — FTaskConcurrencyLimiter TaskConcurrencyLimiter(MaxConcurrency);
1597 Цикл — for (uint32 i = 0; i != NumPushingTasks; ++i)
1599   Вызывает PushingTasks.Add(Launch(UE_SOURCE_LOCATION, [&TaskConcurrencyLimiter, &CurrentConcurrency, &ActualMaxConcurrency, &Slots, &NumProcessed] { TRACE_CPUPROFILER_EVENT_SCOPE(PushTasks); for (uint32 i = 0; i < NumItems / NumPushingTasks; ++i) { TaskConcurrencyLimiter.Push(UE_SOURCE_LOCATION, [&CurrentConcurrency, &ActualMaxConcurrency, &Slots, &NumProcessed](uint32 Slot) { TRACE_CPUPROFILER_EVENT_SCOPE(Task); check(Slot < MaxConcurrency); check(!Slots[Slot].load(std::memory_order_relaxed)); Slots[Slot].store(true, std::memory_order_relaxed); uint32 CurrentConcurrencyLocal = CurrentConcurrency.fetch_add(1, std::memory_order_relaxed) + 1; check(CurrentConcurrencyLocal <= MaxConcurrency); uint32 ActualMaxConcurrencyLocal = ActualMaxConcurrency.load(std::memory_order_relaxed); while (ActualMaxConcurrencyLocal < CurrentConcurrencyLocal && !ActualMaxConcurrency.compare_exchange_weak(ActualMaxConcurrencyLocal, CurrentConcurrencyLocal, std::memory_order_relaxed, std::memory_order_relaxed)) { check(ActualMaxConcurrencyLocal <= MaxConcurrency); } FPlatformProcess::YieldCycles(10000); CurrentConcurrencyLocal = CurrentConcurrency.fetch_sub(1, std::memory_order_relaxed) - 1; check(CurrentConcurrencyLocal >= 0); Slots[Slot].store(false, std::memory_order_relaxed); NumProcessed.fetch_add(1, std::memory_order_release); } ); } } ))
1637 Вызывает Wait(PushingTasks)
1638 Вызывает TaskConcurrencyLimiter.Wait()
1639 Вызывает check(NumProcessed.load(std::memory_order_acquire) == NumItems)
```

<a id="sym-1237689"></a>

## UE::TasksTests::TaskConcurrencyLimiterStressTest::__anon8d81a79e7b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1601 · function

```
UE::TasksTests::TaskConcurrencyLimiterStressTest::__anon8d81a79e7b02
```

Лямбда AST · строки 1601–1633

```
1600 Захват лямбды — [&TaskConcurrencyLimiter, &CurrentConcurrency, &ActualMaxConcurrency, &Slots, &NumProcessed]
1602 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PushTasks)
1603 Цикл — for (uint32 i = 0; i < NumItems / NumPushingTasks; ++i)
1605   Вызывает TaskConcurrencyLimiter.Push(UE_SOURCE_LOCATION, [&CurrentConcurrency, &ActualMaxConcurrency, &Slots, &NumProcessed](uint32 Slot) { TRACE_CPUPROFILER_EVENT_SCOPE(Task); check(Slot < MaxConcurrency); check(!Slots[Slot].load(std::memory_order_relaxed)); Slots[Slot].store(true, std::memory_order_relaxed); uint32 CurrentConcurrencyLocal = CurrentConcurrency.fetch_add(1, std::memory_order_relaxed) + 1; check(CurrentConcurrencyLocal <= MaxConcurrency); uint32 ActualMaxConcurrencyLocal = ActualMaxConcurrency.load(std::memory_order_relaxed); while (ActualMaxConcurrencyLocal < CurrentConcurrencyLocal && !ActualMaxConcurrency.compare_exchange_weak(ActualMaxConcurrencyLocal, CurrentConcurrencyLocal, std::memory_order_relaxed, std::memory_order_relaxed)) { check(ActualMaxConcurrencyLocal <= MaxConcurrency); } FPlatformProcess::YieldCycles(10000); CurrentConcurrencyLocal = CurrentConcurrency.fetch_sub(1, std::memory_order_relaxed) - 1; check(CurrentConcurrencyLocal >= 0); Slots[Slot].store(false, std::memory_order_relaxed); NumProcessed.fetch_add(1, std::memory_order_release); } )
```

<a id="sym-1237690"></a>

## UE::TasksTests::TaskConcurrencyLimiterStressTest::__anon8d81a79e7b02::__anon8d81a79e7c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1607 · function

```
UE::TasksTests::TaskConcurrencyLimiterStressTest::__anon8d81a79e7b02::__anon8d81a79e7c02(uint32 Slot)
```

Лямбда AST · строки 1607–1630

```
1606 Захват лямбды — [&CurrentConcurrency, &ActualMaxConcurrency, &Slots, &NumProcessed]
1608 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Task)
1609 Вызывает check(Slot < MaxConcurrency)
1610 Вызывает check(!Slots[Slot].load(std::memory_order_relaxed))
1611 Вызывает Slots[Slot].store(true, std::memory_order_relaxed)
1613 Объявляет — uint32 CurrentConcurrencyLocal = CurrentConcurrency.fetch_add(1, std::memory_order_relaxed) + 1;
1614 Вызывает check(CurrentConcurrencyLocal <= MaxConcurrency)
1615 Объявляет — uint32 ActualMaxConcurrencyLocal = ActualMaxConcurrency.load(std::memory_order_relaxed);
1616 Цикл с условием — while (ActualMaxConcurrencyLocal < CurrentConcurrencyLocal && !ActualMaxConcurrency.compare_exchange_weak(ActualMaxConcurrencyLocal, CurrentConcurrencyLocal, std::memory_order_relaxed, std::memory_order_relaxed))
1619   Вызывает check(ActualMaxConcurrencyLocal <= MaxConcurrency)
1622 Вызывает FPlatformProcess::YieldCycles(10000)
1624 Записывает в CurrentConcurrencyLocal значение CurrentConcurrency.fetch_sub(1, std::memory_order_relaxed) - 1
1625 Вызывает check(CurrentConcurrencyLocal >= 0)
1627 Вызывает Slots[Slot].store(false, std::memory_order_relaxed)
1629 Вызывает NumProcessed.fetch_add(1, std::memory_order_release)
```

<a id="sym-1237691"></a>

## UE::TasksTests::TaskConcurrencyLimiter_WaitingStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1651 · function

```
void UE::TasksTests::TaskConcurrencyLimiter_WaitingStressTest()
```

AST · строки 1651–1683

```
1653 Цикл — for (uint32 RepeatIndex = 0; RepeatIndex < RepeatCount; ++RepeatIndex)
1655   Объявляет — FTaskConcurrencyLimiter TaskConcurrencyLimiter{ 1 };
1656   Объявляет — FEventRef Blocker;
1657   Объявляет — std::atomic<bool> bDone{ false };
1658   Вызывает TaskConcurrencyLimiter.Push(UE_SOURCE_LOCATION, [&Blocker, &bDone](uint32) { TRACE_CPUPROFILER_EVENT_SCOPE(Blocked); Blocker->Wait(); bDone.store(true, std::memory_order_relaxed); } )
1666   Объявляет — const uint32 NumWaitingTasks = 10;
1667   Объявляет — TArray<FTask> WaitingTasks;
1668   Вызывает WaitingTasks.Reserve(NumWaitingTasks)
1669   Цикл — for (uint32 WaitIndex = 0; WaitIndex < NumWaitingTasks; ++WaitIndex)
1671     Вызывает WaitingTasks.Add(Launch(UE_SOURCE_LOCATION, [&TaskConcurrencyLimiter, &bDone] { TRACE_CPUPROFILER_EVENT_SCOPE(Waiting); TaskConcurrencyLimiter.Wait(); check(bDone.load(std::memory_order_relaxed)); } ))
1680   Вызывает Blocker->Trigger()
1681   Вызывает Wait(WaitingTasks)
```

<a id="sym-1237692"></a>

## UE::TasksTests::TaskConcurrencyLimiter_WaitingStressTest::__anon8d81a79e7d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1660 · function

```
UE::TasksTests::TaskConcurrencyLimiter_WaitingStressTest::__anon8d81a79e7d02(uint32)
```

Лямбда AST · строки 1660–1664

```
1659 Захват лямбды — [&Blocker, &bDone]
1661 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Blocked)
1662 Вызывает Blocker->Wait()
1663 Вызывает bDone.store(true, std::memory_order_relaxed)
```

<a id="sym-1237693"></a>

## UE::TasksTests::TaskConcurrencyLimiter_WaitingStressTest::__anon8d81a79e7e02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1673 · function

```
UE::TasksTests::TaskConcurrencyLimiter_WaitingStressTest::__anon8d81a79e7e02
```

Лямбда AST · строки 1673–1677

```
1672 Захват лямбды — [&TaskConcurrencyLimiter, &bDone]
1674 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Waiting)
1675 Вызывает TaskConcurrencyLimiter.Wait()
1676 Вызывает check(bDone.load(std::memory_order_relaxed))
```

<a id="sym-1237694"></a>

## UE::TasksTests::TaskConcurrencyLimiter_WaitingRetractionStressTest

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1691 · function

```
void UE::TasksTests::TaskConcurrencyLimiter_WaitingRetractionStressTest()
```

AST · строки 1691–1736

```
1693 Цикл — for (uint32 RepeatIndex = 0; RepeatIndex < RepeatCount; ++RepeatIndex)
1696   Объявляет — const uint32 NumWaitingTasks = LowLevelTasks::FScheduler::Get().GetMaxNumWorkers() * 2;
1697   Объявляет — TArray<FEventRef> Blockers;
1698   Объявляет — TArray<FTask> WaitingTasks;
1699   Вызывает Blockers.SetNum(NumWaitingTasks)
1700   Вызывает WaitingTasks.Reserve(NumWaitingTasks)
1702   Объявляет — std::atomic<int32> WaitCount = 0;
1703   Цикл — for (uint32 WaitIndex = 0; WaitIndex < NumWaitingTasks; ++WaitIndex)
1705     Вызывает WaitingTasks.Add(Launch(UE_SOURCE_LOCATION, [&Blockers, WaitIndex, &WaitCount] { TRACE_CPUPROFILER_EVENT_SCOPE(Waiting); WaitCount.fetch_add(1, std::memory_order_relaxed); Blockers[WaitIndex]->Wait(); }))
1715   Цикл с условием — while (WaitCount.load(std::memory_order_relaxed) < (int32)LowLevelTasks::FScheduler::Get().GetNumWorkers())
1717     Вызывает FPlatformProcess::Sleep(0.0f)
1720   Объявляет — FTaskConcurrencyLimiter TaskConcurrencyLimiter{ 1 };
1721   Цикл — for (uint32 WaitIndex = 0; WaitIndex < NumWaitingTasks; ++WaitIndex)
1723     Вызывает TaskConcurrencyLimiter.Push(UE_SOURCE_LOCATION, [&Blockers, WaitIndex](uint32) { TRACE_CPUPROFILER_EVENT_SCOPE(Blocked); Blockers[WaitIndex]->Trigger(); } )
1733   Вызывает TaskConcurrencyLimiter.Wait()
1734   Вызывает Wait(WaitingTasks)
```

<a id="sym-1237695"></a>

## UE::TasksTests::TaskConcurrencyLimiter_WaitingRetractionStressTest::__anon8d81a79e7f02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1707 · function

```
UE::TasksTests::TaskConcurrencyLimiter_WaitingRetractionStressTest::__anon8d81a79e7f02
```

Лямбда AST · строки 1707–1711

```
1706 Захват лямбды — [&Blockers, WaitIndex, &WaitCount]
1708 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Waiting)
1709 Вызывает WaitCount.fetch_add(1, std::memory_order_relaxed)
1710 Вызывает Blockers[WaitIndex]->Wait()
```

<a id="sym-1237696"></a>

## UE::TasksTests::TaskConcurrencyLimiter_WaitingRetractionStressTest::__anon8d81a79e8002

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1725 · function

```
UE::TasksTests::TaskConcurrencyLimiter_WaitingRetractionStressTest::__anon8d81a79e8002(uint32)
```

Лямбда AST · строки 1725–1728

```
1724 Захват лямбды — [&Blockers, WaitIndex]
1726 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Blocked)
1727 Вызывает Blockers[WaitIndex]->Trigger()
```

<a id="sym-1237697"></a>

## UE::TasksTests::BenchmarkBlockUnblockWorkers

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1743 · function

```
void UE::TasksTests::BenchmarkBlockUnblockWorkers(uint32 NumWorkers)
```

AST · строки 1743–1755

```
1745 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BenchmarkBlockUnblockWorkers)
1747 Цикл — for (int Index = 0; Index < 1000; ++Index)
1749   Объявляет — FTaskEvent ResumeEvent{ UE_SOURCE_LOCATION };
1750   Объявляет — TArray<FTask> WorkerBlockers = BlockWorkers(ResumeEvent, NumWorkers);
1752   Вызывает ResumeEvent.Trigger()
1753   Вызывает Wait(WorkerBlockers)
```

<a id="sym-1237698"></a>

## UE::TasksTests::__anon8d81a79e8102

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1768 · function

```
UE::TasksTests::__anon8d81a79e8102()
```

Лямбда AST · строки 1768–1768

```
1768 Захват лямбды — [&Index]
1768 Вызывает BenchmarkBlockUnblockWorkers(Index)
```

<a id="sym-1237699"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1776 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Комментарий исходника

```
We absolutely need oversubscription to kick in to test this.
So only use a single worker to make sure that happens.
```

<a id="sym-1237700"></a>

## UE::TasksTests::__anon8d81a79e8202

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1788 · function

```
UE::TasksTests::__anon8d81a79e8202()
```

Лямбда AST · строки 1788–1792

```
1787 Захват лямбды — [&]
1789 Объявляет — LowLevelTasks::FOversubscriptionScope _;
1790 Вызывает OversubscriberReadyEvent.Notify()
1791 Вызывает OversubscriberDoneEvent.Wait()
```

<a id="sym-1237701"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1796 · prototype

```
OversubscriberReadyEvent. UE::TasksTests::Wait()
```

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

Комментарий исходника

```
Wait until the oversubscription scope is active
```

<a id="sym-1237702"></a>

## UE::TasksTests::__anon8d81a79e8302

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1801 · function

```
UE::TasksTests::__anon8d81a79e8302()
```

Лямбда AST · строки 1801–1804

```
1800 Захват лямбды — [&]
1802 Вызывает OversubscribeeReadyEvent.Notify()
1803 Вызывает OversubscribeeDoneEvent.Wait()
```

<a id="sym-1237703"></a>

## UE::TasksTests::__anon8d81a79e8402

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1811 · function

```
UE::TasksTests::__anon8d81a79e8402()
```

Лямбда AST · строки 1811–1813

```
1810 Захват лямбды — [&]
1812 Вызывает LocalQueueEvent.Notify()
```

<a id="sym-1237704"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1818 · prototype

```
OversubscribeeReadyEvent. UE::TasksTests::Wait()
```

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

Комментарий исходника

```
Wait until the oversubscribee task is launched.
```

<a id="sym-1237705"></a>

## UE::TasksTests::Notify

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1820 · prototype

```
OversubscriberDoneEvent. UE::TasksTests::Notify()
```

Комментарий исходника

```
Now close the oversubscription scope while the oversubcribee is still executing.
```

<a id="sym-1237706"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1822 · prototype

```
Oversubscriber. UE::TasksTests::Wait()
```

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

Комментарий исходника

```
Wait until the oversubscriber has closed it's oversubscription scope.
```

<a id="sym-1237707"></a>

## UE::TasksTests::Notify

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1825 · prototype

```
OversubscribeeDoneEvent. UE::TasksTests::Notify()
```

Комментарий исходника

```
Now release the oversubscribee so it finishes executing and release its subsequent.
The first subsequent will be sent to the local queue of the standby thread.
```

<a id="sym-1237708"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1839 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237709"></a>

## UE::TasksTests::__anon8d81a79e8502

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1849 · function

```
UE::TasksTests::__anon8d81a79e8502()
```

Лямбда AST · строки 1849–1852

```
1848 Захват лямбды — [&]
1851 Объявляет — LowLevelTasks::FOversubscriptionScope _;
```

<a id="sym-1237710"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1857 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Комментарий исходника

```
For the repro to work we need to trigger oversubscription right between the time
we acquire the critical section and before the waiting queues are shut down.
This reproed very reliably before the fix.
```

<a id="sym-1237711"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1859 · prototype

```
Task. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237712"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1863 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Комментарий исходника

```
Restore original worker count
```

<a id="sym-1237713"></a>

## UE::TasksTests::__anon8d81a79e8602

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1873 · function

```
UE::TasksTests::__anon8d81a79e8602()
```

Лямбда AST · строки 1873–1880

```
1872 Захват лямбды — [&Done, &bExit]
1874 Цикл с условием — while (!bExit)
1876   Вызывает Launch(TEXT("Task"), [&]() {}).Wait()
1879 Вызывает Done.Notify()
```

<a id="sym-1237714"></a>

## UE::TasksTests::__anon8d81a79e8602::__anon8d81a79e8702

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1876 · function

```
UE::TasksTests::__anon8d81a79e8602::__anon8d81a79e8702()
```

Лямбда AST · строки 1876–1876

```
1876 Захват лямбды — [&]
1876 Пустое тело функции.
```

<a id="sym-1237715"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1887 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Комментарий исходника

```
For the repro to work we need to launch tasks to try to start new workers while
we're shutting down and restarting workers.
```

<a id="sym-1237716"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1891 · prototype

```
Done. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237717"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1894 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Комментарий исходника

```
Restore original worker count
```

<a id="sym-1237718"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1907 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Комментарий исходника

```
Single foreground worker so oversubscription reliably creates a standby worker.
```

<a id="sym-1237719"></a>

## UE::TasksTests::__anon8d81a79e8802

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1916 · function

```
UE::TasksTests::__anon8d81a79e8802()
```

Лямбда AST · строки 1916–1923

```
1915 Захват лямбды — [&]
1917 Объявляет — LowLevelTasks::FOversubscriptionScope _;
1918 Вызывает BlockerReady.Notify()
1919 Вызывает BlockerRelease.Wait()
```

<a id="sym-1237720"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1926 · prototype

```
BlockerReady. UE::TasksTests::Wait()
```

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

Комментарий исходника

```
Wait for oversubscription to be active and the standby worker to exist.
```

<a id="sym-1237721"></a>

## UE::TasksTests::__anon8d81a79e8902

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1933 · function

```
UE::TasksTests::__anon8d81a79e8902()
```

Лямбда AST · строки 1933–1933

```
1933 Захват лямбды — []
1933 Пустое тело функции.
```

<a id="sym-1237722"></a>

## UE::TasksTests::Notify

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1938 · prototype

```
BlockerRelease. UE::TasksTests::Notify()
```

Комментарий исходника

```
Release the blocker (ends oversubscription) and immediately restart.
The standby worker may be mid-ConditionalStandby when StartShutdown runs.
```

<a id="sym-1237723"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1939 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237724"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1941 · prototype

```
Blocker. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237725"></a>

## UE::TasksTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1944 · prototype

```
UE::TasksTests::LowLevelTasks::FScheduler::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237726"></a>

## UE::TasksTests::__anon8d81a79e8a02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1956 · function

```
UE::TasksTests::__anon8d81a79e8a02
```

Лямбда AST · строки 1956–1956

```
1956 Захват лямбды — []
1956 Пустое тело функции.
```

<a id="sym-1237727"></a>

## UE::TasksTests::__anon8d81a79e8b02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1957 · function

```
UE::TasksTests::__anon8d81a79e8b02
```

Лямбда AST · строки 1957–1957

```
1957 Захват лямбды — []
1957 Пустое тело функции.
```

<a id="sym-1237728"></a>

## UE::TasksTests::AddPrerequisites

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1987 · prototype

```
Event. UE::TasksTests::AddPrerequisites(LastEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1237729"></a>

## UE::TasksTests::__anon8d81a79e8c02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1992 · function

```
UE::TasksTests::__anon8d81a79e8c02
```

Лямбда AST · строки 1992–1994

```
1991 Захват лямбды — [Index, &CurrentIndex]
1993 Вызывает CHECK(Index == CurrentIndex++)
```

<a id="sym-1237730"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 1999 · prototype

```
Event. UE::TasksTests::Trigger()
```

Комментарий исходника

```
RootEvent is not triggered yet, so this does launch the task yet
```

<a id="sym-1237731"></a>

## UE::TasksTests::Trigger

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 2004 · prototype

```
RootEvent. UE::TasksTests::Trigger()
```

Комментарий исходника

```
Without the overflow handling in Close(), this would probably cause a stack overflow
```

<a id="sym-1237732"></a>

## UE::TasksTests::WaitUntilEmpty

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 2006 · prototype

```
Pipe. UE::TasksTests::WaitUntilEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237733"></a>

## UE::TasksTests::__anon8d81a79e8d02

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 2027 · function

```
UE::TasksTests::__anon8d81a79e8d02()
```

Лямбда AST · строки 2027–2031

```
2026 Захват лямбды — [&A, &B, &R0]
2028 Вызывает A.store(1, std::memory_order_relaxed)
2029 Вызывает FPlatformMisc::AsymmetricThreadFenceHeavy()
2030 Вызывает R0.store(B.load(std::memory_order_relaxed), std::memory_order_relaxed)
```

<a id="sym-1237734"></a>

## UE::TasksTests::FPlatformMisc::AsymmetricThreadFenceLight

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 2035 · prototype

```
UE::TasksTests::FPlatformMisc::AsymmetricThreadFenceLight()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237735"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Tasks/TasksTest.cpp, строка 2038 · prototype

```
T1. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1237736"></a>

## __anon94dce46c0111::TInstanceTracker::TInstanceTracker

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 19 · function

```
__anon94dce46c0111::TInstanceTracker::TInstanceTracker()
```

AST · строки 19–22

```
21 Вызывает Constructed.Add(static_cast<T*>(this))
```

<a id="sym-1237737"></a>

## __anon94dce46c0111::TInstanceTracker::TInstanceTracker

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 24 · function

```
__anon94dce46c0111::TInstanceTracker::TInstanceTracker(const TInstanceTracker &)
```

AST · строки 24–27

```
26 Вызывает Constructed.Add(static_cast<T*>(this))
```

<a id="sym-1237738"></a>

## __anon94dce46c0111::TInstanceTracker::operator =

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 29 · prototype

```
TInstanceTracker & __anon94dce46c0111::TInstanceTracker::operator =(const TInstanceTracker &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1237739"></a>

## __anon94dce46c0111::TInstanceTracker::~TInstanceTracker

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 31 · function

```
__anon94dce46c0111::TInstanceTracker::~TInstanceTracker()
```

AST · строки 31–34

```
33 Вызывает Destructed.Add(static_cast<T*>(this))
```

<a id="sym-1237740"></a>

## __anon94dce46c0111::TInstanceTracker::ResetInstances

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 36 · function

```
void __anon94dce46c0111::TInstanceTracker::ResetInstances()
```

AST · строки 36–40

```
38 Вызывает Constructed.Reset()
39 Вызывает Destructed.Reset()
```

<a id="sym-1237741"></a>

## __anon94dce46c0111::TInstanceTracker::CheckCurrentlyInstantiated

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 42 · function

```
bool __anon94dce46c0111::TInstanceTracker::CheckCurrentlyInstantiated(std::initializer_list<const T * > CurrentInstances)
```

AST · строки 42–78

```
44 Объявляет — TSet<T*> LocalConstructed = Constructed;
45 Объявляет — TSet<T*> LocalDestructed = Destructed;
47 Перебор — for (const T* Instance : CurrentInstances)
49   Если (!LocalConstructed.Contains(Instance))
51     Возвращает false
54   Вызывает LocalConstructed.Remove(Instance)
59 Вызывает LocalConstructed.Sort([](T& Lhs, T& Rhs){ return &Lhs < &Rhs; })
60 Вызывает LocalDestructed.Sort([](T& Lhs, T& Rhs){ return &Lhs < &Rhs; })
62 Если (LocalConstructed.Num() != LocalDestructed.Num())
64   Возвращает false
67 Объявляет — auto ConstructedIt = LocalConstructed.CreateConstIterator();
68 Объявляет — auto DestructedIt = LocalConstructed.CreateConstIterator();
69 Цикл — for (; ConstructedIt; ++ConstructedIt, ++DestructedIt)
71   Если (*ConstructedIt != *DestructedIt)
73     Возвращает false
77 Возвращает true
```

<a id="sym-1237742"></a>

## __anon94dce46c0111::TInstanceTracker::CheckCurrentlyInstantiated::__anon94dce46c0202

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 59 · function

```
__anon94dce46c0111::TInstanceTracker::CheckCurrentlyInstantiated::__anon94dce46c0202(T& Lhs, T& Rhs)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает &Lhs < &Rhs
```

<a id="sym-1237743"></a>

## __anon94dce46c0111::TInstanceTracker::CheckCurrentlyInstantiated::__anon94dce46c0302

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 60 · function

```
__anon94dce46c0111::TInstanceTracker::CheckCurrentlyInstantiated::__anon94dce46c0302(T& Lhs, T& Rhs)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Возвращает &Lhs < &Rhs
```

<a id="sym-1237744"></a>

## ~FString

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 106 · prototype

```
TypedBuffer[2]. ~FString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237745"></a>

## ~FString

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 107 · prototype

```
TypedBuffer[1]. ~FString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237746"></a>

## ~FString

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 108 · prototype

```
TypedBuffer[0]. ~FString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237747"></a>

## ~FString

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 127 · prototype

```
TypedBuffer[4]. ~FString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237748"></a>

## ~FString

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 128 · prototype

```
TypedBuffer[3]. ~FString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237749"></a>

## ~FString

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 129 · prototype

```
TypedBuffer[2]. ~FString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237750"></a>

## FStringSource::FStringSource

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 138 · function

```
FStringSource FStringSource::FStringSource(const TCHAR * InCh)
```

AST · строки 138–141

```
139 Инициализирует — : Str(InCh)
140 Пустое тело функции.
```

<a id="sym-1237751"></a>

## FStringSource::~FStringSource

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 143 · prototype

```
FStringSource::~FStringSource()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237752"></a>

## FStringDest::FStringDest

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 154 · function

```
FStringDest FStringDest::FStringDest(FStringSource && InStr)
```

AST · строки 154–157

```
155 Инициализирует — : Str(MoveTemp(InStr.Str))
156 Пустое тело функции.
```

<a id="sym-1237753"></a>

## FStringDest::~FStringDest

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 159 · prototype

```
FStringDest::~FStringDest()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237754"></a>

## FStringSource::ResetInstances

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 164 · prototype

```
FStringSource::ResetInstances()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237755"></a>

## FStringDest::ResetInstances

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 165 · prototype

```
FStringDest::ResetInstances()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237756"></a>

## ~FStringDest

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 189 · prototype

```
TypedDestBuffer[2]. ~FStringDest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237757"></a>

## ~FStringDest

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 190 · prototype

```
TypedDestBuffer[1]. ~FStringDest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237758"></a>

## ~FStringDest

Source/Runtime/Core/Tests/Templates/MemoryOpsTest.cpp, строка 191 · prototype

```
TypedDestBuffer[0]. ~FStringDest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1237759"></a>

## FNoDestroyTestType::FNoDestroyTestType

Source/Runtime/Core/Tests/Templates/NoDestroyTest.cpp, строка 19 · function

```
FNoDestroyTestType::FNoDestroyTestType(int32 InValue)
```

AST · строки 19–23

```
20 Инициализирует — : Value(InValue)
22 Операция — ++ConstructorCount
```

<a id="sym-1237760"></a>

## FNoDestroyTestType::FNoDestroyTestType

Source/Runtime/Core/Tests/Templates/NoDestroyTest.cpp, строка 25 · function

```
FNoDestroyTestType::FNoDestroyTestType(EConstEval,int32 InValue)
```

AST · строки 25–28

```
26 Инициализирует — : Value(InValue)
27 Пустое тело функции.
```

<a id="sym-1237761"></a>

## FNoDestroyTestType::~FNoDestroyTestType

Source/Runtime/Core/Tests/Templates/NoDestroyTest.cpp, строка 30 · function

```
FNoDestroyTestType::~FNoDestroyTestType()
```

AST · строки 30–33

```
32 Операция — ++DestructorCount
```

<a id="sym-1237762"></a>

## std::addressof

Source/Runtime/Core/Tests/Templates/NoDestroyTest.cpp, строка 44 · prototype

```
CHECK_EQUALS ("Address of global is equal to address from overridden address operator",(void *),(void *)& NoDestroyTestGlobal) std::addressof(NoDestroyTestGlobal)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 386](symbols-1227.md#sym-1226466)

<a id="sym-1237763"></a>

## FRadixSort64Test::operator ==

Source/Runtime/Core/Tests/Templates/SortingTests.cpp, строка 17 · prototype

```
bool FRadixSort64Test::operator ==(const FRadixSort64Test &) const
```

Явное объявление · строки 17–17

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1237764"></a>

## FRadixSort64Test::operator !=

Source/Runtime/Core/Tests/Templates/SortingTests.cpp, строка 18 · prototype

```
bool FRadixSort64Test::operator !=(const FRadixSort64Test &) const
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1237765"></a>

## SortKey::operator ()

Source/Runtime/Core/Tests/Templates/SortingTests.cpp, строка 22 · function

```
uint64 SortKey::operator ()(const FRadixSort64Test & Value) const
```

AST · строки 22–25

```
24 Возвращает Value.Key
```

<a id="sym-1237766"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 17 · prototype

```
STATIC_REQUIRE(std::is_copy_constructible<TValueOrError<int,int>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1237767"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 18 · prototype

```
STATIC_REQUIRE(std::is_move_constructible<TValueOrError<int,int>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1237768"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 20 · prototype

```
STATIC_REQUIRE(std::is_copy_assignable<TValueOrError<int,int>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1237769"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 21 · prototype

```
STATIC_REQUIRE(std::is_move_assignable<TValueOrError<int,int>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1237770"></a>

## FTestValue::FTestValue

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 29 · function

```
FTestValue::FTestValue()
```

AST · строки 29–29

```
29 Записывает в Value значение ++ValueCount
```

<a id="sym-1237771"></a>

## FTestValue::FTestValue

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 30 · function

```
FTestValue::FTestValue(const FTestValue &)
```

AST · строки 30–30

```
30 Записывает в Value значение ++ValueCount
```

<a id="sym-1237772"></a>

## FTestValue::FTestValue

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 31 · function

```
FTestValue::FTestValue(FTestValue && Other)
```

AST · строки 31–31

```
31 Записывает в Value значение Other.Value
31 Операция — ++ValueCount
```

<a id="sym-1237773"></a>

## FTestValue::FTestValue

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 32 · function

```
FTestValue::FTestValue(int InValue1,int InValue2,int InValue3)
```

AST · строки 32–32

```
32 Записывает в Value значение InValue1 + InValue2 + InValue3
32 Операция — ++ValueCount
```

<a id="sym-1237774"></a>

## FTestValue::~FTestValue

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 33 · function

```
FTestValue::~FTestValue()
```

AST · строки 33–33

```
33 Операция — --ValueCount
```

<a id="sym-1237775"></a>

## FTestValue::operator =

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 34 · prototype

```
FTestValue & FTestValue::operator =(const FTestValue & Other)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1237776"></a>

## FTestValue::operator =

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 35 · prototype

```
FTestValue & FTestValue::operator =(FTestValue && Other)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1237777"></a>

## FTestError::FTestError

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 41 · function

```
FTestError::FTestError()
```

AST · строки 41–41

```
41 Записывает в Error значение ++ErrorCount
```

<a id="sym-1237778"></a>

## FTestError::FTestError

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 42 · function

```
FTestError::FTestError(const FTestError &)
```

AST · строки 42–42

```
42 Записывает в Error значение ++ErrorCount
```

<a id="sym-1237779"></a>

## FTestError::FTestError

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 43 · function

```
FTestError::FTestError(FTestError && Other)
```

AST · строки 43–43

```
43 Записывает в Error значение Other.Error
43 Операция — ++ErrorCount
```

<a id="sym-1237780"></a>

## FTestError::FTestError

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 44 · function

```
FTestError::FTestError(int InError1,int InError2)
```

AST · строки 44–44

```
44 Записывает в Error значение InError1 + InError2
44 Операция — ++ErrorCount
```

<a id="sym-1237781"></a>

## FTestError::~FTestError

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 45 · function

```
FTestError::~FTestError()
```

AST · строки 45–45

```
45 Операция — --ErrorCount
```

<a id="sym-1237782"></a>

## FTestError::operator =

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 46 · prototype

```
FTestError & FTestError::operator =(const FTestError & Other)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1237783"></a>

## FTestError::operator =

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 47 · prototype

```
FTestError & FTestError::operator =(FTestError && Other)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1237784"></a>

## FTestMoveOnly::FTestMoveOnly

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 53 · prototype

```
FTestMoveOnly::FTestMoveOnly()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237785"></a>

## FTestMoveOnly::FTestMoveOnly

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 54 · function

```
FTestMoveOnly::FTestMoveOnly(int32 InValue)
```

AST · строки 54–54

```
54 Инициализирует — : Value(InValue)
54 Пустое тело функции.
```

<a id="sym-1237786"></a>

## FTestMoveOnly::FTestMoveOnly

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 55 · prototype

```
FTestMoveOnly::FTestMoveOnly(const FTestMoveOnly &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1237787"></a>

## FTestMoveOnly::FTestMoveOnly

Source/Runtime/Core/Tests/Templates/ValueOrErrorTest.cpp, строка 56 · prototype

```
FTestMoveOnly::FTestMoveOnly(FTestMoveOnly &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237788"></a>

## __anonb15f52aa0111::Decode

Source/Runtime/Core/Tests/Utf8/Utf8IteratorTest.cpp, строка 18 · function

```
TArray<UTF32CHAR> __anonb15f52aa0111::Decode(FUtf8StringView View)
```

AST · строки 18–26

```
20 Объявляет — TArray<UTF32CHAR> Result;
21 Цикл — for (FUtf8Iterator It(View); It; ++It)
23   Вызывает Result.Add(*It)
25 Возвращает Result
```

<a id="sym-1237789"></a>

## __anonb15f52aa0111::Decode

Source/Runtime/Core/Tests/Utf8/Utf8IteratorTest.cpp, строка 29 · function

```
UE_REWRITE TArray<UTF32CHAR> __anonb15f52aa0111::Decode(const UTF8CHAR * Str,int32 Len)
```

AST · строки 29–32

```
31 Возвращает Decode(FUtf8StringView(Str, Len))
```

<a id="sym-1237790"></a>

## __anonb15f52aa0111::Decode

Source/Runtime/Core/Tests/Utf8/Utf8IteratorTest.cpp, строка 35 · function

```
UE_REWRITE TArray<UTF32CHAR> __anonb15f52aa0111::Decode(const ANSICHAR * Str)
```

AST · строки 35–38

```
37 Возвращает Decode(FUtf8StringView(Str))
```

<a id="sym-1237791"></a>

## It

Source/Runtime/Core/Tests/Utf8/Utf8IteratorTest.cpp, строка 50 · prototype

```
FUtf8Iterator It(FUtf8StringView{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1237792"></a>

## UE::Online::RegisterAliasForGameDefined

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 20 · function

```
void UE::Online::RegisterAliasForGameDefined(EOnlineServices Value,const TCHAR * InStr)
```

AST · строки 20–26

```
22 Объявляет — uint32 Index = (uint8)Value - (uint8)EOnlineServices::GameDefined_0;
23 Вызывает check(Index >= 0 && Index < OnlineServicesAliasArraySize)
24 Вызывает check(FCString::Strlen(InStr) < UE_ONLINE_ONLINESERVICES_MAX_LENGTH)
25 Вызывает FCString::Strncpy(&OnlineServicesAliasArray[Index][0], InStr, UE_ONLINE_ONLINESERVICES_MAX_LENGTH)
```

<a id="sym-1237793"></a>

## UE::Online::LexToString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 28 · function

```
const TCHAR * UE::Online::LexToString(EOnlineServices Value)
```

AST · строки 28–80

```
30 Если (Value >= EOnlineServices::GameDefined_0 && Value <= EOnlineServices((uint8)EOnlineServices::GameDefined_0 + OnlineServicesAliasArraySize))
32   Объявляет — uint32 Index = (uint8)Value - (uint8)EOnlineServices::GameDefined_0;
33   Вызывает check(Index >= 0 && Index < OnlineServicesAliasArraySize)
34   Объявляет — const TCHAR* Alias = &OnlineServicesAliasArray[Index][0];
35   Если (Alias[0] != TEXT('\0'))
37     Возвращает Alias
41 Выбор ветви — switch (Value)
43   Ветка EOnlineServices::Null
43     Возвращает TEXT("Null")
44   Ветка EOnlineServices::Epic
44     Возвращает TEXT("Epic")
45   Ветка EOnlineServices::Xbox
45     Возвращает TEXT("Xbox")
46   Ветка EOnlineServices::PSN
46     Возвращает TEXT("PSN")
47   Ветка EOnlineServices::Nintendo
47     Возвращает TEXT("Nintendo")
48   Ветка EOnlineServices::Reserved_5
48     Возвращает TEXT("Reserved_5")
49   Ветка EOnlineServices::Steam
49     Возвращает TEXT("Steam")
50   Ветка EOnlineServices::Google
50     Возвращает TEXT("Google")
51   Ветка EOnlineServices::GooglePlay
51     Возвращает TEXT("GooglePlay")
52   Ветка EOnlineServices::Apple
52     Возвращает TEXT("Apple")
53   Ветка EOnlineServices::AppleGameKit
53     Возвращает TEXT("AppleGameKit")
54   Ветка EOnlineServices::Samsung
54     Возвращает TEXT("Samsung")
55   Ветка EOnlineServices::Oculus
55     Возвращает TEXT("Oculus")
56   Ветка EOnlineServices::Tencent
56     Возвращает TEXT("Tencent")
57   Ветка EOnlineServices::EpicAccount
57     Возвращает TEXT("EpicAccount")
58   Ветка EOnlineServices::EpicGame
58     Возвращает TEXT("EpicGame")
59   Ветка EOnlineServices::Reserved_16
59     Возвращает TEXT("Reserved_16")
60   Ветка EOnlineServices::Reserved_17
60     Возвращает TEXT("Reserved_17")
61   Ветка EOnlineServices::Reserved_18
61     Возвращает TEXT("Reserved_18")
62   Ветка EOnlineServices::Reserved_19
62     Возвращает TEXT("Reserved_19")
63   Ветка EOnlineServices::Reserved_20
63     Возвращает TEXT("Reserved_20")
64   Ветка EOnlineServices::Reserved_21
64     Возвращает TEXT("Reserved_21")
65   Ветка EOnlineServices::Reserved_22
65     Возвращает TEXT("Reserved_22")
66   Ветка EOnlineServices::Reserved_23
66     Возвращает TEXT("Reserved_23")
67   Ветка EOnlineServices::Reserved_24
67     Возвращает TEXT("Reserved_24")
68   Ветка EOnlineServices::Reserved_25
68     Возвращает TEXT("Reserved_25")
69   Ветка EOnlineServices::Reserved_26
69     Возвращает TEXT("Reserved_26")
70   Ветка EOnlineServices::Reserved_27
70     Возвращает TEXT("Reserved_27")
71   Ветка EOnlineServices::GameDefined_0
71     Возвращает TEXT("GameDefined_0")
72   Ветка EOnlineServices::GameDefined_1
72     Возвращает TEXT("GameDefined_1")
73   Ветка EOnlineServices::GameDefined_2
73     Возвращает TEXT("GameDefined_2")
74   Ветка EOnlineServices::GameDefined_3
74     Возвращает TEXT("GameDefined_3")
75   Ветка default
75     Вызывает checkNoEntry()
76   Ветка EOnlineServices::None
76     Возвращает TEXT("None")
77   Ветка EOnlineServices::Platform
77     Возвращает TEXT("Platform")
78   Ветка EOnlineServices::Default
78     Возвращает TEXT("Default")
```

<a id="sym-1237794"></a>

## UE::Online::LexFromString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 82 · function

```
void UE::Online::LexFromString(EOnlineServices & OutValue,const TCHAR * InStr)
```

AST · строки 82–240

```
84 Если (FCString::Stricmp(InStr, TEXT("Null")) == 0)
86   Записывает в OutValue значение EOnlineServices::Null
88 Иначе
88   Если (FCString::Stricmp(InStr, TEXT("Epic")) == 0)
90     Записывает в OutValue значение EOnlineServices::Epic
92   Иначе
92     Если (FCString::Stricmp(InStr, TEXT("Xbox")) == 0)
94       Записывает в OutValue значение EOnlineServices::Xbox
96     Иначе
96       Если (FCString::Stricmp(InStr, TEXT("PSN")) == 0)
98         Записывает в OutValue значение EOnlineServices::PSN
100       Иначе
100         Если (FCString::Stricmp(InStr, TEXT("Nintendo")) == 0)
102           Записывает в OutValue значение EOnlineServices::Nintendo
104         Иначе
104           Если (FCString::Stricmp(InStr, TEXT("Reserved_5")) == 0)
106             Записывает в OutValue значение EOnlineServices::Reserved_5
108           Иначе
108             Если (FCString::Stricmp(InStr, TEXT("Steam")) == 0)
110               Записывает в OutValue значение EOnlineServices::Steam
112             Иначе
112               Если (FCString::Stricmp(InStr, TEXT("Google")) == 0)
114                 Записывает в OutValue значение EOnlineServices::Google
116               Иначе
116                 Если (FCString::Stricmp(InStr, TEXT("GooglePlay")) == 0)
118                   Записывает в OutValue значение EOnlineServices::GooglePlay
120                 Иначе
120                   Если (FCString::Stricmp(InStr, TEXT("Apple")) == 0)
122                     Записывает в OutValue значение EOnlineServices::Apple
124                   Иначе
124                     Если (FCString::Stricmp(InStr, TEXT("AppleGameKit")) == 0)
126                       Записывает в OutValue значение EOnlineServices::AppleGameKit
128                     Иначе
128                       Если (FCString::Stricmp(InStr, TEXT("Samsung")) == 0)
130                         Записывает в OutValue значение EOnlineServices::Samsung
132                       Иначе
132                         Если (FCString::Stricmp(InStr, TEXT("Oculus")) == 0)
134                           Записывает в OutValue значение EOnlineServices::Oculus
136                         Иначе
136                           Если (FCString::Stricmp(InStr, TEXT("Tencent")) == 0)
138                             Записывает в OutValue значение EOnlineServices::Tencent
140                           Иначе
140                             Если (FCString::Stricmp(InStr, TEXT("EpicAccount")) == 0)
142                               Записывает в OutValue значение EOnlineServices::EpicAccount
144                             Иначе
144                               Если (FCString::Stricmp(InStr, TEXT("EpicGame")) == 0)
146                                 Записывает в OutValue значение EOnlineServices::EpicGame
148                               Иначе
148                                 Если (FCString::Stricmp(InStr, TEXT("Reserved_16")) == 0)
150                                   Записывает в OutValue значение EOnlineServices::Reserved_16
152                                 Иначе
152                                   Если (FCString::Stricmp(InStr, TEXT("Reserved_17")) == 0)
154                                     Записывает в OutValue значение EOnlineServices::Reserved_17
156                                   Иначе
156                                     Если (FCString::Stricmp(InStr, TEXT("Reserved_18")) == 0)
158                                       Записывает в OutValue значение EOnlineServices::Reserved_18
160                                     Иначе
160                                       Если (FCString::Stricmp(InStr, TEXT("Reserved_19")) == 0)
162                                         Записывает в OutValue значение EOnlineServices::Reserved_19
164                                       Иначе
164                                         Если (FCString::Stricmp(InStr, TEXT("Reserved_20")) == 0)
166                                           Записывает в OutValue значение EOnlineServices::Reserved_20
168                                         Иначе
168                                           Если (FCString::Stricmp(InStr, TEXT("Reserved_21")) == 0)
170                                             Записывает в OutValue значение EOnlineServices::Reserved_21
172                                           Иначе
172                                             Если (FCString::Stricmp(InStr, TEXT("Reserved_22")) == 0)
174                                               Записывает в OutValue значение EOnlineServices::Reserved_22
176                                             Иначе
176                                               Если (FCString::Stricmp(InStr, TEXT("Reserved_23")) == 0)
178                                                 Записывает в OutValue значение EOnlineServices::Reserved_23
180                                               Иначе
180                                                 Если (FCString::Stricmp(InStr, TEXT("Reserved_24")) == 0)
182                                                   Записывает в OutValue значение EOnlineServices::Reserved_24
184                                                 Иначе
184                                                   Если (FCString::Stricmp(InStr, TEXT("Reserved_25")) == 0)
186                                                     Записывает в OutValue значение EOnlineServices::Reserved_25
188                                                   Иначе
188                                                     Если (FCString::Stricmp(InStr, TEXT("Reserved_26")) == 0)
190                                                       Записывает в OutValue значение EOnlineServices::Reserved_26
192                                                     Иначе
192                                                       Если (FCString::Stricmp(InStr, TEXT("Reserved_27")) == 0)
194                                                         Записывает в OutValue значение EOnlineServices::Reserved_27
196                                                       Иначе
196                                                         Если (FCString::Stricmp(InStr, TEXT("GameDefined_0")) == 0)
198                                                           Записывает в OutValue значение EOnlineServices::GameDefined_0
200                                                         Иначе
200                                                           Если (FCString::Stricmp(InStr, TEXT("GameDefined_1")) == 0)
202                                                             Записывает в OutValue значение EOnlineServices::GameDefined_1
204                                                           Иначе
204                                                             Если (FCString::Stricmp(InStr, TEXT("GameDefined_2")) == 0)
206                                                               Записывает в OutValue значение EOnlineServices::GameDefined_2
208                                                             Иначе
208                                                               Если (FCString::Stricmp(InStr, TEXT("GameDefined_3")) == 0)
210                                                                 Записывает в OutValue значение EOnlineServices::GameDefined_3
212                                                               Иначе
212                                                                 Если (FCString::Stricmp(InStr, TEXT("None")) == 0)
214                                                                   Записывает в OutValue значение EOnlineServices::None
216                                                                 Иначе
216                                                                   Если (FCString::Stricmp(InStr, TEXT("Platform")) == 0)
218                                                                     Записывает в OutValue значение EOnlineServices::Platform
220                                                                   Иначе
220                                                                     Если (FCString::Stricmp(InStr, TEXT("Default")) == 0)
222                                                                       Записывает в OutValue значение EOnlineServices::Default
224                                                                     Иначе
226                                                                       Цикл — for (uint32 Index = 0; Index < OnlineServicesAliasArraySize; ++Index)
228                                                                         Объявляет — const TCHAR* Alias = &OnlineServicesAliasArray[Index][0];
229                                                                         Если (FCString::Stricmp(InStr, Alias) == 0)
231                                                                           Записывает в OutValue значение EOnlineServices((uint32)EOnlineServices::GameDefined_0 + Index)
232                                                                           Завершает вызов без значения
237                                                                       Вызывает check(FCString::Strlen(InStr) == 0)
238                                                                       Записывает в OutValue значение EOnlineServices::None
```

<a id="sym-1237795"></a>

## UE::Online::TEMP_ShouldUseEpicModularPlugins

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 242 · function

```
bool UE::Online::TEMP_ShouldUseEpicModularPlugins()
```

AST · строки 242–252

```
244 Если (FParse::Param(FCommandLine::Get(), TEXT("EnableEOSSplitPlugins")))
246   Возвращает true
249 Объявляет — bool bShouldUseEpicModularPlugins = false;
250 Вызывает GConfig->GetBool(TEXT("CoreOnline"), TEXT("bShouldUseEpicModularPlugins"), bShouldUseEpicModularPlugins, GEngineIni)
251 Возвращает bShouldUseEpicModularPlugins
```

<a id="sym-1237796"></a>

## UE::Online::FOnlineIdRegistryRegistry::Get

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 254 · function

```
FOnlineIdRegistryRegistry & UE::Online::FOnlineIdRegistryRegistry::Get()
```

Границы Ctags · строки 254–257

```
256 Возвращает TLazySingleton<FOnlineIdRegistryRegistry>::Get()
```

<a id="sym-1237797"></a>

## UE::Online::FOnlineIdRegistryRegistry::FOnlineIdRegistryRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 259 · function

```
UE::Online::FOnlineIdRegistryRegistry::FOnlineIdRegistryRegistry()
```

AST · строки 259–262

```
260 Инициализирует — : ForeignAccountIdRegistry(MakeUnique<FOnlineForeignAccountIdRegistry>())
261 Пустое тело функции.
```

<a id="sym-1237798"></a>

## UE::Online::FOnlineIdRegistryRegistry::~FOnlineIdRegistryRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 264 · function

```
UE::Online::FOnlineIdRegistryRegistry::~FOnlineIdRegistryRegistry()
```

AST · строки 264–266

```
265 Пустое тело функции.
```

<a id="sym-1237799"></a>

## UE::Online::FOnlineIdRegistryRegistry::TearDown

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 268 · function

```
void UE::Online::FOnlineIdRegistryRegistry::TearDown()
```

AST · строки 268–271

```
270 Возвращает TLazySingleton<FOnlineIdRegistryRegistry>::TearDown()
```

<a id="sym-1237800"></a>

## UE::Online::FOnlineIdRegistryRegistry::RegisterAccountIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 273 · function

```
void UE::Online::FOnlineIdRegistryRegistry::RegisterAccountIdRegistry(EOnlineServices OnlineServices,IOnlineAccountIdRegistry * Registry,int32 Priority)
```

AST · строки 273–280

```
275 Объявляет — FAccountIdRegistryAndPriority* Found = AccountIdRegistries.Find(OnlineServices);
276 Если (Found == nullptr || Found->Priority < Priority)
278   Вызывает AccountIdRegistries.Emplace(OnlineServices, FAccountIdRegistryAndPriority(Registry, Priority))
```

<a id="sym-1237801"></a>

## UE::Online::FOnlineIdRegistryRegistry::UnregisterAccountIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 282 · function

```
void UE::Online::FOnlineIdRegistryRegistry::UnregisterAccountIdRegistry(EOnlineServices OnlineServices,int32 Priority)
```

AST · строки 282–289

```
284 Объявляет — FAccountIdRegistryAndPriority* Found = AccountIdRegistries.Find(OnlineServices);
285 Если (Found != nullptr && Found->Priority == Priority)
287   Вызывает AccountIdRegistries.Remove(OnlineServices)
```

<a id="sym-1237802"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 291 · function

```
FString UE::Online::FOnlineIdRegistryRegistry::ToString(const FAccountId & AccountId) const
```

AST · строки 291–303

```
293 Объявляет — FString Result;
294 Если (IOnlineAccountIdRegistry* Registry = GetAccountIdRegistry(AccountId.GetOnlineServicesType()))
296   Записывает в Result значение Registry->ToString(AccountId)
298 Иначе
300   Записывает в Result значение ForeignAccountIdRegistry->ToString(AccountId)
302 Возвращает Result
```

<a id="sym-1237803"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 305 · function

```
FString UE::Online::FOnlineIdRegistryRegistry::ToLogString(const FAccountId & AccountId) const
```

AST · строки 305–317

```
307 Объявляет — FString Result;
308 Если (IOnlineAccountIdRegistry* Registry = GetAccountIdRegistry(AccountId.GetOnlineServicesType()))
310   Записывает в Result значение Registry->ToLogString(AccountId)
312 Иначе
314   Записывает в Result значение ForeignAccountIdRegistry->ToLogString(AccountId)
316 Возвращает Result
```

<a id="sym-1237804"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToReplicationData

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 319 · function

```
TArray<uint8> UE::Online::FOnlineIdRegistryRegistry::ToReplicationData(const FAccountId & AccountId) const
```

AST · строки 319–331

```
321 Объявляет — TArray<uint8> RepData;
322 Если (IOnlineAccountIdRegistry* Registry = GetAccountIdRegistry(AccountId.GetOnlineServicesType()))
324   Записывает в RepData значение Registry->ToReplicationData(AccountId)
326 Иначе
328   Записывает в RepData значение ForeignAccountIdRegistry->ToReplicationData(AccountId)
330 Возвращает RepData
```

<a id="sym-1237805"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToAccountId

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 333 · function

```
FAccountId UE::Online::FOnlineIdRegistryRegistry::ToAccountId(EOnlineServices Services,const TArray<uint8> & RepData) const
```

AST · строки 333–345

```
335 Объявляет — FAccountId AccountId;
336 Если (IOnlineAccountIdRegistry* Registry = GetAccountIdRegistry(Services))
338   Записывает в AccountId значение Registry->FromReplicationData(RepData)
340 Иначе
342   Записывает в AccountId значение ForeignAccountIdRegistry->FromReplicationData(Services, RepData)
344 Возвращает AccountId
```

<a id="sym-1237806"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToAccountId

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 347 · function

```
FAccountId UE::Online::FOnlineIdRegistryRegistry::ToAccountId(EOnlineServices Services,const FString & StringData) const
```

AST · строки 347–356

```
349 Объявляет — FAccountId AccountId;
350 Если (IOnlineAccountIdRegistry* Registry = GetAccountIdRegistry(Services))
352   Записывает в AccountId значение Registry->FromStringData(StringData)
355 Возвращает AccountId
```

<a id="sym-1237807"></a>

## UE::Online::FOnlineIdRegistryRegistry::GetAccountIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 358 · function

```
IOnlineAccountIdRegistry * UE::Online::FOnlineIdRegistryRegistry::GetAccountIdRegistry(EOnlineServices OnlineServices) const
```

AST · строки 358–366

```
360 Объявляет — IOnlineAccountIdRegistry* Registry = nullptr;
361 Если (const FAccountIdRegistryAndPriority* Found = AccountIdRegistries.Find(OnlineServices))
363   Записывает в Registry значение Found->Registry
365 Возвращает Registry
```

<a id="sym-1237808"></a>

## UE::Online::FOnlineIdRegistryRegistry::RegisterSessionIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 368 · function

```
void UE::Online::FOnlineIdRegistryRegistry::RegisterSessionIdRegistry(EOnlineServices OnlineServices,IOnlineSessionIdRegistry * Registry,int32 Priority)
```

AST · строки 368–375

```
370 Объявляет — FSessionIdRegistryAndPriority* Found = SessionIdRegistries.Find(OnlineServices);
371 Если (Found == nullptr || Found->Priority < Priority)
373   Вызывает SessionIdRegistries.Emplace(OnlineServices, FSessionIdRegistryAndPriority(Registry, Priority))
```

<a id="sym-1237809"></a>

## UE::Online::FOnlineIdRegistryRegistry::UnregisterSessionIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 377 · function

```
void UE::Online::FOnlineIdRegistryRegistry::UnregisterSessionIdRegistry(EOnlineServices OnlineServices,int32 Priority)
```

AST · строки 377–384

```
379 Объявляет — FSessionIdRegistryAndPriority* Found = SessionIdRegistries.Find(OnlineServices);
380 Если (Found != nullptr && Found->Priority == Priority)
382   Вызывает SessionIdRegistries.Remove(OnlineServices)
```

<a id="sym-1237810"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 386 · function

```
FString UE::Online::FOnlineIdRegistryRegistry::ToString(const FOnlineSessionId & SessionId) const
```

AST · строки 386–394

```
388 Объявляет — FString Result;
389 Если (IOnlineSessionIdRegistry* Registry = GetSessionIdRegistry(SessionId.GetOnlineServicesType()))
391   Записывает в Result значение Registry->ToString(SessionId)
393 Возвращает Result
```

<a id="sym-1237811"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 396 · function

```
FString UE::Online::FOnlineIdRegistryRegistry::ToLogString(const FOnlineSessionId & SessionId) const
```

AST · строки 396–404

```
398 Объявляет — FString Result;
399 Если (IOnlineSessionIdRegistry* Registry = GetSessionIdRegistry(SessionId.GetOnlineServicesType()))
401   Записывает в Result значение Registry->ToLogString(SessionId)
403 Возвращает Result
```

<a id="sym-1237812"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToReplicationData

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 406 · function

```
TArray<uint8> UE::Online::FOnlineIdRegistryRegistry::ToReplicationData(const FOnlineSessionId & SessionId) const
```

AST · строки 406–414

```
408 Объявляет — TArray<uint8> RepData;
409 Если (IOnlineSessionIdRegistry* Registry = GetSessionIdRegistry(SessionId.GetOnlineServicesType()))
411   Записывает в RepData значение Registry->ToReplicationData(SessionId)
413 Возвращает RepData
```

<a id="sym-1237813"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToSessionId

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 416 · function

```
FOnlineSessionId UE::Online::FOnlineIdRegistryRegistry::ToSessionId(EOnlineServices Services,const TArray<uint8> & RepData) const
```

AST · строки 416–424

```
418 Объявляет — FOnlineSessionId SessionId;
419 Если (IOnlineSessionIdRegistry* Registry = GetSessionIdRegistry(Services))
421   Записывает в SessionId значение Registry->FromReplicationData(RepData)
423 Возвращает SessionId
```

<a id="sym-1237814"></a>

## UE::Online::FOnlineIdRegistryRegistry::GetSessionIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 426 · function

```
IOnlineSessionIdRegistry * UE::Online::FOnlineIdRegistryRegistry::GetSessionIdRegistry(EOnlineServices OnlineServices) const
```

AST · строки 426–434

```
428 Объявляет — IOnlineSessionIdRegistry* Registry = nullptr;
429 Если (const FSessionIdRegistryAndPriority* Found = SessionIdRegistries.Find(OnlineServices))
431   Записывает в Registry значение Found->Registry
433 Возвращает Registry
```

<a id="sym-1237815"></a>

## UE::Online::FOnlineIdRegistryRegistry::RegisterSessionInviteIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 436 · function

```
void UE::Online::FOnlineIdRegistryRegistry::RegisterSessionInviteIdRegistry(EOnlineServices OnlineServices,IOnlineSessionInviteIdRegistry * Registry,int32 Priority)
```

AST · строки 436–443

```
438 Объявляет — FSessionInviteIdRegistryAndPriority* Found = SessionInviteIdRegistries.Find(OnlineServices);
439 Если (Found == nullptr || Found->Priority < Priority)
441   Вызывает SessionInviteIdRegistries.Emplace(OnlineServices, FSessionInviteIdRegistryAndPriority(Registry, Priority))
```

<a id="sym-1237816"></a>

## UE::Online::FOnlineIdRegistryRegistry::UnregisterSessionInviteIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 445 · function

```
void UE::Online::FOnlineIdRegistryRegistry::UnregisterSessionInviteIdRegistry(EOnlineServices OnlineServices,int32 Priority)
```

AST · строки 445–452

```
447 Объявляет — FSessionInviteIdRegistryAndPriority* Found = SessionInviteIdRegistries.Find(OnlineServices);
448 Если (Found != nullptr && Found->Priority == Priority)
450   Вызывает SessionInviteIdRegistries.Remove(OnlineServices)
```

<a id="sym-1237817"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 454 · function

```
FString UE::Online::FOnlineIdRegistryRegistry::ToLogString(const FSessionInviteId & SessionInviteId) const
```

AST · строки 454–462

```
456 Объявляет — FString Result;
457 Если (IOnlineSessionInviteIdRegistry* Registry = GetSessionInviteIdRegistry(SessionInviteId.GetOnlineServicesType()))
459   Записывает в Result значение Registry->ToLogString(SessionInviteId)
461 Возвращает Result
```

<a id="sym-1237818"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToReplicationData

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 464 · function

```
TArray<uint8> UE::Online::FOnlineIdRegistryRegistry::ToReplicationData(const FSessionInviteId & SessionInviteId) const
```

AST · строки 464–472

```
466 Объявляет — TArray<uint8> RepData;
467 Если (IOnlineSessionInviteIdRegistry* Registry = GetSessionInviteIdRegistry(SessionInviteId.GetOnlineServicesType()))
469   Записывает в RepData значение Registry->ToReplicationData(SessionInviteId)
471 Возвращает RepData
```

<a id="sym-1237819"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToSessionInviteId

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 474 · function

```
FSessionInviteId UE::Online::FOnlineIdRegistryRegistry::ToSessionInviteId(EOnlineServices Services,const TArray<uint8> & RepData) const
```

AST · строки 474–482

```
476 Объявляет — FSessionInviteId SessionInviteId;
477 Если (IOnlineSessionInviteIdRegistry* Registry = GetSessionInviteIdRegistry(Services))
479   Записывает в SessionInviteId значение Registry->FromReplicationData(RepData)
481 Возвращает SessionInviteId
```

<a id="sym-1237820"></a>

## UE::Online::FOnlineIdRegistryRegistry::GetSessionInviteIdRegistry

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 484 · function

```
IOnlineSessionInviteIdRegistry * UE::Online::FOnlineIdRegistryRegistry::GetSessionInviteIdRegistry(EOnlineServices OnlineServices) const
```

AST · строки 484–492

```
486 Объявляет — IOnlineSessionInviteIdRegistry* Registry = nullptr;
487 Если (const FSessionInviteIdRegistryAndPriority* Found = SessionInviteIdRegistries.Find(OnlineServices))
489   Записывает в Registry значение Found->Registry
491 Возвращает Registry
```

<a id="sym-1237821"></a>

## UE::Online::ToStringImpl

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 495 · function

```
FString UE::Online::ToStringImpl(const IdType & Id)
```

AST · строки 495–498

```
497 Возвращает FOnlineIdRegistryRegistry::Get().ToString(Id)
```

<a id="sym-1237822"></a>

## UE::Online::ToString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 500 · function

```
FString UE::Online::ToString(const FAccountId & Id)
```

Возвращает результат ToStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–500

```
500 Возвращает ToStringImpl(Id)
```

<a id="sym-1237823"></a>

## UE::Online::ToString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 501 · function

```
FString UE::Online::ToString(const FOnlineSessionId & Id)
```

Возвращает результат ToStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает ToStringImpl(Id)
```

<a id="sym-1237824"></a>

## UE::Online::ToLogStringImpl

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 509 · function

```
FString UE::Online::ToLogStringImpl(const IdType & Id)
```

AST · строки 509–522

```
511 Если (std::is_same_v<IdType, FAccountId> || std::is_same_v<IdType, FOnlineSessionId> || std::is_same_v<IdType, FSessionInviteId>)
516   Возвращает FString::Printf(TEXT("%s:%d (%s)"), LexToString(Id.GetOnlineServicesType()), Id.GetHandle(), *FOnlineIdRegistryRegistry::Get().ToLogString(Id))
518 Иначе
520   Возвращает FString::Printf(TEXT("%s:%d"), LexToString(Id.GetOnlineServicesType()), Id.GetHandle())
```

<a id="sym-1237825"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 524 · function

```
FString UE::Online::ToLogString(const FAccountId & Id)
```

Возвращает результат ToLogStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–524

```
524 Возвращает ToLogStringImpl(Id)
```

<a id="sym-1237826"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 525 · function

```
FString UE::Online::ToLogString(const FLobbyId & Id)
```

Возвращает результат ToLogStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–525

```
525 Возвращает ToLogStringImpl(Id)
```

<a id="sym-1237827"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 526 · function

```
FString UE::Online::ToLogString(const FOnlineSessionId & Id)
```

Возвращает результат ToLogStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–526

```
526 Возвращает ToLogStringImpl(Id)
```

<a id="sym-1237828"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 527 · function

```
FString UE::Online::ToLogString(const FSessionInviteId & Id)
```

Возвращает результат ToLogStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает ToLogStringImpl(Id)
```

<a id="sym-1237829"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 528 · function

```
FString UE::Online::ToLogString(const FVerifiedAuthTicketId & Id)
```

Возвращает результат ToLogStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–528

```
528 Возвращает ToLogStringImpl(Id)
```

<a id="sym-1237830"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 529 · function

```
FString UE::Online::ToLogString(const FVerifiedAuthSessionId & Id)
```

Возвращает результат ToLogStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–529

```
529 Возвращает ToLogStringImpl(Id)
```

<a id="sym-1237831"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 530 · function

```
FString UE::Online::ToLogString(const FLoginContinuationId & Id)
```

Возвращает результат ToLogStringImpl с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–530

```
530 Возвращает ToLogStringImpl(Id)
```

<a id="sym-1237832"></a>

## FUniqueNetIdWrapper::ToString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 534 · function

```
FString FUniqueNetIdWrapper::ToString() const
```

AST · строки 534–549

```
536 Объявляет — FString Result;
537 Если (IsValid())
539   Если (IsV1())
541     Записывает в Result значение GetV1Unsafe()->ToString()
543   Иначе
543     Если (IsV2())
545       Записывает в Result значение UE::Online::ToString(GetV2Unsafe())
548 Возвращает Result
```

<a id="sym-1237833"></a>

## FUniqueNetIdWrapper::ToDebugString

Source/Runtime/CoreOnline/Private/Online/CoreOnline.cpp, строка 551 · function

```
FString FUniqueNetIdWrapper::ToDebugString() const
```

AST · строки 551–571

```
553 Объявляет — FString Result;
554 Если (IsValid())
556   Если (IsV1())
558     Объявляет — const FUniqueNetIdPtr& Ptr = GetV1();
559     Записывает в Result значение FString::Printf(TEXT("%s:%s"), *Ptr->GetType().ToString(), *Ptr->ToDebugString())
561   Иначе
563     Записывает в Result значение ToLogString(GetV2())
566 Иначе
568   Записывает в Result значение TEXT("INVALID")
570 Возвращает Result
```

<a id="sym-1237834"></a>

## UE::Online::FOnlineForeignAccountIdRegistry::ToString

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.cpp, строка 9 · function

```
FString UE::Online::FOnlineForeignAccountIdRegistry::ToString(const FAccountId & AccountId) const
```

AST · строки 9–28

```
11 Объявляет — FString Result;
12 Если (AccountId.IsValid())
14   Объявляет — const EOnlineServices HandleType = AccountId.GetOnlineServicesType();
15   Объявляет — const uint32 HandleIndex = AccountId.GetHandle() - 1;
16   Если (const FRepData* RepDataForServices = OnlineServicesToRepData.Find(HandleType))
18     Объявляет — const TArray<TArray<uint8>>& RepDataArray = RepDataForServices->RepDataArray;
19     Если (ensure(RepDataArray.IsValidIndex(HandleIndex)))
21       Объявляет — const TArray<uint8>& RepData = RepDataArray[HandleIndex];
23       Записывает в Result значение FString::FromHexBlob(RepData.GetData(), RepData.Num())
27 Возвращает Result
```

<a id="sym-1237835"></a>

## UE::Online::FOnlineForeignAccountIdRegistry::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.cpp, строка 30 · function

```
FString UE::Online::FOnlineForeignAccountIdRegistry::ToLogString(const FAccountId & AccountId) const
```

AST · строки 30–51

```
32 Объявляет — FString Result;
33 Если (AccountId.IsValid())
35   Объявляет — const EOnlineServices HandleType = AccountId.GetOnlineServicesType();
36   Объявляет — const uint32 HandleIndex = AccountId.GetHandle() - 1;
37   Если (const FRepData* RepDataForServices = OnlineServicesToRepData.Find(HandleType))
39     Объявляет — const TArray<TArray<uint8>>& RepDataArray = RepDataForServices->RepDataArray;
40     Если (ensure(RepDataArray.IsValidIndex(HandleIndex)))
42       Объявляет — const TArray<uint8>& RepData = RepDataArray[HandleIndex];
43       Записывает в Result значение FString::Printf(TEXT("ForeignId=[Type=%d Handle=%d RepData=[%s]"), EnumToUnderlyingType(HandleType), HandleIndex, *FString::FromHexBlob(RepData.GetData(), RepData.Num()))
50 Возвращает Result
```

<a id="sym-1237836"></a>

## UE::Online::FOnlineForeignAccountIdRegistry::ToReplicationData

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.cpp, строка 53 · function

```
TArray<uint8> UE::Online::FOnlineForeignAccountIdRegistry::ToReplicationData(const FAccountId & AccountId) const
```

AST · строки 53–70

```
55 Объявляет — TArray<uint8> RepData;
56 Если (AccountId.IsValid())
58   Объявляет — const EOnlineServices HandleType = AccountId.GetOnlineServicesType();
59   Объявляет — const uint32 HandleIndex = AccountId.GetHandle() - 1;
60   Если (const FRepData* RepDataForServices = OnlineServicesToRepData.Find(AccountId.GetOnlineServicesType()))
62     Объявляет — const TArray<TArray<uint8>>& RepDataArray = RepDataForServices->RepDataArray;
63     Если (ensure(RepDataArray.IsValidIndex(HandleIndex)))
65       Записывает в RepData значение RepDataArray[HandleIndex]
69 Возвращает RepData
```

<a id="sym-1237837"></a>

## UE::Online::FOnlineForeignAccountIdRegistry::FromReplicationData

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.cpp, строка 72 · function

```
FAccountId UE::Online::FOnlineForeignAccountIdRegistry::FromReplicationData(EOnlineServices Services,const TArray<uint8> & RepData)
```

AST · строки 72–90

```
74 Объявляет — FAccountId AccountId;
75 Если (RepData.Num())
77   Объявляет — FRepData& RepDataForServices = OnlineServicesToRepData.FindOrAdd(Services);
78   Если (FAccountId* Found = RepDataForServices.RepDataToHandle.Find(RepData))
80     Записывает в AccountId значение *Found
82   Иначе
84     Вызывает RepDataForServices.RepDataArray.Add(RepData)
85     Записывает в AccountId значение FAccountId(Services, RepDataForServices.RepDataArray.Num())
86     Вызывает RepDataForServices.RepDataToHandle.Emplace(RepData, AccountId)
89 Возвращает AccountId
```

<a id="sym-1237838"></a>

## GetTypeHash

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.h, строка 17 · function

```
uint32 GetTypeHash(const TArray<uint8> & Array)
```

AST · строки 17–23

```
19 Объявляет — uint32 Seed = 0;
20 Перебор — for (const uint8& Elem : Array)
21   Обновляет Seed операцией ^= с GetTypeHash(Elem) + 0x9e3779b9 + (Seed << 6) + (Seed >> 2)
22 Возвращает Seed
```

<a id="sym-1237839"></a>

## UE::Online::FOnlineForeignAccountIdRegistry::ToString

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.h, строка 33 · prototype

```
FString UE::Online::FOnlineForeignAccountIdRegistry::ToString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237834)

<a id="sym-1237840"></a>

## UE::Online::FOnlineForeignAccountIdRegistry::ToLogString

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.h, строка 34 · prototype

```
FString UE::Online::FOnlineForeignAccountIdRegistry::ToLogString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237835)

<a id="sym-1237841"></a>

## UE::Online::FOnlineForeignAccountIdRegistry::ToReplicationData

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.h, строка 35 · prototype

```
TArray<uint8> UE::Online::FOnlineForeignAccountIdRegistry::ToReplicationData(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237836)

<a id="sym-1237842"></a>

## UE::Online::FOnlineForeignAccountIdRegistry::FromReplicationData

Source/Runtime/CoreOnline/Private/Online/CoreOnlinePrivate.h, строка 36 · prototype

```
FAccountId UE::Online::FOnlineForeignAccountIdRegistry::FromReplicationData(EOnlineServices Services,const TArray<uint8> & RepData)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237837)

<a id="sym-1237843"></a>

## NestedVariantToJson

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 13 · function

```
FString NestedVariantToJson(const FNestedVariantJson::FMapPtr & Map)
```

AST · строки 13–26

```
15 Объявляет — FString Result;
17 Если (!Map)
19   Возвращает Result
22 Объявляет — TSharedRef<FJsonWriter> Writer = FJsonWriterFactory::Create(&Result);
23 Вызывает verify(FJsonSerializerNestedVariant::Serialize(Map, Writer))
25 Возвращает Result
```

<a id="sym-1237844"></a>

## NestedVariantToJsonObject

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 28 · function

```
TSharedRef<FJsonObject> NestedVariantToJsonObject(const FNestedVariantJson::FMapRef & Map)
```

AST · строки 28–36

```
30 Объявляет — const FString& JsonStr = NestedVariantToJson(Map);
31 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JsonStr);
32 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
33 Вызывает verify(FJsonSerializer::Deserialize(Reader, JsonObject))
35 Возвращает JsonObject.ToSharedRef()
```

<a id="sym-1237845"></a>

## NestedVariantToJsonObject

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 38 · function

```
TSharedRef<FJsonObject> NestedVariantToJsonObject(const FNestedVariantJson::FMap & Map)
```

AST · строки 38–42

```
40 Объявляет — const FNestedVariantJson::FMapRef Ref = MakeShared<FNestedVariantJson::FMap>(Map);
41 Возвращает NestedVariantToJsonObject(Ref)
```

<a id="sym-1237846"></a>

## NestedVariantFromJson

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 44 · function

```
void NestedVariantFromJson(const char * InJson,FNestedVariantJson::FMapRef & Map)
```

AST · строки 44–59

```
46 Если (!InJson || strlen(InJson) == 0)
48   Завершает вызов без значения
51 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(UTF8_TO_TCHAR(InJson));
52 Объявляет — FNestedVariantJson::FMapPtr MapPtr;
53 Вызывает verify(FJsonSerializerNestedVariant::Deserialize(Reader, MapPtr))
55 Если (MapPtr.IsValid())
57   Вызывает Map->Append(MoveTemp(*MapPtr))
```

<a id="sym-1237847"></a>

## NestedVariantFromJson

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 61 · function

```
void NestedVariantFromJson(const char * InJson,FNestedVariantJson::FMap & Map)
```

AST · строки 61–66

```
63 Объявляет — FNestedVariantJson::FMapRef Ref = MakeShared<FNestedVariantJson::FMap>();
64 Вызывает NestedVariantFromJson(InJson, Ref)
65 Записывает в Map значение MoveTemp(*Ref)
```

<a id="sym-1237848"></a>

## NestedVariantFromJsonObject

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 68 · function

```
void NestedVariantFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject,FNestedVariantJson::FMapRef & Map)
```

AST · строки 68–75

```
70 Объявляет — FString JsonStr;
71 Объявляет — TSharedRef<FJsonWriter> Writer = FJsonWriterFactory::Create(&JsonStr);
72 Вызывает verify(FJsonSerializer::Serialize(JsonObject, Writer))
74 Вызывает NestedVariantFromJson(TCHAR_TO_UTF8(*JsonStr), Map)
```

<a id="sym-1237849"></a>

## NestedVariantFromJsonObject

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 77 · function

```
void NestedVariantFromJsonObject(const TSharedPtr<FJsonObject> & JsonObject,FNestedVariantJson::FMap & Map)
```

AST · строки 77–81

```
79 Объявляет — FNestedVariantJson::FMapRef Ref = MakeShared<FNestedVariantJson::FMap>(Map);
80 Возвращает NestedVariantFromJsonObject(JsonObject, Ref)
```

<a id="sym-1237850"></a>

## LexFromString

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 83 · function

```
void LexFromString(FNestedVariantJson::FMap & OutValue,const TCHAR * InString)
```

AST · строки 83–89

```
85 Объявляет — FNestedVariantJson::FMapRef OutValueRef = FNestedVariantJson::FMap::CreateVariant();
86 Вызывает NestedVariantFromJson(TCHAR_TO_UTF8(InString), OutValueRef)
88 Записывает в OutValue значение OutValueRef.Get()
```

<a id="sym-1237851"></a>

## FJsonSerializerPolicy_NestedVariant::GetValueFromState

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 91 · function

```
bool FJsonSerializerPolicy_NestedVariant::GetValueFromState(const FStackState & State,FValue & OutValue)
```

AST · строки 91–122

```
93 Выбор ветви — switch (State.Type)
95   Ветка EJson::Object
97     Если (State.Object.IsValid())
99       Вызывает OutValue.Set<FNestedVariantJson::FMapRef>(State.Object.ToSharedRef())
100       Возвращает true
103   Ветка EJson::Array
105     Если (State.Array.IsValid())
107       Вызывает OutValue.Set<FNestedVariantJson::FArrayRef>(State.Array.ToSharedRef())
108       Возвращает true
111   Ветка EJson::None
112   Ветка EJson::Null
113   Ветка EJson::String
114   Ветка EJson::Number
115   Ветка EJson::Boolean
116   Ветка default
118     Выходит из ближайшего цикла или switch — break;
121 Возвращает false
```

<a id="sym-1237852"></a>

## FJsonSerializerPolicy_NestedVariant::GetValueFromState

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 124 · function

```
bool FJsonSerializerPolicy_NestedVariant::GetValueFromState(const FStackState & State,FArrayOfValues & OutArray)
```

AST · строки 124–135

```
127 Если (State.Type != EJson::Array)
129   Возвращает false
132 Записывает в OutArray значение State.Array
134 Возвращает true
```

<a id="sym-1237853"></a>

## FJsonSerializerPolicy_NestedVariant::GetValueFromState

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 137 · function

```
bool FJsonSerializerPolicy_NestedVariant::GetValueFromState(const FStackState & State,FMapOfValues & OutMap)
```

AST · строки 137–148

```
140 Если (State.Type != EJson::Object)
142   Возвращает false
145 Записывает в OutMap значение State.Object
147 Возвращает true
```

<a id="sym-1237854"></a>

## FJsonSerializerPolicy_NestedVariant::ResetValue

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 150 · function

```
void FJsonSerializerPolicy_NestedVariant::ResetValue(FValue & OutValue)
```

AST · строки 150–153

```
152 Записывает в OutValue значение FValue()
```

<a id="sym-1237855"></a>

## FJsonSerializerPolicy_NestedVariant::ReadObjectStart

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 155 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadObjectStart(FStackState & State)
```

AST · строки 155–159

```
157 Записывает в State.Type значение EJson::Object
158 Записывает в State.Object значение FNestedVariantJson::FMap::CreateVariant()
```

<a id="sym-1237856"></a>

## FJsonSerializerPolicy_NestedVariant::ReadObjectEnd

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 161 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadObjectEnd(FStackState & State,FValue & OutValue)
```

AST · строки 161–164

```
163 Вызывает OutValue.Set<FNestedVariantJson::FMapRef>(State.Object.ToSharedRef())
```

<a id="sym-1237857"></a>

## FJsonSerializerPolicy_NestedVariant::ReadArrayStart

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 166 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadArrayStart(FStackState & State)
```

AST · строки 166–170

```
168 Записывает в State.Type значение EJson::Array
169 Записывает в State.Array значение FNestedVariantJson::FArray::CreateVariant()
```

<a id="sym-1237858"></a>

## FJsonSerializerPolicy_NestedVariant::ReadArrayEnd

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 172 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadArrayEnd(FStackState & State,FValue & OutValue)
```

AST · строки 172–175

```
174 Вызывает OutValue.Set<FNestedVariantJson::FArrayRef>(State.Array.ToSharedRef())
```

<a id="sym-1237859"></a>

## FJsonSerializerPolicy_NestedVariant::ReadNull

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 177 · function

```
void FJsonSerializerPolicy_NestedVariant::ReadNull(FValue & OutValue)
```

AST · строки 177–179

```
178 Пустое тело функции.
```

<a id="sym-1237860"></a>

## FJsonSerializerPolicy_NestedVariant::AddValueToObject

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 181 · function

```
void FJsonSerializerPolicy_NestedVariant::AddValueToObject(FStackState & State,const FString & Identifier,FValue & NewValue)
```

Передаёт управление State.Object->Add с аргументами Identifier, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает State.Object->Add(Identifier, NewValue)
```

<a id="sym-1237861"></a>

## FJsonSerializerPolicy_NestedVariant::AddValueToArray

Source/Runtime/CoreOnline/Private/Online/NestedVariantJson.cpp, строка 186 · function

```
void FJsonSerializerPolicy_NestedVariant::AddValueToArray(FStackState & State,FValue & NewValue)
```

Передаёт управление State.Array->Add с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает State.Array->Add(NewValue)
```

<a id="sym-1237862"></a>

## FForeignIdRepTest::RunTest

Source/Runtime/CoreOnline/Private/Tests/CoreOnlineTests.cpp, строка 10 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FForeignIdRepTest,"System.Engine.Online.ForeignIdRepTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FForeignIdRepTest::RunTest(const FString & Parameters)
```

AST · строки 10–22

```
12 Объявляет — using namespace UE::Online;
13 Объявляет — const EOnlineServices Services = EOnlineServices::Apple;
14 Объявляет — const TArray<uint8> SourceRepData { 0, 1, 2, 3, 4, 5, 6, 7 };
16 Объявляет — FOnlineIdRegistryRegistry Registry;
17 Объявляет — const FAccountId AccountId = Registry.ToAccountId(Services, SourceRepData);
18 Объявляет — const TArray<uint8> RepData = Registry.ToReplicationData(AccountId);
19 Вызывает UTEST_EQUAL(TEXT(""), RepData, SourceRepData)
21 Возвращает true
```

<a id="sym-1237863"></a>

## FJoinabilitySettings::FJoinabilitySettings

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 69 · function

```
FJoinabilitySettings::FJoinabilitySettings()
```

AST · строки 69–78

```
69 Инициализирует — : SessionName(NAME_None), bPublicSearchable(false), bAllowInvites(false), bJoinViaPresence(false), bJoinViaPresenceFriendsOnly(false), MaxPlayers(0), MaxPartySize(0)
77 Пустое тело функции.
```

<a id="sym-1237864"></a>

## FJoinabilitySettings::operator ==

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 80 · function

```
bool FJoinabilitySettings::operator ==(const FJoinabilitySettings & Other) const
```

AST · строки 80–89

```
82 Возвращает SessionName == Other.SessionName && bPublicSearchable == Other.bPublicSearchable && bAllowInvites == Other.bAllowInvites && bJoinViaPresence == Other.bJoinViaPresence && bJoinViaPresenceFriendsOnly == Other.bJoinViaPresenceFriendsOnly && MaxPlayers == Other.MaxPlayers && MaxPartySize == Other.MaxPartySize
```

<a id="sym-1237865"></a>

## FJoinabilitySettings::operator !=

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 91 · function

```
bool FJoinabilitySettings::operator !=(const FJoinabilitySettings & Other) const
```

AST · строки 91–94

```
93 Возвращает !(FJoinabilitySettings::operator==(Other))
```

<a id="sym-1237866"></a>

## FUniqueNetId::FUniqueNetId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 106 · prototype

```
FUniqueNetId::FUniqueNetId()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237867"></a>

## FUniqueNetId::FUniqueNetId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 108 · prototype

```
FUniqueNetId::FUniqueNetId(const FUniqueNetId & Src)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237868"></a>

## FUniqueNetId::operator =

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 109 · prototype

```
FUniqueNetId & FUniqueNetId::operator =(const FUniqueNetId & Src)
```

Явное объявление · строки 109–109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1237869"></a>

## FUniqueNetId::Compare

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 111 · function

```
bool FUniqueNetId::Compare(const FUniqueNetId & Other) const
```

AST · строки 111–116

```
113 Возвращает (GetType() == Other.GetType() && GetSize() == Other.GetSize() && FMemory::Memcmp(GetBytes(), Other.GetBytes(), GetSize()) == 0)
```

<a id="sym-1237870"></a>

## FUniqueNetId::~FUniqueNetId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 120 · prototype

```
FUniqueNetId::~FUniqueNetId()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237871"></a>

## operator ==

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 125 · function

```
bool operator ==(const FUniqueNetId & Lhs,const FUniqueNetId & Rhs)
```

Возвращает результат Lhs.Compare с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Lhs.Compare(Rhs)
```

<a id="sym-1237872"></a>

## operator !=

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 130 · function

```
bool operator !=(const FUniqueNetId & Lhs,const FUniqueNetId & Rhs)
```

AST · строки 130–133

```
132 Возвращает !Lhs.Compare(Rhs)
```

<a id="sym-1237873"></a>

## FUniqueNetId::GetType

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 141 · function

```
FName FUniqueNetId::GetType() const
```

AST · строки 141–141

```
141 Возвращает NAME_None
```

<a id="sym-1237874"></a>

## FUniqueNetId::GetBytes

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 149 · prototype

```
const uint8 * FUniqueNetId::GetBytes() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237875"></a>

## FUniqueNetId::GetSize

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 156 · prototype

```
int32 FUniqueNetId::GetSize() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237876"></a>

## FUniqueNetId::IsValid

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 163 · prototype

```
bool FUniqueNetId::IsValid() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237877"></a>

## FUniqueNetId::ToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 170 · prototype

```
FString FUniqueNetId::ToString() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237878"></a>

## FUniqueNetId::ToDebugString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 178 · prototype

```
FString FUniqueNetId::ToDebugString() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237879"></a>

## FUniqueNetId::GetTypeHash

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 180 · function

```
uint32 FUniqueNetId::GetTypeHash() const
```

AST · строки 180–183

```
182 Возвращает CityHash32(reinterpret_cast<const char*>(GetBytes()), GetSize())
```

<a id="sym-1237880"></a>

## FUniqueNetId::GetHexEncodedString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 188 · function

```
FString FUniqueNetId::GetHexEncodedString() const
```

AST · строки 188–195

```
190 Если (GetSize() > 0 && GetBytes() != NULL)
192   Возвращает BytesToHex(GetBytes(), GetSize())
194 Возвращает FString()
```

<a id="sym-1237881"></a>

## GetTypeHash

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 197 · function

```
uint32 GetTypeHash(const FUniqueNetId & Value)
```

Возвращает результат Value.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает Value.GetTypeHash()
```

<a id="sym-1237882"></a>

## UE::Online::RegisterAliasForGameDefined

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 291 · prototype

```
void UE::Online::RegisterAliasForGameDefined(EOnlineServices Value,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237792)

<a id="sym-1237883"></a>

## UE::Online::LexToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 292 · prototype

```
const TCHAR * UE::Online::LexToString(EOnlineServices Value)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237793)

<a id="sym-1237884"></a>

## UE::Online::LexFromString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 293 · prototype

```
void UE::Online::LexFromString(EOnlineServices & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237794)

<a id="sym-1237885"></a>

## UE::Online::TEMP_ShouldUseEpicModularPlugins

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 300 · prototype

```
bool UE::Online::TEMP_ShouldUseEpicModularPlugins()
```

[Разбор связанной реализации](symbols-1238.md#sym-1237795)

Комментарий исходника

```
Temporary
Signals that the EOnlineServices::Epic monolithic plugins should not be used, and EOnlineServices::EpicAccount/EpicGame should be used instead.
This is a stepping stone to promoting the EOnlineServices::EpicAccount/EpicGame modular plugins and deprecating the monolithic ones.
```

<a id="sym-1237886"></a>

## UE::Online::TOnlineId::TOnlineId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 311 · prototype

```
UE::Online::TOnlineId::TOnlineId()
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237887"></a>

## UE::Online::TOnlineId::TOnlineId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 312 · function

```
UE::Online::TOnlineId::TOnlineId(EOnlineServices Type,uint32 Handle)
```

AST · строки 312–316

```
314 Вызывает check(Handle < 0xFF000000)
315 Записывает в Value значение (Handle & 0x00FFFFFF) | (uint32(Type) << 24)
```

<a id="sym-1237888"></a>

## UE::Online::TOnlineId::IsValid

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 318 · function

```
bool UE::Online::TOnlineId::IsValid() const
```

AST · строки 318–318

```
318 Возвращает GetHandle() != 0
```

<a id="sym-1237889"></a>

## UE::Online::TOnlineId::operator bool

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 319 · function

```
UE::Online::TOnlineId::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 319–319

```
319 Возвращает IsValid()
```

<a id="sym-1237890"></a>

## UE::Online::TOnlineId::GetOnlineServicesType

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 321 · function

```
EOnlineServices UE::Online::TOnlineId::GetOnlineServicesType() const
```

Возвращает результат EOnlineServices с аргументами Value >> 24. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает EOnlineServices(Value >> 24)
```

<a id="sym-1237891"></a>

## UE::Online::TOnlineId::GetHandle

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 322 · function

```
uint32 UE::Online::TOnlineId::GetHandle() const
```

AST · строки 322–322

```
322 Возвращает Value & 0x00FFFFFF
```

<a id="sym-1237892"></a>

## UE::Online::TOnlineId::operator ==

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 324 · function

```
bool UE::Online::TOnlineId::operator ==(const TOnlineId & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 324–324

```
324 Возвращает Value == Other.Value
```

<a id="sym-1237893"></a>

## UE::Online::TOnlineId::operator !=

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 325 · function

```
bool UE::Online::TOnlineId::operator !=(const TOnlineId & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 325–325

```
325 Возвращает Value != Other.Value
```

<a id="sym-1237894"></a>

## UE::Online::ToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 340 · prototype

```
FString UE::Online::ToString(const FAccountId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237822)

<a id="sym-1237895"></a>

## UE::Online::ToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 341 · prototype

```
FString UE::Online::ToString(const FOnlineSessionId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237823)

<a id="sym-1237896"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 348 · prototype

```
FString UE::Online::ToLogString(const FAccountId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237825)

<a id="sym-1237897"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 349 · prototype

```
FString UE::Online::ToLogString(const FLobbyId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237826)

<a id="sym-1237898"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 350 · prototype

```
FString UE::Online::ToLogString(const FOnlineSessionId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237827)

<a id="sym-1237899"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 351 · prototype

```
FString UE::Online::ToLogString(const FSessionInviteId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237828)

<a id="sym-1237900"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 352 · prototype

```
FString UE::Online::ToLogString(const FVerifiedAuthTicketId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237829)

<a id="sym-1237901"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 353 · prototype

```
FString UE::Online::ToLogString(const FVerifiedAuthSessionId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237830)

<a id="sym-1237902"></a>

## UE::Online::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 354 · prototype

```
FString UE::Online::ToLogString(const FLoginContinuationId & Id)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237831)

<a id="sym-1237903"></a>

## UE::Online::GetTypeHash

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 357 · function

```
uint32 UE::Online::GetTypeHash(const TOnlineId<IdType> & OnlineId)
```

AST · строки 357–361

```
359 Объявляет — using ::GetTypeHash;
360 Возвращает HashCombine(GetTypeHash(OnlineId.GetOnlineServicesType()), GetTypeHash(OnlineId.GetHandle()))
```

<a id="sym-1237904"></a>

## UE::Online::IOnlineIdRegistry::~IOnlineIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 367 · prototype

```
UE::Online::IOnlineIdRegistry::~IOnlineIdRegistry()
```

Явное объявление · строки 367–367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237905"></a>

## UE::Online::IOnlineIdRegistry::ToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 369 · prototype

```
FString UE::Online::IOnlineIdRegistry::ToString(const TOnlineId<IdType> & OnlineId) const
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237906"></a>

## UE::Online::IOnlineIdRegistry::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 370 · prototype

```
FString UE::Online::IOnlineIdRegistry::ToLogString(const TOnlineId<IdType> & OnlineId) const
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237907"></a>

## UE::Online::IOnlineIdRegistry::ToReplicationData

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 371 · prototype

```
TArray<uint8> UE::Online::IOnlineIdRegistry::ToReplicationData(const TOnlineId<IdType> & OnlineId) const
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237908"></a>

## UE::Online::IOnlineIdRegistry::FromReplicationData

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 372 · prototype

```
TOnlineId<IdType> UE::Online::IOnlineIdRegistry::FromReplicationData(const TArray<uint8> & ReplicationData)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237909"></a>

## UE::Online::IOnlineIdRegistry::FromStringData

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 373 · prototype

```
TOnlineId<IdType> UE::Online::IOnlineIdRegistry::FromStringData(const FString & StringData)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1237910"></a>

## UE::Online::FOnlineIdRegistryRegistry::Get

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 388 · prototype

```
FOnlineIdRegistryRegistry & UE::Online::FOnlineIdRegistryRegistry::Get()
```

[Разбор связанной реализации](symbols-1238.md#sym-1237796)

Комментарий исходника

```
Get the FOnlineIdRegistryRegistry singleton

@return The FOnlineIdRegistryRegistry singleton instance
```

<a id="sym-1237911"></a>

## UE::Online::FOnlineIdRegistryRegistry::TearDown

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 393 · prototype

```
void UE::Online::FOnlineIdRegistryRegistry::TearDown()
```

[Разбор связанной реализации](symbols-1238.md#sym-1237799)

Комментарий исходника

```
Tear down the singleton instance
```

<a id="sym-1237912"></a>

## UE::Online::FOnlineIdRegistryRegistry::RegisterAccountIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 402 · prototype

```
void UE::Online::FOnlineIdRegistryRegistry::RegisterAccountIdRegistry(EOnlineServices OnlineServices,IOnlineAccountIdRegistry * Registry,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237800)

Комментарий исходника

```
Register a registry for a given OnlineServices implementation and IOnlineAccountIdHandle type

@param OnlineServices Services that the registry is for
@param Registry the registry of online account ids
@param Priority Integer priority, allows an existing registry to be extended and registered with a higher priority so it is used instead
```

<a id="sym-1237913"></a>

## UE::Online::FOnlineIdRegistryRegistry::UnregisterAccountIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 410 · prototype

```
void UE::Online::FOnlineIdRegistryRegistry::UnregisterAccountIdRegistry(EOnlineServices OnlineServices,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237801)

Комментарий исходника

```
Unregister a previously registered Account Id registry

@param OnlineServices Services that the registry is for
@param Priority Integer priority, will be unregistered only if the priority matches the one that is registered
```

<a id="sym-1237914"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 413 · prototype

```
FString UE::Online::FOnlineIdRegistryRegistry::ToString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237802)

Комментарий исходника

```
TODO Might be worth these being templates
```

<a id="sym-1237915"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 414 · prototype

```
FString UE::Online::FOnlineIdRegistryRegistry::ToLogString(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237803)

<a id="sym-1237916"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToReplicationData

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 415 · prototype

```
TArray<uint8> UE::Online::FOnlineIdRegistryRegistry::ToReplicationData(const FAccountId & AccountId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237804)

<a id="sym-1237917"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToAccountId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 416 · prototype

```
FAccountId UE::Online::FOnlineIdRegistryRegistry::ToAccountId(EOnlineServices Services,const TArray<uint8> & RepData) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237805)

<a id="sym-1237918"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToAccountId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 417 · prototype

```
FAccountId UE::Online::FOnlineIdRegistryRegistry::ToAccountId(EOnlineServices Services,const FString & StringData) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237806)

<a id="sym-1237919"></a>

## UE::Online::FOnlineIdRegistryRegistry::GetAccountIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 419 · prototype

```
IOnlineAccountIdRegistry * UE::Online::FOnlineIdRegistryRegistry::GetAccountIdRegistry(EOnlineServices OnlineServices) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237807)

<a id="sym-1237920"></a>

## UE::Online::FOnlineIdRegistryRegistry::RegisterSessionIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 428 · prototype

```
void UE::Online::FOnlineIdRegistryRegistry::RegisterSessionIdRegistry(EOnlineServices OnlineServices,IOnlineSessionIdRegistry * Registry,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237808)

Комментарий исходника

```
Register a registry for a given OnlineServices implementation and IOnlineSessionIdHandle type

@param OnlineServices Services that the registry is for
@param Registry the registry of online session ids
@param Priority Integer priority, allows an existing registry to be extended and registered with a higher priority so it is used instead
```

<a id="sym-1237921"></a>

## UE::Online::FOnlineIdRegistryRegistry::UnregisterSessionIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 436 · prototype

```
void UE::Online::FOnlineIdRegistryRegistry::UnregisterSessionIdRegistry(EOnlineServices OnlineServices,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237809)

Комментарий исходника

```
Unregister a previously registered Session Id registry

@param OnlineServices Services that the registry is for
@param Priority Integer priority, will be unregistered only if the priority matches the one that is registered
```

<a id="sym-1237922"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 438 · prototype

```
FString UE::Online::FOnlineIdRegistryRegistry::ToString(const FOnlineSessionId & SessionId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237810)

<a id="sym-1237923"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 439 · prototype

```
FString UE::Online::FOnlineIdRegistryRegistry::ToLogString(const FOnlineSessionId & SessionId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237811)

<a id="sym-1237924"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToReplicationData

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 440 · prototype

```
TArray<uint8> UE::Online::FOnlineIdRegistryRegistry::ToReplicationData(const FOnlineSessionId & SessionId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237812)

<a id="sym-1237925"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToSessionId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 441 · prototype

```
FOnlineSessionId UE::Online::FOnlineIdRegistryRegistry::ToSessionId(EOnlineServices Services,const TArray<uint8> & RepData) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237813)

<a id="sym-1237926"></a>

## UE::Online::FOnlineIdRegistryRegistry::GetSessionIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 443 · prototype

```
IOnlineSessionIdRegistry * UE::Online::FOnlineIdRegistryRegistry::GetSessionIdRegistry(EOnlineServices OnlineServices) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237814)

<a id="sym-1237927"></a>

## UE::Online::FOnlineIdRegistryRegistry::RegisterSessionInviteIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 452 · prototype

```
void UE::Online::FOnlineIdRegistryRegistry::RegisterSessionInviteIdRegistry(EOnlineServices OnlineServices,IOnlineSessionInviteIdRegistry * Registry,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237815)

Комментарий исходника

```
Register a registry for a given OnlineServices implementation and IOnlineSessionInviteIdHandle type

@param OnlineServices Services that the registry is for
@param Registry the registry of online session ids
@param Priority Integer priority, allows an existing registry to be extended and registered with a higher priority so it is used instead
```

<a id="sym-1237928"></a>

## UE::Online::FOnlineIdRegistryRegistry::UnregisterSessionInviteIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 460 · prototype

```
void UE::Online::FOnlineIdRegistryRegistry::UnregisterSessionInviteIdRegistry(EOnlineServices OnlineServices,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1238.md#sym-1237816)

Комментарий исходника

```
Unregister a previously registered Session Invite Id registry

@param OnlineServices Services that the registry is for
@param Priority Integer priority, will be unregistered only if the priority matches the one that is registered
```

<a id="sym-1237929"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToLogString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 462 · prototype

```
FString UE::Online::FOnlineIdRegistryRegistry::ToLogString(const FSessionInviteId & SessionInviteId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237817)

<a id="sym-1237930"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToReplicationData

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 463 · prototype

```
TArray<uint8> UE::Online::FOnlineIdRegistryRegistry::ToReplicationData(const FSessionInviteId & SessionInviteId) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237818)

<a id="sym-1237931"></a>

## UE::Online::FOnlineIdRegistryRegistry::ToSessionInviteId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 464 · prototype

```
FSessionInviteId UE::Online::FOnlineIdRegistryRegistry::ToSessionInviteId(EOnlineServices Services,const TArray<uint8> & RepData) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237819)

<a id="sym-1237932"></a>

## UE::Online::FOnlineIdRegistryRegistry::GetSessionInviteIdRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 466 · prototype

```
IOnlineSessionInviteIdRegistry * UE::Online::FOnlineIdRegistryRegistry::GetSessionInviteIdRegistry(EOnlineServices OnlineServices) const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237820)

<a id="sym-1237933"></a>

## UE::Online::FOnlineIdRegistryRegistry::FOnlineIdRegistryAndPriority::FOnlineIdRegistryAndPriority

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 473 · function

```
UE::Online::FOnlineIdRegistryRegistry::FOnlineIdRegistryAndPriority::FOnlineIdRegistryAndPriority(IOnlineIdRegistry<IdType> * InRegistry,int32 InPriority)
```

AST · строки 473–474

```
474 Инициализирует — : Registry(InRegistry), Priority(InPriority)
474 Пустое тело функции.
```

<a id="sym-1237934"></a>

## UE::Online::FOnlineIdRegistryRegistry::FOnlineIdRegistryAndPriority::~FOnlineIdRegistryAndPriority

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 476 · prototype

```
UE::Online::FOnlineIdRegistryRegistry::FOnlineIdRegistryAndPriority::~FOnlineIdRegistryAndPriority()
```

Явное объявление · строки 476–476

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237935"></a>

## UE::Online::FOnlineIdRegistryRegistry::~FOnlineIdRegistryRegistry

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 497 · prototype

```
UE::Online::FOnlineIdRegistryRegistry::~FOnlineIdRegistryRegistry()
```

[Разбор связанной реализации](symbols-1238.md#sym-1237798)

<a id="sym-1237936"></a>

## FUniqueNetIdWrapper::FUniqueNetIdWrapper

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 509 · prototype

```
FUniqueNetIdWrapper::FUniqueNetIdWrapper()
```

Явное объявление · строки 509–509

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237937"></a>

## FUniqueNetIdWrapper::~FUniqueNetIdWrapper

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 510 · prototype

```
FUniqueNetIdWrapper::~FUniqueNetIdWrapper()
```

Явное объявление · строки 510–510

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1237938"></a>

## FUniqueNetIdWrapper::FUniqueNetIdWrapper

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 514 · function

```
FUniqueNetIdWrapper::FUniqueNetIdWrapper(const FUniqueNetIdRef & InUniqueNetId)
```

AST · строки 514–517

```
516 Вызывает Variant.Emplace<FUniqueNetIdPtr>(InUniqueNetId)
```

<a id="sym-1237939"></a>

## FUniqueNetIdWrapper::FUniqueNetIdWrapper

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 519 · function

```
FUniqueNetIdWrapper::FUniqueNetIdWrapper(const FUniqueNetIdPtr & InUniqueNetId)
```

AST · строки 519–522

```
521 Вызывает Variant.Emplace<FUniqueNetIdPtr>(InUniqueNetId)
```

<a id="sym-1237940"></a>

## FUniqueNetIdWrapper::FUniqueNetIdWrapper

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 524 · function

```
FUniqueNetIdWrapper::FUniqueNetIdWrapper(const FVariantType & InVariant)
```

AST · строки 524–527

```
525 Инициализирует — : Variant(InVariant)
526 Пустое тело функции.
```

<a id="sym-1237941"></a>

## FUniqueNetIdWrapper::FUniqueNetIdWrapper

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 529 · function

```
FUniqueNetIdWrapper::FUniqueNetIdWrapper(const UE::Online::FAccountId & AccountId)
```

AST · строки 529–532

```
531 Вызывает Variant.Emplace<UE::Online::FAccountId>(AccountId)
```

<a id="sym-1237942"></a>

## FUniqueNetIdWrapper::FUniqueNetIdWrapper

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 535 · function

```
FUniqueNetIdWrapper::FUniqueNetIdWrapper(const FUniqueNetId & InUniqueNetId)
```

AST · строки 535–538

```
537 Вызывает Variant.Emplace<FUniqueNetIdPtr>(InUniqueNetId.AsShared())
```

<a id="sym-1237943"></a>

## FUniqueNetIdWrapper::IsV1

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 540 · function

```
bool FUniqueNetIdWrapper::IsV1() const
```

AST · строки 540–543

```
542 Возвращает Variant.IsType<FUniqueNetIdPtr>()
```

<a id="sym-1237944"></a>

## FUniqueNetIdWrapper::GetV1

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 545 · function

```
FUniqueNetIdPtr FUniqueNetIdWrapper::GetV1() const
```

AST · строки 545–553

```
547 Объявляет — FUniqueNetIdPtr Result;
548 Если (ensure(IsV1()))
550   Записывает в Result значение Variant.Get<FUniqueNetIdPtr>()
552 Возвращает Result
```

<a id="sym-1237945"></a>

## FUniqueNetIdWrapper::GetV1Unsafe

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 556 · function

```
const FUniqueNetIdPtr & FUniqueNetIdWrapper::GetV1Unsafe() const
```

Границы Ctags · строки 556–559

```
558 Возвращает Variant.Get<FUniqueNetIdPtr>()
```

<a id="sym-1237946"></a>

## FUniqueNetIdWrapper::IsV2

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 561 · function

```
bool FUniqueNetIdWrapper::IsV2() const
```

AST · строки 561–564

```
563 Возвращает Variant.IsType<UE::Online::FAccountId>()
```

<a id="sym-1237947"></a>

## FUniqueNetIdWrapper::GetV2

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 566 · function

```
UE::Online::FAccountId FUniqueNetIdWrapper::GetV2() const
```

AST · строки 566–574

```
568 Объявляет — UE::Online::FAccountId Result;
569 Если (ensure(IsV2()))
571   Записывает в Result значение Variant.Get<UE::Online::FAccountId>()
573 Возвращает Result
```

<a id="sym-1237948"></a>

## FUniqueNetIdWrapper::GetV2Unsafe

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 577 · function

```
const UE::Online::FAccountId & FUniqueNetIdWrapper::GetV2Unsafe() const
```

Границы Ctags · строки 577–580

```
579 Возвращает Variant.Get<UE::Online::FAccountId>()
```

<a id="sym-1237949"></a>

## FUniqueNetIdWrapper::GetType

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 582 · function

```
FName FUniqueNetIdWrapper::GetType() const
```

AST · строки 582–590

```
584 Объявляет — FName Result = NAME_None;
585 Если (IsValid() && ensure(IsV1()))
587   Записывает в Result значение GetV1Unsafe()->GetType()
589 Возвращает Result
```

<a id="sym-1237950"></a>

## FUniqueNetIdWrapper::ToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 593 · prototype

```
FString FUniqueNetIdWrapper::ToString() const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237832)

Комментарий исходника

```
Convert this value to a string
```

<a id="sym-1237951"></a>

## FUniqueNetIdWrapper::ToDebugString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 596 · prototype

```
FString FUniqueNetIdWrapper::ToDebugString() const
```

[Разбор связанной реализации](symbols-1238.md#sym-1237833)

Комментарий исходника

```
Convert this value to a string with additional information
```

<a id="sym-1237952"></a>

## FUniqueNetIdWrapper::IsValid

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 599 · function

```
bool FUniqueNetIdWrapper::IsValid() const
```

AST · строки 599–611

```
601 Если (IsV1())
603   Объявляет — const FUniqueNetIdPtr& Ptr = GetV1Unsafe();
604   Возвращает Ptr.IsValid() && Ptr->IsValid()
606 Иначе
608   Объявляет — const UE::Online::FAccountId& AccountId = GetV2Unsafe();
609   Возвращает AccountId.IsValid()
```

<a id="sym-1237953"></a>

## FUniqueNetIdWrapper::SetUniqueNetId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 618 · function

```
void FUniqueNetIdWrapper::SetUniqueNetId(const FUniqueNetIdPtr & InUniqueNetId)
```

AST · строки 618–621

```
620 Вызывает Variant.Emplace<FUniqueNetIdPtr>(InUniqueNetId)
```

<a id="sym-1237954"></a>

## FUniqueNetIdWrapper::SetAccountId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 623 · function

```
void FUniqueNetIdWrapper::SetAccountId(const UE::Online::FAccountId & AccountId)
```

AST · строки 623–626

```
625 Вызывает Variant.Emplace<UE::Online::FAccountId>(AccountId)
```

<a id="sym-1237955"></a>

## FUniqueNetIdWrapper::GetUniqueNetId

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 629 · function

```
FUniqueNetIdPtr FUniqueNetIdWrapper::GetUniqueNetId() const
```

Возвращает результат GetV1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает GetV1()
```

<a id="sym-1237956"></a>

## FUniqueNetIdWrapper::operator *

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 637 · function

```
const FUniqueNetId & FUniqueNetIdWrapper::operator *() const
```

Границы Ctags · строки 637–640

```
639 Возвращает *GetV1()
```

<a id="sym-1237957"></a>

## FUniqueNetIdWrapper::operator ->

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 645 · function

```
const FUniqueNetId * FUniqueNetIdWrapper::operator ->() const
```

AST · строки 645–648

```
647 Возвращает GetV1().Get()
```

<a id="sym-1237958"></a>

## GetTypeHash

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 653 · function

```
uint32 GetTypeHash(const FUniqueNetIdWrapper & Value)
```

AST · строки 653–667

```
655 Если (Value.IsValid())
657   Если (Value.IsV1())
659     Возвращает GetTypeHash(*Value.GetV1Unsafe())
661   Иначе
663     Возвращает GetTypeHash(Value.GetV2Unsafe())
666 Возвращает INDEX_NONE
```

<a id="sym-1237959"></a>

## LexToString

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 669 · function

```
FString LexToString(const FUniqueNetIdWrapper & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает Value.ToString()
```

<a id="sym-1237960"></a>

## FUniqueNetIdWrapper::Invalid

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 674 · function

```
FUniqueNetIdWrapper FUniqueNetIdWrapper::Invalid()
```

AST · строки 674–678

```
676 Объявляет — static FUniqueNetIdWrapper InvalidId(nullptr);
677 Возвращает InvalidId
```

<a id="sym-1237961"></a>

## operator ==

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 680 · function

```
bool operator ==(const FUniqueNetIdWrapper & Lhs,const FUniqueNetIdWrapper & Rhs)
```

AST · строки 680–708

```
682 Объявляет — const bool bLhsValid = Lhs.IsValid();
683 Если (bLhsValid != Rhs.IsValid())
686   Возвращает false
688 Если (!bLhsValid)
691   Возвращает true
693 Если (Lhs.Variant.GetIndex() != Rhs.Variant.GetIndex())
696   Возвращает false
699 Если (Lhs.IsV1())
702   Возвращает *Lhs.GetV1Unsafe() == *Rhs.GetV1Unsafe()
704 Иначе
706   Возвращает Lhs.GetV2Unsafe() == Rhs.GetV2Unsafe()
```

<a id="sym-1237962"></a>

## operator !=

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 710 · function

```
bool operator !=(const FUniqueNetIdWrapper & Lhs,const FUniqueNetIdWrapper & Rhs)
```

AST · строки 710–713

```
712 Возвращает !(Lhs == Rhs)
```

<a id="sym-1237963"></a>

## operator ==

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 715 · function

```
bool operator ==(const FUniqueNetIdWrapper & Lhs,const FUniqueNetId & Rhs)
```

AST · строки 715–734

```
717 Объявляет — const bool bLhsValid = Lhs.IsValid();
718 Если (bLhsValid != Rhs.IsValid())
721   Возвращает false
723 Если (!bLhsValid)
726   Возвращает true
728 Если (!Lhs.IsV1())
731   Возвращает false
733 Возвращает *Lhs.GetV1Unsafe() == Rhs
```

<a id="sym-1237964"></a>

## operator !=

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 736 · function

```
bool operator !=(const FUniqueNetIdWrapper & Lhs,const FUniqueNetId & Rhs)
```

AST · строки 736–739

```
738 Возвращает !(Lhs == Rhs)
```

<a id="sym-1237965"></a>

## operator ==

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 741 · function

```
bool operator ==(const FUniqueNetId & Lhs,const FUniqueNetIdWrapper & Rhs)
```

Результат определяет оператор == для левого операнда Rhs и правого операнда Lhs.

AST · строки 741–744

```
743 Возвращает Rhs == Lhs
```

<a id="sym-1237966"></a>

## operator !=

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 746 · function

```
bool operator !=(const FUniqueNetId & Lhs,const FUniqueNetIdWrapper & Rhs)
```

Результат определяет оператор != для левого операнда Rhs и правого операнда Lhs.

AST · строки 746–749

```
748 Возвращает Rhs != Lhs
```

<a id="sym-1237967"></a>

## operator ==

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 752 · function

```
bool operator ==(const FUniqueNetIdWrapper & NetIdWrapper,TYPE_OF_NULLPTR)
```

AST · строки 752–755

```
754 Возвращает !NetIdWrapper.IsValid()
```

<a id="sym-1237968"></a>

## operator !=

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 757 · function

```
bool operator !=(const FUniqueNetIdWrapper & NetIdWrapper,TYPE_OF_NULLPTR)
```

Возвращает результат NetIdWrapper.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–760

```
759 Возвращает NetIdWrapper.IsValid()
```

<a id="sym-1237969"></a>

## operator ==

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 762 · function

```
bool operator ==(TYPE_OF_NULLPTR,const FUniqueNetIdWrapper & NetIdWrapper)
```

AST · строки 762–765

```
764 Возвращает !NetIdWrapper.IsValid()
```

<a id="sym-1237970"></a>

## operator !=

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 767 · function

```
bool operator !=(TYPE_OF_NULLPTR,const FUniqueNetIdWrapper & NetIdWrapper)
```

Возвращает результат NetIdWrapper.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает NetIdWrapper.IsValid()
```

<a id="sym-1237971"></a>

## TUniqueNetIdMapKeyFuncs::GetSetKey

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 781 · function

```
FUniqueNetIdRef TUniqueNetIdMapKeyFuncs::GetSetKey(TPair<FUniqueNetIdRef,ValueType> const & Element)
```

AST · строки 781–781

```
781 Возвращает Element.Key
```

<a id="sym-1237972"></a>

## TUniqueNetIdMapKeyFuncs::GetKeyHash

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 782 · function

```
uint32 TUniqueNetIdMapKeyFuncs::GetKeyHash(FUniqueNetIdRef const & Key)
```

Возвращает результат GetTypeHash с аргументами *Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–782

```
782 Возвращает GetTypeHash(*Key)
```

<a id="sym-1237973"></a>

## TUniqueNetIdMapKeyFuncs::Matches

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 783 · function

```
bool TUniqueNetIdMapKeyFuncs::Matches(FUniqueNetIdRef const & A,FUniqueNetIdRef const & B)
```

AST · строки 783–783

```
783 Возвращает (A == B) || (*A == *B)
```

<a id="sym-1237974"></a>

## FUniqueNetIdKeyFuncs::GetSetKey

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 791 · function

```
FUniqueNetIdRef FUniqueNetIdKeyFuncs::GetSetKey(FUniqueNetIdRef const & Element)
```

AST · строки 791–791

```
791 Возвращает Element
```

<a id="sym-1237975"></a>

## FUniqueNetIdKeyFuncs::GetKeyHash

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 792 · function

```
uint32 FUniqueNetIdKeyFuncs::GetKeyHash(FUniqueNetIdRef const & Key)
```

Возвращает результат GetTypeHash с аргументами *Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–792

```
792 Возвращает GetTypeHash(*Key)
```

<a id="sym-1237976"></a>

## FUniqueNetIdKeyFuncs::Matches

Source/Runtime/CoreOnline/Public/Online/CoreOnline.h, строка 793 · function

```
bool FUniqueNetIdKeyFuncs::Matches(FUniqueNetIdRef const & A,FUniqueNetIdRef const & B)
```

AST · строки 793–793

```
793 Возвращает (A == B) || (*A == *B)
```

<a id="sym-1237977"></a>

## TVariantArray::CreateVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 62 · function

```
TSharedRef<TVariantArray<ValueTypes...>> TVariantArray::CreateVariant()
```

AST · строки 62–65

```
64 Возвращает MakeShared<TVariantArray<ValueTypes...>>()
```

<a id="sym-1237978"></a>

## TVariantArray::AddVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 68 · function

```
VariantValueType & TVariantArray::AddVariant(ValueType && Value)
```

Границы Ctags · строки 68–71

```
70 Возвращает ArrayType::Emplace_GetRef(VariantType(TInPlaceType<VariantValueType>(), Forward<ValueType>(Value))).template Get<VariantValueType>()
```

<a id="sym-1237979"></a>

## TVariantArray::AddVariantArray

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 74 · function

```
void TVariantArray::AddVariantArray(const TArray<ValueType> & Array)
```

AST · строки 74–80

```
76 Перебор — for (const ValueType& Value : Array)
78   Вызывает AddVariant(Value)
```

<a id="sym-1237980"></a>

## TVariantArray::GetVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 83 · function

```
bool TVariantArray::GetVariant(ArrayType::SizeType Index,TSharedPtr<ValueType> & OutValue) const
```

AST · строки 83–95

```
85 Если (Index >= 0 && Index < ArrayType::Num())
87   Если (ArrayType::operator[](Index).template IsType<TSharedRef<ValueType>>())
89     Записывает в OutValue значение ArrayType::operator[](Index).template Get<TSharedRef<ValueType>>()
90     Возвращает true
94 Возвращает false
```

<a id="sym-1237981"></a>

## TVariantArray::GetVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 98 · function

```
bool TVariantArray::GetVariant(ArrayType::SizeType Index,ValueType & OutValue) const
```

AST · строки 98–110

```
100 Если (Index >= 0 && Index < ArrayType::Num())
102   Если (ArrayType::operator[](Index).template IsType<ValueType>())
104     Записывает в OutValue значение ArrayType::operator[](Index).template Get<ValueType>()
105     Возвращает true
109 Возвращает false
```

<a id="sym-1237982"></a>

## TVariantArray::GetVariantArray

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 113 · function

```
bool TVariantArray::GetVariantArray(TArray<ValueType> & OutValue) const
```

AST · строки 113–125

```
115 Вызывает OutValue.Reserve(ArrayType::Num())
116 Цикл — for (int32 Index = 0; Index < ArrayType::Num(); Index++)
118   Если (ArrayType::operator[](Index).template IsType<ValueType>())
120     Вызывает OutValue.Add(ArrayType::operator[](Index).template Get<ValueType>())
124 Возвращает ArrayType::Num() == OutValue.Num()
```

<a id="sym-1237983"></a>

## TVariantMap::CreateVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 136 · function

```
TSharedRef<TVariantMap<KeyType,ValueTypes...>> TVariantMap::CreateVariant()
```

AST · строки 136–139

```
138 Возвращает MakeShared<TVariantMap<KeyType, ValueTypes...>>()
```

<a id="sym-1237984"></a>

## TVariantMap::AddVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 142 · function

```
VariantValueType & TVariantMap::AddVariant(AddKeyType && Key,ValueType && Value)
```

Границы Ctags · строки 142–145

```
144 Возвращает MapType::Emplace(Forward<AddKeyType>(Key), VariantType(TInPlaceType<VariantValueType>(), Forward<ValueType>(Value))).template Get<VariantValueType>()
```

<a id="sym-1237985"></a>

## TVariantMap::AddVariantMap

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 148 · function

```
void TVariantMap::AddVariantMap(const TMap<KeyType,ValueType> & Map)
```

AST · строки 148–154

```
150 Перебор — for (const TPair<KeyType, ValueType>& Pair : Map)
152   Вызывает AddVariant(Pair.Key, Pair.Value)
```

<a id="sym-1237986"></a>

## TVariantMap::GetVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 157 · function

```
bool TVariantMap::GetVariant(const GetKeyType & Key,TSharedPtr<ValueType> & OutValue) const
```

AST · строки 157–169

```
159 Если (const VariantType* Attribute = MapType::Find(Key))
161   Если (Attribute->template IsType<TSharedRef<ValueType>>())
163     Записывает в OutValue значение Attribute->template Get<TSharedRef<ValueType>>()
164     Возвращает true
168 Возвращает false
```

<a id="sym-1237987"></a>

## TVariantMap::GetVariant

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 172 · function

```
bool TVariantMap::GetVariant(const GetKeyType & Key,ValueType & OutValue) const
```

AST · строки 172–184

```
174 Если (const VariantType* Attribute = MapType::Find(Key))
176   Если (Attribute->template IsType<ValueType>())
178     Записывает в OutValue значение Attribute->template Get<ValueType>()
179     Возвращает true
183 Возвращает false
```

<a id="sym-1237988"></a>

## TVariantMap::GetVariantMap

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 187 · function

```
bool TVariantMap::GetVariantMap(TMap<KeyType,ValueType> & OutValue) const
```

AST · строки 187–199

```
189 Вызывает OutValue.Reserve(MapType::Num())
190 Перебор — for (const TPair<KeyType, VariantType>& Pair : MapType::Pairs)
192   Если (Pair.Value.template IsType<ValueType>())
194     Вызывает OutValue.Add(Pair.Key, Pair.Value.template Get<ValueType>())
198 Возвращает MapType::Num() == OutValue.Num()
```

<a id="sym-1237989"></a>

## UE::Online::NestedVariant::MakeID

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 227 · function

```
FSingleType UE::Online::NestedVariant::MakeID(const void * InID)
```

AST · строки 227–230

```
229 Возвращает InID
```

<a id="sym-1237990"></a>

## UE::Online::NestedVariant::ContainsID

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 232 · function

```
bool UE::Online::NestedVariant::ContainsID(const FSingleVisit & VisitSet,FSingleType ID)
```

Возвращает результат VisitSet.Contains с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает VisitSet.Contains(ID)
```

<a id="sym-1237991"></a>

## UE::Online::NestedVariant::ToString

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 237 · function

```
FString UE::Online::NestedVariant::ToString(FSingleType InID)
```

AST · строки 237–240

```
239 Возвращает FString::Printf(TEXT("%p"), InID)
```

<a id="sym-1237992"></a>

## UE::Online::NestedVariant::MakeID

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 247 · function

```
FDualType UE::Online::NestedVariant::MakeID(const void * Left,const void * Right)
```

Возвращает результат MakeTuple с аргументами Left, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает MakeTuple(Left, Right)
```

<a id="sym-1237993"></a>

## UE::Online::NestedVariant::ContainsID

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 252 · function

```
bool UE::Online::NestedVariant::ContainsID(const FDualVisit & VisitSet,FDualType & ID)
```

AST · строки 252–256

```
255 Возвращает VisitSet.Contains(ID) || VisitSet.Contains(FDualType{ ID.Value, ID.Key })
```

<a id="sym-1237994"></a>

## UE::Online::NestedVariant::ToString

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 258 · function

```
FString UE::Online::NestedVariant::ToString(FDualType InPair)
```

AST · строки 258–261

```
260 Возвращает FString::Printf(TEXT("%p, %p"), InPair.Key, InPair.Value)
```

<a id="sym-1237995"></a>

## UE::Online::NestedVariant::TRecursionScope::TRecursionScope

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 272 · prototype

```
UE::Online::NestedVariant::TRecursionScope::TRecursionScope()
```

Явное объявление · строки 272–272

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1237996"></a>

## UE::Online::NestedVariant::TRecursionScope::TRecursionScope

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 274 · function

```
UE::Online::NestedVariant::TRecursionScope::TRecursionScope(TGuardType<VisitType> & InVisited,const void * InID)
```

AST · строки 274–277

```
274 Инициализирует — : Visited(InVisited), ID(MakeID(InID))
276 Вызывает Enter()
```

<a id="sym-1237997"></a>

## UE::Online::NestedVariant::TRecursionScope::TRecursionScope

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 279 · function

```
UE::Online::NestedVariant::TRecursionScope::TRecursionScope(TGuardType<VisitType> & InVisited,const void * InLeft,const void * InRight)
```

AST · строки 279–282

```
279 Инициализирует — : Visited(InVisited), ID(MakeID(InLeft, InRight))
281 Вызывает Enter()
```

<a id="sym-1237998"></a>

## UE::Online::NestedVariant::TRecursionScope::~TRecursionScope

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 284 · function

```
UE::Online::NestedVariant::TRecursionScope::~TRecursionScope()
```

AST · строки 284–291

```
287 Если (bSuccess)
289   Вызывает Visited.Remove(ID)
```

<a id="sym-1237999"></a>

## UE::Online::NestedVariant::TRecursionScope::operator bool

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 293 · function

```
UE::Online::NestedVariant::TRecursionScope::operator bool() const
```

Границы Ctags · строки 293–293

```
293 Возвращает bSuccess
```

<a id="sym-1238000"></a>

## UE::Online::NestedVariant::TRecursionScope::GetError

Source/Runtime/CoreOnline/Public/Online/NestedVariant.h, строка 295 · function

```
FString UE::Online::NestedVariant::TRecursionScope::GetError() const
```

AST · строки 295–312

```
297 Если (bSuccess)
299   Возвращает FString()
301 Иначе
303   Если (Visited.Num() >= MaxDepth)
305     Возвращает FString::Printf(TEXT("Max Depth Reached: %d!"), MaxDepth)
307   Иначе
309     Возвращает FString::Printf(TEXT("Duplicate scope: %s!"), *ToString(ID))
```

