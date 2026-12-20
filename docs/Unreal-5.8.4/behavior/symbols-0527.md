# Записи 526001–527000

[По модулям](README.md) · [Предыдущий том](symbols-0526.md) · [Следующий том](symbols-0528.md)

<a id="sym-526001"></a>

## UE::Mutable::Private::MeshVertexIdIteratorConst::operator +=

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 692 · function

```
void UE::Mutable::Private::MeshVertexIdIteratorConst::operator +=(int32 c)
```

AST · строки 692–700

```
694 Обновляет CurrentIdIndex операцией += с c
696 Если (BufferIterator.ptr())
698   Обновляет BufferIterator операцией += с c
```

<a id="sym-526002"></a>

## UE::Mutable::Private::MeshVertexIdIteratorConst::operator +

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 702 · function

```
MeshVertexIdIteratorConst UE::Mutable::Private::MeshVertexIdIteratorConst::operator +(int32 c) const
```

AST · строки 702–707

```
704 Объявляет — MeshVertexIdIteratorConst res = *this;
705 Обновляет res операцией += с c
706 Возвращает res
```

<a id="sym-526003"></a>

## UE::Mutable::Private::MeshVertexIdIteratorConst::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 709 · function

```
bool UE::Mutable::Private::MeshVertexIdIteratorConst::IsValid() const
```

Результат определяет оператор < для левого операнда CurrentIdIndex и правого операнда NumVertices.

AST · строки 709–712

```
711 Возвращает CurrentIdIndex < NumVertices
```

<a id="sym-526004"></a>

## UE::Mutable::Private::MeshVertexIdIteratorConst::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 714 · function

```
uint64 UE::Mutable::Private::MeshVertexIdIteratorConst::Get() const
```

AST · строки 714–740

```
716 Вызывает check(CurrentIdIndex < NumVertices)
718 Выбор ветви — switch (BufferIterator.GetFormat())
720   Ветка EMeshBufferFormat::UInt32
723     Возвращает MeshIDPrefix | uint64(*reinterpret_cast<const uint32*>(BufferIterator.ptr()))
725   Ветка EMeshBufferFormat::UInt64
727     Возвращает *reinterpret_cast<const uint64*>(BufferIterator.ptr())
729   Ветка EMeshBufferFormat::None
732     Возвращает MeshIDPrefix | uint64(CurrentIdIndex)
734   Ветка default
736     Вызывает unimplemented()
737     Возвращает FMesh::InvalidVertexId
```

<a id="sym-526005"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 50 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FConstantResourceIndex)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526006"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 81 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FRomDataRuntime)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526007"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 88 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FRomDataCompile)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526008"></a>

## UE::Mutable::Private::AppendCode

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 92 · function

```
void UE::Mutable::Private::AppendCode(TArray<uint8> & ByteCode,const DATA & Data)
```

AST · строки 92–97

```
94 Объявляет — int32 Pos = ByteCode.Num();
95 Вызывает ByteCode.SetNum(Pos + sizeof(DATA), EAllowShrinking::No)
96 Вызывает FMemory::Memcpy(&ByteCode[Pos], &Data, sizeof(DATA))
```

<a id="sym-526009"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 110 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FImageLODRange)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526010"></a>

## UE::Mutable::Private::FMeshContentRange::GetContentFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 126 · function

```
EMeshContentFlags UE::Mutable::Private::FMeshContentRange::GetContentFlags() const
```

AST · строки 126–131

```
128 Возвращает static_cast<EMeshContentFlags>( (FirstIndex_ContentFlags >> FirstIndexMaxBits) & ((1 << ContentFlagsMaxBits) - 1))
```

<a id="sym-526011"></a>

## UE::Mutable::Private::FMeshContentRange::GetFirstIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 133 · function

```
uint32 UE::Mutable::Private::FMeshContentRange::GetFirstIndex() const
```

AST · строки 133–136

```
135 Возвращает FirstIndex_ContentFlags & FirstIndexBitMask
```

<a id="sym-526012"></a>

## UE::Mutable::Private::FMeshContentRange::SetContentFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 138 · function

```
void UE::Mutable::Private::FMeshContentRange::SetContentFlags(EMeshContentFlags ContentFlags)
```

AST · строки 138–145

```
140 Вызывает check(uint32(ContentFlags) < (1 << ContentFlagsMaxBits))
142 Записывает в FirstIndex_ContentFlags значение (FirstIndex_ContentFlags & FirstIndexBitMask) | ((uint32(ContentFlags) << FirstIndexMaxBits))
```

<a id="sym-526013"></a>

## UE::Mutable::Private::FMeshContentRange::SetFirstIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 147 · function

```
void UE::Mutable::Private::FMeshContentRange::SetFirstIndex(uint32 FirstIndex)
```

AST · строки 147–154

```
149 Вызывает check(FirstIndex < ((1 << FirstIndexMaxBits)))
151 Записывает в FirstIndex_ContentFlags значение (FirstIndex_ContentFlags & ~FirstIndexBitMask) | (FirstIndex & FirstIndexBitMask)
```

<a id="sym-526014"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 157 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FMeshContentRange)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526015"></a>

## UE::Mutable::Private::FProgram::FProgram

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 162 · prototype

```
UE_API UE::Mutable::Private::FProgram::FProgram()
```

[Разбор связанной реализации](symbols-0528.md#sym-527946)

<a id="sym-526016"></a>

## UE::Mutable::Private::FProgram::FState::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 190 · prototype

```
void UE::Mutable::Private::FProgram::FState::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527947)

<a id="sym-526017"></a>

## UE::Mutable::Private::FProgram::FState::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 193 · prototype

```
void UE::Mutable::Private::FProgram::FState::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527948)

<a id="sym-526018"></a>

## UE::Mutable::Private::FProgram::FState::IsDynamic

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 198 · prototype

```
uint64 UE::Mutable::Private::FProgram::FState::IsDynamic(FOperation::ADDRESS At) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527949)

Комментарий исходника

```
Returns the mask of parameters (from the runtime parameter list of this state) including the parameters that 
are relevant for the dynamic resource at the given address.
```

<a id="sym-526019"></a>

## UE::Mutable::Private::FProgram::FState::IsUpdateCache

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 201 · prototype

```
bool UE::Mutable::Private::FProgram::FState::IsUpdateCache(FOperation::ADDRESS at) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527950)

<a id="sym-526020"></a>

## UE::Mutable::Private::FProgram::FState::AddUpdateCache

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 204 · prototype

```
void UE::Mutable::Private::FProgram::FState::AddUpdateCache(FOperation::ADDRESS At)
```

[Разбор связанной реализации](symbols-0528.md#sym-527951)

<a id="sym-526021"></a>

## UE::Mutable::Private::FProgram::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 323 · prototype

```
UE_API void UE::Mutable::Private::FProgram::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527952)

<a id="sym-526022"></a>

## UE::Mutable::Private::FProgram::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 325 · prototype

```
void UE::Mutable::Private::FProgram::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527953)

<a id="sym-526023"></a>

## UE::Mutable::Private::FProgram::PostLoad

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 327 · prototype

```
void UE::Mutable::Private::FProgram::PostLoad()
```

[Разбор связанной реализации](symbols-0528.md#sym-527954)

<a id="sym-526024"></a>

## UE::Mutable::Private::FProgram::LogHistogram

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 330 · prototype

```
void UE::Mutable::Private::FProgram::LogHistogram() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527955)

Комментарий исходника

```
Debug method that logs the top used instruction types.
```

<a id="sym-526025"></a>

## UE::Mutable::Private::FProgram::GetRomSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 332 · prototype

```
UE_API uint32 UE::Mutable::Private::FProgram::GetRomSize(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527997)

<a id="sym-526026"></a>

## UE::Mutable::Private::FProgram::GetRomCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 334 · prototype

```
UE_API int32 UE::Mutable::Private::FProgram::GetRomCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527995)

<a id="sym-526027"></a>

## UE::Mutable::Private::FProgram::GetRomSourceId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 337 · prototype

```
UE_API uint32 UE::Mutable::Private::FProgram::GetRomSourceId(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527996)

<a id="sym-526028"></a>

## UE::Mutable::Private::FProgram::GetRomDataType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 340 · prototype

```
UE_API ERomDataType UE::Mutable::Private::FProgram::GetRomDataType(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527998)

<a id="sym-526029"></a>

## UE::Mutable::Private::FProgram::IsRomHighRes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 342 · prototype

```
UE_API bool UE::Mutable::Private::FProgram::IsRomHighRes(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527999)

<a id="sym-526030"></a>

## UE::Mutable::Private::FProgram::GetConstantImageRomId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 348 · prototype

```
UE_API int32 UE::Mutable::Private::FProgram::GetConstantImageRomId(int32 ConstantImageIndex,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-528000)

Комментарий исходника

```
Returns the ConstantImageIndex LODIndex rom id. In case ConstantImageIndex does not have LODIndex 
returns -1.
```

<a id="sym-526031"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 351 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TManagedPtr<const FLayout> & Layout)
```

[Разбор связанной реализации](symbols-0528.md#sym-527956)

<a id="sym-526032"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 353 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TManagedPtr<const FSkeleton> & Skeleton)
```

[Разбор связанной реализации](symbols-0528.md#sym-527957)

<a id="sym-526033"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 355 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TManagedPtr<const FPhysicsBody> & PhysicsBody)
```

[Разбор связанной реализации](symbols-0528.md#sym-527958)

<a id="sym-526034"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 357 · prototype

```
UE_API uint32 UE::Mutable::Private::FProgram::AddConstant(const FMeshSocket & Socket)
```

[Разбор связанной реализации](symbols-0528.md#sym-527960)

<a id="sym-526035"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 359 · prototype

```
UE_API FOperation::CONSTANT_LIST_UINT32 UE::Mutable::Private::FProgram::AddConstant(const TArray<FMeshSocket> & Sockets)
```

[Разбор связанной реализации](symbols-0528.md#sym-527961)

<a id="sym-526036"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 361 · prototype

```
UE_API FOperation::CONSTANT_STRING UE::Mutable::Private::FProgram::AddConstant(const FString & Str)
```

[Разбор связанной реализации](symbols-0528.md#sym-527962)

<a id="sym-526037"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 363 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TArray<uint32> & UInt32List)
```

[Разбор связанной реализации](symbols-0528.md#sym-527965)

<a id="sym-526038"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 365 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TArray<int32> & Int32List)
```

[Разбор связанной реализации](symbols-0528.md#sym-527966)

<a id="sym-526039"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 367 · prototype

```
UE_API FOperation::CONSTANT_LIST_UINT64 UE::Mutable::Private::FProgram::AddConstant(const TArray<uint64> & UInt64List)
```

[Разбор связанной реализации](symbols-0528.md#sym-527967)

<a id="sym-526040"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 369 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TArray<FString> & StringList)
```

[Разбор связанной реализации](symbols-0528.md#sym-527968)

<a id="sym-526041"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 371 · prototype

```
UE_API FOperation::CONSTANT_NAME UE::Mutable::Private::FProgram::AddConstant(const FName & InName)
```

[Разбор связанной реализации](symbols-0528.md#sym-527963)

<a id="sym-526042"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 373 · prototype

```
UE_API FOperation::CONSTANT_LIST_UINT32 UE::Mutable::Private::FProgram::AddConstant(const TArray<FName> & NameList)
```

[Разбор связанной реализации](symbols-0528.md#sym-527964)

<a id="sym-526043"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 375 · prototype

```
UE_API FOperation::CONSTANT_MATRIX UE::Mutable::Private::FProgram::AddConstant(const FMatrix44f & Constant)
```

[Разбор связанной реализации](symbols-0528.md#sym-527969)

<a id="sym-526044"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 377 · prototype

```
UE_API FOperation::CONSTANT_SHAPE UE::Mutable::Private::FProgram::AddConstant(const FShape & Constant)
```

[Разбор связанной реализации](symbols-0528.md#sym-527970)

<a id="sym-526045"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 379 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const FProjector & Constant)
```

[Разбор связанной реализации](symbols-0528.md#sym-527971)

<a id="sym-526046"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 381 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const FRichCurve & Constant)
```

[Разбор связанной реализации](symbols-0528.md#sym-527972)

<a id="sym-526047"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 383 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TManagedPtr<const FMaterial> & Material)
```

[Разбор связанной реализации](symbols-0528.md#sym-527973)

<a id="sym-526048"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 385 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TArray<float> & FloatList)
```

[Разбор связанной реализации](symbols-0528.md#sym-527974)

<a id="sym-526049"></a>

## UE::Mutable::Private::FProgram::AddConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 387 · prototype

```
UE_API FOperation::ADDRESS UE::Mutable::Private::FProgram::AddConstant(const TArray<bool> & BoolList)
```

[Разбор связанной реализации](symbols-0528.md#sym-527975)

<a id="sym-526050"></a>

## UE::Mutable::Private::FProgram::GetOpType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 391 · prototype

```
UE_API EOpType UE::Mutable::Private::FProgram::GetOpType(FOperation::ADDRESS At) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527976)

<a id="sym-526051"></a>

## UE::Mutable::Private::FProgram::GetOpArgs

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 394 · function

```
ARGS UE::Mutable::Private::FProgram::GetOpArgs(FOperation::ADDRESS Address) const
```

AST · строки 394–402

```
396 Объявляет — ARGS Result;
398 Объявляет — uint32 ArgsByteCodeOffset = GetAddressByteCodeOffset(Address) + sizeof(EOpType);
399 Вызывает FMemory::Memcpy(&Result, &ByteCode[ArgsByteCodeOffset], sizeof(ARGS))
401 Возвращает Result
```

<a id="sym-526052"></a>

## UE::Mutable::Private::FProgram::SetOpArgs

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 405 · function

```
void UE::Mutable::Private::FProgram::SetOpArgs(FOperation::ADDRESS Address,const ARGS & Args)
```

AST · строки 405–409

```
407 Объявляет — uint32 ArgsByteCodeOffset = GetAddressByteCodeOffset(Address) + sizeof(EOpType);
408 Вызывает FMemory::Memcpy(&ByteCode[ArgsByteCodeOffset], &Args, sizeof(ARGS))
```

<a id="sym-526053"></a>

## UE::Mutable::Private::FProgram::GetOpArgsPointer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 411 · prototype

```
UE_API const uint8 * UE::Mutable::Private::FProgram::GetOpArgsPointer(FOperation::ADDRESS Address) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527977)

<a id="sym-526054"></a>

## UE::Mutable::Private::FProgram::GetOpArgsPointer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 413 · prototype

```
uint8 * UE::Mutable::Private::FProgram::GetOpArgsPointer(FOperation::ADDRESS Address)
```

[Разбор связанной реализации](symbols-0528.md#sym-527978)

<a id="sym-526055"></a>

## UE::Mutable::Private::FModel::FModel

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 424 · prototype

```
UE_API UE::Mutable::Private::FModel::FModel()
```

[Разбор связанной реализации](symbols-0528.md#sym-527979)

<a id="sym-526056"></a>

## UE::Mutable::Private::FModel::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 426 · prototype

```
UE_API void UE::Mutable::Private::FModel::Serialise(const FModel *,FOutputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527980)

<a id="sym-526057"></a>

## UE::Mutable::Private::FModel::StaticUnserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 427 · prototype

```
UE_API TSharedPtr<FModel> UE::Mutable::Private::FModel::StaticUnserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527986)

<a id="sym-526058"></a>

## UE::Mutable::Private::FModel::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 429 · prototype

```
void UE::Mutable::Private::FModel::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527987)

<a id="sym-526059"></a>

## UE::Mutable::Private::FModel::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 431 · prototype

```
void UE::Mutable::Private::FModel::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527988)

<a id="sym-526060"></a>

## UE::Mutable::Private::FModel::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 438 · prototype

```
UE_API void UE::Mutable::Private::FModel::Serialise(FModel * Model,FModelWriter & Streamer,bool bDropData=false)
```

[Разбор связанной реализации](symbols-0528.md#sym-527983)

Комментарий исходника

```
Special serialise operation that serialises the data in separate "files". An object
with the ModelStreamer interface is responsible of storing this data and providing
the "file" concept. 
If bDropData is set to true, the rom data will be freed as it is serialized.
```

<a id="sym-526061"></a>

## UE::Mutable::Private::FModel::HasExternalData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 442 · prototype

```
UE_API bool UE::Mutable::Private::FModel::HasExternalData() const
```

Комментарий исходника

```
! Return true if the model has external data in other files. This kind of models will
! require data streaming when used.
```

<a id="sym-526062"></a>

## UE::Mutable::Private::FModel::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 447 · prototype

```
UE_API bool UE::Mutable::Private::FModel::IsValid() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527984)

Комментарий исходника

```
! Return true unless the streamed resources were destroyed, which could happen in the
! editor after recompiling the CO.
```

<a id="sym-526063"></a>

## UE::Mutable::Private::FModel::Invalidate

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 451 · prototype

```
UE_API void UE::Mutable::Private::FModel::Invalidate()
```

[Разбор связанной реализации](symbols-0528.md#sym-527985)

Комментарий исходника

```
! Invalidate the Model. Compiling a compiled CO will invalidate the model kept by previously
! generated resources, like streamed textures.
```

<a id="sym-526064"></a>

## UE::Mutable::Private::FModel::NewParameters

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 461 · prototype

```
UE_API TSharedPtr<FParameters> UE::Mutable::Private::FModel::NewParameters(TSharedPtr<const FModel> Model,const FParameters * OldParameters=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528001)

Комментарий исходника

```
! Create a set of new parameters of the model with the default values.
! If old parameters are provided, they will be reused when possible instead of the
! default values.
```

<a id="sym-526065"></a>

## UE::Mutable::Private::FModel::IsParameterMultidimensional

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 464 · prototype

```
UE_API bool UE::Mutable::Private::FModel::IsParameterMultidimensional(int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528002)

Комментарий исходника

```
Return true if the parameter is multi-dimensional
```

<a id="sym-526066"></a>

## UE::Mutable::Private::FModel::GetStateCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 467 · prototype

```
UE_API int32 UE::Mutable::Private::FModel::GetStateCount() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528003)

Комментарий исходника

```
! Get the number of states in the model.
```

<a id="sym-526067"></a>

## UE::Mutable::Private::FModel::GetStateName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 470 · prototype

```
UE_API const FString & UE::Mutable::Private::FModel::GetStateName(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528004)

Комментарий исходника

```
! Get a state name by state index from 0 to GetStateCount-1
```

<a id="sym-526068"></a>

## UE::Mutable::Private::FModel::FindState

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 473 · prototype

```
UE_API int32 UE::Mutable::Private::FModel::FindState(const FString & Name) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528005)

Комментарий исходника

```
! Find a state index by state name
```

<a id="sym-526069"></a>

## UE::Mutable::Private::FModel::GetStateParameterCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 476 · prototype

```
UE_API int32 UE::Mutable::Private::FModel::GetStateParameterCount(int32 StateIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528006)

Комментарий исходника

```
! Get the number of parameters available in a particular state.
```

<a id="sym-526070"></a>

## UE::Mutable::Private::FModel::GetStateParameterIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 480 · prototype

```
UE_API int32 UE::Mutable::Private::FModel::GetStateParameterIndex(int32 StateIndex,int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528007)

Комментарий исходника

```
! Get the index of one of the parameters in the given state. The index refers to the
! parameters in a FParameters object obtained from this model with NewParameters.
```

<a id="sym-526071"></a>

## UE::Mutable::Private::FModel::GetBoolDefaultValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 485 · prototype

```
UE_API bool UE::Mutable::Private::FModel::GetBoolDefaultValue(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527989)

Комментарий исходника

```
! Return the default value of a boolean parameter.
! \pre The parameter specified by index is a T_BOOL.
! \param Index Index of the parameter from 0 to GetCount()-1
```

<a id="sym-526072"></a>

## UE::Mutable::Private::FModel::GetIntDefaultValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 490 · prototype

```
UE_API int32 UE::Mutable::Private::FModel::GetIntDefaultValue(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527990)

Комментарий исходника

```
! Return the default value of a integer parameter.
! \pre The parameter specified by index is a T_INT.
! \param Index Index of the parameter from 0 to GetCount()-1
```

<a id="sym-526073"></a>

## UE::Mutable::Private::FModel::GetFloatDefaultValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 495 · prototype

```
UE_API float UE::Mutable::Private::FModel::GetFloatDefaultValue(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527991)

Комментарий исходника

```
! Return the default value of a float parameter.
! \pre The parameter specified by index is a T_FLOAT.
! \param Index Index of the parameter from 0 to GetCount()-1
```

<a id="sym-526074"></a>

## UE::Mutable::Private::FModel::GetColorDefaultValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 501 · prototype

```
UE_API void UE::Mutable::Private::FModel::GetColorDefaultValue(int32 Index,FVector4f & OutValue) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527992)

Комментарий исходника

```
! Return the default value of a color parameter.
! \pre The parameter specified by index is a T_FLOAT.
! \param Index Index of the parameter from 0 to GetCount()-1
! \param R,G,B Pointers to values where every resulting color channel will be stored
```

<a id="sym-526075"></a>

## UE::Mutable::Private::FModel::GetMatrixDefaultValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 506 · prototype

```
UE_API FMatrix44f UE::Mutable::Private::FModel::GetMatrixDefaultValue(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527993)

Комментарий исходника

```
! Return the default value of a color parameter.
! \pre The parameter specified by index is a T_FLOAT.
! \param Index Index of the parameter from 0 to GetCount()-1
```

<a id="sym-526076"></a>

## UE::Mutable::Private::FModel::GetProjectorDefaultValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 518 · prototype

```
UE_API void UE::Mutable::Private::FModel::GetProjectorDefaultValue(int32 Index,EProjectorType * OutProjectionType,FVector3f * OutPos,FVector3f * OutDir,FVector3f * OutUp,FVector3f * OutScale,float * OutProjectionAngle) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527994)

Комментарий исходника

```
! Return the default value of a projector parameter, as a 4x4 matrix. The matrix is supposed to be
! a linear transform in column-major.
! \pre The parameter specified by index is a T_PROJECTOR.
! \param Index Index of the parameter from 0 to GetCount()-1
! \param OutPos Pointer to where the object-space position coordinates of the projector will be stored.
! \param OutDir Pointer to where the object-space direction vector of the projector will be stored.
! \param OutUp Pointer to where the object-space vertically up direction vector
!         of the projector will be stored. This controls the "roll" angle of the
!         projector.
! \param OutScale Pointer to the projector-space scaling of the projector.
```

<a id="sym-526077"></a>

## UE::Mutable::Private::FModel::GetConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 524 · function

```
void UE::Mutable::Private::FModel::GetConstant(uint32 ConstantIndex,TManagedPtr<const FImage> & Result,int32 MipsToSkip,const TFunction<TManagedPtr<const FImage> (int32)> && RomsStreamed,const CreateImageFunc && CreateImage) const
```

AST с фрагментами · строки 524–689

```
526 Объявляет — const int32 NumLODs = Program.ConstantImages[ConstantIndex].LODCount;
528 Вызывает check(NumLODs > 0)
529 Объявляет — const int32 ReallySkippedLODs = FMath::Min(NumLODs - 1, MipsToSkip);
530 Объявляет — const int32 FirstLODIndexIndex = Program.ConstantImages[ConstantIndex].FirstIndex;
531 Объявляет — const int32 FirstTailLOD = Program.ConstantImages[ConstantIndex].LODCount - Program.ConstantImages[ConstantIndex].NumLODsInTail;
533 Объявляет — auto GetImageLOD = [&](FConstantResourceIndex Index) -> TManagedPtr<const FImage> { TManagedPtr<const FImage> Mip; if (!Index.Streamable) { if (Program.ConstantImageLODsPermanent.IsValidIndex(Index.Index)) { Mip = Program.ConstantImageLODsPermanent[Index.Index]; } } else { return RomsStreamed(Index.Index); } return Mip; };
553 Вызывает MUTABLE_CPUPROFILER_SCOPE(ComposeConstantImage)
555 Объявляет — TManagedPtr<FImage> ResultImage = nullptr;
557 Объявляет — int32 LOD = ReallySkippedLODs;
560 Цикл — for (; LOD <= FirstTailLOD; ++LOD)
562   Вызывает MUTABLE_CPUPROFILER_SCOPE(Search_FisrtValid)
563   Объявляет — TManagedPtr<const FImage> FirstValidLODImage = GetImageLOD(Program.ConstantImageLODIndices[FirstLODIndexIndex + LOD]);
565   Если (FirstValidLODImage)
567     Выходит из ближайшего цикла или switch — break;
571 Если (LOD < NumLODs)
573   Объявляет — int32 SizeX = Program.ConstantImages[ConstantIndex].ImageSizeX;
574   Объявляет — int32 SizeY = Program.ConstantImages[ConstantIndex].ImageSizeY;
576   Цикл — for (int32 I = 0; I < LOD; ++I)
578     Записывает в SizeX значение FMath::DivideAndRoundUp(SizeX, 2)
579     Записывает в SizeY значение FMath::DivideAndRoundUp(SizeY, 2)
582   Объявляет — EImageFormat Format = Program.ConstantImages[ConstantIndex].ImageFormat;
584   Записывает в ResultImage значение CreateImage(SizeX, SizeY, NumLODs - LOD, Format, EInitializationType::NotInitialized)
585   Записывает в ResultImage->Flags значение Program.ConstantImages[ConstantIndex].Flags
588 Вызывает check(ResultImage)
591 Объявляет — const bool bFormatNeedsDataResize = ResultImage->DataStorage.IsEmpty();
593 Объявляет — int32 DestLOD = 0;
595 Цикл — for (; LOD < FirstTailLOD; ++LOD, ++DestLOD)
597   Вызывает MUTABLE_CPUPROFILER_SCOPE(NonTailLODs)
598   Объявляет — TManagedPtr<const FImage> Image = GetImageLOD(Program.ConstantImageLODIndices[FirstLODIndexIndex + LOD]);
600   Если (!ensureAlwaysMsgf(Image, TEXT("Missing hi-res image rom.")))
602     Записывает в Result значение nullptr
603     Завершает вызов без значения
606   Если (bFormatNeedsDataResize)
608     Вызывает ResultImage->DataStorage.ResizeLOD(DestLOD, Image->DataStorage.GetLOD(0).Num())
611   Объявляет — TArrayView<uint8> ResultLODView = ResultImage->DataStorage.GetLOD(DestLOD);
612   Объявляет — TArrayView<const uint8> ImageLODView = Image->DataStorage.GetLOD(0);
614   Вызывает check(ResultLODView.Num() == ImageLODView.Num())
615   Вызывает FMemory::Memcpy(ResultLODView.GetData(), ImageLODView.GetData(), ResultLODView.Num())
620 Если (LOD < NumLODs)
622   Вызывает MUTABLE_CPUPROFILER_SCOPE(TailLODs)
623   Объявляет — TManagedPtr<const FImage> TailLODsImage = GetImageLOD(Program.ConstantImageLODIndices[FirstLODIndexIndex + FirstTailLOD]);
625   Если (!ensureAlwaysMsgf(TailLODsImage, TEXT("Missing tail image rom.")))
627     Записывает в Result значение nullptr
628     Завершает вызов без значения
631   Вызывает check(TailLODsImage->DataStorage.GetNumLODs() >= NumLODs - LOD)
633   Объявляет — int32 FirstTailImageTailLOD = FMath::Min( TailLODsImage->DataStorage.ComputeFirstCompactedTailLOD(), TailLODsImage->DataStorage.GetNumLODs());
637   Объявляет — int32 TailImageLOD = FMath::Max(0, ReallySkippedLODs - FirstTailLOD);
638   Цикл — for (; TailImageLOD < FirstTailImageTailLOD; ++TailImageLOD, ++LOD, ++DestLOD)
640     Вызывает MUTABLE_CPUPROFILER_SCOPE(TailLODCopy)
641     Если (bFormatNeedsDataResize)
643       Вызывает ResultImage->DataStorage.ResizeLOD(DestLOD, TailLODsImage->DataStorage.GetLOD(TailImageLOD).Num())
646     Объявляет — TArrayView<uint8> ResultLODView = ResultImage->DataStorage.GetLOD(DestLOD);
647     Объявляет — TArrayView<const uint8> ImageLODView = TailLODsImage->DataStorage.GetLOD(TailImageLOD);
649     Вызывает check(ResultLODView.Num() == ImageLODView.Num())
650     Вызывает FMemory::Memcpy(ResultLODView.GetData(), ImageLODView.GetData(), ResultLODView.Num())
653   Если (LOD < NumLODs)
655     Вызывает MUTABLE_CPUPROFILER_SCOPE(TailTailCopy)
656     Вызывает check(DestLOD >= ResultImage->DataStorage.ComputeFirstCompactedTailLOD())
657     Вызывает check(TailImageLOD >= TailLODsImage->DataStorage.ComputeFirstCompactedTailLOD())
659     Объявляет — TArrayView<const uint8> FirstTailLODView = TailLODsImage->DataStorage.GetLOD(TailImageLOD);
660     Объявляет — TArrayView<const uint8> LastTailLODView = TailLODsImage->DataStorage.GetLOD(TailLODsImage->DataStorage.GetNumLODs() - 1);
663     Объявляет — int64 NumBytesInTail = LastTailLODView.GetData() + LastTailLODView.Num() - FirstTailLODView.GetData();
664     Вызывает check(NumBytesInTail >= 0)
666     Если (bFormatNeedsDataResize)
668       Объявляет — const int32 NumLODsToResize = ResultImage->DataStorage.GetNumLODs() - DestLOD;
669       Вызывает check(NumLODsToResize == TailLODsImage->DataStorage.GetNumLODs() - TailImageLOD)
671       Вызывает ResultImage->DataStorage.GetInternalArray(DestLOD).Reserve(NumBytesInTail)
673       Цикл — for (int32 LODOffset = 0; LODOffset < NumLODsToResize; ++LODOffset)
675         Объявляет — int32 TailLODSizeInBytes = TailLODsImage->DataStorage.GetLOD(LODOffset + TailImageLOD).Num();
676         Вызывает ResultImage->DataStorage.ResizeLOD(LODOffset + DestLOD, TailLODSizeInBytes)
680     Объявляет — TArrayView<uint8> ResultLODView = ResultImage->DataStorage.GetLOD(DestLOD);
682     Вызывает check((int64)ResultImage->DataStorage.GetInternalArray(DestLOD).Num() >= NumBytesInTail)
683     Вызывает FMemory::Memcpy(ResultLODView.GetData(), FirstTailLODView.GetData(), NumBytesInTail)
687 Записывает в Result значение ResultImage
```

<a id="sym-526078"></a>

## UE::Mutable::Private::FModel::GetConstant::__anon4603ca020102

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 534 · function

```
TManagedPtr<const FImage> UE::Mutable::Private::FModel::GetConstant::__anon4603ca020102(FConstantResourceIndex Index)
```

Лямбда AST · строки 534–549

```
533 Захват лямбды — [&]
535 Объявляет — TManagedPtr<const FImage> Mip;
536 Если (!Index.Streamable)
538   Если (Program.ConstantImageLODsPermanent.IsValidIndex(Index.Index))
540     Записывает в Mip значение Program.ConstantImageLODsPermanent[Index.Index]
543 Иначе
545   Возвращает RomsStreamed(Index.Index)
548 Возвращает Mip
```

<a id="sym-526079"></a>

## UE::Mutable::Private::FModel::GetConstant

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 693 · function

```
void UE::Mutable::Private::FModel::GetConstant(uint32 MeshConstantIndex,int32 SkeletonConstantIndex,const TPassthroughObjectPtr<UClothingAssetBase> & ClothAsset,TManagedPtr<const FMesh> & OutMesh,EMeshContentFlags FilterContentFlags,const TFunction<TManagedPtr<const FMesh> (int32)> && RomsStreamed,CreateMeshFunc && CreateMesh) const
```

AST с фрагментами · строки 693–899

```
702 Вызывает MUTABLE_CPUPROFILER_SCOPE(GetConstant_Mesh)
704 Объявляет — FMeshContentRange MeshContentRange = Program.ConstantMeshes[MeshConstantIndex];
706 Объявляет — TManagedPtr<const FMesh> EmptyMesh = nullptr;
707 Объявляет — auto GetMeshAtResourceIndex = [&](FConstantResourceIndex ResourceIndex) -> TManagedPtr<const FMesh> { MUTABLE_CPUPROFILER_SCOPE(GetConstant_Mesh_GetMesh) if (!ResourceIndex.Streamable) { if (Program.ConstantMeshesPermanent.IsValidIndex(ResourceIndex.Index)) { return Program.ConstantMeshesPermanent[ResourceIndex.Index]; } if (!EmptyMesh) { EmptyMesh = MakeManaged<FMesh>(); } return EmptyMesh; } else { TManagedPtr<const FMesh> Found = RomsStreamed(ResourceIndex.Index); if (!Found) { Found = MakeManaged<FMesh>(); } return Found; } };
737 Объявляет — TManagedPtr<const FMesh> GeometryMesh = nullptr;
738 Объявляет — TManagedPtr<const FMesh> PoseMesh = nullptr;
739 Объявляет — TManagedPtr<const FMesh> PhysicsMesh = nullptr;
740 Объявляет — TManagedPtr<const FMesh> MetaDataMesh = nullptr;
742 Объявляет — int32 MeshRomCurrentIndex = MeshContentRange.GetFirstIndex();
743 Если (EnumHasAnyFlags(FilterContentFlags, EMeshContentFlags::GeometryData) && EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::GeometryData))
746   Объявляет — const FConstantResourceIndex ResourceIndex = Program.ConstantMeshContentIndices[MeshRomCurrentIndex];
747   Записывает в GeometryMesh значение GetMeshAtResourceIndex(ResourceIndex)
749 Обновляет MeshRomCurrentIndex операцией += с (int32)EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::GeometryData)
751 Если (EnumHasAnyFlags(FilterContentFlags, EMeshContentFlags::PoseData) && EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::PoseData))
754   Объявляет — const FConstantResourceIndex ResourceIndex = Program.ConstantMeshContentIndices[MeshRomCurrentIndex];
755   Записывает в PoseMesh значение GetMeshAtResourceIndex(ResourceIndex)
757 Обновляет MeshRomCurrentIndex операцией += с (int32)EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::PoseData)
759 Если (EnumHasAnyFlags(FilterContentFlags, EMeshContentFlags::PhysicsData) && EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::PhysicsData))
762   Объявляет — const FConstantResourceIndex ResourceIndex = Program.ConstantMeshContentIndices[MeshRomCurrentIndex];
763   Записывает в PhysicsMesh значение GetMeshAtResourceIndex(ResourceIndex)
765 Обновляет MeshRomCurrentIndex операцией += с (int32)EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::PhysicsData)
767 Если (EnumHasAnyFlags(FilterContentFlags, EMeshContentFlags::MetaData) && EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::MetaData))
770   Объявляет — const FConstantResourceIndex ResourceIndex = Program.ConstantMeshContentIndices[MeshRomCurrentIndex];
771   Записывает в MetaDataMesh значение GetMeshAtResourceIndex(ResourceIndex)
773 Обновляет MeshRomCurrentIndex операцией += с (int32)EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::MetaData)
775 Вызывает check(MeshRomCurrentIndex - MeshContentRange.GetFirstIndex() == FMath::CountBits((uint32)MeshContentRange.GetContentFlags()))
777 Объявляет — uint32 MeshBudgetReserve = 0;
778 Обновляет MeshBudgetReserve операцией += с GeometryMesh ? GeometryMesh->GetDataSize() : 0
779 Обновляет MeshBudgetReserve операцией += с PoseMesh ? PoseMesh->GetDataSize() : 0
780 Обновляет MeshBudgetReserve операцией += с PhysicsMesh ? PhysicsMesh->GetDataSize() : 0
781 Обновляет MeshBudgetReserve операцией += с MetaDataMesh ? MetaDataMesh->GetDataSize() : 0
783 Объявляет — TManagedPtr<FMesh> Result = nullptr;
784 Если (GeometryMesh)
786   Обновляет MUTABLE_CPUPROFILER_SCOPE(GetConstant_Mesh_Geoemtry) операцией Result = с CreateMesh(MeshBudgetReserve)
789   Вызывает Result->CopyFrom(*GeometryMesh)
792 Если (PoseMesh)
794   Вызывает MUTABLE_CPUPROFILER_SCOPE(GetConstant_Mesh_Pose)
796   Если (!Result)
798     Записывает в Result значение CreateMesh(MeshBudgetReserve)
799     Вызывает Result->CopyFrom(*PoseMesh)
801   Иначе
803     Записывает в Result->BonePoses значение PoseMesh->BonePoses
804     Записывает в Result->BoneMap значение PoseMesh->BoneMap
806     Перебор — for (const TPair<EMeshBufferType, FMeshBufferSet>& AdditionalBuffer : PoseMesh->AdditionalBuffers)
808       Объявляет — const bool bIsPoseBufferType = AdditionalBuffer.Key == EMeshBufferType::SkeletonDeformBinding;
811       Если (bIsPoseBufferType)
813         Вызывает Result->AdditionalBuffers.Emplace(AdditionalBuffer)
819 Если (PhysicsMesh)
821   Вызывает MUTABLE_CPUPROFILER_SCOPE(GetConstant_Mesh_Physics)
823   Если (!Result)
825     Записывает в Result значение CreateMesh(MeshBudgetReserve)
826     Вызывает Result->CopyFrom(*PhysicsMesh)
828   Иначе
830     Записывает в Result->PhysicsBody значение PhysicsMesh->PhysicsBody
832     Перебор — for (const TPair<EMeshBufferType, FMeshBufferSet>& AdditionalBuffer : PhysicsMesh->AdditionalBuffers)
834       Объявляет — const bool bIsPhysicsBufferType = AdditionalBuffer.Key == EMeshBufferType::PhysicsBodyDeformBinding || AdditionalBuffer.Key == EMeshBufferType::PhysicsBodyDeformSelection || AdditionalBuffer.Key == EMeshBufferType::PhysicsBodyDeformOffsets;
839       Если (bIsPhysicsBufferType)
841         Вызывает Result->AdditionalBuffers.Emplace(AdditionalBuffer)
846   Если (TManagedPtr<FPhysicsBody> PhysicsBody = ConstCastManagedPtr<FPhysicsBody>(Result->PhysicsBody))
848     Вызывает PhysicsBody->ConvertBoneIdsToNames(Program.ConstantNames)
852 Если (MetaDataMesh)
854   Вызывает MUTABLE_CPUPROFILER_SCOPE(GetConstant_Mesh_Metadata)
856   Если (!Result)
858     Записывает в Result значение CreateMesh(MeshBudgetReserve)
859     Вызывает Result->CopyFrom(*MetaDataMesh)
861   Иначе
864     Если (EnumHasAnyFlags(MeshContentRange.GetContentFlags(), EMeshContentFlags::GeometryData) && !EnumHasAnyFlags(FilterContentFlags, EMeshContentFlags::GeometryData))
867       Вызывает check(MetaDataMesh->VertexBuffers.IsDescriptor())
868       Вызывает check(MetaDataMesh->IndexBuffers.IsDescriptor())
870       Записывает в Result->VertexBuffers значение MetaDataMesh->VertexBuffers
871       Записывает в Result->IndexBuffers значение MetaDataMesh->IndexBuffers
872       Записывает в Result->Surfaces значение MetaDataMesh->Surfaces
873       Записывает в Result->ClothSections значение MetaDataMesh->ClothSections
876     Записывает в Result->GameplayTags значение MetaDataMesh->GameplayTags
877     Записывает в Result->SkeletonObjects значение MetaDataMesh->SkeletonObjects
878     Записывает в Result->AssetUserData значение MetaDataMesh->AssetUserData
879     Записывает в Result->AnimationSlots значение MetaDataMesh->AnimationSlots
880     Записывает в Result->Morph значение MetaDataMesh->Morph
884 Записывает в Result->MeshIDPrefix значение MeshContentRange.MeshIDPrefix
886 Если (Program.ConstantSkeletons.IsValidIndex(SkeletonConstantIndex))
888   Записывает в Result->Skeleton значение Program.ConstantSkeletons[SkeletonConstantIndex]
890   Вызывает Result->ConvertBoneIdsToIndices()
893 Если (Result->ClothSections.Num())
895   Записывает в Result->ClothSections[0].ClothingAsset значение ClothAsset
898 Записывает в OutMesh значение Result
```

<a id="sym-526080"></a>

## UE::Mutable::Private::FModel::GetConstant::__anon4603ca020202

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 708 · function

```
TManagedPtr<const FMesh> UE::Mutable::Private::FModel::GetConstant::__anon4603ca020202(FConstantResourceIndex ResourceIndex)
```

Лямбда AST с фрагментами · строки 708–735

```
707 Захват лямбды — [&]
709 Вызывает MUTABLE_CPUPROFILER_SCOPE(GetConstant_Mesh_GetMesh)
711 Если (!ResourceIndex.Streamable)
713   Если (Program.ConstantMeshesPermanent.IsValidIndex(ResourceIndex.Index))
715     Возвращает Program.ConstantMeshesPermanent[ResourceIndex.Index]
718   Если (!EmptyMesh)
720     Записывает в EmptyMesh значение MakeManaged<FMesh>()
723   Возвращает EmptyMesh
725 Иначе
727   Объявляет — TManagedPtr<const FMesh> Found = RomsStreamed(ResourceIndex.Index);
728   Если (!Found)
730     Записывает в Found значение MakeManaged<FMesh>()
733   Возвращает Found
```

<a id="sym-526081"></a>

## UE::Mutable::Private::FModel::GetProgram

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 901 · function

```
FProgram & UE::Mutable::Private::FModel::GetProgram()
```

Границы Ctags · строки 901–904

```
903 Возвращает Program
```

<a id="sym-526082"></a>

## UE::Mutable::Private::FModel::GetProgram

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Model.h, строка 906 · function

```
const FProgram & UE::Mutable::Private::FModel::GetProgram() const
```

Границы Ctags · строки 906–909

```
908 Возвращает Program
```

<a id="sym-526083"></a>

## IMutableEditorLogger::~IMutableEditorLogger

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableEditorLogger.h, строка 12 · prototype

```
IMutableEditorLogger::~IMutableEditorLogger()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526084"></a>

## IMutableEditorLogger::LogMessage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableEditorLogger.h, строка 15 · prototype

```
bool IMutableEditorLogger::LogMessage(TSharedRef<FTokenizedMessage> Message)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526085"></a>

## IMutableEditorLogger::ClearLogMessageList

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableEditorLogger.h, строка 18 · prototype

```
void IMutableEditorLogger::ClearLogMessageList()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526086"></a>

## UE::Mutable::Private::GetDim

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 15 · function

```
int32 UE::Mutable::Private::GetDim()
```

Возвращает результат VECTOR::GetDim без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает VECTOR::GetDim()
```

<a id="sym-526087"></a>

## UE::Mutable::Private::GetDim

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 21 · function

```
int32 UE::Mutable::Private::GetDim()
```

AST · строки 21–24

```
23 Возвращает 2
```

<a id="sym-526088"></a>

## UE::Mutable::Private::GetDim

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 27 · function

```
int32 UE::Mutable::Private::GetDim()
```

AST · строки 27–30

```
29 Возвращает 3
```

<a id="sym-526089"></a>

## UE::Mutable::Private::GetDim

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 33 · function

```
int32 UE::Mutable::Private::GetDim()
```

AST · строки 33–36

```
35 Возвращает 2
```

<a id="sym-526090"></a>

## UE::Mutable::Private::GetDim

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 39 · function

```
int32 UE::Mutable::Private::GetDim()
```

AST · строки 39–42

```
41 Возвращает 2
```

<a id="sym-526091"></a>

## UE::Mutable::Private::AllGreaterOrEqualThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 45 · function

```
bool UE::Mutable::Private::AllGreaterOrEqualThan(const VECTOR & v0,const VECTOR & v1)
```

Возвращает результат v0.AllGreaterOrEqualThan с аргументами v1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает v0.AllGreaterOrEqualThan(v1)
```

<a id="sym-526092"></a>

## UE::Mutable::Private::AllGreaterOrEqualThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 51 · function

```
bool UE::Mutable::Private::AllGreaterOrEqualThan(const FIntVector2 & v0,const FIntVector2 & v1)
```

AST · строки 51–54

```
53 Возвращает (v0[0] >= v1[0]) && (v0[1] >= v1[1])
```

<a id="sym-526093"></a>

## UE::Mutable::Private::AllSmallerThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 57 · function

```
bool UE::Mutable::Private::AllSmallerThan(const VECTOR & v0,const VECTOR & v1)
```

Возвращает результат v0.AllSmallerThan с аргументами v1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает v0.AllSmallerThan(v1)
```

<a id="sym-526094"></a>

## UE::Mutable::Private::AllSmallerThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 63 · function

```
bool UE::Mutable::Private::AllSmallerThan(const FIntVector2 & v0,const FIntVector2 & v1)
```

AST · строки 63–66

```
65 Возвращает (v0[0] < v1[0]) && (v0[1] < v1[1])
```

<a id="sym-526095"></a>

## UE::Mutable::Private::AllSmallerOrEqualThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 69 · function

```
bool UE::Mutable::Private::AllSmallerOrEqualThan(const VECTOR & v0,const VECTOR & v1)
```

Возвращает результат v0.AllSmallerOrEqualThan с аргументами v1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает v0.AllSmallerOrEqualThan(v1)
```

<a id="sym-526096"></a>

## UE::Mutable::Private::AllSmallerOrEqualThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 75 · function

```
bool UE::Mutable::Private::AllSmallerOrEqualThan(const FIntVector2 & v0,const FIntVector2 & v1)
```

AST · строки 75–78

```
77 Возвращает (v0[0] <= v1[0]) && (v0[1] <= v1[1])
```

<a id="sym-526097"></a>

## UE::Mutable::Private::ConvertLinearColorToSRGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 81 · function

```
void UE::Mutable::Private::ConvertLinearColorToSRGB(FVector4f & Color)
```

AST · строки 81–92

```
84 Объявляет — auto LinearToSRGBFloat = [](const float Color) -> float { return (Color <= 0.0031308f) ? Color * 12.92f : 1.055f * FMathf::Pow(Color, 1.0f / 2.4f) - 0.055f; };
89 Записывает в Color.X значение LinearToSRGBFloat(Color.X)
90 Записывает в Color.Y значение LinearToSRGBFloat(Color.Y)
91 Записывает в Color.Z значение LinearToSRGBFloat(Color.Z)
```

<a id="sym-526098"></a>

## UE::Mutable::Private::ConvertLinearColorToSRGB::__anon745d4f850102

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 85 · function

```
float UE::Mutable::Private::ConvertLinearColorToSRGB::__anon745d4f850102(const float Color)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Возвращает (Color <= 0.0031308f) ? Color * 12.92f : 1.055f * FMathf::Pow(Color, 1.0f / 2.4f) - 0.055f
```

<a id="sym-526099"></a>

## UE::Mutable::Private::box::box

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 105 · function

```
UE::Mutable::Private::box::box()
```

AST · строки 105–105

```
105 Инициализирует — : min(0), size(0)
105 Пустое тело функции.
```

<a id="sym-526100"></a>

## UE::Mutable::Private::box::FromMinSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 108 · function

```
box<VECTOR> UE::Mutable::Private::box::FromMinSize(VECTOR m,VECTOR s)
```

AST · строки 108–114

```
110 Объявляет — box<VECTOR> result;
111 Записывает в result.min значение m
112 Записывает в result.size значение s
113 Возвращает result
```

<a id="sym-526101"></a>

## UE::Mutable::Private::box::Contains

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 117 · function

```
bool UE::Mutable::Private::box::Contains(const VECTOR & v) const
```

AST · строки 117–120

```
119 Возвращает AllGreaterOrEqualThan(v, min) && AllSmallerThan(v, min + size)
```

<a id="sym-526102"></a>

## UE::Mutable::Private::box::ContainsInclusive

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 123 · function

```
bool UE::Mutable::Private::box::ContainsInclusive(const VECTOR & v) const
```

AST · строки 123–126

```
125 Возвращает AllGreaterOrEqualThan(v, min) && AllSmallerOrEqualThan(v, min + size)
```

<a id="sym-526103"></a>

## UE::Mutable::Private::box::Contains

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 129 · function

```
bool UE::Mutable::Private::box::Contains(const box<VECTOR> & v) const
```

AST · строки 129–132

```
131 Возвращает Contains(v.min) && ContainsInclusive(v.min+v.size)
```

<a id="sym-526104"></a>

## UE::Mutable::Private::box::Intersects

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 137 · function

```
bool UE::Mutable::Private::box::Intersects(const box<VECTOR> & other) const
```

AST · строки 137–148

```
139 Объявляет — bool result = true;
140 Цикл — for (int d = 0; d < GetDim<VECTOR>(); ++d)
142   Записывает в result значение result && FMath::Abs((min[d] * 2 + size[d]) - (other.min[d] * 2 + other.size[d])) <= (size[d] + other.size[d])
147 Возвращает result
```

<a id="sym-526105"></a>

## UE::Mutable::Private::box::IntersectsExclusive

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 153 · function

```
bool UE::Mutable::Private::box::IntersectsExclusive(const box<VECTOR> & other) const
```

AST · строки 153–164

```
155 Объявляет — bool result = true;
156 Цикл — for (int d = 0; d < GetDim<VECTOR>(); ++d)
158   Записывает в result значение result && FMath::Abs((min[d] * 2 + size[d]) - (other.min[d] * 2 + other.size[d])) < (size[d] + other.size[d])
163 Возвращает result
```

<a id="sym-526106"></a>

## UE::Mutable::Private::box::Intersect2i

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 169 · function

```
box<FIntVector2> UE::Mutable::Private::box::Intersect2i(const box<FIntVector2> & other) const
```

AST · строки 169–181

```
171 Объявляет — constexpr int32 Dim = 2;
172 Объявляет — box<VECTOR> result;
173 Цикл — for (int d = 0; d < Dim; ++d)
175   Записывает в result.min[d] значение FMath::Max(min[d], other.min[d])
176   Записывает в result.size[d] значение FMath::Min(int32(min[d] + size[d] - result.min[d]), int32(other.min[d] + other.size[d] - result.min[d]))
180 Возвращает result
```

<a id="sym-526107"></a>

## UE::Mutable::Private::box::Homogenize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 184 · function

```
VECTOR UE::Mutable::Private::box::Homogenize(const VECTOR & v) const
```

AST · строки 184–187

```
186 Возвращает (v-min)/size
```

<a id="sym-526108"></a>

## UE::Mutable::Private::box::Bound

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 190 · function

```
void UE::Mutable::Private::box::Bound(const VECTOR & v)
```

AST · строки 190–204

```
192 Цикл — for (int32 d = 0; d < GetDim<VECTOR>(); ++d)
194   Если (v[d] < min[d])
196     Обновляет size[d] операцией += с min[d] - v[d]
197     Записывает в min[d] значение v[d]
199   Иначе
199     Если (v[d] - min[d] > size[d])
201       Записывает в size[d] значение v[d] - min[d]
```

<a id="sym-526109"></a>

## UE::Mutable::Private::box::Bound3

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 207 · function

```
void UE::Mutable::Private::box::Bound3(const VECTOR & v)
```

AST · строки 207–221

```
209 Цикл — for (int d = 0; d < 3; ++d)
211   Если (v[d] < min[d])
213     Обновляет size[d] операцией += с min[d] - v[d]
214     Записывает в min[d] значение v[d]
216   Иначе
216     Если (v[d] - min[d] > size[d])
218       Записывает в size[d] значение v[d] - min[d]
```

<a id="sym-526110"></a>

## UE::Mutable::Private::box::Bound

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 225 · function

```
void UE::Mutable::Private::box::Bound(const box<VECTOR> & other)
```

AST · строки 225–229

```
227 Вызывает Bound(other.min)
228 Вызывает Bound(other.min + other.size)
```

<a id="sym-526111"></a>

## UE::Mutable::Private::box::IsEmpty

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 232 · function

```
bool UE::Mutable::Private::box::IsEmpty() const
```

AST · строки 232–235

```
234 Возвращает size[0] <= 0 || size[1] <= 0
```

<a id="sym-526112"></a>

## UE::Mutable::Private::box::operator <

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 240 · function

```
bool UE::Mutable::Private::box::operator <(const box<VECTOR> & other) const
```

AST · строки 240–252

```
242 Если ( size < other.size )
244   Возвращает true
246 Иначе
246   Если ( size == other.size )
248     Возвращает min < other.min
251 Возвращает false
```

<a id="sym-526113"></a>

## UE::Mutable::Private::box::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableMath.h, строка 255 · function

```
bool UE::Mutable::Private::box::operator ==(const box<VECTOR> & other) const
```

AST · строки 255–260

```
257 Возвращает (size == other.size) && (min == other.min)
```

<a id="sym-526114"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableRuntimeModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMutableCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-526115"></a>

## FMutableRuntimeModule::StartupModule

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableRuntimeModule.h, строка 19 · prototype

```
UE_API void FMutableRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0529.md#sym-528010)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-526116"></a>

## FMutableRuntimeModule::ShutdownModule

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableRuntimeModule.h, строка 20 · prototype

```
UE_API void FMutableRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0529.md#sym-528011)

<a id="sym-526117"></a>

## UE::Mutable::Private::String::String

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableString.h, строка 26 · prototype

```
UE_API UE::Mutable::Private::String::String(const FString &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528012)

<a id="sym-526118"></a>

## UE::Mutable::Private::String::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableString.h, строка 29 · prototype

```
UE_API TSharedPtr<String> UE::Mutable::Private::String::Clone() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528013)

Комментарий исходника

```
! Deep clone this string.
```

<a id="sym-526119"></a>

## UE::Mutable::Private::String::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableString.h, строка 32 · prototype

```
UE_API int32 UE::Mutable::Private::String::GetDataSize() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528014)

Комментарий исходника

```
Resource interface
```

<a id="sym-526120"></a>

## UE::Mutable::Private::String::GetValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableString.h, строка 39 · prototype

```
UE_API const FString & UE::Mutable::Private::String::GetValue() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528015)

Комментарий исходника

```
! Get the string data.
```

<a id="sym-526121"></a>

## UE::Mutable::Private::String::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableString.h, строка 47 · function

```
bool UE::Mutable::Private::String::operator ==(const String & o) const
```

AST · строки 47–50

```
49 Возвращает (Value == o.Value)
```

<a id="sym-526122"></a>

## FMutableScopeTimer::FMutableScopeTimer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableTrace.h, строка 22 · function

```
FMutableScopeTimer::FMutableScopeTimer(double & InResult)
```

AST · строки 22–25

```
22 Инициализирует — : Result(InResult)
24 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-526123"></a>

## FMutableScopeTimer::~FMutableScopeTimer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MutableTrace.h, строка 27 · function

```
FMutableScopeTimer::~FMutableScopeTimer()
```

AST · строки 27–30

```
29 Записывает в Result значение FPlatformTime::Seconds() - StartTime
```

<a id="sym-526124"></a>

## UE::Mutable::Private::ImageGrow

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageGrow.h, строка 16 · function

```
void UE::Mutable::Private::ImageGrow(FImage * pImage)
```

AST с фрагментами · строки 16–62

```
18 Вызывает check(pImage && pImage->GetFormat()== EImageFormat::L_UByte )
20 Вызывает MUTABLE_CPUPROFILER_SCOPE(ImageGrow1)
22 Объявляет — int sizeX = pImage->GetSizeX();
23 Объявляет — int sizeY = pImage->GetSizeY();
24 Вызывает check( sizeX>0 && sizeY>0 )
26 Объявляет — TManagedPtr<const FImage> pSource = pImage->Clone();
28 Объявляет — int rowSize = sizeX*GetImageFormatData( pImage->GetFormat() ).BytesPerBlock;
30 Цикл — for ( int y=0; y<sizeY; ++y )
32   Объявляет — int y0 = FMath::Max( 0, FMath::Min( sizeY-1, y-1 ) );
33   Объявляет — int y1 = FMath::Max( 0, FMath::Min( sizeY-1, y ) );
34   Объявляет — int y2 = FMath::Max( 0, FMath::Min( sizeY-1, y+1 ) );
36   Объявляет — const uint8_t* pS0 = pSource->GetLODData(0) + y0 * rowSize;
37   Объявляет — const uint8_t* pS1 = pSource->GetLODData(0) + y1 * rowSize;
38   Объявляет — const uint8_t* pS2 = pSource->GetLODData(0) + y2 * rowSize;
40   Объявляет — uint8_t* pR = pImage->GetLODData(0) + y1 * rowSize;
42   Если ( pS0[0] || pS2[0] || pS1[1] )
44     Записывает в pR[0] значение 255
47   Если ( pS0[sizeX-1] || pS2[sizeX-1] || pS1[sizeX-2] )
49     Записывает в pR[sizeX-1] значение 255
52   Цикл — for ( int x=1; x<sizeX-1; ++x )
54     Если ( pS0[x] || pS2[x] || pS1[x-1] || pS1[x+1] )
56       Записывает в pR[x] значение 255
```

<a id="sym-526125"></a>

## UE::Mutable::Private::ImageGrow

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageGrow.h, строка 68 · function

```
void UE::Mutable::Private::ImageGrow(FImage * pImage,const FImage * pMask)
```

AST с фрагментами · строки 68–122

```
70 Вызывает MUTABLE_CPUPROFILER_SCOPE(ImageGrow2)
72 Вызывает check( pMask->GetFormat()== EImageFormat::L_UByte )
74 Объявляет — int sizeX = pImage->GetSizeX();
75 Объявляет — int sizeY = pImage->GetSizeY();
76 Вызывает check( sizeX>0 && sizeY>0 )
78 Если (sizeX<2 || sizeY<2)
80   Завершает вызов без значения
83 Объявляет — int pixelSize = GetImageFormatData( pImage->GetFormat() ).BytesPerBlock;
84 Объявляет — int rowSize = sizeX*pixelSize;
86 Цикл — for ( int y=0; y<sizeY; ++y )
88   Объявляет — const uint8_t* pS0 = y>0 ? pMask->GetLODData(0) + (y-1) * sizeX : nullptr;
89   Объявляет — const uint8_t* pS1 = pMask->GetLODData(0) + y * sizeX;
90   Объявляет — const uint8_t* pS2 = y<sizeY-1 ? pMask->GetLODData(0) + (y+1) * sizeX : nullptr;
92   Объявляет — const uint8_t* pR0 = y>0 ? pImage->GetLODData(0) + (y-1) * rowSize : nullptr;
93   Объявляет — uint8_t* pR1 = pImage->GetLODData(0) + y * rowSize;
94   Объявляет — const uint8_t* pR2 = y<sizeY-1 ? pImage->GetLODData(0) + (y+1) * rowSize : nullptr;
96   Цикл — for ( int x=0; x<sizeX; ++x )
98     Если (pS1[x])
102     Иначе
102       Если ( y>0 && pS0[x] )
104         Вызывает memcpy( &pR1[x*pixelSize], &pR0[x*pixelSize], pixelSize )
106       Иначе
106         Если ( y<sizeY-1 && pS2[x] )
108           Вызывает memcpy( &pR1[x*pixelSize], &pR2[x*pixelSize], pixelSize )
110         Иначе
110           Если ( x<sizeX-1 && pS1[x+1] )
112             Вызывает memcpy( &pR1[x*pixelSize], &pR1[(x+1)*pixelSize], pixelSize )
114           Иначе
114             Если ( x>0 && pS1[x-1] )
116               Вызывает memcpy( &pR1[x*pixelSize], &pR1[(x-1)*pixelSize], pixelSize )
```

<a id="sym-526126"></a>

## UE::Mutable::Private::ImageRasterProjectedPlanar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageProject.h, строка 22 · prototype

```
void UE::Mutable::Private::ImageRasterProjectedPlanar(const FMesh * pMesh,FImage * pTargetImage,const FImage * pSource,const FImage * pMask,bool bIsRGBFadingEnabled,bool bIsAlphaFadingEnabled,ESamplingMethod SamplingMethod,float FadeStart,float FadeEnd,float MipInterpolationFactor,int Layout,uint64 BlockId,UE::Math::TIntVector2<uint16> CropMin,UE::Math::TIntVector2<uint16> UncroppedSize,FScratchImageProject * scratch,bool bUseVectorImplementation=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-526127"></a>

## UE::Mutable::Private::ImageRasterProjectedCylindrical

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageProject.h, строка 31 · prototype

```
void UE::Mutable::Private::ImageRasterProjectedCylindrical(const FMesh * pMesh,FImage * pTargetImage,const FImage * pSource,const FImage * pMask,bool bIsRGBFadingEnabled,bool bIsAlphaFadingEnabled,ESamplingMethod SamplingMethod,float FadeStart,float FadeEnd,float MipInterpolationFactor,int32 Layout,float ProjectionAngle,UE::Math::TIntVector2<uint16> CropMin,UE::Math::TIntVector2<uint16> UncroppedSize,FScratchImageProject * Scratch,bool bUseVectorImplementation=false)
```

[Разбор связанной реализации](symbols-0529.md#sym-528261)

<a id="sym-526128"></a>

## UE::Mutable::Private::ImageRasterProjectedWrapping

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageProject.h, строка 41 · prototype

```
void UE::Mutable::Private::ImageRasterProjectedWrapping(const FMesh * pMesh,FImage * pTargetImage,const FImage * pSource,const FImage * pMask,bool bIsRGBFadingEnabled,bool bIsAlphaFadingEnabled,ESamplingMethod SamplingMethod,float FadeStart,float FadeEnd,float MipInterpolationFactor,int32 Layout,uint64 BlockId,UE::Math::TIntVector2<uint16> CropMin,UE::Math::TIntVector2<uint16> UncroppedSize,FScratchImageProject * Scratch,bool bUseVectorImplementation=false)
```

[Разбор связанной реализации](symbols-0529.md#sym-528260)

<a id="sym-526129"></a>

## UE::Mutable::Private::ComputeProjectedFootprintBestMip

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageProject.h, строка 50 · prototype

```
float UE::Mutable::Private::ComputeProjectedFootprintBestMip(const FMesh * pMesh,const FProjector & Projector,const FVector2f & TargetSize,const FVector2f & SourceSize)
```

[Разбор связанной реализации](symbols-0529.md#sym-528262)

<a id="sym-526130"></a>

## UE::Mutable::Private::MeshProject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageProject.h, строка 53 · prototype

```
void UE::Mutable::Private::MeshProject(FMesh * Result,const FMesh * pMesh,const FProjector & Projector,int32 LayoutIndex,bool & bOutSuccess)
```

Реализация для этой записи пока не установлена.

<a id="sym-526131"></a>

## UE::Mutable::Private::CreateMeshOptimisedForProjection

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageProject.h, строка 55 · prototype

```
void UE::Mutable::Private::CreateMeshOptimisedForProjection(FMesh * Result,int32 LayoutIndex)
```

[Разбор связанной реализации](symbols-0529.md#sym-528283)

<a id="sym-526132"></a>

## UE::Mutable::Private::CreateMeshOptimisedForWrappingProjection

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpImageProject.h, строка 56 · prototype

```
void UE::Mutable::Private::CreateMeshOptimisedForWrappingProjection(FMesh * Result,int32 LayoutIndex)
```

[Разбор связанной реализации](symbols-0529.md#sym-528284)

<a id="sym-526133"></a>

## UE::Mutable::Private::MeshFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpMeshFormat.h, строка 18 · prototype

```
void UE::Mutable::Private::MeshFormat(FMesh * Result,const FMesh * Source,const FMesh * Format,bool bKeepSystemBuffers,bool bFormatVertices,bool bFormatIndices,bool bIgnoreMissingChannels,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0529.md#sym-528443)

Комментарий исходника

```
Convert a mesh format into another one.
Slow implementation, but it should never happen at run-time
\param keepSystemBuffers Will keep the internal system buffers even if they are not in the
original format. If they are, they will be duplicated, so be careful.
```

<a id="sym-526134"></a>

## UE::Mutable::Private::MeshFormatBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpMeshFormat.h, строка 32 · prototype

```
void UE::Mutable::Private::MeshFormatBuffer(const FMeshBufferSet & Source,FMeshBuffer & Result,int32 ResultElementOffset,bool bHasSpecialSemantics,uint32 IDPrefix)
```

[Разбор связанной реализации](symbols-0529.md#sym-528439)

Комментарий исходника

```
Fill a mesh buffer in Result (with an optional offset) with the current data in Source but keeping the format already in the Result.
```

<a id="sym-526135"></a>

## UE::Mutable::Private::MeshOptimizeBuffers

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpMeshFormat.h, строка 35 · prototype

```
void UE::Mutable::Private::MeshOptimizeBuffers(FMesh *)
```

[Разбор связанной реализации](symbols-0529.md#sym-528444)

Комментарий исходника

```
Try to reduce the mesh size by reducing the component count, and data type of some buffers.
```

<a id="sym-526136"></a>

## UE::Mutable::Private::MeshMerge

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpMeshMerge.h, строка 15 · prototype

```
void UE::Mutable::Private::MeshMerge(FMesh * Result,const TManagedPtr<const FMesh> & First,const TManagedPtr<const FMesh> & Second,bool bMergeSurfaces)
```

[Разбор связанной реализации](symbols-0529.md#sym-528458)

Комментарий исходника

```
Merge two meshes into one new mesh
```

<a id="sym-526137"></a>

## UE::Mutable::Private::MergeSkeletons

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpMeshMerge.h, строка 19 · prototype

```
UE_API void UE::Mutable::Private::MergeSkeletons(FSkeleton & Base,const FSkeleton & Other,TArray<int32> & OutRemappedOtherBoneIndices)
```

[Разбор связанной реализации](symbols-0529.md#sym-528457)

Комментарий исходника

```
Merge two skeletons, OutRemappedOtherBoneIndices containts the map from bone in Other to bone in Base
```

<a id="sym-526138"></a>

## UE::Mutable::Private::MergeLODMeshesForConversion

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpMeshMerge.h, строка 22 · prototype

```
void UE::Mutable::Private::MergeLODMeshesForConversion(FMesh * Result,TArray<TManagedPtr<const FMesh>> & Meshes,bool bIsInitialGeneration)
```

[Разбор связанной реализации](symbols-0529.md#sym-528467)

Комментарий исходника

```
Merge multiple meshes into one new mesh.
```

<a id="sym-526139"></a>

## UE::Mutable::Private::MeshPrepareLayout

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpMeshPrepareLayout.h, строка 18 · prototype

```
void UE::Mutable::Private::MeshPrepareLayout(FMesh & Mesh,const FLayout & InLayout,int32 LayoutChannel,bool bNormalizeUVs,bool bClampUVIslands,bool bEnsureAllVerticesHaveLayoutBlock,bool bUseAbsoluteBlockIds)
```

[Разбор связанной реализации](symbols-0529.md#sym-528482)

Комментарий исходника

```
Modify the mesh to use the given layout. 
It will be added to the mesh and additional mesh buffers created for the layout block ids. 
It may also modify the UVs to clamp them to the blocks if necessary.
```

<a id="sym-526140"></a>

## UE::Mutable::Private::ClassifyMeshVerticesInLayout

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/OpMeshPrepareLayout.h, строка 51 · prototype

```
bool UE::Mutable::Private::ClassifyMeshVerticesInLayout(const FMesh & Mesh,const FLayout & InLayout,int32 LayoutChannel,bool bNormalizeUVs,bool bClampUVIslands,FMutableLayoutClassifyResult & OutResult)
```

[Разбор связанной реализации](symbols-0529.md#sym-528481)

Комментарий исходника

```
Assign a layout block to every vertex in the mesh if possible. 
If a vertex cannot be assigned, it will remain as NullBlockId.
Vertex UVs for the given layout will be copied and may be modified in the output struct if they needed to be clamped to fit in a block,
but the mesh won't be modified by this method.
```

<a id="sym-526141"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 596 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const EOpType & OpType)
```

AST · строки 596–599

```
598 Возвращает static_cast<uint32>(OpType)
```

<a id="sym-526142"></a>

## UE::Mutable::Private::GetOpDataType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 632 · function

```
EDataType UE::Mutable::Private::GetOpDataType(EOpType OpType)
```

AST · строки 632–684

```
634 Объявляет — uint8 OpBo = static_cast<uint8>(((OpType >= EOpType::BO_RANGE_BEGIN) & (OpType < EOpType::BO_RANGE_END)) ? EDataType::Bool : EDataType::None);
637 Объявляет — uint8 OpNu = static_cast<uint8>(((OpType >= EOpType::NU_RANGE_BEGIN) & (OpType < EOpType::NU_RANGE_END)) ? EDataType::Int : EDataType::None);
640 Объявляет — uint8 OpSc = static_cast<uint8>(((OpType >= EOpType::SC_RANGE_BEGIN) & (OpType < EOpType::SC_RANGE_END)) ? EDataType::Scalar : EDataType::None);
643 Объявляет — uint8 OpCo = static_cast<uint8>(((OpType >= EOpType::CO_RANGE_BEGIN) & (OpType < EOpType::CO_RANGE_END)) ? EDataType::Color : EDataType::None);
646 Объявляет — uint8 OpLa = static_cast<uint8>(((OpType >= EOpType::LA_RANGE_BEGIN) & (OpType < EOpType::LA_RANGE_END)) ? EDataType::Layout : EDataType::None);
649 Объявляет — uint8 OpIm = static_cast<uint8>(((OpType >= EOpType::IM_RANGE_BEGIN) & (OpType < EOpType::IM_RANGE_END)) ? EDataType::Image : EDataType::None);
652 Объявляет — uint8 OpMe = static_cast<uint8>(((OpType >= EOpType::ME_RANGE_BEGIN) & (OpType < EOpType::ME_RANGE_END)) ? EDataType::Mesh : EDataType::None);
655 Объявляет — uint8 OpIn = static_cast<uint8>(((OpType >= EOpType::IN_RANGE_BEGIN) & (OpType < EOpType::IN_RANGE_END)) ? EDataType::Instance : EDataType::None);
658 Объявляет — uint8 OpPr = static_cast<uint8>(((OpType >= EOpType::PR_RANGE_BEGIN) & (OpType < EOpType::PR_RANGE_END)) ? EDataType::Projector : EDataType::None);
661 Объявляет — uint8 OpSt = static_cast<uint8>(((OpType >= EOpType::ST_RANGE_BEGIN) & (OpType < EOpType::ST_RANGE_END)) ? EDataType::String : EDataType::None);
664 Объявляет — uint8 OpEd = static_cast<uint8>(((OpType >= EOpType::ED_RANGE_BEGIN) & (OpType < EOpType::ED_RANGE_END)) ? EDataType::ExtensionData : EDataType::None);
667 Объявляет — uint8 OpMa = static_cast<uint8>(((OpType >= EOpType::MA_RANGE_BEGIN) & (OpType < EOpType::MA_RANGE_END)) ? EDataType::Matrix : EDataType::None);
670 Объявляет — uint8 OpMi = static_cast<uint8>(((OpType >= EOpType::MI_RANGE_BEGIN) & (OpType < EOpType::MI_RANGE_END)) ? EDataType::Material : EDataType::None);
673 Объявляет — uint8 OpIs = static_cast<uint8>(((OpType >= EOpType::IS_RANGE_BEGIN) & (OpType < EOpType::IS_RANGE_END)) ? EDataType::InstancedStruct : EDataType::None);
676 Объявляет — uint8 OpSk = static_cast<uint8>(((OpType >= EOpType::SK_RANGE_BEGIN) & (OpType < EOpType::SK_RANGE_END)) ? EDataType::SkeletalMesh : EDataType::None);
679 Объявляет — uint8 OpLd = static_cast<uint8>(((OpType >= EOpType::LD_RANGE_BEGIN) & (OpType < EOpType::LD_RANGE_END)) ? EDataType::LOD : EDataType::None);
682 Возвращает static_cast<EDataType>( OpBo | OpNu | OpSc | OpCo | OpLa | OpIm | OpMe | OpIn | OpPr | OpSt | OpEd | OpMa | OpMi | OpIs | OpSk | OpLd)
```

<a id="sym-526143"></a>

## UE::Mutable::Private::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 698 · prototype

```
UE::Mutable::Private::ENUM_CLASS_FLAGS(EMeshBindShapeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-526144"></a>

## UE::Mutable::Private::SkeletalMeshOptionsUnpack

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1666 · prototype

```
void UE::Mutable::Private::SkeletalMeshOptionsUnpack(uint16 ExecutionOptions,bool & bInitialGeneration,uint8 & LODIndex,uint8 & FirstLODResident,uint8 & FirstLODAvailable,uint8 & NumLODs)
```

[Разбор связанной реализации](symbols-0529.md#sym-528554)

<a id="sym-526145"></a>

## UE::Mutable::Private::SkeletalMeshOptionsPack

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1668 · prototype

```
uint16 UE::Mutable::Private::SkeletalMeshOptionsPack(bool bInitialGeneration,uint8 LODIndex,uint8 FirstLODResident,uint8 FirstLODAvailable,uint8 NumLODs)
```

[Разбор связанной реализации](symbols-0529.md#sym-528555)

<a id="sym-526146"></a>

## UE::Mutable::Private::SkeletalMeshObjectOptionsUnpack

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1670 · prototype

```
void UE::Mutable::Private::SkeletalMeshObjectOptionsUnpack(uint16 ExecutionOptions,bool & bInitialGeneration,bool & bStreamMeshLODs,uint8 & LODIndex)
```

[Разбор связанной реализации](symbols-0529.md#sym-528556)

<a id="sym-526147"></a>

## UE::Mutable::Private::SkeletalMeshObjectOptionsPack

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1672 · prototype

```
uint16 UE::Mutable::Private::SkeletalMeshObjectOptionsPack(bool bInitialGeneration,bool bStreamMeshLODs,uint8 LODIndex)
```

[Разбор связанной реализации](symbols-0529.md#sym-528557)

<a id="sym-526148"></a>

## UE::Mutable::Private::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1674 · prototype

```
UE::Mutable::Private::ENUM_CLASS_FLAGS(FOperation::MeshAddMetadataArgs::EnumFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-526149"></a>

## UE::Mutable::Private::MakeProgramAddress

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1678 · function

```
FOperation::ADDRESS UE::Mutable::Private::MakeProgramAddress(EOpType OpType,uint32 ByteCodeOffset)
```

Границы Ctags · строки 1678–1686

```
1680 Вызывает check(ByteCodeOffset <= FOperation::MaxAddressByteCodeOffset)
1681 Операция — static_assert(1 << (32 - FOperation::AddressByteCodeOffsetBits) > (int32)EDataType::Count);
1683 Возвращает (uint32(GetOpDataType(OpType)) << FOperation::AddressByteCodeOffsetBits) | (ByteCodeOffset & FOperation::MaxAddressByteCodeOffset)
```

<a id="sym-526150"></a>

## UE::Mutable::Private::GetAddressDataType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1693 · function

```
EDataType UE::Mutable::Private::GetAddressDataType(FOperation::ADDRESS At)
```

AST · строки 1693–1696

```
1695 Возвращает static_cast<EDataType>(At >> FOperation::AddressByteCodeOffsetBits)
```

<a id="sym-526151"></a>

## UE::Mutable::Private::GetAddressByteCodeOffset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1698 · function

```
uint32 UE::Mutable::Private::GetAddressByteCodeOffset(FOperation::ADDRESS At)
```

AST · строки 1698–1701

```
1700 Возвращает At & FOperation::MaxAddressByteCodeOffset
```

<a id="sym-526152"></a>

## UE::Mutable::Private::ForEachReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1704 · prototype

```
void UE::Mutable::Private::ForEachReference(const struct FProgram & Program,FOperation::ADDRESS At,const TFunctionRef<void (FOperation::ADDRESS)>)
```

[Разбор связанной реализации](symbols-0529.md#sym-528558)

Комментарий исходника

```
! Utility function to apply a function to all operation references to other operations.
```

<a id="sym-526153"></a>

## UE::Mutable::Private::GetSwitchForType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1706 · function

```
EOpType UE::Mutable::Private::GetSwitchForType(EDataType d)
```

AST · строки 1706–1728

```
1708 Выбор ветви — switch (d)
1710   Ветка EDataType::Instance
1710     Возвращает EOpType::IN_SWITCH
1711   Ветка EDataType::Mesh
1711     Возвращает EOpType::ME_SWITCH
1712   Ветка EDataType::Image
1712     Возвращает EOpType::IM_SWITCH
1713   Ветка EDataType::Layout
1713     Возвращает EOpType::LA_SWITCH
1714   Ветка EDataType::Color
1714     Возвращает EOpType::CO_SWITCH
1715   Ветка EDataType::Scalar
1715     Возвращает EOpType::SC_SWITCH
1716   Ветка EDataType::Int
1716     Возвращает EOpType::NU_SWITCH
1717   Ветка EDataType::ExtensionData
1717     Возвращает EOpType::ED_SWITCH
1718   Ветка EDataType::InstancedStruct
1718     Возвращает EOpType::IS_SWITCH
1719   Ветка EDataType::SkeletalMesh
1719     Возвращает EOpType::SK_SWITCH
1720   Ветка EDataType::LOD
1720     Возвращает EOpType::LD_SWITCH
1721   Ветка EDataType::Material
1721     Возвращает EOpType::MI_SWITCH
1723   Ветка default
1724     Вызывает check(false)
1725     Выходит из ближайшего цикла или switch — break;
1727 Возвращает EOpType::NONE
```

<a id="sym-526154"></a>

## UE::Mutable::Private::GetConditionalForType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Operations.h, строка 1730 · function

```
EOpType UE::Mutable::Private::GetConditionalForType(EDataType Type)
```

AST · строки 1730–1753

```
1732 Выбор ветви — switch (Type)
1734   Ветка EDataType::Instance
1734     Возвращает EOpType::IN_CONDITIONAL
1735   Ветка EDataType::Mesh
1735     Возвращает EOpType::ME_CONDITIONAL
1736   Ветка EDataType::Image
1736     Возвращает EOpType::IM_CONDITIONAL
1737   Ветка EDataType::Layout
1737     Возвращает EOpType::LA_CONDITIONAL
1738   Ветка EDataType::Color
1738     Возвращает EOpType::CO_CONDITIONAL
1739   Ветка EDataType::Scalar
1739     Возвращает EOpType::SC_CONDITIONAL
1740   Ветка EDataType::Int
1740     Возвращает EOpType::NU_CONDITIONAL
1741   Ветка EDataType::ExtensionData
1741     Возвращает EOpType::ED_CONDITIONAL
1742   Ветка EDataType::InstancedStruct
1742     Возвращает EOpType::IS_CONDITIONAL
1743   Ветка EDataType::SkeletalMesh
1743     Возвращает EOpType::SK_CONDITIONAL
1744   Ветка EDataType::LOD
1744     Возвращает EOpType::LD_CONDITIONAL
1745   Ветка EDataType::Material
1745     Возвращает EOpType::MI_CONDITIONAL
1747   Ветка default
1748     Вызывает check(false)
1749     Выходит из ближайшего цикла или switch — break;
1752 Возвращает EOpType::NONE
```

<a id="sym-526155"></a>

## UE::Mutable::Private::ParallelExecutionUtils::InvokeBatchParallelFor

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ParallelExecutionUtils.h, строка 9 · prototype

```
void UE::Mutable::Private::ParallelExecutionUtils::InvokeBatchParallelFor(int32 Num,TFunctionRef<void (int32)> Body)
```

[Разбор связанной реализации](symbols-0529.md#sym-528559)

<a id="sym-526156"></a>

## UE::Mutable::Private::ParallelExecutionUtils::InvokeBatchParallelForUnbalanced

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ParallelExecutionUtils.h, строка 10 · prototype

```
void UE::Mutable::Private::ParallelExecutionUtils::InvokeBatchParallelForUnbalanced(int32 Num,TFunctionRef<void (int32)> Body)
```

[Разбор связанной реализации](symbols-0529.md#sym-528560)

<a id="sym-526157"></a>

## UE::Mutable::Private::ParallelExecutionUtils::InvokeBatchParallelForSingleThread

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ParallelExecutionUtils.h, строка 11 · prototype

```
void UE::Mutable::Private::ParallelExecutionUtils::InvokeBatchParallelForSingleThread(int32 Num,TFunctionRef<void (int32)> Body)
```

[Разбор связанной реализации](symbols-0529.md#sym-528561)

<a id="sym-526158"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 76 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const EParameterType & Type)
```

AST · строки 76–79

```
78 Возвращает static_cast<uint32>(Type)
```

<a id="sym-526159"></a>

## UE::Mutable::Private::FRangeIndex::FRangeIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 110 · prototype

```
UE::Mutable::Private::FRangeIndex::FRangeIndex()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526160"></a>

## UE::Mutable::Private::FRangeIndex::GetRangeCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 117 · prototype

```
UE_API int32 UE::Mutable::Private::FRangeIndex::GetRangeCount() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528606)

Комментарий исходника

```
! Return the number of ranges (or dimensions) used by this index
```

<a id="sym-526161"></a>

## UE::Mutable::Private::FRangeIndex::GetRangeName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 121 · prototype

```
UE_API const FString & UE::Mutable::Private::FRangeIndex::GetRangeName(int32 Index) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528607)

Комментарий исходника

```
! Return the name of a range.
! \param index Index of the range from 0 to GetRangeCount()-1
```

<a id="sym-526162"></a>

## UE::Mutable::Private::FRangeIndex::GetRangeUid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 125 · prototype

```
UE_API const FString & UE::Mutable::Private::FRangeIndex::GetRangeUid(int32 Index) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528608)

Комментарий исходника

```
! Return the Guid of the parameter, resistant to parameter name changes.
! \param index Index of the parameter from 0 to GetRangeCount()-1
```

<a id="sym-526163"></a>

## UE::Mutable::Private::FRangeIndex::SetPosition

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 129 · prototype

```
UE_API void UE::Mutable::Private::FRangeIndex::SetPosition(int32 Index,int32 Position)
```

[Разбор связанной реализации](symbols-0529.md#sym-528609)

Комментарий исходника

```
! Set the position in one of the dimensions of the index.
! \param index Index of the parameter from 0 to GetRangeCount()-1
```

<a id="sym-526164"></a>

## UE::Mutable::Private::FRangeIndex::GetPosition

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 133 · prototype

```
UE_API int32 UE::Mutable::Private::FRangeIndex::GetPosition(int32 Index) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528610)

Комментарий исходника

```
! Return the position in one of the dimensions of the index.
! \param index Index of the parameter from 0 to GetRangeCount()-1
```

<a id="sym-526165"></a>

## UE::Mutable::Private::TIndirectObject::TIndirectObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 155 · function

```
UE::Mutable::Private::TIndirectObject::TIndirectObject(TArgs &&...Args)
```

AST · строки 155–157

```
155 Инициализирует — : StoragePtr(MakeUnique<T>(Forward<TArgs>(Args)...))
156 Пустое тело функции.
```

<a id="sym-526166"></a>

## UE::Mutable::Private::TIndirectObject::TIndirectObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 159 · function

```
UE::Mutable::Private::TIndirectObject::TIndirectObject(const TIndirectObject<T> & Other)
```

AST · строки 159–162

```
159 Инициализирует — : StoragePtr(MakeUnique<T>())
161 Записывает в Get() значение Other
```

<a id="sym-526167"></a>

## UE::Mutable::Private::TIndirectObject::TIndirectObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 164 · function

```
UE::Mutable::Private::TIndirectObject::TIndirectObject(TIndirectObject<T> && Other)
```

AST · строки 164–166

```
164 Инициализирует — : StoragePtr(MoveTemp(Other.StoragePtr))
165 Пустое тело функции.
```

<a id="sym-526168"></a>

## UE::Mutable::Private::TIndirectObject::TIndirectObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 168 · function

```
UE::Mutable::Private::TIndirectObject::TIndirectObject(const T & Object)
```

AST · строки 168–171

```
168 Инициализирует — : StoragePtr(MakeUnique<T>())
170 Записывает в Get() значение Object
```

<a id="sym-526169"></a>

## UE::Mutable::Private::TIndirectObject::TIndirectObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 173 · function

```
UE::Mutable::Private::TIndirectObject::TIndirectObject(T && Object)
```

AST · строки 173–176

```
173 Инициализирует — : StoragePtr(MakeUnique<T>())
175 Записывает в Get() значение MoveTemp(Object)
```

<a id="sym-526170"></a>

## UE::Mutable::Private::TIndirectObject::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 178 · prototype

```
TIndirectObject & UE::Mutable::Private::TIndirectObject::operator =(TIndirectObject<T> &&)
```

Явное объявление · строки 178–178

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-526171"></a>

## UE::Mutable::Private::TIndirectObject::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 180 · function

```
TIndirectObject & UE::Mutable::Private::TIndirectObject::operator =(const TIndirectObject<T> & Other)
```

Границы Ctags · строки 180–184

```
182 Записывает в Get() значение Other
183 Возвращает *this
```

<a id="sym-526172"></a>

## UE::Mutable::Private::TIndirectObject::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 186 · function

```
TIndirectObject & UE::Mutable::Private::TIndirectObject::operator =(const T & Object)
```

Границы Ctags · строки 186–190

```
188 Записывает в Get() значение Object
189 Возвращает *this
```

<a id="sym-526173"></a>

## UE::Mutable::Private::TIndirectObject::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 192 · function

```
TIndirectObject & UE::Mutable::Private::TIndirectObject::operator =(const T && Object)
```

Границы Ctags · строки 192–196

```
194 Записывает в Get() значение MoveTemp(Object)
195 Возвращает *this
```

<a id="sym-526174"></a>

## UE::Mutable::Private::TIndirectObject::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 198 · function

```
const T & UE::Mutable::Private::TIndirectObject::Get() const
```

Границы Ctags · строки 198–202

```
200 Вызывает check(StoragePtr)
201 Возвращает *StoragePtr
```

<a id="sym-526175"></a>

## UE::Mutable::Private::TIndirectObject::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 204 · function

```
T & UE::Mutable::Private::TIndirectObject::Get()
```

Границы Ctags · строки 204–208

```
206 Вызывает check(StoragePtr)
207 Возвращает *StoragePtr
```

<a id="sym-526176"></a>

## UE::Mutable::Private::TIndirectObject::operator T&

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 210 · function

```
UE::Mutable::Private::TIndirectObject::operator T&()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 210–213

```
212 Возвращает Get()
```

<a id="sym-526177"></a>

## UE::Mutable::Private::TIndirectObject::operator const T&

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 215 · function

```
UE::Mutable::Private::TIndirectObject::operator const T&() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 215–218

```
217 Возвращает Get()
```

<a id="sym-526178"></a>

## UE::Mutable::Private::TIndirectObject::operator &

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 220 · function

```
T * UE::Mutable::Private::TIndirectObject::operator &()
```

Возвращает результат StoragePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает StoragePtr.Get()
```

<a id="sym-526179"></a>

## UE::Mutable::Private::TIndirectObject::operator &

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 225 · function

```
const T * UE::Mutable::Private::TIndirectObject::operator &() const
```

Возвращает результат StoragePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает StoragePtr.Get()
```

<a id="sym-526180"></a>

## UE::Mutable::Private::TIndirectObject::operator *

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 230 · function

```
T & UE::Mutable::Private::TIndirectObject::operator *()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–233

```
232 Возвращает Get()
```

<a id="sym-526181"></a>

## UE::Mutable::Private::TIndirectObject::operator *

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 235 · function

```
const T & UE::Mutable::Private::TIndirectObject::operator *() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 235–238

```
237 Возвращает Get()
```

<a id="sym-526182"></a>

## UE::Mutable::Private::TIndirectObject::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 240 · function

```
bool UE::Mutable::Private::TIndirectObject::operator ==(const TIndirectObject<T> & Other) const
```

AST · строки 240–243

```
242 Возвращает *StoragePtr == Other
```

<a id="sym-526183"></a>

## UE::Mutable::Private::TIndirectObject::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 245 · function

```
bool UE::Mutable::Private::TIndirectObject::operator ==(const T & Object) const
```

AST · строки 245–248

```
247 Возвращает *StoragePtr == Object
```

<a id="sym-526184"></a>

## UE::Mutable::Private::TIndirectObject::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 251 · function

```
void UE::Mutable::Private::TIndirectObject::Serialise(FOutputArchive & Arch) const
```

AST · строки 251–254

```
253 Операция — Arch << Get()
```

<a id="sym-526185"></a>

## UE::Mutable::Private::TIndirectObject::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 257 · function

```
void UE::Mutable::Private::TIndirectObject::Unserialise(FInputArchive & Arch)
```

AST · строки 257–260

```
259 Операция — Arch >> Get()
```

<a id="sym-526186"></a>

## UE::Mutable::Private::FProjector::GetDirectionSideUp

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 279 · function

```
void UE::Mutable::Private::FProjector::GetDirectionSideUp(FVector3f & OutDirection,FVector3f & OutSide,FVector3f & OutUp) const
```

AST · строки 279–285

```
281 Записывает в OutDirection значение direction
282 Записывает в OutUp значение up
283 Записывает в OutSide значение FVector3f::CrossProduct( up, direction )
284 Вызывает OutSide.Normalize()
```

<a id="sym-526187"></a>

## UE::Mutable::Private::FProjector::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 289 · function

```
void UE::Mutable::Private::FProjector::Serialise(FOutputArchive & arch) const
```

AST · строки 289–297

```
291 Операция — arch << type
292 Операция — arch << position
293 Операция — arch << direction
294 Операция — arch << up
295 Операция — arch << scale
296 Операция — arch << projectionAngle
```

<a id="sym-526188"></a>

## UE::Mutable::Private::FProjector::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 300 · function

```
void UE::Mutable::Private::FProjector::Unserialise(FInputArchive & arch)
```

AST · строки 300–308

```
302 Операция — arch >> type
303 Операция — arch >> position
304 Операция — arch >> direction
305 Операция — arch >> up
306 Операция — arch >> scale
307 Операция — arch >> projectionAngle
```

<a id="sym-526189"></a>

## UE::Mutable::Private::FProjector::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 310 · function

```
bool UE::Mutable::Private::FProjector::operator ==(const FProjector & o) const
```

AST · строки 310–318

```
312 Возвращает type==o.type && position==o.position && up==o.up && direction==o.direction && scale==o.scale && projectionAngle==o.projectionAngle
```

<a id="sym-526190"></a>

## UE::Mutable::Private::FShape::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 344 · function

```
void UE::Mutable::Private::FShape::Serialise(FOutputArchive & arch) const
```

AST · строки 344–351

```
346 Операция — arch << position
347 Операция — arch << up
348 Операция — arch << side
349 Операция — arch << size
350 Операция — arch << type
```

<a id="sym-526191"></a>

## UE::Mutable::Private::FShape::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 354 · function

```
void UE::Mutable::Private::FShape::Unserialise(FInputArchive & arch)
```

AST · строки 354–361

```
356 Операция — arch >> position
357 Операция — arch >> up
358 Операция — arch >> side
359 Операция — arch >> size
360 Операция — arch >> type
```

<a id="sym-526192"></a>

## UE::Mutable::Private::FShape::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 363 · function

```
bool UE::Mutable::Private::FShape::operator ==(const FShape & o) const
```

AST · строки 363–370

```
365 Возвращает type==o.type && position==o.position && up==o.up && side==o.side && size==o.size
```

<a id="sym-526193"></a>

## UE::Mutable::Private::FParameterDesc::FIntValueDesc::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 424 · function

```
bool UE::Mutable::Private::FParameterDesc::FIntValueDesc::operator ==(const FIntValueDesc & Other) const
```

AST · строки 424–428

```
426 Возвращает Value== Other.Value && Name== Other.Name
```

<a id="sym-526194"></a>

## UE::Mutable::Private::FParameterDesc::FIntValueDesc::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 431 · function

```
void UE::Mutable::Private::FParameterDesc::FIntValueDesc::Serialise(FOutputArchive & Arch) const
```

AST · строки 431–435

```
433 Операция — Arch << Value
434 Операция — Arch << Name
```

<a id="sym-526195"></a>

## UE::Mutable::Private::FParameterDesc::FIntValueDesc::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 438 · function

```
void UE::Mutable::Private::FParameterDesc::FIntValueDesc::Unserialise(FInputArchive & Arch)
```

AST · строки 438–442

```
440 Операция — Arch >> Value
441 Операция — Arch >> Name
```

<a id="sym-526196"></a>

## UE::Mutable::Private::FParameterDesc::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 450 · function

```
bool UE::Mutable::Private::FParameterDesc::operator ==(const FParameterDesc & other) const
```

AST · строки 450–456

```
452 Возвращает Name == other.Name && UID == other.UID && Type == other.Type && DefaultValue == other.DefaultValue && Ranges == other.Ranges && PossibleValues == other.PossibleValues
```

<a id="sym-526197"></a>

## UE::Mutable::Private::FParameterDesc::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 459 · function

```
void UE::Mutable::Private::FParameterDesc::Serialise(FOutputArchive & arch) const
```

AST · строки 459–467

```
461 Операция — arch << Name
462 Операция — arch << UID
463 Операция — arch << Type
464 Операция — arch << DefaultValue
465 Операция — arch << Ranges
466 Операция — arch << PossibleValues
```

<a id="sym-526198"></a>

## UE::Mutable::Private::FParameterDesc::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 470 · function

```
void UE::Mutable::Private::FParameterDesc::Unserialise(FInputArchive & arch)
```

AST · строки 470–478

```
472 Операция — arch >> Name
473 Операция — arch >> UID
474 Операция — arch >> Type
475 Операция — arch >> DefaultValue
476 Операция — arch >> Ranges
477 Операция — arch >> PossibleValues
```

<a id="sym-526199"></a>

## UE::Mutable::Private::FRangeDesc::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 491 · function

```
bool UE::Mutable::Private::FRangeDesc::operator ==(const FRangeDesc & other) const
```

AST · строки 491–498

```
493 Возвращает Name==other.Name && UID == other.UID && DimensionParameter == other.DimensionParameter
```

<a id="sym-526200"></a>

## UE::Mutable::Private::FRangeDesc::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 501 · function

```
void UE::Mutable::Private::FRangeDesc::Serialise(FOutputArchive & Arch) const
```

AST · строки 501–506

```
503 Операция — Arch << Name
504 Операция — Arch << UID
505 Операция — Arch << DimensionParameter
```

<a id="sym-526201"></a>

## UE::Mutable::Private::FRangeDesc::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 509 · function

```
void UE::Mutable::Private::FRangeDesc::Unserialise(FInputArchive & Arch)
```

AST · строки 509–514

```
511 Операция — Arch >> Name
512 Операция — Arch >> UID
513 Операция — Arch >> DimensionParameter
```

<a id="sym-526202"></a>

## UE::Mutable::Private::FParameters::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 533 · prototype

```
UE_API void UE::Mutable::Private::FParameters::Serialise(const FParameters *,FOutputArchive &)
```

Комментарий исходника

```
! Serialisation
```

<a id="sym-526203"></a>

## UE::Mutable::Private::FParameters::StaticUnserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 534 · prototype

```
UE_API TSharedPtr<FParameters> UE::Mutable::Private::FParameters::StaticUnserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528563)

<a id="sym-526204"></a>

## UE::Mutable::Private::FParameters::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 536 · prototype

```
void UE::Mutable::Private::FParameters::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528564)

<a id="sym-526205"></a>

## UE::Mutable::Private::FParameters::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 537 · prototype

```
void UE::Mutable::Private::FParameters::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528565)

<a id="sym-526206"></a>

## UE::Mutable::Private::FParameters::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 540 · prototype

```
UE_API TSharedPtr<FParameters> UE::Mutable::Private::FParameters::Clone() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528566)

Комментарий исходника

```
! Deep clone this object.
```

<a id="sym-526207"></a>

## UE::Mutable::Private::FParameters::GetCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 547 · prototype

```
UE_API int32 UE::Mutable::Private::FParameters::GetCount() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528567)

Комментарий исходника

```
! Return the number of parameters
```

<a id="sym-526208"></a>

## UE::Mutable::Private::FParameters::GetName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 551 · prototype

```
UE_API const FString & UE::Mutable::Private::FParameters::GetName(int32 Index) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528568)

Комментарий исходника

```
! Return the name of the parameter.
! \param index Index of the parameter from 0 to GetCount()-1
```

<a id="sym-526209"></a>

## UE::Mutable::Private::FParameters::GetUid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 555 · prototype

```
UE_API const FGuid & UE::Mutable::Private::FParameters::GetUid(int32 Index) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528569)

Комментарий исходника

```
! Return the Guid of the parameter, resistant to parameter name changes.
! \param index Index of the parameter from 0 to GetCount()-1
```

<a id="sym-526210"></a>

## UE::Mutable::Private::FParameters::Find

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 559 · prototype

```
UE_API int32 UE::Mutable::Private::FParameters::Find(const FString & Name) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528570)

Комментарий исходника

```
! Find the parameter index by name.
! It returns -1 if the parameter doesn't exist.
```

<a id="sym-526211"></a>

## UE::Mutable::Private::FParameters::GetType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 563 · prototype

```
UE_API EParameterType UE::Mutable::Private::FParameters::GetType(int32 Index) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528571)

Комментарий исходника

```
! Return the type of the parameter.
! \param index Index of the parameter from 0 to GetCount()-1
```

<a id="sym-526212"></a>

## UE::Mutable::Private::FParameters::NewRangeIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 567 · prototype

```
UE_API TSharedPtr<FRangeIndex> UE::Mutable::Private::FParameters::NewRangeIndex(int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528572)

Комментарий исходника

```
! Create a new FRangeIndex object to use to access a multi-dimensional parameter.
! It will return nullptr if the parameter is not multidimensional.
```

<a id="sym-526213"></a>

## UE::Mutable::Private::FParameters::GetValueCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 571 · prototype

```
UE_API int32 UE::Mutable::Private::FParameters::GetValueCount(int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528573)

Комментарий исходника

```
! Return the number of values other than the default that have been set to a specific
! parameter.
```

<a id="sym-526214"></a>

## UE::Mutable::Private::FParameters::GetValueIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 576 · prototype

```
UE_API TSharedPtr<FRangeIndex> UE::Mutable::Private::FParameters::GetValueIndex(int32 ParamIndex,int32 ValueIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528574)

Комментарий исходника

```
! Return the FRangeIndex of a value that has been set to a parameter.
! \param paramIndex Index of the parameter from 0 to GetCount()-1
! \param valueIndex Index of the value from 0 to GetValueCount()-1
```

<a id="sym-526215"></a>

## UE::Mutable::Private::FParameters::ClearAllValues

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 580 · prototype

```
UE_API void UE::Mutable::Private::FParameters::ClearAllValues(int32 ParamIndex)
```

[Разбор связанной реализации](symbols-0529.md#sym-528575)

Комментарий исходника

```
! Remove all the multidimensional values for a parameter. The current non-dimensional
! value is kept.
```

<a id="sym-526216"></a>

## UE::Mutable::Private::FParameters::GetBoolValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 586 · prototype

```
UE_API bool UE::Mutable::Private::FParameters::GetBoolValue(int32 Index,const FRangeIndex * Pos=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528576)

Комментарий исходника

```
! Return the value of a boolean parameter.
! \pre The parameter specified by index is a T_BOOL.
! \param index Index of the parameter from 0 to GetCount()-1
! \param pos Only for multidimensional parameters: relevant position to get in the ranges
```

<a id="sym-526217"></a>

## UE::Mutable::Private::FParameters::SetBoolValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 594 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetBoolValue(int32 Index,bool bValue,const FRangeIndex * Pos=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528577)

Комментарий исходника

```
! Set the value of a parameter of type boolean.
! \pre The parameter specified by index is a T_BOOL.
! \param index Index of the parameter from 0 to GetCount()-1
! \param value new value of the parameter
! \param pos optional parameter to set a specific value for the given multidimensional
! position. If null, the value is set for all possible positions.
```

<a id="sym-526218"></a>

## UE::Mutable::Private::FParameters::GetIntPossibleValueCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 598 · prototype

```
UE_API int32 UE::Mutable::Private::FParameters::GetIntPossibleValueCount(int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528578)

Комментарий исходника

```
! Get the number of possible values for this integer parameter.
! If the number is zero, it means any integer value is accepted.
```

<a id="sym-526219"></a>

## UE::Mutable::Private::FParameters::GetIntPossibleValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 602 · prototype

```
UE_API int32 UE::Mutable::Private::FParameters::GetIntPossibleValue(int32 ParamIndex,int32 ValueIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528579)

Комментарий исходника

```
! Get the value of one of the possible values for this integer.
! The paramIndex is in the range of 0 to GetIntPossibleValueCount()-1
```

<a id="sym-526220"></a>

## UE::Mutable::Private::FParameters::GetIntPossibleValueName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 606 · prototype

```
UE_API const FString & UE::Mutable::Private::FParameters::GetIntPossibleValueName(int32 ParamIndex,int32 ValueIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528582)

Комментарий исходника

```
! Get the name of one of the possible values for this integer.
! The paramIndex is in the range of 0 to GetIntPossibleValueCount()-1
```

<a id="sym-526221"></a>

## UE::Mutable::Private::FParameters::GetIntValueIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 610 · prototype

```
UE_API int32 UE::Mutable::Private::FParameters::GetIntValueIndex(int32 ParamIndex,const FString & ValueIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528580)

Комментарий исходника

```
! Get the index of the value of one of the possible values for this integer.
! The paramIndex is in the range of 0 to GetIntPossibleValueCount()-1
```

<a id="sym-526222"></a>

## UE::Mutable::Private::FParameters::GetIntValueIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 614 · prototype

```
UE_API int32 UE::Mutable::Private::FParameters::GetIntValueIndex(int32 ParamIndex,int32 Value) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528581)

Комментарий исходника

```
! Get the index of the value of one of the possible values for this integer.
! The paramIndex is in the range of 0 to GetIntPossibleValueCount()-1
```

<a id="sym-526223"></a>

## UE::Mutable::Private::FParameters::GetIntValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 620 · prototype

```
UE_API int32 UE::Mutable::Private::FParameters::GetIntValue(int32 Index,const FRangeIndex * Pos=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528583)

Комментарий исходника

```
! Return the value of a integer parameter.
! \pre The parameter specified by index is a T_INT.
! \param index Index of the parameter from 0 to GetCount()-1
! \param pos Only for multidimensional parameters: relevant position to get in the ranges
```

<a id="sym-526224"></a>

## UE::Mutable::Private::FParameters::SetIntValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 627 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetIntValue(int32 Index,int32 Value,const FRangeIndex * Pos=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528584)

Комментарий исходника

```
! If the parameter is of the integer type, set its value.
! \param index Index of the parameter from 0 to GetCount()-1
! \param value new value of the parameter. It must be in the possible values for this
! parameter (see GetIntPossibleValue), or the method will leave the value unchanged.
! \param pos Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526225"></a>

## UE::Mutable::Private::FParameters::GetFloatValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 633 · prototype

```
UE_API float UE::Mutable::Private::FParameters::GetFloatValue(int32 Index,const FRangeIndex * Pos=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528585)

Комментарий исходника

```
! Return the value of a float parameter.
! \pre The parameter specified by index is a T_FLOAT.
! \param index Index of the parameter from 0 to GetCount()-1
! \param pos Only for multidimensional parameters: relevant position to get in the ranges
```

<a id="sym-526226"></a>

## UE::Mutable::Private::FParameters::SetFloatValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 639 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetFloatValue(int32 Index,float Value,const FRangeIndex * Pos=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528586)

Комментарий исходника

```
! If the parameter is of the float type, set its value.
! \param index Index of the parameter from 0 to GetCount()-1
! \param value new value of the parameter
! \param pos Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526227"></a>

## UE::Mutable::Private::FParameters::GetColorValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 646 · prototype

```
UE_API void UE::Mutable::Private::FParameters::GetColorValue(int32 Index,FVector4f & OutColor,const FRangeIndex * Pos=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528587)

Комментарий исходника

```
! Return the value of a color parameter.
! \pre The parameter specified by index is a T_FLOAT.
! \param index Index of the parameter from 0 to GetCount()-1
! \param OutColor Values where every resulting color channel will be stored
! \param pos Only for multidimensional parameters: relevant position to get in the ranges
```

<a id="sym-526228"></a>

## UE::Mutable::Private::FParameters::SetColorValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 652 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetColorValue(int32 Index,FVector4f Color,const FRangeIndex * Pos=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528588)

Комментарий исходника

```
! If the parameter is of the color type, set its value.
! \param index Index of the parameter from 0 to GetCount()-1
! \param r,g,b new value of the parameter
! \param pos Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526229"></a>

## UE::Mutable::Private::FParameters::GetProjectorValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 665 · prototype

```
UE_API void UE::Mutable::Private::FParameters::GetProjectorValue(int32 ParameterIndex,EProjectorType * OutProjectionType,FVector3f * OutPos,FVector3f * OutDir,FVector3f * OutUp,FVector3f * OutScale,float * OutProjectionAngle,const FRangeIndex * RangePosition=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528602)

Комментарий исходника

```
! Return the value of a projector parameter, as a 4x4 matrix. The matrix is supposed to be
! a linear transform in column-major.
! \pre The parameter specified by index is a T_PROJECTOR.
! \param ParameterIndex Index of the parameter from 0 to GetCount()-1
! \param OutPos Pointer to where the object-space position coordinates of the projector will be stored.
! \param OutDir Pointer to where the object-space direction vector of the projector will be stored.
! \param OutUp Pointer to where the object-space vertically up direction vector
!         of the projector will be stored. This controls the "roll" angle of the
!         projector.
! \param OutScale Pointer to the projector-space scaling of the projector.
! \param RangePosition Only for multidimensional parameters: relevant position to get in the ranges
```

<a id="sym-526230"></a>

## UE::Mutable::Private::FParameters::SetProjectorValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 683 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetProjectorValue(int32 ParameterIndex,const FVector3f & Pos,const FVector3f & Dir,const FVector3f & Up,const FVector3f & Scale,float ProjectionAngle,const FRangeIndex * RangePosition=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528603)

Комментарий исходника

```
! If the parameter is of the projector type, set its value.
! \param ParameterIndex Index of the parameter from 0 to GetCount()-1
! \param pos Object-space position coordinates of the projector.
! \param dir Object-space direction vector of the projector.
! \param up Object-space vertically up direction vector of the projector.
! \param scale Projector-space scaling of the projector.
! \param projectionAngle [only for Cylindrical projectors], the angle in radians of the
! projection area on the cylinder surface.
! \param RangePosition Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526231"></a>

## UE::Mutable::Private::FParameters::GetTextureValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 696 · prototype

```
UE_API UTexture * UE::Mutable::Private::FParameters::GetTextureValue(int32 Index,const FRangeIndex * Pos=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528591)

Комментарий исходника

```
! Return the value of a Texture parameter.
! \pre The parameter specified by index is a Texture.
! \param Index Index of the parameter from 0 to GetCount()-1
! \param Pos Only for multidimensional parameters: relevant position to set in the ranges
! \return The UTexture specified when setting the image value (\see SetTextureValue)
```

<a id="sym-526232"></a>

## UE::Mutable::Private::FParameters::GetSkeletalMeshValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 699 · prototype

```
UE_API USkeletalMesh * UE::Mutable::Private::FParameters::GetSkeletalMeshValue(int32 Index,const FRangeIndex * Pos=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528589)

<a id="sym-526233"></a>

## UE::Mutable::Private::FParameters::SetTextureValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 704 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetTextureValue(int32 Index,UTexture * Value,const FRangeIndex * Pos=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528592)

Комментарий исходника

```
! If the parameter is of the Texture type, set its value.
! \param Index Index of the parameter from 0 to GetCount()-1
! \param Pos Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526234"></a>

## UE::Mutable::Private::FParameters::SetSkeletalMeshValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 707 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetSkeletalMeshValue(int32 Index,USkeletalMesh * Value,const FRangeIndex * =nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528590)

<a id="sym-526235"></a>

## UE::Mutable::Private::FParameters::GetStringValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 713 · prototype

```
UE_API void UE::Mutable::Private::FParameters::GetStringValue(int32 Index,FString & OutValue,const FRangeIndex * =nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528593)

Комментарий исходника

```
! Return the value of a float parameter.
! \pre The parameter specified by index is a T_FLOAT.
! \param index Index of the parameter from 0 to GetCount()-1
! \param pos Only for multidimensional parameters: relevant position to get in the ranges
```

<a id="sym-526236"></a>

## UE::Mutable::Private::FParameters::SetStringValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 719 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetStringValue(int32 Index,const FString & Value,const FRangeIndex * =nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528594)

Комментарий исходника

```
! If the parameter is of the float type, set its value.
! \param index Index of the parameter from 0 to GetCount()-1
! \param value new value of the parameter
! \param pos Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526237"></a>

## UE::Mutable::Private::FParameters::GetMatrixValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 725 · prototype

```
UE_API void UE::Mutable::Private::FParameters::GetMatrixValue(int32 Index,FMatrix44f & OutValue,const FRangeIndex * =nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528595)

Комментарий исходника

```
! Return the value of a matrix parameter.
! \pre The parameter specified by index is a T_MATRIX.
! \param index Index of the parameter from 0 to GetCount()-1
! \param pos Only for multidimensional parameters: relevant position to get in the ranges
```

<a id="sym-526238"></a>

## UE::Mutable::Private::FParameters::SetMatrixValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 731 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetMatrixValue(int32 Index,const FMatrix44f & Value,const FRangeIndex * Pos=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528596)

Комментарий исходника

```
! If the parameter is of the matrix type, set its value.
! \param index Index of the parameter from 0 to GetCount()-1
! \param value new value of the parameter
! \param pos Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526239"></a>

## UE::Mutable::Private::FParameters::GetMaterialValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 738 · prototype

```
UE_API UMaterialInterface * UE::Mutable::Private::FParameters::GetMaterialValue(int32 Index,const FRangeIndex * RangeIndex=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528597)

Комментарий исходника

```
! Return the value of a Material parameter.
! \pre The parameter specified by index is a T_MATERIAL.
! \param index Index of the parameter from 0 to GetCount()-1
! \param pos Only for multidimensional parameters: relevant position to set in the ranges
! \return The Material interface specified when setting the Material value (\see SetMaterialValue)
```

<a id="sym-526240"></a>

## UE::Mutable::Private::FParameters::SetMaterialValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 744 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetMaterialValue(int32 Index,UMaterialInterface * Value,const FRangeIndex * RangeIndex=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528598)

Комментарий исходника

```
! If the parameter is of the material type, set its value.
! \param index Index of the parameter from 0 to GetCount()-1
! \param Value Material interface to set as value.
! \param pos Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526241"></a>

## UE::Mutable::Private::FParameters::GetInstancedStructValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 751 · prototype

```
UE_API TManagedPtr<const FInstancedStruct> UE::Mutable::Private::FParameters::GetInstancedStructValue(int32 Index,const FRangeIndex * RangeIndex=nullptr) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528599)

Комментарий исходника

```
Return the value of a Instanced Struct parameter.
@pre The parameter specified by index is a T_INSTANCEDSTRUCT.
@param Index Index of the parameter from 0 to GetCount()-1
@param RangeIndex Only for multidimensional parameters: relevant position to set in the ranges
@return The Instanced Struct interface specified when setting the Instanced Struct value (\see SetInstancedStructValue)
```

<a id="sym-526242"></a>

## UE::Mutable::Private::FParameters::SetInstancedStructValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 757 · prototype

```
UE_API void UE::Mutable::Private::FParameters::SetInstancedStructValue(int32 Index,const TManagedPtr<const FInstancedStruct> & Value,const FRangeIndex * RangeIndex=nullptr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528600)

Комментарий исходника

```
! If the parameter is of the Instanced Struct type, set its value.
! \param Index Index of the parameter from 0 to GetCount()-1
! \param Value Instanced Struct interface to set as value.
! \param RangeIndex Only for multidimensional parameters: relevant position to set in the ranges
```

<a id="sym-526243"></a>

## UE::Mutable::Private::FParameters::HasSameValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 761 · prototype

```
UE_API bool UE::Mutable::Private::FParameters::HasSameValue(int32 ThisParamIndex,const TSharedPtr<const FParameters> & Other,int32 OtherParamIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528604)

Комментарий исходника

```
! Utility method to compare the values of a specific parameter with the values of another
! FParameters object. It returns false if type or values are different.
```

<a id="sym-526244"></a>

## UE::Mutable::Private::FParameters::GetProjectorValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 763 · prototype

```
UE_API FProjector UE::Mutable::Private::FParameters::GetProjectorValue(int32 index,const FRangeIndex *) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528601)

<a id="sym-526245"></a>

## UE::Mutable::Private::FParameters::HasMultipleValues

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Parameters.h, строка 767 · prototype

```
UE_API bool UE::Mutable::Private::FParameters::HasMultipleValues(int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528605)

Комментарий исходника

```
Return true if the parameter has any multi-dimensional values set. This is independent to if the model
accepts multi-dimensional parameters for this particular parameter.
```

<a id="sym-526246"></a>

## UE::Mutable::Private::GetPassthroughId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 18 · prototype

```
PASSTHROUGH_ID UE::Mutable::Private::GetPassthroughId(const TSoftObjectPtr<UObject> & SoftObjectPtr)
```

[Разбор связанной реализации](symbols-0529.md#sym-528611)

<a id="sym-526247"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 30 · function

```
UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr()
```

AST · строки 30–34

```
31 Инициализирует — : StableSnapshot(VariantType(TInPlaceType<PASSTHROUGH_ID>{}, PASSTHROUGH_ID_INVALID)) , Resource(MakeShared<VariantType>(StableSnapshot))
33 Пустое тело функции.
```

<a id="sym-526248"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 36 · function

```
UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr(PASSTHROUGH_ID Id)
```

AST · строки 36–40

```
37 Инициализирует — : StableSnapshot(VariantType(TInPlaceType<PASSTHROUGH_ID>{}, Id)) , Resource(MakeShared<VariantType>(StableSnapshot))
39 Пустое тело функции.
```

<a id="sym-526249"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 42 · function

```
UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr(T * Object)
```

AST · строки 42–46

```
43 Инициализирует — : StableSnapshot(VariantType(TInPlaceType<TStrongObjectPtr<UObject>>{}, Object)) , Resource(MakeShared<VariantType>(StableSnapshot))
45 Пустое тело функции.
```

<a id="sym-526250"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 48 · prototype

```
UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr(const TPassthroughObjectPtr & Other)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526251"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 51 · function

```
UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr(const TPassthroughObjectPtr<OtherObjectType> & Other)
```

AST · строки 51–55

```
52 Инициализирует — : StableSnapshot(Other.StableSnapshot) , Resource(Other.Resource)
54 Пустое тело функции.
```

<a id="sym-526252"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 57 · prototype

```
UE::Mutable::Private::TPassthroughObjectPtr::TPassthroughObjectPtr(TPassthroughObjectPtr && Other)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526253"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 58 · prototype

```
TPassthroughObjectPtr & UE::Mutable::Private::TPassthroughObjectPtr::operator =(const TPassthroughObjectPtr & Other)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-526254"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 59 · prototype

```
TPassthroughObjectPtr & UE::Mutable::Private::TPassthroughObjectPtr::operator =(TPassthroughObjectPtr && Other)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-526255"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 61 · function

```
bool UE::Mutable::Private::TPassthroughObjectPtr::operator ==(const TPassthroughObjectPtr & Other) const
```

Результат определяет оператор == для левого операнда StableSnapshot и правого операнда Other.StableSnapshot.

AST · строки 61–64

```
63 Возвращает StableSnapshot == Other.StableSnapshot
```

<a id="sym-526256"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 66 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const TPassthroughObjectPtr & Object)
```

AST · строки 66–70

```
68 Объявляет — uint32 Hash = GetTypeHash(Object.Resource);
69 Возвращает Hash
```

<a id="sym-526257"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::IsResolved

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 72 · function

```
bool UE::Mutable::Private::TPassthroughObjectPtr::IsResolved() const
```

AST · строки 72–75

```
74 Возвращает Resource->IsType<TStrongObjectPtr<UObject>>()
```

<a id="sym-526258"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 77 · function

```
T * UE::Mutable::Private::TPassthroughObjectPtr::Get() const
```

AST · строки 77–91

```
79 Если (Resource->IsType<PASSTHROUGH_ID>())
81   Возвращает nullptr
84 Объявляет — UObject* Object = Resource->Get<TStrongObjectPtr<UObject>>().Get();
85 Если (!Object)
87   Возвращает nullptr
90 Возвращает CastChecked<T>(Object)
```

<a id="sym-526259"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::GetId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 93 · function

```
PASSTHROUGH_ID UE::Mutable::Private::TPassthroughObjectPtr::GetId() const
```

AST · строки 93–101

```
95 Если (StableSnapshot.IsType<PASSTHROUGH_ID>())
97   Возвращает StableSnapshot.Get<PASSTHROUGH_ID>()
100 Возвращает PASSTHROUGH_ID_INVALID
```

<a id="sym-526260"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::Reset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 103 · function

```
PASSTHROUGH_ID UE::Mutable::Private::TPassthroughObjectPtr::Reset()
```

AST · строки 103–116

```
105 Объявляет — PASSTHROUGH_ID Id = PASSTHROUGH_ID_INVALID;
107 Если (StableSnapshot.IsType<PASSTHROUGH_ID>())
109   Записывает в Id значение StableSnapshot.Get<PASSTHROUGH_ID>()
112 Записывает в StableSnapshot значение VariantType(TInPlaceType<PASSTHROUGH_ID>{}, PASSTHROUGH_ID_INVALID)
113 Записывает в Resource значение MakeShared<VariantType>(StableSnapshot)
115 Возвращает Id
```

<a id="sym-526261"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 118 · function

```
bool UE::Mutable::Private::TPassthroughObjectPtr::IsValid() const
```

AST · строки 118–121

```
120 Возвращает StableSnapshot.IsType<TStrongObjectPtr<UObject>>() || StableSnapshot.Get<PASSTHROUGH_ID>() != PASSTHROUGH_ID_INVALID
```

<a id="sym-526262"></a>

## UE::Mutable::Private::TPassthroughObjectPtr::operator bool

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 123 · function

```
UE::Mutable::Private::TPassthroughObjectPtr::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает IsValid()
```

<a id="sym-526263"></a>

## UE::Mutable::Private::FPassthroughObjectLoader::FindChecked

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 140 · function

```
TPassthroughObjectPtr<T> UE::Mutable::Private::FPassthroughObjectLoader::FindChecked(PASSTHROUGH_ID Id)
```

AST · строки 140–150

```
142 Если (Id == PASSTHROUGH_ID_INVALID)
144   Возвращает {}
146 Иначе
148   Возвращает PassthroughObjects.FindChecked(Id)
```

<a id="sym-526264"></a>

## UE::Mutable::Private::FPassthroughObjectLoader::Add

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 153 · function

```
void UE::Mutable::Private::FPassthroughObjectLoader::Add(PASSTHROUGH_ID Id)
```

AST · строки 153–159

```
155 Если (Id != PASSTHROUGH_ID_INVALID)
157   Вызывает PassthroughObjects.Add(Id, TPassthroughObjectPtr<T>(Id))
```

<a id="sym-526265"></a>

## UE::Mutable::Private::FPassthroughObjectLoader::Load

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 161 · prototype

```
void UE::Mutable::Private::FPassthroughObjectLoader::Load(const TMap<PASSTHROUGH_ID,TSoftObjectPtr<UObject>> & ResolutionMap,TArray<FSoftObjectPath> & AssetsToStream) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528612)

<a id="sym-526266"></a>

## UE::Mutable::Private::FPassthroughObjectLoader::Resolve

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PassthroughObject.h, строка 163 · prototype

```
void UE::Mutable::Private::FPassthroughObjectLoader::Resolve(TMap<PASSTHROUGH_ID,TSoftObjectPtr<UObject>> & ResolutionMap)
```

[Разбор связанной реализации](symbols-0529.md#sym-528613)

<a id="sym-526267"></a>

## UE::Mutable::Private::FBodyShape::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 30 · function

```
bool UE::Mutable::Private::FBodyShape::operator ==(const FBodyShape & Other) const
```

AST · строки 30–33

```
32 Возвращает Flags == Other.Flags && Name == Other.Name
```

<a id="sym-526268"></a>

## UE::Mutable::Private::FBodyShape::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 35 · prototype

```
void UE::Mutable::Private::FBodyShape::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528616)

<a id="sym-526269"></a>

## UE::Mutable::Private::FBodyShape::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 36 · prototype

```
void UE::Mutable::Private::FBodyShape::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528617)

<a id="sym-526270"></a>

## UE::Mutable::Private::FSphereBody::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 44 · function

```
bool UE::Mutable::Private::FSphereBody::operator ==(const FSphereBody & Other) const
```

AST · строки 44–47

```
46 Возвращает FBodyShape::operator==(Other) && Position == Other.Position && Radius == Other.Radius
```

<a id="sym-526271"></a>

## UE::Mutable::Private::FSphereBody::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 49 · prototype

```
void UE::Mutable::Private::FSphereBody::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528618)

<a id="sym-526272"></a>

## UE::Mutable::Private::FSphereBody::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 50 · prototype

```
void UE::Mutable::Private::FSphereBody::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528619)

<a id="sym-526273"></a>

## UE::Mutable::Private::FBoxBody::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 59 · function

```
bool UE::Mutable::Private::FBoxBody::operator ==(const FBoxBody & Other) const
```

AST · строки 59–62

```
61 Возвращает FBodyShape::operator==(Other) && Position == Other.Position && Orientation == Other.Orientation && Size == Other.Size
```

<a id="sym-526274"></a>

## UE::Mutable::Private::FBoxBody::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 64 · prototype

```
void UE::Mutable::Private::FBoxBody::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528620)

<a id="sym-526275"></a>

## UE::Mutable::Private::FBoxBody::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 65 · prototype

```
void UE::Mutable::Private::FBoxBody::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528621)

<a id="sym-526276"></a>

## UE::Mutable::Private::FSphylBody::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 75 · function

```
bool UE::Mutable::Private::FSphylBody::operator ==(const FSphylBody & Other) const
```

AST · строки 75–82

```
77 Возвращает FBodyShape::operator==(Other) && Position == Other.Position && Orientation == Other.Orientation && Radius == Other.Radius && Length == Other.Length
```

<a id="sym-526277"></a>

## UE::Mutable::Private::FSphylBody::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 84 · prototype

```
void UE::Mutable::Private::FSphylBody::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528622)

<a id="sym-526278"></a>

## UE::Mutable::Private::FSphylBody::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 85 · prototype

```
void UE::Mutable::Private::FSphylBody::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528623)

<a id="sym-526279"></a>

## UE::Mutable::Private::FTaperedCapsuleBody::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 96 · function

```
bool UE::Mutable::Private::FTaperedCapsuleBody::operator ==(const FTaperedCapsuleBody & Other) const
```

AST · строки 96–104

```
98 Возвращает FBodyShape::operator==(Other) && Position == Other.Position && Orientation == Other.Orientation && Radius0 == Other.Radius0 && Radius1 == Other.Radius1 && Length == Other.Length
```

<a id="sym-526280"></a>

## UE::Mutable::Private::FTaperedCapsuleBody::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 106 · prototype

```
void UE::Mutable::Private::FTaperedCapsuleBody::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528624)

<a id="sym-526281"></a>

## UE::Mutable::Private::FTaperedCapsuleBody::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 107 · prototype

```
void UE::Mutable::Private::FTaperedCapsuleBody::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528625)

<a id="sym-526282"></a>

## UE::Mutable::Private::FConvexBody::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 117 · function

```
bool UE::Mutable::Private::FConvexBody::operator ==(const FConvexBody & Other) const
```

AST · строки 117–123

```
119 Возвращает FBodyShape::operator==(Other) && Vertices == Other.Vertices && Indices == Other.Indices && Transform.Equals(Other.Transform)
```

<a id="sym-526283"></a>

## UE::Mutable::Private::FConvexBody::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 125 · prototype

```
void UE::Mutable::Private::FConvexBody::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528626)

<a id="sym-526284"></a>

## UE::Mutable::Private::FConvexBody::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 126 · prototype

```
void UE::Mutable::Private::FConvexBody::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528627)

<a id="sym-526285"></a>

## UE::Mutable::Private::FPhysicsBodyAggregate::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 137 · function

```
bool UE::Mutable::Private::FPhysicsBodyAggregate::operator ==(const FPhysicsBodyAggregate & Other) const
```

AST · строки 137–144

```
139 Возвращает Spheres == Other.Spheres && Boxes == Other.Boxes && Sphyls == Other.Sphyls && TaperedCapsules == Other.TaperedCapsules && Convex == Other.Convex
```

<a id="sym-526286"></a>

## UE::Mutable::Private::FPhysicsBodyAggregate::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 146 · prototype

```
void UE::Mutable::Private::FPhysicsBodyAggregate::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528628)

<a id="sym-526287"></a>

## UE::Mutable::Private::FPhysicsBodyAggregate::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 147 · prototype

```
void UE::Mutable::Private::FPhysicsBodyAggregate::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528629)

<a id="sym-526288"></a>

## UE::Mutable::Private::FPhysicsBody::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 154 · prototype

```
UE_API TManagedPtr<FPhysicsBody> UE::Mutable::Private::FPhysicsBody::Clone() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528630)

<a id="sym-526289"></a>

## UE::Mutable::Private::FPhysicsBody::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 157 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::Serialise(const FPhysicsBody *,FOutputArchive &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528614)

Комментарий исходника

```
! Serialisation
```

<a id="sym-526290"></a>

## UE::Mutable::Private::FPhysicsBody::StaticUnserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 158 · prototype

```
UE_API TManagedPtr<FPhysicsBody> UE::Mutable::Private::FPhysicsBody::StaticUnserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528615)

<a id="sym-526291"></a>

## UE::Mutable::Private::FPhysicsBody::SetCustomId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 162 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetCustomId(int32 Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-526292"></a>

## UE::Mutable::Private::FPhysicsBody::GetCustomId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 163 · prototype

```
UE_API int32 UE::Mutable::Private::FPhysicsBody::GetCustomId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-526293"></a>

## UE::Mutable::Private::FPhysicsBody::SetBodyCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 165 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetBodyCount(int32 B)
```

[Разбор связанной реализации](symbols-0529.md#sym-528631)

<a id="sym-526294"></a>

## UE::Mutable::Private::FPhysicsBody::GetBodyCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 166 · prototype

```
UE_API int32 UE::Mutable::Private::FPhysicsBody::GetBodyCount() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528632)

<a id="sym-526295"></a>

## UE::Mutable::Private::FPhysicsBody::SetBody

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 168 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetBody(int32 BodyIndex,FName BoneName)
```

[Разбор связанной реализации](symbols-0529.md#sym-528633)

<a id="sym-526296"></a>

## UE::Mutable::Private::FPhysicsBody::GetBodyBoneName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 170 · prototype

```
UE_API FName UE::Mutable::Private::FPhysicsBody::GetBodyBoneName(int32 Index) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528634)

<a id="sym-526297"></a>

## UE::Mutable::Private::FPhysicsBody::GetSphereCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 172 · prototype

```
UE_API int32 UE::Mutable::Private::FPhysicsBody::GetSphereCount(int32 B) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528635)

<a id="sym-526298"></a>

## UE::Mutable::Private::FPhysicsBody::GetBoxCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 173 · prototype

```
UE_API int32 UE::Mutable::Private::FPhysicsBody::GetBoxCount(int32 B) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528636)

<a id="sym-526299"></a>

## UE::Mutable::Private::FPhysicsBody::GetConvexCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 174 · prototype

```
UE_API int32 UE::Mutable::Private::FPhysicsBody::GetConvexCount(int32 B) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528637)

<a id="sym-526300"></a>

## UE::Mutable::Private::FPhysicsBody::GetSphylCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 175 · prototype

```
UE_API int32 UE::Mutable::Private::FPhysicsBody::GetSphylCount(int32 B) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528638)

<a id="sym-526301"></a>

## UE::Mutable::Private::FPhysicsBody::GetTaperedCapsuleCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 176 · prototype

```
UE_API int32 UE::Mutable::Private::FPhysicsBody::GetTaperedCapsuleCount(int32 B) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528639)

<a id="sym-526302"></a>

## UE::Mutable::Private::FPhysicsBody::SetSphereCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 178 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetSphereCount(int32 B,int32 Count)
```

[Разбор связанной реализации](symbols-0529.md#sym-528640)

<a id="sym-526303"></a>

## UE::Mutable::Private::FPhysicsBody::SetBoxCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 179 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetBoxCount(int32 B,int32 Count)
```

[Разбор связанной реализации](symbols-0529.md#sym-528641)

<a id="sym-526304"></a>

## UE::Mutable::Private::FPhysicsBody::SetConvexCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 180 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetConvexCount(int32 B,int32 Count)
```

[Разбор связанной реализации](symbols-0529.md#sym-528642)

<a id="sym-526305"></a>

## UE::Mutable::Private::FPhysicsBody::SetSphylCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 181 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetSphylCount(int32 B,int32 Count)
```

[Разбор связанной реализации](symbols-0529.md#sym-528643)

<a id="sym-526306"></a>

## UE::Mutable::Private::FPhysicsBody::SetTaperedCapsuleCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 182 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetTaperedCapsuleCount(int32 B,int32 Count)
```

[Разбор связанной реализации](symbols-0529.md#sym-528644)

<a id="sym-526307"></a>

## UE::Mutable::Private::FPhysicsBody::SetSphere

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 184 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetSphere(int32 B,int32 I,FVector3f Position,float Radius)
```

[Разбор связанной реализации](symbols-0529.md#sym-528645)

<a id="sym-526308"></a>

## UE::Mutable::Private::FPhysicsBody::SetBox

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 188 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetBox(int32 B,int32 I,FVector3f Position,FQuat4f Orientation,FVector3f Size)
```

[Разбор связанной реализации](symbols-0529.md#sym-528646)

<a id="sym-526309"></a>

## UE::Mutable::Private::FPhysicsBody::SetConvexMesh

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 192 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetConvexMesh(int32 B,int32 I,TArrayView<const FVector3f> Vertices,TArrayView<const int32> Indices)
```

[Разбор связанной реализации](symbols-0529.md#sym-528647)

<a id="sym-526310"></a>

## UE::Mutable::Private::FPhysicsBody::SetConvexTransform

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 196 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetConvexTransform(int32 B,int32 I,const FTransform3f & Transform)
```

[Разбор связанной реализации](symbols-0529.md#sym-528648)

<a id="sym-526311"></a>

## UE::Mutable::Private::FPhysicsBody::SetSphyl

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 200 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetSphyl(int32 B,int32 I,FVector3f Position,FQuat4f Orientation,float Radius,float Length)
```

[Разбор связанной реализации](symbols-0529.md#sym-528649)

<a id="sym-526312"></a>

## UE::Mutable::Private::FPhysicsBody::SetTaperedCapsule

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 205 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetTaperedCapsule(int32 B,int32 I,FVector3f Position,FQuat4f Orientation,float Radius0,float Radius1,float Length)
```

[Разбор связанной реализации](symbols-0529.md#sym-528660)

<a id="sym-526313"></a>

## UE::Mutable::Private::FPhysicsBody::SetSphereFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 210 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetSphereFlags(int32 B,int32 I,uint32 Flags)
```

[Разбор связанной реализации](symbols-0529.md#sym-528650)

<a id="sym-526314"></a>

## UE::Mutable::Private::FPhysicsBody::SetBoxFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 211 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetBoxFlags(int32 B,int32 I,uint32 Flags)
```

[Разбор связанной реализации](symbols-0529.md#sym-528651)

<a id="sym-526315"></a>

## UE::Mutable::Private::FPhysicsBody::SetConvexFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 212 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetConvexFlags(int32 B,int32 I,uint32 Flags)
```

[Разбор связанной реализации](symbols-0529.md#sym-528652)

<a id="sym-526316"></a>

## UE::Mutable::Private::FPhysicsBody::SetSphylFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 213 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetSphylFlags(int32 B,int32 I,uint32 Flags)
```

[Разбор связанной реализации](symbols-0529.md#sym-528653)

<a id="sym-526317"></a>

## UE::Mutable::Private::FPhysicsBody::SetTaperedCapsuleFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 214 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetTaperedCapsuleFlags(int32 B,int32 I,uint32 Flags)
```

[Разбор связанной реализации](symbols-0529.md#sym-528654)

<a id="sym-526318"></a>

## UE::Mutable::Private::FPhysicsBody::SetSphereName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 216 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetSphereName(int32 B,int32 I,const char * Name)
```

[Разбор связанной реализации](symbols-0529.md#sym-528655)

<a id="sym-526319"></a>

## UE::Mutable::Private::FPhysicsBody::SetBoxName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 217 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetBoxName(int32 B,int32 I,const char * Name)
```

[Разбор связанной реализации](symbols-0529.md#sym-528656)

<a id="sym-526320"></a>

## UE::Mutable::Private::FPhysicsBody::SetConvexName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 218 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetConvexName(int32 B,int32 I,const char * Name)
```

[Разбор связанной реализации](symbols-0529.md#sym-528657)

<a id="sym-526321"></a>

## UE::Mutable::Private::FPhysicsBody::SetSphylName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 219 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetSphylName(int32 B,int32 I,const char * Name)
```

[Разбор связанной реализации](symbols-0529.md#sym-528658)

<a id="sym-526322"></a>

## UE::Mutable::Private::FPhysicsBody::SetTaperedCapsuleName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 220 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::SetTaperedCapsuleName(int32 B,int32 I,const char * Name)
```

[Разбор связанной реализации](symbols-0529.md#sym-528659)

<a id="sym-526323"></a>

## UE::Mutable::Private::FPhysicsBody::GetSphere

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 222 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::GetSphere(int32 B,int32 I,FVector3f & OutPosition,float & OutRadius) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528661)

<a id="sym-526324"></a>

## UE::Mutable::Private::FPhysicsBody::GetBox

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 226 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::GetBox(int32 B,int32 I,FVector3f & OutPosition,FQuat4f & OutOrientation,FVector3f & OutSize) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528662)

<a id="sym-526325"></a>

## UE::Mutable::Private::FPhysicsBody::GetConvex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 230 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::GetConvex(int32 B,int32 I,TArrayView<const FVector3f> & OutVertices,TArrayView<const int32> & OutIndices,FTransform3f & OutTransform) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528663)

<a id="sym-526326"></a>

## UE::Mutable::Private::FPhysicsBody::GetConvexMeshView

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 234 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::GetConvexMeshView(int32 B,int32 I,TArrayView<FVector3f> & OutVerticesView,TArrayView<int32> & OutIndicesView)
```

[Разбор связанной реализации](symbols-0529.md#sym-528664)

<a id="sym-526327"></a>

## UE::Mutable::Private::FPhysicsBody::GetConvexTransform

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 238 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::GetConvexTransform(int32 B,int32 I,FTransform3f & OutTransform) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528665)

<a id="sym-526328"></a>

## UE::Mutable::Private::FPhysicsBody::GetSphyl

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 242 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::GetSphyl(int32 B,int32 I,FVector3f & OutPosition,FQuat4f & OutOrientation,float & OutRadius,float & OutLength) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528666)

<a id="sym-526329"></a>

## UE::Mutable::Private::FPhysicsBody::GetTaperedCapsule

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 247 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::GetTaperedCapsule(int32 B,int32 I,FVector3f & OutPosition,FQuat4f & OutOrientation,float & OutRadius0,float & OutRadius1,float & OutLength) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528667)

<a id="sym-526330"></a>

## UE::Mutable::Private::FPhysicsBody::GetSphereFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 252 · prototype

```
UE_API uint32 UE::Mutable::Private::FPhysicsBody::GetSphereFlags(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528668)

<a id="sym-526331"></a>

## UE::Mutable::Private::FPhysicsBody::GetBoxFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 253 · prototype

```
UE_API uint32 UE::Mutable::Private::FPhysicsBody::GetBoxFlags(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528669)

<a id="sym-526332"></a>

## UE::Mutable::Private::FPhysicsBody::GetConvexFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 254 · prototype

```
UE_API uint32 UE::Mutable::Private::FPhysicsBody::GetConvexFlags(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528670)

<a id="sym-526333"></a>

## UE::Mutable::Private::FPhysicsBody::GetSphylFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 255 · prototype

```
UE_API uint32 UE::Mutable::Private::FPhysicsBody::GetSphylFlags(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528671)

<a id="sym-526334"></a>

## UE::Mutable::Private::FPhysicsBody::GetTaperedCapsuleFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 256 · prototype

```
UE_API uint32 UE::Mutable::Private::FPhysicsBody::GetTaperedCapsuleFlags(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528672)

<a id="sym-526335"></a>

## UE::Mutable::Private::FPhysicsBody::GetSphereName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 258 · prototype

```
UE_API const FString & UE::Mutable::Private::FPhysicsBody::GetSphereName(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528673)

<a id="sym-526336"></a>

## UE::Mutable::Private::FPhysicsBody::GetBoxName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 259 · prototype

```
UE_API const FString & UE::Mutable::Private::FPhysicsBody::GetBoxName(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528674)

<a id="sym-526337"></a>

## UE::Mutable::Private::FPhysicsBody::GetConvexName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 260 · prototype

```
UE_API const FString & UE::Mutable::Private::FPhysicsBody::GetConvexName(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528675)

<a id="sym-526338"></a>

## UE::Mutable::Private::FPhysicsBody::GetSphylName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 261 · prototype

```
UE_API const FString & UE::Mutable::Private::FPhysicsBody::GetSphylName(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528676)

<a id="sym-526339"></a>

## UE::Mutable::Private::FPhysicsBody::GetTaperedCapsuleName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 262 · prototype

```
UE_API const FString & UE::Mutable::Private::FPhysicsBody::GetTaperedCapsuleName(int32 B,int32 I) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528677)

<a id="sym-526340"></a>

## UE::Mutable::Private::FPhysicsBody::ConvertBoneIdsToNames

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 264 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::ConvertBoneIdsToNames(const TMap<uint32,FName> & ConstantNames)
```

[Разбор связанной реализации](symbols-0529.md#sym-528678)

<a id="sym-526341"></a>

## UE::Mutable::Private::FPhysicsBody::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 276 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528679)

<a id="sym-526342"></a>

## UE::Mutable::Private::FPhysicsBody::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 277 · prototype

```
UE_API void UE::Mutable::Private::FPhysicsBody::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0529.md#sym-528680)

<a id="sym-526343"></a>

## UE::Mutable::Private::FPhysicsBody::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/PhysicsBody.h, строка 280 · function

```
bool UE::Mutable::Private::FPhysicsBody::operator ==(const FPhysicsBody & Other) const
```

AST · строки 280–286

```
282 Возвращает CustomId == Other.CustomId && BoneIds == Other.BoneIds && Bodies == Other.Bodies && bBodiesModified == Other.bBodiesModified
```

<a id="sym-526344"></a>

## UE::Mutable::Private::FCacheAddress::FCacheAddress

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 37 · function

```
UE::Mutable::Private::FCacheAddress::FCacheAddress()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-526345"></a>

## UE::Mutable::Private::FCacheAddress::FCacheAddress

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 41 · function

```
UE::Mutable::Private::FCacheAddress::FCacheAddress(FOperation::ADDRESS InAt,uint16 InExecutionIndex,uint16 InExecutionOptions,FScheduledOp::EType InType=FScheduledOp::EType::Full)
```

AST · строки 41–44

```
42 Инициализирует — : At(InAt), ExecutionIndex(InExecutionIndex), ExecutionOptions(InExecutionOptions), Type(static_cast<uint16>(InType))
43 Пустое тело функции.
```

<a id="sym-526346"></a>

## UE::Mutable::Private::FCacheAddress::FCacheAddress

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 46 · function

```
UE::Mutable::Private::FCacheAddress::FCacheAddress(FOperation::ADDRESS InAt,const FScheduledOp & Item)
```

AST · строки 46–49

```
47 Инициализирует — : At(InAt), ExecutionIndex(Item.ExecutionIndex), ExecutionOptions(Item.ExecutionOptions), Type(static_cast<uint16>(Item.Type))
48 Пустое тело функции.
```

<a id="sym-526347"></a>

## UE::Mutable::Private::FCacheAddress::FCacheAddress

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 51 · function

```
UE::Mutable::Private::FCacheAddress::FCacheAddress(const FScheduledOp & Item)
```

AST · строки 51–54

```
52 Инициализирует — : At(Item.At), ExecutionIndex(Item.ExecutionIndex), ExecutionOptions(Item.ExecutionOptions), Type(static_cast<uint16>(Item.Type))
53 Пустое тело функции.
```

<a id="sym-526348"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 57 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FCacheAddress & Address)
```

AST · строки 57–66

```
59 Объявляет — uint32 Hash = Address.At;
61 Записывает в Hash значение HashCombineFast(Hash, static_cast<uint32>(Address.ExecutionIndex))
62 Записывает в Hash значение HashCombineFast(Hash, static_cast<uint32>(Address.ExecutionOptions))
63 Записывает в Hash значение HashCombineFast(Hash, static_cast<uint32>(Address.Type))
65 Возвращает Hash
```

<a id="sym-526349"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 68 · function

```
bool UE::Mutable::Private::operator ==(FCacheAddress A,FCacheAddress B)
```

AST · строки 68–71

```
70 Возвращает (A.At == B.At) & (A.ExecutionIndex == B.ExecutionIndex) & (A.ExecutionOptions == B.ExecutionOptions) & (A.Type == B.Type)
```

<a id="sym-526350"></a>

## UE::Mutable::Private::FProgramCache::GetInternals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 88 · prototype

```
ProgramCacheInternals::FProgramCacheInternals * UE::Mutable::Private::FProgramCache::GetInternals() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528739)

<a id="sym-526351"></a>

## UE::Mutable::Private::FProgramCache::FProgramCache

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 115 · prototype

```
UE::Mutable::Private::FProgramCache::FProgramCache()
```

[Разбор связанной реализации](symbols-0529.md#sym-528737)

<a id="sym-526352"></a>

## UE::Mutable::Private::FProgramCache::FProgramCache

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 117 · prototype

```
UE::Mutable::Private::FProgramCache::FProgramCache(const FProgramCache &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-526353"></a>

## UE::Mutable::Private::FProgramCache::FProgramCache

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 118 · prototype

```
UE::Mutable::Private::FProgramCache::FProgramCache(FProgramCache &&)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-526354"></a>

## UE::Mutable::Private::FProgramCache::~FProgramCache

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 120 · prototype

```
UE::Mutable::Private::FProgramCache::~FProgramCache()
```

[Разбор связанной реализации](symbols-0529.md#sym-528738)

<a id="sym-526355"></a>

## UE::Mutable::Private::FProgramCache::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 122 · prototype

```
FProgramCache & UE::Mutable::Private::FProgramCache::operator =(const FProgramCache &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-526356"></a>

## UE::Mutable::Private::FProgramCache::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 123 · prototype

```
FProgramCache & UE::Mutable::Private::FProgramCache::operator =(FProgramCache &&)
```

Явное объявление · строки 123–123

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-526357"></a>

## UE::Mutable::Private::FProgramCache::Clear

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 126 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::Clear(EClearFlags Flags)
```

[Разбор связанной реализации](symbols-0529.md#sym-528784)

Комментарий исходника

```
Clear cache.
```

<a id="sym-526358"></a>

## UE::Mutable::Private::FProgramCache::IsSet

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 128 · prototype

```
bool UE::Mutable::Private::FProgramCache::IsSet(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528744)

<a id="sym-526359"></a>

## UE::Mutable::Private::FProgramCache::UpdateHitCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 129 · prototype

```
void UE::Mutable::Private::FProgramCache::UpdateHitCount(FCacheAddress Address,int8 Differential)
```

[Разбор связанной реализации](symbols-0529.md#sym-528743)

<a id="sym-526360"></a>

## UE::Mutable::Private::FProgramCache::LockAddress

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 130 · prototype

```
void UE::Mutable::Private::FProgramCache::LockAddress(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528740)

<a id="sym-526361"></a>

## UE::Mutable::Private::FProgramCache::MarkAddressToKeep

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 131 · prototype

```
void UE::Mutable::Private::FProgramCache::MarkAddressToKeep(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528741)

<a id="sym-526362"></a>

## UE::Mutable::Private::FProgramCache::SetAborted

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 132 · prototype

```
void UE::Mutable::Private::FProgramCache::SetAborted(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528742)

<a id="sym-526363"></a>

## UE::Mutable::Private::FProgramCache::IsAborted

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 133 · prototype

```
bool UE::Mutable::Private::FProgramCache::IsAborted(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528745)

<a id="sym-526364"></a>

## UE::Mutable::Private::FProgramCache::GetBoolIfSet

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 135 · prototype

```
UE_API bool UE::Mutable::Private::FProgramCache::GetBoolIfSet(FCacheAddress Address,bool & bOutValue)
```

[Разбор связанной реализации](symbols-0529.md#sym-528764)

<a id="sym-526365"></a>

## UE::Mutable::Private::FProgramCache::GetMaterialIfSet

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 136 · prototype

```
UE_API bool UE::Mutable::Private::FProgramCache::GetMaterialIfSet(FCacheAddress Address,TManagedPtr<const FMaterial> & bOutValue)
```

[Разбор связанной реализации](symbols-0529.md#sym-528765)

<a id="sym-526366"></a>

## UE::Mutable::Private::FProgramCache::LoadBool

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 138 · prototype

```
UE_API bool UE::Mutable::Private::FProgramCache::LoadBool(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528766)

<a id="sym-526367"></a>

## UE::Mutable::Private::FProgramCache::LoadScalar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 139 · prototype

```
UE_API float UE::Mutable::Private::FProgramCache::LoadScalar(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528767)

<a id="sym-526368"></a>

## UE::Mutable::Private::FProgramCache::LoadInt

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 140 · prototype

```
UE_API int32 UE::Mutable::Private::FProgramCache::LoadInt(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528768)

<a id="sym-526369"></a>

## UE::Mutable::Private::FProgramCache::LoadColor

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 141 · prototype

```
UE_API FVector4f UE::Mutable::Private::FProgramCache::LoadColor(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528769)

<a id="sym-526370"></a>

## UE::Mutable::Private::FProgramCache::LoadMatrix

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 142 · prototype

```
UE_API FMatrix44f UE::Mutable::Private::FProgramCache::LoadMatrix(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528770)

<a id="sym-526371"></a>

## UE::Mutable::Private::FProgramCache::LoadProjector

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 143 · prototype

```
UE_API FProjector UE::Mutable::Private::FProgramCache::LoadProjector(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528771)

<a id="sym-526372"></a>

## UE::Mutable::Private::FProgramCache::LoadInstance

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 144 · prototype

```
UE_API TManagedPtr<const FInstance> UE::Mutable::Private::FProgramCache::LoadInstance(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528780)

<a id="sym-526373"></a>

## UE::Mutable::Private::FProgramCache::LoadImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 145 · prototype

```
UE_API TManagedPtr<const FImage> UE::Mutable::Private::FProgramCache::LoadImage(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528774)

<a id="sym-526374"></a>

## UE::Mutable::Private::FProgramCache::LoadMesh

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 146 · prototype

```
UE_API TManagedPtr<const FMesh> UE::Mutable::Private::FProgramCache::LoadMesh(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528775)

<a id="sym-526375"></a>

## UE::Mutable::Private::FProgramCache::LoadLOD

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 147 · prototype

```
UE_API TManagedPtr<const FLOD> UE::Mutable::Private::FProgramCache::LoadLOD(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528776)

<a id="sym-526376"></a>

## UE::Mutable::Private::FProgramCache::LoadSkeletalMesh

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 148 · prototype

```
UE_API TManagedPtr<const FSkeletalMesh> UE::Mutable::Private::FProgramCache::LoadSkeletalMesh(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528777)

<a id="sym-526377"></a>

## UE::Mutable::Private::FProgramCache::LoadMaterial

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 149 · prototype

```
UE_API TManagedPtr<const FMaterial> UE::Mutable::Private::FProgramCache::LoadMaterial(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528772)

<a id="sym-526378"></a>

## UE::Mutable::Private::FProgramCache::LoadLayout

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 150 · prototype

```
UE_API TManagedPtr<const FLayout> UE::Mutable::Private::FProgramCache::LoadLayout(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528778)

<a id="sym-526379"></a>

## UE::Mutable::Private::FProgramCache::LoadString

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 151 · prototype

```
UE_API TManagedPtr<const String> UE::Mutable::Private::FProgramCache::LoadString(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528779)

<a id="sym-526380"></a>

## UE::Mutable::Private::FProgramCache::LoadExtensionData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 152 · prototype

```
UE_API TManagedPtr<const FExtensionData> UE::Mutable::Private::FProgramCache::LoadExtensionData(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528781)

<a id="sym-526381"></a>

## UE::Mutable::Private::FProgramCache::LoadInstancedStruct

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 153 · prototype

```
UE_API TManagedPtr<const FInstancedStruct> UE::Mutable::Private::FProgramCache::LoadInstancedStruct(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528773)

<a id="sym-526382"></a>

## UE::Mutable::Private::FProgramCache::LoadImageDesc

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 154 · prototype

```
UE_API FExtendedImageDesc UE::Mutable::Private::FProgramCache::LoadImageDesc(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528782)

<a id="sym-526383"></a>

## UE::Mutable::Private::FProgramCache::LoadVoid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 155 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::LoadVoid(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528783)

<a id="sym-526384"></a>

## UE::Mutable::Private::FProgramCache::StoreBool

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 157 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreBool(FCacheAddress Address,bool Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528746)

<a id="sym-526385"></a>

## UE::Mutable::Private::FProgramCache::StoreInt

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 158 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreInt(FCacheAddress Address,int32 Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528748)

<a id="sym-526386"></a>

## UE::Mutable::Private::FProgramCache::StoreScalar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 159 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreScalar(FCacheAddress Address,float Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528747)

<a id="sym-526387"></a>

## UE::Mutable::Private::FProgramCache::StoreColor

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 160 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreColor(FCacheAddress Address,const FVector4f & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528749)

<a id="sym-526388"></a>

## UE::Mutable::Private::FProgramCache::StoreMatrix

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 161 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreMatrix(FCacheAddress Address,const FMatrix44f & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528750)

<a id="sym-526389"></a>

## UE::Mutable::Private::FProgramCache::StoreMaterial

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 162 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreMaterial(FCacheAddress Address,const TManagedPtr<const FMaterial> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528753)

<a id="sym-526390"></a>

## UE::Mutable::Private::FProgramCache::StoreProjector

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 163 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreProjector(FCacheAddress Address,const FProjector & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528751)

<a id="sym-526391"></a>

## UE::Mutable::Private::FProgramCache::StoreInstancedStruct

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 164 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreInstancedStruct(FCacheAddress Address,const TManagedPtr<const FInstancedStruct> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528752)

<a id="sym-526392"></a>

## UE::Mutable::Private::FProgramCache::StoreImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 165 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreImage(FCacheAddress Address,const TManagedPtr<const FImage> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528754)

<a id="sym-526393"></a>

## UE::Mutable::Private::FProgramCache::StoreMesh

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 166 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreMesh(FCacheAddress Address,const TManagedPtr<const FMesh> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528755)

<a id="sym-526394"></a>

## UE::Mutable::Private::FProgramCache::StoreLOD

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 167 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreLOD(FCacheAddress Address,const TManagedPtr<const FLOD> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528756)

<a id="sym-526395"></a>

## UE::Mutable::Private::FProgramCache::StoreSkeletalMesh

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 168 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreSkeletalMesh(FCacheAddress Address,const TManagedPtr<const FSkeletalMesh> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528757)

<a id="sym-526396"></a>

## UE::Mutable::Private::FProgramCache::StoreLayout

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 169 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreLayout(FCacheAddress Address,const TManagedPtr<const FLayout> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528758)

<a id="sym-526397"></a>

## UE::Mutable::Private::FProgramCache::StoreString

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 170 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreString(FCacheAddress Address,const TManagedPtr<const String> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528759)

<a id="sym-526398"></a>

## UE::Mutable::Private::FProgramCache::StoreInstance

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 171 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreInstance(FCacheAddress Address,const TManagedPtr<const FInstance> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528760)

<a id="sym-526399"></a>

## UE::Mutable::Private::FProgramCache::StoreExtensionData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 172 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreExtensionData(FCacheAddress Address,const TManagedPtr<const FExtensionData> & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528761)

<a id="sym-526400"></a>

## UE::Mutable::Private::FProgramCache::StoreImageDesc

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 173 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreImageDesc(FCacheAddress Address,const FExtendedImageDesc & Value)
```

[Разбор связанной реализации](symbols-0529.md#sym-528762)

<a id="sym-526401"></a>

## UE::Mutable::Private::FProgramCache::StoreVoid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 174 · prototype

```
UE_API void UE::Mutable::Private::FProgramCache::StoreVoid(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528763)

<a id="sym-526402"></a>

## UE::Mutable::Private::FProgramCache::TryFreeWeakMemory

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 176 · prototype

```
SSIZE_T UE::Mutable::Private::FProgramCache::TryFreeWeakMemory(SSIZE_T NumBytesToFree)
```

[Разбор связанной реализации](symbols-0529.md#sym-528788)

<a id="sym-526403"></a>

## UE::Mutable::Private::FProgramCache::TryAcquireCachedResultSet

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 178 · prototype

```
EAcquireSetResult UE::Mutable::Private::FProgramCache::TryAcquireCachedResultSet(TConstArrayView<FCacheAddress> AddressSet)
```

[Разбор связанной реализации](symbols-0529.md#sym-528785)

<a id="sym-526404"></a>

## UE::Mutable::Private::FProgramCache::TryAcquireCachedResult

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 179 · prototype

```
bool UE::Mutable::Private::FProgramCache::TryAcquireCachedResult(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528786)

<a id="sym-526405"></a>

## UE::Mutable::Private::FProgramCache::AcquireCachedResultForScheduling

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 187 · prototype

```
bool UE::Mutable::Private::FProgramCache::AcquireCachedResultForScheduling(FCacheAddress Address)
```

[Разбор связанной реализации](symbols-0529.md#sym-528787)

Комментарий исходника

```
Tries to acquire any weak result. Returns if the operation needs to schedule.

If the result is true, it is mandatory to to execute the operation at some point,
otherwise other accesses to the same address will never complete.
```

<a id="sym-526406"></a>

## UE::Mutable::Private::FProgramCache::CheckHitCountsCleared

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 192 · prototype

```
bool UE::Mutable::Private::FProgramCache::CheckHitCountsCleared() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528790)

Комментарий исходника

```
Check if all HitCount are zero. This is only for debug purposes.
```

<a id="sym-526407"></a>

## UE::Mutable::Private::FProgramCache::CountBytes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 199 · prototype

```
SSIZE_T UE::Mutable::Private::FProgramCache::CountBytes() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528789)

Комментарий исходника

```
Count number of bytes in the caches. This is only for debug purposes.

Returns the number of internals and external bytes used by the caches.
```

<a id="sym-526408"></a>

## UE::Mutable::Private::FProgramCache::GetOrAddModifiedExecutionIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 206 · prototype

```
int32 UE::Mutable::Private::FProgramCache::GetOrAddModifiedExecutionIndex(int32 TemplateExecutionIndex,uint16 RangeIndex,int32 RangeValue)
```

[Разбор связанной реализации](symbols-0529.md#sym-528791)

Комментарий исходника

```
Adds a copy the element at TemplateExecutionIndex modifing the RangeIndex to RangeValue. 

Returns the Id of the new ExecutionIndex.
```

<a id="sym-526409"></a>

## UE::Mutable::Private::FProgramCache::GetExecutionIndexValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 211 · prototype

```
int32 UE::Mutable::Private::FProgramCache::GetExecutionIndexValue(int32 ExecutionIndex,uint16 RangeIndex) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528792)

Комментарий исходника

```
Get the value of the index from the range index in the model.
```

<a id="sym-526410"></a>

## UE::Mutable::Private::FProgramCache::RegisterWaitEvent

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 216 · prototype

```
Tasks::FTaskEvent & UE::Mutable::Private::FProgramCache::RegisterWaitEvent(const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-0529.md#sym-528793)

Комментарий исходника

```
Register WaitEvent
```

<a id="sym-526411"></a>

## UE::Mutable::Private::FProgramCache::TriggerWaitEvents

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 221 · prototype

```
void UE::Mutable::Private::FProgramCache::TriggerWaitEvents()
```

[Разбор связанной реализации](symbols-0529.md#sym-528794)

Комментарий исходника

```
Trigger registered WaitEvents.
```

<a id="sym-526412"></a>

## UE::Mutable::Private::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ProgramCache.h, строка 225 · prototype

```
UE::Mutable::Private::ENUM_CLASS_FLAGS(FProgramCache::EClearFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-526413"></a>

## UE::Mutable::Private::Ptr::Ptr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 26 · function

```
UE::Mutable::Private::Ptr::Ptr(T * p=nullptr,bool add_ref=true)
```

AST · строки 26–33

```
28 Записывает в m_ptr значение p
29 Если ( m_ptr != nullptr && add_ref )
31   Вызывает mutable_ptr_add_ref( m_ptr )
```

<a id="sym-526414"></a>

## UE::Mutable::Private::Ptr::Ptr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 35 · function

```
UE::Mutable::Private::Ptr::Ptr(Ptr<U> const & rhs)
```

AST · строки 35–42

```
36 Инициализирует — : m_ptr( rhs.get() )
38 Если ( m_ptr != nullptr )
40   Вызывает mutable_ptr_add_ref( m_ptr )
```

<a id="sym-526415"></a>

## UE::Mutable::Private::Ptr::Ptr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 45 · function

```
UE::Mutable::Private::Ptr::Ptr(Ptr const & rhs)
```

AST · строки 45–52

```
46 Инициализирует — : m_ptr( rhs.m_ptr )
48 Если ( m_ptr != nullptr )
50   Вызывает mutable_ptr_add_ref( m_ptr )
```

<a id="sym-526416"></a>

## UE::Mutable::Private::Ptr::Ptr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 55 · function

```
UE::Mutable::Private::Ptr::Ptr(Ptr && rhs)
```

AST · строки 55–59

```
57 Записывает в m_ptr значение rhs.m_ptr
58 Записывает в rhs.m_ptr значение nullptr
```

<a id="sym-526417"></a>

## UE::Mutable::Private::Ptr::~Ptr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 61 · function

```
UE::Mutable::Private::Ptr::~Ptr()
```

AST · строки 61–67

```
63 Если ( m_ptr != nullptr )
65   Вызывает mutable_ptr_release( m_ptr )
```

<a id="sym-526418"></a>

## UE::Mutable::Private::Ptr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 69 · function

```
Ptr & UE::Mutable::Private::Ptr::operator =(Ptr<U> const & rhs)
```

Границы Ctags · строки 69–73

```
71 Вызывает Ptr<T>(rhs).swap(*this)
72 Возвращает *this
```

<a id="sym-526419"></a>

## UE::Mutable::Private::Ptr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 76 · function

```
Ptr & UE::Mutable::Private::Ptr::operator =(Ptr const & rhs)
```

Границы Ctags · строки 76–80

```
78 Вызывает Ptr<T>(rhs).swap(*this)
79 Возвращает *this
```

<a id="sym-526420"></a>

## UE::Mutable::Private::Ptr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 83 · function

```
Ptr & UE::Mutable::Private::Ptr::operator =(Ptr && rhs)
```

Границы Ctags · строки 83–92

```
85 Если ( m_ptr != nullptr )
87   Вызывает mutable_ptr_release( m_ptr )
89 Записывает в m_ptr значение rhs.m_ptr
90 Записывает в rhs.m_ptr значение nullptr
91 Возвращает *this
```

<a id="sym-526421"></a>

## UE::Mutable::Private::Ptr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 94 · function

```
Ptr & UE::Mutable::Private::Ptr::operator =(T * rhs)
```

Границы Ctags · строки 94–98

```
96 Вызывает Ptr<T>(rhs).swap(*this)
97 Возвращает *this
```

<a id="sym-526422"></a>

## UE::Mutable::Private::Ptr::reset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 100 · function

```
void UE::Mutable::Private::Ptr::reset()
```

AST · строки 100–103

```
102 Вызывает Ptr<T>().swap( *this )
```

<a id="sym-526423"></a>

## UE::Mutable::Private::Ptr::reset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 105 · function

```
void UE::Mutable::Private::Ptr::reset(T * rhs)
```

AST · строки 105–108

```
107 Вызывает Ptr<T>( rhs ).swap( *this )
```

<a id="sym-526424"></a>

## UE::Mutable::Private::Ptr::get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 110 · function

```
T * UE::Mutable::Private::Ptr::get() const
```

AST · строки 110–113

```
112 Возвращает m_ptr
```

<a id="sym-526425"></a>

## UE::Mutable::Private::Ptr::operator *

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 115 · function

```
T & UE::Mutable::Private::Ptr::operator *() const
```

Границы Ctags · строки 115–118

```
117 Возвращает *m_ptr
```

<a id="sym-526426"></a>

## UE::Mutable::Private::Ptr::operator ->

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 120 · function

```
T * UE::Mutable::Private::Ptr::operator ->() const
```

AST · строки 120–123

```
122 Возвращает m_ptr
```

<a id="sym-526427"></a>

## UE::Mutable::Private::Ptr::operator bool

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 126 · function

```
UE::Mutable::Private::Ptr::operator bool() const
```

Результат определяет оператор != для левого операнда m_ptr и правого операнда nullptr.

Границы Ctags · строки 126–129

```
128 Возвращает m_ptr != nullptr
```

<a id="sym-526428"></a>

## UE::Mutable::Private::Ptr::swap

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 132 · function

```
void UE::Mutable::Private::Ptr::swap(Ptr & rhs)
```

AST · строки 132–137

```
134 Объявляет — T * tmp = m_ptr;
135 Записывает в m_ptr значение rhs.m_ptr
136 Записывает в rhs.m_ptr значение tmp
```

<a id="sym-526429"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 146 · function

```
bool UE::Mutable::Private::operator ==(Ptr<T> const & a,Ptr<U> const & b)
```

AST · строки 146–149

```
148 Возвращает a.get() == b.get()
```

<a id="sym-526430"></a>

## UE::Mutable::Private::operator !=

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 151 · function

```
bool UE::Mutable::Private::operator !=(Ptr<T> const & a,Ptr<U> const & b)
```

AST · строки 151–154

```
153 Возвращает a.get() != b.get()
```

<a id="sym-526431"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 156 · function

```
bool UE::Mutable::Private::operator ==(Ptr<T> const & a,U * b)
```

AST · строки 156–159

```
158 Возвращает a.get() == b
```

<a id="sym-526432"></a>

## UE::Mutable::Private::operator !=

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 161 · function

```
bool UE::Mutable::Private::operator !=(Ptr<T> const & a,U * b)
```

AST · строки 161–164

```
163 Возвращает a.get() != b
```

<a id="sym-526433"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 166 · function

```
bool UE::Mutable::Private::operator ==(T * a,Ptr<U> const & b)
```

AST · строки 166–169

```
168 Возвращает a == b.get()
```

<a id="sym-526434"></a>

## UE::Mutable::Private::operator !=

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 171 · function

```
bool UE::Mutable::Private::operator !=(T * a,Ptr<U> const & b)
```

AST · строки 171–174

```
173 Возвращает a != b.get()
```

<a id="sym-526435"></a>

## UE::Mutable::Private::operator <

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 176 · function

```
bool UE::Mutable::Private::operator <(Ptr<T> const & a,Ptr<T> const & b)
```

AST · строки 176–179

```
178 Возвращает ( a.get() < b.get() )
```

<a id="sym-526436"></a>

## UE::Mutable::Private::swap

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 181 · function

```
void UE::Mutable::Private::swap(Ptr<T> & lhs,Ptr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает lhs.swap(rhs)
```

<a id="sym-526437"></a>

## UE::Mutable::Private::static_pointer_cast

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 186 · function

```
Ptr<T> UE::Mutable::Private::static_pointer_cast(Ptr<U> const & p)
```

AST · строки 186–189

```
188 Возвращает static_cast<T *>(p.get())
```

<a id="sym-526438"></a>

## UE::Mutable::Private::const_pointer_cast

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Ptr.h, строка 191 · function

```
Ptr<T> UE::Mutable::Private::const_pointer_cast(Ptr<U> const & p)
```

AST · строки 191–194

```
193 Возвращает const_cast<T *>(p.get())
```

<a id="sym-526439"></a>

## UE::Mutable::Private::RasterVertex::RasterVertex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Raster.h, строка 16 · function

```
UE::Mutable::Private::RasterVertex::RasterVertex()
```

AST · строки 16–16

```
16 Инициализирует — : x(0), y(0)
16 Пустое тело функции.
```

<a id="sym-526440"></a>

## UE::Mutable::Private::RasterVertex::RasterVertex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Raster.h, строка 17 · function

```
UE::Mutable::Private::RasterVertex::RasterVertex(float aX,float aY)
```

AST · строки 17–17

```
17 Инициализирует — : x(aX), y(aY)
17 Пустое тело функции.
```

<a id="sym-526441"></a>

## UE::Mutable::Private::ColorPixelProcessor::ProcessPixel

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Raster.h, строка 32 · function

```
void UE::Mutable::Private::ColorPixelProcessor::ProcessPixel(uint8 * pBufferPos,float interpolatedValues[3]) const
```

AST · строки 32–37

```
34 Записывает в pBufferPos[0] значение (uint8)(interpolatedValues[0]*0xFF)
35 Записывает в pBufferPos[1] значение (uint8)(interpolatedValues[1]*0xFF)
36 Записывает в pBufferPos[2] значение (uint8)(interpolatedValues[2]*0xFF)
```

<a id="sym-526442"></a>

## UE::Mutable::Private::ColorPixelProcessor::operator ()

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Raster.h, строка 39 · function

```
void UE::Mutable::Private::ColorPixelProcessor::operator ()(uint8 * BufferPos,float InterpolatedValues[3]) const
```

Передаёт управление ProcessPixel с аргументами BufferPos, InterpolatedValues. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает ProcessPixel(BufferPos, InterpolatedValues)
```

<a id="sym-526443"></a>

## UE::Mutable::Private::Triangle

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Raster.h, строка 54 · function

```
void UE::Mutable::Private::Triangle(uint8 * Buffer,int32 BufferSize,int Width,int Height,int PixelSize,const RasterVertex<NUM_INTERPOLATORS> & av1,const RasterVertex<NUM_INTERPOLATORS> & av2,const RasterVertex<NUM_INTERPOLATORS> & av3,TTriangleRasterPixelProcRefType<NUM_INTERPOLATORS> PixelProc,bool cullBackface=true)
```

AST · строки 54–260

```
61 Вызывает check(Width * Height * PixelSize <= BufferSize)
63 Объявляет — float interpolatedValues[NUM_INTERPOLATORS];
65 Объявляет — int Stride = Width*PixelSize;
69 Объявляет — float lCrossZ = (av2.x-av1.x) * (av3.y-av1.y) - (av2.y-av1.y) * (av3.x-av1.x);
70 Объявляет — const RasterVertex<NUM_INTERPOLATORS>& v1 = av1;
71 Объявляет — const RasterVertex<NUM_INTERPOLATORS>& v2 = cullBackface ? av2 : ( (lCrossZ>0) ? av3 : av2);
72 Объявляет — const RasterVertex<NUM_INTERPOLATORS>& v3 = cullBackface ? av3 : ( (lCrossZ>0) ? av2 : av3);
75 Объявляет — const INT Y1 = (INT)(16.0f * v1.y + 0.5f);
76 Объявляет — const INT Y2 = (INT)(16.0f * v2.y + 0.5f);
77 Объявляет — const INT Y3 = (INT)(16.0f * v3.y + 0.5f);
79 Объявляет — const INT X1 = (INT)(16.0f * v1.x + 0.5f);
80 Объявляет — const INT X2 = (INT)(16.0f * v2.x + 0.5f);
81 Объявляет — const INT X3 = (INT)(16.0f * v3.x + 0.5f);
84 Объявляет — const INT DX12 = X1 - X2;
85 Объявляет — const INT DX23 = X2 - X3;
86 Объявляет — const INT DX31 = X3 - X1;
88 Объявляет — const INT DY12 = Y1 - Y2;
89 Объявляет — const INT DY23 = Y2 - Y3;
90 Объявляет — const INT DY31 = Y3 - Y1;
93 Объявляет — const INT FDX12 = DX12 * 16;
94 Объявляет — const INT FDX23 = DX23 * 16;
95 Объявляет — const INT FDX31 = DX31 * 16;
97 Объявляет — const INT FDY12 = DY12 * 16;
98 Объявляет — const INT FDY23 = DY23 * 16;
99 Объявляет — const INT FDY31 = DY31 * 16;
102 Объявляет — constexpr INT q = 8;
105 Объявляет — INT ClampWidth = Width & ~(q - 1);
106 Объявляет — INT ClampHeight = Height & ~(q - 1);
109 Объявляет — INT minx = FMath::Max(INT(0), (FMath::Min3(X1, X2, X3) + 0xF) / 16 );
110 Объявляет — INT maxx = FMath::Min(INT(ClampWidth -1), (FMath::Max3(X1, X2, X3) + 0xF) / 16 );
111 Объявляет — INT miny = FMath::Max(INT(0), (FMath::Min3(Y1, Y2, Y3) + 0xF) / 16 );
112 Объявляет — INT maxy = FMath::Min(INT(ClampHeight -1), (FMath::Max3(Y1, Y2, Y3) + 0xF) / 16 );
115 Обновляет minx операцией &= с ~(q - 1)
116 Обновляет miny операцией &= с ~(q - 1)
118 Обновляет Buffer операцией += с miny * Stride
121 Объявляет — INT C1 = DY12 * X1 - DX12 * Y1;
122 Объявляет — INT C2 = DY23 * X2 - DX23 * Y2;
123 Объявляет — INT C3 = DY31 * X3 - DX31 * Y3;
126 Если (DY12 < 0 || (DY12 == 0 && DX12 > 0))
126   Операция — C1++
127 Если (DY23 < 0 || (DY23 == 0 && DX23 > 0))
127   Операция — C2++
128 Если (DY31 < 0 || (DY31 == 0 && DX31 > 0))
128   Операция — C3++
131 Объявляет — float ux = v2.x-v1.x;
132 Объявляет — float uy = v2.y-v1.y;
133 Объявляет — float vx = v3.x-v1.x;
134 Объявляет — float vy = v3.y-v1.y;
135 Объявляет — float det = ux*vy-vx*uy;
136 Обновляет ux операцией /= с det
137 Обновляет uy операцией /= с det
138 Обновляет vx операцией /= с det
139 Обновляет vy операцией /= с det
142 Цикл — for(INT y = miny; y < maxy; y += q)
144   Цикл — for(INT x = minx; x < maxx; x += q)
147     Объявляет — INT x0 = x * 16;
148     Объявляет — INT x1 = (x + q - 1) * 16;
149     Объявляет — INT y0 = y * 16;
150     Объявляет — INT y1 = (y + q - 1) * 16;
153     Объявляет — bool a00 = C1 + DX12 * y0 - DY12 * x0 > 0;
154     Объявляет — bool a10 = C1 + DX12 * y0 - DY12 * x1 > 0;
155     Объявляет — bool a01 = C1 + DX12 * y1 - DY12 * x0 > 0;
156     Объявляет — bool a11 = C1 + DX12 * y1 - DY12 * x1 > 0;
157     Объявляет — INT a = (INT(a00) * 1) | (INT(a10) * 2) | (INT(a01) * 4) | (INT(a11) * 8);
159     Объявляет — bool b00 = C2 + DX23 * y0 - DY23 * x0 > 0;
160     Объявляет — bool b10 = C2 + DX23 * y0 - DY23 * x1 > 0;
161     Объявляет — bool b01 = C2 + DX23 * y1 - DY23 * x0 > 0;
162     Объявляет — bool b11 = C2 + DX23 * y1 - DY23 * x1 > 0;
163     Объявляет — INT b = (INT(b00) * 1) | (INT(b10) * 2) | (INT(b01) * 4) | (INT(b11) * 8);
165     Объявляет — bool c00 = C3 + DX31 * y0 - DY31 * x0 > 0;
166     Объявляет — bool c10 = C3 + DX31 * y0 - DY31 * x1 > 0;
167     Объявляет — bool c01 = C3 + DX31 * y1 - DY31 * x0 > 0;
168     Объявляет — bool c11 = C3 + DX31 * y1 - DY31 * x1 > 0;
169     Объявляет — INT c = (INT(c00) * 1) | (INT(c10) * 2) | (INT(c01) * 4) | (INT(c11) * 8);
172     Если (a == 0x0 || b == 0x0 || c == 0x0)
174       Переходит к следующей итерации — continue;
177     Объявляет — uint8 *CurrentBuffer = Buffer;
180     Если (a == 0xF && b == 0xF && c == 0xF)
182       Цикл — for(INT iy = 0; iy < q; iy++)
184         Цикл — for(INT ix = x; ix < x + q; ix++)
187           Объявляет — float px = ix-v1.x;
188           Объявляет — float py = y+iy-v1.y;
189           Объявляет — float alpha = px*vy+py*-vx;
190           Объявляет — float beta = px*-uy+py*ux;
191           Записывает в alpha значение FMath::Max(0.0, FMath::Min(1.0f, alpha ))
192           Записывает в beta значение FMath::Max(0.0, FMath::Min(1.0f, beta ))
193           Объявляет — float gamma = FMath::Max(0.0, 1.0f-alpha-beta );
195           Цикл — for (int ii=0; ii<NUM_INTERPOLATORS; ii++)
197             Записывает в interpolatedValues[ii] значение gamma * v1.interpolators[ii] + alpha * v2.interpolators[ii] + beta * v3.interpolators[ii]
203           Вызывает PixelProc(&CurrentBuffer[ix*PixelSize], interpolatedValues)
206         Обновляет CurrentBuffer операцией += с Stride
209     Иначе
211       Объявляет — INT CY1 = C1 + DX12 * y0 - DY12 * x0;
212       Объявляет — INT CY2 = C2 + DX23 * y0 - DY23 * x0;
213       Объявляет — INT CY3 = C3 + DX31 * y0 - DY31 * x0;
215       Цикл — for(INT iy = y; iy < y + q; iy++)
217         Объявляет — INT CX1 = CY1;
218         Объявляет — INT CX2 = CY2;
219         Объявляет — INT CX3 = CY3;
221         Цикл — for(INT ix = x; ix < x + q; ix++)
223           Если (CX1 > 0 && CX2 > 0 && CX3 > 0)
226             Объявляет — float px = ix-v1.x;
227             Объявляет — float py = iy-v1.y;
228             Объявляет — float alpha = px*vy+py*-vx;
229             Объявляет — float beta = px*-uy+py*ux;
230             Записывает в alpha значение FMath::Max(0.0, FMath::Min(1.0f, alpha ))
231             Записывает в beta значение FMath::Max(0.0, FMath::Min(1.0f, beta ))
232             Объявляет — float gamma = FMath::Max(0.0, 1.0f-alpha-beta );
234             Цикл — for (int ii=0; ii<NUM_INTERPOLATORS; ii++)
236               Записывает в interpolatedValues[ii] значение gamma * v1.interpolators[ii] + alpha * v2.interpolators[ii] + beta * v3.interpolators[ii]
241             Вызывает PixelProc(&CurrentBuffer[ix*PixelSize], interpolatedValues)
244           Обновляет CX1 операцией -= с FDY12
245           Обновляет CX2 операцией -= с FDY23
246           Обновляет CX3 операцией -= с FDY31
249         Обновляет CY1 операцией += с FDX12
250         Обновляет CY2 операцией += с FDX23
251         Обновляет CY3 операцией += с FDX31
253         Обновляет CurrentBuffer операцией += с Stride
258   Обновляет Buffer операцией += с q * Stride
```

<a id="sym-526444"></a>

## UE::Mutable::Private::RefCounted::IncRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 26 · function

```
void UE::Mutable::Private::RefCounted::IncRef() const
```

Передаёт управление std::atomic_fetch_add_explicit с аргументами  &m_refCount, 1, std::memory_order_relaxed . Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает std::atomic_fetch_add_explicit( &m_refCount, 1, std::memory_order_relaxed )
```

<a id="sym-526445"></a>

## UE::Mutable::Private::RefCounted::DecRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 31 · function

```
void UE::Mutable::Private::RefCounted::DecRef() const
```

AST · строки 31–40

```
33 Вызывает LLM_SCOPE_BYNAME(TEXT("MutableRuntime"))
35 Если (m_refCount.fetch_sub(1, std::memory_order_release) == 1)
37   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
38   Операция — delete this
```

<a id="sym-526446"></a>

## UE::Mutable::Private::RefCounted::IsUnique

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 42 · function

```
bool UE::Mutable::Private::RefCounted::IsUnique() const
```

AST · строки 42–45

```
44 Возвращает m_refCount.load(std::memory_order_relaxed)==1
```

<a id="sym-526447"></a>

## UE::Mutable::Private::RefCounted::RefCounted

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 47 · prototype

```
UE::Mutable::Private::RefCounted::RefCounted(const RefCounted &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-526448"></a>

## UE::Mutable::Private::RefCounted::RefCounted

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 48 · prototype

```
UE::Mutable::Private::RefCounted::RefCounted(const RefCounted &&)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-526449"></a>

## UE::Mutable::Private::RefCounted::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 49 · prototype

```
RefCounted & UE::Mutable::Private::RefCounted::operator =(const RefCounted &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-526450"></a>

## UE::Mutable::Private::RefCounted::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 50 · prototype

```
RefCounted & UE::Mutable::Private::RefCounted::operator =(const RefCounted &&)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-526451"></a>

## UE::Mutable::Private::RefCounted::RefCounted

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 54 · function

```
UE::Mutable::Private::RefCounted::RefCounted()
```

Выполняет присваивание m_refCount из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в m_refCount значение 0
```

<a id="sym-526452"></a>

## UE::Mutable::Private::RefCounted::~RefCounted

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 59 · prototype

```
UE::Mutable::Private::RefCounted::~RefCounted()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526453"></a>

## UE::Mutable::Private::mutable_ptr_add_ref

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 68 · function

```
void UE::Mutable::Private::mutable_ptr_add_ref(const RefCounted * p)
```

AST · строки 68–71

```
70 Если (p)
70   Вызывает p->IncRef()
```

<a id="sym-526454"></a>

## UE::Mutable::Private::mutable_ptr_release

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 74 · function

```
void UE::Mutable::Private::mutable_ptr_release(const RefCounted * p)
```

AST · строки 74–80

```
76 Если (p)
78   Вызывает p->DecRef()
```

<a id="sym-526455"></a>

## UE::Mutable::Private::FResource::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 87 · prototype

```
int32 UE::Mutable::Private::FResource::GetDataSize() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526456"></a>

## UE::Mutable::Private::FResource::~FResource

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RefCounted.h, строка 90 · prototype

```
UE::Mutable::Private::FResource::~FResource()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526457"></a>

## TRegistry::FHandle::FHandle

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 18 · prototype

```
TRegistry::FHandle::FHandle()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526458"></a>

## TRegistry::FHandle::FHandle

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 21 · function

```
TRegistry::FHandle::FHandle(uint32 InId,const TWeakPtr<TRegistry> & InWeakRegistry)
```

AST · строки 21–25

```
23 Записывает в Id значение InId
24 Записывает в WeakRegistry значение InWeakRegistry
```

<a id="sym-526459"></a>

## TRegistry::FHandle::FHandle

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 28 · function

```
TRegistry::FHandle::FHandle(const FHandle & Other)
```

AST · строки 28–31

```
30 Записывает в *this значение Other
```

<a id="sym-526460"></a>

## TRegistry::FHandle::FHandle

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 33 · function

```
TRegistry::FHandle::FHandle(FHandle && Other)
```

AST · строки 33–36

```
35 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-526461"></a>

## TRegistry::FHandle::operator bool

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 38 · function

```
TRegistry::FHandle::operator bool() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Id != ID_NONE && WeakRegistry.IsValid()
```

<a id="sym-526462"></a>

## TRegistry::FHandle::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 43 · function

```
FHandle & TRegistry::FHandle::operator =(const FHandle & Other)
```

Границы Ctags · строки 43–54

```
45 Записывает в Id значение Other.Id
46 Записывает в WeakRegistry значение Other.WeakRegistry
48 Если (TSharedPtr<TRegistry> Registry = WeakRegistry.Pin())
50   Вызывает Registry->Increment(Id)
53 Возвращает *this
```

<a id="sym-526463"></a>

## TRegistry::FHandle::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 56 · function

```
FHandle & TRegistry::FHandle::operator =(FHandle && Other)
```

Границы Ctags · строки 56–65

```
58 Записывает в Id значение Other.Id
59 Записывает в Other.Id значение ID_NONE
61 Записывает в WeakRegistry значение Other.WeakRegistry
62 Записывает в Other.WeakRegistry значение nullptr
64 Возвращает *this
```

<a id="sym-526464"></a>

## TRegistry::FHandle::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 67 · function

```
bool TRegistry::FHandle::operator ==(const FHandle & Other) const
```

AST · строки 67–70

```
69 Возвращает Id == Other.Id && WeakRegistry == Other.WeakRegistry
```

<a id="sym-526465"></a>

## TRegistry::FHandle::~FHandle

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 72 · function

```
TRegistry::FHandle::~FHandle()
```

AST · строки 72–78

```
74 Если (TSharedPtr<TRegistry> Registry = WeakRegistry.Pin())
76   Вызывает Registry->Decrement(Id)
```

<a id="sym-526466"></a>

## TRegistry::FHandle::GetKey

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 80 · function

```
const KeyType * TRegistry::FHandle::GetKey() const
```

AST · строки 80–90

```
82 Если (TSharedPtr<TRegistry> Registry = WeakRegistry.Pin())
84   Возвращает &Registry->GetKey(Id)
86 Иначе
88   Возвращает nullptr
```

<a id="sym-526467"></a>

## TRegistry::FHandle::GetValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 92 · function

```
const ValueType * TRegistry::FHandle::GetValue() const
```

AST · строки 92–102

```
94 Если (TSharedPtr<TRegistry> Registry = WeakRegistry.Pin())
96   Возвращает &Registry->GetValue(Id)
98 Иначе
100   Возвращает nullptr
```

<a id="sym-526468"></a>

## TRegistry::FHandle::ToString

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 105 · function

```
FString TRegistry::FHandle::ToString() const
```

Возвращает результат FString::FromInt с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FString::FromInt(Id)
```

<a id="sym-526469"></a>

## TRegistry::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 110 · function

```
uint32 TRegistry::GetTypeHash(const FHandle & Handle)
```

AST · строки 110–113

```
112 Возвращает HashCombine(Handle.Id, GetTypeHash(Handle.WeakRegistry))
```

<a id="sym-526470"></a>

## TRegistry::FKeyContainer::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 126 · function

```
bool TRegistry::FKeyContainer::operator ==(const FKeyContainer & Other) const
```

AST · строки 126–129

```
128 Возвращает Key.Get() == Other.Key.Get()
```

<a id="sym-526471"></a>

## TRegistry::FKeyContainer::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 131 · function

```
bool TRegistry::FKeyContainer::operator ==(const KeyType & Other) const
```

AST · строки 131–134

```
133 Возвращает Key.Get() == Other
```

<a id="sym-526472"></a>

## TRegistry::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 136 · function

```
uint32 TRegistry::GetTypeHash(const FKeyContainer & KeyContainer)
```

AST · строки 136–139

```
138 Возвращает GetTypeHash(KeyContainer.Key.Get())
```

<a id="sym-526473"></a>

## TRegistry::Add

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 152 · function

```
FHandle TRegistry::Add(const KeyType & Key,const ValueType & Value)
```

AST · строки 152–172

```
154 Объявляет — FScopeLock Lock(&CriticalSection);
156 Если (uint32* Result = KeyIndex.FindByHash(GetTypeHash(Key), Key))
158   Объявляет — const uint32 Id = *Result;
160   Операция — ++Entries[Id].RefCount
161   Возвращает FHandle(Id, TSharedFromThis<TRegistry>::AsShared())
164 Объявляет — uint32 Id = GlobalId++;
166 Объявляет — FKeyContainer KeyContainer { MakeShared<KeyType>(Key) };
168 Вызывает Entries.Emplace(Id, FEntry(1, KeyContainer, Value))
169 Вызывает KeyIndex.Emplace(KeyContainer, Id)
171 Возвращает FHandle(Id, TSharedFromThis<TRegistry>::AsShared())
```

<a id="sym-526474"></a>

## TRegistry::Find

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 174 · function

```
ValueType * TRegistry::Find(const KeyType & Key)
```

AST · строки 174–186

```
176 Если (uint32* Result = KeyIndex.FindByHash(GetTypeHash(Key), Key))
178   Объявляет — const uint32 Id = *Result;
180   Возвращает &Entries[Id].Value
182 Иначе
184   Возвращает nullptr
```

<a id="sym-526475"></a>

## TRegistry::GetKey

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 189 · function

```
const KeyType & TRegistry::GetKey(int32 Id) const
```

Границы Ctags · строки 189–192

```
191 Возвращает Entries[Id].KeyContainer.Key.Get()
```

<a id="sym-526476"></a>

## TRegistry::GetValue

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 194 · function

```
const ValueType & TRegistry::GetValue(int32 Id) const
```

Границы Ctags · строки 194–197

```
196 Возвращает Entries[Id].Value
```

<a id="sym-526477"></a>

## TRegistry::Increment

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 199 · function

```
void TRegistry::Increment(uint32 Id)
```

AST · строки 199–205

```
201 Объявляет — FScopeLock Lock(&CriticalSection);
203 Объявляет — FEntry& Entry = Entries[Id];
204 Операция — ++Entry.RefCount
```

<a id="sym-526478"></a>

## TRegistry::Decrement

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Registry.h, строка 207 · function

```
void TRegistry::Decrement(uint32 Id)
```

AST · строки 207–219

```
209 Объявляет — FScopeLock Lock(&CriticalSection);
211 Объявляет — FEntry& Entry = Entries[Id];
212 Операция — --Entry.RefCount
214 Если (Entry.RefCount == 0)
216   Вызывает KeyIndex.Remove(Entry.KeyContainer)
217   Вызывает Entries.Remove(Id)
```

<a id="sym-526479"></a>

## UE::Mutable::Private::FGeneratedImageKey::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 19 · prototype

```
bool UE::Mutable::Private::FGeneratedImageKey::operator ==(const FGeneratedImageKey &) const
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-526480"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 26 · prototype

```
uint32 UE::Mutable::Private::GetTypeHash(const FGeneratedImageKey & Key)
```

[Разбор связанной реализации](symbols-0529.md#sym-528795)

<a id="sym-526481"></a>

## UE::Mutable::Private::GetTypeHashPersistent

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 32 · prototype

```
uint32 UE::Mutable::Private::GetTypeHashPersistent(const FImageId & Id)
```

[Разбор связанной реализации](symbols-0529.md#sym-528796)

<a id="sym-526482"></a>

## UE::Mutable::Private::FGeneratedMaterialKey::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 41 · prototype

```
bool UE::Mutable::Private::FGeneratedMaterialKey::operator ==(const FGeneratedMaterialKey &) const
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-526483"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 48 · prototype

```
uint32 UE::Mutable::Private::GetTypeHash(const FGeneratedMaterialKey & Key)
```

[Разбор связанной реализации](symbols-0529.md#sym-528797)

<a id="sym-526484"></a>

## UE::Mutable::Private::GetTypeHashPersistent

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 54 · prototype

```
uint32 UE::Mutable::Private::GetTypeHashPersistent(const FMaterialId & Id)
```

[Разбор связанной реализации](symbols-0529.md#sym-528798)

<a id="sym-526485"></a>

## UE::Mutable::Private::FGeneratedSkeletalMeshKey::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 64 · prototype

```
bool UE::Mutable::Private::FGeneratedSkeletalMeshKey::operator ==(const FGeneratedSkeletalMeshKey &) const
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-526486"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 71 · prototype

```
uint32 UE::Mutable::Private::GetTypeHash(const FGeneratedSkeletalMeshKey & Key)
```

[Разбор связанной реализации](symbols-0529.md#sym-528799)

<a id="sym-526487"></a>

## UE::Mutable::Private::GetTypeHashPersistent

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ResourceID.h, строка 77 · prototype

```
uint32 UE::Mutable::Private::GetTypeHashPersistent(const FSkeletalMeshId & Id)
```

[Разбор связанной реализации](symbols-0529.md#sym-528800)

<a id="sym-526488"></a>

## UE::Mutable::Private::FRomManager::GetRom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 12 · prototype

```
UE_API Tasks::TTask UE::Mutable::Private::FRomManager::GetRom(uint32 RomIndex,TSharedRef<FModelReader> ModelReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-526489"></a>

## UE::Mutable::Private::FRomManager::GetRom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 13 · prototype

```
UE_API Tasks::TTask UE::Mutable::Private::FRomManager::GetRom(uint32 RomIndex,TSharedRef<FModelReader> ModelReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-526490"></a>

## UE::Mutable::Private::FRomManager::SetRom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 15 · prototype

```
UE_API void UE::Mutable::Private::FRomManager::SetRom(uint32 RomIndex,const TManagedPtr<const FImage> & Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-526491"></a>

## UE::Mutable::Private::FRomManager::SetRom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 16 · prototype

```
UE_API void UE::Mutable::Private::FRomManager::SetRom(uint32 RomIndex,const TManagedPtr<const FMesh> & Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-526492"></a>

## UE::Mutable::Private::MemoryCounters::FStreamingMemoryCounter::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 19 · function

```
std::atomic<SSIZE_T> & UE::Mutable::Private::MemoryCounters::FStreamingMemoryCounter::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static std::atomic<SSIZE_T> Counter{0};
22 Возвращает Counter
```

<a id="sym-526493"></a>

## UE::Mutable::Private::FRomManager::FRomWeight::operator <

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 26 · function

```
bool UE::Mutable::Private::FRomManager::FRomWeight::operator <(const FRomWeight & Other) const
```

Результат определяет оператор < для левого операнда RomTick и правого операнда Other.RomTick.

Границы Ctags · строки 26–29

```
28 Возвращает RomTick < Other.RomTick
```

<a id="sym-526494"></a>

## UE::Mutable::Private::FRomManager::EnsureBudgetBelow

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 32 · function

```
int64 UE::Mutable::Private::FRomManager::EnsureBudgetBelow(int64 BytesToFree)
```

AST · строки 32–100

```
34 Вызывает MUTABLE_CPUPROFILER_SCOPE(FRomManager::EnsureBudgetBelow)
36 Объявляет — TScopeLock<FMutex> Lock(CriticalSection);
38 Объявляет — int64 FreedBytes = 0;
40 Цикл с условием — while (true)
42   Вызывает MUTABLE_CPUPROFILER_SCOPE(EnsureBudgetBelow_UnloadRom)
44   Если (FreedBytes >= BytesToFree || !RomWeights.Num())
46     Выходит из ближайшего цикла или switch — break;
49   Объявляет — FRomWeight RomWeight;
50   Вызывает RomWeights.HeapPop(RomWeight, EAllowShrinking::No)
52   Выбор ветви — switch (static_cast<ERomDataType>(Model.GetProgram().Roms[RomWeight.RomIndex].ResourceType))
54     Ветка ERomDataType::Image
56       Объявляет — Tasks::TTask<TManagedPtr<const FImage>>* Task = ConstantImageLODsStreamed.Find(RomWeight.RomIndex);
57       Вызывает check(Task)
59       Если (Task->IsCompleted())
61         Объявляет — const TManagedPtr<const FImage>& Data = Task->GetResult();
62         Если (Data.IsUniqueReference())
64           Обновляет FreedBytes операцией += с Data->GetDataSize()
69       Вызывает ConstantImageLODsStreamed.Remove(RomWeight.RomIndex)
71       Выходит из ближайшего цикла или switch — break;
74     Ветка ERomDataType::Mesh
76       Объявляет — Tasks::TTask<TManagedPtr<const FMesh>>* Task = ConstantMeshesStreamed.Find(RomWeight.RomIndex);
77       Вызывает check(Task)
79       Если (Task->IsCompleted())
81         Объявляет — const TManagedPtr<const FMesh>& Data = Task->GetResult();
82         Если (Data.IsUniqueReference())
84           Обновляет FreedBytes операцией += с Data->GetDataSize()
88       Вызывает ConstantMeshesStreamed.Remove(RomWeight.RomIndex)
90       Выходит из ближайшего цикла или switch — break;
93     Ветка default
94       Вызывает check(false)
95       Выходит из ближайшего цикла или switch — break;
99 Возвращает FreedBytes
```

<a id="sym-526495"></a>

## UE::Mutable::Private::FRomManager::GetRomBytes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 103 · function

```
int64 UE::Mutable::Private::FRomManager::GetRomBytes() const
```

AST · строки 103–127

```
105 Объявляет — TScopeLock<FMutex> Lock(CriticalSection);
107 Объявляет — int64 Result = 0;
110 Перебор — for (TPair<uint32, Tasks::TTask<TManagedPtr<const FImage>>>& Pair : ConstantImageLODsStreamed)
112   Если (TManagedPtr<const FImage> Rom = Pair.Value.GetResult())
114     Обновляет Result операцией += с Rom->GetDataSize()
118 Перебор — for (TPair<uint32, Tasks::TTask<TManagedPtr<const FMesh>>>& Pair : ConstantMeshesStreamed)
120   Если (TManagedPtr<const FMesh> Rom = Pair.Value.GetResult())
122     Обновляет Result операцией += с Rom->GetDataSize()
126 Возвращает Result
```

<a id="sym-526496"></a>

## UE::Mutable::Private::FRomManager::GetRomDiskSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 130 · function

```
uint32 UE::Mutable::Private::FRomManager::GetRomDiskSize(int32 RomIndex) const
```

AST · строки 130–133

```
132 Возвращает Model.GetProgram().Roms[RomIndex].Size
```

<a id="sym-526497"></a>

## UE::Mutable::Private::FRomManager::FRomManager

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 136 · function

```
UE::Mutable::Private::FRomManager::FRomManager(FModel & InModel)
```

AST · строки 136–139

```
136 Инициализирует — : Model(InModel)
138 Пустое тело функции.
```

<a id="sym-526498"></a>

## UE::Mutable::Private::FRomManager::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 142 · function

```
void UE::Mutable::Private::FRomManager::Serialise(FModelWriter & Streamer,bool bDropData)
```

AST · строки 142–203

```
144 Объявляет — FOutputMemoryStream MemStream(16 * 1024 * 1024);
147 Перебор — for (TPair<uint32, Tasks::TTask<TManagedPtr<const FImage>>>& Entry: ConstantImageLODsStreamed)
149   Объявляет — int32 RomIndex = Entry.Key;
150   Объявляет — const FRomDataRuntime& RomData = Model.GetProgram().Roms[RomIndex];
151   Вызывает check(RomData.ResourceType == uint32(ERomDataType::Image))
154   Вызывает MemStream.Reset()
155   Объявляет — FOutputArchive MemoryArch(&MemStream);
156   Вызывает FImage::Serialise(Entry.Value.GetResult().Get(), MemoryArch)
157   Вызывает check(RomData.Size == MemStream.GetBufferSize())
159   Вызывает Streamer.OpenWriteFile(RomIndex, true)
160   Вызывает Streamer.Write(MemStream.GetBuffer(), MemStream.GetBufferSize())
161   Вызывает Streamer.CloseWriteFile()
164   Если (bDropData)
166     Записывает в Entry значение {}
170 Если (bDropData)
172   Вызывает ConstantImageLODsStreamed.Empty(0)
176 Перебор — for (TPair<uint32, Tasks::TTask<TManagedPtr<const FMesh>>>& Entry : ConstantMeshesStreamed)
178   Объявляет — int32 RomIndex = Entry.Key;
179   Объявляет — const FRomDataRuntime& RomData = Model.GetProgram().Roms[RomIndex];
180   Вызывает check(RomData.ResourceType == uint32(ERomDataType::Mesh))
183   Вызывает MemStream.Reset()
184   Объявляет — FOutputArchive MemoryArch(&MemStream);
185   Вызывает FMesh::Serialise(Entry.Value.GetResult().Get(), MemoryArch)
186   Вызывает check(RomData.Size == MemStream.GetBufferSize())
188   Вызывает Streamer.OpenWriteFile(RomIndex, true)
189   Вызывает Streamer.Write(MemStream.GetBuffer(), MemStream.GetBufferSize())
190   Вызывает Streamer.CloseWriteFile()
193   Если (bDropData)
195     Записывает в Entry значение {}
199 Если (bDropData)
201   Вызывает ConstantMeshesStreamed.Empty(0)
```

<a id="sym-526499"></a>

## UE::Mutable::Private::FRomManager::UnloadRoms

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 206 · function

```
void UE::Mutable::Private::FRomManager::UnloadRoms()
```

AST · строки 206–213

```
208 Объявляет — TScopeLock<FMutex> Lock(CriticalSection);
210 Вызывает ConstantImageLODsStreamed.Empty()
211 Вызывает ConstantMeshesStreamed.Empty()
212 Вызывает RomWeights.Empty()
```

<a id="sym-526500"></a>

## UE::Mutable::Private::FRomManager::SetRom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 217 · function

```
void UE::Mutable::Private::FRomManager::SetRom(uint32 RomIndex,const TManagedPtr<const Type> & Rom)
```

AST · строки 217–237

```
219 Объявляет — TScopeLock<FMutex> Lock(CriticalSection);
221 Если (std::is_same<Type, FImage>::value)
223   Вызывает check(!ConstantImageLODsStreamed.Contains(RomIndex))
224   Вызывает ConstantImageLODsStreamed.Add(RomIndex, Tasks::MakeCompletedTask<TManagedPtr<const FImage>>(Rom))
226 Иначе
226   Если (std::is_same<Type, FMesh>::value)
228     Вызывает check(!ConstantMeshesStreamed.Contains(RomIndex))
229     Вызывает ConstantMeshesStreamed.Add(RomIndex, Tasks::MakeCompletedTask<TManagedPtr<const FMesh>>(Rom))
232 Объявляет — FRomWeight RomWeight;
233 Записывает в RomWeight.RomIndex значение RomIndex
234 Записывает в RomWeight.RomTick значение FSystem::RomTick++
236 Вызывает RomWeights.HeapPush(RomWeight)
```

<a id="sym-526501"></a>

## UE::Mutable::Private::FRomManager::GetRom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 241 · function

```
Tasks::TTask<TManagedPtr<const Type>> UE::Mutable::Private::FRomManager::GetRom(uint32 RomIndex,TSharedRef<FModelReader> ModelReader)
```

AST · строки 241–339

```
243 Объявляет — TScopeLock<FMutex> Lock(CriticalSection);
245 Объявляет — Tasks::TTask<TManagedPtr<const Type>>* Result = nullptr;
247 Если (std::is_same<Type, FImage>::value)
249   Записывает в Result значение ConstantImageLODsStreamed.Find(RomIndex)
251 Иначе
251   Если (std::is_same<Type, FMesh>::value)
253     Записывает в Result значение ConstantMeshesStreamed.Find(RomIndex)
256 Если (Result)
258   Объявляет — FRomWeight* RomWeight = RomWeights.FindByPredicate([&](const FRomWeight& Element) { return Element.RomIndex == RomIndex; });
263   Вызывает check(RomWeight)
265   Записывает в RomWeight->RomTick значение FSystem::RomTick++
267   Возвращает *Result
270 Объявляет — Tasks::FTaskEvent ReadCompletionEvent(TEXT("FLoadMeshRomsTaskRom"));
272 Операция — struct FRomLoadOp { using StreamingDataContainerType = TArray<uint8, FDefaultMemoryTrackingAllocator<MemoryCounters::FStreamingMemoryCounter>>; FModelReader::FOperationID StreamID = -1; StreamingDataContainerType StreamBuffer; }
280 Объявляет — TSharedRef<FRomLoadOp> RomLoadOp = MakeShared<FRomLoadOp>();
281 Объявляет — const uint32 RomSize = GetRomDiskSize(RomIndex);
282 Вызывает check(RomSize > 0)
284 Вызывает RomLoadOp->StreamBuffer.SetNumUninitialized(RomSize)
286 Объявляет — TFunction<void(bool)> Callback = [ReadCompletionEvent](bool bSuccess) mutable // Mutable due Trigger not being const { ReadCompletionEvent.Trigger(); };
291 Объявляет — EDataType DataType;
293 Если (std::is_same<Type, FImage>::value)
295   Записывает в DataType значение EDataType::Image
297 Иначе
297   Если (std::is_same<Type, FMesh>::value)
299     Записывает в DataType значение EDataType::Mesh
302 Записывает в RomLoadOp->StreamID значение ModelReader->BeginReadBlock(&Model, RomIndex, RomLoadOp->StreamBuffer.GetData(), RomSize, DataType, &Callback)
303 Если (RomLoadOp->StreamID < 0)
305   Возвращает Tasks::MakeCompletedTask<TManagedPtr<const Type>>(nullptr)
308 Объявляет — Tasks::TTask<TManagedPtr<const Type>> Task = Tasks::Launch(UE_SOURCE_LOCATION, [Reader = ModelReader, RomLoadOp]() -> TManagedPtr<const Type> { const bool bSuccess = Reader->EndRead(RomLoadOp->StreamID); if (!bSuccess) { return nullptr; } FInputMemoryStream Stream(RomLoadOp->StreamBuffer.GetData(), RomLoadOp->StreamBuffer.Num()); FInputArchive Arch(&Stream); return Type::StaticUnserialise(Arch); }, ReadCompletionEvent);
323 Объявляет — FRomWeight RomWeight;
324 Записывает в RomWeight.RomIndex значение RomIndex
325 Записывает в RomWeight.RomTick значение FSystem::RomTick++
327 Вызывает RomWeights.HeapPush(RomWeight)
329 Если (std::is_same<Type, FImage>::value)
331   Вызывает ConstantImageLODsStreamed.Add(RomIndex, Task)
333 Иначе
333   Если (std::is_same<Type, FMesh>::value)
335     Вызывает ConstantMeshesStreamed.Add(RomIndex, Task)
338 Возвращает Task
```

<a id="sym-526502"></a>

## UE::Mutable::Private::FRomManager::GetRom::__anon988b1ff50102

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 259 · function

```
UE::Mutable::Private::FRomManager::GetRom::__anon988b1ff50102(const FRomWeight& Element)
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [&]
260 Возвращает Element.RomIndex == RomIndex
```

<a id="sym-526503"></a>

## UE::Mutable::Private::FRomManager::GetRom::__anon988b1ff50202

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 287 · function

```
UE::Mutable::Private::FRomManager::GetRom::__anon988b1ff50202(bool bSuccess)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [ReadCompletionEvent]
288 Вызывает ReadCompletionEvent.Trigger()
```

<a id="sym-526504"></a>

## UE::Mutable::Private::FRomManager::GetRom::__anon988b1ff50302

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.cpp, строка 309 · function

```
TManagedPtr<const Type> UE::Mutable::Private::FRomManager::GetRom::__anon988b1ff50302()
```

Лямбда AST · строки 309–320

```
308 Захват лямбды — [Reader = ModelReader, RomLoadOp]
310 Объявляет — const bool bSuccess = Reader->EndRead(RomLoadOp->StreamID);
311 Если (!bSuccess)
313   Возвращает nullptr
316 Объявляет — FInputMemoryStream Stream(RomLoadOp->StreamBuffer.GetData(), RomLoadOp->StreamBuffer.Num());
317 Объявляет — FInputArchive Arch(&Stream);
319 Возвращает Type::StaticUnserialise(Arch)
```

<a id="sym-526505"></a>

## UE::Mutable::Private::MemoryCounters::FStreamingMemoryCounter::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 20 · prototype

```
std::atomic<SSIZE_T> & UE::Mutable::Private::MemoryCounters::FStreamingMemoryCounter::Get()
```

[Разбор связанной реализации](symbols-0527.md#sym-526492)

<a id="sym-526506"></a>

## UE::Mutable::Private::FRomManager::FRomManager

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 29 · prototype

```
UE::Mutable::Private::FRomManager::FRomManager(FModel & InModel)
```

[Разбор связанной реализации](symbols-0527.md#sym-526497)

<a id="sym-526507"></a>

## UE::Mutable::Private::FRomManager::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 31 · prototype

```
void UE::Mutable::Private::FRomManager::Serialise(FModelWriter & Streamer,bool bDropData)
```

[Разбор связанной реализации](symbols-0527.md#sym-526498)

<a id="sym-526508"></a>

## UE::Mutable::Private::FRomManager::SetRom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 34 · prototype

```
void UE::Mutable::Private::FRomManager::SetRom(uint32 RomIndex,const TManagedPtr<const Type> & Rom)
```

[Разбор связанной реализации](symbols-0527.md#sym-526500)

<a id="sym-526509"></a>

## UE::Mutable::Private::FRomManager::GetRom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 37 · prototype

```
Tasks::TTask<TManagedPtr<const Type>> UE::Mutable::Private::FRomManager::GetRom(uint32 RomIndex,TSharedRef<FModelReader> ModelReader)
```

[Разбор связанной реализации](symbols-0527.md#sym-526501)

<a id="sym-526510"></a>

## UE::Mutable::Private::FRomManager::UnloadRoms

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 39 · prototype

```
UE_API void UE::Mutable::Private::FRomManager::UnloadRoms()
```

[Разбор связанной реализации](symbols-0527.md#sym-526499)

<a id="sym-526511"></a>

## UE::Mutable::Private::FRomManager::EnsureBudgetBelow

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 41 · prototype

```
UE_API int64 UE::Mutable::Private::FRomManager::EnsureBudgetBelow(int64 BytesToFree)
```

[Разбор связанной реализации](symbols-0527.md#sym-526494)

<a id="sym-526512"></a>

## UE::Mutable::Private::FRomManager::GetRomBytes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 43 · prototype

```
UE_API int64 UE::Mutable::Private::FRomManager::GetRomBytes() const
```

[Разбор связанной реализации](symbols-0527.md#sym-526495)

<a id="sym-526513"></a>

## UE::Mutable::Private::FRomManager::GetRomDiskSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 46 · prototype

```
uint32 UE::Mutable::Private::FRomManager::GetRomDiskSize(int32 RomIndex) const
```

[Разбор связанной реализации](symbols-0527.md#sym-526496)

<a id="sym-526514"></a>

## UE::Mutable::Private::FRomManager::FRomWeight::operator <

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/RomManager.h, строка 57 · prototype

```
bool UE::Mutable::Private::FRomManager::FRomWeight::operator <(const FRomWeight & Other) const
```

[Разбор связанной реализации](symbols-0527.md#sym-526493)

<a id="sym-526515"></a>

## UE::Mutable::Private::FModelReader::~FModelReader

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 62 · prototype

```
UE::Mutable::Private::FModelReader::~FModelReader()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526516"></a>

## UE::Mutable::Private::FModelReader::DoesBlockExist

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 72 · prototype

```
bool UE::Mutable::Private::FModelReader::DoesBlockExist(const FModel *,uint32 BlockKey)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526517"></a>

## UE::Mutable::Private::FModelReader::BeginReadBlock

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 85 · prototype

```
FOperationID UE::Mutable::Private::FModelReader::BeginReadBlock(const FModel *,uint32 BlockKey,void * Buffer,uint64 Size,EDataType DataType,TFunction<void (bool bSuccess)> * CompletionCallback=nullptr)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526518"></a>

## UE::Mutable::Private::FModelReader::IsReadCompleted

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 92 · prototype

```
bool UE::Mutable::Private::FModelReader::IsReadCompleted(FOperationID)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526519"></a>

## UE::Mutable::Private::FModelReader::EndRead

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 99 · prototype

```
bool UE::Mutable::Private::FModelReader::EndRead(FOperationID)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526520"></a>

## UE::Mutable::Private::FModelWriter::~FModelWriter

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 113 · prototype

```
UE::Mutable::Private::FModelWriter::~FModelWriter()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526521"></a>

## UE::Mutable::Private::FModelWriter::OpenWriteFile

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 120 · prototype

```
void UE::Mutable::Private::FModelWriter::OpenWriteFile(uint32 BlockKey,bool bIsStreamable)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526522"></a>

## UE::Mutable::Private::FModelWriter::Write

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 123 · prototype

```
void UE::Mutable::Private::FModelWriter::Write(const void * Buffer,uint64 Size)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526523"></a>

## UE::Mutable::Private::FModelWriter::CloseWriteFile

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 127 · prototype

```
void UE::Mutable::Private::FModelWriter::CloseWriteFile()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526524"></a>

## UE::Mutable::Private::FInputStream::~FInputStream

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 139 · prototype

```
UE::Mutable::Private::FInputStream::~FInputStream()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526525"></a>

## UE::Mutable::Private::FInputStream::Read

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 145 · prototype

```
void UE::Mutable::Private::FInputStream::Read(void * Data,uint64 Size)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526526"></a>

## UE::Mutable::Private::FOutputStream::~FOutputStream

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 155 · prototype

```
UE::Mutable::Private::FOutputStream::~FOutputStream()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526527"></a>

## UE::Mutable::Private::FOutputStream::Write

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 161 · prototype

```
void UE::Mutable::Private::FOutputStream::Write(const void * Data,uint64 Size)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526528"></a>

## UE::Mutable::Private::FInputArchive::FInputArchive

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 174 · prototype

```
UE_API UE::Mutable::Private::FInputArchive::FInputArchive(FInputStream *)
```

[Разбор связанной реализации](symbols-0529.md#sym-528842)

Комментарий исходника

```
Construct form an input stream.The stream will not be owned by the archive and the
caller must make sure it is not modified or destroyed while serialisation is happening.
```

<a id="sym-526529"></a>

## UE::Mutable::Private::FInputArchive::~FInputArchive

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 177 · prototype

```
UE::Mutable::Private::FInputArchive::~FInputArchive()
```

Явное объявление · строки 177–177

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526530"></a>

## UE::Mutable::Private::FOutputArchive::FOutputArchive

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 196 · prototype

```
UE_API UE::Mutable::Private::FOutputArchive::FOutputArchive(FOutputStream *)
```

[Разбор связанной реализации](symbols-0529.md#sym-528843)

Комментарий исходника

```
Construct form an output stream.The stream will not be owned by the archive and the
caller must make sure it is not modified or destroyed while serialisation is happening.
```

<a id="sym-526531"></a>

## UE::Mutable::Private::FOutputMemoryStream::FOutputMemoryStream

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 215 · prototype

```
UE_API UE::Mutable::Private::FOutputMemoryStream::FOutputMemoryStream(uint64 Reserve=0)
```

[Разбор связанной реализации](symbols-0529.md#sym-528833)

Комментарий исходника

```
Create the stream with an optional buffer size in bytes.
The internal buffer will be enlarged as much as necessary.
```

<a id="sym-526532"></a>

## UE::Mutable::Private::FOutputMemoryStream::Write

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 218 · prototype

```
UE_API void UE::Mutable::Private::FOutputMemoryStream::Write(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-0529.md#sym-528834)

Комментарий исходника

```
FOutputStream interface
```

<a id="sym-526533"></a>

## UE::Mutable::Private::FOutputMemoryStream::GetBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 225 · prototype

```
UE_API const uint8 * UE::Mutable::Private::FOutputMemoryStream::GetBuffer() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528835)

Комментарий исходника

```
Get the serialised data buffer pointer. This pointer invalidates after a Write
operation has been done, and you need to get it again.
```

<a id="sym-526534"></a>

## UE::Mutable::Private::FOutputMemoryStream::GetBufferSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 228 · prototype

```
UE_API int32 UE::Mutable::Private::FOutputMemoryStream::GetBufferSize() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528836)

Комментарий исходника

```
Get the amount of data in the stream, in bytes.
```

<a id="sym-526535"></a>

## UE::Mutable::Private::FOutputMemoryStream::Reset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 231 · prototype

```
UE_API void UE::Mutable::Private::FOutputMemoryStream::Reset()
```

[Разбор связанной реализации](symbols-0529.md#sym-528837)

Комментарий исходника

```
Clear the internal buffer.
```

<a id="sym-526536"></a>

## UE::Mutable::Private::FOutputSizeStream::Write

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 246 · prototype

```
UE_API void UE::Mutable::Private::FOutputSizeStream::Write(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-0529.md#sym-528838)

Комментарий исходника

```
FOutputStream interface
```

<a id="sym-526537"></a>

## UE::Mutable::Private::FOutputSizeStream::GetBufferSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 251 · prototype

```
UE_API uint64 UE::Mutable::Private::FOutputSizeStream::GetBufferSize() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528839)

Комментарий исходника

```
Get the amount of data serialised, in bytes.
```

<a id="sym-526538"></a>

## UE::Mutable::Private::FOutputHashStream::Write

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 265 · prototype

```
UE_API void UE::Mutable::Private::FOutputHashStream::Write(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-0529.md#sym-528840)

Комментарий исходника

```
FOutputStream interface
```

<a id="sym-526539"></a>

## UE::Mutable::Private::FOutputHashStream::GetHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 270 · prototype

```
UE_API uint64 UE::Mutable::Private::FOutputHashStream::GetHash() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528841)

Комментарий исходника

```
Return the hash of the data written so far.
```

<a id="sym-526540"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 278 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & Arch,const Type & Value)
```

Передаёт управление Value.Serialise с аргументами Arch. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает Value.Serialise(Arch)
```

<a id="sym-526541"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 284 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & Arch,Type & Value)
```

Передаёт управление Value.Unserialise с аргументами Arch. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает Value.Unserialise(Arch)
```

<a id="sym-526542"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 289 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(float)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526543"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 290 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(double)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526544"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 292 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(int8)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526545"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 293 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(int16)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526546"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 294 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(int32)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526547"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 295 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(int64)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526548"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 297 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(uint8)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526549"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 298 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(uint16)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526550"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 299 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526551"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 300 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(uint64)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526552"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 302 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FUintVector2)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526553"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 303 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FIntVector2)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526554"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 304 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(UE::Math::TIntVector2<uint16>)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526555"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 305 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(UE::Math::TIntVector2<int16>)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526556"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 306 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FVector2f)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526557"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 307 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FVector4f)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526558"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 308 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FMatrix44f)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526559"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 309 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FRichCurveKey)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526560"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 311 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FGuid)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-526561"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 313 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(float)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526562"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 314 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(double)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526563"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 315 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(uint8)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526564"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 316 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(uint16)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526565"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 317 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526566"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 318 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(uint64)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526567"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 319 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(int8)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526568"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 320 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(int16)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526569"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 321 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(int32)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526570"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 322 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(int64)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526571"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 324 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FVector2f)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526572"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 325 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FMatrix44f)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526573"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 326 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FIntVector2)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526574"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 327 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(TCHAR)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526575"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 328 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FRichCurveKey)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526576"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 330 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FUintVector2)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526577"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 331 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(UE::Math::TIntVector2<uint16>)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526578"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 332 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(UE::Math::TIntVector2<int16>)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526579"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 333 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FVector4f)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-526580"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 336 · prototype

```
void UE::Mutable::Private::operator <<(FOutputArchive &,const FString &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528819)

Комментарий исходника

```
---------------------------------------------------------------------------------------------
```

<a id="sym-526581"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 337 · prototype

```
void UE::Mutable::Private::operator >>(FInputArchive &,FString &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528820)

<a id="sym-526582"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 340 · prototype

```
void UE::Mutable::Private::operator <<(FOutputArchive &,const FRichCurve &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528821)

Комментарий исходника

```
---------------------------------------------------------------------------------------------
```

<a id="sym-526583"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 341 · prototype

```
void UE::Mutable::Private::operator >>(FInputArchive &,FRichCurve &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528822)

<a id="sym-526584"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 345 · prototype

```
void UE::Mutable::Private::operator <<(FOutputArchive &,const FName &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528823)

Комментарий исходника

```
---------------------------------------------------------------------------------------------
```

<a id="sym-526585"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 346 · prototype

```
void UE::Mutable::Private::operator >>(FInputArchive &,FName &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528824)

<a id="sym-526586"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 349 · prototype

```
void UE::Mutable::Private::operator <<(FOutputArchive &,const FMeshToMeshVertData &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528825)

Комментарий исходника

```
---------------------------------------------------------------------------------------------
```

<a id="sym-526587"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 350 · prototype

```
void UE::Mutable::Private::operator >>(FInputArchive &,FMeshToMeshVertData &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528826)

<a id="sym-526588"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 354 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & Arch,const TArray<T,Alloc> & V)
```

AST · строки 354–363

```
356 Объявляет — const uint32 Num = (uint32)V.Num();
357 Операция — Arch << Num
359 Цикл — for (SIZE_T Index = 0; Index < Num; ++Index)
361   Операция — Arch << V[Index]
```

<a id="sym-526589"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 366 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & Arch,TArray<T,Alloc> & V)
```

AST · строки 366–376

```
368 Объявляет — uint32 Num;
369 Операция — Arch >> Num
370 Вызывает V.SetNum(Num)
372 Цикл — for (SIZE_T Index = 0; Index < Num; ++Index)
374   Операция — Arch >> V[Index]
```

<a id="sym-526590"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 380 · prototype

```
void UE::Mutable::Private::operator <<(FOutputArchive &,const bool &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528827)

Комментарий исходника

```
Bool size is not a standard
```

<a id="sym-526591"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 381 · prototype

```
void UE::Mutable::Private::operator >>(FInputArchive &,bool &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528828)

<a id="sym-526592"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 385 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & Arch,const TStrongObjectPtr<T> & V)
```

AST · строки 385–388

```
386 Пустое тело функции.
```

<a id="sym-526593"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 391 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & Arch,TStrongObjectPtr<T> & V)
```

AST · строки 391–394

```
392 Пустое тело функции.
```

<a id="sym-526594"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 396 · prototype

```
void UE::Mutable::Private::operator <<(FOutputArchive & Arch,const TManagedPtr<const FInstancedStruct> & V)
```

[Разбор связанной реализации](symbols-0529.md#sym-528829)

<a id="sym-526595"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 397 · prototype

```
void UE::Mutable::Private::operator >>(FInputArchive & Arch,TManagedPtr<const FInstancedStruct> & V)
```

[Разбор связанной реализации](symbols-0529.md#sym-528830)

<a id="sym-526596"></a>

## UE::Mutable::Private::FInputMemoryStream::FInputMemoryStream

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 412 · prototype

```
UE_API UE::Mutable::Private::FInputMemoryStream::FInputMemoryStream(const void * pBuffer,uint64 size)
```

[Разбор связанной реализации](symbols-0529.md#sym-528831)

Комментарий исходника

```
! Create the stream using an external buffer.
! The buffer will not be owned by this object, so it cannot be deallocated while this
! objects is in use.
```

<a id="sym-526597"></a>

## UE::Mutable::Private::FInputMemoryStream::Read

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 418 · prototype

```
UE_API void UE::Mutable::Private::FInputMemoryStream::Read(void * pData,uint64 size)
```

[Разбор связанной реализации](symbols-0529.md#sym-528832)

Комментарий исходника

```
-----------------------------------------------------------------------------------------
FInputStream interface
-----------------------------------------------------------------------------------------
```

<a id="sym-526598"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 468 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & Ar,const TVariant<Ts...> & Variant)
```

AST · строки 468–477

```
470 Объявляет — const uint8 Index = static_cast<uint8>(Variant.GetIndex());
471 Операция — Ar << Index
473 Вызывает Visit([&Ar](auto& StoredValue) { Ar << StoredValue; }, Variant)
```

<a id="sym-526599"></a>

## UE::Mutable::Private::operator <<::__anon68059a680102

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 474 · function

```
UE::Mutable::Private::operator <<::__anon68059a680102(auto& StoredValue)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — [&Ar]
475 Операция — Ar << StoredValue
```

<a id="sym-526600"></a>

## UE::Mutable::Private::TVariantLoadFromInputArchiveCaller::Load

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 484 · function

```
void UE::Mutable::Private::TVariantLoadFromInputArchiveCaller::Load(FInputArchive & Ar,VariantType & OutVariant)
```

AST · строки 484–488

```
486 Вызывает OutVariant.template Emplace<T>()
487 Операция — Ar >> OutVariant.template Get<T>()
```

<a id="sym-526601"></a>

## UE::Mutable::Private::TVariantLoadFromInputArchiveLookup::Load

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 499 · function

```
void UE::Mutable::Private::TVariantLoadFromInputArchiveLookup::Load(SIZE_T TypeIndex,FInputArchive & Ar,VariantType & OutVariant)
```

AST · строки 499–504

```
501 Объявляет — static constexpr void(*Loaders[])(FInputArchive&, VariantType&) = { &TVariantLoadFromInputArchiveCaller<Ts, VariantType>::Load... };
502 Вызывает check(TypeIndex < UE_ARRAY_COUNT(Loaders))
503 Вызывает Loaders[TypeIndex](Ar, OutVariant)
```

<a id="sym-526602"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 509 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & Ar,TVariant<Ts...> & Variant)
```

AST · строки 509–516

```
511 Объявляет — uint8 Index;
512 Операция — Ar >> Index
513 Вызывает check(Index < sizeof...(Ts))
515 Вызывает TVariantLoadFromInputArchiveLookup<Ts...>::Load(static_cast<SIZE_T>(Index), Ar, Variant)
```

<a id="sym-526603"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 533 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & Arch,const std::pair<T0,T1> & V)
```

AST · строки 533–537

```
535 Операция — Arch << V.first
536 Операция — Arch << V.second
```

<a id="sym-526604"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 540 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & Arch,std::pair<T0,T1> & V)
```

AST · строки 540–544

```
542 Операция — Arch >> V.first
543 Операция — Arch >> V.second
```

<a id="sym-526605"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 547 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & Arch,const TStaticArray<T,Size,Align> & V)
```

AST · строки 547–553

```
549 Цикл — for (int32 I = 0; I < Size; ++I)
551   Операция — Arch << V[I]
```

<a id="sym-526606"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 556 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & Arch,TStaticArray<T,Size,Align> & V)
```

AST · строки 556–562

```
558 Цикл — for (uint32 I = 0; I < Size; ++I)
560   Операция — Arch >> V[I]
```

<a id="sym-526607"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 567 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & Arch,const TMap<K,T> & V)
```

AST · строки 567–575

```
569 Операция — Arch << (uint32)V.Num()
570 Перебор — for (const TPair<K, T>& Element : V)
572   Операция — Arch << Element.Key
573   Операция — Arch << Element.Value
```

<a id="sym-526608"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 578 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & Arch,TMap<K,T> & V)
```

AST · строки 578–592

```
580 Объявляет — uint32 Num;
581 Операция — Arch >> Num
583 Цикл — for (uint32 Index = 0; Index < Num; ++Index)
585   Объявляет — K Key;
586   Объявляет — T Element;
587   Операция — Arch >> Key
588   Операция — Arch >> Element
590   Вызывает V.Emplace(MoveTemp(Key), MoveTemp(Element))
```

<a id="sym-526609"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 595 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(float)
```

[Одноимённые определения макроса](macros.md#macro-1575)

Комментарий исходника

```
Unreal POD Serializables
```

<a id="sym-526610"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 596 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(double)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526611"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 597 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(uint8)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526612"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 598 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(uint16)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526613"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 599 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526614"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 600 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(uint64)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526615"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 601 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(int8)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526616"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 602 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(int16)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526617"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 603 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(int32)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526618"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 604 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(int64)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526619"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 605 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(TCHAR)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526620"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 607 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(FIntVector2)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526621"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 608 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(FUintVector2)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526622"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 609 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(UE::Math::TIntVector2<uint16>)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526623"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 610 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(UE::Math::TIntVector2<int16>)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526624"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 611 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(FVector2f)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526625"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 612 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(FVector4f)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526626"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 613 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(FMatrix44f)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526627"></a>

## UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 614 · prototype

```
UE::Mutable::Private::MUTABLE_IMPLEMENT_POD_VECTOR_SERIALISABLE(FRichCurveKey)
```

[Одноимённые определения макроса](macros.md#macro-1575)

<a id="sym-526628"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 620 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & Arch,const TManagedPtr<const T> & Ptr)
```

AST · строки 620–642

```
622 Если (!Ptr)
624   Операция — Arch << (int32)-1
626 Иначе
628   Объявляет — int32* it = Arch.History.Find(Ptr.Get());
630   Если (!it)
632     Объявляет — int32 Id = Arch.History.Num();
633     Вызывает Arch.History.Add(Ptr.Get(), Id)
634     Операция — Arch << Id
635     Вызывает T::Serialise(Ptr.Get(), Arch)
637   Иначе
639     Операция — Arch << *it
```

<a id="sym-526629"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 647 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & Arch,TManagedPtr<const T> & Ptr)
```

AST · строки 647–680

```
649 Объявляет — int32 Id;
650 Операция — Arch >> Id
652 Если (Id == -1)
654   Вызывает Ptr.Reset()
656 Иначе
658   Если (Id < Arch.History.Num())
660     Записывает в Ptr значение StaticCastManagedPtr<T>(Arch.History[Id])
666     Вызывает check(Ptr)
668   Иначе
673     Вызывает Arch.History.SetNum(Id + 1, EAllowShrinking::No)
675     Объявляет — TManagedPtr<T> Temp = T::StaticUnserialise(Arch);
676     Записывает в Ptr значение Temp
677     Записывает в Arch.History[Id] значение Temp
```

<a id="sym-526630"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 684 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & arch,const Ptr<T> & p)
```

AST с фрагментами · строки 684–687

```
686 Фрагмент с неоднозначным синтаксисом — operator<<( arch, (const Ptr<const T>&) p );
```

<a id="sym-526631"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 690 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & arch,Ptr<T> & p)
```

AST с фрагментами · строки 690–693

```
692 Фрагмент с неоднозначным синтаксисом — operator>>( arch, (Ptr<const T>&) p );
```

<a id="sym-526632"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 699 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & arch,const TPair<T0,T1> & v)
```

AST · строки 699–703

```
701 Операция — arch << v.Key
702 Операция — arch << v.Value
```

<a id="sym-526633"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 705 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & arch,TPair<T0,T1> & v)
```

AST · строки 705–709

```
707 Операция — arch >> v.Key
708 Операция — arch >> v.Value
```

<a id="sym-526634"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 715 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & arch,const UE::Math::TQuat<T> & v)
```

AST · строки 715–721

```
717 Операция — arch << v.X
718 Операция — arch << v.Y
719 Операция — arch << v.Z
720 Операция — arch << v.W
```

<a id="sym-526635"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 724 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & arch,UE::Math::TQuat<T> & v)
```

AST · строки 724–730

```
726 Операция — arch >> v.X
727 Операция — arch >> v.Y
728 Операция — arch >> v.Z
729 Операция — arch >> v.W
```

<a id="sym-526636"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 736 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & arch,const UE::Math::TVector<T> & v)
```

AST · строки 736–741

```
738 Операция — arch << v.X
739 Операция — arch << v.Y
740 Операция — arch << v.Z
```

<a id="sym-526637"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 744 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & arch,UE::Math::TVector<T> & v)
```

AST · строки 744–749

```
746 Операция — arch >> v.X
747 Операция — arch >> v.Y
748 Операция — arch >> v.Z
```

<a id="sym-526638"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 754 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & arch,const UE::Math::TRotator<T> & R)
```

AST · строки 754–759

```
756 Операция — arch << R.Pitch
757 Операция — arch << R.Yaw
758 Операция — arch << R.Roll
```

<a id="sym-526639"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 762 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & arch,UE::Math::TRotator<T> & R)
```

AST · строки 762–767

```
764 Операция — arch >> R.Pitch
765 Операция — arch >> R.Yaw
766 Операция — arch >> R.Roll
```

<a id="sym-526640"></a>

## UE::Mutable::Private::operator <<

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 772 · function

```
void UE::Mutable::Private::operator <<(FOutputArchive & arch,const UE::Math::TTransform<T> & v)
```

AST · строки 772–777

```
774 Операция — arch << v.GetRotation()
775 Операция — arch << v.GetTranslation()
776 Операция — arch << v.GetScale3D()
```

<a id="sym-526641"></a>

## UE::Mutable::Private::operator >>

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Serialisation.h, строка 780 · function

```
void UE::Mutable::Private::operator >>(FInputArchive & arch,UE::Math::TTransform<T> & v)
```

AST · строки 780–791

```
782 Объявляет — UE::Math::TQuat<T> Rot;
783 Объявляет — UE::Math::TVector<T> Trans;
784 Объявляет — UE::Math::TVector<T> Scale;
786 Операция — arch >> Rot
787 Операция — arch >> Trans
788 Операция — arch >> Scale
790 Вызывает v.SetComponents(Rot, Trans, Scale)
```

<a id="sym-526642"></a>

## UE::Mutable::Private::FSettings::SetProfile

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Settings.h, строка 19 · prototype

```
UE_API void UE::Mutable::Private::FSettings::SetProfile(bool bEnabled)
```

[Разбор связанной реализации](symbols-0529.md#sym-528844)

Комментарий исходника

```
Record internal profiling data. Disabled by default.
```

<a id="sym-526643"></a>

## UE::Mutable::Private::FSettings::SetWorkingMemoryBytes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Settings.h, строка 26 · prototype

```
UE_API void UE::Mutable::Private::FSettings::SetWorkingMemoryBytes(uint64 Bytes)
```

[Разбор связанной реализации](symbols-0529.md#sym-528845)

Комментарий исходника

```
Limit the maximum memory in bytes used by the mutable core.A low value will force
more streaming and higher instance construction times, but will use less memory while
building objects.
Defaults to 0, which disables the limit.
```

<a id="sym-526644"></a>

## UE::Mutable::Private::FSettings::SetImageCompressionQuality

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Settings.h, строка 40 · prototype

```
UE_API void UE::Mutable::Private::FSettings::SetImageCompressionQuality(int32 Quality)
```

[Разбор связанной реализации](symbols-0529.md#sym-528846)

Комментарий исходника

```
Set the quality for the image compression algorithms.
\param quality Quality level of the compression. Higher quality increases the instance
generation time. The value is in the range 0 to 4 with 0 being the fastest. It defaults
to 0, which is the fastes for runtime. Tools may want ot set it higher, and low
performance profiles to lower.
Genreal rules are:
0 - Fastest for runtime
1 - Best for runtime
2 - Fast for tools
3 - Best for tools
4 - Maximum, with no time limits.
```

<a id="sym-526645"></a>

## UE::Mutable::Private::FSkeletalMesh::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/SkeletalMesh.h, строка 22 · function

```
int32 UE::Mutable::Private::FSkeletalMesh::GetDataSize() const
```

AST · строки 22–22

```
22 Возвращает 0
```

<a id="sym-526646"></a>

## UE::Mutable::Private::FSkeletalMesh::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/SkeletalMesh.h, строка 24 · function

```
TManagedPtr<FSkeletalMesh> UE::Mutable::Private::FSkeletalMesh::Clone() const
```

AST · строки 24–51

```
26 Объявляет — TManagedPtr<FSkeletalMesh> New = MakeManaged<FSkeletalMesh>();
28 Записывает в New->PassthroughObject значение PassthroughObject
31 Записывает в New->LODs значение LODs
32 Записывает в New->MaterialSlotMaterials значение MaterialSlotMaterials
34 Записывает в New->MaterialSlotNames значение MaterialSlotNames
35 Записывает в New->MaterialSlotIds значение MaterialSlotIds
37 Записывает в New->FirstLODAvailable значение FirstLODAvailable
38 Записывает в New->FirstLODResident значение FirstLODResident
40 Записывает в New->MinLODs значение MinLODs
41 Записывает в New->MinQualityLevelLODs значение MinQualityLevelLODs
43 Записывает в New->ScreenSize значение ScreenSize
44 Записывает в New->LODHysteresis значение LODHysteresis
45 Записывает в New->bSupportUniformlyDistributedSampling значение bSupportUniformlyDistributedSampling
46 Записывает в New->bAllowCPUAccess значение bAllowCPUAccess
48 Записывает в New->Name значение Name
50 Возвращает New
```

<a id="sym-526647"></a>

## UE::Mutable::Private::FBoneIdOrIndex::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 24 · function

```
void UE::Mutable::Private::FBoneIdOrIndex::Serialise(FOutputArchive & Arch) const
```

AST · строки 24–27

```
26 Операция — Arch << Id
```

<a id="sym-526648"></a>

## UE::Mutable::Private::FBoneIdOrIndex::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 29 · function

```
void UE::Mutable::Private::FBoneIdOrIndex::Unserialise(FInputArchive & Arch)
```

AST · строки 29–32

```
31 Операция — Arch >> Id
```

<a id="sym-526649"></a>

## UE::Mutable::Private::FBoneIdOrIndex::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 34 · function

```
bool UE::Mutable::Private::FBoneIdOrIndex::operator ==(const FBoneIdOrIndex & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 34–37

```
36 Возвращает Id == Other.Id
```

<a id="sym-526650"></a>

## UE::Mutable::Private::FSkeleton::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 50 · prototype

```
UE_API TManagedPtr<FSkeleton> UE::Mutable::Private::FSkeleton::Clone() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528849)

Комментарий исходника

```
! Deep clone this skeleton.
```

<a id="sym-526651"></a>

## UE::Mutable::Private::FSkeleton::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 53 · prototype

```
UE_API void UE::Mutable::Private::FSkeleton::Serialise(const FSkeleton *,FOutputArchive &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528847)

Комментарий исходника

```
! Serialisation
```

<a id="sym-526652"></a>

## UE::Mutable::Private::FSkeleton::StaticUnserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 54 · prototype

```
UE_API TManagedPtr<FSkeleton> UE::Mutable::Private::FSkeleton::StaticUnserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528848)

<a id="sym-526653"></a>

## UE::Mutable::Private::FSkeleton::AddBone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 61 · prototype

```
UE_API int32 UE::Mutable::Private::FSkeleton::AddBone(const FName InBoneName,const int16 InParentIndex)
```

[Разбор связанной реализации](symbols-0529.md#sym-528850)

<a id="sym-526654"></a>

## UE::Mutable::Private::FSkeleton::FindOrAddBone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 62 · prototype

```
UE_API int32 UE::Mutable::Private::FSkeleton::FindOrAddBone(const FName InBoneName,const int16 InParentIndex)
```

[Разбор связанной реализации](symbols-0529.md#sym-528851)

<a id="sym-526655"></a>

## UE::Mutable::Private::FSkeleton::GetNumBones

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 64 · prototype

```
UE_API int32 UE::Mutable::Private::FSkeleton::GetNumBones() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528852)

<a id="sym-526656"></a>

## UE::Mutable::Private::FSkeleton::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 79 · prototype

```
UE_API void UE::Mutable::Private::FSkeleton::Serialise(FOutputArchive &) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528853)

Комментарий исходника

```
!
```

<a id="sym-526657"></a>

## UE::Mutable::Private::FSkeleton::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 82 · prototype

```
UE_API void UE::Mutable::Private::FSkeleton::Unserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528854)

Комментарий исходника

```
!
```

<a id="sym-526658"></a>

## UE::Mutable::Private::FSkeleton::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Skeleton.h, строка 85 · function

```
bool UE::Mutable::Private::FSkeleton::operator ==(const FSkeleton & Other) const
```

AST · строки 85–90

```
87 Возвращает BoneNames == Other.BoneNames // && BoneIds == Other.BoneIds // Don't use boneIds to compare skeletons since they are added when creating the constants. && BoneParents == Other.BoneParents
```

<a id="sym-526659"></a>

## MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 63 · prototype

```
MUTABLE_DEFINE_ENUM_SERIALISABLE(ETextureCompressionStrategy)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-526660"></a>

## UE::Mutable::Private::FExternalResourceProvider::~FExternalResourceProvider

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 98 · prototype

```
UE::Mutable::Private::FExternalResourceProvider::~FExternalResourceProvider()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526661"></a>

## UE::Mutable::Private::FExternalResourceProvider::GetImageAsync

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 101 · prototype

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> UE::Mutable::Private::FExternalResourceProvider::GetImageAsync(UTexture * Texture,uint8 MipmapsToSkip,bool bLoadMipTail,TFunction<void (UE::Mutable::Private::TManagedPtr<FImage>)> & ResultCallback)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526662"></a>

## UE::Mutable::Private::FExternalResourceProvider::GetReferencedImageAsync

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 102 · function

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> UE::Mutable::Private::FExternalResourceProvider::GetReferencedImageAsync(int32 Id,uint8 MipmapsToSkip,TFunction<void (UE::Mutable::Private::TManagedPtr<FImage>)> & ResultCallback)
```

AST · строки 102–102

```
102 Вызывает check(false)
102 Возвращает {}
```

<a id="sym-526663"></a>

## UE::Mutable::Private::FExternalResourceProvider::GetImageDesc

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 104 · prototype

```
FExtendedImageDesc UE::Mutable::Private::FExternalResourceProvider::GetImageDesc(UTexture * Texture)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526664"></a>

## UE::Mutable::Private::FExternalResourceProvider::GetMeshAsync

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 107 · prototype

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> UE::Mutable::Private::FExternalResourceProvider::GetMeshAsync(USkeletalMesh * SkeleltalMesh,int32 BaseLODIndex,int32 BaseSectionIndex,int32 LODBias,uint8 InConversionFlags,TFunction<void (UE::Mutable::Private::TManagedPtr<FMesh>)> & ResultCallback)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526665"></a>

## UE::Mutable::Private::FExternalResourceProvider::GetSkeletalMeshAsync

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 108 · prototype

```
TTuple<UE::Tasks::FTask,TFunction<void ()>> UE::Mutable::Private::FExternalResourceProvider::GetSkeletalMeshAsync(USkeletalMesh * SkeleltalMesh,int32 InLODBegin,int32 InLODEnd,int32 InGeometryLODBegin,int32 InGeometryLODEnd,uint8 InConversionFlags,TFunction<void (UE::Mutable::Private::TManagedPtr<FSkeletalMesh>)> & ResultCallback)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-526666"></a>

## UE::Mutable::Private::UpdateLLMStats

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 114 · function

```
void UE::Mutable::Private::UpdateLLMStats()
```

AST · строки 114–125

```
118 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER && IS_PROGRAM
119   Объявляет — FLowLevelMemTracker& MemTracker = FLowLevelMemTracker::Get();
120   Если (MemTracker.IsEnabled())
122     Вызывает MemTracker.UpdateStatsPerFrame()
```

<a id="sym-526667"></a>

## UE::Mutable::Private::FLiveInstanceLogger::SetLogger

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 141 · prototype

```
UE_API void UE::Mutable::Private::FLiveInstanceLogger::SetLogger(TSharedPtr<IMutableEditorLogger> InInstanceLogger)
```

[Разбор связанной реализации](symbols-0529.md#sym-528922)

Комментарий исходника

```
Set the logger class to print the messages to an editor widget
```

<a id="sym-526668"></a>

## UE::Mutable::Private::FLiveInstanceLogger::LogUpdateMessage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 146 · prototype

```
void UE::Mutable::Private::FLiveInstanceLogger::LogUpdateMessage(const FString & Message,ELogVerbosity::Type Verbosity=ELogVerbosity::Error)
```

[Разбор связанной реализации](symbols-0529.md#sym-528923)

Комментарий исходника

```
Prints the message into the Logs console/file and also prints it into an editor widget.
Use this function instead of UE_LOG to print important messages.
```

<a id="sym-526669"></a>

## UE::Mutable::Private::FLiveInstanceLogger::LogInfo

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 150 · function

```
UE_REWRITE void UE::Mutable::Private::FLiveInstanceLogger::LogInfo(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 150–153

```
152 Вызывает LogUpdateMessage(FString::Printf(Fmt, Args...), ELogVerbosity::Verbose)
```

<a id="sym-526670"></a>

## UE::Mutable::Private::FLiveInstanceLogger::LogWarn

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 156 · function

```
UE_REWRITE void UE::Mutable::Private::FLiveInstanceLogger::LogWarn(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 156–159

```
158 Вызывает LogUpdateMessage(FString::Printf(Fmt, Args...), ELogVerbosity::Warning)
```

<a id="sym-526671"></a>

## UE::Mutable::Private::FLiveInstanceLogger::LogError

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 162 · function

```
UE_REWRITE void UE::Mutable::Private::FLiveInstanceLogger::LogError(UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args)
```

AST · строки 162–165

```
164 Вызывает LogUpdateMessage(FString::Printf(Fmt, Args...), ELogVerbosity::Error)
```

<a id="sym-526672"></a>

## UE::Mutable::Private::FWorkingMemoryManager::EnsureBudgetBelow

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 225 · prototype

```
bool UE::Mutable::Private::FWorkingMemoryManager::EnsureBudgetBelow(int64 AdditionalMemory,const TSharedPtr<FLiveInstance> & InCurrentLiveInstance)
```

[Разбор связанной реализации](symbols-0529.md#sym-528915)

Комментарий исходника

```
Make sure the working memory is below the internal budget, even counting with the passed additional memory. 
Return true if it succeeded, false otherwise.
```

<a id="sym-526673"></a>

## UE::Mutable::Private::FWorkingMemoryManager::IsMemoryBudgetFull

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 228 · prototype

```
bool UE::Mutable::Private::FWorkingMemoryManager::IsMemoryBudgetFull() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528914)

Комментарий исходника

```
Return true if the memory budget is 90% full.
```

<a id="sym-526674"></a>

## UE::Mutable::Private::FWorkingMemoryManager::GetCurrentMemoryBytes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 231 · prototype

```
int64 UE::Mutable::Private::FWorkingMemoryManager::GetCurrentMemoryBytes() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528913)

Комментарий исходника

```
Calculate the current usage of memory as used to calculate the budget.
```

<a id="sym-526675"></a>

## UE::Mutable::Private::FWorkingMemoryManager::GetRomBytes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 233 · prototype

```
int32 UE::Mutable::Private::FWorkingMemoryManager::GetRomBytes() const
```

[Разбор связанной реализации](symbols-0529.md#sym-528911)

<a id="sym-526676"></a>

## UE::Mutable::Private::FWorkingMemoryManager::GetCacheBytes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 236 · function

```
int32 UE::Mutable::Private::FWorkingMemoryManager::GetCacheBytes() const
```

AST · строки 236–264

```
238 Объявляет — int32 Result = 0;
239 Объявляет — TSet<FProgramCache*> VisitedCaches;
241 Объявляет — TScopeLock<FMutex> LockGuard(LiveInstancesMutex);
243 Перебор — for (const TWeakPtr<FLiveInstance>& WeakInstance : LiveInstances)
245   Объявляет — TSharedPtr<FLiveInstance> Instance = WeakInstance.Pin();
246   Если (!Instance)
248     Переходит к следующей итерации — continue;
251   Объявляет — TSharedPtr<FProgramCache> CurrentCache = Instance->Cache;
253   Если (VisitedCaches.Contains(CurrentCache.Get()))
255     Переходит к следующей итерации — continue;
258   Вызывает VisitedCaches.Add(CurrentCache.Get())
260   Обновляет Result операцией += с CurrentCache->CountBytes()
263 Возвращает Result
```

<a id="sym-526677"></a>

## UE::Mutable::Private::FWorkingMemoryManager::LogWorkingMemory

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 266 · prototype

```
void UE::Mutable::Private::FWorkingMemoryManager::LogWorkingMemory(const class CodeRunner * CurrentRunner) const
```

[Разбор связанной реализации](symbols-0529.md#sym-528912)

<a id="sym-526678"></a>

## UE::Mutable::Private::FSystem::FSystem

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 302 · prototype

```
UE_API UE::Mutable::Private::FSystem::FSystem(const FSettings & Settings=FSettings ())
```

[Разбор связанной реализации](symbols-0529.md#sym-528863)

Комментарий исходника

```
! Constructor of a system object to build data.
! \param Settings Optional class with the settings to use in this system. The default
! value configures a production-ready system.
```

<a id="sym-526679"></a>

## UE::Mutable::Private::FSystem::SetStreamingInterface

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 305 · prototype

```
UE_API void UE::Mutable::Private::FSystem::SetStreamingInterface(const TSharedPtr<FModelReader> &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528864)

Комментарий исходника

```
! Set a new provider for model data.
```

<a id="sym-526680"></a>

## UE::Mutable::Private::FSystem::SetWorkingMemoryBytes

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 310 · prototype

```
UE_API void UE::Mutable::Private::FSystem::SetWorkingMemoryBytes(uint64 Bytes)
```

[Разбор связанной реализации](symbols-0529.md#sym-528865)

Комментарий исходника

```
Set the working memory limit, overrding any set in the settings when the system was created.
Refer to Settings::SetWorkingMemoryBudget for more information.
```

<a id="sym-526681"></a>

## UE::Mutable::Private::FSystem::NewInstance

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 316 · prototype

```
UE_API TSharedRef<FLiveInstance> UE::Mutable::Private::FSystem::NewInstance(const TSharedPtr<FModel> & Model,const TSharedPtr<UE::Mutable::Private::FImageIdRegistry> & InImageIdRegistry,const TSharedPtr<UE::Mutable::Private::FMaterialIdRegistry> & InMaterialIdRegistry,const TSharedPtr<UE::Mutable::Private::FSkeletalMeshIdRegistry> & InSkeletalMeshIdRegistry,const TSharedPtr<FExternalResourceProvider> & ExternalResourceProvider,const TSharedPtr<FPassthroughObjectLoader> & PassthroughObjectLoader,const FImageOperator::FImagePixelFormatFunc & PixelFormatOverride,const TSharedPtr<FLiveInstanceLogger> & LiveInstanceLogger)
```

[Разбор связанной реализации](symbols-0529.md#sym-528866)

Комментарий исходника

```
! Create a new instance from the given model. The instance can then be configured through
! calls to BeginUpdate/EndUpdate.
! A call to NewInstance must be paired to a call to ReleasesInstance when the instance is
! no longer needed.
```

<a id="sym-526682"></a>

## UE::Mutable::Private::FSystem::NewBuildInstance

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 330 · prototype

```
UE_API TSharedRef<FLiveInstance> UE::Mutable::Private::FSystem::NewBuildInstance(const TSharedPtr<FModel> & InModel,const TSharedPtr<const FParameters> & InParameters,const TSharedPtr<FExternalResourceProvider> & ExternalResourceProvider)
```

[Разбор связанной реализации](symbols-0529.md#sym-528868)

Комментарий исходника

```
Create a ready to use new FLiveInstance to be used during the mutable build operations. It will not be taken into consideration for any update operation
as the life cycle of the returned object is expected to be short and contained during the compilation operation.
It does not require further initialization as it is fully capable of operating as is.
```

<a id="sym-526683"></a>

## UE::Mutable::Private::FSystem::BeginUpdate_GameThread

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 348 · prototype

```
UE_API void UE::Mutable::Private::FSystem::BeginUpdate_GameThread(const TSharedRef<FLiveInstance> & LiveInstance,uint32 LodMask)
```

[Разбор связанной реализации](symbols-0529.md#sym-528869)

Комментарий исходника

```
! \brief Update an instance with a new parameter set and/or state.
!
! \warning a call to BeginUpdate must be paired with a call to EndUpdate once the returned
! data has been processed.
! \param LiveInstance The instance to update, as created by a NewInstance call.
! \param InParams The parameters that customize this instance.
! \param StateIndex The index of the state this instance will be set to. The states range
! from 0 to Model::GetStateCount-1
! \param LodMask Bitmask selecting the levels of detail to build (i-th bit selects i-th lod).
! \return the instance data with all the LOD, components, and ids to generate the meshes
! and images. The returned Instance is only valid until the next call to EndUpdate with
! the same instanceID parameter.
!
! Very fast. Can be called in the Game Thread.
```

<a id="sym-526684"></a>

## UE::Mutable::Private::FSystem::BeginUpdate_MutableThread

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 351 · prototype

```
UE_API TManagedPtr<const FInstance> UE::Mutable::Private::FSystem::BeginUpdate_MutableThread(const TSharedRef<FLiveInstance> & LiveInstance,bool bClearCacheLayer1)
```

[Разбор связанной реализации](symbols-0529.md#sym-528870)

Комментарий исходника

```
Potentially expensive. Must be called in the Mutable Thread.
```

<a id="sym-526685"></a>

## UE::Mutable::Private::FSystem::GetImageDesc

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 355 · prototype

```
UE_API UE::Tasks::TTask<FExtendedImageDesc> UE::Mutable::Private::FSystem::GetImageDesc(UE::Tasks::FTask Prerequisite,const TSharedRef<FLiveInstance> & LiveInstance,const FImageId & ImageId)
```

[Разбор связанной реализации](symbols-0529.md#sym-528879)

Комментарий исходника

```
! Only valid between BeginUpdate and EndUpdate
! Calculate the description of an image, without generating it.
```

<a id="sym-526686"></a>

## UE::Mutable::Private::FSystem::GetImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 361 · prototype

```
UE_API UE::Tasks::TTask<FGetImageResult> UE::Mutable::Private::FSystem::GetImage(UE::Tasks::FTask Prerequisite,const TSharedRef<FLiveInstance> & LiveInstance,const FImageId & ImageId,int32 MipsToSkip=0)
```

[Разбор связанной реализации](symbols-0529.md#sym-528873)

Комментарий исходника

```
! Only valid between BeginUpdate and EndUpdate
! \param MipsToSkip Number of mips to skip compared from the full image.
! If 0, all mip levels will be generated. If more levels than possible to discard are specified,
! the image will still contain a minimum number of mips specified at model compile time.
```

<a id="sym-526687"></a>

## UE::Mutable::Private::FSystem::GetSkeletalMesh

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 363 · prototype

```
UE_API UE::Tasks::TTask<FGetSkeletalMeshResult> UE::Mutable::Private::FSystem::GetSkeletalMesh(UE::Tasks::FTask Prerequisite,const TSharedRef<FLiveInstance> & LiveInstance,const FSkeletalMeshId & SkeletalMeshId,uint16 ExecutionOptions)
```

[Разбор связанной реализации](symbols-0529.md#sym-528884)

<a id="sym-526688"></a>

## UE::Mutable::Private::FSystem::GetImageDescInline

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 367 · prototype

```
UE_API FExtendedImageDesc UE::Mutable::Private::FSystem::GetImageDescInline(const TSharedRef<FLiveInstance> & LiveInstance,const FImageId & ImageId)
```

[Разбор связанной реализации](symbols-0529.md#sym-528878)

Комментарий исходника

```
! Only valid between BeginUpdate and EndUpdate
! Calculate the description of an image, without generating it.
```

<a id="sym-526689"></a>

## UE::Mutable::Private::FSystem::GetImageInline

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 373 · prototype

```
UE_API TManagedPtr<const FImage> UE::Mutable::Private::FSystem::GetImageInline(const TSharedRef<FLiveInstance> & LiveInstance,const FImageId & ImageId,int32 MipsToSkip=0)
```

[Разбор связанной реализации](symbols-0529.md#sym-528872)

Комментарий исходника

```
! Only valid between BeginUpdate and EndUpdate
! \param MipsToSkip Number of mips to skip compared from the full image.
! If 0, all mip levels will be generated. If more levels than possible to discard are specified,
! the image will still contain a minimum number of mips specified at model compile time.
```

<a id="sym-526690"></a>

## UE::Mutable::Private::FSystem::GetMaterial

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 375 · prototype

```
UE_API UE::Tasks::TTask<FGetMaterialResult> UE::Mutable::Private::FSystem::GetMaterial(UE::Tasks::FTask Prerequisite,const TSharedRef<FLiveInstance> & LiveInstance,const FMaterialId & MaterialId)
```

[Разбор связанной реализации](symbols-0529.md#sym-528889)

<a id="sym-526691"></a>

## UE::Mutable::Private::FSystem::EndUpdate

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 381 · prototype

```
UE_API void UE::Mutable::Private::FSystem::EndUpdate(const TSharedRef<FLiveInstance> & LiveInstance,bool bClearRoms,bool bFreeCache)
```

[Разбор связанной реализации](symbols-0529.md#sym-528894)

Комментарий исходника

```
! Invalidate and free the last Instance data returned by a call to BeginUpdate with
! the same instance index. After a call to this method, that Instance cannot be used any
! more and its content is undefined.
! \param instance The index of the instance whose last data will be invalidated.
```

<a id="sym-526692"></a>

## UE::Mutable::Private::FSystem::GetParameterRelevancy

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 386 · prototype

```
UE_API void UE::Mutable::Private::FSystem::GetParameterRelevancy(const TSharedRef<FLiveInstance> & LiveInstance,TArray<uint32> & OutRelevantParameters)
```

[Разбор связанной реализации](symbols-0529.md#sym-528897)

Комментарий исходника

```
! Calculate the relevancy of every parameter. Some parameters may be unused depending on
! the values of other parameters. This is useful to hide irrelevant parameters in
! dynamic user interfaces.
```

<a id="sym-526693"></a>

## UE::Mutable::Private::FSystem::GetImageId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 388 · prototype

```
UE_API FImageId UE::Mutable::Private::FSystem::GetImageId(const TSharedPtr<FImageIdRegistry> & Registry,const FModel & Model,const FParameters & Params,FOperation::ADDRESS RootAt)
```

[Разбор связанной реализации](symbols-0529.md#sym-528919)

<a id="sym-526694"></a>

## UE::Mutable::Private::FSystem::GetMaterialId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 390 · prototype

```
UE_API FMaterialId UE::Mutable::Private::FSystem::GetMaterialId(const TSharedPtr<FMaterialIdRegistry> & Registry,const FModel & Model,const FParameters & Params,FOperation::ADDRESS RootAt)
```

[Разбор связанной реализации](symbols-0529.md#sym-528920)

<a id="sym-526695"></a>

## UE::Mutable::Private::FSystem::GetSkeletalMeshId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 392 · prototype

```
UE_API FSkeletalMeshId UE::Mutable::Private::FSystem::GetSkeletalMeshId(const TSharedPtr<FSkeletalMeshIdRegistry> & Registry,const FModel & Model,const FParameters & Params,FOperation::ADDRESS RootAt)
```

[Разбор связанной реализации](symbols-0529.md#sym-528921)

<a id="sym-526696"></a>

## UE::Mutable::Private::FSystem::FSystem

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 395 · prototype

```
UE::Mutable::Private::FSystem::FSystem(const FSystem &)
```

Явное объявление · строки 395–395

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-526697"></a>

## UE::Mutable::Private::FSystem::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 396 · prototype

```
FSystem & UE::Mutable::Private::FSystem::operator =(const FSystem &)
```

Явное объявление · строки 396–396

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-526698"></a>

## UE::Mutable::Private::FSystem::FSystem

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 397 · prototype

```
UE::Mutable::Private::FSystem::FSystem(FSystem &&)
```

Явное объявление · строки 397–397

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-526699"></a>

## UE::Mutable::Private::FSystem::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 398 · prototype

```
FSystem & UE::Mutable::Private::FSystem::operator =(FSystem &&)
```

Явное объявление · строки 398–398

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-526700"></a>

## UE::Mutable::Private::FSystem::BuildBool

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 400 · prototype

```
bool UE::Mutable::Private::FSystem::BuildBool(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress)
```

[Разбор связанной реализации](symbols-0529.md#sym-528900)

<a id="sym-526701"></a>

## UE::Mutable::Private::FSystem::BuildInt

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 401 · prototype

```
int32 UE::Mutable::Private::FSystem::BuildInt(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress)
```

[Разбор связанной реализации](symbols-0529.md#sym-528901)

<a id="sym-526702"></a>

## UE::Mutable::Private::FSystem::BuildScalar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 402 · prototype

```
float UE::Mutable::Private::FSystem::BuildScalar(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress)
```

[Разбор связанной реализации](symbols-0529.md#sym-528902)

<a id="sym-526703"></a>

## UE::Mutable::Private::FSystem::BuildColor

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 403 · prototype

```
FVector4f UE::Mutable::Private::FSystem::BuildColor(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress)
```

[Разбор связанной реализации](symbols-0529.md#sym-528903)

<a id="sym-526704"></a>

## UE::Mutable::Private::FSystem::BuildString

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 404 · prototype

```
TManagedPtr<const String> UE::Mutable::Private::FSystem::BuildString(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress)
```

[Разбор связанной реализации](symbols-0529.md#sym-528909)

<a id="sym-526705"></a>

## UE::Mutable::Private::FSystem::BuildImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 405 · prototype

```
TManagedPtr<const FImage> UE::Mutable::Private::FSystem::BuildImage(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress,int32 MipsToSkip)
```

[Разбор связанной реализации](symbols-0529.md#sym-528905)

<a id="sym-526706"></a>

## UE::Mutable::Private::FSystem::BuildMesh

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 406 · prototype

```
TManagedPtr<const FMesh> UE::Mutable::Private::FSystem::BuildMesh(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InRootAddress,EMeshContentFlags MeshContentFilter)
```

[Разбор связанной реализации](symbols-0529.md#sym-528906)

<a id="sym-526707"></a>

## UE::Mutable::Private::FSystem::BuildInstance

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 407 · prototype

```
TManagedPtr<const FInstance> UE::Mutable::Private::FSystem::BuildInstance(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress)
```

[Разбор связанной реализации](symbols-0529.md#sym-528907)

<a id="sym-526708"></a>

## UE::Mutable::Private::FSystem::BuildLayout

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 408 · prototype

```
TManagedPtr<const FLayout> UE::Mutable::Private::FSystem::BuildLayout(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress)
```

[Разбор связанной реализации](symbols-0529.md#sym-528908)

<a id="sym-526709"></a>

## UE::Mutable::Private::FSystem::BuildProjector

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 409 · prototype

```
FProjector UE::Mutable::Private::FSystem::BuildProjector(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS InAddress)
```

[Разбор связанной реализации](symbols-0529.md#sym-528904)

<a id="sym-526710"></a>

## UE::Mutable::Private::FSystem::CheckForUpdatedParameters

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 422 · prototype

```
bool UE::Mutable::Private::FSystem::CheckForUpdatedParameters(const TSharedRef<FLiveInstance> & LiveInstance,const TSharedPtr<const FParameters> & InOldParameters)
```

[Разбор связанной реализации](symbols-0529.md#sym-528898)

<a id="sym-526711"></a>

## UE::Mutable::Private::FSystem::RunCodeInline

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 427 · prototype

```
bool UE::Mutable::Private::FSystem::RunCodeInline(const TSharedRef<FLiveInstance> & InLiveInstance,FOperation::ADDRESS,uint16 ExecutionOptions=0)
```

[Разбор связанной реализации](symbols-0529.md#sym-528899)

Комментарий исходника

```
Runs the mutable code 
@return true if the execution was successful and false otherwise
```

<a id="sym-526712"></a>

## UE::Mutable::Private::FSystem::UpdateStats

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/System.h, строка 433 · prototype

```
void UE::Mutable::Private::FSystem::UpdateStats()
```

[Разбор связанной реализации](symbols-0529.md#sym-528910)

Комментарий исходника

```
! Update some mutable core unreal stats.
```

<a id="sym-526713"></a>

## UE::Mutable::Private::FScheduledOp::FScheduledOp

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/SystemTypes.h, строка 19 · prototype

```
UE::Mutable::Private::FScheduledOp::FScheduledOp()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-526714"></a>

## UE::Mutable::Private::FScheduledOp::FScheduledOp

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/SystemTypes.h, строка 21 · function

```
UE::Mutable::Private::FScheduledOp::FScheduledOp(FOperation::ADDRESS InAt,const FScheduledOp & InOpTemplate,uint8 InStage=0,uint32 InCustomState=0)
```

AST · строки 21–30

```
22 Инициализирует — : At(InAt) , CustomState(InCustomState) , ExecutionIndex(InOpTemplate.ExecutionIndex) , ExecutionOptions(InOpTemplate.ExecutionOptions) , Type(InOpTemplate.Type) , Stage(InStage)
29 Вызывает check(InStage <= MaxNumStages)
```

<a id="sym-526715"></a>

## UE::Mutable::Private::FScheduledOp::FromOpAndOptions

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/SystemTypes.h, строка 32 · function

```
FScheduledOp UE::Mutable::Private::FScheduledOp::FromOpAndOptions(FOperation::ADDRESS InAt,const FScheduledOp & InOpTemplate,uint16 InExecutionOptions)
```

AST · строки 32–44

```
34 Объявляет — FScheduledOp Result;
36 Записывает в Result.At значение InAt
37 Записывает в Result.ExecutionOptions значение InExecutionOptions
38 Записывает в Result.ExecutionIndex значение InOpTemplate.ExecutionIndex
39 Записывает в Result.Stage значение 0
40 Записывает в Result.CustomState значение InOpTemplate.CustomState
41 Записывает в Result.Type значение InOpTemplate.Type
43 Возвращает Result
```

<a id="sym-526716"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/SystemTypes.h, строка 86 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FScheduledOp & Op)
```

AST · строки 86–89

```
88 Возвращает HashCombineFast(::GetTypeHash(Op.At), HashCombineFast((uint32)Op.Stage), (uint32)Op.ExecutionIndex)
```

<a id="sym-526717"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/TVariant.h, строка 13 · function

```
bool UE::Mutable::Private::operator ==(const TVariant<T...> & ValueA,const TVariant<T...> & ValueB)
```

AST · строки 13–28

```
15 Объявляет — const int32 IndexA = ValueA.GetIndex();
16 Объявляет — const int32 IndexB = ValueB.GetIndex();
18 Если (IndexA != IndexB)
20   Возвращает false
23 Возвращает Visit([&ValueB](const auto& StoredValueA) { using Type = typename TDecay<decltype(StoredValueA)>::Type; return StoredValueA == ValueB.template Get<Type>(); }, ValueA)
```

<a id="sym-526718"></a>

## UE::Mutable::Private::operator ==::__anon769bce9a0102

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/TVariant.h, строка 24 · function

```
UE::Mutable::Private::operator ==::__anon769bce9a0102(const auto& StoredValueA)
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — [&ValueB]
25 Операция — using Type = typename TDecay<decltype(StoredValueA)>::Type;
26 Возвращает StoredValueA == ValueB.template Get<Type>()
```

<a id="sym-526719"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 51 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FInstancedStruct & InstancedStruct)
```

AST · строки 51–62

```
53 Если (!InstancedStruct.IsValid())
55   Возвращает 0
58 Объявляет — const UScriptStruct* ScriptedStruct = InstancedStruct.GetScriptStruct();
59 Объявляет — const uint32 ValueHash = ScriptedStruct->GetStructTypeHash(InstancedStruct.GetMemory());
61 Возвращает HashCombine(ValueHash, PointerHash(ScriptedStruct))
```

<a id="sym-526720"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 65 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const float & Key)
```

AST · строки 65–68

```
67 Возвращает static_cast<uint32>(Key)
```

<a id="sym-526721"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 71 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FRichCurveKey & Key)
```

AST · строки 71–86

```
73 Объявляет — uint32 Result = 0;
75 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.InterpMode))
76 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.TangentMode))
77 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.TangentWeightMode))
78 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.Time))
79 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.Value))
80 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.ArriveTangent))
81 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.ArriveTangentWeight))
82 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.LeaveTangent))
83 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.LeaveTangentWeight))
85 Возвращает Result
```

<a id="sym-526722"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 90 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const TArray<T> & Key)
```

AST · строки 90–100

```
92 Объявляет — uint32 Hash = 0;
94 Перебор — for (const T& Element : Key)
96   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Element))
99 Возвращает Hash
```

<a id="sym-526723"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 104 · function

```
bool UE::Mutable::Private::operator ==(const TMap<K,V> & A,const TMap<K,V> & B)
```

Возвращает результат A.OrderIndependentCompareEqual с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает A.OrderIndependentCompareEqual(B)
```

<a id="sym-526724"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 110 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FRichCurve & Curve)
```

Возвращает результат GetTypeHash с аргументами Curve.Keys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает GetTypeHash(Curve.Keys)
```

<a id="sym-526725"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 116 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FPerPlatformInt & Key)
```

AST · строки 116–124

```
118 Объявляет — uint32 Result = 0;
120 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.Default))
123 Возвращает Result
```

<a id="sym-526726"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 127 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FPerQualityLevelInt & Key)
```

AST · строки 127–135

```
129 Объявляет — uint32 Result = 0;
131 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Key.Default))
134 Возвращает Result
```

<a id="sym-526727"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 138 · function

```
bool UE::Mutable::Private::operator ==(const FPerPlatformInt & A,const FPerPlatformInt & B)
```

AST с фрагментами · строки 138–146

```
140 Фрагмент с неоднозначным синтаксисом — return A.Default == B.Default &&
141 Ветка препроцессора — #if WITH_EDITORONLY_DATA
142   Вызывает A.PerPlatform.OrderIndependentCompareEqual(B.PerPlatform)
143   Ветка препроцессора — #else
144     Операция — true
```

<a id="sym-526728"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Types.h, строка 149 · function

```
bool UE::Mutable::Private::operator ==(const FPerQualityLevelInt & A,const FPerQualityLevelInt & B)
```

AST · строки 149–152

```
151 Возвращает A.Default == B.Default && A.PerQuality.OrderIndependentCompareEqual(B.PerQuality)
```

<a id="sym-526729"></a>

## FBitWriterResourceKey::FBitWriterResourceKey

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BitWriterResourceKey.cpp, строка 8 · function

```
FBitWriterResourceKey::FBitWriterResourceKey(int64 InMaxBits,bool AllowResize)
```

AST · строки 8–10

```
8 Инициализирует — : FBitWriter(InMaxBits, AllowResize)
9 Пустое тело функции.
```

<a id="sym-526730"></a>

## FBitWriterResourceKey::operator <<

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BitWriterResourceKey.cpp, строка 13 · function

```
FArchive & FBitWriterResourceKey::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 13–17

```
15 Вызывает Serialize(Value.Get(), sizeof(UObject*))
16 Возвращает *this
```

<a id="sym-526731"></a>

## FBitWriterResourceKey::FBitWriterResourceKey

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BitWriterResourceKey.h, строка 11 · prototype

```
FBitWriterResourceKey::FBitWriterResourceKey(int64 InMaxBits,bool AllowResize=false)
```

[Разбор связанной реализации](symbols-0527.md#sym-526729)

<a id="sym-526732"></a>

## FBitWriterResourceKey::operator <<

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BitWriterResourceKey.h, строка 13 · prototype

```
FArchive & FBitWriterResourceKey::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0527.md#sym-526730)

<a id="sym-526733"></a>

## miro_check

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 20 · function

```
void miro_check(bool x)
```

Передаёт управление check с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает check(x)
```

<a id="sym-526734"></a>

## miro_check

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 27 · function

```
void miro_check(bool x)
```

AST · строки 27–30

```
29 Операция — (void)x
```

<a id="sym-526735"></a>

## impl::BC1BlockHasAlpha

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 62 · function

```
bool impl::BC1BlockHasAlpha(uint8 const * bytes)
```

AST · строки 62–67

```
64 Объявляет — int32 a = (int32(bytes[0]) << 0) + (int32(bytes[1]) << 8);
65 Объявляет — int32 b = (int32(bytes[2]) << 0) + (int32(bytes[3]) << 8);
66 Возвращает a <= b
```

<a id="sym-526736"></a>

## impl::Unpack565

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 84 · function

```
int impl::Unpack565(uint8 const * packed,uint8 * color)
```

AST · строки 84–102

```
87 Объявляет — int value = ((int)packed[0] << 0) + ((int)packed[1] << 8);
90 Объявляет — uint8 red = (uint8)((value >> 11) & 0x1F);
91 Объявляет — uint8 green = (uint8)((value >> 5) & 0x3F);
92 Объявляет — uint8 blue = (uint8)(value & 0x1F);
95 Записывает в color[0] значение stb__Expand5[red]
96 Записывает в color[1] значение stb__Expand6[green]
97 Записывает в color[2] значение stb__Expand5[blue]
98 Записывает в color[3] значение 255
101 Возвращает value
```

<a id="sym-526737"></a>

## impl::Codebook3

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 105 · function

```
void impl::Codebook3(uint8 (& codes)[4* 4])
```

AST · строки 105–120

```
108 Цикл — for (int i = 0; i < 3; ++i)
110   Объявляет — const int c = codes[0 + i];
111   Объявляет — const int d = codes[4 + i];
113   Записывает в codes[8 + i] значение (uint8)((1 * c + 1 * d) >> 1)
114   Записывает в codes[12 + i] значение 0
118 Записывает в codes[8 + 3] значение 255
119 Записывает в codes[12 + 3] значение 0
```

<a id="sym-526738"></a>

## impl::Codebook4

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 123 · function

```
void impl::Codebook4(uint8 (& codes)[4* 4])
```

AST · строки 123–138

```
126 Цикл — for (int i = 0; i < 3; ++i)
128   Объявляет — const int c = codes[0 + i];
129   Объявляет — const int d = codes[4 + i];
131   Записывает в codes[8 + i] значение (uint8)((2 * c + 1 * d) / 3)
132   Записывает в codes[12 + i] значение (uint8)((1 * c + 2 * d) / 3)
136 Записывает в codes[8 + 3] значение 255
137 Записывает в codes[12 + 3] значение 255
```

<a id="sym-526739"></a>

## impl::Codebook6

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 141 · function

```
void impl::Codebook6(uint8 (& codes)[8* 1])
```

AST · строки 141–157

```
144 Цикл — for (int i = 0; i < 1; ++i)
146   Объявляет — const int c = codes[0 + i];
147   Объявляет — const int d = codes[1 + i];
149   Записывает в codes[2 + i] значение (uint8)((4 * c + 1 * d) / 5)
150   Записывает в codes[3 + i] значение (uint8)((3 * c + 2 * d) / 5)
151   Записывает в codes[4 + i] значение (uint8)((2 * c + 3 * d) / 5)
152   Записывает в codes[5 + i] значение (uint8)((1 * c + 4 * d) / 5)
154   Записывает в codes[6 + i] значение (uint8)0
155   Записывает в codes[7 + i] значение (uint8)255
```

<a id="sym-526740"></a>

## impl::Codebook8

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 160 · function

```
void impl::Codebook8(uint8 (& codes)[8* 1])
```

AST · строки 160–175

```
163 Цикл — for (int i = 0; i < 1; ++i)
165   Объявляет — const int c = codes[0 + i];
166   Объявляет — const int d = codes[1 + i];
168   Записывает в codes[2 + i] значение (uint8)((6 * c + 1 * d) / 7)
169   Записывает в codes[3 + i] значение (uint8)((5 * c + 2 * d) / 7)
170   Записывает в codes[4 + i] значение (uint8)((4 * c + 3 * d) / 7)
171   Записывает в codes[5 + i] значение (uint8)((3 * c + 4 * d) / 7)
172   Записывает в codes[6 + i] значение (uint8)((2 * c + 5 * d) / 7)
173   Записывает в codes[7 + i] значение (uint8)((1 * c + 6 * d) / 7)
```

<a id="sym-526741"></a>

## impl::Codebook6

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 178 · function

```
void impl::Codebook6(uint16 (& codes)[8* 1])
```

AST · строки 178–194

```
181 Цикл — for (int i = 0; i < 1; ++i)
183   Объявляет — const int c = codes[0 + i];
184   Объявляет — const int d = codes[1 + i];
186   Записывает в codes[2 + i] значение (uint16)((4 * c + 1 * d) / 5)
187   Записывает в codes[3 + i] значение (uint16)((3 * c + 2 * d) / 5)
188   Записывает в codes[4 + i] значение (uint16)((2 * c + 3 * d) / 5)
189   Записывает в codes[5 + i] значение (uint16)((1 * c + 4 * d) / 5)
191   Записывает в codes[6 + i] значение (uint16)0
192   Записывает в codes[7 + i] значение (uint16)255
```

<a id="sym-526742"></a>

## impl::Codebook8

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 197 · function

```
void impl::Codebook8(uint16 (& codes)[8* 1])
```

AST · строки 197–212

```
200 Цикл — for (int i = 0; i < 1; ++i)
202   Объявляет — const int c = codes[0 + i];
203   Объявляет — const int d = codes[1 + i];
205   Записывает в codes[2 + i] значение (uint16)((6 * c + 1 * d) / 7)
206   Записывает в codes[3 + i] значение (uint16)((5 * c + 2 * d) / 7)
207   Записывает в codes[4 + i] значение (uint16)((4 * c + 3 * d) / 7)
208   Записывает в codes[5 + i] значение (uint16)((3 * c + 4 * d) / 7)
209   Записывает в codes[6 + i] значение (uint16)((2 * c + 5 * d) / 7)
210   Записывает в codes[7 + i] значение (uint16)((1 * c + 6 * d) / 7)
```

<a id="sym-526743"></a>

## impl::CompressAlphaBtc2u

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 215 · function

```
void impl::CompressAlphaBtc2u(uint8 const * rgba,void * block)
```

AST · строки 215–232

```
217 Объявляет — uint8* bytes = reinterpret_cast<uint8*>(block);
220 Цикл — for (int i = 0; i < 8; ++i)
223   Объявляет — float alpha1 = (float)rgba[8 * i + 3] * (15.0f / 255.0f);
224   Объявляет — float alpha2 = (float)rgba[8 * i + 7] * (15.0f / 255.0f);
226   Объявляет — int quant1 = (int)(alpha1 + 0.5f);
227   Объявляет — int quant2 = (int)(alpha2 + 0.5f);
230   Записывает в bytes[i] значение (uint8)((quant1 << 0) + (quant2 << 4))
```

<a id="sym-526744"></a>

## impl::bcdec::bcdec_bc1

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 274 · prototype

```
BCDECDEF void impl::bcdec::bcdec_bc1(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

[Разбор связанной реализации](symbols-0527.md#sym-526758)

<a id="sym-526745"></a>

## impl::bcdec::bcdec_bc2

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 275 · prototype

```
BCDECDEF void impl::bcdec::bcdec_bc2(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

[Разбор связанной реализации](symbols-0527.md#sym-526759)

<a id="sym-526746"></a>

## impl::bcdec::bcdec_bc3

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 276 · prototype

```
BCDECDEF void impl::bcdec::bcdec_bc3(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

[Разбор связанной реализации](symbols-0527.md#sym-526760)

<a id="sym-526747"></a>

## impl::bcdec::bcdec_bc4

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 277 · prototype

```
BCDECDEF void impl::bcdec::bcdec_bc4(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

[Разбор связанной реализации](symbols-0527.md#sym-526761)

<a id="sym-526748"></a>

## impl::bcdec::bcdec_bc5

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 278 · prototype

```
BCDECDEF void impl::bcdec::bcdec_bc5(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

[Разбор связанной реализации](symbols-0527.md#sym-526762)

<a id="sym-526749"></a>

## impl::bcdec::bcdec_bc6h_float

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 279 · prototype

```
BCDECDEF void impl::bcdec::bcdec_bc6h_float(const void * compressedBlock,void * decompressedBlock,int destinationPitch,int isSigned)
```

[Разбор связанной реализации](symbols-0527.md#sym-526770)

<a id="sym-526750"></a>

## impl::bcdec::bcdec_bc6h_half

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 280 · prototype

```
BCDECDEF void impl::bcdec::bcdec_bc6h_half(const void * compressedBlock,void * decompressedBlock,int destinationPitch,int isSigned)
```

[Разбор связанной реализации](symbols-0527.md#sym-526769)

<a id="sym-526751"></a>

## impl::bcdec::bcdec_bc7

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 281 · prototype

```
BCDECDEF void impl::bcdec::bcdec_bc7(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

[Разбор связанной реализации](symbols-0527.md#sym-526772)

<a id="sym-526752"></a>

## impl::bcdec::bcdec__color_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 286 · function

```
void impl::bcdec::bcdec__color_block(const void * compressedBlock,void * decompressedBlock,int destinationPitch,int onlyOpaqueMode)
```

AST · строки 286–345

```
287 Объявляет — unsigned short c0, c1;
288 Объявляет — unsigned int refColors[4];
289 Объявляет — unsigned char* dstColors;
290 Объявляет — unsigned int colorIndices;
291 Объявляет — int i, j, idx;
292 Объявляет — unsigned int r0, g0, b0, r1, g1, b1, r, g, b;
294 Записывает в c0 значение ((unsigned short*)compressedBlock)[0]
295 Записывает в c1 значение ((unsigned short*)compressedBlock)[1]
298 Записывает в r0 значение (((c0 >> 11) & 0x1F) * 527 + 23) >> 6
299 Записывает в g0 значение (((c0 >> 5) & 0x3F) * 259 + 33) >> 6
300 Записывает в b0 значение ((c0 & 0x1F) * 527 + 23) >> 6
301 Записывает в refColors[0] значение 0xFF000000 | (b0 << 16) | (g0 << 8) | r0
303 Записывает в r1 значение (((c1 >> 11) & 0x1F) * 527 + 23) >> 6
304 Записывает в g1 значение (((c1 >> 5) & 0x3F) * 259 + 33) >> 6
305 Записывает в b1 значение ((c1 & 0x1F) * 527 + 23) >> 6
306 Записывает в refColors[1] значение 0xFF000000 | (b1 << 16) | (g1 << 8) | r1
308 Если (c0 > c1 || onlyOpaqueMode)
311   Записывает в r значение (2 * r0 + r1 + 1) / 3
312   Записывает в g значение (2 * g0 + g1 + 1) / 3
313   Записывает в b значение (2 * b0 + b1 + 1) / 3
314   Записывает в refColors[2] значение 0xFF000000 | (b << 16) | (g << 8) | r
316   Записывает в r значение (r0 + 2 * r1 + 1) / 3
317   Записывает в g значение (g0 + 2 * g1 + 1) / 3
318   Записывает в b значение (b0 + 2 * b1 + 1) / 3
319   Записывает в refColors[3] значение 0xFF000000 | (b << 16) | (g << 8) | r
321 Иначе
324   Записывает в r значение (r0 + r1 + 1) >> 1
325   Записывает в g значение (g0 + g1 + 1) >> 1
326   Записывает в b значение (b0 + b1 + 1) >> 1
327   Записывает в refColors[2] значение 0xFF000000 | (b << 16) | (g << 8) | r
329   Записывает в refColors[3] значение 0x00000000
332 Записывает в colorIndices значение ((unsigned int*)compressedBlock)[1]
335 Записывает в dstColors значение (unsigned char*)decompressedBlock
336 Цикл — for (i = 0; i < 4; ++i)
337   Цикл — for (j = 0; j < 4; ++j)
338     Записывает в idx значение colorIndices & 0x03
339     Записывает в ((unsigned int*)dstColors)[j] значение refColors[idx]
340     Обновляет colorIndices операцией >>= с 2
343   Обновляет dstColors операцией += с destinationPitch
```

<a id="sym-526753"></a>

## impl::bcdec::bcdec__sharp_alpha_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 347 · function

```
void impl::bcdec::bcdec__sharp_alpha_block(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

AST · строки 347–362

```
348 Объявляет — unsigned short* alpha;
349 Объявляет — unsigned char* decompressed;
350 Объявляет — int i, j;
352 Записывает в alpha значение (unsigned short*)compressedBlock
353 Записывает в decompressed значение (unsigned char*)decompressedBlock
355 Цикл — for (i = 0; i < 4; ++i)
356   Цикл — for (j = 0; j < 4; ++j)
357     Записывает в decompressed[j * 4] значение ((alpha[i] >> (4 * j)) & 0x0F) * 17
360   Обновляет decompressed операцией += с destinationPitch
```

<a id="sym-526754"></a>

## impl::bcdec::bcdec__smooth_alpha_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 364 · function

```
void impl::bcdec::bcdec__smooth_alpha_block(const void * compressedBlock,void * decompressedBlock,int destinationPitch,int pixelSize)
```

AST · строки 364–404

```
365 Объявляет — unsigned char* decompressed;
366 Объявляет — unsigned char alpha[8];
367 Объявляет — int i, j;
368 Объявляет — unsigned long long block, indices;
370 Записывает в block значение *(unsigned long long*)compressedBlock
371 Записывает в decompressed значение (unsigned char*)decompressedBlock
373 Записывает в alpha[0] значение block & 0xFF
374 Записывает в alpha[1] значение (block >> 8) & 0xFF
376 Если (alpha[0] > alpha[1])
378   Записывает в alpha[2] значение (6 * alpha[0] + alpha[1] + 1) / 7
379   Записывает в alpha[3] значение (5 * alpha[0] + 2 * alpha[1] + 1) / 7
380   Записывает в alpha[4] значение (4 * alpha[0] + 3 * alpha[1] + 1) / 7
381   Записывает в alpha[5] значение (3 * alpha[0] + 4 * alpha[1] + 1) / 7
382   Записывает в alpha[6] значение (2 * alpha[0] + 5 * alpha[1] + 1) / 7
383   Записывает в alpha[7] значение (alpha[0] + 6 * alpha[1] + 1) / 7
385 Иначе
387   Записывает в alpha[2] значение (4 * alpha[0] + alpha[1] + 1) / 5
388   Записывает в alpha[3] значение (3 * alpha[0] + 2 * alpha[1] + 1) / 5
389   Записывает в alpha[4] значение (2 * alpha[0] + 3 * alpha[1] + 1) / 5
390   Записывает в alpha[5] значение (alpha[0] + 4 * alpha[1] + 1) / 5
391   Записывает в alpha[6] значение 0x00
392   Записывает в alpha[7] значение 0xFF
395 Записывает в indices значение block >> 16
396 Цикл — for (i = 0; i < 4; ++i)
397   Цикл — for (j = 0; j < 4; ++j)
398     Записывает в decompressed[j * pixelSize] значение alpha[indices & 0x07]
399     Обновляет indices операцией >>= с 3
402   Обновляет decompressed операцией += с destinationPitch
```

<a id="sym-526755"></a>

## impl::bcdec::bcdec__bitstream_read_bits

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 411 · function

```
int impl::bcdec::bcdec__bitstream_read_bits(bcdec__bitstream_t * bstream,int numBits)
```

AST · строки 411–422

```
412 Объявляет — unsigned int mask = (1 << numBits) - 1;
414 Объявляет — unsigned int bits = (bstream->low & mask);
416 Обновляет bstream->low операцией >>= с numBits
418 Обновляет bstream->low операцией |= с (bstream->high & mask) << (sizeof(bstream->high) * 8 - numBits)
419 Обновляет bstream->high операцией >>= с numBits
421 Возвращает bits
```

<a id="sym-526756"></a>

## impl::bcdec::bcdec__bitstream_read_bit

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 424 · function

```
int impl::bcdec::bcdec__bitstream_read_bit(bcdec__bitstream_t * bstream)
```

Возвращает результат bcdec__bitstream_read_bits с аргументами bstream, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–426

```
425 Возвращает bcdec__bitstream_read_bits(bstream, 1)
```

<a id="sym-526757"></a>

## impl::bcdec::bcdec__bitstream_read_bits_r

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 430 · function

```
int impl::bcdec::bcdec__bitstream_read_bits_r(bcdec__bitstream_t * bstream,int numBits)
```

AST · строки 430–440

```
431 Объявляет — int bits = bcdec__bitstream_read_bits(bstream, numBits);
433 Объявляет — int result = 0;
434 Цикл с условием — while (numBits--)
435   Обновляет result операцией <<= с 1
436   Обновляет result операцией |= с (bits & 1)
437   Обновляет bits операцией >>= с 1
439 Возвращает result
```

<a id="sym-526758"></a>

## impl::bcdec::bcdec_bc1

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 444 · function

```
BCDECDEF void impl::bcdec::bcdec_bc1(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

Передаёт управление bcdec__color_block с аргументами compressedBlock, decompressedBlock, destinationPitch, 0. Сам вызов записан как отдельная инструкция.

AST · строки 444–446

```
445 Вызывает bcdec__color_block(compressedBlock, decompressedBlock, destinationPitch, 0)
```

<a id="sym-526759"></a>

## impl::bcdec::bcdec_bc2

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 448 · function

```
BCDECDEF void impl::bcdec::bcdec_bc2(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

AST · строки 448–451

```
449 Вызывает bcdec__color_block(((char*)compressedBlock) + 8, decompressedBlock, destinationPitch, 1)
450 Вызывает bcdec__sharp_alpha_block(compressedBlock, ((char*)decompressedBlock) + 3, destinationPitch)
```

<a id="sym-526760"></a>

## impl::bcdec::bcdec_bc3

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 453 · function

```
BCDECDEF void impl::bcdec::bcdec_bc3(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

AST · строки 453–456

```
454 Вызывает bcdec__color_block(((char*)compressedBlock) + 8, decompressedBlock, destinationPitch, 1)
455 Вызывает bcdec__smooth_alpha_block(compressedBlock, ((char*)decompressedBlock) + 3, destinationPitch, 4)
```

<a id="sym-526761"></a>

## impl::bcdec::bcdec_bc4

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 458 · function

```
BCDECDEF void impl::bcdec::bcdec_bc4(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

Передаёт управление bcdec__smooth_alpha_block с аргументами compressedBlock, decompressedBlock, destinationPitch, 1. Сам вызов записан как отдельная инструкция.

AST · строки 458–460

```
459 Вызывает bcdec__smooth_alpha_block(compressedBlock, decompressedBlock, destinationPitch, 1)
```

<a id="sym-526762"></a>

## impl::bcdec::bcdec_bc5

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 462 · function

```
BCDECDEF void impl::bcdec::bcdec_bc5(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

AST · строки 462–465

```
463 Вызывает bcdec__smooth_alpha_block(compressedBlock, decompressedBlock, destinationPitch, 2)
464 Вызывает bcdec__smooth_alpha_block(((char*)compressedBlock) + 8, ((char*)decompressedBlock) + 1, destinationPitch, 2)
```

<a id="sym-526763"></a>

## impl::bcdec::bcdec__extend_sign

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 468 · function

```
int impl::bcdec::bcdec__extend_sign(int val,int bits)
```

AST · строки 468–470

```
469 Возвращает (val << (32 - bits)) >> (32 - bits)
```

<a id="sym-526764"></a>

## impl::bcdec::bcdec__transform_inverse

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 472 · function

```
int impl::bcdec::bcdec__transform_inverse(int val,int a0,int bits,int isSigned)
```

AST · строки 472–480

```
475 Записывает в val значение (val + a0) & ((1 << bits) - 1)
476 Если (isSigned)
477   Записывает в val значение bcdec__extend_sign(val, bits)
479 Возвращает val
```

<a id="sym-526765"></a>

## impl::bcdec::bcdec__unquantize

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 483 · function

```
int impl::bcdec::bcdec__unquantize(int val,int bits,int isSigned)
```

AST · строки 483–526

```
484 Объявляет — int unq, s = 0;
486 Если (!isSigned)
487   Если (bits >= 15)
488     Записывает в unq значение val
490   Иначе
490     Если (!val)
491       Записывает в unq значение 0
493     Иначе
493       Если (val == ((1 << bits) - 1))
494         Записывает в unq значение 0xFFFF
496       Иначе
497         Записывает в unq значение ((val << 16) + 0x8000) >> bits
500 Иначе
501   Если (bits >= 16)
502     Записывает в unq значение val
504   Иначе
505     Если (val < 0)
506       Записывает в s значение 1
507       Записывает в val значение -val
510     Если (val == 0)
511       Записывает в unq значение 0
513     Иначе
513       Если (val >= ((1 << (bits - 1)) - 1))
514         Записывает в unq значение 0x7FFF
516       Иначе
517         Записывает в unq значение ((val << 15) + 0x4000) >> (bits - 1)
520     Если (s)
521       Записывает в unq значение -unq
525 Возвращает unq
```

<a id="sym-526766"></a>

## impl::bcdec::bcdec__interpolate

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 528 · function

```
int impl::bcdec::bcdec__interpolate(int a,int b,int * weights,int index)
```

AST · строки 528–530

```
529 Возвращает (a * (64 - weights[index]) + b * weights[index] + 32) >> 6
```

<a id="sym-526767"></a>

## impl::bcdec::bcdec__finish_unquantize

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 532 · function

```
unsigned short impl::bcdec::bcdec__finish_unquantize(int val,int isSigned)
```

AST · строки 532–547

```
533 Объявляет — int s;
535 Если (!isSigned)
536   Возвращает (unsigned short)((val * 31) >> 6)
538 Иначе
539   Записывает в val значение (val < 0) ? -(((-val) * 31) >> 5) : (val * 31) >> 5
540   Записывает в s значение 0
541   Если (val < 0)
542     Записывает в s значение 0x8000
543     Записывает в val значение -val
545   Возвращает (unsigned short)(s | val)
```

<a id="sym-526768"></a>

## impl::bcdec::bcdec__half_to_float_quick

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 550 · function

```
float impl::bcdec::bcdec__half_to_float_quick(unsigned short half)
```

AST · строки 550–576

```
551 Операция — typedef union { unsigned int u; float f; } FP32;
556 Объявляет — static const FP32 magic = { 113 << 23 };
557 Объявляет — static const unsigned int shifted_exp = 0x7c00 << 13;
558 Объявляет — FP32 o;
559 Объявляет — unsigned int exp;
561 Записывает в o.u значение (half & 0x7fff) << 13
562 Записывает в exp значение shifted_exp & o.u
563 Обновляет o.u операцией += с (127 - 15) << 23
566 Если (exp == shifted_exp)
567   Обновляет o.u операцией += с (128 - 16) << 23
569 Иначе
569   Если (exp == 0)
570     Обновляет o.u операцией += с 1 << 23
571     Обновляет o.f операцией -= с magic.f
574 Обновляет o.u операцией |= с (half & 0x8000) << 16
575 Возвращает o.f
```

<a id="sym-526769"></a>

## impl::bcdec::bcdec_bc6h_half

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 578 · function

```
BCDECDEF void impl::bcdec::bcdec_bc6h_half(const void * compressedBlock,void * decompressedBlock,int destinationPitch,int isSigned)
```

AST · строки 578–1087

```
579 Объявляет — static char actual_bits_count[4][14] = { { 10, 7, 11, 11, 11, 9, 8, 8, 8, 6, 10, 11, 12, 16 }, /* W */ { 5, 6, 5, 4, 4, 5, 6, 5, 5, 6, 10, 9, 8, 4 }, /* dR */ { 5, 6, 4, 5, 4, 5, 5, 6, 5, 6, 10, 9, 8, 4 }, /* dG */ { 5, 6, 4, 4, 5, 5, 5, 5, 6, 6, 10, 9, 8, 4 } /* dB */ };
589 Объявляет — static unsigned char partition_sets[32][4][4] = { { {128, 0, 1, 1}, {0, 0, 1, 1}, { 0, 0, 1, 1}, {0, 0, 1, 129} }, /* 0 */ { {128, 0, 0, 1}, {0, 0, 0, 1}, { 0, 0, 0, 1}, {0, 0, 0, 129} }, /* 1 */ { {128, 1, 1, 1}, {0, 1, 1, 1}, { 0, 1, 1, 1}, {0, 1, 1, 129} }, /* 2 */ { {128, 0, 0, 1}, {0, 0, 1, 1}, { 0, 0, 1, 1}, {0, 1, 1, 129} }, /* 3 */ { {128, 0, 0, 0}, {0, 0, 0, 1}, { 0, 0, 0, 1}, {0, 0, 1, 129} }, /* 4 */ { {128, 0, 1, 1}, {0, 1, 1, 1}, { 0, 1, 1, 1}, {1, 1, 1, 129} }, /* 5 */ { {128, 0, 0, 1}, {0, 0, 1, 1}, { 0, 1, 1, 1}, {1, 1, 1, 129} }, /* 6 */ { {128, 0, 0, 0}, {0, 0, 0, 1}, { 0, 0, 1, 1}, {0, 1, 1, 129} }, /* 7 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 0, 0, 0, 1}, {0, 0, 1, 129} }, /* 8 */ { {128, 0, 1, 1}, {0, 1, 1, 1}, { 1, 1, 1, 1}, {1, 1, 1, 129} }, /* 9 */ { {128, 0, 0, 0}, {0, 0, 0, 1}, { 0, 1, 1, 1}, {1, 1, 1, 129} }, /* 10 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 0, 0, 0, 1}, {0, 1, 1, 129} }, /* 11 */ { {128, 0, 0, 1}, {0, 1, 1, 1}, { 1, 1, 1, 1}, {1, 1, 1, 129} }, /* 12 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 1, 1, 1, 1}, {1, 1, 1, 129} }, /* 13 */ { {128, 0, 0, 0}, {1, 1, 1, 1}, { 1, 1, 1, 1}, {1, 1, 1, 129} }, /* 14 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 0, 0, 0, 0}, {1, 1, 1, 129} }, /* 15 */ { {128, 0, 0, 0}, {1, 0, 0, 0}, { 1, 1, 1, 0}, {1, 1, 1, 129} }, /* 16 */ { {128, 1, 129, 1}, {0, 0, 0, 1}, { 0, 0, 0, 0}, {0, 0, 0, 0} }, /* 17 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, {129, 0, 0, 0}, {1, 1, 1, 0} }, /* 18 */ { {128, 1, 129, 1}, {0, 0, 1, 1}, { 0, 0, 0, 1}, {0, 0, 0, 0} }, /* 19 */ { {128, 0, 129, 1}, {0, 0, 0, 1}, { 0, 0, 0, 0}, {0, 0, 0, 0} }, /* 20 */ { {128, 0, 0, 0}, {1, 0, 0, 0}, {129, 1, 0, 0}, {1, 1, 1, 0} }, /* 21 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, {129, 0, 0, 0}, {1, 1, 0, 0} }, /* 22 */ { {128, 1, 1, 1}, {0, 0, 1, 1}, { 0, 0, 1, 1}, {0, 0, 0, 129} }, /* 23 */ { {128, 0, 129, 1}, {0, 0, 0, 1}, { 0, 0, 0, 1}, {0, 0, 0, 0} }, /* 24 */ { {128, 0, 0, 0}, {1, 0, 0, 0}, {129, 0, 0, 0}, {1, 1, 0, 0} }, /* 25 */ { {128, 1, 129, 0}, {0, 1, 1, 0}, { 0, 1, 1, 0}, {0, 1, 1, 0} }, /* 26 */ { {128, 0, 129, 1}, {0, 1, 1, 0}, { 0, 1, 1, 0}, {1, 1, 0, 0} }, /* 27 */ { {128, 0, 0, 1}, {0, 1, 1, 1}, {129, 1, 1, 0}, {1, 0, 0, 0} }, /* 28 */ { {128, 0, 0, 0}, {1, 1, 1, 1}, {129, 1, 1, 1}, {0, 0, 0, 0} }, /* 29 */ { {128, 1, 129, 1}, {0, 0, 0, 1}, { 1, 0, 0, 0}, {1, 1, 1, 0} }, /* 30 */ { {128, 0, 129, 1}, {1, 0, 0, 1}, { 1, 0, 0, 1}, {1, 1, 0, 0} } /* 31 */ };
624 Объявляет — static int aWeight3[8] = { 0, 9, 18, 27, 37, 46, 55, 64 };
625 Объявляет — static int aWeight4[16] = { 0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64 };
627 Объявляет — bcdec__bitstream_t bstream;
628 Объявляет — int mode, partition, numPartitions, i, j, partitionSet, indexBits, index;
629 Объявляет — int r[4], g[4], b[4];
630 Объявляет — int epR[2], epG[2], epB[2];
631 Объявляет — unsigned short* decompressed;
633 Записывает в decompressed значение (unsigned short*)decompressedBlock
635 Записывает в bstream.low значение ((unsigned long long*)compressedBlock)[0]
636 Записывает в bstream.high значение ((unsigned long long*)compressedBlock)[1]
638 Записывает в r[0] значение r[1] = r[2] = r[3] = 0
639 Записывает в g[0] значение g[1] = g[2] = g[3] = 0
640 Записывает в b[0] значение b[1] = b[2] = b[3] = 0
642 Записывает в mode значение bcdec__bitstream_read_bits(&bstream, 2)
643 Если (mode > 1)
644   Обновляет mode операцией |= с (bcdec__bitstream_read_bits(&bstream, 3) << 2)
647 Выбор ветви — switch (mode)
649   Ветка 0b00
653     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
654     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
655     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
656     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
657     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
658     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
659     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
660     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
661     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
662     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
663     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
664     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
665     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
666     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
667     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
668     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
669     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
670     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
671     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
672     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
673     Записывает в mode значение 0
674     Выходит из ближайшего цикла или switch — break;
677   Ветка 0b01
681     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
682     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
683     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
684     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 7)
685     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
686     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
687     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
688     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 7)
689     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
690     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
691     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
692     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 7)
693     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
694     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
695     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
696     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
697     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
698     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
699     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
700     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
701     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
702     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
703     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
704     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
705     Записывает в mode значение 1
706     Выходит из ближайшего цикла или switch — break;
709   Ветка 0b00010
713     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
714     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
715     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
716     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
717     Обновляет r[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
718     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
719     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
720     Обновляет g[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
721     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
722     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
723     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
724     Обновляет b[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
725     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
726     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
727     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
728     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
729     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
730     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
731     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
732     Записывает в mode значение 2
733     Выходит из ближайшего цикла или switch — break;
736   Ветка 0b00110
740     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
741     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
742     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
743     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
744     Обновляет r[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
745     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
746     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
747     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
748     Обновляет g[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
749     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
750     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
751     Обновляет b[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
752     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
753     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
754     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
755     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
756     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
757     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
758     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
759     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
760     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
761     Записывает в mode значение 3
762     Выходит из ближайшего цикла или switch — break;
765   Ветка 0b01010
769     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
770     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
771     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
772     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
773     Обновляет r[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
774     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
775     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
776     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
777     Обновляет g[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
778     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
779     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
780     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
781     Обновляет b[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
782     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
783     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
784     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
785     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
786     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
787     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
788     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
789     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
790     Записывает в mode значение 4
791     Выходит из ближайшего цикла или switch — break;
794   Ветка 0b01110
798     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 9)
799     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
800     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 9)
801     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
802     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 9)
803     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
804     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
805     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
806     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
807     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
808     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
809     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
810     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
811     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
812     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
813     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
814     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
815     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
816     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
817     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
818     Записывает в mode значение 5
819     Выходит из ближайшего цикла или switch — break;
822   Ветка 0b10010
826     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
827     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
828     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
829     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
830     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
831     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
832     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
833     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
834     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
835     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
836     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
837     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
838     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
839     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
840     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
841     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
842     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
843     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
844     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
845     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
846     Записывает в mode значение 6
847     Выходит из ближайшего цикла или switch — break;
850   Ветка 0b10110
854     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
855     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
856     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
857     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
858     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
859     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
860     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
861     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
862     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
863     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
864     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
865     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
866     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
867     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
868     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
869     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
870     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
871     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
872     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
873     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
874     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
875     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
876     Записывает в mode значение 7
877     Выходит из ближайшего цикла или switch — break;
880   Ветка 0b11010
884     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
885     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
886     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
887     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
888     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
889     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
890     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
891     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
892     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
893     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
894     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
895     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
896     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
897     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
898     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
899     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
900     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
901     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
902     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
903     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 5)
904     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
905     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
906     Записывает в mode значение 8
907     Выходит из ближайшего цикла или switch — break;
910   Ветка 0b11110
914     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
915     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
916     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream)
917     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 1
918     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
919     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
920     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
921     Обновляет b[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
922     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 2
923     Обновляет g[2] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
924     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
925     Обновляет g[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
926     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 3
927     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 5
928     Обновляет b[3] операцией |= с bcdec__bitstream_read_bit(&bstream) << 4
929     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
930     Обновляет g[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
931     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
932     Обновляет g[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
933     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
934     Обновляет b[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
935     Обновляет r[2] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
936     Обновляет r[3] операцией |= с bcdec__bitstream_read_bits(&bstream, 6)
937     Записывает в partition значение bcdec__bitstream_read_bits(&bstream, 5)
938     Записывает в mode значение 9
939     Выходит из ближайшего цикла или switch — break;
942   Ветка 0b00011
946     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
947     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
948     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
949     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
950     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
951     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
952     Записывает в mode значение 10
953     Выходит из ближайшего цикла или switch — break;
956   Ветка 0b00111
960     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
961     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
962     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
963     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 9)
964     Обновляет r[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
965     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 9)
966     Обновляет g[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
967     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 9)
968     Обновляет b[0] операцией |= с bcdec__bitstream_read_bit(&bstream) << 10
969     Записывает в mode значение 11
970     Выходит из ближайшего цикла или switch — break;
973   Ветка 0b01011
977     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
978     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
979     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
980     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
981     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits_r(&bstream, 2) << 10
982     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
983     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits_r(&bstream, 2) << 10
984     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 8)
985     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits_r(&bstream, 2) << 10
986     Записывает в mode значение 12
987     Выходит из ближайшего цикла или switch — break;
990   Ветка 0b01111
994     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
995     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
996     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits(&bstream, 10)
997     Обновляет r[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
998     Обновляет r[0] операцией |= с bcdec__bitstream_read_bits_r(&bstream, 6) << 10
999     Обновляет g[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
1000     Обновляет g[0] операцией |= с bcdec__bitstream_read_bits_r(&bstream, 6) << 10
1001     Обновляет b[1] операцией |= с bcdec__bitstream_read_bits(&bstream, 4)
1002     Обновляет b[0] операцией |= с bcdec__bitstream_read_bits_r(&bstream, 6) << 10
1003     Записывает в mode значение 13
1004     Выходит из ближайшего цикла или switch — break;
1006   Ветка default
1011     Цикл — for (i = 0; i < 4; ++i)
1012       Цикл — for (j = 0; j < 4; ++j)
1013         Записывает в decompressed[j * 3 + 0] значение 0
1014         Записывает в decompressed[j * 3 + 1] значение 0
1015         Записывает в decompressed[j * 3 + 2] значение 0
1017       Обновляет decompressed операцией += с destinationPitch
1020     Завершает вызов без значения
1024 Если (mode >= 10)
1025   Записывает в partition значение 0
1026   Записывает в numPartitions значение 0
1028 Иначе
1029   Записывает в numPartitions значение 1
1032 Если (isSigned)
1033   Записывает в r[0] значение bcdec__extend_sign(r[0], actual_bits_count[0][mode])
1034   Записывает в g[0] значение bcdec__extend_sign(g[0], actual_bits_count[0][mode])
1035   Записывает в b[0] значение bcdec__extend_sign(b[0], actual_bits_count[0][mode])
1040 Если ((mode != 9 && mode != 10) || isSigned)
1041   Цикл — for (i = 1; i < (numPartitions + 1) * 2; ++i)
1042     Записывает в r[i] значение bcdec__extend_sign(r[i], actual_bits_count[1][mode])
1043     Записывает в g[i] значение bcdec__extend_sign(g[i], actual_bits_count[2][mode])
1044     Записывает в b[i] значение bcdec__extend_sign(b[i], actual_bits_count[3][mode])
1048 Если (mode != 9 && mode != 10)
1049   Цикл — for (i = 1; i < (numPartitions + 1) * 2; ++i)
1050     Записывает в r[i] значение bcdec__transform_inverse(r[i], r[0], actual_bits_count[0][mode], isSigned)
1051     Записывает в g[i] значение bcdec__transform_inverse(g[i], g[0], actual_bits_count[0][mode], isSigned)
1052     Записывает в b[i] значение bcdec__transform_inverse(b[i], b[0], actual_bits_count[0][mode], isSigned)
1056 Цикл — for (i = 0; i < 4; ++i)
1057   Цикл — for (j = 0; j < 4; ++j)
1058     Записывает в partitionSet значение (mode >= 10) ? ((i | j) ? 0 : 128) : partition_sets[partition][i][j]
1060     Записывает в indexBits значение (mode >= 10) ? 4 : 3
1063     Если (partitionSet & 0x80)
1064       Операция — indexBits--
1066     Обновляет partitionSet операцией &= с 0x01
1068     Записывает в index значение bcdec__bitstream_read_bits(&bstream, indexBits)
1070     Записывает в epR[0] значение bcdec__unquantize(r[partitionSet * 2 + 0], actual_bits_count[0][mode], isSigned)
1071     Записывает в epG[0] значение bcdec__unquantize(g[partitionSet * 2 + 0], actual_bits_count[0][mode], isSigned)
1072     Записывает в epB[0] значение bcdec__unquantize(b[partitionSet * 2 + 0], actual_bits_count[0][mode], isSigned)
1073     Записывает в epR[1] значение bcdec__unquantize(r[partitionSet * 2 + 1], actual_bits_count[0][mode], isSigned)
1074     Записывает в epG[1] значение bcdec__unquantize(g[partitionSet * 2 + 1], actual_bits_count[0][mode], isSigned)
1075     Записывает в epB[1] значение bcdec__unquantize(b[partitionSet * 2 + 1], actual_bits_count[0][mode], isSigned)
1077     Записывает в decompressed[j * 3 + 0] значение bcdec__finish_unquantize( bcdec__interpolate(epR[0], epR[1], (mode >= 10) ? aWeight4 : aWeight3, index), isSigned)
1079     Записывает в decompressed[j * 3 + 1] значение bcdec__finish_unquantize( bcdec__interpolate(epG[0], epG[1], (mode >= 10) ? aWeight4 : aWeight3, index), isSigned)
1081     Записывает в decompressed[j * 3 + 2] значение bcdec__finish_unquantize( bcdec__interpolate(epB[0], epB[1], (mode >= 10) ? aWeight4 : aWeight3, index), isSigned)
1085   Обновляет decompressed операцией += с destinationPitch
```

<a id="sym-526770"></a>

## impl::bcdec::bcdec_bc6h_float

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1089 · function

```
BCDECDEF void impl::bcdec::bcdec_bc6h_float(const void * compressedBlock,void * decompressedBlock,int destinationPitch,int isSigned)
```

AST · строки 1089–1106

```
1090 Объявляет — unsigned short block[16 * 3];
1091 Объявляет — float* decompressed;
1092 Объявляет — const unsigned short* b;
1093 Объявляет — int i, j;
1095 Вызывает bcdec_bc6h_half(compressedBlock, block, 4 * 3, isSigned)
1096 Записывает в b значение block
1097 Записывает в decompressed значение (float*)decompressedBlock
1098 Цикл — for (i = 0; i < 4; ++i)
1099   Цикл — for (j = 0; j < 4; ++j)
1100     Записывает в decompressed[j * 3 + 0] значение bcdec__half_to_float_quick(*b++)
1101     Записывает в decompressed[j * 3 + 1] значение bcdec__half_to_float_quick(*b++)
1102     Записывает в decompressed[j * 3 + 2] значение bcdec__half_to_float_quick(*b++)
1104   Обновляет decompressed операцией += с destinationPitch
```

<a id="sym-526771"></a>

## impl::bcdec::bcdec__swap_values

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1108 · function

```
void impl::bcdec::bcdec__swap_values(int * a,int * b)
```

AST · строки 1108–1110

```
1109 Операция — a[0] ^= b[0], b[0] ^= a[0], a[0] ^= b[0]
```

<a id="sym-526772"></a>

## impl::bcdec::bcdec_bc7

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1112 · function

```
BCDECDEF void impl::bcdec::bcdec_bc7(const void * compressedBlock,void * decompressedBlock,int destinationPitch)
```

AST · строки 1112–1466

```
1113 Объявляет — static char actual_bits_count[2][8] = { { 4, 6, 5, 7, 5, 7, 7, 5 }, /* RGBA */ { 0, 0, 0, 0, 6, 8, 7, 5 }, /* Alpha */ };
1121 Объявляет — static unsigned char partition_sets[2][64][4][4] = { { /* Partition table for 2-subset BPTC */ { {128, 0, 1, 1}, {0, 0, 1, 1}, { 0, 0, 1, 1}, {0, 0, 1, 129} }, /* 0 */ { {128, 0, 0, 1}, {0, 0, 0, 1}, { 0, 0, 0, 1}, {0, 0, 0, 129} }, /* 1 */ { {128, 1, 1, 1}, {0, 1, 1, 1}, { 0, 1, 1, 1}, {0, 1, 1, 129} }, /* 2 */ { {128, 0, 0, 1}, {0, 0, 1, 1}, { 0, 0, 1, 1}, {0, 1, 1, 129} }, /* 3 */ { {128, 0, 0, 0}, {0, 0, 0, 1}, { 0, 0, 0, 1}, {0, 0, 1, 129} }, /* 4 */ { {128, 0, 1, 1}, {0, 1, 1, 1}, { 0, 1, 1, 1}, {1, 1, 1, 129} }, /* 5 */ { {128, 0, 0, 1}, {0, 0, 1, 1}, { 0, 1, 1, 1}, {1, 1, 1, 129} }, /* 6 */ { {128, 0, 0, 0}, {0, 0, 0, 1}, { 0, 0, 1, 1}, {0, 1, 1, 129} }, /* 7 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 0, 0, 0, 1}, {0, 0, 1, 129} }, /* 8 */ { {128, 0, 1, 1}, {0, 1, 1, 1}, { 1, 1, 1, 1}, {1, 1, 1, 129} }, /* 9 */ { {128, 0, 0, 0}, {0, 0, 0, 1}, { 0, 1, 1, 1}, {1, 1, 1, 129} }, /* 10 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 0, 0, 0, 1}, {0, 1, 1, 129} }, /* 11 */ { {128, 0, 0, 1}, {0, 1, 1, 1}, { 1, 1, 1, 1}, {1, 1, 1, 129} }, /* 12 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 1, 1, 1, 1}, {1, 1, 1, 129} }, /* 13 */ { {128, 0, 0, 0}, {1, 1, 1, 1}, { 1, 1, 1, 1}, {1, 1, 1, 129} }, /* 14 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 0, 0, 0, 0}, {1, 1, 1, 129} }, /* 15 */ { {128, 0, 0, 0}, {1, 0, 0, 0}, { 1, 1, 1, 0}, {1, 1, 1, 129} }, /* 16 */ { {128, 1, 129, 1}, {0, 0, 0, 1}, { 0, 0, 0, 0}, {0, 0, 0, 0} }, /* 17 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, {129, 0, 0, 0}, {1, 1, 1, 0} }, /* 18 */ { {128, 1, 129, 1}, {0, 0, 1, 1}, { 0, 0, 0, 1}, {0, 0, 0, 0} }, /* 19 */ { {128, 0, 129, 1}, {0, 0, 0, 1}, { 0, 0, 0, 0}, {0, 0, 0, 0} }, /* 20 */ { {128, 0, 0, 0}, {1, 0, 0, 0}, {129, 1, 0, 0}, {1, 1, 1, 0} }, /* 21 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, {129, 0, 0, 0}, {1, 1, 0, 0} }, /* 22 */ { {128, 1, 1, 1}, {0, 0, 1, 1}, { 0, 0, 1, 1}, {0, 0, 0, 129} }, /* 23 */ { {128, 0, 129, 1}, {0, 0, 0, 1}, { 0, 0, 0, 1}, {0, 0, 0, 0} }, /* 24 */ { {128, 0, 0, 0}, {1, 0, 0, 0}, {129, 0, 0, 0}, {1, 1, 0, 0} }, /* 25 */ { {128, 1, 129, 0}, {0, 1, 1, 0}, { 0, 1, 1, 0}, {0, 1, 1, 0} }, /* 26 */ { {128, 0, 129, 1}, {0, 1, 1, 0}, { 0, 1, 1, 0}, {1, 1, 0, 0} }, /* 27 */ { {128, 0, 0, 1}, {0, 1, 1, 1}, {129, 1, 1, 0}, {1, 0, 0, 0} }, /* 28 */ { {128, 0, 0, 0}, {1, 1, 1, 1}, {129, 1, 1, 1}, {0, 0, 0, 0} }, /* 29 */ { {128, 1, 129, 1}, {0, 0, 0, 1}, { 1, 0, 0, 0}, {1, 1, 1, 0} }, /* 30 */ { {128, 0, 129, 1}, {1, 0, 0, 1}, { 1, 0, 0, 1}, {1, 1, 0, 0} }, /* 31 */ { {128, 1, 0, 1}, {0, 1, 0, 1}, { 0, 1, 0, 1}, {0, 1, 0, 129} }, /* 32 */ { {128, 0, 0, 0}, {1, 1, 1, 1}, { 0, 0, 0, 0}, {1, 1, 1, 129} }, /* 33 */ { {128, 1, 0, 1}, {1, 0, 129, 0}, { 0, 1, 0, 1}, {1, 0, 1, 0} }, /* 34 */ { {128, 0, 1, 1}, {0, 0, 1, 1}, {129, 1, 0, 0}, {1, 1, 0, 0} }, /* 35 */ { {128, 0, 129, 1}, {1, 1, 0, 0}, { 0, 0, 1, 1}, {1, 1, 0, 0} }, /* 36 */ { {128, 1, 0, 1}, {0, 1, 0, 1}, {129, 0, 1, 0}, {1, 0, 1, 0} }, /* 37 */ { {128, 1, 1, 0}, {1, 0, 0, 1}, { 0, 1, 1, 0}, {1, 0, 0, 129} }, /* 38 */ { {128, 1, 0, 1}, {1, 0, 1, 0}, { 1, 0, 1, 0}, {0, 1, 0, 129} }, /* 39 */ { {128, 1, 129, 1}, {0, 0, 1, 1}, { 1, 1, 0, 0}, {1, 1, 1, 0} }, /* 40 */ { {128, 0, 0, 1}, {0, 0, 1, 1}, {129, 1, 0, 0}, {1, 0, 0, 0} }, /* 41 */ { {128, 0, 129, 1}, {0, 0, 1, 0}, { 0, 1, 0, 0}, {1, 1, 0, 0} }, /* 42 */ { {128, 0, 129, 1}, {1, 0, 1, 1}, { 1, 1, 0, 1}, {1, 1, 0, 0} }, /* 43 */ { {128, 1, 129, 0}, {1, 0, 0, 1}, { 1, 0, 0, 1}, {0, 1, 1, 0} }, /* 44 */ { {128, 0, 1, 1}, {1, 1, 0, 0}, { 1, 1, 0, 0}, {0, 0, 1, 129} }, /* 45 */ { {128, 1, 1, 0}, {0, 1, 1, 0}, { 1, 0, 0, 1}, {1, 0, 0, 129} }, /* 46 */ { {128, 0, 0, 0}, {0, 1, 129, 0}, { 0, 1, 1, 0}, {0, 0, 0, 0} }, /* 47 */ { {128, 1, 0, 0}, {1, 1, 129, 0}, { 0, 1, 0, 0}, {0, 0, 0, 0} }, /* 48 */ { {128, 0, 129, 0}, {0, 1, 1, 1}, { 0, 0, 1, 0}, {0, 0, 0, 0} }, /* 49 */ { {128, 0, 0, 0}, {0, 0, 129, 0}, { 0, 1, 1, 1}, {0, 0, 1, 0} }, /* 50 */ { {128, 0, 0, 0}, {0, 1, 0, 0}, {129, 1, 1, 0}, {0, 1, 0, 0} }, /* 51 */ { {128, 1, 1, 0}, {1, 1, 0, 0}, { 1, 0, 0, 1}, {0, 0, 1, 129} }, /* 52 */ { {128, 0, 1, 1}, {0, 1, 1, 0}, { 1, 1, 0, 0}, {1, 0, 0, 129} }, /* 53 */ { {128, 1, 129, 0}, {0, 0, 1, 1}, { 1, 0, 0, 1}, {1, 1, 0, 0} }, /* 54 */ { {128, 0, 129, 1}, {1, 0, 0, 1}, { 1, 1, 0, 0}, {0, 1, 1, 0} }, /* 55 */ { {128, 1, 1, 0}, {1, 1, 0, 0}, { 1, 1, 0, 0}, {1, 0, 0, 129} }, /* 56 */ { {128, 1, 1, 0}, {0, 0, 1, 1}, { 0, 0, 1, 1}, {1, 0, 0, 129} }, /* 57 */ { {128, 1, 1, 1}, {1, 1, 1, 0}, { 1, 0, 0, 0}, {0, 0, 0, 129} }, /* 58 */ { {128, 0, 0, 1}, {1, 0, 0, 0}, { 1, 1, 1, 0}, {0, 1, 1, 129} }, /* 59 */ { {128, 0, 0, 0}, {1, 1, 1, 1}, { 0, 0, 1, 1}, {0, 0, 1, 129} }, /* 60 */ { {128, 0, 129, 1}, {0, 0, 1, 1}, { 1, 1, 1, 1}, {0, 0, 0, 0} }, /* 61 */ { {128, 0, 129, 0}, {0, 0, 1, 0}, { 1, 1, 1, 0}, {1, 1, 1, 0} }, /* 62 */ { {128, 1, 0, 0}, {0, 1, 0, 0}, { 0, 1, 1, 1}, {0, 1, 1, 129} } /* 63 */ }, { /* Partition table for 3-subset BPTC */ { {128, 0, 1, 129}, {0, 0, 1, 1}, { 0, 2, 2, 1}, { 2, 2, 2, 130} }, /* 0 */ { {128, 0, 0, 129}, {0, 0, 1, 1}, {130, 2, 1, 1}, { 2, 2, 2, 1} }, /* 1 */ { {128, 0, 0, 0}, {2, 0, 0, 1}, {130, 2, 1, 1}, { 2, 2, 1, 129} }, /* 2 */ { {128, 2, 2, 130}, {0, 0, 2, 2}, { 0, 0, 1, 1}, { 0, 1, 1, 129} }, /* 3 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, {129, 1, 2, 2}, { 1, 1, 2, 130} }, /* 4 */ { {128, 0, 1, 129}, {0, 0, 1, 1}, { 0, 0, 2, 2}, { 0, 0, 2, 130} }, /* 5 */ { {128, 0, 2, 130}, {0, 0, 2, 2}, { 1, 1, 1, 1}, { 1, 1, 1, 129} }, /* 6 */ { {128, 0, 1, 1}, {0, 0, 1, 1}, {130, 2, 1, 1}, { 2, 2, 1, 129} }, /* 7 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, {129, 1, 1, 1}, { 2, 2, 2, 130} }, /* 8 */ { {128, 0, 0, 0}, {1, 1, 1, 1}, {129, 1, 1, 1}, { 2, 2, 2, 130} }, /* 9 */ { {128, 0, 0, 0}, {1, 1, 129, 1}, { 2, 2, 2, 2}, { 2, 2, 2, 130} }, /* 10 */ { {128, 0, 1, 2}, {0, 0, 129, 2}, { 0, 0, 1, 2}, { 0, 0, 1, 130} }, /* 11 */ { {128, 1, 1, 2}, {0, 1, 129, 2}, { 0, 1, 1, 2}, { 0, 1, 1, 130} }, /* 12 */ { {128, 1, 2, 2}, {0, 129, 2, 2}, { 0, 1, 2, 2}, { 0, 1, 2, 130} }, /* 13 */ { {128, 0, 1, 129}, {0, 1, 1, 2}, { 1, 1, 2, 2}, { 1, 2, 2, 130} }, /* 14 */ { {128, 0, 1, 129}, {2, 0, 0, 1}, {130, 2, 0, 0}, { 2, 2, 2, 0} }, /* 15 */ { {128, 0, 0, 129}, {0, 0, 1, 1}, { 0, 1, 1, 2}, { 1, 1, 2, 130} }, /* 16 */ { {128, 1, 1, 129}, {0, 0, 1, 1}, {130, 0, 0, 1}, { 2, 2, 0, 0} }, /* 17 */ { {128, 0, 0, 0}, {1, 1, 2, 2}, {129, 1, 2, 2}, { 1, 1, 2, 130} }, /* 18 */ { {128, 0, 2, 130}, {0, 0, 2, 2}, { 0, 0, 2, 2}, { 1, 1, 1, 129} }, /* 19 */ { {128, 1, 1, 129}, {0, 1, 1, 1}, { 0, 2, 2, 2}, { 0, 2, 2, 130} }, /* 20 */ { {128, 0, 0, 129}, {0, 0, 0, 1}, {130, 2, 2, 1}, { 2, 2, 2, 1} }, /* 21 */ { {128, 0, 0, 0}, {0, 0, 129, 1}, { 0, 1, 2, 2}, { 0, 1, 2, 130} }, /* 22 */ { {128, 0, 0, 0}, {1, 1, 0, 0}, {130, 2, 129, 0}, { 2, 2, 1, 0} }, /* 23 */ { {128, 1, 2, 130}, {0, 129, 2, 2}, { 0, 0, 1, 1}, { 0, 0, 0, 0} }, /* 24 */ { {128, 0, 1, 2}, {0, 0, 1, 2}, {129, 1, 2, 2}, { 2, 2, 2, 130} }, /* 25 */ { {128, 1, 1, 0}, {1, 2, 130, 1}, {129, 2, 2, 1}, { 0, 1, 1, 0} }, /* 26 */ { {128, 0, 0, 0}, {0, 1, 129, 0}, { 1, 2, 130, 1}, { 1, 2, 2, 1} }, /* 27 */ { {128, 0, 2, 2}, {1, 1, 0, 2}, {129, 1, 0, 2}, { 0, 0, 2, 130} }, /* 28 */ { {128, 1, 1, 0}, {0, 129, 1, 0}, { 2, 0, 0, 2}, { 2, 2, 2, 130} }, /* 29 */ { {128, 0, 1, 1}, {0, 1, 2, 2}, { 0, 1, 130, 2}, { 0, 0, 1, 129} }, /* 30 */ { {128, 0, 0, 0}, {2, 0, 0, 0}, {130, 2, 1, 1}, { 2, 2, 2, 129} }, /* 31 */ { {128, 0, 0, 0}, {0, 0, 0, 2}, {129, 1, 2, 2}, { 1, 2, 2, 130} }, /* 32 */ { {128, 2, 2, 130}, {0, 0, 2, 2}, { 0, 0, 1, 2}, { 0, 0, 1, 129} }, /* 33 */ { {128, 0, 1, 129}, {0, 0, 1, 2}, { 0, 0, 2, 2}, { 0, 2, 2, 130} }, /* 34 */ { {128, 1, 2, 0}, {0, 129, 2, 0}, { 0, 1, 130, 0}, { 0, 1, 2, 0} }, /* 35 */ { {128, 0, 0, 0}, {1, 1, 129, 1}, { 2, 2, 130, 2}, { 0, 0, 0, 0} }, /* 36 */ { {128, 1, 2, 0}, {1, 2, 0, 1}, {130, 0, 129, 2}, { 0, 1, 2, 0} }, /* 37 */ { {128, 1, 2, 0}, {2, 0, 1, 2}, {129, 130, 0, 1}, { 0, 1, 2, 0} }, /* 38 */ { {128, 0, 1, 1}, {2, 2, 0, 0}, { 1, 1, 130, 2}, { 0, 0, 1, 129} }, /* 39 */ { {128, 0, 1, 1}, {1, 1, 130, 2}, { 2, 2, 0, 0}, { 0, 0, 1, 129} }, /* 40 */ { {128, 1, 0, 129}, {0, 1, 0, 1}, { 2, 2, 2, 2}, { 2, 2, 2, 130} }, /* 41 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, {130, 1, 2, 1}, { 2, 1, 2, 129} }, /* 42 */ { {128, 0, 2, 2}, {1, 129, 2, 2}, { 0, 0, 2, 2}, { 1, 1, 2, 130} }, /* 43 */ { {128, 0, 2, 130}, {0, 0, 1, 1}, { 0, 0, 2, 2}, { 0, 0, 1, 129} }, /* 44 */ { {128, 2, 2, 0}, {1, 2, 130, 1}, { 0, 2, 2, 0}, { 1, 2, 2, 129} }, /* 45 */ { {128, 1, 0, 1}, {2, 2, 130, 2}, { 2, 2, 2, 2}, { 0, 1, 0, 129} }, /* 46 */ { {128, 0, 0, 0}, {2, 1, 2, 1}, {130, 1, 2, 1}, { 2, 1, 2, 129} }, /* 47 */ { {128, 1, 0, 129}, {0, 1, 0, 1}, { 0, 1, 0, 1}, { 2, 2, 2, 130} }, /* 48 */ { {128, 2, 2, 130}, {0, 1, 1, 1}, { 0, 2, 2, 2}, { 0, 1, 1, 129} }, /* 49 */ { {128, 0, 0, 2}, {1, 129, 1, 2}, { 0, 0, 0, 2}, { 1, 1, 1, 130} }, /* 50 */ { {128, 0, 0, 0}, {2, 129, 1, 2}, { 2, 1, 1, 2}, { 2, 1, 1, 130} }, /* 51 */ { {128, 2, 2, 2}, {0, 129, 1, 1}, { 0, 1, 1, 1}, { 0, 2, 2, 130} }, /* 52 */ { {128, 0, 0, 2}, {1, 1, 1, 2}, {129, 1, 1, 2}, { 0, 0, 0, 130} }, /* 53 */ { {128, 1, 1, 0}, {0, 129, 1, 0}, { 0, 1, 1, 0}, { 2, 2, 2, 130} }, /* 54 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 2, 1, 129, 2}, { 2, 1, 1, 130} }, /* 55 */ { {128, 1, 1, 0}, {0, 129, 1, 0}, { 2, 2, 2, 2}, { 2, 2, 2, 130} }, /* 56 */ { {128, 0, 2, 2}, {0, 0, 1, 1}, { 0, 0, 129, 1}, { 0, 0, 2, 130} }, /* 57 */ { {128, 0, 2, 2}, {1, 1, 2, 2}, {129, 1, 2, 2}, { 0, 0, 2, 130} }, /* 58 */ { {128, 0, 0, 0}, {0, 0, 0, 0}, { 0, 0, 0, 0}, { 2, 129, 1, 130} }, /* 59 */ { {128, 0, 0, 130}, {0, 0, 0, 1}, { 0, 0, 0, 2}, { 0, 0, 0, 129} }, /* 60 */ { {128, 2, 2, 2}, {1, 2, 2, 2}, { 0, 2, 2, 2}, {129, 2, 2, 130} }, /* 61 */ { {128, 1, 0, 129}, {2, 2, 2, 2}, { 2, 2, 2, 2}, { 2, 2, 2, 130} }, /* 62 */ { {128, 1, 1, 129}, {2, 0, 1, 1}, {130, 2, 0, 1}, { 2, 2, 2, 0} } /* 63 */ } };
1256 Объявляет — static int aWeight2[] = { 0, 21, 43, 64 };
1257 Объявляет — static int aWeight3[] = { 0, 9, 18, 27, 37, 46, 55, 64 };
1258 Объявляет — static int aWeight4[] = { 0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64 };
1260 Объявляет — static unsigned char sModeHasPBits = 0b11001011;
1262 Объявляет — bcdec__bitstream_t bstream;
1263 Объявляет — int mode, partition, numPartitions, numEndpoints, i, j, k, rotation, partitionSet;
1264 Объявляет — int indexSelectionBit, indexBits, indexBits2, index, index2;
1265 Объявляет — int endpoints[6][4];
1266 Объявляет — char indices[4][4];
1267 Объявляет — int r, g, b, a;
1268 Объявляет — int* weights, * weights2;
1269 Объявляет — unsigned char* decompressed;
1271 Записывает в decompressed значение (unsigned char*)decompressedBlock
1273 Записывает в bstream.low значение ((unsigned long long*)compressedBlock)[0]
1274 Записывает в bstream.high значение ((unsigned long long*)compressedBlock)[1]
1276 Цикл — for (mode = 0; mode < 8 && (0 == bcdec__bitstream_read_bit(&bstream)); ++mode)
1276   Операция — ;
1279 Если (mode >= 8)
1280   Цикл — for (i = 0; i < 4; ++i)
1281     Цикл — for (j = 0; j < 4; ++j)
1282       Записывает в decompressed[j * 4 + 0] значение 0
1283       Записывает в decompressed[j * 4 + 1] значение 0
1284       Записывает в decompressed[j * 4 + 2] значение 0
1285       Записывает в decompressed[j * 4 + 3] значение 0
1287     Обновляет decompressed операцией += с destinationPitch
1290   Завершает вызов без значения
1293 Записывает в partition значение 0
1294 Записывает в numPartitions значение 1
1295 Записывает в rotation значение 0
1296 Записывает в indexSelectionBit значение 0
1298 Если (mode == 0 || mode == 1 || mode == 2 || mode == 3 || mode == 7)
1299   Записывает в numPartitions значение (mode == 0 || mode == 2) ? 3 : 2
1300   Записывает в partition значение bcdec__bitstream_read_bits(&bstream, (mode == 0) ? 4 : 6)
1303 Записывает в numEndpoints значение numPartitions * 2
1305 Если (mode == 4 || mode == 5)
1306   Записывает в rotation значение bcdec__bitstream_read_bits(&bstream, 2)
1308   Если (mode == 4)
1309     Записывает в indexSelectionBit значение bcdec__bitstream_read_bit(&bstream)
1315 Цикл — for (i = 0; i < 3; ++i)
1316   Цикл — for (j = 0; j < numEndpoints; ++j)
1317     Записывает в endpoints[j][i] значение bcdec__bitstream_read_bits(&bstream, actual_bits_count[0][mode])
1321 Если (actual_bits_count[1][mode] > 0)
1322   Цикл — for (j = 0; j < numEndpoints; ++j)
1323     Записывает в endpoints[j][3] значение bcdec__bitstream_read_bits(&bstream, actual_bits_count[1][mode])
1329 Если (mode == 0 || mode == 1 || mode == 3 || mode == 6 || mode == 7)
1330   Цикл — for (i = 0; i < numEndpoints; ++i)
1332     Цикл — for (j = 0; j < 4; ++j)
1333       Обновляет endpoints[i][j] операцией <<= с 1
1338   Если (mode == 1)
1339     Записывает в i значение bcdec__bitstream_read_bit(&bstream)
1340     Записывает в j значение bcdec__bitstream_read_bit(&bstream)
1343     Цикл — for (k = 0; k < 3; ++k)
1344       Обновляет endpoints[0][k] операцией |= с i
1345       Обновляет endpoints[1][k] операцией |= с i
1346       Обновляет endpoints[2][k] операцией |= с j
1347       Обновляет endpoints[3][k] операцией |= с j
1350   Иначе
1350     Если (sModeHasPBits & (1 << mode))
1352       Цикл — for (i = 0; i < numEndpoints; ++i)
1353         Записывает в j значение bcdec__bitstream_read_bit(&bstream)
1354         Цикл — for (k = 0; k < 4; ++k)
1355           Обновляет endpoints[i][k] операцией |= с j
1361 Цикл — for (i = 0; i < numEndpoints; ++i)
1363   Записывает в j значение actual_bits_count[0][mode] + ((sModeHasPBits >> mode) & 1)
1365   Цикл — for (k = 0; k < 3; ++k)
1367     Записывает в endpoints[i][k] значение endpoints[i][k] << (8 - j)
1369     Записывает в endpoints[i][k] значение endpoints[i][k] | (endpoints[i][k] >> j)
1373   Записывает в j значение actual_bits_count[1][mode] + ((sModeHasPBits >> mode) & 1)
1376   Записывает в endpoints[i][3] значение endpoints[i][3] << (8 - j)
1378   Записывает в endpoints[i][3] значение endpoints[i][3] | (endpoints[i][3] >> j)
1383 Если (!actual_bits_count[1][mode])
1384   Цикл — for (j = 0; j < numEndpoints; ++j)
1385     Записывает в endpoints[j][3] значение 0xFF
1390 Записывает в indexBits значение (mode == 0 || mode == 1) ? 3 : ((mode == 6) ? 4 : 2)
1391 Записывает в indexBits2 значение (mode == 4) ? 3 : ((mode == 5) ? 2 : 0)
1392 Записывает в weights значение (indexBits == 2) ? aWeight2 : ((indexBits == 3) ? aWeight3 : aWeight4)
1393 Записывает в weights2 значение (indexBits2 == 2) ? aWeight2 : aWeight3
1397 Цикл — for (i = 0; i < 4; ++i)
1398   Цикл — for (j = 0; j < 4; ++j)
1399     Записывает в partitionSet значение (numPartitions == 1) ? ((i | j) ? 0 : 128) : partition_sets[numPartitions - 2][partition][i][j]
1401     Записывает в indexBits значение (mode == 0 || mode == 1) ? 3 : ((mode == 6) ? 4 : 2)
1404     Если (partitionSet & 0x80)
1405       Операция — indexBits--
1408     Записывает в indices[i][j] значение bcdec__bitstream_read_bits(&bstream, indexBits)
1413 Цикл — for (i = 0; i < 4; ++i)
1414   Цикл — for (j = 0; j < 4; ++j)
1415     Записывает в partitionSet значение (numPartitions == 1) ? ((i | j) ? 0 : 128) : partition_sets[numPartitions - 2][partition][i][j]
1416     Обновляет partitionSet операцией &= с 0x03
1418     Записывает в index значение indices[i][j]
1420     Если (!indexBits2)
1421       Записывает в r значение bcdec__interpolate(endpoints[partitionSet * 2][0], endpoints[partitionSet * 2 + 1][0], weights, index)
1422       Записывает в g значение bcdec__interpolate(endpoints[partitionSet * 2][1], endpoints[partitionSet * 2 + 1][1], weights, index)
1423       Записывает в b значение bcdec__interpolate(endpoints[partitionSet * 2][2], endpoints[partitionSet * 2 + 1][2], weights, index)
1424       Записывает в a значение bcdec__interpolate(endpoints[partitionSet * 2][3], endpoints[partitionSet * 2 + 1][3], weights, index)
1426     Иначе
1427       Записывает в index2 значение bcdec__bitstream_read_bits(&bstream, (i | j) ? indexBits2 : (indexBits2 - 1))
1432       Если (!indexSelectionBit)
1433         Записывает в r значение bcdec__interpolate(endpoints[partitionSet * 2][0], endpoints[partitionSet * 2 + 1][0], weights, index)
1434         Записывает в g значение bcdec__interpolate(endpoints[partitionSet * 2][1], endpoints[partitionSet * 2 + 1][1], weights, index)
1435         Записывает в b значение bcdec__interpolate(endpoints[partitionSet * 2][2], endpoints[partitionSet * 2 + 1][2], weights, index)
1436         Записывает в a значение bcdec__interpolate(endpoints[partitionSet * 2][3], endpoints[partitionSet * 2 + 1][3], weights2, index2)
1438       Иначе
1439         Записывает в r значение bcdec__interpolate(endpoints[partitionSet * 2][0], endpoints[partitionSet * 2 + 1][0], weights2, index2)
1440         Записывает в g значение bcdec__interpolate(endpoints[partitionSet * 2][1], endpoints[partitionSet * 2 + 1][1], weights2, index2)
1441         Записывает в b значение bcdec__interpolate(endpoints[partitionSet * 2][2], endpoints[partitionSet * 2 + 1][2], weights2, index2)
1442         Записывает в a значение bcdec__interpolate(endpoints[partitionSet * 2][3], endpoints[partitionSet * 2 + 1][3], weights, index)
1446     Выбор ветви — switch (rotation)
1447       Ветка 1
1448         Вызывает bcdec__swap_values(&a, &r)
1449         Выходит из ближайшего цикла или switch — break;
1450       Ветка 2
1451         Вызывает bcdec__swap_values(&a, &g)
1452         Выходит из ближайшего цикла или switch — break;
1453       Ветка 3
1454         Вызывает bcdec__swap_values(&a, &b)
1455         Выходит из ближайшего цикла или switch — break;
1458     Записывает в decompressed[j * 4 + 0] значение r
1459     Записывает в decompressed[j * 4 + 1] значение g
1460     Записывает в decompressed[j * 4 + 2] значение b
1461     Записывает в decompressed[j * 4 + 3] значение a
1464   Обновляет decompressed операцией += с destinationPitch
```

<a id="sym-526773"></a>

## impl::stb::stb_compress_dxt_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1483 · prototype

```
void impl::stb::stb_compress_dxt_block(unsigned char * dest,const unsigned char * src_rgba_four_bytes_per_pixel,int alpha,int mode)
```

[Разбор связанной реализации](symbols-0527.md#sym-526791)

<a id="sym-526774"></a>

## impl::stb::stb_compress_bc4_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1484 · prototype

```
void impl::stb::stb_compress_bc4_block(unsigned char * dest,const unsigned char * src_r_one_byte_per_pixel)
```

[Разбор связанной реализации](symbols-0527.md#sym-526792)

<a id="sym-526775"></a>

## impl::stb::stb_compress_bc5_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1485 · prototype

```
void impl::stb::stb_compress_bc5_block(unsigned char * dest,const unsigned char * src_rg_two_byte_per_pixel)
```

[Разбор связанной реализации](symbols-0527.md#sym-526793)

<a id="sym-526776"></a>

## impl::stb::stb__Mul8Bit

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1516 · function

```
int impl::stb::stb__Mul8Bit(int a,int b)
```

AST · строки 1516–1520

```
1518 Объявляет — int t = a * b + 128;
1519 Возвращает (t + (t >> 8)) >> 8
```

<a id="sym-526777"></a>

## impl::stb::stb__From16Bit

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1522 · function

```
void impl::stb::stb__From16Bit(unsigned char * out,unsigned short v)
```

AST · строки 1522–1532

```
1524 Объявляет — int rv = (v & 0xf800) >> 11;
1525 Объявляет — int gv = (v & 0x07e0) >> 5;
1526 Объявляет — int bv = (v & 0x001f) >> 0;
1528 Записывает в out[0] значение stb__Expand5[rv]
1529 Записывает в out[1] значение stb__Expand6[gv]
1530 Записывает в out[2] значение stb__Expand5[bv]
1531 Записывает в out[3] значение 0
```

<a id="sym-526778"></a>

## impl::stb::stb__Aint16_tBit

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1534 · function

```
unsigned short impl::stb::stb__Aint16_tBit(int r,int g,int b)
```

AST · строки 1534–1537

```
1536 Возвращает uint16((stb__Mul8Bit(r, 31) << 11) + (stb__Mul8Bit(g, 63) << 5) + stb__Mul8Bit(b, 31))
```

<a id="sym-526779"></a>

## impl::stb::stb__Lerp13

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1540 · function

```
int impl::stb::stb__Lerp13(int a,int b)
```

AST · строки 1540–1550

```
1542 Ветка препроцессора — #ifdef STB_DXT_USE_ROUNDING_BIAS
1544   Возвращает a + stb__Mul8Bit(b - a, 0x55)
1545   Ветка препроцессора — #else
1548     Возвращает (2 * a + b) / 3
```

<a id="sym-526780"></a>

## impl::stb::stb__Lerp13RGB

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1553 · function

```
void impl::stb::stb__Lerp13RGB(unsigned char * out,unsigned char * p1,unsigned char * p2)
```

AST · строки 1553–1558

```
1555 Записывает в out[0] значение (uint8)stb__Lerp13(p1[0], p2[0])
1556 Записывает в out[1] значение (uint8)stb__Lerp13(p1[1], p2[1])
1557 Записывает в out[2] значение (uint8)stb__Lerp13(p1[2], p2[2])
```

<a id="sym-526781"></a>

## impl::stb::stb__PrepareOptTable

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1563 · function

```
void impl::stb::stb__PrepareOptTable(unsigned char * Table,const unsigned char * expand,int size)
```

AST · строки 1563–1589

```
1565 Объявляет — int i, mn, mx;
1566 Цикл — for (i = 0; i < 256; i++)
1567   Объявляет — int bestErr = 256;
1568   Цикл — for (mn = 0; mn < size; mn++)
1569     Цикл — for (mx = 0; mx < size; mx++)
1570       Объявляет — int mine = expand[mn];
1571       Объявляет — int maxe = expand[mx];
1572       Объявляет — int err = STBD_ABS(stb__Lerp13(maxe, mine) - i);
1578       Обновляет err операцией += с STBD_ABS(maxe - mine) * 3 / 100
1580       Если (err < bestErr)
1582         Записывает в Table[i * 2 + 0] значение (uint8)mx
1583         Записывает в Table[i * 2 + 1] значение (uint8)mn
1584         Записывает в bestErr значение err
```

<a id="sym-526782"></a>

## impl::stb::stb__EvalColors

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1591 · function

```
void impl::stb::stb__EvalColors(unsigned char * color,unsigned short c0,unsigned short c1)
```

AST · строки 1591–1597

```
1593 Вызывает stb__From16Bit(color + 0, c0)
1594 Вызывает stb__From16Bit(color + 4, c1)
1595 Вызывает stb__Lerp13RGB(color + 8, color + 0, color + 4)
1596 Вызывает stb__Lerp13RGB(color + 12, color + 4, color + 0)
```

<a id="sym-526783"></a>

## impl::stb::stb__DitherBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1601 · function

```
void impl::stb::stb__DitherBlock(unsigned char * dest,unsigned char * block)
```

AST · строки 1601–1625

```
1603 Объявляет — int err[8], * ep1 = err, * ep2 = err + 4, * et;
1604 Объявляет — int ch, y;
1607 Цикл — for (ch = 0; ch < 3; ++ch)
1608   Объявляет — unsigned char* bp = block + ch, * dp = dest + ch;
1609   Объявляет — unsigned char* quant = (ch == 1) ? stb__QuantGTab + 8 : stb__QuantRBTab + 8;
1610   Вызывает STBD_MEMSET(err, 0, sizeof(err))
1611   Цикл — for (y = 0; y < 4; ++y)
1612     Записывает в dp[0] значение quant[bp[0] + ((3 * ep2[1] + 5 * ep2[0]) >> 4)]
1613     Записывает в ep1[0] значение bp[0] - dp[0]
1614     Записывает в dp[4] значение quant[bp[4] + ((7 * ep1[0] + 3 * ep2[2] + 5 * ep2[1] + ep2[0]) >> 4)]
1615     Записывает в ep1[1] значение bp[4] - dp[4]
1616     Записывает в dp[8] значение quant[bp[8] + ((7 * ep1[1] + 3 * ep2[3] + 5 * ep2[2] + ep2[1]) >> 4)]
1617     Записывает в ep1[2] значение bp[8] - dp[8]
1618     Записывает в dp[12] значение quant[bp[12] + ((7 * ep1[2] + 5 * ep2[3] + ep2[2]) >> 4)]
1619     Записывает в ep1[3] значение bp[12] - dp[12]
1620     Обновляет bp операцией += с 16
1621     Обновляет dp операцией += с 16
1622     Операция — et = ep1, ep1 = ep2, ep2 = et
```

<a id="sym-526784"></a>

## impl::stb::stb__MatchColorsBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1628 · function

```
unsigned int impl::stb::stb__MatchColorsBlock(unsigned char * block,unsigned char * color,int dither)
```

AST · строки 1628–1723

```
1630 Объявляет — unsigned int mask = 0;
1631 Объявляет — int dirr = color[0 * 4 + 0] - color[1 * 4 + 0];
1632 Объявляет — int dirg = color[0 * 4 + 1] - color[1 * 4 + 1];
1633 Объявляет — int dirb = color[0 * 4 + 2] - color[1 * 4 + 2];
1634 Объявляет — int dots[16];
1635 Объявляет — int stops[4];
1636 Объявляет — int i;
1637 Объявляет — int c0Point, halfPoint, c3Point;
1639 Цикл — for (i = 0; i < 16; i++)
1640   Записывает в dots[i] значение block[i * 4 + 0] * dirr + block[i * 4 + 1] * dirg + block[i * 4 + 2] * dirb
1642 Цикл — for (i = 0; i < 4; i++)
1643   Записывает в stops[i] значение color[i * 4 + 0] * dirr + color[i * 4 + 1] * dirg + color[i * 4 + 2] * dirb
1653 Записывает в c0Point значение (stops[1] + stops[3]) >> 1
1654 Записывает в halfPoint значение (stops[3] + stops[2]) >> 1
1655 Записывает в c3Point значение (stops[2] + stops[0]) >> 1
1657 Если (!dither)
1659   Цикл — for (i = 15; i >= 0; i--)
1660     Объявляет — int dot = dots[i];
1661     Обновляет mask операцией <<= с 2
1663     Если (dot < halfPoint)
1664       Обновляет mask операцией |= с (dot < c0Point) ? 1 : 3
1665     Иначе
1666       Обновляет mask операцией |= с (dot < c3Point) ? 2 : 0
1669 Иначе
1671   Объявляет — int err[8], * ep1 = err, * ep2 = err + 4;
1672   Объявляет — int* dp = dots, y;
1674   Обновляет c0Point операцией <<= с 4
1675   Обновляет halfPoint операцией <<= с 4
1676   Обновляет c3Point операцией <<= с 4
1677   Цикл — for (i = 0; i < 8; i++)
1678     Записывает в err[i] значение 0
1680   Цикл — for (y = 0; y < 4; y++)
1682     Объявляет — int dot, lmask, step;
1684     Записывает в dot значение (dp[0] << 4) + (3 * ep2[1] + 5 * ep2[0])
1685     Если (dot < halfPoint)
1686       Записывает в step значение (dot < c0Point) ? 1 : 3
1687     Иначе
1688       Записывает в step значение (dot < c3Point) ? 2 : 0
1689     Записывает в ep1[0] значение dp[0] - stops[step]
1690     Записывает в lmask значение step
1692     Записывает в dot значение (dp[1] << 4) + (7 * ep1[0] + 3 * ep2[2] + 5 * ep2[1] + ep2[0])
1693     Если (dot < halfPoint)
1694       Записывает в step значение (dot < c0Point) ? 1 : 3
1695     Иначе
1696       Записывает в step значение (dot < c3Point) ? 2 : 0
1697     Записывает в ep1[1] значение dp[1] - stops[step]
1698     Обновляет lmask операцией |= с step << 2
1700     Записывает в dot значение (dp[2] << 4) + (7 * ep1[1] + 3 * ep2[3] + 5 * ep2[2] + ep2[1])
1701     Если (dot < halfPoint)
1702       Записывает в step значение (dot < c0Point) ? 1 : 3
1703     Иначе
1704       Записывает в step значение (dot < c3Point) ? 2 : 0
1705     Записывает в ep1[2] значение dp[2] - stops[step]
1706     Обновляет lmask операцией |= с step << 4
1708     Записывает в dot значение (dp[3] << 4) + (7 * ep1[2] + 5 * ep2[3] + ep2[2])
1709     Если (dot < halfPoint)
1710       Записывает в step значение (dot < c0Point) ? 1 : 3
1711     Иначе
1712       Записывает в step значение (dot < c3Point) ? 2 : 0
1713     Записывает в ep1[3] значение dp[3] - stops[step]
1714     Обновляет lmask операцией |= с step << 6
1716     Обновляет dp операцией += с 4
1717     Обновляет mask операцией |= с lmask << (y * 8)
1718     Объявляет — int* et = ep1;
1718     Записывает в ep1 значение ep2
1718     Записывает в ep2 значение et
1722 Возвращает mask
```

<a id="sym-526785"></a>

## impl::stb::stb__OptimizeColorsBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1726 · function

```
void impl::stb::stb__OptimizeColorsBlock(unsigned char * block,unsigned short * pmax16,unsigned short * pmin16)
```

AST · строки 1726–1830

```
1728 Объявляет — int mind = 0x7fffffff, maxd = -0x7fffffff;
1729 Объявляет — unsigned char* minp, * maxp;
1730 Объявляет — double magn;
1731 Объявляет — int v_r, v_g, v_b;
1732 Объявляет — static const int nIterPower = 4;
1733 Объявляет — float covf[6], vfr, vfg, vfb;
1736 Объявляет — int cov[6];
1737 Объявляет — int mu[3], min[3], max[3];
1738 Объявляет — int ch, i, iter;
1740 Цикл — for (ch = 0; ch < 3; ch++)
1742   Объявляет — const unsigned char* bp = ((const unsigned char*)block) + ch;
1743   Объявляет — int muv, minv, maxv;
1745   Записывает в muv значение minv = maxv = bp[0]
1746   Цикл — for (i = 4; i < 64; i += 4)
1748     Обновляет muv операцией += с bp[i]
1749     Если (bp[i] < minv)
1749       Записывает в minv значение bp[i]
1750     Иначе
1750       Если (bp[i] > maxv)
1750         Записывает в maxv значение bp[i]
1753   Записывает в mu[ch] значение (muv + 8) >> 4
1754   Записывает в min[ch] значение minv
1755   Записывает в max[ch] значение maxv
1759 Цикл — for (i = 0; i < 6; i++)
1760   Записывает в cov[i] значение 0
1762 Цикл — for (i = 0; i < 16; i++)
1764   Объявляет — int r = block[i * 4 + 0] - mu[0];
1765   Объявляет — int g = block[i * 4 + 1] - mu[1];
1766   Объявляет — int b = block[i * 4 + 2] - mu[2];
1768   Обновляет cov[0] операцией += с r * r
1769   Обновляет cov[1] операцией += с r * g
1770   Обновляет cov[2] операцией += с r * b
1771   Обновляет cov[3] операцией += с g * g
1772   Обновляет cov[4] операцией += с g * b
1773   Обновляет cov[5] операцией += с b * b
1777 Цикл — for (i = 0; i < 6; i++)
1778   Записывает в covf[i] значение cov[i] / 255.0f
1780 Записывает в vfr значение (float)(max[0] - min[0])
1781 Записывает в vfg значение (float)(max[1] - min[1])
1782 Записывает в vfb значение (float)(max[2] - min[2])
1784 Цикл — for (iter = 0; iter < nIterPower; iter++)
1786   Объявляет — float r = vfr * covf[0] + vfg * covf[1] + vfb * covf[2];
1787   Объявляет — float g = vfr * covf[1] + vfg * covf[3] + vfb * covf[4];
1788   Объявляет — float b = vfr * covf[2] + vfg * covf[4] + vfb * covf[5];
1790   Записывает в vfr значение r
1791   Записывает в vfg значение g
1792   Записывает в vfb значение b
1795 Записывает в magn значение STBD_FABS(vfr)
1796 Если (STBD_FABS(vfg) > magn)
1796   Записывает в magn значение STBD_FABS(vfg)
1797 Если (STBD_FABS(vfb) > magn)
1797   Записывает в magn значение STBD_FABS(vfb)
1799 Если (magn < 4.0f)
1800   Записывает в v_r значение 299
1801   Записывает в v_g значение 587
1802   Записывает в v_b значение 114
1804 Иначе
1805   Записывает в magn значение 512.0 / magn
1806   Записывает в v_r значение (int)(vfr * magn)
1807   Записывает в v_g значение (int)(vfg * magn)
1808   Записывает в v_b значение (int)(vfb * magn)
1812 Записывает в minp значение maxp = block
1813 Цикл — for (i = 0; i < 16; i++)
1815   Объявляет — int dot = block[i * 4 + 0] * v_r + block[i * 4 + 1] * v_g + block[i * 4 + 2] * v_b;
1817   Если (dot < mind)
1818     Записывает в mind значение dot
1819     Записывает в minp значение block + i * 4
1822   Если (dot > maxd)
1823     Записывает в maxd значение dot
1824     Записывает в maxp значение block + i * 4
1828 Записывает в *pmax16 значение stb__Aint16_tBit(maxp[0], maxp[1], maxp[2])
1829 Записывает в *pmin16 значение stb__Aint16_tBit(minp[0], minp[1], minp[2])
```

<a id="sym-526786"></a>

## impl::stb::stb__sclamp

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1832 · function

```
int impl::stb::stb__sclamp(float y,int p0,int p1)
```

AST · строки 1832–1838

```
1834 Объявляет — int x = (int)y;
1835 Если (x < p0)
1835   Возвращает p0
1836 Если (x > p1)
1836   Возвращает p1
1837 Возвращает x
```

<a id="sym-526787"></a>

## impl::stb::stb__RefineBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1843 · function

```
int impl::stb::stb__RefineBlock(unsigned char * block,unsigned short * pmax16,unsigned short * pmin16,unsigned int mask)
```

AST · строки 1843–1920

```
1845 Объявляет — static const int w1Tab[4] = { 3,0,2,1 };
1846 Объявляет — static const int prods[4] = { 0x090000,0x000900,0x040102,0x010402 };
1850 Объявляет — float frb, fg;
1851 Объявляет — unsigned short oldMin, oldMax, min16, max16;
1852 Объявляет — int i, akku = 0, xx, xy, yy;
1853 Объявляет — int At1_r, At1_g, At1_b;
1854 Объявляет — int At2_r, At2_g, At2_b;
1855 Объявляет — unsigned int cm = mask;
1857 Записывает в oldMin значение *pmin16
1858 Записывает в oldMax значение *pmax16
1860 Если ((mask ^ (mask << 2)) < 4)
1864   Объявляет — int r = 8, g = 8, b = 8;
1865   Цикл — for (i = 0; i < 16; ++i)
1866     Обновляет r операцией += с block[i * 4 + 0]
1867     Обновляет g операцией += с block[i * 4 + 1]
1868     Обновляет b операцией += с block[i * 4 + 2]
1871   Обновляет r операцией >>= с 4
1871   Обновляет g операцией >>= с 4
1871   Обновляет b операцией >>= с 4
1873   Записывает в max16 значение (stb__OMatch5[r][0] << 11) | (stb__OMatch6[g][0] << 5) | stb__OMatch5[b][0]
1874   Записывает в min16 значение (stb__OMatch5[r][1] << 11) | (stb__OMatch6[g][1] << 5) | stb__OMatch5[b][1]
1876 Иначе
1877   Записывает в At1_r значение At1_g = At1_b = 0
1878   Записывает в At2_r значение At2_g = At2_b = 0
1879   Цикл — for (i = 0; i < 16; ++i, cm >>= 2)
1880     Объявляет — int step = cm & 3;
1881     Объявляет — int w1 = w1Tab[step];
1882     Объявляет — int r = block[i * 4 + 0];
1883     Объявляет — int g = block[i * 4 + 1];
1884     Объявляет — int b = block[i * 4 + 2];
1886     Обновляет akku операцией += с prods[step]
1887     Обновляет At1_r операцией += с w1 * r
1888     Обновляет At1_g операцией += с w1 * g
1889     Обновляет At1_b операцией += с w1 * b
1890     Обновляет At2_r операцией += с r
1891     Обновляет At2_g операцией += с g
1892     Обновляет At2_b операцией += с b
1895   Записывает в At2_r значение 3 * At2_r - At1_r
1896   Записывает в At2_g значение 3 * At2_g - At1_g
1897   Записывает в At2_b значение 3 * At2_b - At1_b
1900   Записывает в xx значение akku >> 16
1901   Записывает в yy значение (akku >> 8) & 0xff
1902   Записывает в xy значение (akku >> 0) & 0xff
1904   Записывает в frb значение 3.0f * 31.0f / 255.0f / (xx * yy - xy * xy)
1905   Записывает в fg значение frb * 63.0f / 31.0f
1908   Записывает в max16 значение (uint16)stb__sclamp((At1_r * yy - At2_r * xy) * frb + 0.5f, 0, 31) << 11
1909   Обновляет max16 операцией |= с (uint16)stb__sclamp((At1_g * yy - At2_g * xy) * fg + 0.5f, 0, 63) << 5
1910   Обновляет max16 операцией |= с (uint16)stb__sclamp((At1_b * yy - At2_b * xy) * frb + 0.5f, 0, 31) << 0
1912   Записывает в min16 значение (uint16)stb__sclamp((At2_r * xx - At1_r * xy) * frb + 0.5f, 0, 31) << 11
1913   Обновляет min16 операцией |= с (uint16)stb__sclamp((At2_g * xx - At1_g * xy) * fg + 0.5f, 0, 63) << 5
1914   Обновляет min16 операцией |= с (uint16)stb__sclamp((At2_b * xx - At1_b * xy) * frb + 0.5f, 0, 31) << 0
1917 Записывает в *pmin16 значение min16
1918 Записывает в *pmax16 значение max16
1919 Возвращает oldMin != min16 || oldMax != max16
```

<a id="sym-526788"></a>

## impl::stb::stb__CompressColorBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 1923 · function

```
void impl::stb::stb__CompressColorBlock(unsigned char * dest,unsigned char * block,int mode)
```

AST · строки 1923–2004

```
1925 Объявляет — unsigned int mask;
1926 Объявляет — int i;
1927 Объявляет — int dither;
1928 Объявляет — int refinecount;
1929 Объявляет — unsigned short max16, min16;
1930 Объявляет — unsigned char dblock[16 * 4], color[4 * 4];
1932 Записывает в dither значение mode & STB_DXT_DITHER
1933 Записывает в refinecount значение (mode & STB_DXT_HIGHQUAL) ? 2 : 1
1936 Цикл — for (i = 1; i < 16; i++)
1937   Если (((unsigned int*)block)[i] != ((unsigned int*)block)[0])
1938     Выходит из ближайшего цикла или switch — break;
1940 Если (i == 16)
1942   Объявляет — int r = block[0], g = block[1], b = block[2];
1943   Записывает в mask значение 0xaaaaaaaa
1944   Записывает в max16 значение (stb__OMatch5[r][0] << 11) | (stb__OMatch6[g][0] << 5) | stb__OMatch5[b][0]
1945   Записывает в min16 значение (stb__OMatch5[r][1] << 11) | (stb__OMatch6[g][1] << 5) | stb__OMatch5[b][1]
1947 Иначе
1950   Если (dither)
1951     Вызывает stb__DitherBlock(dblock, block)
1954   Вызывает stb__OptimizeColorsBlock(dither ? dblock : block, &max16, &min16)
1955   Если (max16 != min16)
1957     Вызывает stb__EvalColors(color, max16, min16)
1958     Записывает в mask значение stb__MatchColorsBlock(block, color, dither)
1960   Иначе
1961     Записывает в mask значение 0
1964   Цикл — for (i = 0; i < refinecount; i++)
1966     Объявляет — unsigned int lastmask = mask;
1968     Если (stb__RefineBlock(dither ? dblock : block, &max16, &min16, mask))
1970       Если (max16 != min16)
1972         Вызывает stb__EvalColors(color, max16, min16)
1973         Записывает в mask значение stb__MatchColorsBlock(block, color, dither)
1975       Иначе
1977         Записывает в mask значение 0
1978         Выходит из ближайшего цикла или switch — break;
1982     Если (mask == lastmask)
1983       Выходит из ближайшего цикла или switch — break;
1988 Если (max16 < min16)
1990   Объявляет — unsigned short t = min16;
1991   Записывает в min16 значение max16
1992   Записывает в max16 значение t
1993   Обновляет mask операцией ^= с 0x55555555
1996 Записывает в dest[0] значение (unsigned char)(max16)
1997 Записывает в dest[1] значение (unsigned char)(max16 >> 8)
1998 Записывает в dest[2] значение (unsigned char)(min16)
1999 Записывает в dest[3] значение (unsigned char)(min16 >> 8)
2000 Записывает в dest[4] значение (unsigned char)(mask)
2001 Записывает в dest[5] значение (unsigned char)(mask >> 8)
2002 Записывает в dest[6] значение (unsigned char)(mask >> 16)
2003 Записывает в dest[7] значение (unsigned char)(mask >> 24)
```

<a id="sym-526789"></a>

## impl::stb::stb__CompressAlphaBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2008 · function

```
void impl::stb::stb__CompressAlphaBlock(unsigned char * dest,unsigned char * src,int stride)
```

AST · строки 2008–2059

```
2010 Объявляет — int i, dist, bias, dist4, dist2, bits, mask;
2013 Объявляет — int mn, mx;
2014 Записывает в mn значение mx = src[0]
2016 Цикл — for (i = 1; i < 16; i++)
2018   Если (src[i * stride] < mn)
2018     Записывает в mn значение src[i * stride]
2019   Иначе
2019     Если (src[i * stride] > mx)
2019       Записывает в mx значение src[i * stride]
2023 Записывает в ((uint8*)dest)[0] значение (uint8)mx
2024 Записывает в ((uint8*)dest)[1] значение (uint8)mn
2025 Обновляет dest операцией += с 2
2030 Записывает в dist значение mx - mn
2031 Записывает в dist4 значение dist * 4
2032 Записывает в dist2 значение dist * 2
2033 Записывает в bias значение (dist < 8) ? (dist - 1) : (dist / 2 + 2)
2034 Обновляет bias операцией -= с mn * 7
2035 Операция — bits = 0, mask = 0
2037 Цикл — for (i = 0; i < 16; i++)
2039   Объявляет — int a = src[i * stride] * 7 + bias;
2040   Объявляет — int ind, t;
2043   Записывает в t значение (a >= dist4) ? -1 : 0
2043   Записывает в ind значение t & 4
2043   Обновляет a операцией -= с dist4 & t
2044   Записывает в t значение (a >= dist2) ? -1 : 0
2044   Обновляет ind операцией += с t & 2
2044   Обновляет a операцией -= с dist2 & t
2045   Обновляет ind операцией += с (a >= dist)
2048   Записывает в ind значение -ind & 7
2049   Обновляет ind операцией ^= с (2 > ind)
2052   Обновляет mask операцией |= с ind << bits
2053   Если ((bits += 3) >= 8)
2054     Записывает в *dest++ значение (uint8)mask
2055     Обновляет mask операцией >>= с 8
2056     Обновляет bits операцией -= с 8
```

<a id="sym-526790"></a>

## impl::stb::stb__InitDXT

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2062 · function

```
void impl::stb::stb__InitDXT()
```

AST · строки 2062–2080

```
2064 Объявляет — int i;
2065 Цикл — for (i = 0; i < 32; i++)
2066   Записывает в stb__Expand5[i] значение uint8((i << 3) | (i >> 2))
2068 Цикл — for (i = 0; i < 64; i++)
2069   Записывает в stb__Expand6[i] значение uint8((i << 2) | (i >> 4))
2071 Цикл — for (i = 0; i < 256 + 16; i++)
2073   Объявляет — int v = i - 8 < 0 ? 0 : i - 8 > 255 ? 255 : i - 8;
2074   Записывает в stb__QuantRBTab[i] значение stb__Expand5[stb__Mul8Bit(v, 31)]
2075   Записывает в stb__QuantGTab[i] значение stb__Expand6[stb__Mul8Bit(v, 63)]
2078 Вызывает stb__PrepareOptTable(&stb__OMatch5[0][0], stb__Expand5, 32)
2079 Вызывает stb__PrepareOptTable(&stb__OMatch6[0][0], stb__Expand6, 64)
```

<a id="sym-526791"></a>

## impl::stb::stb_compress_dxt_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2083 · function

```
void impl::stb::stb_compress_dxt_block(unsigned char * dest,const unsigned char * src,int alpha,int mode)
```

AST · строки 2083–2111

```
2086 Вызывает check(s_initialised_dxtc_decompress)
2088 Объявляет — unsigned char data[16][4];
2090 Если (alpha > 0)
2092   Объявляет — int i;
2093   Если (alpha == 2)
2095     Вызывает CompressAlphaBtc2u(src, dest)
2097   Иначе
2099     Вызывает stb__CompressAlphaBlock(dest, (unsigned char*)src + 3, 4)
2101   Обновляет dest операцией += с 8
2104   Вызывает FMemory::Memcpy(data, src, 4 * 16)
2105   Цикл — for (i = 0; i < 16; ++i)
2106     Записывает в data[i][3] значение 255
2107   Записывает в src значение &data[0][0]
2110 Вызывает stb__CompressColorBlock(dest, (unsigned char*)src, mode)
```

<a id="sym-526792"></a>

## impl::stb::stb_compress_bc4_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2113 · function

```
void impl::stb::stb_compress_bc4_block(unsigned char * dest,const unsigned char * src)
```

AST · строки 2113–2116

```
2115 Вызывает stb__CompressAlphaBlock(dest, (unsigned char*)src, 1)
```

<a id="sym-526793"></a>

## impl::stb::stb_compress_bc5_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2118 · function

```
void impl::stb::stb_compress_bc5_block(unsigned char * dest,const unsigned char * src)
```

AST · строки 2118–2122

```
2120 Вызывает stb__CompressAlphaBlock(dest, (unsigned char*)src, 2)
2121 Вызывает stb__CompressAlphaBlock(dest + 8, (unsigned char*)src + 1, 2)
```

<a id="sym-526794"></a>

## impl::astcrt::getbit

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2151 · function

```
bool impl::astcrt::getbit(size_t number,size_t n)
```

AST · строки 2151–2153

```
2152 Возвращает (number >> n) & 1
```

<a id="sym-526795"></a>

## impl::astcrt::getbits

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2155 · function

```
uint8 impl::astcrt::getbits(uint8 number,uint8 msb,uint8 lsb)
```

AST · строки 2155–2158

```
2156 Объявляет — int count = msb - lsb + 1;
2157 Возвращает static_cast<uint8>((number >> lsb) & ((1 << count) - 1))
```

<a id="sym-526796"></a>

## impl::astcrt::orbits8_ptr

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2160 · function

```
void impl::astcrt::orbits8_ptr(uint8 * ptr,size_t bitoffset,size_t number,size_t bitcount)
```

AST · строки 2160–2186

```
2164 Вызывает miro_check(bitcount <= 8)
2165 Вызывает miro_check((number >> bitcount) == 0)
2167 Объявляет — size_t index = bitoffset / 8;
2168 Объявляет — size_t shift = bitoffset % 8;
2178 Объявляет — uint8* p = ptr + index;
2179 Объявляет — size_t mask = number << shift;
2181 Вызывает miro_check((p[0] & mask) == 0)
2182 Вызывает miro_check((p[1] & (mask >> 8)) == 0)
2184 Обновляет p[0] операцией |= с static_cast<uint8>(mask & 0xFF)
2185 Обновляет p[1] операцией |= с static_cast<uint8>((mask >> 8) & 0xFF)
```

<a id="sym-526797"></a>

## impl::astcrt::getbytes2

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2188 · function

```
uint16 impl::astcrt::getbytes2(const uint8 * ptr,size_t byteoffset)
```

AST · строки 2188–2191

```
2189 Объявляет — const uint8* p = ptr + byteoffset;
2190 Возвращает static_cast<uint16>((p[1] << 8) | p[0])
```

<a id="sym-526798"></a>

## impl::astcrt::setbytes2

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2193 · function

```
void impl::astcrt::setbytes2(uint8 * ptr,size_t byteoffset,uint16 bytes)
```

AST · строки 2193–2196

```
2194 Записывает в ptr[byteoffset + 0] значение static_cast<uint8>(bytes & 0xFF)
2195 Записывает в ptr[byteoffset + 1] значение static_cast<uint8>((bytes >> 8) & 0xFF)
```

<a id="sym-526799"></a>

## impl::astcrt::split_high_low

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2198 · function

```
void impl::astcrt::split_high_low(uint8 n,size_t i,uint8 & high,uint8 & low)
```

AST · строки 2198–2205

```
2199 Вызывает miro_check(i < 8)
2201 Объявляет — uint8 low_mask = static_cast<uint8>((1 << i) - 1);
2203 Записывает в low значение n & low_mask
2204 Записывает в high значение static_cast<uint8>(n >> i)
```

<a id="sym-526800"></a>

## impl::astcrt::bitwriter::bitwriter

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2209 · function

```
impl::astcrt::bitwriter::bitwriter(uint8 * ptr)
```

AST · строки 2209–2214

```
2209 Инициализирует — : ptr_(ptr), bitoffset_(0)
2209 Пустое тело функции.
```

<a id="sym-526801"></a>

## impl::astcrt::bitwriter::write8

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2217 · function

```
void impl::astcrt::bitwriter::write8(uint8 number,size_t bitcount)
```

AST · строки 2217–2221

```
2218 Вызывает orbits8_ptr(ptr_, bitoffset_, number, bitcount)
2220 Обновляет bitoffset_ операцией += с bitcount
```

<a id="sym-526802"></a>

## impl::astcrt::bitwriter::offset

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2223 · function

```
size_t impl::astcrt::bitwriter::offset() const
```

AST · строки 2223–2223

```
2223 Возвращает bitoffset_
```

<a id="sym-526803"></a>

## impl::astcrt::reverse_byte

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2257 · function

```
uint8 impl::astcrt::reverse_byte(uint8 number)
```

Возвращает результат индексирования bit_reverse_table значением number. Проверка допустимости индекса внутри оператора [] зависит от типа bit_reverse_table.

AST · строки 2257–2259

```
2258 Возвращает bit_reverse_table[number]
```

<a id="sym-526804"></a>

## impl::astcrt::reverse_bytes

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2269 · function

```
void impl::astcrt::reverse_bytes(const uint8 * source,size_t bytecount,uint8 * target)
```

AST · строки 2269–2278

```
2273 Цикл — for (int i = 0; i < static_cast<int>(bytecount); ++i)
2275   Вызывает miro_check((reverse_byte(source[i]) & target[-i]) == 0)
2276   Записывает в target[-i] значение target[-i] | reverse_byte(source[i])
```

<a id="sym-526805"></a>

## impl::astcrt::copy_bytes

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2280 · function

```
void impl::astcrt::copy_bytes(const uint8 * source,size_t bytecount,uint8 * target,size_t bitoffset)
```

AST · строки 2280–2286

```
2282 Цикл — for (size_t i = 0; i < bytecount; ++i)
2284   Вызывает orbits8_ptr(target, bitoffset + i * 8, source[i], 8)
```

<a id="sym-526806"></a>

## impl::astcrt::vec3_t::vec3_t

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2315 · function

```
impl::astcrt::vec3_t::vec3_t()
```

AST · строки 2315–2315

```
2315 Пустое тело функции.
```

<a id="sym-526807"></a>

## impl::astcrt::vec3_t::vec3_t

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2316 · function

```
impl::astcrt::vec3_t::vec3_t(T x_,T y_,T z_)
```

AST · строки 2316–2316

```
2316 Инициализирует — : r(x_), g(y_), b(z_)
2316 Пустое тело функции.
```

<a id="sym-526808"></a>

## impl::astcrt::vec3_t::components

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2317 · function

```
T & impl::astcrt::vec3_t::components(size_t i)
```

Границы Ctags · строки 2317–2317

```
2317 Возвращает ((T*)this)[i]
```

<a id="sym-526809"></a>

## impl::astcrt::vec3_t::components

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2318 · function

```
const T & impl::astcrt::vec3_t::components(size_t i) const
```

Границы Ctags · строки 2318–2318

```
2318 Возвращает ((T*)this)[i]
```

<a id="sym-526810"></a>

## impl::astcrt::vec4_t::vec4_t

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2329 · function

```
impl::astcrt::vec4_t::vec4_t()
```

AST · строки 2329–2329

```
2329 Пустое тело функции.
```

<a id="sym-526811"></a>

## impl::astcrt::vec4_t::vec4_t

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2330 · function

```
impl::astcrt::vec4_t::vec4_t(T x_,T y_,T z_,T w_)
```

AST · строки 2330–2330

```
2330 Инициализирует — : r(x_), g(y_), b(z_), a(w_)
2330 Пустое тело функции.
```

<a id="sym-526812"></a>

## impl::astcrt::vec4_t::rgb

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2331 · function

```
vec3_t<T> impl::astcrt::vec4_t::rgb() const
```

AST · строки 2331–2331

```
2331 Возвращает vec3_t<T>(r, g, b)
```

<a id="sym-526813"></a>

## impl::astcrt::vec4_t::components

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2332 · function

```
T & impl::astcrt::vec4_t::components(size_t i)
```

Границы Ctags · строки 2332–2332

```
2332 Возвращает ((T*)this)[i]
```

<a id="sym-526814"></a>

## impl::astcrt::vec4_t::components

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2333 · function

```
const T & impl::astcrt::vec4_t::components(size_t i) const
```

Границы Ctags · строки 2333–2333

```
2333 Возвращает ((T*)this)[i]
```

<a id="sym-526815"></a>

## impl::astcrt::operator +

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2341 · function

```
vec3_t<T> impl::astcrt::operator +(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2341–2348

```
2343 Объявляет — vec3_t<T> result;
2344 Записывает в result.r значение a.r + b.r
2345 Записывает в result.g значение a.g + b.g
2346 Записывает в result.b значение a.b + b.b
2347 Возвращает result
```

<a id="sym-526816"></a>

## impl::astcrt::operator +

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2351 · function

```
vec4_t<T> impl::astcrt::operator +(vec4_t<T> a,vec4_t<T> b)
```

AST · строки 2351–2359

```
2353 Объявляет — vec4_t<T> result;
2354 Записывает в result.r значение a.r + b.r
2355 Записывает в result.g значение a.g + b.g
2356 Записывает в result.b значение a.b + b.b
2357 Записывает в result.a значение a.a + b.a
2358 Возвращает result
```

<a id="sym-526817"></a>

## impl::astcrt::operator -

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2362 · function

```
vec3_t<T> impl::astcrt::operator -(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2362–2369

```
2364 Объявляет — vec3_t<T> result;
2365 Записывает в result.r значение a.r - b.r
2366 Записывает в result.g значение a.g - b.g
2367 Записывает в result.b значение a.b - b.b
2368 Возвращает result
```

<a id="sym-526818"></a>

## impl::astcrt::operator -

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2372 · function

```
vec4_t<T> impl::astcrt::operator -(vec4_t<T> a,vec4_t<T> b)
```

AST · строки 2372–2380

```
2374 Объявляет — vec4_t<T> result;
2375 Записывает в result.r значение a.r - b.r
2376 Записывает в result.g значение a.g - b.g
2377 Записывает в result.b значение a.b - b.b
2378 Записывает в result.a значение a.a - b.a
2379 Возвращает result
```

<a id="sym-526819"></a>

## impl::astcrt::operator *

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2383 · function

```
vec3_t<T> impl::astcrt::operator *(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2383–2390

```
2385 Объявляет — vec3_t<T> result;
2386 Записывает в result.r значение a.r * b.r
2387 Записывает в result.g значение a.g * b.g
2388 Записывает в result.b значение a.b * b.b
2389 Возвращает result
```

<a id="sym-526820"></a>

## impl::astcrt::operator *

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2393 · function

```
vec4_t<T> impl::astcrt::operator *(vec4_t<T> a,vec4_t<T> b)
```

AST · строки 2393–2401

```
2395 Объявляет — vec4_t<T> result;
2396 Записывает в result.r значение a.r * b.r
2397 Записывает в result.g значение a.g * b.g
2398 Записывает в result.b значение a.b * b.b
2399 Записывает в result.a значение a.a * b.a
2400 Возвращает result
```

<a id="sym-526821"></a>

## impl::astcrt::operator /

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2404 · function

```
vec4_t<T> impl::astcrt::operator /(vec4_t<T> a,vec4_t<T> b)
```

AST · строки 2404–2412

```
2406 Объявляет — vec4_t<T> result;
2407 Записывает в result.r значение a.r / b.r
2408 Записывает в result.g значение a.g / b.g
2409 Записывает в result.b значение a.b / b.b
2410 Записывает в result.a значение a.a / b.a
2411 Возвращает result
```

<a id="sym-526822"></a>

## impl::astcrt::operator *

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2415 · function

```
vec3_t<T> impl::astcrt::operator *(vec3_t<T> a,T b)
```

AST · строки 2415–2422

```
2417 Объявляет — vec3_t<T> result;
2418 Записывает в result.r значение a.r * b
2419 Записывает в result.g значение a.g * b
2420 Записывает в result.b значение a.b * b
2421 Возвращает result
```

<a id="sym-526823"></a>

## impl::astcrt::operator *

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2425 · function

```
vec4_t<T> impl::astcrt::operator *(vec4_t<T> a,T b)
```

AST · строки 2425–2433

```
2427 Объявляет — vec4_t<T> result;
2428 Записывает в result.r значение a.r * b
2429 Записывает в result.g значение a.g * b
2430 Записывает в result.b значение a.b * b
2431 Записывает в result.a значение a.a * b
2432 Возвращает result
```

<a id="sym-526824"></a>

## impl::astcrt::operator /

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2436 · function

```
vec3_t<T> impl::astcrt::operator /(vec3_t<T> a,T b)
```

AST · строки 2436–2443

```
2438 Объявляет — vec3_t<T> result;
2439 Записывает в result.r значение a.r / b
2440 Записывает в result.g значение a.g / b
2441 Записывает в result.b значение a.b / b
2442 Возвращает result
```

<a id="sym-526825"></a>

## impl::astcrt::operator /

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2446 · function

```
vec4_t<T> impl::astcrt::operator /(vec4_t<T> a,T b)
```

AST · строки 2446–2454

```
2448 Объявляет — vec4_t<T> result;
2449 Записывает в result.r значение a.r / b
2450 Записывает в result.g значение a.g / b
2451 Записывает в result.b значение a.b / b
2452 Записывает в result.a значение a.a / b
2453 Возвращает result
```

<a id="sym-526826"></a>

## impl::astcrt::operator /

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2457 · function

```
vec3_t<T> impl::astcrt::operator /(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2457–2464

```
2459 Объявляет — vec3_t<T> result;
2460 Записывает в result.x значение a.x / b.x
2461 Записывает в result.y значение a.y / b.y
2462 Записывает в result.z значение a.z / b.z
2463 Возвращает result
```

<a id="sym-526827"></a>

## impl::astcrt::operator ==

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2467 · function

```
bool impl::astcrt::operator ==(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2467–2470

```
2469 Возвращает a.r == b.r && a.g == b.g && a.b == b.b
```

<a id="sym-526828"></a>

## impl::astcrt::operator ==

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2473 · function

```
bool impl::astcrt::operator ==(vec4_t<T> a,vec4_t<T> b)
```

AST · строки 2473–2476

```
2475 Возвращает a.r == b.r && a.g == b.g && a.b == b.b && a.a == b.a
```

<a id="sym-526829"></a>

## impl::astcrt::operator !=

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2479 · function

```
bool impl::astcrt::operator !=(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2479–2482

```
2481 Возвращает a.r != b.r || a.g != b.g || a.b != b.b
```

<a id="sym-526830"></a>

## impl::astcrt::dot

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2485 · function

```
T impl::astcrt::dot(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2485–2488

```
2487 Возвращает a.r * b.r + a.g * b.g + a.b * b.b
```

<a id="sym-526831"></a>

## impl::astcrt::dot

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2490 · function

```
T impl::astcrt::dot(vec4_t<T> a,vec4_t<T> b)
```

AST · строки 2490–2493

```
2492 Возвращает a.r * b.r + a.g * b.g + a.b * b.b + a.a * b.a
```

<a id="sym-526832"></a>

## impl::astcrt::quadrance

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2496 · function

```
T impl::astcrt::quadrance(vec3_t<T> a)
```

Возвращает результат dot с аргументами a, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2496–2499

```
2498 Возвращает dot(a, a)
```

<a id="sym-526833"></a>

## impl::astcrt::quadrance

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2502 · function

```
T impl::astcrt::quadrance(vec4_t<T> a)
```

Возвращает результат dot с аргументами a, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2502–2505

```
2504 Возвращает dot(a, a)
```

<a id="sym-526834"></a>

## impl::astcrt::norm

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2508 · function

```
T impl::astcrt::norm(vec3_t<T> a)
```

AST · строки 2508–2511

```
2510 Возвращает static_cast<T>(sqrt(quadrance(a)))
```

<a id="sym-526835"></a>

## impl::astcrt::norm

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2514 · function

```
T impl::astcrt::norm(vec4_t<T> a)
```

AST · строки 2514–2517

```
2516 Возвращает static_cast<T>(sqrt(quadrance(a)))
```

<a id="sym-526836"></a>

## impl::astcrt::distance

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2520 · function

```
T impl::astcrt::distance(vec3_t<T> a,vec3_t<T> b)
```

Возвращает результат norm с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2520–2523

```
2522 Возвращает norm(a - b)
```

<a id="sym-526837"></a>

## impl::astcrt::qd

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2526 · function

```
T impl::astcrt::qd(vec3_t<T> a,vec3_t<T> b)
```

Возвращает результат quadrance с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2526–2529

```
2528 Возвращает quadrance(a - b)
```

<a id="sym-526838"></a>

## impl::astcrt::signorm

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2532 · function

```
vec3_t<T> impl::astcrt::signorm(vec3_t<T> a)
```

AST · строки 2532–2543

```
2534 Объявляет — T x = norm(a);
2539 Если (x == 0.0)
2540   Возвращает vec3_t<T>(0, 1, 0)
2542 Возвращает a / x
```

<a id="sym-526839"></a>

## impl::astcrt::signorm

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2546 · function

```
vec4_t<T> impl::astcrt::signorm(vec4_t<T> a)
```

AST · строки 2546–2557

```
2548 Объявляет — T x = norm(a);
2553 Если (x == 0.0)
2554   Возвращает vec4_t<T>(0, 1, 0, 0)
2556 Возвращает a / x
```

<a id="sym-526840"></a>

## impl::astcrt::vecmin

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2560 · function

```
vec3_t<T> impl::astcrt::vecmin(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2560–2567

```
2562 Объявляет — vec3_t<T> result;
2563 Записывает в result.x значение FMath::Min(a.x, b.x)
2564 Записывает в result.y значение FMath::Min(a.y, b.y)
2565 Записывает в result.z значение FMath::Min(a.z, b.z)
2566 Возвращает result
```

<a id="sym-526841"></a>

## impl::astcrt::vecmax

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2570 · function

```
vec3_t<T> impl::astcrt::vecmax(vec3_t<T> a,vec3_t<T> b)
```

AST · строки 2570–2577

```
2572 Объявляет — vec3_t<T> result;
2573 Записывает в result.x значение FMath::Max(a.x, b.x)
2574 Записывает в result.y значение FMath::Max(a.y, b.y)
2575 Записывает в result.z значение FMath::Max(a.z, b.z)
2576 Возвращает result
```

<a id="sym-526842"></a>

## impl::astcrt::qd_to_line

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2580 · function

```
T impl::astcrt::qd_to_line(vec3_t<T> m,vec3_t<T> k,T kk,vec3_t<T> p)
```

AST · строки 2580–2585

```
2582 Объявляет — T t = dot(p - m, k) / kk;
2583 Объявляет — vec3_t<T> q = k * t + m;
2584 Возвращает qd(p, q)
```

<a id="sym-526843"></a>

## impl::astcrt::is_greyscale

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2588 · function

```
bool impl::astcrt::is_greyscale(vec3i_t color)
```

AST · строки 2588–2592

```
2591 Возвращает color.r == color.g && color.g == color.b
```

<a id="sym-526844"></a>

## impl::astcrt::luminance

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2594 · function

```
int impl::astcrt::luminance(vec3i_t color)
```

AST · строки 2594–2597

```
2596 Возвращает (color.r + color.g + color.b) / 3
```

<a id="sym-526845"></a>

## impl::astcrt::approx_equal

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2599 · function

```
bool impl::astcrt::approx_equal(vec3i_t a,vec3i_t b,int32 Epsilon)
```

AST · строки 2599–2602

```
2601 Возвращает quadrance(a - b) <= Epsilon
```

<a id="sym-526846"></a>

## impl::astcrt::approx_equal

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2604 · function

```
bool impl::astcrt::approx_equal(vec4i_t a,vec4i_t b,int32 Epsilon)
```

AST · строки 2604–2607

```
2606 Возвращает quadrance(a - b) <= Epsilon
```

<a id="sym-526847"></a>

## impl::astcrt::clamp_rgb

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2609 · function

```
vec3i_t impl::astcrt::clamp_rgb(vec3i_t color)
```

AST · строки 2609–2616

```
2611 Объявляет — vec3i_t result;
2612 Записывает в result.r значение FMath::Clamp(color.r, 0, 255)
2613 Записывает в result.g значение FMath::Clamp(color.g, 0, 255)
2614 Записывает в result.b значение FMath::Clamp(color.b, 0, 255)
2615 Возвращает result
```

<a id="sym-526848"></a>

## impl::astcrt::clamp_rgb

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2618 · function

```
vec3f_t impl::astcrt::clamp_rgb(vec3f_t color)
```

AST · строки 2618–2625

```
2620 Объявляет — vec3f_t result;
2621 Записывает в result.r значение FMath::Clamp(color.r, 0.0f, 255.0f)
2622 Записывает в result.g значение FMath::Clamp(color.g, 0.0f, 255.0f)
2623 Записывает в result.b значение FMath::Clamp(color.b, 0.0f, 255.0f)
2624 Возвращает result
```

<a id="sym-526849"></a>

## impl::astcrt::clamp_rgba

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2627 · function

```
vec4f_t impl::astcrt::clamp_rgba(vec4f_t color)
```

AST · строки 2627–2635

```
2629 Объявляет — vec4f_t result;
2630 Записывает в result.r значение FMath::Clamp(color.r, 0.0f, 255.0f)
2631 Записывает в result.g значение FMath::Clamp(color.g, 0.0f, 255.0f)
2632 Записывает в result.b значение FMath::Clamp(color.b, 0.0f, 255.0f)
2633 Записывает в result.a значение FMath::Clamp(color.a, 0.0f, 255.0f)
2634 Возвращает result
```

<a id="sym-526850"></a>

## impl::astcrt::is_rgb

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2637 · function

```
bool impl::astcrt::is_rgb(float color)
```

AST · строки 2637–2640

```
2639 Возвращает color >= 0.0f && color <= 255.0f
```

<a id="sym-526851"></a>

## impl::astcrt::is_rgb

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2642 · function

```
bool impl::astcrt::is_rgb(vec3f_t color)
```

AST · строки 2642–2645

```
2644 Возвращает is_rgb(color.r) && is_rgb(color.g) && is_rgb(color.b)
```

<a id="sym-526852"></a>

## impl::astcrt::floor

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2647 · function

```
vec3i_t impl::astcrt::floor(vec3f_t color)
```

AST · строки 2647–2654

```
2649 Объявляет — vec3i_t result;
2650 Записывает в result.r значение static_cast<int>(FMath::Floor(color.r))
2651 Записывает в result.g значение static_cast<int>(FMath::Floor(color.g))
2652 Записывает в result.b значение static_cast<int>(FMath::Floor(color.b))
2653 Возвращает result
```

<a id="sym-526853"></a>

## impl::astcrt::round

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2656 · function

```
vec3i_t impl::astcrt::round(vec3f_t color)
```

AST · строки 2656–2663

```
2658 Объявляет — vec3i_t result;
2659 Записывает в result.r значение static_cast<int>(FMath::RoundToInt32(color.r))
2660 Записывает в result.g значение static_cast<int>(FMath::RoundToInt32(color.g))
2661 Записывает в result.b значение static_cast<int>(FMath::RoundToInt32(color.b))
2662 Возвращает result
```

<a id="sym-526854"></a>

## impl::astcrt::round

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2665 · function

```
vec4i_t impl::astcrt::round(vec4f_t color)
```

AST · строки 2665–2673

```
2667 Объявляет — vec4i_t result;
2668 Записывает в result.r значение static_cast<int>(FMath::RoundToInt32(color.r))
2669 Записывает в result.g значение static_cast<int>(FMath::RoundToInt32(color.g))
2670 Записывает в result.b значение static_cast<int>(FMath::RoundToInt32(color.b))
2671 Записывает в result.a значение static_cast<int>(FMath::RoundToInt32(color.a))
2672 Возвращает result
```

<a id="sym-526855"></a>

## impl::astcrt::to_vec3i

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2675 · function

```
vec3i_t impl::astcrt::to_vec3i(unorm8_t color)
```

AST · строки 2675–2682

```
2677 Объявляет — vec3i_t result;
2678 Записывает в result.r значение color.channels.r
2679 Записывает в result.g значение color.channels.g
2680 Записывает в result.b значение color.channels.b
2681 Возвращает result
```

<a id="sym-526856"></a>

## impl::astcrt::to_vec4i

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2684 · function

```
vec4i_t impl::astcrt::to_vec4i(unorm8_t color)
```

AST · строки 2684–2692

```
2686 Объявляет — vec4i_t result;
2687 Записывает в result.r значение color.channels.r
2688 Записывает в result.g значение color.channels.g
2689 Записывает в result.b значение color.channels.b
2690 Записывает в result.a значение color.channels.a
2691 Возвращает result
```

<a id="sym-526857"></a>

## impl::astcrt::to_vec3i

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2694 · function

```
vec3i_t impl::astcrt::to_vec3i(vec3f_t color)
```

AST · строки 2694–2701

```
2696 Объявляет — vec3i_t result;
2697 Записывает в result.r значение static_cast<int>(color.r)
2698 Записывает в result.g значение static_cast<int>(color.g)
2699 Записывает в result.b значение static_cast<int>(color.b)
2700 Возвращает result
```

<a id="sym-526858"></a>

## impl::astcrt::to_vec3f

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2703 · function

```
vec3f_t impl::astcrt::to_vec3f(unorm8_t color)
```

AST · строки 2703–2710

```
2705 Объявляет — vec3f_t result;
2706 Записывает в result.r значение color.channels.r
2707 Записывает в result.g значение color.channels.g
2708 Записывает в result.b значение color.channels.b
2709 Возвращает result
```

<a id="sym-526859"></a>

## impl::astcrt::to_vec4f

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2712 · function

```
vec4f_t impl::astcrt::to_vec4f(unorm8_t color)
```

AST · строки 2712–2720

```
2714 Объявляет — vec4f_t result;
2715 Записывает в result.r значение color.channels.r
2716 Записывает в result.g значение color.channels.g
2717 Записывает в result.b значение color.channels.b
2718 Записывает в result.a значение color.channels.a
2719 Возвращает result
```

<a id="sym-526860"></a>

## impl::astcrt::to_vec3f

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2722 · function

```
vec3f_t impl::astcrt::to_vec3f(vec3i_t color)
```

AST · строки 2722–2729

```
2724 Объявляет — vec3f_t result;
2725 Записывает в result.r значение static_cast<float>(color.r)
2726 Записывает в result.g значение static_cast<float>(color.g)
2727 Записывает в result.b значение static_cast<float>(color.b)
2728 Возвращает result
```

<a id="sym-526861"></a>

## impl::astcrt::to_vec4f

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2731 · function

```
vec4f_t impl::astcrt::to_vec4f(vec4i_t color)
```

AST · строки 2731–2739

```
2733 Объявляет — vec4f_t result;
2734 Записывает в result.r значение static_cast<float>(color.r)
2735 Записывает в result.g значение static_cast<float>(color.g)
2736 Записывает в result.b значение static_cast<float>(color.b)
2737 Записывает в result.a значение static_cast<float>(color.a)
2738 Возвращает result
```

<a id="sym-526862"></a>

## impl::astcrt::to_unorm8

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2741 · function

```
unorm8_t impl::astcrt::to_unorm8(vec3i_t color)
```

AST · строки 2741–2749

```
2743 Объявляет — unorm8_t result;
2744 Записывает в result.channels.r значение static_cast<uint8>(color.r)
2745 Записывает в result.channels.g значение static_cast<uint8>(color.g)
2746 Записывает в result.channels.b значение static_cast<uint8>(color.b)
2747 Записывает в result.channels.a значение 255
2748 Возвращает result
```

<a id="sym-526863"></a>

## impl::astcrt::to_unorm8

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2751 · function

```
unorm8_t impl::astcrt::to_unorm8(vec4i_t color)
```

AST · строки 2751–2759

```
2753 Объявляет — unorm8_t result;
2754 Записывает в result.channels.r значение static_cast<uint8>(color.r)
2755 Записывает в result.channels.g значение static_cast<uint8>(color.g)
2756 Записывает в result.channels.b значение static_cast<uint8>(color.b)
2757 Записывает в result.channels.a значение static_cast<uint8>(color.a)
2758 Возвращает result
```

<a id="sym-526864"></a>

## impl::astcrt::unorm8_to_unorm16

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2761 · function

```
unorm16_t impl::astcrt::unorm8_to_unorm16(unorm8_t c8)
```

AST · строки 2761–2770

```
2764 Объявляет — unorm16_t result;
2765 Записывает в result.channels.r значение static_cast<uint16>(c8.channels.r * 257)
2766 Записывает в result.channels.g значение static_cast<uint16>(c8.channels.g * 257)
2767 Записывает в result.channels.b значение static_cast<uint16>(c8.channels.b * 257)
2768 Записывает в result.channels.a значение static_cast<uint16>(c8.channels.a * 257)
2769 Возвращает result
```

<a id="sym-526865"></a>

## impl::astcrt::void_extent_to_physical

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 2777 · function

```
void impl::astcrt::void_extent_to_physical(unorm16_t color,PhysicalBlock * pb)
```

AST · строки 2777–2792

```
2779 Записывает в pb->data[0] значение 0xFC
2780 Записывает в pb->data[1] значение 0xFD
2781 Записывает в pb->data[2] значение 0xFF
2782 Записывает в pb->data[3] значение 0xFF
2783 Записывает в pb->data[4] значение 0xFF
2784 Записывает в pb->data[5] значение 0xFF
2785 Записывает в pb->data[6] значение 0xFF
2786 Записывает в pb->data[7] значение 0xFF
2788 Вызывает setbytes2(pb->data, 8, color.channels.r)
2789 Вызывает setbytes2(pb->data, 10, color.channels.g)
2790 Вызывает setbytes2(pb->data, 12, color.channels.b)
2791 Вызывает setbytes2(pb->data, 14, color.channels.a)
```

<a id="sym-526866"></a>

## impl::astcrt::encode_trits

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3532 · function

```
void impl::astcrt::encode_trits(size_t bits,uint8 b0,uint8 b1,uint8 b2,uint8 b3,uint8 b4,bitwriter & writer)
```

AST · строки 3532–3570

```
3540 Объявляет — uint8 t0, t1, t2, t3, t4;
3541 Объявляет — uint8 m0, m1, m2, m3, m4;
3543 Вызывает split_high_low(b0, bits, t0, m0)
3544 Вызывает split_high_low(b1, bits, t1, m1)
3545 Вызывает split_high_low(b2, bits, t2, m2)
3546 Вызывает split_high_low(b3, bits, t3, m3)
3547 Вызывает split_high_low(b4, bits, t4, m4)
3549 Вызывает miro_check(t0 < 3)
3550 Вызывает miro_check(t1 < 3)
3551 Вызывает miro_check(t2 < 3)
3552 Вызывает miro_check(t3 < 3)
3553 Вызывает miro_check(t4 < 3)
3555 Если (t0 < 3 && t1 < 3 && t2 < 3 && t3 < 3 && t4 < 3)
3557   Объявляет — uint8 packed = integer_from_trits[t4][t3][t2][t1][t0];
3559   Вызывает writer.write8(m0, bits)
3560   Вызывает writer.write8(getbits(packed, 1, 0), 2)
3561   Вызывает writer.write8(m1, bits)
3562   Вызывает writer.write8(getbits(packed, 3, 2), 2)
3563   Вызывает writer.write8(m2, bits)
3564   Вызывает writer.write8(getbits(packed, 4, 4), 1)
3565   Вызывает writer.write8(m3, bits)
3566   Вызывает writer.write8(getbits(packed, 6, 5), 2)
3567   Вызывает writer.write8(m4, bits)
3568   Вызывает writer.write8(getbits(packed, 7, 7), 1)
```

<a id="sym-526867"></a>

## impl::astcrt::encode_quints

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3575 · function

```
void impl::astcrt::encode_quints(size_t bits,uint8 b0,uint8 b1,uint8 b2,bitwriter & writer)
```

AST · строки 3575–3602

```
3580 Объявляет — uint8 q0, q1, q2;
3581 Объявляет — uint8 m0, m1, m2;
3583 Вызывает split_high_low(b0, bits, q0, m0)
3584 Вызывает split_high_low(b1, bits, q1, m1)
3585 Вызывает split_high_low(b2, bits, q2, m2)
3587 Вызывает miro_check(q0 < 5)
3588 Вызывает miro_check(q1 < 5)
3589 Вызывает miro_check(q2 < 5)
3591 Если (q0 < 5 && q1 < 5 && q2 < 5)
3593   Объявляет — uint8 packed = integer_from_quints[q2][q1][q0];
3595   Вызывает writer.write8(m0, bits)
3596   Вызывает writer.write8(getbits(packed, 2, 0), 3)
3597   Вызывает writer.write8(m1, bits)
3598   Вызывает writer.write8(getbits(packed, 4, 3), 2)
3599   Вызывает writer.write8(m2, bits)
3600   Вызывает writer.write8(getbits(packed, 6, 5), 2)
```

<a id="sym-526868"></a>

## impl::astcrt::encode_trits

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3608 · function

```
void impl::astcrt::encode_trits(const uint8 * numbers,size_t count,bitwriter & writer,size_t bits)
```

AST · строки 3608–3621

```
3612 Цикл — for (size_t i = 0; i < count; i += 5)
3613   Объявляет — uint8 b0 = numbers[i + 0];
3614   Объявляет — uint8 b1 = i + 1 >= count ? 0 : numbers[i + 1];
3615   Объявляет — uint8 b2 = i + 2 >= count ? 0 : numbers[i + 2];
3616   Объявляет — uint8 b3 = i + 3 >= count ? 0 : numbers[i + 3];
3617   Объявляет — uint8 b4 = i + 4 >= count ? 0 : numbers[i + 4];
3619   Вызывает encode_trits(bits, b0, b1, b2, b3, b4, writer)
```

<a id="sym-526869"></a>

## impl::astcrt::encode_quints

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3627 · function

```
void impl::astcrt::encode_quints(const uint8 * numbers,size_t count,bitwriter & writer,size_t bits)
```

AST · строки 3627–3637

```
3631 Цикл — for (size_t i = 0; i < count; i += 3)
3632   Объявляет — uint8 b0 = numbers[i + 0];
3633   Объявляет — uint8 b1 = i + 1 >= count ? 0 : numbers[i + 1];
3634   Объявляет — uint8 b2 = i + 2 >= count ? 0 : numbers[i + 2];
3635   Вызывает encode_quints(bits, b0, b1, b2, writer)
```

<a id="sym-526870"></a>

## impl::astcrt::encode_binary

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3643 · function

```
void impl::astcrt::encode_binary(const uint8 * numbers,size_t count,bitwriter & writer,size_t bits)
```

AST · строки 3643–3651

```
3647 Вызывает miro_check(count > 0)
3648 Цикл — for (size_t i = 0; i < count; ++i)
3649   Вызывает writer.write8(numbers[i], bits)
```

<a id="sym-526871"></a>

## impl::astcrt::integer_sequence_encode

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3658 · function

```
void impl::astcrt::integer_sequence_encode(const uint8 * numbers,size_t count,range_t range,bitwriter writer)
```

AST · строки 3658–3682

```
3663 Ветка препроцессора — #ifdef UE_MIRO_DEBUG
3664   Цикл — for (size_t i = 0; i < count; ++i)
3665     Вызывает miro_check(numbers[i] <= range_max_table[range])
3669 Объявляет — size_t bits = bits_trits_quints_table[range][0];
3670 Объявляет — size_t trits = bits_trits_quints_table[range][1];
3671 Объявляет — size_t quints = bits_trits_quints_table[range][2];
3673 Если (trits == 1)
3674   Вызывает encode_trits(numbers, count, writer, bits)
3676 Иначе
3676   Если (quints == 1)
3677     Вызывает encode_quints(numbers, count, writer, bits)
3679   Иначе
3680     Вызывает encode_binary(numbers, count, writer, bits)
```

<a id="sym-526872"></a>

## impl::astcrt::integer_sequence_encode

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3684 · function

```
void impl::astcrt::integer_sequence_encode(const uint8 * numbers,size_t count,range_t range,uint8 * output)
```

AST · строки 3684–3687

```
3686 Вызывает integer_sequence_encode(numbers, count, range, bitwriter(output))
```

<a id="sym-526873"></a>

## impl::astcrt::compute_ise_bitcount

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3693 · function

```
size_t impl::astcrt::compute_ise_bitcount(size_t items,range_t range)
```

AST · строки 3693–3708

```
3695 Объявляет — size_t bits = bits_trits_quints_table[range][0];
3696 Объявляет — size_t trits = bits_trits_quints_table[range][1];
3697 Объявляет — size_t quints = bits_trits_quints_table[range][2];
3699 Если (trits)
3700   Возвращает ((8 + 5 * bits) * items + 4) / 5
3703 Если (quints)
3704   Возвращает ((7 + 3 * bits) * items + 2) / 3
3707 Возвращает items * bits
```

<a id="sym-526874"></a>

## impl::astcrt::quantize_color

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3711 · function

```
uint8 impl::astcrt::quantize_color(range_t quant,int c)
```

AST · строки 3711–3719

```
3713 Вызывает miro_check(c >= 0 && c <= 255)
3714 Если (c >= 0 && c <= 255)
3716   Возвращает color_quantize_table[quant][c]
3718 Возвращает 0
```

<a id="sym-526875"></a>

## impl::astcrt::quantize_color

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3721 · function

```
vec3i_t impl::astcrt::quantize_color(range_t quant,vec3i_t c)
```

AST · строки 3721–3728

```
3723 Объявляет — vec3i_t result;
3724 Записывает в result.r значение color_quantize_table[quant][c.r]
3725 Записывает в result.g значение color_quantize_table[quant][c.g]
3726 Записывает в result.b значение color_quantize_table[quant][c.b]
3727 Возвращает result
```

<a id="sym-526876"></a>

## impl::astcrt::quantize_color

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3730 · function

```
vec4i_t impl::astcrt::quantize_color(range_t quant,vec4i_t c)
```

AST · строки 3730–3738

```
3732 Объявляет — vec4i_t result;
3733 Записывает в result.r значение color_quantize_table[quant][c.r]
3734 Записывает в result.g значение color_quantize_table[quant][c.g]
3735 Записывает в result.b значение color_quantize_table[quant][c.b]
3736 Записывает в result.a значение color_quantize_table[quant][c.a]
3737 Возвращает result
```

<a id="sym-526877"></a>

## impl::astcrt::unquantize_color

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3740 · function

```
uint8 impl::astcrt::unquantize_color(range_t quant,int c)
```

AST · строки 3740–3748

```
3742 Вызывает miro_check(c >= 0 && c <= 255)
3743 Если (c >= 0 && c <= 255)
3745   Возвращает color_unquantize_table[quant][c]
3747 Возвращает 0
```

<a id="sym-526878"></a>

## impl::astcrt::unquantize_color

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3750 · function

```
vec3i_t impl::astcrt::unquantize_color(range_t quant,vec3i_t c)
```

AST · строки 3750–3757

```
3752 Объявляет — vec3i_t result;
3753 Записывает в result.r значение color_unquantize_table[quant][c.r]
3754 Записывает в result.g значение color_unquantize_table[quant][c.g]
3755 Записывает в result.b значение color_unquantize_table[quant][c.b]
3756 Возвращает result
```

<a id="sym-526879"></a>

## impl::astcrt::unquantize_color

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3759 · function

```
vec4i_t impl::astcrt::unquantize_color(range_t quant,vec4i_t c)
```

AST · строки 3759–3767

```
3761 Объявляет — vec4i_t result;
3762 Записывает в result.r значение color_unquantize_table[quant][c.r]
3763 Записывает в result.g значение color_unquantize_table[quant][c.g]
3764 Записывает в result.b значение color_unquantize_table[quant][c.b]
3765 Записывает в result.a значение color_unquantize_table[quant][c.a]
3766 Возвращает result
```

<a id="sym-526880"></a>

## impl::astcrt::color_channel_sum

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3770 · function

```
int impl::astcrt::color_channel_sum(vec3i_t color)
```

AST · строки 3770–3773

```
3772 Возвращает color.r + color.g + color.b
```

<a id="sym-526881"></a>

## impl::astcrt::color_channel_sum

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3775 · function

```
int impl::astcrt::color_channel_sum(vec4i_t color)
```

AST · строки 3775–3778

```
3777 Возвращает color.r + color.g + color.b + color.a
```

<a id="sym-526882"></a>

## impl::astcrt::encode_luminance_direct

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3780 · function

```
void impl::astcrt::encode_luminance_direct(range_t endpoint_quant,int32 v0,int32 v1,uint8 endpoint_quantized[2],uint8 endpoint_unquantized[2])
```

AST · строки 3780–3790

```
3786 Записывает в endpoint_quantized[0] значение quantize_color(endpoint_quant, v0)
3787 Записывает в endpoint_quantized[1] значение quantize_color(endpoint_quant, v1)
3788 Записывает в endpoint_unquantized[0] значение unquantize_color(endpoint_quant, endpoint_quantized[0])
3789 Записывает в endpoint_unquantized[1] значение unquantize_color(endpoint_quant, endpoint_quantized[1])
```

<a id="sym-526883"></a>

## impl::astcrt::encode_rgb_base_scale

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3792 · function

```
void impl::astcrt::encode_rgb_base_scale(range_t endpoint_quant,vec3i_t e1,uint8 scale,uint8 endpoint_quantized[4],vec3i_t endpoint_unquantized[2])
```

AST · строки 3792–3812

```
3798 Объявляет — vec3i_t e1q = quantize_color(endpoint_quant, e1);
3799 Объявляет — vec3i_t e1u = unquantize_color(endpoint_quant, e1q);
3801 Объявляет — uint8 scaleq = color_quantize_table[endpoint_quant][scale];
3802 Объявляет — uint8 scaleu = color_unquantize_table[endpoint_quant][scaleq];
3803 Объявляет — vec3i_t e0u = (e1u * int32(scaleu)) / 256;
3805 Записывает в endpoint_quantized[0] значение static_cast<uint8>(e1q.r)
3806 Записывает в endpoint_quantized[1] значение static_cast<uint8>(e1q.g)
3807 Записывает в endpoint_quantized[2] значение static_cast<uint8>(e1q.b)
3808 Записывает в endpoint_quantized[3] значение static_cast<uint8>(scaleq)
3810 Записывает в endpoint_unquantized[0] значение e0u
3811 Записывает в endpoint_unquantized[1] значение e1u
```

<a id="sym-526884"></a>

## impl::astcrt::encode_rgb_direct

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3814 · function

```
void impl::astcrt::encode_rgb_direct(range_t endpoint_quant,vec3i_t & InOutE0,vec3i_t & InOutE1,uint8 endpoint_quantized[6],vec3i_t endpoint_unquantized[2])
```

AST · строки 3814–3855

```
3820 Объявляет — vec3i_t e0q = quantize_color(endpoint_quant, InOutE0);
3821 Объявляет — vec3i_t e1q = quantize_color(endpoint_quant, InOutE1);
3822 Объявляет — vec3i_t e0u = unquantize_color(endpoint_quant, e0q);
3823 Объявляет — vec3i_t e1u = unquantize_color(endpoint_quant, e1q);
3828 Если (color_channel_sum(e0u) > color_channel_sum(e1u))
3830   Записывает в endpoint_quantized[0] значение static_cast<uint8>(e1q.r)
3831   Записывает в endpoint_quantized[1] значение static_cast<uint8>(e0q.r)
3832   Записывает в endpoint_quantized[2] значение static_cast<uint8>(e1q.g)
3833   Записывает в endpoint_quantized[3] значение static_cast<uint8>(e0q.g)
3834   Записывает в endpoint_quantized[4] значение static_cast<uint8>(e1q.b)
3835   Записывает в endpoint_quantized[5] значение static_cast<uint8>(e0q.b)
3837   Записывает в endpoint_unquantized[0] значение e1u
3838   Записывает в endpoint_unquantized[1] значение e0u
3841   Вызывает Swap(InOutE0, InOutE1)
3843 Иначе
3845   Записывает в endpoint_quantized[0] значение static_cast<uint8>(e0q.r)
3846   Записывает в endpoint_quantized[1] значение static_cast<uint8>(e1q.r)
3847   Записывает в endpoint_quantized[2] значение static_cast<uint8>(e0q.g)
3848   Записывает в endpoint_quantized[3] значение static_cast<uint8>(e1q.g)
3849   Записывает в endpoint_quantized[4] значение static_cast<uint8>(e0q.b)
3850   Записывает в endpoint_quantized[5] значение static_cast<uint8>(e1q.b)
3852   Записывает в endpoint_unquantized[0] значение e0u
3853   Записывает в endpoint_unquantized[1] значение e1u
```

<a id="sym-526885"></a>

## impl::astcrt::encode_rgb_direct

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3858 · function

```
void impl::astcrt::encode_rgb_direct(range_t endpoint_quant,vec4i_t & e0,vec4i_t & e1,uint8 endpoint_quantized[6],vec3i_t endpoint_unquantized[2])
```

AST · строки 3858–3898

```
3864 Объявляет — vec3i_t e0q = quantize_color(endpoint_quant, e0.rgb());
3865 Объявляет — vec3i_t e1q = quantize_color(endpoint_quant, e1.rgb());
3866 Объявляет — vec3i_t e0u = unquantize_color(endpoint_quant, e0q);
3867 Объявляет — vec3i_t e1u = unquantize_color(endpoint_quant, e1q);
3872 Если (color_channel_sum(e0u) > color_channel_sum(e1u))
3874   Записывает в endpoint_quantized[0] значение static_cast<uint8>(e1q.r)
3875   Записывает в endpoint_quantized[1] значение static_cast<uint8>(e0q.r)
3876   Записывает в endpoint_quantized[2] значение static_cast<uint8>(e1q.g)
3877   Записывает в endpoint_quantized[3] значение static_cast<uint8>(e0q.g)
3878   Записывает в endpoint_quantized[4] значение static_cast<uint8>(e1q.b)
3879   Записывает в endpoint_quantized[5] значение static_cast<uint8>(e0q.b)
3881   Записывает в endpoint_unquantized[0] значение e1u
3882   Записывает в endpoint_unquantized[1] значение e0u
3884   Вызывает Swap(e0, e1)
3886 Иначе
3888   Записывает в endpoint_quantized[0] значение static_cast<uint8>(e0q.r)
3889   Записывает в endpoint_quantized[1] значение static_cast<uint8>(e1q.r)
3890   Записывает в endpoint_quantized[2] значение static_cast<uint8>(e0q.g)
3891   Записывает в endpoint_quantized[3] значение static_cast<uint8>(e1q.g)
3892   Записывает в endpoint_quantized[4] значение static_cast<uint8>(e0q.b)
3893   Записывает в endpoint_quantized[5] значение static_cast<uint8>(e1q.b)
3895   Записывает в endpoint_unquantized[0] значение e0u
3896   Записывает в endpoint_unquantized[1] значение e1u
```

<a id="sym-526886"></a>

## impl::astcrt::encode_rgba_direct

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3900 · function

```
void impl::astcrt::encode_rgba_direct(range_t endpoint_quant,vec4i_t & e0,vec4i_t & e1,uint8 endpoint_quantized[8],vec4i_t endpoint_unquantized[2],bool bDualPlane)
```

AST · строки 3900–3964

```
3907 Объявляет — vec4i_t e0q = quantize_color(endpoint_quant, e0);
3908 Объявляет — vec4i_t e1q = quantize_color(endpoint_quant, e1);
3909 Объявляет — vec4i_t e0u = unquantize_color(endpoint_quant, e0q);
3910 Объявляет — vec4i_t e1u = unquantize_color(endpoint_quant, e1q);
3915 Если (color_channel_sum(e0u.rgb()) > color_channel_sum(e1u.rgb()))
3917   Записывает в endpoint_quantized[0] значение static_cast<uint8>(e1q.r)
3918   Записывает в endpoint_quantized[1] значение static_cast<uint8>(e0q.r)
3919   Записывает в endpoint_quantized[2] значение static_cast<uint8>(e1q.g)
3920   Записывает в endpoint_quantized[3] значение static_cast<uint8>(e0q.g)
3921   Записывает в endpoint_quantized[4] значение static_cast<uint8>(e1q.b)
3922   Записывает в endpoint_quantized[5] значение static_cast<uint8>(e0q.b)
3923   Записывает в endpoint_quantized[6] значение static_cast<uint8>(e1q.a)
3924   Записывает в endpoint_quantized[7] значение static_cast<uint8>(e0q.a)
3926   Записывает в endpoint_unquantized[0] значение e1u
3927   Записывает в endpoint_unquantized[1] значение e0u
3929   Вызывает Swap(e0, e1)
3931 Иначе
3933   Записывает в endpoint_quantized[0] значение static_cast<uint8>(e0q.r)
3934   Записывает в endpoint_quantized[1] значение static_cast<uint8>(e1q.r)
3935   Записывает в endpoint_quantized[2] значение static_cast<uint8>(e0q.g)
3936   Записывает в endpoint_quantized[3] значение static_cast<uint8>(e1q.g)
3937   Записывает в endpoint_quantized[4] значение static_cast<uint8>(e0q.b)
3938   Записывает в endpoint_quantized[5] значение static_cast<uint8>(e1q.b)
3939   Записывает в endpoint_quantized[6] значение static_cast<uint8>(e0q.a)
3940   Записывает в endpoint_quantized[7] значение static_cast<uint8>(e1q.a)
3942   Записывает в endpoint_unquantized[0] значение e0u
3943   Записывает в endpoint_unquantized[1] значение e1u
3947 Если (bDualPlane)
3949   Если (e0.a > e1.a)
3951     Записывает в endpoint_quantized[6] значение static_cast<uint8>(e1q.a)
3952     Записывает в endpoint_quantized[7] значение static_cast<uint8>(e0q.a)
3953     Записывает в endpoint_unquantized[0].a значение e1u.a
3954     Записывает в endpoint_unquantized[1].a значение e0u.a
3956   Иначе
3958     Записывает в endpoint_quantized[6] значение static_cast<uint8>(e0q.a)
3959     Записывает в endpoint_quantized[7] значение static_cast<uint8>(e1q.a)
3960     Записывает в endpoint_unquantized[0].a значение e0u.a
3961     Записывает в endpoint_unquantized[1].a значение e1u.a
```

<a id="sym-526887"></a>

## impl::astcrt::encode_la_direct

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3966 · function

```
void impl::astcrt::encode_la_direct(range_t endpoint_quant,vec4i_t e0,vec4i_t e1,uint8 endpoint_quantized[4],vec4i_t endpoint_unquantized[2])
```

AST · строки 3966–3994

```
3972 Объявляет — int32 l0 = (e0.r+e0.g+e0.b)/3;
3973 Объявляет — int32 a0 = e0.a;
3974 Объявляет — int32 l1 = (e1.r+e1.g+e1.b)/3;
3975 Объявляет — int32 a1 = e1.a;
3977 Объявляет — int32 l0q = quantize_color(endpoint_quant, l0);
3978 Объявляет — int32 a0q = quantize_color(endpoint_quant, a0);
3979 Объявляет — int32 l1q = quantize_color(endpoint_quant, l1);
3980 Объявляет — int32 a1q = quantize_color(endpoint_quant, a1);
3982 Объявляет — int32 l0u = unquantize_color(endpoint_quant, l0q);
3983 Объявляет — int32 a0u = unquantize_color(endpoint_quant, a0q);
3984 Объявляет — int32 l1u = unquantize_color(endpoint_quant, l1q);
3985 Объявляет — int32 a1u = unquantize_color(endpoint_quant, a1q);
3987 Записывает в endpoint_quantized[0] значение static_cast<uint8>(l0q)
3988 Записывает в endpoint_quantized[1] значение static_cast<uint8>(l1q)
3989 Записывает в endpoint_quantized[2] значение static_cast<uint8>(a0q)
3990 Записывает в endpoint_quantized[3] значение static_cast<uint8>(a1q)
3992 Записывает в endpoint_unquantized[0] значение vec4i_t(l0u, l0u, l0u, a0u)
3993 Записывает в endpoint_unquantized[1] значение vec4i_t(l1u, l1u, l1u, a1u)
```

<a id="sym-526888"></a>

## impl::astcrt::symbolic_to_physical

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 3997 · function

```
void impl::astcrt::symbolic_to_physical(color_endpoint_mode_t color_endpoint_mode,range_t endpoint_quant,range_t weight_quant,size_t partition_count,const uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES],const uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES+1],PhysicalBlock * pb,bool dual_plane=false)
```

AST · строки 3997–4131

```
4015 Вызывает miro_check(weight_quant <= RANGE_32)
4016 Вызывает miro_check(endpoint_quant < RANGE_MAX)
4017 Вызывает miro_check(color_endpoint_mode < CEM_MAX)
4018 Вызывает miro_check(partition_count == 1)
4019 Вызывает miro_check(compute_ise_bitcount(BLOCK_WIDTH * BLOCK_HEIGHT, weight_quant) < MAXIMUM_ENCODED_WEIGHT_BITS)
4021 Объявляет — size_t n = BLOCK_WIDTH;
4022 Объявляет — size_t m = BLOCK_HEIGHT;
4024 Объявляет — static const bool h_table[RANGE_32 + 1] = { 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1 };
4027 Объявляет — static const uint8 r_table[RANGE_32 + 1] = { 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7 };
4030 Объявляет — bool h = (weight_quant <= RANGE_32) ? h_table[weight_quant] : false;
4031 Объявляет — size_t r = (weight_quant < RANGE_32) ? r_table[weight_quant] : 0;
4033 Объявляет — bool d = dual_plane;
4035 Объявляет — size_t part_value = partition_count - 1;
4037 Объявляет — size_t cem_offset = 13;
4038 Объявляет — size_t ced_offset = 17;
4040 Объявляет — size_t cem_bits = 4;
4041 Объявляет — size_t cem = color_endpoint_mode;
4047 Если (BLOCK_WIDTH == 4 && BLOCK_HEIGHT == 4)
4050   Объявляет — size_t a = m - 2;
4051   Объявляет — size_t b = n - 4;
4053   Вызывает orbits8_ptr(pb->data, 0, getbit(r, 1), 1)
4054   Вызывает orbits8_ptr(pb->data, 1, getbit(r, 2), 1)
4055   Вызывает orbits8_ptr(pb->data, 2, 0, 1)
4056   Вызывает orbits8_ptr(pb->data, 3, 0, 1)
4057   Вызывает orbits8_ptr(pb->data, 4, getbit(r, 0), 1)
4058   Вызывает orbits8_ptr(pb->data, 5, a, 2)
4059   Вызывает orbits8_ptr(pb->data, 7, b, 2)
4060   Вызывает orbits8_ptr(pb->data, 9, h, 1)
4061   Вызывает orbits8_ptr(pb->data, 10, d, 1)
4067 Иначе
4067   Если (BLOCK_WIDTH == 6 && BLOCK_HEIGHT == 6)
4070     Вызывает miro_check(dual_plane == 0)
4073     Объявляет — size_t a = m - 6;
4074     Объявляет — size_t b = n - 6;
4076     Вызывает orbits8_ptr(pb->data, 0, 0, 2)
4077     Вызывает orbits8_ptr(pb->data, 2, getbit(r, 1), 1)
4078     Вызывает orbits8_ptr(pb->data, 3, getbit(r, 2), 1)
4079     Вызывает orbits8_ptr(pb->data, 4, getbit(r, 0), 1)
4080     Вызывает orbits8_ptr(pb->data, 5, a, 2)
4081     Вызывает orbits8_ptr(pb->data, 7, 0, 1)
4082     Вызывает orbits8_ptr(pb->data, 8, 1, 1)
4083     Вызывает orbits8_ptr(pb->data, 9, b, 2)
4089   Иначе
4089     Если (BLOCK_WIDTH == 8 && BLOCK_HEIGHT == 8)
4092       Вызывает miro_check(dual_plane == 0)
4095       Объявляет — size_t a = m - 6;
4096       Объявляет — size_t b = n - 6;
4098       Вызывает orbits8_ptr(pb->data, 0, 0, 2)
4099       Вызывает orbits8_ptr(pb->data, 2, getbit(r, 1), 1)
4100       Вызывает orbits8_ptr(pb->data, 3, getbit(r, 2), 1)
4101       Вызывает orbits8_ptr(pb->data, 4, getbit(r, 0), 1)
4102       Вызывает orbits8_ptr(pb->data, 5, a, 2)
4103       Вызывает orbits8_ptr(pb->data, 7, 0, 1)
4104       Вызывает orbits8_ptr(pb->data, 8, 1, 1)
4105       Вызывает orbits8_ptr(pb->data, 9, b, 2)
4107     Иначе
4109       Вызывает check(false)
4114 Вызывает orbits8_ptr(pb->data, 11, part_value, 2)
4117 Вызывает orbits8_ptr(pb->data, cem_offset, cem, cem_bits)
4119 Вызывает copy_bytes(endpoint_ise, MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES, pb->data, ced_offset)
4121 Вызывает reverse_bytes(weights_ise, MAXIMUM_ENCODED_WEIGHT_BYTES, pb->data + 15)
4123 Если (dual_plane)
4125   Объявляет — size_t bits_for_weights = compute_ise_bitcount(2 * BLOCK_WIDTH * BLOCK_HEIGHT, weight_quant);
4128   Объявляет — size_t secondPlaneChannel = 3;
4129   Вызывает orbits8_ptr(pb->data, 128 - bits_for_weights - 2, secondPlaneChannel, 2)
```

<a id="sym-526889"></a>

## impl::astcrt::symbolic_to_physical

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4134 · function

```
void impl::astcrt::symbolic_to_physical(int32 GRID_WIDTH,int32 GRID_HEIGHT,color_endpoint_mode_t color_endpoint_mode,range_t endpoint_quant,range_t weight_quant,size_t partition_count,const uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES],const uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES+1],PhysicalBlock * pb,bool dual_plane=false)
```

AST · строки 4134–4311

```
4153 Вызывает miro_check(weight_quant <= RANGE_32)
4154 Вызывает miro_check(endpoint_quant < RANGE_MAX)
4155 Вызывает miro_check(color_endpoint_mode < CEM_MAX)
4156 Вызывает miro_check(partition_count == 1)
4157 Вызывает miro_check(compute_ise_bitcount(GRID_WIDTH * GRID_HEIGHT, weight_quant) < MAXIMUM_ENCODED_WEIGHT_BITS)
4159 Объявляет — size_t n = GRID_WIDTH;
4160 Объявляет — size_t m = GRID_HEIGHT;
4162 Объявляет — static const bool h_table[RANGE_32 + 1] = { 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1 };
4165 Объявляет — static const uint8 r_table[RANGE_32 + 1] = { 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7 };
4168 Объявляет — bool h = (weight_quant <= RANGE_32) ? h_table[weight_quant] : false;
4169 Объявляет — size_t r = (weight_quant < RANGE_32) ? r_table[weight_quant] : 0;
4171 Объявляет — bool d = dual_plane;
4173 Объявляет — size_t part_value = partition_count - 1;
4175 Объявляет — size_t cem_offset = 13;
4176 Объявляет — size_t ced_offset = 17;
4178 Объявляет — size_t cem_bits = 4;
4179 Объявляет — size_t cem = color_endpoint_mode;
4185 Если (GRID_WIDTH == 4 && GRID_HEIGHT == 4)
4188   Объявляет — size_t a = m - 2;
4189   Объявляет — size_t b = n - 4;
4191   Вызывает orbits8_ptr(pb->data, 0, getbit(r, 1), 1)
4192   Вызывает orbits8_ptr(pb->data, 1, getbit(r, 2), 1)
4193   Вызывает orbits8_ptr(pb->data, 2, 0, 1)
4194   Вызывает orbits8_ptr(pb->data, 3, 0, 1)
4195   Вызывает orbits8_ptr(pb->data, 4, getbit(r, 0), 1)
4196   Вызывает orbits8_ptr(pb->data, 5, a, 2)
4197   Вызывает orbits8_ptr(pb->data, 7, b, 2)
4198   Вызывает orbits8_ptr(pb->data, 9, h, 1)
4199   Вызывает orbits8_ptr(pb->data, 10, d, 1)
4201 Иначе
4201   Если (GRID_WIDTH == 6 && GRID_HEIGHT == 6)
4204     Вызывает miro_check(dual_plane == 0)
4207     Объявляет — size_t a = m - 6;
4208     Объявляет — size_t b = n - 6;
4210     Вызывает orbits8_ptr(pb->data, 0, 0, 2)
4211     Вызывает orbits8_ptr(pb->data, 2, getbit(r, 1), 1)
4212     Вызывает orbits8_ptr(pb->data, 3, getbit(r, 2), 1)
4213     Вызывает orbits8_ptr(pb->data, 4, getbit(r, 0), 1)
4214     Вызывает orbits8_ptr(pb->data, 5, a, 2)
4215     Вызывает orbits8_ptr(pb->data, 7, 0, 1)
4216     Вызывает orbits8_ptr(pb->data, 8, 1, 1)
4217     Вызывает orbits8_ptr(pb->data, 9, b, 2)
4219   Иначе
4219     Если (GRID_WIDTH == 8 && GRID_HEIGHT == 8)
4222       Вызывает miro_check(dual_plane == 0)
4225       Объявляет — size_t a = m - 6;
4226       Объявляет — size_t b = n - 6;
4228       Вызывает orbits8_ptr(pb->data, 0, 0, 2)
4229       Вызывает orbits8_ptr(pb->data, 2, getbit(r, 1), 1)
4230       Вызывает orbits8_ptr(pb->data, 3, getbit(r, 2), 1)
4231       Вызывает orbits8_ptr(pb->data, 4, getbit(r, 0), 1)
4232       Вызывает orbits8_ptr(pb->data, 5, a, 2)
4233       Вызывает orbits8_ptr(pb->data, 7, 0, 1)
4234       Вызывает orbits8_ptr(pb->data, 8, 1, 1)
4235       Вызывает orbits8_ptr(pb->data, 9, b, 2)
4237     Иначе
4237       Если (GRID_WIDTH == 7 && GRID_HEIGHT == 7)
4239         Если (weight_quant == RANGE_3)
4242           Ветка препроцессора — #ifdef UE_MIRO_DEBUG
4243             Объявляет — size_t a = m - 6;
4244             Объявляет — size_t b = n - 6;
4245             Вызывает orbits8_ptr(pb->data, 0, 0, 2)
4246             Вызывает orbits8_ptr(pb->data, 2, getbit(r, 1), 1)
4247             Вызывает orbits8_ptr(pb->data, 3, getbit(r, 2), 1)
4248             Вызывает orbits8_ptr(pb->data, 4, getbit(r, 0), 1)
4249             Вызывает orbits8_ptr(pb->data, 5, a, 2)
4250             Вызывает orbits8_ptr(pb->data, 7, 0, 1)
4251             Вызывает orbits8_ptr(pb->data, 8, 1, 1)
4252             Вызывает orbits8_ptr(pb->data, 9, b, 2)
4253             Вызывает check(pb->data[0] == 0b00110100)
4254             Вызывает check(pb->data[1] == 0b011)
4255             Ветка препроцессора — #else
4256               Записывает в pb->data[0] значение 0b00110100
4257               Записывает в pb->data[1] значение 0b011
4260         Иначе
4263           Вызывает miro_check(weight_quant == RANGE_2)
4265           Ветка препроцессора — #ifdef UE_MIRO_DEBUG
4266             Объявляет — size_t a = m - 6;
4267             Объявляет — size_t b = n - 6;
4268             Вызывает orbits8_ptr(pb->data, 0, 0, 2)
4269             Вызывает orbits8_ptr(pb->data, 2, getbit(r, 1), 1)
4270             Вызывает orbits8_ptr(pb->data, 3, getbit(r, 2), 1)
4271             Вызывает orbits8_ptr(pb->data, 4, getbit(r, 0), 1)
4272             Вызывает orbits8_ptr(pb->data, 5, a, 2)
4273             Вызывает orbits8_ptr(pb->data, 7, 0, 1)
4274             Вызывает orbits8_ptr(pb->data, 8, 1, 1)
4275             Вызывает orbits8_ptr(pb->data, 9, b, 2)
4276             Вызывает check(pb->data[0] == 0b00100100)
4277             Вызывает check(pb->data[1] == 0b011)
4278             Ветка препроцессора — #else
4279               Записывает в pb->data[0] значение 0b00100100
4280               Записывает в pb->data[1] значение 0b011
4285         Вызывает miro_check(!dual_plane)
4287       Иначе
4289         Вызывает check(false)
4294 Вызывает orbits8_ptr(pb->data, 11, part_value, 2)
4297 Вызывает orbits8_ptr(pb->data, cem_offset, cem, cem_bits)
4299 Вызывает copy_bytes(endpoint_ise, MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES, pb->data, ced_offset)
4301 Вызывает reverse_bytes(weights_ise, MAXIMUM_ENCODED_WEIGHT_BYTES, pb->data + 15)
4303 Если (dual_plane)
4305   Объявляет — size_t bits_for_weights = compute_ise_bitcount(2 * GRID_WIDTH * GRID_HEIGHT, weight_quant);
4308   Объявляет — size_t secondPlaneChannel = 3;
4309   Вызывает orbits8_ptr(pb->data, 128 - bits_for_weights - 2, secondPlaneChannel, 2)
```

<a id="sym-526890"></a>

## impl::astcrt::quantize_weight

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4314 · function

```
uint8 impl::astcrt::quantize_weight(range_t weight_quant,size_t weight)
```

AST · строки 4314–4326

```
4316 Вызывает miro_check(weight_quant <= RANGE_32)
4319 Если (weight > 1024)
4319   Записывает в weight значение 1024
4321 Если ((weight_quant <= RANGE_32) && (weight <= 1024))
4323   Возвращает weight_quantize_table[weight_quant][weight]
4325 Возвращает 0
```

<a id="sym-526891"></a>

## impl::astcrt::project

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4343 · function

```
size_t impl::astcrt::project(size_t k,size_t m,size_t t)
```

AST · строки 4343–4350

```
4345 Вызывает miro_check(k > 0)
4349 Возвращает size_t(FMath::Max(0, FMath::Min(int(k), int(t) - int(m))) * 1024) / k
```

<a id="sym-526892"></a>

## impl::astcrt::project

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4356 · function

```
size_t impl::astcrt::project(vec3i_t k,int kk,vec3i_t m,vec3i_t t)
```

AST · строки 4356–4360

```
4358 Вызывает miro_check(kk > 0)
4359 Возвращает static_cast<size_t>(FMath::Clamp(dot(t - m, k) * 1024 / kk, 0, 1024))
```

<a id="sym-526893"></a>

## impl::astcrt::project

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4362 · function

```
size_t impl::astcrt::project(vec4i_t k,int kk,vec4i_t m,vec4i_t t)
```

AST · строки 4362–4366

```
4364 Вызывает miro_check(kk > 0)
4365 Возвращает static_cast<size_t>(FMath::Clamp(dot(t - m, k) * 1024 / kk, 0, 1024))
```

<a id="sym-526894"></a>

## impl::astcrt::calculate_quantized_weights_luminance

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4369 · function

```
void impl::astcrt::calculate_quantized_weights_luminance(const uint8 texels[BLOCK_TEXEL_COUNT],range_t quant,uint8 l0,uint8 l1,uint8 weights[BLOCK_TEXEL_COUNT])
```

AST · строки 4369–4395

```
4375 Вызывает miro_check(l0 <= l1)
4376 Если (l0 < l1)
4378   Объявляет — size_t k = l1 - l0;
4379   Объявляет — size_t m = l0;
4381   Цикл — for (size_t i = 0; i < BLOCK_TEXEL_COUNT; ++i)
4383     Объявляет — size_t t = static_cast<size_t>(texels[i]);
4384     Записывает в weights[i] значение quantize_weight(quant, project(k, m, t))
4387 Иначе
4389   Цикл — for (size_t i = 0; i < BLOCK_TEXEL_COUNT; ++i)
4391     Вызывает miro_check(static_cast<size_t>(texels[i]) == l0)
4392     Записывает в weights[i] значение quantize_weight(quant, 0)
```

<a id="sym-526895"></a>

## impl::astcrt::calculate_quantized_weights_channel

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4399 · function

```
void impl::astcrt::calculate_quantized_weights_channel(const unorm8_t texels[BLOCK_TEXEL_COUNT],range_t quant,uint8 l0,uint8 l1,uint8 weights[BLOCK_TEXEL_COUNT],int channel)
```

AST · строки 4399–4426

```
4406 Если (l0 == l1)
4408   Цикл — for (size_t i = 0; i < BLOCK_TEXEL_COUNT; ++i)
4410     Записывает в weights[i] значение 0
4413 Иначе
4415   Вызывает miro_check(l0 < l1)
4417   Объявляет — size_t k = l1 - l0;
4418   Объявляет — size_t m = l0;
4420   Цикл — for (size_t i = 0; i < BLOCK_TEXEL_COUNT; ++i)
4422     Объявляет — size_t t = static_cast<size_t>(texels[i].components[channel]);
4423     Записывает в weights[i] значение quantize_weight(quant, project(k, m, t))
```

<a id="sym-526896"></a>

## impl::astcrt::calculate_quantized_weights_rgb

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4430 · function

```
void impl::astcrt::calculate_quantized_weights_rgb(const unorm8_t texels[BLOCK_TEXEL_COUNT],range_t quant,vec3i_t e0,vec3i_t e1,uint8 weights[BLOCK_TEXEL_COUNT])
```

AST · строки 4430–4454

```
4436 Если (e0 == e1)
4438   Цикл — for (size_t i = 0; i < BLOCK_TEXEL_COUNT; ++i)
4440     Записывает в weights[i] значение 0
4443 Иначе
4445   Объявляет — vec3i_t k = e1 - e0;
4446   Объявляет — vec3i_t m = e0;
4448   Объявляет — int kk = dot(k, k);
4449   Цикл — for (size_t i = 0; i < BLOCK_TEXEL_COUNT; ++i)
4451     Записывает в weights[i] значение quantize_weight(quant, project(k, kk, m, to_vec3i(texels[i])))
```

<a id="sym-526897"></a>

## impl::astcrt::calculate_quantized_weights_rgba

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4457 · function

```
void impl::astcrt::calculate_quantized_weights_rgba(const unorm8_t texels[BLOCK_TEXEL_COUNT],range_t quant,vec4i_t e0,vec4i_t e1,uint8 weights[BLOCK_TEXEL_COUNT])
```

AST · строки 4457–4481

```
4463 Если (e0 == e1)
4465   Цикл — for (size_t i = 0; i < BLOCK_TEXEL_COUNT; ++i)
4467     Записывает в weights[i] значение 0
4470 Иначе
4472   Объявляет — vec4i_t k = e1 - e0;
4473   Объявляет — vec4i_t m = e0;
4475   Объявляет — int kk = dot(k, k);
4476   Цикл — for (size_t i = 0; i < BLOCK_TEXEL_COUNT; ++i)
4478     Записывает в weights[i] значение quantize_weight(quant, project(k, kk, m, to_vec4i(texels[i])))
```

<a id="sym-526898"></a>

## impl::astcrt::endpoint_quantization

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4485 · function

```
range_t impl::astcrt::endpoint_quantization(int32 WeightX,int32 WeightY,int32 Partitions,range_t weight_quant,color_endpoint_mode_t endpoint_mode,bool bDualPlane)
```

AST · строки 4485–4526

```
4488 Объявляет — int8 ce_range = RANGE_MAX;
4490 Вызывает miro_check(!bDualPlane || Partitions < 4)
4491 Объявляет — int32 ConfigBits = 17;
4492 Если (Partitions > 1)
4494   Вызывает check(false)
4497 Объявляет — int32 WeightZ = 1;
4498 Объявляет — int32 NumWeights = WeightX * WeightY * WeightZ;
4499 Вызывает miro_check(NumWeights <= 64)
4501 Если (bDualPlane)
4503   Обновляет ConfigBits операцией += с 2
4504   Обновляет NumWeights операцией *= с 2
4507 Объявляет — int32 WeightBits = compute_ise_bitcount(NumWeights, weight_quant);
4508 Вызывает miro_check(WeightBits >= 24)
4509 Вызывает miro_check(WeightBits <= MAXIMUM_ENCODED_WEIGHT_BITS)
4510 Объявляет — int32 RemainingBits = 128 - ConfigBits - WeightBits;
4512 Объявляет — int32 CEMValueCount = cem_value_count[endpoint_mode] * Partitions;
4513 Вызывает miro_check(CEMValueCount <= 18)
4515 Цикл — for (ce_range = RANGE_MAX - 1; ce_range >= 0; --ce_range)
4517   Объявляет — int32 RangeBits = compute_ise_bitcount(CEMValueCount, static_cast<range_t>(ce_range));
4518   Если (RangeBits <= RemainingBits)
4520     Выходит из ближайшего цикла или switch — break;
4524 Вызывает miro_check(ce_range >= 0 && ce_range <= RANGE_MAX)
4525 Возвращает static_cast<range_t>(ce_range)
```

<a id="sym-526899"></a>

## impl::astcrt::encode_void_extent

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4531 · function

```
void impl::astcrt::encode_void_extent(vec3i_t color,PhysicalBlock * physical_block)
```

AST · строки 4531–4534

```
4533 Вызывает void_extent_to_physical(unorm8_to_unorm16(to_unorm8(color)), physical_block)
```

<a id="sym-526900"></a>

## impl::astcrt::encode_void_extent

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4537 · function

```
void impl::astcrt::encode_void_extent(vec4i_t color,PhysicalBlock * physical_block)
```

AST · строки 4537–4540

```
4539 Вызывает void_extent_to_physical(unorm8_to_unorm16(to_unorm8(color)), physical_block)
```

<a id="sym-526901"></a>

## impl::astcrt::encode_luminance

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4544 · function

```
void impl::astcrt::encode_luminance(const uint8 texels[BLOCK_WIDTH * BLOCK_HEIGHT],PhysicalBlock * physical_block)
```

AST · строки 4544–4607

```
4546 Объявляет — size_t partition_count = 1;
4547 Объявляет — bool bDualPlane = false;
4549 Объявляет — color_endpoint_mode_t color_endpoint_mode = CEM_LDR_LUMINANCE_DIRECT;
4550 Объявляет — range_t weight_quant = RANGE_MAX;
4551 Объявляет — range_t endpoint_quant = RANGE_MAX;
4553 Объявляет — uint8 l0 = 255;
4554 Объявляет — uint8 l1 = 0;
4555 Цикл — for (size_t i = 0; i < BLOCK_WIDTH * BLOCK_HEIGHT; ++i)
4557   Записывает в l0 значение FMath::Min(l0, texels[i])
4558   Записывает в l1 значение FMath::Max(l1, texels[i])
4561 Объявляет — uint8 endpoint_unquantized[2];
4562 Объявляет — uint8 endpoint_quantized[2];
4563 Объявляет — constexpr uint8 NumEndpointValues = 2;
4565 Если (BLOCK_WIDTH == 4 && BLOCK_HEIGHT == 4)
4568   Вызывает check(false)
4569   Записывает в weight_quant значение RANGE_32
4570   Записывает в endpoint_quant значение RANGE_256
4572 Иначе
4572   Если (BLOCK_WIDTH == 6 && BLOCK_HEIGHT == 6)
4574     Записывает в weight_quant значение RANGE_6
4575     Записывает в endpoint_quant значение RANGE_256
4577   Иначе
4577     Если (BLOCK_WIDTH == 8 && BLOCK_HEIGHT == 8)
4579       Записывает в weight_quant значение RANGE_2
4580       Записывает в endpoint_quant значение RANGE_256
4582     Иначе
4584       Вызывает check(false)
4587 Ветка препроцессора — #ifdef UE_MIRO_DEBUG
4588   Объявляет — range_t ExpectedEndpointQuant = endpoint_quantization(BLOCK_WIDTH, BLOCK_HEIGHT, partition_count, weight_quant, color_endpoint_mode, bDualPlane);
4589   Вызывает miro_check(endpoint_quant == ExpectedEndpointQuant)
4592 Вызывает encode_luminance_direct(endpoint_quant, l0, l1, endpoint_quantized, endpoint_unquantized)
4594 Объявляет — uint8 weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT];
4595 Вызывает calculate_quantized_weights_luminance<BLOCK_WIDTH* BLOCK_HEIGHT>( texels, weight_quant, endpoint_unquantized[0], endpoint_unquantized[1], weights_quantized)
4598 Объявляет — uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES] = { 0 };
4599 Вызывает integer_sequence_encode(endpoint_quantized, NumEndpointValues, endpoint_quant, endpoint_ise)
4601 Объявляет — uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES + 1] = { 0 };
4602 Вызывает integer_sequence_encode(weights_quantized, BLOCK_WIDTH * BLOCK_HEIGHT, weight_quant, weights_ise)
4604 Вызывает symbolic_to_physical<BLOCK_WIDTH, BLOCK_HEIGHT>(color_endpoint_mode, endpoint_quant, weight_quant, partition_count, endpoint_ise, weights_ise, physical_block)
```

<a id="sym-526902"></a>

## impl::astcrt::encode_rgb_single_partition

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4611 · function

```
void impl::astcrt::encode_rgb_single_partition(const unorm8_t texels[BLOCK_WIDTH * BLOCK_HEIGHT],vec3f_t e0,vec3f_t e1,PhysicalBlock * physical_block)
```

AST · строки 4611–4665

```
4616 Объявляет — constexpr size_t partition_count = 1;
4617 Объявляет — bool bDualPlane = false;
4619 Объявляет — color_endpoint_mode_t color_endpoint_mode = CEM_LDR_RGB_DIRECT;
4620 Объявляет — range_t weight_quant = RANGE_MAX;
4621 Объявляет — range_t endpoint_quant = RANGE_MAX;
4623 Если (BLOCK_WIDTH == 4 && BLOCK_HEIGHT == 4)
4625   Записывает в endpoint_quant значение RANGE_256
4626   Записывает в weight_quant значение RANGE_12
4628 Иначе
4628   Если (BLOCK_WIDTH == 6 && BLOCK_HEIGHT == 6)
4630     Записывает в endpoint_quant значение RANGE_256
4631     Записывает в weight_quant значение RANGE_3
4633   Иначе
4633     Если (BLOCK_WIDTH == 8 && BLOCK_HEIGHT == 8)
4635       Записывает в endpoint_quant значение RANGE_192
4636       Записывает в weight_quant значение RANGE_2
4638     Иначе
4640       Вызывает check(false)
4643 Ветка препроцессора — #ifdef UE_MIRO_DEBUG
4644   Объявляет — range_t ExpectedEndpointQuant = endpoint_quantization(BLOCK_WIDTH, BLOCK_HEIGHT, partition_count, weight_quant, color_endpoint_mode, bDualPlane);
4645   Вызывает miro_check(endpoint_quant == ExpectedEndpointQuant)
4648 Объявляет — vec3i_t endpoint_unquantized[2];
4649 Объявляет — uint8 endpoint_quantized[6];
4650 Объявляет — vec3i_t endpoint0 = round(e0);
4651 Объявляет — vec3i_t endpoint1 = round(e1);
4653 Вызывает encode_rgb_direct(endpoint_quant, endpoint0, endpoint1, endpoint_quantized, endpoint_unquantized)
4655 Объявляет — uint8 weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT];
4656 Вызывает calculate_quantized_weights_rgb<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, weight_quant, endpoint_unquantized[0], endpoint_unquantized[1], weights_quantized)
4658 Объявляет — uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES] = { 0 };
4659 Вызывает integer_sequence_encode(endpoint_quantized, 6, endpoint_quant, endpoint_ise)
4661 Объявляет — uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES + 1] = { 0 };
4662 Вызывает integer_sequence_encode(weights_quantized, BLOCK_WIDTH * BLOCK_HEIGHT, weight_quant, weights_ise)
4664 Вызывает symbolic_to_physical<BLOCK_WIDTH, BLOCK_HEIGHT>(color_endpoint_mode, endpoint_quant, weight_quant, partition_count, endpoint_ise, weights_ise, physical_block)
```

<a id="sym-526903"></a>

## impl::astcrt::encode_rgba_single_partition_dual_plane

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4670 · function

```
void impl::astcrt::encode_rgba_single_partition_dual_plane(const unorm8_t texels[BLOCK_WIDTH * BLOCK_HEIGHT],vec4f_t e0,vec4f_t e1,PhysicalBlock * physical_block)
```

AST · строки 4670–4741

```
4675 Объявляет — size_t partition_count = 1;
4676 Объявляет — bool bDualPlane = false;
4678 Объявляет — color_endpoint_mode_t color_endpoint_mode = CEM_LDR_RGBA_DIRECT;
4680 Объявляет — range_t weight_quant = RANGE_MAX;
4681 Объявляет — range_t endpoint_quant = RANGE_MAX;
4682 Если (BLOCK_WIDTH == 4 && BLOCK_HEIGHT == 4)
4684   Записывает в weight_quant значение RANGE_5
4685   Записывает в endpoint_quant значение RANGE_16
4689 Иначе
4689   Если (BLOCK_WIDTH == 6 && BLOCK_HEIGHT == 6)
4691     Записывает в weight_quant значение RANGE_2
4692     Записывает в endpoint_quant значение RANGE_24
4694   Иначе
4696     Вызывает check(false)
4700 Ветка препроцессора — #ifdef UE_MIRO_DEBUG
4701   Объявляет — range_t ExpectedEndpointQuant = endpoint_quantization(BLOCK_WIDTH, BLOCK_HEIGHT, partition_count, weight_quant, color_endpoint_mode, bDualPlane);
4702   Вызывает miro_check(endpoint_quant == ExpectedEndpointQuant)
4705 Объявляет — vec4i_t endpoint_unquantized[2];
4706 Объявляет — uint8 endpoint_quantized[8];
4707 Объявляет — vec4i_t endpoint0 = round(e0);
4708 Объявляет — vec4i_t endpoint1 = round(e1);
4709 Вызывает encode_rgba_direct(endpoint_quant, endpoint0, endpoint1, endpoint_quantized, endpoint_unquantized, true)
4711 Объявляет — uint8 weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT];
4712 Вызывает calculate_quantized_weights_rgb<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, weight_quant, endpoint_unquantized[0].rgb(), endpoint_unquantized[1].rgb(), weights_quantized)
4718 Объявляет — uint8 alpha_weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT];
4719 Вызывает calculate_quantized_weights_channel<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, weight_quant, (uint8)endpoint_unquantized[0].a, (uint8)endpoint_unquantized[1].a, alpha_weights_quantized, 3)
4725 Объявляет — uint8 final_weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT * 2];
4726 Цикл — for (size_t i = 0; i < BLOCK_WIDTH * BLOCK_HEIGHT; i++)
4728   Записывает в final_weights_quantized[2 * i] значение weights_quantized[i]
4729   Записывает в final_weights_quantized[2 * i + 1] значение alpha_weights_quantized[i]
4732 Объявляет — uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES] = { 0 };
4733 Вызывает integer_sequence_encode(endpoint_quantized, 8, endpoint_quant, endpoint_ise)
4735 Объявляет — uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES + 1] = { 0 };
4736 Вызывает integer_sequence_encode(final_weights_quantized, BLOCK_WIDTH * BLOCK_HEIGHT * 2, weight_quant, weights_ise)
4738 Вызывает symbolic_to_physical<BLOCK_WIDTH, BLOCK_HEIGHT>(color_endpoint_mode, endpoint_quant, weight_quant, partition_count, endpoint_ise, weights_ise, physical_block, true)
```

<a id="sym-526904"></a>

## impl::astcrt::encode_rgba_single_partition

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4745 · function

```
void impl::astcrt::encode_rgba_single_partition(const unorm8_t texels[BLOCK_WIDTH * BLOCK_HEIGHT],vec4f_t e0,vec4f_t e1,PhysicalBlock * physical_block,bool bDualPlane)
```

AST · строки 4745–4804

```
4750 Объявляет — size_t partition_count = 1;
4752 Объявляет — color_endpoint_mode_t color_endpoint_mode = CEM_LDR_RGBA_DIRECT;
4754 Объявляет — range_t weight_quant = RANGE_MAX;
4755 Объявляет — range_t endpoint_quant = RANGE_MAX;
4756 Если (BLOCK_WIDTH == 4 && BLOCK_HEIGHT == 4)
4758   Записывает в endpoint_quant значение RANGE_192
4759   Записывает в weight_quant значение RANGE_8
4761 Иначе
4761   Если (BLOCK_WIDTH == 6 && BLOCK_HEIGHT == 6)
4763     Записывает в endpoint_quant значение RANGE_24
4764     Записывает в weight_quant значение RANGE_4
4768   Иначе
4768     Если (BLOCK_WIDTH == 8 && BLOCK_HEIGHT == 8)
4770       Записывает в endpoint_quant значение RANGE_48
4771       Записывает в weight_quant значение RANGE_2
4773     Иначе
4775       Вызывает check(false)
4778 Ветка препроцессора — #ifdef UE_MIRO_DEBUG
4779   Объявляет — range_t ExpectedEndpointQuant = endpoint_quantization(BLOCK_WIDTH, BLOCK_HEIGHT, partition_count, weight_quant, color_endpoint_mode, bDualPlane);
4780   Вызывает miro_check(endpoint_quant == ExpectedEndpointQuant)
4783 Объявляет — vec4i_t endpoint_unquantized[2];
4784 Объявляет — uint8 endpoint_quantized[8];
4785 Объявляет — vec4i_t endpoint0 = round(e0);
4786 Объявляет — vec4i_t endpoint1 = round(e1);
4787 Вызывает encode_rgba_direct(endpoint_quant, endpoint0, endpoint1, endpoint_quantized, endpoint_unquantized, false)
4789 Объявляет — uint8 weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT];
4790 Вызывает calculate_quantized_weights_rgba<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, weight_quant, endpoint_unquantized[0], endpoint_unquantized[1], weights_quantized)
4795 Объявляет — uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES] = { 0 };
4796 Вызывает integer_sequence_encode(endpoint_quantized, 8, endpoint_quant, endpoint_ise)
4798 Объявляет — uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES + 1] = { 0 };
4799 Вызывает integer_sequence_encode(weights_quantized, BLOCK_WIDTH * BLOCK_HEIGHT, weight_quant, weights_ise)
4801 Вызывает symbolic_to_physical<BLOCK_WIDTH, BLOCK_HEIGHT>(color_endpoint_mode, endpoint_quant, weight_quant, partition_count, endpoint_ise, weights_ise, physical_block, bDualPlane)
```

<a id="sym-526905"></a>

## impl::astcrt::encode_rgba_single_partition_8x8_infill_7x7

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 4807 · function

```
void impl::astcrt::encode_rgba_single_partition_8x8_infill_7x7(const unorm8_t texels[8* 8],vec4f_t e0,vec4f_t e1,PhysicalBlock * physical_block,bool bDualPlane)
```

AST · строки 4807–5137

```
4812 Объявляет — size_t partition_count = 1;
4814 Объявляет — constexpr int32 BLOCK_X = 8;
4815 Объявляет — constexpr int32 BLOCK_Y = 8;
4817 Объявляет — constexpr int32 GRID_X = 7;
4818 Объявляет — constexpr int32 GRID_Y = 7;
4820 Объявляет — FVector3f ve0(e0.r, e0.g, e0.b);
4821 Объявляет — FVector3f ve1(e1.r, e1.g, e1.b);
4825 Объявляет — unorm8_t grid_texels[GRID_X * GRID_Y];
4826 Цикл — for (int32 gy = 0; gy < GRID_Y; ++gy)
4828   Цикл — for (int32 gx = 0; gx < GRID_X; ++gx)
4830     Объявляет — int32 tx_16 = ((gx << 16) / GRID_X) * BLOCK_X;
4831     Объявляет — int32 ty_16 = ((gy << 16) / GRID_Y) * BLOCK_Y;
4832     Объявляет — int32 wx_16 = tx_16 & 0xffff;
4833     Объявляет — int32 wy_16 = ty_16 & 0xffff;
4835     Объявляет — int32 tx0 = (tx_16 >> 16);
4836     Объявляет — int32 tx1 = FMath::Min(tx0 + 1, BLOCK_X - 1);
4837     Объявляет — int32 ty0 = (ty_16 >> 16);
4838     Объявляет — int32 ty1 = FMath::Min(ty0 + 1, BLOCK_Y - 1);
4840     Объявляет — int32 offset_00 = ty0 * BLOCK_X + tx0;
4841     Вызывает miro_check(offset_00 < BLOCK_X * BLOCK_Y)
4842     Объявляет — int32 offset_10 = ty0 * BLOCK_X + tx1;
4843     Вызывает miro_check(offset_10 < BLOCK_X * BLOCK_Y)
4844     Объявляет — int32 offset_01 = ty1 * BLOCK_X + tx0;
4845     Вызывает miro_check(offset_01 < BLOCK_X * BLOCK_Y)
4846     Объявляет — int32 offset_11 = ty1 * BLOCK_X + tx1;
4847     Вызывает miro_check(offset_11 < BLOCK_X * BLOCK_Y)
4849     Объявляет — vec4i_t e0_16 = to_vec4i(texels[offset_00]) * (0x10000 - wx_16) + to_vec4i(texels[offset_10]) * wx_16;
4850     Объявляет — vec4i_t e1_16 = to_vec4i(texels[offset_01]) * (0x10000 - wx_16) + to_vec4i(texels[offset_11]) * wx_16;
4852     Объявляет — vec4i_t v_16 = (e0_16 / 0x10000) * (0x10000 - wy_16) + (e1_16 / 0x10000) * wy_16;
4854     Объявляет — unorm8_t InterpolatedTexel = to_unorm8(v_16 / 0x10000);
4856     Объявляет — int32 OffsetGrid = gy * GRID_X + gx;
4860     Записывает в grid_texels[OffsetGrid] значение InterpolatedTexel
4865 Операция — struct FEncodingOption { range_t weight_quant = RANGE_MAX; range_t endpoint_quant = RANGE_MAX; color_endpoint_mode_t color_endpoint_mode = CEM_MAX; int32 EndpointValueCount = 0; vec4i_t endpoint0; vec4i_t endpoint1; vec4i_t endpoint_unquantized[2]; uint8 endpoint_quantized[8]; bool bValid = false; }
4878 Объявляет — constexpr int32 MaxOptionCount = 4;
4879 Объявляет — FEncodingOption Options[MaxOptionCount];
4887 Объявляет — constexpr float WhiteThreshold = 2.0f;
4888 Объявляет — bool bAlphaWhite = FMath::IsNearlyEqual(e0.a, 255.0f, WhiteThreshold) && FMath::IsNearlyEqual(e1.a, 255.0f, WhiteThreshold);
4899 Объявляет — int32 LastOption = 0;
4901 Если (bAlphaWhite)
4907   Вызывает check(LastOption<MaxOptionCount)
4908   Объявляет — FEncodingOption& Option = Options[LastOption++];
4910   Записывает в Option.color_endpoint_mode значение CEM_LDR_LUMINANCE_DIRECT
4911   Записывает в Option.EndpointValueCount значение 2
4912   Записывает в Option.weight_quant значение RANGE_3
4913   Записывает в Option.endpoint_quant значение RANGE_256
4914   Записывает в Option.endpoint0 значение round(e0)
4915   Записывает в Option.endpoint1 значение round(e1)
4917   Объявляет — uint8 endpoint_rgb_unquantized[2];
4918   Вызывает encode_luminance_direct(Option.endpoint_quant, Option.endpoint0.r, Option.endpoint1.r, Option.endpoint_quantized, endpoint_rgb_unquantized)
4920   Записывает в Option.endpoint_unquantized[0].r значение endpoint_rgb_unquantized[0]
4921   Записывает в Option.endpoint_unquantized[0].g значение endpoint_rgb_unquantized[0]
4922   Записывает в Option.endpoint_unquantized[0].b значение endpoint_rgb_unquantized[0]
4923   Записывает в Option.endpoint_unquantized[0].a значение 255
4924   Записывает в Option.endpoint_unquantized[1].r значение endpoint_rgb_unquantized[1]
4925   Записывает в Option.endpoint_unquantized[1].g значение endpoint_rgb_unquantized[1]
4926   Записывает в Option.endpoint_unquantized[1].b значение endpoint_rgb_unquantized[1]
4927   Записывает в Option.endpoint_unquantized[1].a значение 255
4933   Вызывает check(LastOption < MaxOptionCount)
4934   Объявляет — FEncodingOption& Option = Options[LastOption++];
4936   Записывает в Option.color_endpoint_mode значение CEM_LDR_RGB_BASE_SCALE
4937   Записывает в Option.EndpointValueCount значение 4
4938   Записывает в Option.weight_quant значение RANGE_3
4939   Записывает в Option.endpoint_quant значение RANGE_256
4940   Записывает в Option.endpoint0 значение round(e0)
4941   Записывает в Option.endpoint1 значение round(e1)
4943   Объявляет — int32 MaxComponent = (ve1[0] > ve1[1]) ? ((ve1[0] > ve1[2]) ? 0 : ((ve1[1] > ve1[2]) ? 1 : 2)) : ((ve1[1] > ve1[2]) ? 1 : 2);
4946   Объявляет — float Ratio = 1.0;
4947   Если (ve1[MaxComponent] > UE_SMALL_NUMBER)
4949     Записывает в Ratio значение ve0[MaxComponent] / ve1[MaxComponent]
4951   Объявляет — uint8 Scale = 0;
4952   Если (Ratio < 1.0f)
4954     Записывает в Scale значение static_cast<int8>(Ratio * 255.0f)
4956   Иначе
4958     Записывает в Scale значение static_cast<int8>((1.0f / Ratio) * 255.0f)
4959     Вызывает Swap(Option.endpoint0, Option.endpoint1)
4962   Объявляет — vec3i_t endpoint_rgb_unquantized[2];
4963   Вызывает encode_rgb_base_scale(Option.endpoint_quant, Option.endpoint1.rgb(), Scale, Option.endpoint_quantized, endpoint_rgb_unquantized)
4965   Записывает в Option.endpoint_unquantized[0].r значение endpoint_rgb_unquantized[0].r
4966   Записывает в Option.endpoint_unquantized[0].g значение endpoint_rgb_unquantized[0].g
4967   Записывает в Option.endpoint_unquantized[0].b значение endpoint_rgb_unquantized[0].b
4968   Записывает в Option.endpoint_unquantized[0].a значение 255
4969   Записывает в Option.endpoint_unquantized[1].r значение endpoint_rgb_unquantized[1].r
4970   Записывает в Option.endpoint_unquantized[1].g значение endpoint_rgb_unquantized[1].g
4971   Записывает в Option.endpoint_unquantized[1].b значение endpoint_rgb_unquantized[1].b
4972   Записывает в Option.endpoint_unquantized[1].a значение 255
4977   Вызывает check(LastOption < MaxOptionCount)
4978   Объявляет — FEncodingOption& Option = Options[LastOption++];
4980   Записывает в Option.color_endpoint_mode значение CEM_LDR_RGB_DIRECT
4981   Записывает в Option.EndpointValueCount значение 6
4982   Записывает в Option.weight_quant значение RANGE_2
4983   Записывает в Option.endpoint_quant значение RANGE_256
4984   Записывает в Option.endpoint0 значение round(e0)
4985   Записывает в Option.endpoint1 значение round(e1)
4987   Объявляет — vec3i_t endpoint_rgb_unquantized[2];
4988   Вызывает encode_rgb_direct(Option.endpoint_quant, Option.endpoint0, Option.endpoint1, Option.endpoint_quantized, endpoint_rgb_unquantized)
4990   Записывает в Option.endpoint_unquantized[0].r значение endpoint_rgb_unquantized[0].r
4991   Записывает в Option.endpoint_unquantized[0].g значение endpoint_rgb_unquantized[0].g
4992   Записывает в Option.endpoint_unquantized[0].b значение endpoint_rgb_unquantized[0].b
4993   Записывает в Option.endpoint_unquantized[0].a значение 255
4994   Записывает в Option.endpoint_unquantized[1].r значение endpoint_rgb_unquantized[1].r
4995   Записывает в Option.endpoint_unquantized[1].g значение endpoint_rgb_unquantized[1].g
4996   Записывает в Option.endpoint_unquantized[1].b значение endpoint_rgb_unquantized[1].b
4997   Записывает в Option.endpoint_unquantized[1].a значение 255
5001 Иначе
5005   Вызывает check(LastOption < MaxOptionCount)
5006   Объявляет — FEncodingOption& Option = Options[LastOption++];
5008   Записывает в Option.color_endpoint_mode значение CEM_LDR_LUMINANCE_ALPHA_DIRECT
5009   Записывает в Option.EndpointValueCount значение 4
5010   Записывает в Option.weight_quant значение RANGE_3
5011   Записывает в Option.endpoint_quant значение RANGE_256
5012   Записывает в Option.endpoint0 значение round(e0)
5013   Записывает в Option.endpoint1 значение round(e1)
5015   Вызывает encode_la_direct(Option.endpoint_quant, Option.endpoint0, Option.endpoint1, Option.endpoint_quantized, Option.endpoint_unquantized)
5020   Вызывает check(LastOption < MaxOptionCount)
5021   Объявляет — FEncodingOption& Option = Options[LastOption++];
5023   Записывает в Option.color_endpoint_mode значение CEM_LDR_RGBA_DIRECT
5024   Записывает в Option.EndpointValueCount значение 8
5025   Записывает в Option.weight_quant значение RANGE_2
5026   Записывает в Option.endpoint_quant значение RANGE_192
5027   Записывает в Option.endpoint0 значение round(e0)
5028   Записывает в Option.endpoint1 значение round(e1)
5030   Вызывает encode_rgba_direct(Option.endpoint_quant, Option.endpoint0, Option.endpoint1, Option.endpoint_quantized, Option.endpoint_unquantized, false)
5033 Вызывает check(LastOption <= MaxOptionCount)
5035 Объявляет — int32 MinError = TNumericLimits<int32>::Max();
5036 Объявляет — int32 MinErrorOptionIndex = -1;
5038 Цикл — for (int32 o = 0; o < LastOption; ++o)
5040   Объявляет — FEncodingOption& Option = Options[o];
5042   Ветка препроцессора — #ifdef UE_MIRO_DEBUG
5043     Объявляет — range_t ExpectedEndpointQuant = endpoint_quantization(GRID_X, GRID_Y, partition_count, Option.weight_quant, Option.color_endpoint_mode, bDualPlane);
5044     Вызывает miro_check(Option.endpoint_quant == ExpectedEndpointQuant)
5047   Объявляет — int32 EndpointError = quadrance(Option.endpoint0 - Option.endpoint_unquantized[0]) + quadrance(Option.endpoint1 - Option.endpoint_unquantized[1]);
5054   Если (EndpointError < MinError)
5056     Записывает в MinError значение EndpointError
5057     Записывает в MinErrorOptionIndex значение o
5061 Если (MinErrorOptionIndex < 0 || MinErrorOptionIndex >= LastOption)
5063   Вызывает check(false)
5064   Завершает вызов без значения
5067 Объявляет — const FEncodingOption& Option = Options[MinErrorOptionIndex];
5069 Объявляет — uint8 grid_weights_quantized[MAX_BLOCK_WIDTH * MAX_BLOCK_HEIGHT];
5070 Вызывает calculate_quantized_weights_rgba<GRID_X* GRID_Y>(grid_texels, Option.weight_quant, Option.endpoint_unquantized[0], Option.endpoint_unquantized[1], grid_weights_quantized)
5074 Ветка препроцессора — #ifdef UE_MIRO_DEBUG
5075   Если (s_DebugBlock == s_CurrentBlock)
5077     Вызывает UE_LOGF(LogMutableCore, Log, "endpoints f : (%.3f,%.3f,%.3f,%.3f) (%.3f,%.3f,%.3f,%.3f)", e0.r, e0.g, e0.b, e0.a, e1.r, e1.g, e1.b, e1.a)
5080     Вызывает UE_LOGF(LogMutableCore, Log, "endpoints d : (%3d,%3d,%3d,%3d) (%3d,%3d,%3d,%3d)", Option.endpoint_unquantized[0].r, Option.endpoint_unquantized[0].g, Option.endpoint_unquantized[0].b, Option.endpoint_unquantized[0].a, Option.endpoint_unquantized[1].r, Option.endpoint_unquantized[1].g, Option.endpoint_unquantized[1].b, Option.endpoint_unquantized[1].a)
5084     Вызывает UE_LOGF(LogMutableCore, Log, "texel block pixels :")
5085     Объявляет — int T = 0;
5086     Цикл — for (uint64 Y = 0; Y < BLOCK_Y; ++Y)
5088       Объявляет — FString Line;
5089       Цикл — for (uint64 X = 0; X < BLOCK_X; ++X)
5091         Объявляет — vec4i_t texel = to_vec4i(texels[T++]);
5092         Обновляет Line операцией += с FString::Printf(TEXT("(%3d,%3d,%3d,%3d), "), texel.r, texel.g, texel.b, texel.a)
5095       Вызывает UE_LOGF(LogMutableCore, Log, "%ls", *Line)
5098     Вызывает UE_LOGF(LogMutableCore, Log, "texel grid pixels :")
5099     Записывает в T значение 0
5100     Цикл — for (uint64 Y = 0; Y < GRID_Y; ++Y)
5102       Объявляет — FString Line;
5103       Цикл — for (uint64 X = 0; X < GRID_X; ++X)
5105         Объявляет — vec4i_t texel = to_vec4i(grid_texels[T++]);
5106         Обновляет Line операцией += с FString::Printf(TEXT("(%3d,%3d,%3d,%3d), "), texel.r, texel.g, texel.b, texel.a)
5109       Вызывает UE_LOGF(LogMutableCore, Log, "%ls", *Line)
5112     Вызывает UE_LOGF(LogMutableCore, Log, "texel grid encoded :")
5113     Записывает в T значение 0
5114     Цикл — for (uint64 Y = 0; Y < GRID_Y; ++Y)
5116       Объявляет — FString Line;
5117       Цикл — for (uint64 X = 0; X < GRID_X; ++X)
5119         Объявляет — uint8 texel = grid_weights_quantized[T++];
5120         Обновляет Line операцией += с FString::Printf(TEXT("%3d, "), texel)
5123       Вызывает UE_LOGF(LogMutableCore, Log, "%ls", *Line)
5128 Объявляет — uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES] = { 0 };
5129 Вызывает integer_sequence_encode(Option.endpoint_quantized, Option.EndpointValueCount, Option.endpoint_quant, endpoint_ise)
5131 Объявляет — uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES + 1] = { 0 };
5132 Вызывает integer_sequence_encode(grid_weights_quantized, GRID_X * GRID_Y, Option.weight_quant, weights_ise)
5134 Вызывает symbolic_to_physical(GRID_X, GRID_Y, Option.color_endpoint_mode, Option.endpoint_quant, Option.weight_quant, partition_count, endpoint_ise, weights_ise, physical_block, bDualPlane)
```

<a id="sym-526906"></a>

## impl::astcrt::encode_la_single_partition

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5141 · function

```
void impl::astcrt::encode_la_single_partition(const unorm8_t texels[BLOCK_WIDTH * BLOCK_HEIGHT],vec3f_t e0,vec3f_t e1,PhysicalBlock * physical_block)
```

AST · строки 5141–5197

```
5146 Объявляет — size_t partition_count = 1;
5147 Объявляет — bool bDualPlane = false;
5149 Объявляет — color_endpoint_mode_t color_endpoint_mode = CEM_LDR_LUMINANCE_ALPHA_DIRECT;
5150 Объявляет — range_t weight_quant = RANGE_MAX;
5151 Объявляет — range_t endpoint_quant = RANGE_MAX;
5153 Если (BLOCK_WIDTH == 4 && BLOCK_HEIGHT == 4)
5155   Записывает в weight_quant значение RANGE_12
5156   Записывает в endpoint_quant значение RANGE_256
5158 Иначе
5158   Если (BLOCK_WIDTH == 6 && BLOCK_HEIGHT == 6)
5160     Записывает в weight_quant значение RANGE_4
5161     Записывает в endpoint_quant значение RANGE_256
5163   Иначе
5163     Если (BLOCK_WIDTH == 8 && BLOCK_HEIGHT == 8)
5165       Записывает в weight_quant значение RANGE_2
5166       Записывает в endpoint_quant значение RANGE_256
5168     Иначе
5170       Вызывает miro_check(false)
5173 Ветка препроцессора — #ifdef UE_MIRO_DEBUG
5174   Объявляет — range_t ExpectedEndpointQuant = endpoint_quantization(BLOCK_WIDTH, BLOCK_HEIGHT, partition_count, weight_quant, color_endpoint_mode, bDualPlane);
5175   Вызывает miro_check(endpoint_quant == ExpectedEndpointQuant)
5178 Объявляет — vec3i_t endpoint_unquantized[2];
5179 Объявляет — uint8 endpoint_quantized[6];
5180 Объявляет — vec3i_t endpoint0 = round(e0);
5181 Объявляет — vec3i_t endpoint1 = round(e1);
5182 Вызывает encode_rgb_direct(endpoint_quant, endpoint0, endpoint1, endpoint_quantized, endpoint_unquantized)
5184 Объявляет — uint8 weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT];
5186 Вызывает calculate_quantized_weights_rgb<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, weight_quant, endpoint_unquantized[0], endpoint_unquantized[1], weights_quantized)
5188 Объявляет — uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES] = { 0 };
5189 Вызывает integer_sequence_encode(endpoint_quantized, 4, endpoint_quant, endpoint_ise)
5191 Объявляет — uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES + 1] = { 0 };
5192 Вызывает integer_sequence_encode(weights_quantized, BLOCK_WIDTH * BLOCK_HEIGHT, weight_quant, weights_ise)
5194 Вызывает symbolic_to_physical<BLOCK_WIDTH, BLOCK_HEIGHT>(color_endpoint_mode, endpoint_quant, weight_quant, partition_count, endpoint_ise, weights_ise, physical_block, bDualPlane)
```

<a id="sym-526907"></a>

## impl::astcrt::encode_la_single_partition_dual_plane

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5201 · function

```
void impl::astcrt::encode_la_single_partition_dual_plane(const unorm8_t texels[BLOCK_WIDTH * BLOCK_HEIGHT],vec4f_t e0,vec4f_t e1,PhysicalBlock * physical_block)
```

AST · строки 5201–5270

```
5206 Объявляет — size_t partition_count = 1;
5207 Объявляет — bool bDualPlane = true;
5209 Объявляет — color_endpoint_mode_t color_endpoint_mode = CEM_LDR_LUMINANCE_ALPHA_DIRECT;
5210 Объявляет — range_t weight_quant = RANGE_MAX;
5211 Объявляет — range_t endpoint_quant = RANGE_MAX;
5213 Если (BLOCK_WIDTH == 4 && BLOCK_HEIGHT == 4)
5215   Записывает в weight_quant значение RANGE_6
5216   Записывает в endpoint_quant значение RANGE_64
5218 Иначе
5218   Если (BLOCK_WIDTH == 6 && BLOCK_HEIGHT == 6)
5220     Записывает в weight_quant значение RANGE_2
5221     Записывает в endpoint_quant значение RANGE_256
5223   Иначе
5225     Вызывает miro_check(false)
5228 Ветка препроцессора — #ifdef UE_MIRO_DEBUG
5229   Объявляет — range_t ExpectedEndpointQuant = endpoint_quantization(BLOCK_WIDTH, BLOCK_HEIGHT, partition_count, weight_quant, color_endpoint_mode, bDualPlane);
5230   Вызывает miro_check(endpoint_quant == ExpectedEndpointQuant)
5233 Объявляет — vec4i_t endpoint_unquantized[2];
5234 Объявляет — uint8 endpoint_quantized[8];
5235 Объявляет — vec4i_t endpoint0 = round(e0);
5236 Объявляет — vec4i_t endpoint1 = round(e1);
5237 Вызывает encode_rgba_direct(endpoint_quant, endpoint0, endpoint1, endpoint_quantized, endpoint_unquantized, true)
5239 Объявляет — uint8 r_weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT];
5240 Вызывает calculate_quantized_weights_channel<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, weight_quant, (uint8)endpoint_unquantized[0].r, (uint8)endpoint_unquantized[1].r, r_weights_quantized, 2)
5247 Объявляет — uint8 g_weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT];
5248 Вызывает calculate_quantized_weights_channel<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, weight_quant, (uint8)endpoint_unquantized[0].g, (uint8)endpoint_unquantized[1].g, g_weights_quantized, 1)
5254 Объявляет — uint8 final_weights_quantized[BLOCK_WIDTH * BLOCK_HEIGHT * 2];
5255 Цикл — for (size_t i = 0; i < BLOCK_WIDTH * BLOCK_HEIGHT; i++)
5257   Записывает в final_weights_quantized[2 * i] значение r_weights_quantized[i]
5258   Записывает в final_weights_quantized[2 * i + 1] значение g_weights_quantized[i]
5261 Объявляет — uint8 endpoint_ise[MAXIMUM_ENCODED_COLOR_ENDPOINT_BYTES] = { 0 };
5262 Вызывает integer_sequence_encode(endpoint_quantized, 4, endpoint_quant, endpoint_ise)
5264 Объявляет — uint8 weights_ise[MAXIMUM_ENCODED_WEIGHT_BYTES + 1] = { 0 };
5265 Вызывает integer_sequence_encode(final_weights_quantized, BLOCK_WIDTH * BLOCK_HEIGHT * 2, weight_quant, weights_ise)
5267 Вызывает symbolic_to_physical<BLOCK_WIDTH, BLOCK_HEIGHT>(color_endpoint_mode, endpoint_quant, weight_quant, partition_count, endpoint_ise, weights_ise, physical_block, bDualPlane)
```

<a id="sym-526908"></a>

## impl::astcrt::is_solid

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5273 · function

```
bool impl::astcrt::is_solid(const unorm8_t * texels,size_t count,unorm8_t * color,int32 Epsilon)
```

AST · строки 5273–5286

```
5275 Цикл — for (size_t i = 0; i < count; ++i)
5277   Если (!approx_equal(to_vec3i(texels[i]), to_vec3i(texels[0]), Epsilon))
5279     Возвращает false
5284 Записывает в *color значение texels[0]
5285 Возвращает true
```

<a id="sym-526909"></a>

## impl::astcrt::is_solid_rgba

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5289 · function

```
bool impl::astcrt::is_solid_rgba(const unorm8_t * texels,size_t count,unorm8_t * color,int32 Epsilon)
```

AST · строки 5289–5302

```
5291 Цикл — for (size_t i = 0; i < count; ++i)
5293   Если (!approx_equal(to_vec4i(texels[i]), to_vec4i(texels[0]), Epsilon))
5295     Возвращает false
5300 Записывает в *color значение texels[0]
5301 Возвращает true
```

<a id="sym-526910"></a>

## impl::astcrt::is_greyscale

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5305 · function

```
bool impl::astcrt::is_greyscale(const unorm8_t * texels,size_t count,uint8 * luminances,int32 Epsilon)
```

AST · строки 5305–5319

```
5307 Цикл — for (size_t i = 0; i < count; ++i)
5309   Объявляет — vec3i_t color = to_vec3i(texels[i]);
5310   Записывает в luminances[i] значение static_cast<uint8>(luminance(color))
5311   Объявляет — vec3i_t lum(luminances[i], luminances[i], luminances[i]);
5312   Если (!approx_equal(color, lum, Epsilon))
5314     Возвращает false
5318 Возвращает true
```

<a id="sym-526911"></a>

## impl::astcrt::mat3x3f_t::mat3x3f_t

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5325 · function

```
impl::astcrt::mat3x3f_t::mat3x3f_t()
```

AST · строки 5325–5325

```
5325 Пустое тело функции.
```

<a id="sym-526912"></a>

## impl::astcrt::mat3x3f_t::mat3x3f_t

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5327 · function

```
impl::astcrt::mat3x3f_t::mat3x3f_t(float m00,float m01,float m02,float m10,float m11,float m12,float m20,float m21,float m22)
```

AST · строки 5327–5334

```
5331 Записывает в m[0] значение vec3f_t(m00, m01, m02)
5332 Записывает в m[1] значение vec3f_t(m10, m11, m12)
5333 Записывает в m[2] значение vec3f_t(m20, m21, m22)
```

<a id="sym-526913"></a>

## impl::astcrt::mat3x3f_t::row

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5336 · function

```
const vec3f_t & impl::astcrt::mat3x3f_t::row(size_t i) const
```

Возвращает результат индексирования m значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m.

Границы Ctags · строки 5336–5336

```
5336 Возвращает m[i]
```

<a id="sym-526914"></a>

## impl::astcrt::mat3x3f_t::at

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5338 · function

```
float & impl::astcrt::mat3x3f_t::at(size_t i,size_t j)
```

Границы Ctags · строки 5338–5338

```
5338 Возвращает m[i].components(j)
```

<a id="sym-526915"></a>

## impl::astcrt::mat3x3f_t::at

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5339 · function

```
const float & impl::astcrt::mat3x3f_t::at(size_t i,size_t j) const
```

Границы Ctags · строки 5339–5339

```
5339 Возвращает m[i].components(j)
```

<a id="sym-526916"></a>

## impl::astcrt::mat4x4f_t::mat4x4f_t

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5349 · function

```
impl::astcrt::mat4x4f_t::mat4x4f_t()
```

AST · строки 5349–5349

```
5349 Пустое тело функции.
```

<a id="sym-526917"></a>

## impl::astcrt::mat4x4f_t::mat4x4f_t

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5351 · function

```
impl::astcrt::mat4x4f_t::mat4x4f_t(float m00,float m01,float m02,float m03,float m10,float m11,float m12,float m13,float m20,float m21,float m22,float m23,float m30,float m31,float m32,float m33)
```

AST · строки 5351–5360

```
5356 Записывает в m[0] значение vec4f_t(m00, m01, m02, m03)
5357 Записывает в m[1] значение vec4f_t(m10, m11, m12, m13)
5358 Записывает в m[2] значение vec4f_t(m20, m21, m22, m23)
5359 Записывает в m[3] значение vec4f_t(m30, m31, m32, m33)
```

<a id="sym-526918"></a>

## impl::astcrt::mat4x4f_t::row

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5362 · function

```
const vec4f_t & impl::astcrt::mat4x4f_t::row(size_t i) const
```

Возвращает результат индексирования m значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m.

Границы Ctags · строки 5362–5362

```
5362 Возвращает m[i]
```

<a id="sym-526919"></a>

## impl::astcrt::mat4x4f_t::at

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5364 · function

```
float & impl::astcrt::mat4x4f_t::at(size_t i,size_t j)
```

Границы Ctags · строки 5364–5364

```
5364 Возвращает m[i].components(j)
```

<a id="sym-526920"></a>

## impl::astcrt::mat4x4f_t::at

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5365 · function

```
const float & impl::astcrt::mat4x4f_t::at(size_t i,size_t j) const
```

Границы Ctags · строки 5365–5365

```
5365 Возвращает m[i].components(j)
```

<a id="sym-526921"></a>

## impl::astcrt::operator *

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5371 · function

```
vec3f_t impl::astcrt::operator *(const mat3x3f_t & a,vec3f_t b)
```

AST · строки 5371–5378

```
5373 Объявляет — vec3f_t tmp;
5374 Записывает в tmp.r значение dot(a.row(0), b)
5375 Записывает в tmp.g значение dot(a.row(1), b)
5376 Записывает в tmp.b значение dot(a.row(2), b)
5377 Возвращает tmp
```

<a id="sym-526922"></a>

## impl::astcrt::operator *

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5380 · function

```
vec4f_t impl::astcrt::operator *(const mat4x4f_t & a,vec4f_t b)
```

AST · строки 5380–5388

```
5382 Объявляет — vec4f_t tmp;
5383 Записывает в tmp.r значение dot(a.row(0), b)
5384 Записывает в tmp.g значение dot(a.row(1), b)
5385 Записывает в tmp.b значение dot(a.row(2), b)
5386 Записывает в tmp.a значение dot(a.row(3), b)
5387 Возвращает tmp
```

<a id="sym-526923"></a>

## impl::astcrt::mean

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5390 · function

```
vec3f_t impl::astcrt::mean(const unorm8_t * texels,size_t count)
```

AST · строки 5390–5399

```
5392 Объявляет — vec3i_t sum(0, 0, 0);
5393 Цикл — for (size_t i = 0; i < count; ++i)
5395   Записывает в sum значение sum + to_vec3i(texels[i])
5398 Возвращает to_vec3f(sum) / static_cast<float>(count)
```

<a id="sym-526924"></a>

## impl::astcrt::mean4

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5401 · function

```
vec4f_t impl::astcrt::mean4(const unorm8_t * texels,size_t count)
```

AST · строки 5401–5410

```
5403 Объявляет — vec4i_t sum(0, 0, 0, 0);
5404 Цикл — for (size_t i = 0; i < count; ++i)
5406   Записывает в sum значение sum + to_vec4i(texels[i])
5409 Возвращает to_vec4f(sum) / static_cast<float>(count)
```

<a id="sym-526925"></a>

## impl::astcrt::subtract

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5412 · function

```
void impl::astcrt::subtract(const unorm8_t * texels,size_t count,vec3f_t v,vec3f_t * output)
```

AST · строки 5412–5418

```
5414 Цикл — for (size_t i = 0; i < count; ++i)
5416   Записывает в output[i] значение to_vec3f(texels[i]) - v
```

<a id="sym-526926"></a>

## impl::astcrt::subtract

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5420 · function

```
void impl::astcrt::subtract(const unorm8_t * texels,size_t count,vec4f_t v,vec4f_t * output)
```

AST · строки 5420–5426

```
5422 Цикл — for (size_t i = 0; i < count; ++i)
5424   Записывает в output[i] значение to_vec4f(texels[i]) - v
```

<a id="sym-526927"></a>

## impl::astcrt::covariance

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5428 · function

```
mat3x3f_t impl::astcrt::covariance(const vec3f_t * m,size_t count)
```

AST · строки 5428–5445

```
5430 Объявляет — mat3x3f_t cov;
5431 Цикл — for (size_t i = 0; i < 3; ++i)
5433   Цикл — for (size_t j = 0; j < 3; ++j)
5435     Объявляет — float s = 0;
5436     Цикл — for (size_t k = 0; k < count; ++k)
5438       Обновляет s операцией += с m[k].components(i) * m[k].components(j)
5440     Записывает в cov.at(i, j) значение s / static_cast<float>(count - 1)
5444 Возвращает cov
```

<a id="sym-526928"></a>

## impl::astcrt::covariance

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5447 · function

```
mat4x4f_t impl::astcrt::covariance(const vec4f_t * m,size_t count)
```

AST · строки 5447–5464

```
5449 Объявляет — mat4x4f_t cov;
5450 Цикл — for (size_t i = 0; i < 4; ++i)
5452   Цикл — for (size_t j = 0; j < 4; ++j)
5454     Объявляет — float s = 0;
5455     Цикл — for (size_t k = 0; k < count; ++k)
5457       Обновляет s операцией += с m[k].components(i) * m[k].components(j)
5459     Записывает в cov.at(i, j) значение s / static_cast<float>(count - 1)
5463 Возвращает cov
```

<a id="sym-526929"></a>

## impl::astcrt::eigen_vector

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5466 · function

```
void impl::astcrt::eigen_vector(const mat3x3f_t & a,vec3f_t & eig)
```

AST · строки 5466–5475

```
5468 Объявляет — vec3f_t b = signorm(vec3f_t(1, 3, 2));
5469 Цикл — for (size_t i = 0; i < 8; ++i)
5471   Записывает в b значение signorm(a * b)
5474 Записывает в eig значение b
```

<a id="sym-526930"></a>

## impl::astcrt::eigen_vector

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5477 · function

```
void impl::astcrt::eigen_vector(const mat4x4f_t & a,vec4f_t & eig)
```

AST · строки 5477–5486

```
5479 Объявляет — vec4f_t b = signorm(vec4f_t(1, 3, 2, 4));
5480 Цикл — for (size_t i = 0; i < 8; ++i)
5482   Записывает в b значение signorm(a * b)
5485 Записывает в eig значение b
```

<a id="sym-526931"></a>

## impl::astcrt::find_min_max

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5489 · function

```
void impl::astcrt::find_min_max(const unorm8_t * texels,size_t count,vec3f_t line_k,vec3f_t line_m,vec3f_t & e0,vec3f_t & e1)
```

AST · строки 5489–5513

```
5496 Вызывает miro_check(FMath::IsNearlyEqual(quadrance(line_k), 1.0, 0.0001f))
5498 Объявляет — float a, b;
5500 Объявляет — float t = dot(to_vec3f(texels[0]) - line_m, line_k);
5501 Записывает в a значение t
5502 Записывает в b значение t
5505 Цикл — for (size_t i = 1; i < count; ++i)
5506   Объявляет — float t = dot(to_vec3f(texels[i]) - line_m, line_k);
5507   Записывает в a значение FMath::Min(a, t)
5508   Записывает в b значение FMath::Max(b, t)
5511 Записывает в e0 значение clamp_rgb(line_k * a + line_m)
5512 Записывает в e1 значение clamp_rgb(line_k * b + line_m)
```

<a id="sym-526932"></a>

## impl::astcrt::find_min_max

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5516 · function

```
void impl::astcrt::find_min_max(const unorm8_t * texels,size_t count,vec4f_t line_k,vec4f_t line_m,vec4f_t & e0,vec4f_t & e1)
```

AST · строки 5516–5540

```
5523 Вызывает miro_check(FMath::IsNearlyEqual(quadrance(line_k), 1.0, 0.0001f))
5525 Объявляет — float a, b;
5527 Объявляет — float t = dot(to_vec4f(texels[0]) - line_m, line_k);
5528 Записывает в a значение t
5529 Записывает в b значение t
5532 Цикл — for (size_t i = 1; i < count; ++i)
5533   Объявляет — float t = dot(to_vec4f(texels[i]) - line_m, line_k);
5534   Записывает в a значение FMath::Min(a, t)
5535   Записывает в b значение FMath::Max(b, t)
5538 Записывает в e0 значение clamp_rgba(line_k * a + line_m)
5539 Записывает в e1 значение clamp_rgba(line_k * b + line_m)
```

<a id="sym-526933"></a>

## impl::astcrt::principal_component_analysis

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5544 · function

```
void impl::astcrt::principal_component_analysis(const unorm8_t texels[BLOCK_TEXEL_COUNT],size_t count,vec3f_t & line_k,vec3f_t & line_m)
```

AST · строки 5544–5557

```
5549 Записывает в line_m значение mean(texels, count)
5551 Объявляет — vec3f_t n[BLOCK_TEXEL_COUNT];
5552 Вызывает subtract(texels, count, line_m, n)
5554 Объявляет — mat3x3f_t w = covariance(n, count);
5556 Вызывает eigen_vector(w, line_k)
```

<a id="sym-526934"></a>

## impl::astcrt::principal_component_analysis

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5561 · function

```
void impl::astcrt::principal_component_analysis(const unorm8_t texels[BLOCK_TEXEL_COUNT],size_t count,vec4f_t & line_k,vec4f_t & line_m)
```

AST · строки 5561–5574

```
5566 Записывает в line_m значение mean4(texels, count)
5568 Объявляет — vec4f_t n[BLOCK_TEXEL_COUNT];
5569 Вызывает subtract(texels, count, line_m, n)
5571 Объявляет — mat4x4f_t w = covariance(n, count);
5573 Вызывает eigen_vector(w, line_k)
```

<a id="sym-526935"></a>

## impl::astcrt::compress_block

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5578 · function

```
void impl::astcrt::compress_block(const unorm8_t texels[BLOCK_WIDTH * BLOCK_HEIGHT],PhysicalBlock * physical_block)
```

AST · строки 5578–5610

```
5582 Объявляет — unorm8_t color;
5583 Объявляет — int32 Epsilon = APPROX_COLOR_EPSILON;
5584 Если (is_solid(texels, BLOCK_WIDTH * BLOCK_HEIGHT, &color, Epsilon))
5586   Вызывает encode_void_extent(to_vec3i(color), physical_block)
5587   Завершает вызов без значения
5593 Если (BLOCK_WIDTH>4)
5595   Объявляет — uint8 luminances[BLOCK_WIDTH * BLOCK_HEIGHT];
5596   Объявляет — int32 Epsilon = APPROX_COLOR_EPSILON;
5597   Если (is_greyscale(texels, BLOCK_WIDTH * BLOCK_HEIGHT, luminances, Epsilon))
5599     Вызывает encode_luminance<BLOCK_WIDTH, BLOCK_HEIGHT>(luminances, physical_block)
5600     Завершает вызов без значения
5605 Объявляет — vec3f_t k, m;
5606 Вызывает principal_component_analysis<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, BLOCK_WIDTH * BLOCK_HEIGHT, k, m)
5607 Объявляет — vec3f_t e0, e1;
5608 Вызывает find_min_max(texels, BLOCK_WIDTH * BLOCK_HEIGHT, k, m, e0, e1)
5609 Вызывает encode_rgb_single_partition<BLOCK_WIDTH, BLOCK_HEIGHT>(texels, e0, e1, physical_block)
```

<a id="sym-526936"></a>

## impl::astcrt::compress_block_rgba

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5614 · function

```
void impl::astcrt::compress_block_rgba(const unorm8_t texels[BLOCK_WIDTH * BLOCK_HEIGHT],PhysicalBlock * physical_block)
```

AST · строки 5614–5710

```
5616 Объявляет — unorm8_t color;
5622 Объявляет — int32 Epsilon = APPROX_COLOR_EPSILON;
5624 Объявляет — bool isSolidRGBA = is_solid_rgba(texels, BLOCK_WIDTH * BLOCK_HEIGHT, &color, Epsilon);
5625 Если (isSolidRGBA)
5627   Вызывает encode_void_extent(to_vec4i(color), physical_block)
5628   Завершает вызов без значения
5633 Объявляет — bool bDualPlane = false;
5634 Если (bDualPlane)
5637   Объявляет — vec3f_t e0, e1;
5638   Объявляет — bool isSolid = is_solid(texels, BLOCK_WIDTH * BLOCK_HEIGHT, &color, Epsilon);
5639   Если (isSolid)
5641     Записывает в e0 значение e1 = to_vec3f(texels[0])
5643   Иначе
5645     Объявляет — vec3f_t k, m;
5646     Вызывает principal_component_analysis<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, BLOCK_WIDTH * BLOCK_HEIGHT, k, m)
5647     Вызывает find_min_max(texels, BLOCK_WIDTH * BLOCK_HEIGHT, k, m, e0, e1)
5651   Объявляет — uint8 l0 = 255;
5652   Объявляет — uint8 l1 = 0;
5653   Цикл — for (size_t i = 0; i < BLOCK_WIDTH * BLOCK_HEIGHT; ++i)
5655     Записывает в l0 значение FMath::Min(l0, texels[i].components[3])
5656     Записывает в l1 значение FMath::Max(l1, texels[i].components[3])
5659   Объявляет — vec4f_t re0(e0.r, e0.g, e0.b, float(l0));
5660   Объявляет — vec4f_t re1(e1.r, e1.g, e1.b, float(l1));
5662   Вызывает encode_rgba_single_partition_dual_plane<BLOCK_WIDTH, BLOCK_HEIGHT>(texels, re0, re1, physical_block)
5664 Иначе
5667   Объявляет — vec4f_t re0, re1;
5668   Объявляет — vec4f_t k, m;
5669   Вызывает principal_component_analysis<BLOCK_WIDTH* BLOCK_HEIGHT>(texels, BLOCK_WIDTH * BLOCK_HEIGHT, k, m)
5670   Вызывает find_min_max(texels, BLOCK_WIDTH * BLOCK_HEIGHT, k, m, re0, re1)
5699   Если (BLOCK_WIDTH < 7 && BLOCK_HEIGHT < 7)
5702     Вызывает encode_rgba_single_partition<BLOCK_WIDTH, BLOCK_HEIGHT>(texels, re0, re1, physical_block, bDualPlane)
5704   Иначе
5707     Вызывает encode_rgba_single_partition_8x8_infill_7x7(texels, re0, re1, physical_block, bDualPlane)
```

<a id="sym-526937"></a>

## impl::astcrt::compress_block_la

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5714 · function

```
void impl::astcrt::compress_block_la(const unorm8_t texels[BLOCK_WIDTH * BLOCK_HEIGHT],PhysicalBlock * physical_block)
```

AST · строки 5714–5751

```
5716 Объявляет — unorm8_t color;
5717 Объявляет — int32 Epsilon = APPROX_COLOR_EPSILON;
5718 Объявляет — bool isSolidRGBA = is_solid_rgba(texels, BLOCK_WIDTH * BLOCK_HEIGHT, &color, Epsilon);
5719 Если (isSolidRGBA)
5721   Вызывает encode_void_extent(vec4i_t(color.components[2], color.components[2], color.components[2], color.components[1]), physical_block)
5722   Завершает вызов без значения
5725 Объявляет — uint8 r0 = 255;
5726 Объявляет — uint8 r1 = 0;
5727 Объявляет — uint8 g0 = 255;
5728 Объявляет — uint8 g1 = 0;
5729 Цикл — for (size_t i = 0; i < BLOCK_WIDTH * BLOCK_HEIGHT; ++i)
5731   Записывает в r0 значение FMath::Min(r0, texels[i].components[2])
5732   Записывает в r1 значение FMath::Max(r1, texels[i].components[2])
5733   Записывает в g0 значение FMath::Min(g0, texels[i].components[1])
5734   Записывает в g1 значение FMath::Max(g1, texels[i].components[1])
5738 Объявляет — bool bUseDualPlane = false;
5739 Если (bUseDualPlane)
5741   Объявляет — vec4f_t re0(r0, g0, r0, g0);
5742   Объявляет — vec4f_t re1(r1, g1, r1, g1);
5743   Вызывает encode_la_single_partition_dual_plane<BLOCK_WIDTH, BLOCK_HEIGHT>(texels, re0, re1, physical_block)
5745 Иначе
5747   Объявляет — vec3f_t re0(r0, g0, 0);
5748   Объявляет — vec3f_t re1(r1, g1, 0);
5749   Вызывает encode_la_single_partition<BLOCK_WIDTH, BLOCK_HEIGHT>(texels, re0, re1, physical_block)
```

<a id="sym-526938"></a>

## impl::astcdec::inBounds

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5765 · function

```
bool impl::astcdec::inBounds(int32 v,int32 l,int32 h)
```

AST · строки 5765–5768

```
5767 Возвращает (v >= l) && (v < h)
```

<a id="sym-526939"></a>

## impl::astcdec::inRange

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5770 · function

```
bool impl::astcdec::inRange(int32 v,int32 l,int32 h)
```

AST · строки 5770–5773

```
5772 Возвращает (v >= l) && (v <= h)
```

<a id="sym-526940"></a>

## impl::astcdec::asUint

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5778 · function

```
FUint32Vector4 impl::astcdec::asUint(FInt32Vector4 v)
```

AST · строки 5778–5781

```
5780 Возвращает FUint32Vector4(FMath::Max(0, v[0]), FMath::Max(0, v[1]), FMath::Max(0, v[2]), FMath::Max(0, v[3]))
```

<a id="sym-526941"></a>

## impl::astcdec::deDivRoundUp32

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5783 · function

```
uint32_t impl::astcdec::deDivRoundUp32(uint32_t a,uint32_t b)
```

AST · строки 5783–5786

```
5785 Возвращает (a + b - 1) / b
```

<a id="sym-526942"></a>

## impl::astcdec::deInBounds32

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5788 · function

```
bool impl::astcdec::deInBounds32(uint32_t v,uint32_t l,uint32_t h)
```

AST · строки 5788–5791

```
5790 Возвращает (v >= l) && (v < h)
```

<a id="sym-526943"></a>

## impl::astcdec::getBit

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5800 · function

```
uint32 impl::astcdec::getBit(uint32 src,int ndx)
```

AST · строки 5800–5804

```
5802 Вызывает check(inBounds(ndx, 0, 32))
5803 Возвращает (src >> ndx) & 1
```

<a id="sym-526944"></a>

## impl::astcdec::getBits

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5805 · function

```
uint32 impl::astcdec::getBits(uint32 src,int low,int high)
```

AST · строки 5805–5813

```
5807 Объявляет — const int numBits = (high - low) + 1;
5808 Вызывает check(inRange(numBits, 1, 32))
5809 Если (numBits < 32)
5810   Возвращает (uint32)((src >> low) & ((1u << numBits) - 1))
5811 Иначе
5812   Возвращает (uint32)((src >> low) & 0xFFFFFFFFu)
```

<a id="sym-526945"></a>

## impl::astcdec::isBitSet

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5814 · function

```
bool impl::astcdec::isBitSet(uint32 src,int ndx)
```

AST · строки 5814–5817

```
5816 Возвращает getBit(src, ndx) != 0
```

<a id="sym-526946"></a>

## impl::astcdec::NewReverseBits

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5819 · function

```
uint32 impl::astcdec::NewReverseBits(uint32 src,int numBits)
```

AST · строки 5819–5840

```
5821 Вызывает miro_check(numBits <= 8)
5831 Объявляет — uint8 r = astcrt::bit_reverse_table[src];
5839 Возвращает r >> (8 - numBits)
```

<a id="sym-526947"></a>

## impl::astcdec::bitReplicationScale

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5842 · function

```
uint32 impl::astcdec::bitReplicationScale(uint32 src,int numSrcBits,int numDstBits)
```

AST · строки 5842–5850

```
5844 Вызывает check(numSrcBits <= numDstBits)
5845 Вызывает check((src & ((1 << numSrcBits) - 1)) == src)
5846 Объявляет — uint32 dst = 0;
5847 Цикл — for (int shift = numDstBits - numSrcBits; shift > -numSrcBits; shift -= numSrcBits)
5848   Обновляет dst операцией |= с shift >= 0 ? src << shift : src >> -shift
5849 Возвращает dst
```

<a id="sym-526948"></a>

## impl::astcdec::signExtend

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5852 · function

```
int32 impl::astcdec::signExtend(int32 src,int numSrcBits)
```

AST · строки 5852–5857

```
5854 Вызывает check(inRange(numSrcBits, 2, 31))
5855 Объявляет — const bool negative = (src & (1 << (numSrcBits - 1))) != 0;
5856 Возвращает src | (negative ? ~((1 << numSrcBits) - 1) : 0)
```

<a id="sym-526949"></a>

## impl::astcdec::ISEParams::ISEParams

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5871 · function

```
impl::astcdec::ISEParams::ISEParams(ISEMode mode_,int numBits_)
```

AST · строки 5871–5871

```
5871 Инициализирует — : mode(mode_), numBits(numBits_)
5871 Пустое тело функции.
```

<a id="sym-526950"></a>

## impl::astcdec::computeNumRequiredBits

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5874 · function

```
int impl::astcdec::computeNumRequiredBits(const ISEParams & iseParams,int numValues)
```

AST · строки 5874–5885

```
5876 Выбор ветви — switch (iseParams.mode)
5878   Ветка ISEMODE_TRIT
5878     Возвращает deDivRoundUp32(numValues * 8, 5) + numValues * iseParams.numBits
5879   Ветка ISEMODE_QUINT
5879     Возвращает deDivRoundUp32(numValues * 7, 3) + numValues * iseParams.numBits
5880   Ветка ISEMODE_PLAIN_BIT
5880     Возвращает numValues * iseParams.numBits
5881   Ветка default
5882     Вызывает check(false)
5883     Возвращает -1
```

<a id="sym-526951"></a>

## impl::astcdec::computeMaximumRangeISEParams

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5887 · function

```
ISEParams impl::astcdec::computeMaximumRangeISEParams(int numAvailableBits,int numValuesInSequence)
```

AST · строки 5887–5922

```
5889 Объявляет — int curBitsForTritMode = 6;
5890 Объявляет — int curBitsForQuintMode = 5;
5891 Объявляет — int curBitsForPlainBitMode = 8;
5892 Цикл с условием — while (true)
5894   Вызывает check(curBitsForTritMode > 0 || curBitsForQuintMode > 0 || curBitsForPlainBitMode > 0)
5895   Объявляет — const int tritRange = curBitsForTritMode > 0 ? (3 << curBitsForTritMode) - 1 : -1;
5896   Объявляет — const int quintRange = curBitsForQuintMode > 0 ? (5 << curBitsForQuintMode) - 1 : -1;
5897   Объявляет — const int plainBitRange = curBitsForPlainBitMode > 0 ? (1 << curBitsForPlainBitMode) - 1 : -1;
5898   Объявляет — const int maxRange = FMath::Max(FMath::Max(tritRange, quintRange), plainBitRange);
5899   Если (maxRange == tritRange)
5901     Объявляет — const ISEParams params(ISEMODE_TRIT, curBitsForTritMode);
5902     Если (computeNumRequiredBits(params, numValuesInSequence) <= numAvailableBits)
5903       Возвращает ISEParams(ISEMODE_TRIT, curBitsForTritMode)
5904     Операция — curBitsForTritMode--
5906   Иначе
5906     Если (maxRange == quintRange)
5908       Объявляет — const ISEParams params(ISEMODE_QUINT, curBitsForQuintMode);
5909       Если (computeNumRequiredBits(params, numValuesInSequence) <= numAvailableBits)
5910         Возвращает ISEParams(ISEMODE_QUINT, curBitsForQuintMode)
5911       Операция — curBitsForQuintMode--
5913     Иначе
5915       Объявляет — const ISEParams params(ISEMODE_PLAIN_BIT, curBitsForPlainBitMode);
5916       Вызывает check(maxRange == plainBitRange)
5917       Если (computeNumRequiredBits(params, numValuesInSequence) <= numAvailableBits)
5918         Возвращает ISEParams(ISEMODE_PLAIN_BIT, curBitsForPlainBitMode)
5919       Операция — curBitsForPlainBitMode--
```

<a id="sym-526952"></a>

## impl::astcdec::computeNumColorEndpointValues

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5924 · function

```
int impl::astcdec::computeNumColorEndpointValues(uint32 endpointMode)
```

AST · строки 5924–5928

```
5926 Вызывает check(endpointMode < 16)
5927 Возвращает (endpointMode / 4 + 1) * 2
```

<a id="sym-526953"></a>

## impl::astcdec::Block128::Block128

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5951 · function

```
impl::astcdec::Block128::Block128(const uint8 * src)
```

AST · строки 5951–5959

```
5953 Цикл — for (int wordNdx = 0; wordNdx < NUM_WORDS; wordNdx++)
5955   Записывает в m_words[wordNdx] значение 0
5956   Цикл — for (int byteNdx = 0; byteNdx < WORD_BYTES; byteNdx++)
5957     Обновляет m_words[wordNdx] операцией |= с (Word)src[wordNdx * WORD_BYTES + byteNdx] << (8 * byteNdx)
```

<a id="sym-526954"></a>

## impl::astcdec::Block128::getBit

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5960 · function

```
uint32 impl::astcdec::Block128::getBit(int ndx) const
```

AST · строки 5960–5964

```
5962 Вызывает miro_check(inBounds(ndx, 0, 128))
5963 Возвращает (m_words[ndx / WORD_BITS] >> (ndx % WORD_BITS)) & 1
```

<a id="sym-526955"></a>

## impl::astcdec::Block128::getBits

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5966 · function

```
uint32 impl::astcdec::Block128::getBits(int low,int high) const
```

AST · строки 5966–5984

```
5968 Вызывает miro_check(inBounds(low, 0, 128))
5969 Вызывает miro_check(inBounds(high, 0, 128))
5970 Вызывает miro_check(inRange(high - low + 1, 0, 32))
5971 Если (high - low + 1 == 0)
5972   Возвращает 0
5973 Объявляет — const int word0Ndx = low / WORD_BITS;
5974 Объявляет — const int word1Ndx = high / WORD_BITS;
5976 Если (word0Ndx == word1Ndx)
5977   Возвращает (uint32)((m_words[word0Ndx] & ((((Word)1 << high % WORD_BITS << 1) - 1))) >> ((Word)low % WORD_BITS))
5978 Иначе
5980   Вызывает miro_check(word1Ndx == word0Ndx + 1)
5981   Возвращает (uint32)(m_words[word0Ndx] >> (low % WORD_BITS)) | (uint32)((m_words[word1Ndx] & (((Word)1 << high % WORD_BITS << 1) - 1)) << (high - low - high % WORD_BITS))
```

<a id="sym-526956"></a>

## impl::astcdec::Block128::isBitSet

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5985 · function

```
bool impl::astcdec::Block128::isBitSet(int ndx) const
```

AST · строки 5985–5989

```
5987 Вызывает miro_check(inBounds(ndx, 0, 128))
5988 Возвращает getBit(ndx) != 0
```

<a id="sym-526957"></a>

## impl::astcdec::Block128::isZero

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 5991 · function

```
bool impl::astcdec::Block128::isZero() const
```

AST · строки 5991–5998

```
5993 Цикл — for (int wordNdx = 0; wordNdx < NUM_WORDS; wordNdx++)
5995   Если (m_words[wordNdx])
5995     Возвращает false
5997 Возвращает true
```

<a id="sym-526958"></a>

## impl::astcdec::Block128::GetWord

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6000 · function

```
uint64 impl::astcdec::Block128::GetWord(int i) const
```

Возвращает результат индексирования m_words значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_words.

AST · строки 6000–6000

```
6000 Возвращает m_words[i]
```

<a id="sym-526959"></a>

## impl::astcdec::BitAccessStream::BitAccessStream

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6011 · function

```
impl::astcdec::BitAccessStream::BitAccessStream(const Block128 & src,int startNdxInSrc,int length)
```

AST · строки 6011–6017

```
6012 Инициализирует — : m_src(src) , m_startNdxInSrc(startNdxInSrc) , m_length(length) , m_ndx(0)
6016 Пустое тело функции.
```

<a id="sym-526960"></a>

## impl::astcdec::BitAccessStream::getNext

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6020 · function

```
uint32 impl::astcdec::BitAccessStream::getNext(int num)
```

AST · строки 6020–6039

```
6022 Если (num == 0 || m_ndx >= m_length)
6023   Возвращает 0
6024 Объявляет — const int end = m_ndx + num;
6025 Объявляет — const int numBitsFromSrc = FMath::Max(0, FMath::Min(m_length, end) - m_ndx);
6026 Объявляет — const int low = m_ndx;
6027 Объявляет — const int high = m_ndx + numBitsFromSrc - 1;
6028 Обновляет m_ndx операцией += с num
6029 Если (Forward)
6031   Возвращает m_src.getBits(m_startNdxInSrc + low, m_startNdxInSrc + high)
6033 Иначе
6035   Объявляет — uint32 PreReverse = m_src.getBits(m_startNdxInSrc - high, m_startNdxInSrc - low);
6036   Объявляет — uint32 NewReverse = NewReverseBits(PreReverse, numBitsFromSrc);
6037   Возвращает NewReverse
```

<a id="sym-526961"></a>

## impl::astcdec::ASTCBlockMode::ASTCBlockMode

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6066 · function

```
impl::astcdec::ASTCBlockMode::ASTCBlockMode(void)
```

AST · строки 6066–6074

```
6067 Инициализирует — : isError(true) , isVoidExtent(true) , isDualPlane(true) , weightGridWidth(-1) , weightGridHeight(-1) , weightISEParams(ISEMODE_LAST, -1)
6073 Пустое тело функции.
```

<a id="sym-526962"></a>

## impl::astcdec::computeNumWeights

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6077 · function

```
int impl::astcdec::computeNumWeights(const ASTCBlockMode & mode)
```

AST · строки 6077–6080

```
6079 Возвращает mode.weightGridWidth * mode.weightGridHeight * (mode.isDualPlane ? 2 : 1)
```

<a id="sym-526963"></a>

## impl::astcdec::getASTCBlockMode

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6093 · function

```
ASTCBlockMode impl::astcdec::getASTCBlockMode(uint32 blockModeData)
```

AST · строки 6093–6193

```
6095 Объявляет — ASTCBlockMode blockMode;
6096 Записывает в blockMode.isError значение true
6097 Записывает в blockMode.isVoidExtent значение getBits(blockModeData, 0, 8) == 0x1fc
6098 Если (!blockMode.isVoidExtent)
6100   Если ((getBits(blockModeData, 0, 1) == 0 && getBits(blockModeData, 6, 8) == 7) || getBits(blockModeData, 0, 3) == 0)
6101     Возвращает blockMode
6102   Объявляет — uint32 r = (uint32)-1;
6103   Если (getBits(blockModeData, 0, 1) == 0)
6105     Объявляет — const uint32 r0 = getBit(blockModeData, 4);
6106     Объявляет — const uint32 r1 = getBit(blockModeData, 2);
6107     Объявляет — const uint32 r2 = getBit(blockModeData, 3);
6108     Объявляет — const uint32 i78 = getBits(blockModeData, 7, 8);
6109     Записывает в r значение (r2 << 2) | (r1 << 1) | (r0 << 0)
6110     Если (i78 == 3)
6112       Объявляет — const bool i5 = isBitSet(blockModeData, 5);
6113       Записывает в blockMode.weightGridWidth значение i5 ? 10 : 6
6114       Записывает в blockMode.weightGridHeight значение i5 ? 6 : 10
6116     Иначе
6118       Объявляет — const uint32 a = getBits(blockModeData, 5, 6);
6119       Выбор ветви — switch (i78)
6121         Ветка 0
6121           Записывает в blockMode.weightGridWidth значение 12
6121           Записывает в blockMode.weightGridHeight значение a + 2
6121           Выходит из ближайшего цикла или switch — break;
6122         Ветка 1
6122           Записывает в blockMode.weightGridWidth значение a + 2
6122           Записывает в blockMode.weightGridHeight значение 12
6122           Выходит из ближайшего цикла или switch — break;
6123         Ветка 2
6123           Записывает в blockMode.weightGridWidth значение a + 6
6123           Записывает в blockMode.weightGridHeight значение getBits(blockModeData, 9, 10) + 6
6123           Выходит из ближайшего цикла или switch — break;
6124         Ветка default
6124           Вызывает check(false)
6128   Иначе
6130     Объявляет — const uint32 r0 = getBit(blockModeData, 4);
6131     Объявляет — const uint32 r1 = getBit(blockModeData, 0);
6132     Объявляет — const uint32 r2 = getBit(blockModeData, 1);
6133     Объявляет — const uint32 i23 = getBits(blockModeData, 2, 3);
6134     Объявляет — const uint32 a = getBits(blockModeData, 5, 6);
6135     Записывает в r значение (r2 << 2) | (r1 << 1) | (r0 << 0)
6136     Если (i23 == 3)
6138       Объявляет — const uint32 b = getBit(blockModeData, 7);
6139       Объявляет — const bool i8 = isBitSet(blockModeData, 8);
6140       Записывает в blockMode.weightGridWidth значение i8 ? b + 2 : a + 2
6141       Записывает в blockMode.weightGridHeight значение i8 ? a + 2 : b + 6
6143     Иначе
6145       Объявляет — const uint32 b = getBits(blockModeData, 7, 8);
6146       Выбор ветви — switch (i23)
6148         Ветка 0
6148           Записывает в blockMode.weightGridWidth значение b + 4
6148           Записывает в blockMode.weightGridHeight значение a + 2
6148           Выходит из ближайшего цикла или switch — break;
6149         Ветка 1
6149           Записывает в blockMode.weightGridWidth значение b + 8
6149           Записывает в blockMode.weightGridHeight значение a + 2
6149           Выходит из ближайшего цикла или switch — break;
6150         Ветка 2
6150           Записывает в blockMode.weightGridWidth значение a + 2
6150           Записывает в blockMode.weightGridHeight значение b + 8
6150           Выходит из ближайшего цикла или switch — break;
6151         Ветка default
6151           Вызывает check(false)
6155   Объявляет — const bool zeroDH = getBits(blockModeData, 0, 1) == 0 && getBits(blockModeData, 7, 8) == 2;
6156   Объявляет — const bool h = zeroDH ? 0 : isBitSet(blockModeData, 9);
6157   Записывает в blockMode.isDualPlane значение zeroDH ? 0 : isBitSet(blockModeData, 10)
6159   Объявляет — ISEMode& m = blockMode.weightISEParams.mode;
6160   Объявляет — int& b = blockMode.weightISEParams.numBits;
6161   Записывает в m значение ISEMODE_PLAIN_BIT
6162   Записывает в b значение 0
6163   Если (h)
6165     Выбор ветви — switch (r)
6167       Ветка 2
6167         Записывает в m значение ISEMODE_QUINT
6167         Записывает в b значение 1
6167         Выходит из ближайшего цикла или switch — break;
6168       Ветка 3
6168         Записывает в m значение ISEMODE_TRIT
6168         Записывает в b значение 2
6168         Выходит из ближайшего цикла или switch — break;
6169       Ветка 4
6169         Записывает в b значение 4
6169         Выходит из ближайшего цикла или switch — break;
6170       Ветка 5
6170         Записывает в m значение ISEMODE_QUINT
6170         Записывает в b значение 2
6170         Выходит из ближайшего цикла или switch — break;
6171       Ветка 6
6171         Записывает в m значение ISEMODE_TRIT
6171         Записывает в b значение 3
6171         Выходит из ближайшего цикла или switch — break;
6172       Ветка 7
6172         Записывает в b значение 5
6172         Выходит из ближайшего цикла или switch — break;
6173       Ветка default
6173         Вызывает check(false)
6176   Иначе
6178     Выбор ветви — switch (r)
6180       Ветка 2
6180         Записывает в b значение 1
6180         Выходит из ближайшего цикла или switch — break;
6181       Ветка 3
6181         Записывает в m значение ISEMODE_TRIT
6181         Выходит из ближайшего цикла или switch — break;
6182       Ветка 4
6182         Записывает в b значение 2
6182         Выходит из ближайшего цикла или switch — break;
6183       Ветка 5
6183         Записывает в m значение ISEMODE_QUINT
6183         Выходит из ближайшего цикла или switch — break;
6184       Ветка 6
6184         Записывает в m значение ISEMODE_TRIT
6184         Записывает в b значение 1
6184         Выходит из ближайшего цикла или switch — break;
6185       Ветка 7
6185         Записывает в b значение 3
6185         Выходит из ближайшего цикла или switch — break;
6186       Ветка default
6186         Вызывает check(false)
6191 Записывает в blockMode.isError значение false
6192 Возвращает blockMode
```

<a id="sym-526964"></a>

## impl::astcdec::setASTCErrorColorBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6195 · function

```
void impl::astcdec::setASTCErrorColorBlock(void * dst,int blockWidth,int blockHeight,bool isSRGB)
```

AST · строки 6195–6219

```
6197 Если (isSRGB)
6199   Объявляет — uint8* const dstU = (uint8*)dst;
6200   Цикл — for (int i = 0; i < blockWidth * blockHeight; i++)
6202     Записывает в dstU[4 * i + 0] значение 0xff
6203     Записывает в dstU[4 * i + 1] значение 0
6204     Записывает в dstU[4 * i + 2] значение 0xff
6205     Записывает в dstU[4 * i + 3] значение 0xff
6208 Иначе
6210   Объявляет — float* const dstF = (float*)dst;
6211   Цикл — for (int i = 0; i < blockWidth * blockHeight; i++)
6213     Записывает в dstF[4 * i + 0] значение 1.0f
6214     Записывает в dstF[4 * i + 1] значение 0.0f
6215     Записывает в dstF[4 * i + 2] значение 1.0f
6216     Записывает в dstF[4 * i + 3] значение 1.0f
```

<a id="sym-526965"></a>

## impl::astcdec::decodeVoidExtentBlockSRGB

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6222 · function

```
void impl::astcdec::decodeVoidExtentBlockSRGB(void * dst,const Block128 & blockData)
```

AST · строки 6222–6237

```
6224 Объявляет — uint64 HighWord = blockData.GetWord(1);
6226 Объявляет — uint8 rgba[4];
6227 Записывает в rgba[0] значение uint8(HighWord >> 8)
6228 Записывает в rgba[1] значение uint8(HighWord >> 24)
6229 Записывает в rgba[2] значение uint8(HighWord >> 40)
6230 Записывает в rgba[3] значение uint8(HighWord >> 56)
6232 Объявляет — uint32* const dstU = (uint32*)dst;
6233 Цикл — for (int i = 0; i < BlockSize * BlockSize; i++)
6235   Вызывает FMemory::Memcpy(&dstU[i], rgba, 4)
```

<a id="sym-526966"></a>

## impl::astcdec::decodeColorEndpointModes

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6239 · function

```
void impl::astcdec::decodeColorEndpointModes(uint32 * endpointModesDst,const Block128 & blockData,int numPartitions,int extraCemBitsStart)
```

AST · строки 6239–6265

```
6241 Если (numPartitions == 1)
6242   Записывает в endpointModesDst[0] значение blockData.getBits(13, 16)
6243 Иначе
6245   Объявляет — const uint32 highLevelSelector = blockData.getBits(23, 24);
6246   Если (highLevelSelector == 0)
6248     Объявляет — const uint32 mode = blockData.getBits(25, 28);
6249     Цикл — for (int i = 0; i < numPartitions; i++)
6250       Записывает в endpointModesDst[i] значение mode
6252   Иначе
6254     Цикл — for (int partNdx = 0; partNdx < numPartitions; partNdx++)
6256       Объявляет — const uint32 cemClass = highLevelSelector - (blockData.isBitSet(25 + partNdx) ? 0 : 1);
6257       Объявляет — const uint32 lowBit0Ndx = numPartitions + 2 * partNdx;
6258       Объявляет — const uint32 lowBit1Ndx = numPartitions + 2 * partNdx + 1;
6259       Объявляет — const uint32 lowBit0 = blockData.getBit(lowBit0Ndx < 4 ? 25 + lowBit0Ndx : extraCemBitsStart + lowBit0Ndx - 4);
6260       Объявляет — const uint32 lowBit1 = blockData.getBit(lowBit1Ndx < 4 ? 25 + lowBit1Ndx : extraCemBitsStart + lowBit1Ndx - 4);
6261       Записывает в endpointModesDst[partNdx] значение (cemClass << 2) | (lowBit1 << 1) | lowBit0
```

<a id="sym-526967"></a>

## impl::astcdec::computeNumColorEndpointValues

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6267 · function

```
int impl::astcdec::computeNumColorEndpointValues(const uint32 * endpointModes,int numPartitions)
```

AST · строки 6267–6273

```
6269 Объявляет — int result = 0;
6270 Цикл — for (int i = 0; i < numPartitions; i++)
6271   Обновляет result операцией += с computeNumColorEndpointValues(endpointModes[i])
6272 Возвращает result
```

<a id="sym-526968"></a>

## impl::astcdec::decodeISETritBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6276 · function

```
void impl::astcdec::decodeISETritBlock(ISEDecodedResult * dst,int numValues,BitAccessStream<Forward> & data,int numBits)
```

AST · строки 6276–6328

```
6278 Вызывает check(inRange(numValues, 1, 5))
6279 Объявляет — uint32 m[5];
6280 Записывает в m[0] значение data.getNext(numBits)
6281 Объявляет — uint32 T01 = data.getNext(2);
6282 Записывает в m[1] значение data.getNext(numBits)
6283 Объявляет — uint32 T23 = data.getNext(2);
6284 Записывает в m[2] значение data.getNext(numBits)
6285 Объявляет — uint32 T4 = data.getNext(1);
6286 Записывает в m[3] значение data.getNext(numBits)
6287 Объявляет — uint32 T56 = data.getNext(2);
6288 Записывает в m[4] значение data.getNext(numBits)
6289 Объявляет — uint32 T7 = data.getNext(1);
6290 Выбор ветви — switch (numValues)
6293   Ветка 1
6293     Записывает в T23 значение 0
6294   Ветка 2
6294     Записывает в T4 значение 0
6295   Ветка 3
6295     Записывает в T56 значение 0
6296   Ветка 4
6296     Записывает в T7 значение 0
6297   Ветка 5
6297     Выходит из ближайшего цикла или switch — break;
6298   Ветка default
6299     Вызывает check(false)
6301 Объявляет — const uint32 T = (T7 << 7) | (T56 << 5) | (T4 << 4) | (T23 << 2) | (T01 << 0);
6302 Объявляет — static const uint32 tritsFromT[256][5] = { { 0,0,0,0,0 }, { 1,0,0,0,0 }, { 2,0,0,0,0 }, { 0,0,2,0,0 }, { 0,1,0,0,0 }, { 1,1,0,0,0 }, { 2,1,0,0,0 }, { 1,0,2,0,0 }, { 0,2,0,0,0 }, { 1,2,0,0,0 }, { 2,2,0,0,0 }, { 2,0,2,0,0 }, { 0,2,2,0,0 }, { 1,2,2,0,0 }, { 2,2,2,0,0 }, { 2,0,2,0,0 }, { 0,0,1,0,0 }, { 1,0,1,0,0 }, { 2,0,1,0,0 }, { 0,1,2,0,0 }, { 0,1,1,0,0 }, { 1,1,1,0,0 }, { 2,1,1,0,0 }, { 1,1,2,0,0 }, { 0,2,1,0,0 }, { 1,2,1,0,0 }, { 2,2,1,0,0 }, { 2,1,2,0,0 }, { 0,0,0,2,2 }, { 1,0,0,2,2 }, { 2,0,0,2,2 }, { 0,0,2,2,2 }, { 0,0,0,1,0 }, { 1,0,0,1,0 }, { 2,0,0,1,0 }, { 0,0,2,1,0 }, { 0,1,0,1,0 }, { 1,1,0,1,0 }, { 2,1,0,1,0 }, { 1,0,2,1,0 }, { 0,2,0,1,0 }, { 1,2,0,1,0 }, { 2,2,0,1,0 }, { 2,0,2,1,0 }, { 0,2,2,1,0 }, { 1,2,2,1,0 }, { 2,2,2,1,0 }, { 2,0,2,1,0 }, { 0,0,1,1,0 }, { 1,0,1,1,0 }, { 2,0,1,1,0 }, { 0,1,2,1,0 }, { 0,1,1,1,0 }, { 1,1,1,1,0 }, { 2,1,1,1,0 }, { 1,1,2,1,0 }, { 0,2,1,1,0 }, { 1,2,1,1,0 }, { 2,2,1,1,0 }, { 2,1,2,1,0 }, { 0,1,0,2,2 }, { 1,1,0,2,2 }, { 2,1,0,2,2 }, { 1,0,2,2,2 }, { 0,0,0,2,0 }, { 1,0,0,2,0 }, { 2,0,0,2,0 }, { 0,0,2,2,0 }, { 0,1,0,2,0 }, { 1,1,0,2,0 }, { 2,1,0,2,0 }, { 1,0,2,2,0 }, { 0,2,0,2,0 }, { 1,2,0,2,0 }, { 2,2,0,2,0 }, { 2,0,2,2,0 }, { 0,2,2,2,0 }, { 1,2,2,2,0 }, { 2,2,2,2,0 }, { 2,0,2,2,0 }, { 0,0,1,2,0 }, { 1,0,1,2,0 }, { 2,0,1,2,0 }, { 0,1,2,2,0 }, { 0,1,1,2,0 }, { 1,1,1,2,0 }, { 2,1,1,2,0 }, { 1,1,2,2,0 }, { 0,2,1,2,0 }, { 1,2,1,2,0 }, { 2,2,1,2,0 }, { 2,1,2,2,0 }, { 0,2,0,2,2 }, { 1,2,0,2,2 }, { 2,2,0,2,2 }, { 2,0,2,2,2 }, { 0,0,0,0,2 }, { 1,0,0,0,2 }, { 2,0,0,0,2 }, { 0,0,2,0,2 }, { 0,1,0,0,2 }, { 1,1,0,0,2 }, { 2,1,0,0,2 }, { 1,0,2,0,2 }, { 0,2,0,0,2 }, { 1,2,0,0,2 }, { 2,2,0,0,2 }, { 2,0,2,0,2 }, { 0,2,2,0,2 }, { 1,2,2,0,2 }, { 2,2,2,0,2 }, { 2,0,2,0,2 }, { 0,0,1,0,2 }, { 1,0,1,0,2 }, { 2,0,1,0,2 }, { 0,1,2,0,2 }, { 0,1,1,0,2 }, { 1,1,1,0,2 }, { 2,1,1,0,2 }, { 1,1,2,0,2 }, { 0,2,1,0,2 }, { 1,2,1,0,2 }, { 2,2,1,0,2 }, { 2,1,2,0,2 }, { 0,2,2,2,2 }, { 1,2,2,2,2 }, { 2,2,2,2,2 }, { 2,0,2,2,2 }, { 0,0,0,0,1 }, { 1,0,0,0,1 }, { 2,0,0,0,1 }, { 0,0,2,0,1 }, { 0,1,0,0,1 }, { 1,1,0,0,1 }, { 2,1,0,0,1 }, { 1,0,2,0,1 }, { 0,2,0,0,1 }, { 1,2,0,0,1 }, { 2,2,0,0,1 }, { 2,0,2,0,1 }, { 0,2,2,0,1 }, { 1,2,2,0,1 }, { 2,2,2,0,1 }, { 2,0,2,0,1 }, { 0,0,1,0,1 }, { 1,0,1,0,1 }, { 2,0,1,0,1 }, { 0,1,2,0,1 }, { 0,1,1,0,1 }, { 1,1,1,0,1 }, { 2,1,1,0,1 }, { 1,1,2,0,1 }, { 0,2,1,0,1 }, { 1,2,1,0,1 }, { 2,2,1,0,1 }, { 2,1,2,0,1 }, { 0,0,1,2,2 }, { 1,0,1,2,2 }, { 2,0,1,2,2 }, { 0,1,2,2,2 }, { 0,0,0,1,1 }, { 1,0,0,1,1 }, { 2,0,0,1,1 }, { 0,0,2,1,1 }, { 0,1,0,1,1 }, { 1,1,0,1,1 }, { 2,1,0,1,1 }, { 1,0,2,1,1 }, { 0,2,0,1,1 }, { 1,2,0,1,1 }, { 2,2,0,1,1 }, { 2,0,2,1,1 }, { 0,2,2,1,1 }, { 1,2,2,1,1 }, { 2,2,2,1,1 }, { 2,0,2,1,1 }, { 0,0,1,1,1 }, { 1,0,1,1,1 }, { 2,0,1,1,1 }, { 0,1,2,1,1 }, { 0,1,1,1,1 }, { 1,1,1,1,1 }, { 2,1,1,1,1 }, { 1,1,2,1,1 }, { 0,2,1,1,1 }, { 1,2,1,1,1 }, { 2,2,1,1,1 }, { 2,1,2,1,1 }, { 0,1,1,2,2 }, { 1,1,1,2,2 }, { 2,1,1,2,2 }, { 1,1,2,2,2 }, { 0,0,0,2,1 }, { 1,0,0,2,1 }, { 2,0,0,2,1 }, { 0,0,2,2,1 }, { 0,1,0,2,1 }, { 1,1,0,2,1 }, { 2,1,0,2,1 }, { 1,0,2,2,1 }, { 0,2,0,2,1 }, { 1,2,0,2,1 }, { 2,2,0,2,1 }, { 2,0,2,2,1 }, { 0,2,2,2,1 }, { 1,2,2,2,1 }, { 2,2,2,2,1 }, { 2,0,2,2,1 }, { 0,0,1,2,1 }, { 1,0,1,2,1 }, { 2,0,1,2,1 }, { 0,1,2,2,1 }, { 0,1,1,2,1 }, { 1,1,1,2,1 }, { 2,1,1,2,1 }, { 1,1,2,2,1 }, { 0,2,1,2,1 }, { 1,2,1,2,1 }, { 2,2,1,2,1 }, { 2,1,2,2,1 }, { 0,2,1,2,2 }, { 1,2,1,2,2 }, { 2,2,1,2,2 }, { 2,1,2,2,2 }, { 0,0,0,1,2 }, { 1,0,0,1,2 }, { 2,0,0,1,2 }, { 0,0,2,1,2 }, { 0,1,0,1,2 }, { 1,1,0,1,2 }, { 2,1,0,1,2 }, { 1,0,2,1,2 }, { 0,2,0,1,2 }, { 1,2,0,1,2 }, { 2,2,0,1,2 }, { 2,0,2,1,2 }, { 0,2,2,1,2 }, { 1,2,2,1,2 }, { 2,2,2,1,2 }, { 2,0,2,1,2 }, { 0,0,1,1,2 }, { 1,0,1,1,2 }, { 2,0,1,1,2 }, { 0,1,2,1,2 }, { 0,1,1,1,2 }, { 1,1,1,1,2 }, { 2,1,1,1,2 }, { 1,1,2,1,2 }, { 0,2,1,1,2 }, { 1,2,1,1,2 }, { 2,2,1,1,2 }, { 2,1,2,1,2 }, { 0,2,2,2,2 }, { 1,2,2,2,2 }, { 2,2,2,2,2 }, { 2,1,2,2,2 } };
6321 Объявляет — const uint32(&trits)[5] = tritsFromT[T];
6322 Цикл — for (int i = 0; i < numValues; i++)
6324   Записывает в dst[i].m значение m[i]
6325   Записывает в dst[i].tq значение trits[i]
6326   Записывает в dst[i].v значение (trits[i] << numBits) + m[i]
```

<a id="sym-526969"></a>

## impl::astcdec::decodeISEQuintBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6331 · function

```
void impl::astcdec::decodeISEQuintBlock(ISEDecodedResult * dst,int numValues,BitAccessStream<Forward> & data,int numBits)
```

AST · строки 6331–6381

```
6333 Вызывает check(inRange(numValues, 1, 3))
6334 Объявляет — uint32 m[3];
6335 Записывает в m[0] значение data.getNext(numBits)
6336 Объявляет — uint32 Q012 = data.getNext(3);
6337 Записывает в m[1] значение data.getNext(numBits)
6338 Объявляет — uint32 Q34 = data.getNext(2);
6339 Записывает в m[2] значение data.getNext(numBits)
6340 Объявляет — uint32 Q56 = data.getNext(2);
6341 Выбор ветви — switch (numValues)
6344   Ветка 1
6344     Записывает в Q34 значение 0
6345   Ветка 2
6345     Записывает в Q56 значение 0
6346   Ветка 3
6346     Выходит из ближайшего цикла или switch — break;
6347   Ветка default
6348     Вызывает check(false)
6350 Объявляет — const uint32 Q = (Q56 << 5) | (Q34 << 3) | (Q012 << 0);
6351 Объявляет — static const uint32 quintsFromQ[128][3] = { { 0,0,0 }, { 1,0,0 }, { 2,0,0 }, { 3,0,0 }, { 4,0,0 }, { 0,4,0 }, { 4,4,0 }, { 4,4,4 }, { 0,1,0 }, { 1,1,0 }, { 2,1,0 }, { 3,1,0 }, { 4,1,0 }, { 1,4,0 }, { 4,4,1 }, { 4,4,4 }, { 0,2,0 }, { 1,2,0 }, { 2,2,0 }, { 3,2,0 }, { 4,2,0 }, { 2,4,0 }, { 4,4,2 }, { 4,4,4 }, { 0,3,0 }, { 1,3,0 }, { 2,3,0 }, { 3,3,0 }, { 4,3,0 }, { 3,4,0 }, { 4,4,3 }, { 4,4,4 }, { 0,0,1 }, { 1,0,1 }, { 2,0,1 }, { 3,0,1 }, { 4,0,1 }, { 0,4,1 }, { 4,0,4 }, { 0,4,4 }, { 0,1,1 }, { 1,1,1 }, { 2,1,1 }, { 3,1,1 }, { 4,1,1 }, { 1,4,1 }, { 4,1,4 }, { 1,4,4 }, { 0,2,1 }, { 1,2,1 }, { 2,2,1 }, { 3,2,1 }, { 4,2,1 }, { 2,4,1 }, { 4,2,4 }, { 2,4,4 }, { 0,3,1 }, { 1,3,1 }, { 2,3,1 }, { 3,3,1 }, { 4,3,1 }, { 3,4,1 }, { 4,3,4 }, { 3,4,4 }, { 0,0,2 }, { 1,0,2 }, { 2,0,2 }, { 3,0,2 }, { 4,0,2 }, { 0,4,2 }, { 2,0,4 }, { 3,0,4 }, { 0,1,2 }, { 1,1,2 }, { 2,1,2 }, { 3,1,2 }, { 4,1,2 }, { 1,4,2 }, { 2,1,4 }, { 3,1,4 }, { 0,2,2 }, { 1,2,2 }, { 2,2,2 }, { 3,2,2 }, { 4,2,2 }, { 2,4,2 }, { 2,2,4 }, { 3,2,4 }, { 0,3,2 }, { 1,3,2 }, { 2,3,2 }, { 3,3,2 }, { 4,3,2 }, { 3,4,2 }, { 2,3,4 }, { 3,3,4 }, { 0,0,3 }, { 1,0,3 }, { 2,0,3 }, { 3,0,3 }, { 4,0,3 }, { 0,4,3 }, { 0,0,4 }, { 1,0,4 }, { 0,1,3 }, { 1,1,3 }, { 2,1,3 }, { 3,1,3 }, { 4,1,3 }, { 1,4,3 }, { 0,1,4 }, { 1,1,4 }, { 0,2,3 }, { 1,2,3 }, { 2,2,3 }, { 3,2,3 }, { 4,2,3 }, { 2,4,3 }, { 0,2,4 }, { 1,2,4 }, { 0,3,3 }, { 1,3,3 }, { 2,3,3 }, { 3,3,3 }, { 4,3,3 }, { 3,4,3 }, { 0,3,4 }, { 1,3,4 } };
6362 Если (Q < 128)
6364   Объявляет — const uint32(&quints)[3] = quintsFromQ[Q];
6365   Цикл — for (int i = 0; i < numValues; i++)
6367     Записывает в dst[i].m значение m[i]
6368     Записывает в dst[i].tq значение quints[i]
6369     Записывает в dst[i].v значение (quints[i] << numBits) + m[i]
6372 Иначе
6374   Цикл — for (int i = 0; i < numValues; i++)
6376     Записывает в dst[i].m значение 0
6377     Записывает в dst[i].tq значение 0
6378     Записывает в dst[i].v значение 0
```

<a id="sym-526970"></a>

## impl::astcdec::decodeISEBitBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6384 · function

```
void impl::astcdec::decodeISEBitBlock(ISEDecodedResult * dst,BitAccessStream<Forward> & data,int numBits)
```

AST · строки 6384–6388

```
6386 Записывает в dst[0].m значение data.getNext(numBits)
6387 Записывает в dst[0].v значение dst[0].m
```

<a id="sym-526971"></a>

## impl::astcdec::decodeISE

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6391 · function

```
void impl::astcdec::decodeISE(ISEDecodedResult * dst,int numValues,BitAccessStream<Forward> & data,const ISEParams & params)
```

AST · строки 6391–6417

```
6393 Если (params.mode == ISEMODE_TRIT)
6395   Объявляет — const int numBlocks = deDivRoundUp32(numValues, 5);
6396   Цикл — for (int blockNdx = 0; blockNdx < numBlocks; blockNdx++)
6398     Объявляет — const int numValuesInBlock = blockNdx == numBlocks - 1 ? numValues - 5 * (numBlocks - 1) : 5;
6399     Вызывает decodeISETritBlock(&dst[5 * blockNdx], numValuesInBlock, data, params.numBits)
6402 Иначе
6402   Если (params.mode == ISEMODE_QUINT)
6404     Объявляет — const int numBlocks = deDivRoundUp32(numValues, 3);
6405     Цикл — for (int blockNdx = 0; blockNdx < numBlocks; blockNdx++)
6407       Объявляет — const int numValuesInBlock = blockNdx == numBlocks - 1 ? numValues - 3 * (numBlocks - 1) : 3;
6408       Вызывает decodeISEQuintBlock(&dst[3 * blockNdx], numValuesInBlock, data, params.numBits)
6411   Иначе
6413     Вызывает check(params.mode == ISEMODE_PLAIN_BIT)
6414     Цикл — for (int i = 0; i < numValues; i++)
6415       Вызывает decodeISEBitBlock(&dst[i], data, params.numBits)
```

<a id="sym-526972"></a>

## impl::astcdec::unquantizeColorEndpoints

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6419 · function

```
void impl::astcdec::unquantizeColorEndpoints(uint32 * dst,const ISEDecodedResult * iseResults,int numEndpoints,const ISEParams & iseParams)
```

AST · строки 6419–6458

```
6421 Если (iseParams.mode == ISEMODE_TRIT || iseParams.mode == ISEMODE_QUINT)
6423   Объявляет — const int rangeCase = iseParams.numBits * 2 - (iseParams.mode == ISEMODE_TRIT ? 2 : 1);
6424   Вызывает check(inRange(rangeCase, 0, 10))
6425   Объявляет — static const uint32 Ca[11] = { 204, 113, 93, 54, 44, 26, 22, 13, 11, 6, 5 };
6426   Объявляет — const uint32 C = Ca[rangeCase];
6427   Цикл — for (int endpointNdx = 0; endpointNdx < numEndpoints; endpointNdx++)
6429     Объявляет — const uint32 a = getBit(iseResults[endpointNdx].m, 0);
6430     Объявляет — const uint32 b = getBit(iseResults[endpointNdx].m, 1);
6431     Объявляет — const uint32 c = getBit(iseResults[endpointNdx].m, 2);
6432     Объявляет — const uint32 d = getBit(iseResults[endpointNdx].m, 3);
6433     Объявляет — const uint32 e = getBit(iseResults[endpointNdx].m, 4);
6434     Объявляет — const uint32 f = getBit(iseResults[endpointNdx].m, 5);
6435     Объявляет — const uint32 A = a == 0 ? 0 : (1 << 9) - 1;
6436     Объявляет — const uint32 B = rangeCase == 0 ? 0 : rangeCase == 1 ? 0 : rangeCase == 2 ? (b << 8) | (b << 4) | (b << 2) | (b << 1) : rangeCase == 3 ? (b << 8) | (b << 3) | (b << 2) : rangeCase == 4 ? (c << 8) | (b << 7) | (c << 3) | (b << 2) | (c << 1) | (b << 0) : rangeCase == 5 ? (c << 8) | (b << 7) | (c << 2) | (b << 1) | (c << 0) : rangeCase == 6 ? (d << 8) | (c << 7) | (b << 6) | (d << 2) | (c << 1) | (b << 0) : rangeCase == 7 ? (d << 8) | (c << 7) | (b << 6) | (d << 1) | (c << 0) : rangeCase == 8 ? (e << 8) | (d << 7) | (c << 6) | (b << 5) | (e << 1) | (d << 0) : rangeCase == 9 ? (e << 8) | (d << 7) | (c << 6) | (b << 5) | (e << 0) : rangeCase == 10 ? (f << 8) | (e << 7) | (d << 6) | (c << 5) | (b << 4) | (f << 0) : (uint32)-1;
6448     Вызывает check(B != (uint32)-1)
6449     Записывает в dst[endpointNdx] значение (((iseResults[endpointNdx].tq * C + B) ^ A) >> 2) | (A & 0x80)
6452 Иначе
6454   Вызывает check(iseParams.mode == ISEMODE_PLAIN_BIT)
6455   Цикл — for (int endpointNdx = 0; endpointNdx < numEndpoints; endpointNdx++)
6456     Записывает в dst[endpointNdx] значение bitReplicationScale(iseResults[endpointNdx].v, iseParams.numBits, 8)
```

<a id="sym-526973"></a>

## impl::astcdec::bitTransferSigned

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6460 · function

```
void impl::astcdec::bitTransferSigned(int32 & a,int32 & b)
```

AST · строки 6460–6468

```
6462 Обновляет b операцией >>= с 1
6463 Обновляет b операцией |= с a & 0x80
6464 Обновляет a операцией >>= с 1
6465 Обновляет a операцией &= с 0x3f
6466 Если (isBitSet(a, 5))
6467   Обновляет a операцией -= с 0x40
```

<a id="sym-526974"></a>

## impl::astcdec::clampedRGBA

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6470 · function

```
UVec4 impl::astcdec::clampedRGBA(const IVec4 & rgba)
```

AST · строки 6470–6476

```
6472 Возвращает UVec4(FMath::Clamp(rgba[0], 0, 0xff), FMath::Clamp(rgba[1], 0, 0xff), FMath::Clamp(rgba[2], 0, 0xff), FMath::Clamp(rgba[3], 0, 0xff))
```

<a id="sym-526975"></a>

## impl::astcdec::blueContract

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6478 · function

```
IVec4 impl::astcdec::blueContract(int r,int g,int b,int a)
```

AST · строки 6478–6481

```
6480 Возвращает IVec4((r + b) >> 1, (g + b) >> 1, b, a)
```

<a id="sym-526976"></a>

## impl::astcdec::isColorEndpointModeHDR

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6483 · function

```
bool impl::astcdec::isColorEndpointModeHDR(uint32 mode)
```

AST · строки 6483–6491

```
6485 Возвращает mode == 2 || mode == 3 || mode == 7 || mode == 11 || mode == 14 || mode == 15
```

<a id="sym-526977"></a>

## impl::astcdec::decodeHDREndpointMode7

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6493 · function

```
void impl::astcdec::decodeHDREndpointMode7(UVec4 & e0,UVec4 & e1,uint32 v0,uint32 v1,uint32 v2,uint32 v3)
```

AST · строки 6493–6558

```
6495 Объявляет — const uint32 m10 = getBit(v1, 7) | (getBit(v2, 7) << 1);
6496 Объявляет — const uint32 m23 = getBits(v0, 6, 7);
6497 Объявляет — const uint32 majComp = m10 != 3 ? m10 : m23 != 3 ? m23 : 0;
6500 Объявляет — const uint32 mode = m10 != 3 ? m23 : m23 != 3 ? 4 : 5;
6503 Объявляет — int32 red = (int32)getBits(v0, 0, 5);
6504 Объявляет — int32 green = (int32)getBits(v1, 0, 4);
6505 Объявляет — int32 blue = (int32)getBits(v2, 0, 4);
6506 Объявляет — int32 scale = (int32)getBits(v3, 0, 4);
6508 Операция — #define SHOR(DST_VAR, SHIFT, BIT_VAR) (DST_VAR) |= (BIT_VAR) << (SHIFT)
6509 Операция — #define ASSIGN_X_BITS(V0,S0, V1,S1, V2,S2, V3,S3, V4,S4, V5,S5, V6,S6) do { SHOR(V0,S0,x0); SHOR(V1,S1,x1); SHOR(V2,S2,x2); SHOR(V3,S3,x3); SHOR(V4,S4,x4); SHOR(V5,S5,x5); SHOR(V6,S6,x6); } while (false)
6510 Объявляет — const uint32 x0 = getBit(v1, 6);
6511 Объявляет — const uint32 x1 = getBit(v1, 5);
6512 Объявляет — const uint32 x2 = getBit(v2, 6);
6513 Объявляет — const uint32 x3 = getBit(v2, 5);
6514 Объявляет — const uint32 x4 = getBit(v3, 7);
6515 Объявляет — const uint32 x5 = getBit(v3, 6);
6516 Объявляет — const uint32 x6 = getBit(v3, 5);
6517 Объявляет — int32& R = red;
6518 Объявляет — int32& G = green;
6519 Объявляет — int32& B = blue;
6520 Объявляет — int32& S = scale;
6521 Выбор ветви — switch (mode)
6523   Ветка 0
6523     Вызывает ASSIGN_X_BITS(R, 9, R, 8, R, 7, R, 10, R, 6, S, 6, S, 5)
6523     Выходит из ближайшего цикла или switch — break;
6524   Ветка 1
6524     Вызывает ASSIGN_X_BITS(R, 8, G, 5, R, 7, B, 5, R, 6, R, 10, R, 9)
6524     Выходит из ближайшего цикла или switch — break;
6525   Ветка 2
6525     Вызывает ASSIGN_X_BITS(R, 9, R, 8, R, 7, R, 6, S, 7, S, 6, S, 5)
6525     Выходит из ближайшего цикла или switch — break;
6526   Ветка 3
6526     Вызывает ASSIGN_X_BITS(R, 8, G, 5, R, 7, B, 5, R, 6, S, 6, S, 5)
6526     Выходит из ближайшего цикла или switch — break;
6527   Ветка 4
6527     Вызывает ASSIGN_X_BITS(G, 6, G, 5, B, 6, B, 5, R, 6, R, 7, S, 5)
6527     Выходит из ближайшего цикла или switch — break;
6528   Ветка 5
6528     Вызывает ASSIGN_X_BITS(G, 6, G, 5, B, 6, B, 5, R, 6, S, 6, S, 5)
6528     Выходит из ближайшего цикла или switch — break;
6529   Ветка default
6530     Вызывает check(false)
6532 Операция — #undef ASSIGN_X_BITS
6533 Операция — #undef SHOR
6535 Объявляет — static const int shiftAmounts[] = { 1, 1, 2, 3, 4, 5 };
6536 Вызывает check(mode < DE_LENGTH_OF_ARRAY(shiftAmounts))
6537 Обновляет red операцией <<= с shiftAmounts[mode]
6538 Обновляет green операцией <<= с shiftAmounts[mode]
6539 Обновляет blue операцией <<= с shiftAmounts[mode]
6540 Обновляет scale операцией <<= с shiftAmounts[mode]
6541 Если (mode != 5)
6543   Записывает в green значение red - green
6544   Записывает в blue значение red - blue
6546 Если (majComp == 1)
6547   Вызывает Swap(red, green)
6548 Иначе
6548   Если (majComp == 2)
6549     Вызывает Swap(red, blue)
6550 Записывает в e0 значение UVec4(FMath::Clamp(red - scale, 0, 0xfff), FMath::Clamp(green - scale, 0, 0xfff), FMath::Clamp(blue - scale, 0, 0xfff), 0x780)
6554 Записывает в e1 значение UVec4(FMath::Clamp(red, 0, 0xfff), FMath::Clamp(green, 0, 0xfff), FMath::Clamp(blue, 0, 0xfff), 0x780)
```

<a id="sym-526978"></a>

## impl::astcdec::decodeHDREndpointMode11

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6560 · function

```
void impl::astcdec::decodeHDREndpointMode11(UVec4 & e0,UVec4 & e1,uint32 v0,uint32 v1,uint32 v2,uint32 v3,uint32 v4,uint32 v5)
```

AST · строки 6560–6632

```
6562 Объявляет — const uint32 major = (getBit(v5, 7) << 1) | getBit(v4, 7);
6563 Если (major == 3)
6565   Записывает в e0 значение UVec4(v0 << 4, v2 << 4, getBits(v4, 0, 6) << 5, 0x780)
6566   Записывает в e1 значение UVec4(v1 << 4, v3 << 4, getBits(v5, 0, 6) << 5, 0x780)
6568 Иначе
6570   Объявляет — const uint32 mode = (getBit(v3, 7) << 2) | (getBit(v2, 7) << 1) | getBit(v1, 7);
6571   Объявляет — int32 a = (int32)((getBit(v1, 6) << 8) | v0);
6572   Объявляет — int32 c = (int32)(getBits(v1, 0, 5));
6573   Объявляет — int32 b0 = (int32)(getBits(v2, 0, 5));
6574   Объявляет — int32 b1 = (int32)(getBits(v3, 0, 5));
6575   Объявляет — int32 d0 = (int32)(getBits(v4, 0, 4));
6576   Объявляет — int32 d1 = (int32)(getBits(v5, 0, 4));
6578   Операция — #define SHOR(DST_VAR, SHIFT, BIT_VAR) (DST_VAR) |= (BIT_VAR) << (SHIFT)
6579   Операция — #define ASSIGN_X_BITS(V0,S0, V1,S1, V2,S2, V3,S3, V4,S4, V5,S5) do { SHOR(V0,S0,x0); SHOR(V1,S1,x1); SHOR(V2,S2,x2); SHOR(V3,S3,x3); SHOR(V4,S4,x4); SHOR(V5,S5,x5); } while (false)
6580   Объявляет — const uint32 x0 = getBit(v2, 6);
6581   Объявляет — const uint32 x1 = getBit(v3, 6);
6582   Объявляет — const uint32 x2 = getBit(v4, 6);
6583   Объявляет — const uint32 x3 = getBit(v5, 6);
6584   Объявляет — const uint32 x4 = getBit(v4, 5);
6585   Объявляет — const uint32 x5 = getBit(v5, 5);
6586   Выбор ветви — switch (mode)
6588     Ветка 0
6588       Вызывает ASSIGN_X_BITS(b0, 6, b1, 6, d0, 6, d1, 6, d0, 5, d1, 5)
6588       Выходит из ближайшего цикла или switch — break;
6589     Ветка 1
6589       Вызывает ASSIGN_X_BITS(b0, 6, b1, 6, b0, 7, b1, 7, d0, 5, d1, 5)
6589       Выходит из ближайшего цикла или switch — break;
6590     Ветка 2
6590       Вызывает ASSIGN_X_BITS(a, 9, c, 6, d0, 6, d1, 6, d0, 5, d1, 5)
6590       Выходит из ближайшего цикла или switch — break;
6591     Ветка 3
6591       Вызывает ASSIGN_X_BITS(b0, 6, b1, 6, a, 9, c, 6, d0, 5, d1, 5)
6591       Выходит из ближайшего цикла или switch — break;
6592     Ветка 4
6592       Вызывает ASSIGN_X_BITS(b0, 6, b1, 6, b0, 7, b1, 7, a, 9, a, 10)
6592       Выходит из ближайшего цикла или switch — break;
6593     Ветка 5
6593       Вызывает ASSIGN_X_BITS(a, 9, a, 10, c, 7, c, 6, d0, 5, d1, 5)
6593       Выходит из ближайшего цикла или switch — break;
6594     Ветка 6
6594       Вызывает ASSIGN_X_BITS(b0, 6, b1, 6, a, 11, c, 6, a, 9, a, 10)
6594       Выходит из ближайшего цикла или switch — break;
6595     Ветка 7
6595       Вызывает ASSIGN_X_BITS(a, 9, a, 10, a, 11, c, 6, d0, 5, d1, 5)
6595       Выходит из ближайшего цикла или switch — break;
6596     Ветка default
6597       Вызывает check(false)
6599   Операция — #undef ASSIGN_X_BITS
6600   Операция — #undef SHOR
6602   Объявляет — static const int numDBits[] = { 7, 6, 7, 6, 5, 6, 5, 6 };
6603   Вызывает check(mode < DE_LENGTH_OF_ARRAY(numDBits))
6604   Записывает в d0 значение signExtend(d0, numDBits[mode])
6605   Записывает в d1 значение signExtend(d1, numDBits[mode])
6606   Объявляет — const int shiftAmount = (mode >> 1) ^ 3;
6607   Обновляет a операцией <<= с shiftAmount
6608   Обновляет c операцией <<= с shiftAmount
6609   Обновляет b0 операцией <<= с shiftAmount
6610   Обновляет b1 операцией <<= с shiftAmount
6611   Обновляет d0 операцией <<= с shiftAmount
6612   Обновляет d1 операцией <<= с shiftAmount
6613   Записывает в e0 значение UVec4(FMath::Clamp(a - c, 0, 0xfff), FMath::Clamp(a - b0 - c - d0, 0, 0xfff), FMath::Clamp(a - b1 - c - d1, 0, 0xfff), 0x780)
6617   Записывает в e1 значение UVec4(FMath::Clamp(a, 0, 0xfff), FMath::Clamp(a - b0, 0, 0xfff), FMath::Clamp(a - b1, 0, 0xfff), 0x780)
6621   Если (major == 1)
6623     Вызывает Swap(e0[0], e0[1])
6624     Вызывает Swap(e1[0], e1[1])
6626   Иначе
6626     Если (major == 2)
6628       Вызывает Swap(e0[0], e0[2])
6629       Вызывает Swap(e1[0], e1[2])
```

<a id="sym-526979"></a>

## impl::astcdec::decodeHDREndpointMode15

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6634 · function

```
void impl::astcdec::decodeHDREndpointMode15(UVec4 & e0,UVec4 & e1,uint32 v0,uint32 v1,uint32 v2,uint32 v3,uint32 v4,uint32 v5,uint32 v6In,uint32 v7In)
```

AST · строки 6634–6658

```
6636 Вызывает decodeHDREndpointMode11(e0, e1, v0, v1, v2, v3, v4, v5)
6637 Объявляет — const uint32 mode = (getBit(v7In, 7) << 1) | getBit(v6In, 7);
6638 Объявляет — int32 v6 = (int32)getBits(v6In, 0, 6);
6639 Объявляет — int32 v7 = (int32)getBits(v7In, 0, 6);
6640 Если (mode == 3)
6642   Записывает в e0[3] значение v6 << 5
6643   Записывает в e1[3] значение v7 << 5
6645 Иначе
6647   Обновляет v6 операцией |= с (v7 << (mode + 1)) & 0x780
6648   Обновляет v7 операцией &= с (0x3f >> mode)
6649   Обновляет v7 операцией ^= с 0x20 >> mode
6650   Обновляет v7 операцией -= с 0x20 >> mode
6651   Обновляет v6 операцией <<= с 4 - mode
6652   Обновляет v7 операцией <<= с 4 - mode
6653   Обновляет v7 операцией += с v6
6654   Записывает в v7 значение FMath::Clamp(v7, 0, 0xfff)
6655   Записывает в e0[3] значение v6
6656   Записывает в e1[3] значение v7
```

<a id="sym-526980"></a>

## impl::astcdec::decodeColorEndpoints

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6660 · function

```
void impl::astcdec::decodeColorEndpoints(ColorEndpointPair * dst,const uint32 * unquantizedEndpoints,const uint32 * endpointModes,int numPartitions)
```

AST · строки 6660–6820

```
6662 Объявляет — int unquantizedNdx = 0;
6663 Цикл — for (int partitionNdx = 0; partitionNdx < numPartitions; partitionNdx++)
6665   Объявляет — const uint32 endpointMode = endpointModes[partitionNdx];
6666   Объявляет — const uint32* v = &unquantizedEndpoints[unquantizedNdx];
6667   Объявляет — UVec4& e0 = dst[partitionNdx].e0;
6668   Объявляет — UVec4& e1 = dst[partitionNdx].e1;
6669   Обновляет unquantizedNdx операцией += с computeNumColorEndpointValues(endpointMode)
6670   Выбор ветви — switch (endpointMode)
6672     Ветка 0
6673       Записывает в e0 значение UVec4(v[0], v[0], v[0], 0xff)
6674       Записывает в e1 значение UVec4(v[1], v[1], v[1], 0xff)
6675       Выходит из ближайшего цикла или switch — break;
6676     Ветка 1
6678       Объявляет — const uint32 L0 = (v[0] >> 2) | (getBits(v[1], 6, 7) << 6);
6679       Объявляет — const uint32 L1 = FMath::Min(0xffu, L0 + getBits(v[1], 0, 5));
6680       Записывает в e0 значение UVec4(L0, L0, L0, 0xff)
6681       Записывает в e1 значение UVec4(L1, L1, L1, 0xff)
6682       Выходит из ближайшего цикла или switch — break;
6684     Ветка 2
6686       Объявляет — const uint32 v1Gr = v[1] >= v[0];
6687       Объявляет — const uint32 y0 = v1Gr ? v[0] << 4 : (v[1] << 4) + 8;
6688       Объявляет — const uint32 y1 = v1Gr ? v[1] << 4 : (v[0] << 4) - 8;
6689       Записывает в e0 значение UVec4(y0, y0, y0, 0x780)
6690       Записывает в e1 значение UVec4(y1, y1, y1, 0x780)
6691       Выходит из ближайшего цикла или switch — break;
6693     Ветка 3
6695       Объявляет — const bool m = isBitSet(v[0], 7);
6696       Объявляет — const uint32 y0 = m ? (getBits(v[1], 5, 7) << 9) | (getBits(v[0], 0, 6) << 2) : (getBits(v[1], 4, 7) << 8) | (getBits(v[0], 0, 6) << 1);
6698       Объявляет — const uint32 d = m ? getBits(v[1], 0, 4) << 2 : getBits(v[1], 0, 3) << 1;
6700       Объявляет — const uint32 y1 = FMath::Min(0xfffu, y0 + d);
6701       Записывает в e0 значение UVec4(y0, y0, y0, 0x780)
6702       Записывает в e1 значение UVec4(y1, y1, y1, 0x780)
6703       Выходит из ближайшего цикла или switch — break;
6705     Ветка 4
6706       Записывает в e0 значение UVec4(v[0], v[0], v[0], v[2])
6707       Записывает в e1 значение UVec4(v[1], v[1], v[1], v[3])
6708       Выходит из ближайшего цикла или switch — break;
6709     Ветка 5
6711       Объявляет — int32 v0 = (int32)v[0];
6712       Объявляет — int32 v1 = (int32)v[1];
6713       Объявляет — int32 v2 = (int32)v[2];
6714       Объявляет — int32 v3 = (int32)v[3];
6715       Вызывает bitTransferSigned(v1, v0)
6716       Вызывает bitTransferSigned(v3, v2)
6717       Записывает в e0 значение clampedRGBA(IVec4(v0, v0, v0, v2))
6718       Записывает в e1 значение clampedRGBA(IVec4(v0 + v1, v0 + v1, v0 + v1, v2 + v3))
6719       Выходит из ближайшего цикла или switch — break;
6721     Ветка 6
6722       Записывает в e0 значение UVec4((v[0] * v[3]) >> 8, (v[1] * v[3]) >> 8, (v[2] * v[3]) >> 8, 0xff)
6723       Записывает в e1 значение UVec4(v[0], v[1], v[2], 0xff)
6724       Выходит из ближайшего цикла или switch — break;
6725     Ветка 7
6726       Вызывает decodeHDREndpointMode7(e0, e1, v[0], v[1], v[2], v[3])
6727       Выходит из ближайшего цикла или switch — break;
6728     Ветка 8
6729       Если (v[1] + v[3] + v[5] >= v[0] + v[2] + v[4])
6731         Записывает в e0 значение UVec4(v[0], v[2], v[4], 0xff)
6732         Записывает в e1 значение UVec4(v[1], v[3], v[5], 0xff)
6734       Иначе
6736         Записывает в e0 значение asUint(blueContract(v[1], v[3], v[5], 0xff))
6737         Записывает в e1 значение asUint(blueContract(v[0], v[2], v[4], 0xff))
6739       Выходит из ближайшего цикла или switch — break;
6740     Ветка 9
6742       Объявляет — int32 v0 = (int32)v[0];
6743       Объявляет — int32 v1 = (int32)v[1];
6744       Объявляет — int32 v2 = (int32)v[2];
6745       Объявляет — int32 v3 = (int32)v[3];
6746       Объявляет — int32 v4 = (int32)v[4];
6747       Объявляет — int32 v5 = (int32)v[5];
6748       Вызывает bitTransferSigned(v1, v0)
6749       Вызывает bitTransferSigned(v3, v2)
6750       Вызывает bitTransferSigned(v5, v4)
6751       Если (v1 + v3 + v5 >= 0)
6753         Записывает в e0 значение clampedRGBA(IVec4(v0, v2, v4, 0xff))
6754         Записывает в e1 значение clampedRGBA(IVec4(v0 + v1, v2 + v3, v4 + v5, 0xff))
6756       Иначе
6758         Записывает в e0 значение clampedRGBA(blueContract(v0 + v1, v2 + v3, v4 + v5, 0xff))
6759         Записывает в e1 значение clampedRGBA(blueContract(v0, v2, v4, 0xff))
6761       Выходит из ближайшего цикла или switch — break;
6763     Ветка 10
6764       Записывает в e0 значение UVec4((v[0] * v[3]) >> 8, (v[1] * v[3]) >> 8, (v[2] * v[3]) >> 8, v[4])
6765       Записывает в e1 значение UVec4(v[0], v[1], v[2], v[5])
6766       Выходит из ближайшего цикла или switch — break;
6767     Ветка 11
6768       Вызывает decodeHDREndpointMode11(e0, e1, v[0], v[1], v[2], v[3], v[4], v[5])
6769       Выходит из ближайшего цикла или switch — break;
6770     Ветка 12
6771       Если (v[1] + v[3] + v[5] >= v[0] + v[2] + v[4])
6773         Записывает в e0 значение UVec4(v[0], v[2], v[4], v[6])
6774         Записывает в e1 значение UVec4(v[1], v[3], v[5], v[7])
6776       Иначе
6778         Записывает в e0 значение clampedRGBA(blueContract(v[1], v[3], v[5], v[7]))
6779         Записывает в e1 значение clampedRGBA(blueContract(v[0], v[2], v[4], v[6]))
6781       Выходит из ближайшего цикла или switch — break;
6782     Ветка 13
6784       Объявляет — int32 v0 = (int32)v[0];
6785       Объявляет — int32 v1 = (int32)v[1];
6786       Объявляет — int32 v2 = (int32)v[2];
6787       Объявляет — int32 v3 = (int32)v[3];
6788       Объявляет — int32 v4 = (int32)v[4];
6789       Объявляет — int32 v5 = (int32)v[5];
6790       Объявляет — int32 v6 = (int32)v[6];
6791       Объявляет — int32 v7 = (int32)v[7];
6792       Вызывает bitTransferSigned(v1, v0)
6793       Вызывает bitTransferSigned(v3, v2)
6794       Вызывает bitTransferSigned(v5, v4)
6795       Вызывает bitTransferSigned(v7, v6)
6796       Если (v1 + v3 + v5 >= 0)
6798         Записывает в e0 значение clampedRGBA(IVec4(v0, v2, v4, v6))
6799         Записывает в e1 значение clampedRGBA(IVec4(v0 + v1, v2 + v3, v4 + v5, v6 + v7))
6801       Иначе
6803         Записывает в e0 значение clampedRGBA(blueContract(v0 + v1, v2 + v3, v4 + v5, v6 + v7))
6804         Записывает в e1 значение clampedRGBA(blueContract(v0, v2, v4, v6))
6806       Выходит из ближайшего цикла или switch — break;
6808     Ветка 14
6809       Вызывает decodeHDREndpointMode11(e0, e1, v[0], v[1], v[2], v[3], v[4], v[5])
6810       Записывает в e0[3] значение v[6]
6811       Записывает в e1[3] значение v[7]
6812       Выходит из ближайшего цикла или switch — break;
6813     Ветка 15
6814       Вызывает decodeHDREndpointMode15(e0, e1, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
6815       Выходит из ближайшего цикла или switch — break;
6816     Ветка default
6817       Вызывает check(false)
```

<a id="sym-526981"></a>

## impl::astcdec::computeColorEndpoints

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6822 · function

```
void impl::astcdec::computeColorEndpoints(ColorEndpointPair * dst,const Block128 & blockData,const uint32 * endpointModes,int numPartitions,int numColorEndpointValues,const ISEParams & iseParams,int numBitsAvailable)
```

AST · строки 6822–6835

```
6824 Объявляет — const int colorEndpointDataStart = numPartitions == 1 ? 17 : 29;
6825 Объявляет — ISEDecodedResult colorEndpointData[18];
6827 Объявляет — BitAccessStream<true> dataStream(blockData, colorEndpointDataStart, numBitsAvailable);
6828 Вызывает decodeISE(&colorEndpointData[0], numColorEndpointValues, dataStream, iseParams)
6831 Объявляет — uint32 unquantizedEndpoints[18];
6832 Вызывает unquantizeColorEndpoints(&unquantizedEndpoints[0], &colorEndpointData[0], numColorEndpointValues, iseParams)
6833 Вызывает decodeColorEndpoints(dst, &unquantizedEndpoints[0], &endpointModes[0], numPartitions)
```

<a id="sym-526982"></a>

## impl::astcdec::unquantizeWeights

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6837 · function

```
void impl::astcdec::unquantizeWeights(uint32 dst[64],const ISEDecodedResult * weightGrid,const ASTCBlockMode & blockMode)
```

AST · строки 6837–6887

```
6839 Объявляет — const int numWeights = computeNumWeights(blockMode);
6840 Объявляет — const ISEParams& iseParams = blockMode.weightISEParams;
6841 Если (iseParams.mode == ISEMODE_TRIT || iseParams.mode == ISEMODE_QUINT)
6843   Объявляет — const int rangeCase = iseParams.numBits * 2 + (iseParams.mode == ISEMODE_QUINT ? 1 : 0);
6844   Если (rangeCase == 0 || rangeCase == 1)
6846     Объявляет — static const uint32 map0[3] = { 0, 32, 63 };
6847     Объявляет — static const uint32 map1[5] = { 0, 16, 32, 47, 63 };
6848     Объявляет — const uint32* const map = rangeCase == 0 ? &map0[0] : &map1[0];
6849     Цикл — for (int i = 0; i < numWeights; i++)
6851       Вызывает check(weightGrid[i].v < (rangeCase == 0 ? 3u : 5u))
6852       Записывает в dst[i] значение map[weightGrid[i].v]
6855   Иначе
6857     Вызывает check(rangeCase <= 6)
6858     Объявляет — static const uint32 Ca[5] = { 50, 28, 23, 13, 11 };
6859     Объявляет — const uint32 C = Ca[rangeCase - 2];
6860     Цикл — for (int weightNdx = 0; weightNdx < numWeights; weightNdx++)
6862       Объявляет — const uint32 a = getBit(weightGrid[weightNdx].m, 0);
6863       Объявляет — const uint32 b = getBit(weightGrid[weightNdx].m, 1);
6864       Объявляет — const uint32 c = getBit(weightGrid[weightNdx].m, 2);
6865       Объявляет — const uint32 A = a == 0 ? 0 : (1 << 7) - 1;
6866       Объявляет — const uint32 B = rangeCase == 2 ? 0 : rangeCase == 3 ? 0 : rangeCase == 4 ? (b << 6) | (b << 2) | (b << 0) : rangeCase == 5 ? (b << 6) | (b << 1) : rangeCase == 6 ? (c << 6) | (b << 5) | (c << 1) | (b << 0) : (uint32)-1;
6872       Записывает в dst[weightNdx] значение (((weightGrid[weightNdx].tq * C + B) ^ A) >> 2) | (A & 0x20)
6876 Иначе
6878   Вызывает check(iseParams.mode == ISEMODE_PLAIN_BIT)
6879   Цикл — for (int weightNdx = 0; weightNdx < numWeights; weightNdx++)
6880     Записывает в dst[weightNdx] значение bitReplicationScale(weightGrid[weightNdx].v, iseParams.numBits, 6)
6882 Цикл — for (int weightNdx = 0; weightNdx < numWeights; weightNdx++)
6883   Обновляет dst[weightNdx] операцией += с dst[weightNdx] > 32 ? 1 : 0
6885 Цикл — for (int weightNdx = numWeights; weightNdx < 64; weightNdx++)
6886   Записывает в dst[weightNdx] значение ~0u
```

<a id="sym-526983"></a>

## impl::astcdec::interpolateWeights

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6889 · function

```
void impl::astcdec::interpolateWeights(TexelWeightPair * dst,const uint32 (& unquantizedWeights)[64],int blockWidth,int blockHeight,const ASTCBlockMode & blockMode)
```

AST · строки 6889–6929

```
6891 Объявляет — const int numWeightsPerTexel = blockMode.isDualPlane ? 2 : 1;
6892 Объявляет — const uint32 scaleX = (1024 + blockWidth / 2) / (blockWidth - 1);
6893 Объявляет — const uint32 scaleY = (1024 + blockHeight / 2) / (blockHeight - 1);
6894 Вызывает miro_check(blockMode.weightGridWidth * blockMode.weightGridHeight * numWeightsPerTexel <= DE_LENGTH_OF_ARRAY(unquantizedWeights))
6895 Цикл — for (int texelY = 0; texelY < blockHeight; texelY++)
6897   Цикл — for (int texelX = 0; texelX < blockWidth; texelX++)
6899     Объявляет — const uint32 gX = (scaleX * texelX * (blockMode.weightGridWidth - 1) + 32) >> 6;
6900     Объявляет — const uint32 gY = (scaleY * texelY * (blockMode.weightGridHeight - 1) + 32) >> 6;
6901     Объявляет — const uint32 jX = gX >> 4;
6902     Объявляет — const uint32 jY = gY >> 4;
6903     Объявляет — const uint32 fX = gX & 0xf;
6904     Объявляет — const uint32 fY = gY & 0xf;
6905     Объявляет — const uint32 w11 = (fX * fY + 8) >> 4;
6906     Объявляет — const uint32 w10 = fY - w11;
6907     Объявляет — const uint32 w01 = fX - w11;
6908     Объявляет — const uint32 w00 = 16 - fX - fY + w11;
6909     Объявляет — const uint32 i00 = jY * blockMode.weightGridWidth + jX;
6910     Объявляет — const uint32 i01 = i00 + 1;
6911     Объявляет — const uint32 i10 = i00 + blockMode.weightGridWidth;
6912     Объявляет — const uint32 i11 = i00 + blockMode.weightGridWidth + 1;
6914     Вызывает miro_check(deInBounds32(i00, 0, blockMode.weightGridWidth * blockMode.weightGridHeight) || w00 == 0)
6915     Вызывает miro_check(deInBounds32(i01, 0, blockMode.weightGridWidth * blockMode.weightGridHeight) || w01 == 0)
6916     Вызывает miro_check(deInBounds32(i10, 0, blockMode.weightGridWidth * blockMode.weightGridHeight) || w10 == 0)
6917     Вызывает miro_check(deInBounds32(i11, 0, blockMode.weightGridWidth * blockMode.weightGridHeight) || w11 == 0)
6918     Цикл — for (int texelWeightNdx = 0; texelWeightNdx < numWeightsPerTexel; texelWeightNdx++)
6921       Объявляет — const uint32 p00 = unquantizedWeights[(i00 * numWeightsPerTexel + texelWeightNdx) & 0x3f];
6922       Объявляет — const uint32 p01 = unquantizedWeights[(i01 * numWeightsPerTexel + texelWeightNdx) & 0x3f];
6923       Объявляет — const uint32 p10 = unquantizedWeights[(i10 * numWeightsPerTexel + texelWeightNdx) & 0x3f];
6924       Объявляет — const uint32 p11 = unquantizedWeights[(i11 * numWeightsPerTexel + texelWeightNdx) & 0x3f];
6925       Записывает в dst[texelY * blockWidth + texelX].w[texelWeightNdx] значение (p00 * w00 + p01 * w01 + p10 * w10 + p11 * w11 + 8) >> 4
```

<a id="sym-526984"></a>

## impl::astcdec::computeTexelWeights

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6931 · function

```
void impl::astcdec::computeTexelWeights(TexelWeightPair * dst,const Block128 & blockData,int blockWidth,int blockHeight,const ASTCBlockMode & blockMode)
```

AST · строки 6931–6943

```
6933 Объявляет — ISEDecodedResult weightGrid[64];
6935 Объявляет — BitAccessStream<false> dataStream(blockData, 127, computeNumRequiredBits(blockMode.weightISEParams, computeNumWeights(blockMode)));
6936 Вызывает decodeISE(&weightGrid[0], computeNumWeights(blockMode), dataStream, blockMode.weightISEParams)
6939 Объявляет — uint32 unquantizedWeights[64];
6940 Вызывает unquantizeWeights(&unquantizedWeights[0], &weightGrid[0], blockMode)
6941 Вызывает interpolateWeights(dst, unquantizedWeights, blockWidth, blockHeight, blockMode)
```

<a id="sym-526985"></a>

## impl::astcdec::hash52

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6945 · function

```
uint32 impl::astcdec::hash52(uint32 v)
```

AST · строки 6945–6952

```
6947 Объявляет — uint32 p = v;
6948 Обновляет p операцией ^= с p >> 15
6948 Обновляет p операцией -= с p << 17
6948 Обновляет p операцией += с p << 7
6948 Обновляет p операцией += с p << 4
6949 Обновляет p операцией ^= с p >> 5
6949 Обновляет p операцией += с p << 16
6949 Обновляет p операцией ^= с p >> 7
6949 Обновляет p операцией ^= с p >> 3
6950 Обновляет p операцией ^= с p << 6
6950 Обновляет p операцией ^= с p >> 17
6951 Возвращает p
```

<a id="sym-526986"></a>

## impl::astcdec::computeTexelPartition

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 6954 · function

```
int impl::astcdec::computeTexelPartition(uint32 seedIn,uint32 xIn,uint32 yIn,uint32 zIn,int numPartitions,bool smallBlock)
```

AST · строки 6954–7011

```
6956 Вызывает check(zIn == 0)
6957 Объявляет — const uint32 x = smallBlock ? xIn << 1 : xIn;
6958 Объявляет — const uint32 y = smallBlock ? yIn << 1 : yIn;
6959 Объявляет — const uint32 z = smallBlock ? zIn << 1 : zIn;
6960 Объявляет — const uint32 seed = seedIn + 1024 * (numPartitions - 1);
6961 Объявляет — const uint32 rnum = hash52(seed);
6962 Объявляет — uint8 seed1 = (uint8)(rnum & 0xf);
6963 Объявляет — uint8 seed2 = (uint8)((rnum >> 4) & 0xf);
6964 Объявляет — uint8 seed3 = (uint8)((rnum >> 8) & 0xf);
6965 Объявляет — uint8 seed4 = (uint8)((rnum >> 12) & 0xf);
6966 Объявляет — uint8 seed5 = (uint8)((rnum >> 16) & 0xf);
6967 Объявляет — uint8 seed6 = (uint8)((rnum >> 20) & 0xf);
6968 Объявляет — uint8 seed7 = (uint8)((rnum >> 24) & 0xf);
6969 Объявляет — uint8 seed8 = (uint8)((rnum >> 28) & 0xf);
6970 Объявляет — uint8 seed9 = (uint8)((rnum >> 18) & 0xf);
6971 Объявляет — uint8 seed10 = (uint8)((rnum >> 22) & 0xf);
6972 Объявляет — uint8 seed11 = (uint8)((rnum >> 26) & 0xf);
6973 Объявляет — uint8 seed12 = (uint8)(((rnum >> 30) | (rnum << 2)) & 0xf);
6974 Записывает в seed1 значение (uint8)(seed1 * seed1)
6975 Записывает в seed2 значение (uint8)(seed2 * seed2)
6976 Записывает в seed3 значение (uint8)(seed3 * seed3)
6977 Записывает в seed4 значение (uint8)(seed4 * seed4)
6978 Записывает в seed5 значение (uint8)(seed5 * seed5)
6979 Записывает в seed6 значение (uint8)(seed6 * seed6)
6980 Записывает в seed7 значение (uint8)(seed7 * seed7)
6981 Записывает в seed8 значение (uint8)(seed8 * seed8)
6982 Записывает в seed9 значение (uint8)(seed9 * seed9)
6983 Записывает в seed10 значение (uint8)(seed10 * seed10)
6984 Записывает в seed11 значение (uint8)(seed11 * seed11)
6985 Записывает в seed12 значение (uint8)(seed12 * seed12)
6986 Объявляет — const int shA = (seed & 2) != 0 ? 4 : 5;
6987 Объявляет — const int shB = numPartitions == 3 ? 6 : 5;
6988 Объявляет — const int sh1 = (seed & 1) != 0 ? shA : shB;
6989 Объявляет — const int sh2 = (seed & 1) != 0 ? shB : shA;
6990 Объявляет — const int sh3 = (seed & 0x10) != 0 ? sh1 : sh2;
6991 Записывает в seed1 значение (uint8)(seed1 >> sh1)
6992 Записывает в seed2 значение (uint8)(seed2 >> sh2)
6993 Записывает в seed3 значение (uint8)(seed3 >> sh1)
6994 Записывает в seed4 значение (uint8)(seed4 >> sh2)
6995 Записывает в seed5 значение (uint8)(seed5 >> sh1)
6996 Записывает в seed6 значение (uint8)(seed6 >> sh2)
6997 Записывает в seed7 значение (uint8)(seed7 >> sh1)
6998 Записывает в seed8 значение (uint8)(seed8 >> sh2)
6999 Записывает в seed9 значение (uint8)(seed9 >> sh3)
7000 Записывает в seed10 значение (uint8)(seed10 >> sh3)
7001 Записывает в seed11 значение (uint8)(seed11 >> sh3)
7002 Записывает в seed12 значение (uint8)(seed12 >> sh3)
7003 Объявляет — const int a = 0x3f & (seed1 * x + seed2 * y + seed11 * z + (rnum >> 14));
7004 Объявляет — const int b = 0x3f & (seed3 * x + seed4 * y + seed12 * z + (rnum >> 10));
7005 Объявляет — const int c = numPartitions >= 3 ? 0x3f & (seed5 * x + seed6 * y + seed9 * z + (rnum >> 6)) : 0;
7006 Объявляет — const int d = numPartitions >= 4 ? 0x3f & (seed7 * x + seed8 * y + seed10 * z + (rnum >> 2)) : 0;
7007 Возвращает a >= b && a >= c && a >= d ? 0 : b >= c && b >= d ? 1 : c >= d ? 2 : 3
```

<a id="sym-526987"></a>

## impl::astcdec::setTexelColorsSRGB

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7014 · function

```
DecompressResult impl::astcdec::setTexelColorsSRGB(void * dst,ColorEndpointPair * colorEndpoints,TexelWeightPair * texelWeights,int ccs,uint32 partitionIndexSeed,int numPartitions,const uint32 * colorEndpointModes)
```

AST · строки 7014–7049

```
7016 Объявляет — const bool smallBlock = BlockSize * BlockSize < 31;
7017 Объявляет — DecompressResult result = DECOMPRESS_RESULT_VALID_BLOCK;
7018 Объявляет — bool isHDREndpoint[4] = { false,false,false,false };
7019 Цикл — for (int i = 0; i < numPartitions; i++)
7021   Записывает в isHDREndpoint[i] значение isColorEndpointModeHDR(colorEndpointModes[i])
7024   Если (isHDREndpoint[i])
7025     Возвращает DECOMPRESS_RESULT_ERROR
7028 Цикл — for (int texelY = 0; texelY < BlockSize; texelY++)
7029   Цикл — for (int texelX = 0; texelX < BlockSize; texelX++)
7031     Объявляет — const int texelNdx = texelY * BlockSize + texelX;
7032     Объявляет — int colorEndpointNdx = numPartitions == 1 ? 0 : computeTexelPartition(partitionIndexSeed, texelX, texelY, 0, numPartitions, smallBlock);
7033     Вызывает check(colorEndpointNdx < numPartitions)
7034     Записывает в colorEndpointNdx значение FMath::Clamp<int>(colorEndpointNdx, 0, FMath::Min(3, numPartitions))
7035     Объявляет — const UVec4& e0 = colorEndpoints[colorEndpointNdx].e0;
7036     Объявляет — const UVec4& e1 = colorEndpoints[colorEndpointNdx].e1;
7037     Объявляет — const TexelWeightPair& weight = texelWeights[texelNdx];
7039     Цикл — for (int channelNdx = 0; channelNdx < 4; channelNdx++)
7041       Объявляет — const uint32 c0 = (e0[channelNdx] << 8) | 0x80;
7042       Объявляет — const uint32 c1 = (e1[channelNdx] << 8) | 0x80;
7043       Объявляет — const uint32 w = weight.w[ccs == channelNdx ? 1 : 0];
7044       Объявляет — const uint32 c = (c0 * (64 - w) + c1 * w + 32) / 64;
7045       Записывает в ((uint8*)dst)[texelNdx * 4 + channelNdx] значение (uint8)((c & 0xff00) >> 8)
7048 Возвращает result
```

<a id="sym-526988"></a>

## impl::astcdec::decompressBlockSRGB

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7052 · function

```
void impl::astcdec::decompressBlockSRGB(void * dst,const Block128 & blockData)
```

AST · строки 7052–7118

```
7054 Объявляет — bool isLDR = true;
7055 Объявляет — bool isSRGB = true;
7058 Объявляет — const ASTCBlockMode blockMode = getASTCBlockMode(blockData.getBits(0, 10));
7061 Если (blockMode.isError)
7063   Вызывает setASTCErrorColorBlock(dst, BlockSize, BlockSize, isSRGB)
7064   Завершает вызов без значения
7067 Если (blockMode.isVoidExtent)
7069   Возвращает decodeVoidExtentBlockSRGB<BlockSize>(dst, blockData)
7073 Объявляет — const int numWeights = computeNumWeights(blockMode);
7074 Объявляет — const int numWeightDataBits = computeNumRequiredBits(blockMode.weightISEParams, numWeights);
7075 Объявляет — const int numPartitions = (int)blockData.getBits(11, 12) + 1;
7077 Если (numWeights > 64 || numWeightDataBits > 96 || numWeightDataBits < 24 || blockMode.weightGridWidth > BlockSize || blockMode.weightGridHeight > BlockSize || (numPartitions == 4 && blockMode.isDualPlane))
7084   Вызывает setASTCErrorColorBlock(dst, BlockSize, BlockSize, isSRGB)
7085   Завершает вызов без значения
7088 Объявляет — const bool isSingleUniqueCem = numPartitions == 1 || blockData.getBits(23, 24) == 0;
7089 Объявляет — const int numConfigDataBits = (numPartitions == 1 ? 17 : isSingleUniqueCem ? 29 : 25 + 3 * numPartitions) + (blockMode.isDualPlane ? 2 : 0);
7091 Объявляет — const int numBitsForColorEndpoints = 128 - numWeightDataBits - numConfigDataBits;
7092 Объявляет — const int extraCemBitsStart = 127 - numWeightDataBits - (isSingleUniqueCem ? -1 : numPartitions == 4 ? 7 : numPartitions == 3 ? 4 : numPartitions == 2 ? 1 : 0);
7098 Объявляет — uint32 colorEndpointModes[4];
7099 Вызывает decodeColorEndpointModes(&colorEndpointModes[0], blockData, numPartitions, extraCemBitsStart)
7100 Объявляет — const int numColorEndpointValues = computeNumColorEndpointValues(colorEndpointModes, numPartitions);
7102 Если (numColorEndpointValues > 18 || numBitsForColorEndpoints < (int)deDivRoundUp32(13 * numColorEndpointValues, 5))
7104   Вызывает setASTCErrorColorBlock(dst, BlockSize, BlockSize, isSRGB)
7105   Завершает вызов без значения
7108 Объявляет — ColorEndpointPair colorEndpoints[4];
7109 Вызывает computeColorEndpoints(&colorEndpoints[0], blockData, &colorEndpointModes[0], numPartitions, numColorEndpointValues, computeMaximumRangeISEParams(numBitsForColorEndpoints, numColorEndpointValues), numBitsForColorEndpoints)
7112 Объявляет — TexelWeightPair texelWeights[MAX_BLOCK_WIDTH * MAX_BLOCK_HEIGHT];
7113 Вызывает computeTexelWeights(&texelWeights[0], blockData, BlockSize, BlockSize, blockMode)
7115 Объявляет — const int ccs = blockMode.isDualPlane ? (int)blockData.getBits(extraCemBitsStart - 2, extraCemBitsStart - 1) : -1;
7116 Объявляет — const uint32 partitionIndexSeed = numPartitions > 1 ? blockData.getBits(13, 22) : (uint32)-1;
7117 Вызывает setTexelColorsSRGB<BlockSize>(dst, &colorEndpoints[0], &texelWeights[0], ccs, partitionIndexSeed, numPartitions, &colorEndpointModes[0])
```

<a id="sym-526989"></a>

## impl::astcdec::LogBlock

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7123 · function

```
void impl::astcdec::LogBlock(const Block128 & blockData)
```

AST · строки 7123–7267

```
7126 Объявляет — uint32 BlockMode = blockData.getBits(0, 10);
7127 Объявляет — const ASTCBlockMode blockMode = getASTCBlockMode(BlockMode);
7129 Операция — #define MODE_TO_BINARY(byte) \ ((byte) & 0x400 ? L'1' : L'0'), \ ((byte) & 0x200 ? L'1' : L'0'), \ ((byte) & 0x100 ? L'1' : L'0'), \ ((byte) & 0x080 ? L'1' : L'0'), \ ((byte) & 0x040 ? L'1' : L'0'), \ ((byte) & 0x020 ? L'1' : L'0'), \ ((byte) & 0x010 ? L'1' : L'0'), \ ((byte) & 0x008 ? L'1' : L'0'), \ ((byte) & 0x004 ? L'1' : L'0'), \ ((byte) & 0x002 ? L'1' : L'0'), \ ((byte) & 0x001 ? L'1' : L'0')
7142 Вызывает UE_LOGF(LogMutableCore, Log, "block_mode : %c%c %c%c%c%c %c%c%c%c%c", MODE_TO_BINARY(BlockMode))
7146 Если (blockMode.isError)
7148   Вызывает miro_check(false)
7151 Если (blockMode.isVoidExtent)
7153   Завершает вызов без значения
7157 Объявляет — const int numWeights = computeNumWeights(blockMode);
7158 Объявляет — const int numWeightDataBits = computeNumRequiredBits(blockMode.weightISEParams, numWeights);
7159 Объявляет — const int numPartitions = (int)blockData.getBits(11, 12) + 1;
7161 Вызывает UE_LOGF(LogMutableCore, Log, "weight_grid : %d x %d", blockMode.weightGridWidth, blockMode.weightGridHeight)
7162 Вызывает UE_LOGF(LogMutableCore, Log, "num_weights : %d", numWeights)
7163 Вызывает UE_LOGF(LogMutableCore, Log, "num_weights_data_bits : %d", numWeightDataBits)
7164 Вызывает UE_LOGF(LogMutableCore, Log, "num_partitions : %d", numPartitions)
7165 Вызывает UE_LOGF(LogMutableCore, Log, "dual_plane : %d", blockMode.isDualPlane)
7168 Если (numWeights > 64 || numWeightDataBits > 96 || numWeightDataBits < 24 || blockMode.weightGridWidth > BlockSize || blockMode.weightGridHeight > BlockSize || (numPartitions == 4 && blockMode.isDualPlane))
7175   Вызывает miro_check(false)
7179 Объявляет — const bool isSingleUniqueCem = numPartitions == 1 || blockData.getBits(23, 24) == 0;
7180 Объявляет — const int numConfigDataBits = (numPartitions == 1 ? 17 : isSingleUniqueCem ? 29 : 25 + 3 * numPartitions) + (blockMode.isDualPlane ? 2 : 0);
7182 Объявляет — const int numBitsForColorEndpoints = 128 - numWeightDataBits - numConfigDataBits;
7183 Объявляет — const int extraCemBitsStart = 127 - numWeightDataBits - (isSingleUniqueCem ? -1 : numPartitions == 4 ? 7 : numPartitions == 3 ? 4 : numPartitions == 2 ? 1 : 0);
7190 Объявляет — uint32 colorEndpointModes[4];
7191 Вызывает decodeColorEndpointModes(&colorEndpointModes[0], blockData, numPartitions, extraCemBitsStart)
7192 Объявляет — const int numColorEndpointValues = computeNumColorEndpointValues(colorEndpointModes, numPartitions);
7194 Вызывает UE_LOGF(LogMutableCore, Log, "num_endpoint_data_bits : %d", numBitsForColorEndpoints)
7195 Вызывает UE_LOGF(LogMutableCore, Log, "endpoint_mode : %d", colorEndpointModes[0])
7196 Вызывает UE_LOGF(LogMutableCore, Log, "num_endpoint_values : %d", numColorEndpointValues)
7199 Если (numColorEndpointValues > 18 || numBitsForColorEndpoints < (int)deDivRoundUp32(13 * numColorEndpointValues, 5))
7201   Вызывает miro_check(false)
7204 Объявляет — ColorEndpointPair colorEndpoints[4];
7205 Вызывает computeColorEndpoints(&colorEndpoints[0], blockData, &colorEndpointModes[0], numPartitions, numColorEndpointValues, computeMaximumRangeISEParams(numBitsForColorEndpoints, numColorEndpointValues), numBitsForColorEndpoints)
7208 Вызывает UE_LOGF(LogMutableCore, Log, "endpoints : ( %3d, %3d, %3d, %3d ), ( %3d, %3d, %3d, %3d )", colorEndpoints[0].e0[0], colorEndpoints[0].e0[1], colorEndpoints[0].e0[2], colorEndpoints[0].e0[3], colorEndpoints[0].e1[0], colorEndpoints[0].e1[1], colorEndpoints[0].e1[2], colorEndpoints[0].e1[3])
7213 Объявляет — TexelWeightPair texelWeights[MAX_BLOCK_WIDTH * MAX_BLOCK_HEIGHT];
7216 Объявляет — ISEDecodedResult weightGrid[64];
7218 Объявляет — BitAccessStream<false> dataStream(blockData, 127, numWeightDataBits);
7219 Вызывает decodeISE(&weightGrid[0], computeNumWeights(blockMode), dataStream, blockMode.weightISEParams)
7221 Объявляет — uint32 unquantizedWeights[64];
7223 Вызывает unquantizeWeights(&unquantizedWeights[0], &weightGrid[0], blockMode)
7224 Вызывает interpolateWeights(&texelWeights[0], unquantizedWeights, BlockSize, BlockSize, blockMode)
7227 Объявляет — int i = 0;
7233 Записывает в i значение 0
7234 Цикл — for (int32 Row = 0; Row < blockMode.weightGridHeight; ++Row)
7236   Вызывает UE_LOGF(LogMutableCore, Log, "texel weights : %3d %3d %3d %3d %3d %3d %3d", unquantizedWeights[i++], unquantizedWeights[i++], unquantizedWeights[i++], unquantizedWeights[i++], unquantizedWeights[i++], unquantizedWeights[i++], unquantizedWeights[i++])
7240 Объявляет — const int ccs = blockMode.isDualPlane ? (int)blockData.getBits(extraCemBitsStart - 2, extraCemBitsStart - 1) : -1;
7241 Объявляет — const uint32 partitionIndexSeed = numPartitions > 1 ? blockData.getBits(13, 22) : (uint32)-1;
7242 Объявляет — astcrt::vec4f_t dst[MAX_BLOCK_WIDTH * MAX_BLOCK_HEIGHT];
7243 Объявляет — DecompressResult Result = setTexelColorsSRGB<BlockSize>(dst, &colorEndpoints[0], &texelWeights[0], ccs, partitionIndexSeed, numPartitions, &colorEndpointModes[0]);
7244 Вызывает check(Result == DecompressResult::DECOMPRESS_RESULT_VALID_BLOCK)
7246 Вызывает UE_LOGF(LogMutableCore, Log, "decoded texels:")
7247 Записывает в i значение 0
7248 Цикл — for (int32 Row = 0; Row < BlockSize; ++Row)
7250   Объявляет — FString Line;
7251   Цикл — for (uint64 X = 0; X < BlockSize; ++X)
7253     Объявляет — astcrt::vec4i_t texel;
7254     Записывает в texel.components(0) значение FMath::Clamp<int>((int)(dst[i].components(0) * 65536.0f + .5f), 0, 65535) >> 8
7255     Записывает в texel.components(1) значение FMath::Clamp<int>((int)(dst[i].components(1) * 65536.0f + .5f), 0, 65535) >> 8
7256     Записывает в texel.components(2) значение FMath::Clamp<int>((int)(dst[i].components(2) * 65536.0f + .5f), 0, 65535) >> 8
7257     Записывает в texel.components(3) значение FMath::Clamp<int>((int)(dst[i].components(3) * 65536.0f + .5f), 0, 65535) >> 8
7258     Обновляет Line операцией += с FString::Printf(TEXT("(%3d,%3d,%3d,%3d), "), texel.r, texel.g, texel.b, texel.a)
7259     Операция — i++
7262   Вызывает UE_LOGF(LogMutableCore, Log, "%ls", *Line)
7265 Операция — #undef MODE_TO_BINARY
```

<a id="sym-526990"></a>

## impl::astcdec::decompressSRGB

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7271 · function

```
void impl::astcdec::decompressSRGB(uint8 * Dest,const uint8 * Block)
```

AST · строки 7271–7285

```
7273 Объявляет — const Block128 blockData(Block);
7277 Если (blockData.isZero())
7279   Вызывает FMemory::Memzero(Dest, BlockSize * BlockSize * 4)
7281 Иначе
7283   Вызывает decompressBlockSRGB<BlockSize>(Dest, blockData)
```

<a id="sym-526991"></a>

## miro::init_astc_decompress

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7306 · function

```
void miro::init_astc_decompress()
```

AST · строки 7306–7324

```
7309 Ветка препроцессора — #if MIRO_INCLUDE_ASTC
7311   Если (!s_initialised_astc_decompress)
7319     Записывает в s_initialised_astc_decompress значение 1
```

<a id="sym-526992"></a>

## miro::init_dxtc_decompress

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7328 · function

```
void miro::init_dxtc_decompress()
```

AST · строки 7328–7342

```
7331 Ветка препроцессора — #if MIRO_INCLUDE_BC
7333   Если (!s_initialised_dxtc_decompress)
7335     Вызывает impl::stb::stb__InitDXT()
7337     Записывает в s_initialised_dxtc_decompress значение 1
```

<a id="sym-526993"></a>

## miro::initialize

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7346 · function

```
void miro::initialize()
```

Передаёт управление init_dxtc_decompress без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7346–7352

```
7351 Вызывает init_dxtc_decompress()
```

<a id="sym-526994"></a>

## miro::finalize

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7356 · function

```
void miro::finalize()
```

AST · строки 7356–7358

```
7357 Пустое тело функции.
```

<a id="sym-526995"></a>

## miro::RGB_to_BC1

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7364 · function

```
void miro::RGB_to_BC1(uint32 sx,uint32 sy,const uint8 * from,uint8 * to,int32 Quality)
```

AST · строки 7364–7405

```
7366 Объявляет — uint32 bx = FMath::DivideAndRoundUp(sx, 4u);
7367 Объявляет — uint32 by = FMath::DivideAndRoundUp(sy, 4u);
7369 Вызывает ParallelFor(by, [ bx, sx, sy, from, to, Quality ] (uint32 y) { uint8* rowTo = to + 8 * bx * y; for (uint32 x = 0; x < bx; ++x) { FMiroPixelBlock4x4_4Bytes block; int b = 0; for (uint32 j = 0; j < 4; ++j) { // Clamp y in case block goes beyond the image. Biases the result. uint32 rj = FMath::Min(sy - 1, y * 4 + j); for (int i = 0; i < 4; ++i) { // Clamp x in case block goes beyond the image. Biases the result. int ri = FMath::Min(sx - 1, x * 4 + i); const uint8* pPixelSource = from + 3 * (sx * rj + ri); block.Bytes[b++] = pPixelSource[0]; block.Bytes[b++] = pPixelSource[1]; block.Bytes[b++] = pPixelSource[2]; block.Bytes[b++] = 255; } } int32 STBQuality = Quality < 2 ? STB_DXT_NORMAL : STB_DXT_HIGHQUAL; stb::stb_compress_dxt_block(rowTo, block.Bytes, 0, STBQuality); rowTo += 8; } })
```

<a id="sym-526996"></a>

## miro::RGB_to_BC1::__anon4af6b9330402

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7373 · function

```
miro::RGB_to_BC1::__anon4af6b9330402(uint32 y)
```

Лямбда AST · строки 7373–7404

```
7370 Захват лямбды — [ bx, sx, sy, from, to, Quality ]
7374 Объявляет — uint8* rowTo = to + 8 * bx * y;
7375 Цикл — for (uint32 x = 0; x < bx; ++x)
7377   Объявляет — FMiroPixelBlock4x4_4Bytes block;
7379   Объявляет — int b = 0;
7380   Цикл — for (uint32 j = 0; j < 4; ++j)
7383     Объявляет — uint32 rj = FMath::Min(sy - 1, y * 4 + j);
7385     Цикл — for (int i = 0; i < 4; ++i)
7388       Объявляет — int ri = FMath::Min(sx - 1, x * 4 + i);
7390       Объявляет — const uint8* pPixelSource = from + 3 * (sx * rj + ri);
7392       Записывает в block.Bytes[b++] значение pPixelSource[0]
7393       Записывает в block.Bytes[b++] значение pPixelSource[1]
7394       Записывает в block.Bytes[b++] значение pPixelSource[2]
7395       Записывает в block.Bytes[b++] значение 255
7399   Объявляет — int32 STBQuality = Quality < 2 ? STB_DXT_NORMAL : STB_DXT_HIGHQUAL;
7400   Вызывает stb::stb_compress_dxt_block(rowTo, block.Bytes, 0, STBQuality)
7402   Обновляет rowTo операцией += с 8
```

<a id="sym-526997"></a>

## miro::RGBA_to_BC1

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7409 · function

```
void miro::RGBA_to_BC1(uint32 sx,uint32 sy,const uint8 * from,uint8 * to,int32 Quality)
```

AST · строки 7409–7450

```
7411 Объявляет — uint32 bx = FMath::DivideAndRoundUp(sx, 4u);
7412 Объявляет — uint32 by = FMath::DivideAndRoundUp(sy, 4u);
7414 Вызывает ParallelFor(by, [ bx, sx, sy, from, to, Quality ] (uint32 y) { uint8* rowTo = to + 8 * bx * y; for (uint32 x = 0; x < bx; ++x) { uint8 block[4 * 4 * 4]; int b = 0; for (uint32 j = 0; j < 4; ++j) { // Clamp y in case block goes beyond the image. Biases the result. uint32 rj = FMath::Min(sy - 1, y * 4 + j); for (int i = 0; i < 4; ++i) { // Clamp x in case block goes beyond the image. Biases the result. int ri = FMath::Min(sx - 1, x * 4 + i); const uint8* pPixelSource = from + 4 * (sx * rj + ri); block[b++] = pPixelSource[0]; block[b++] = pPixelSource[1]; block[b++] = pPixelSource[2]; block[b++] = pPixelSource[3]; } } int32 STBQuality = Quality < 2 ? STB_DXT_NORMAL : STB_DXT_HIGHQUAL; stb::stb_compress_dxt_block(rowTo, block, 0, STBQuality); rowTo += 8; } })
```

<a id="sym-526998"></a>

## miro::RGBA_to_BC1::__anon4af6b9330502

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7418 · function

```
miro::RGBA_to_BC1::__anon4af6b9330502(uint32 y)
```

Лямбда AST · строки 7418–7449

```
7415 Захват лямбды — [ bx, sx, sy, from, to, Quality ]
7419 Объявляет — uint8* rowTo = to + 8 * bx * y;
7420 Цикл — for (uint32 x = 0; x < bx; ++x)
7422   Объявляет — uint8 block[4 * 4 * 4];
7424   Объявляет — int b = 0;
7425   Цикл — for (uint32 j = 0; j < 4; ++j)
7428     Объявляет — uint32 rj = FMath::Min(sy - 1, y * 4 + j);
7430     Цикл — for (int i = 0; i < 4; ++i)
7433       Объявляет — int ri = FMath::Min(sx - 1, x * 4 + i);
7435       Объявляет — const uint8* pPixelSource = from + 4 * (sx * rj + ri);
7437       Записывает в block[b++] значение pPixelSource[0]
7438       Записывает в block[b++] значение pPixelSource[1]
7439       Записывает в block[b++] значение pPixelSource[2]
7440       Записывает в block[b++] значение pPixelSource[3]
7444   Объявляет — int32 STBQuality = Quality < 2 ? STB_DXT_NORMAL : STB_DXT_HIGHQUAL;
7445   Вызывает stb::stb_compress_dxt_block(rowTo, block, 0, STBQuality)
7447   Обновляет rowTo операцией += с 8
```

<a id="sym-526999"></a>

## miro::BC1_to_RGB

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7454 · function

```
void miro::BC1_to_RGB(uint32 sx,uint32 sy,const uint8 * from,uint8 * to)
```

AST · строки 7454–7494

```
7456 Объявляет — uint32 nx = FMath::DivideAndRoundUp(sx, 4u);
7457 Объявляет — uint32 ny = FMath::DivideAndRoundUp(sy, 4u);
7460 Вызывает ParallelFor(ny, [ nx, sx, sy, from, to ] (uint32 by) { const uint8* rowFrom = from + 8 * nx * by; for (uint32 bx = 0; bx < nx; ++bx) { uint8 block[4 * 4 * 4]; bcdec::bcdec_bc1(rowFrom, block, 4 * 4); int b = 0; for (int j = 0; j < 4; ++j) { for (int i = 0; i < 4; ++i) { if (by * 4 + j < sy && bx * 4 + i < sx) { uint8* pPixelDest = to + 3 * (sx * (by * 4 + j) + (bx * 4 + i)); pPixelDest[0] = block[b + 0]; pPixelDest[1] = block[b + 1]; pPixelDest[2] = block[b + 2]; } b += 4; } } rowFrom += 8; } })
```

<a id="sym-527000"></a>

## miro::BC1_to_RGB::__anon4af6b9330602

Plugins/Mutable/Source/MutableRuntime/Private/MuR/BlockCompression/Miro/Miro.cpp, строка 7464 · function

```
miro::BC1_to_RGB::__anon4af6b9330602(uint32 by)
```

Лямбда AST · строки 7464–7493

```
7461 Захват лямбды — [ nx, sx, sy, from, to ]
7465 Объявляет — const uint8* rowFrom = from + 8 * nx * by;
7467 Цикл — for (uint32 bx = 0; bx < nx; ++bx)
7469   Объявляет — uint8 block[4 * 4 * 4];
7471   Вызывает bcdec::bcdec_bc1(rowFrom, block, 4 * 4)
7473   Объявляет — int b = 0;
7474   Цикл — for (int j = 0; j < 4; ++j)
7476     Цикл — for (int i = 0; i < 4; ++i)
7478       Если (by * 4 + j < sy && bx * 4 + i < sx)
7480         Объявляет — uint8* pPixelDest = to + 3 * (sx * (by * 4 + j) + (bx * 4 + i));
7482         Записывает в pPixelDest[0] значение block[b + 0]
7483         Записывает в pPixelDest[1] значение block[b + 1]
7484         Записывает в pPixelDest[2] значение block[b + 2]
7487       Обновляет b операцией += с 4
7491   Обновляет rowFrom операцией += с 8
```

