# Записи 1493001–1494000

[По модулям](README.md) · [Предыдущий том](symbols-1493.md) · [Следующий том](symbols-1495.md)

<a id="sym-1493001"></a>

## UE::Net::IrisDebugHelper::DebugNetObjectProtocolReferencesToString

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 102 · prototype

```
const TCHAR * UE::Net::IrisDebugHelper::DebugNetObjectProtocolReferencesToString(FReplicationProtocolIdentifier ProtocolId,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488149)

Комментарий исходника

```
Variant of DebugOutputNetObjectProtocolReferences that can be used from breakpoints or in watch window to find all handles references registered for a protocol and output to DebugOutput in debugger
NOTE: Use only for debugging as this variant uses a static buffer which is not thread safe
```

<a id="sym-1493002"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugObjectName

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 105 · prototype

```
void UE::Net::IrisDebugHelper::SetIrisDebugObjectName(const ANSICHAR * NameBuffer)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488129)

Комментарий исходника

```
Set the Object Name to break on
```

<a id="sym-1493003"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 108 · prototype

```
void UE::Net::IrisDebugHelper::SetIrisDebugNetRefHandle(uint64 NetHandleId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488130)

Комментарий исходника

```
Set the NetHandle to break on
```

<a id="sym-1493004"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndex

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 111 · prototype

```
void UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndex(UE::Net::FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488132)

Комментарий исходника

```
Set the InternalIndex to break on
```

<a id="sym-1493005"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndexViaNetHandle

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 114 · prototype

```
void UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndexViaNetHandle(FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488133)

Комментарий исходника

```
Set the InternalIndex to break on via it's NetHandle
```

<a id="sym-1493006"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndexViaObject

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 117 · prototype

```
void UE::Net::IrisDebugHelper::SetIrisDebugInternalNetRefIndexViaObject(UObject * Instance)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488134)

Комментарий исходника

```
Set the InternalIndex to break on via an object pointer
```

<a id="sym-1493007"></a>

## UE::Net::IrisDebugHelper::SetIrisDebugRPCName

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 120 · prototype

```
void UE::Net::IrisDebugHelper::SetIrisDebugRPCName(const ANSICHAR * NameBuffer)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488131)

Комментарий исходника

```
Set the RPC Name to break on
```

<a id="sym-1493008"></a>

## UE::Net::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDelegates.h, строка 13 · prototype

```
UE::Net::DECLARE_MULTICAST_DELEGATE_OneParam(FIrisCriticalErrorDetected,UReplicationSystem *)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FIrisCriticalErrorDetected,UReplicationSystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1493009"></a>

## UE::Net::FIrisDelegates::GetCriticalErrorDetectedDelegate

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDelegates.h, строка 18 · prototype

```
FIrisCriticalErrorDetected & UE::Net::FIrisDelegates::GetCriticalErrorDetectedDelegate()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488150)

<a id="sym-1493010"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Iris/Public/Iris/Core/IrisLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIris,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1493011"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Iris/Public/Iris/Core/IrisLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIrisFiltering,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1493012"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Iris/Public/Iris/Core/IrisLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIrisNetCull,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1493013"></a>

## UE::Net::FIrisLogOnceTracker::ShouldLog

Source/Runtime/Net/Iris/Public/Iris/Core/IrisLogUtils.h, строка 21 · prototype

```
bool UE::Net::FIrisLogOnceTracker::ShouldLog(uint32 Hash) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488154)

Комментарий исходника

```
Returns true if the Hash has not been encountered in a call to ShouldLog before.
```

<a id="sym-1493014"></a>

## UE::Net::FIrisLogOnceTracker::ShouldLog

Source/Runtime/Net/Iris/Public/Iris/Core/IrisLogUtils.h, строка 24 · prototype

```
bool UE::Net::FIrisLogOnceTracker::ShouldLog(const FName & Name) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488155)

Комментарий исходника

```
Returns true if the hash of the Name has not been encountered in a call to ShouldLog before.
```

<a id="sym-1493015"></a>

## UE::Net::FClientProfiler::RecordObjectCreate

Source/Runtime/Net/Iris/Public/Iris/Core/IrisProfiler.h, строка 93 · prototype

```
void UE::Net::FClientProfiler::RecordObjectCreate(FName ObjectName,bool bIsSubObject)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488162)

Комментарий исходника

```
Record profiler events.
```

<a id="sym-1493016"></a>

## UE::Net::FClientProfiler::RecordRepNotify

Source/Runtime/Net/Iris/Public/Iris/Core/IrisProfiler.h, строка 94 · prototype

```
void UE::Net::FClientProfiler::RecordRepNotify(FName RepNotifyName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488163)

<a id="sym-1493017"></a>

## UE::Net::FClientProfiler::RecordRPC

Source/Runtime/Net/Iris/Public/Iris/Core/IrisProfiler.h, строка 95 · prototype

```
void UE::Net::FClientProfiler::RecordRPC(FName RPCName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488164)

<a id="sym-1493018"></a>

## UE::Net::FClientProfiler::RecordBlockedReplication

Source/Runtime/Net/Iris/Public/Iris/Core/IrisProfiler.h, строка 97 · prototype

```
void UE::Net::FClientProfiler::RecordBlockedReplication(const TCHAR * BlockedObject,int32 NumBlockedAssets,float BlockedTime)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488165)

<a id="sym-1493019"></a>

## UE::Net::FClientProfiler::IsCapturing

Source/Runtime/Net/Iris/Public/Iris/Core/IrisProfiler.h, строка 100 · prototype

```
bool UE::Net::FClientProfiler::IsCapturing()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488166)

Комментарий исходника

```
Return true if capturing events.
```

<a id="sym-1493020"></a>

## UE::Net::TNetChunkedArray::TNetChunkedArray

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 28 · function

```
UE::Net::TNetChunkedArray::TNetChunkedArray(int32 InNumElements=0,EInitMemory InitMemory=EInitMemory::Constructor)
```

AST · строки 28–50

```
30 Записывает в this->NumElements значение InNumElements
33 Объявляет — const int32 NumChunks = (this->NumElements + this->NumElementsPerChunk - 1) / this->NumElementsPerChunk;
36 Вызывает this->Chunks.Empty(NumChunks)
37 Объявляет — typename Super::FChunk* StartChunks = new typename Super::FChunk[NumChunks];
38 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < NumChunks; ChunkIndex++)
40   Объявляет — typename Super::FChunk* CurrentChunk = (StartChunks + ChunkIndex);
41   Если (InitMemory == EInitMemory::Zero)
43     Вызывает FMemory::Memset<typename Super::FChunk>(*CurrentChunk, 0)
46   Вызывает this->Chunks.Add(CurrentChunk)
49 Записывает в NumPreAllocatedChunks значение NumChunks
```

<a id="sym-1493021"></a>

## UE::Net::TNetChunkedArray::TNetChunkedArray

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 52 · function

```
UE::Net::TNetChunkedArray::TNetChunkedArray(const TNetChunkedArray & OtherChunkedArray)
```

Передаёт управление CopyIncludingPreAllocatedChunks с аргументами OtherChunkedArray. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает CopyIncludingPreAllocatedChunks(OtherChunkedArray)
```

<a id="sym-1493022"></a>

## UE::Net::TNetChunkedArray::operator =

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 57 · function

```
TNetChunkedArray & UE::Net::TNetChunkedArray::operator =(const TNetChunkedArray & OtherChunkedArray)
```

Границы Ctags · строки 57–61

```
59 Вызывает CopyIncludingPreAllocatedChunks(OtherChunkedArray)
60 Возвращает *this
```

<a id="sym-1493023"></a>

## UE::Net::TNetChunkedArray::TNetChunkedArray

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 63 · function

```
UE::Net::TNetChunkedArray::TNetChunkedArray(TNetChunkedArray && OtherChunkedArray)
```

Передаёт управление MoveIncludingPreAllocatedChunks с аргументами OtherChunkedArray. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает MoveIncludingPreAllocatedChunks(OtherChunkedArray)
```

<a id="sym-1493024"></a>

## UE::Net::TNetChunkedArray::operator =

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 68 · function

```
TNetChunkedArray & UE::Net::TNetChunkedArray::operator =(TNetChunkedArray && OtherChunkedArray)
```

Границы Ctags · строки 68–75

```
70 Если (this != &OtherChunkedArray)
72   Вызывает MoveIncludingPreAllocatedChunks(OtherChunkedArray)
74 Возвращает *this
```

<a id="sym-1493025"></a>

## UE::Net::TNetChunkedArray::~TNetChunkedArray

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 77 · function

```
UE::Net::TNetChunkedArray::~TNetChunkedArray()
```

Передаёт управление InvalidatePreAllocatedChunks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает InvalidatePreAllocatedChunks()
```

<a id="sym-1493026"></a>

## UE::Net::TNetChunkedArray::NumChunks

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 82 · function

```
int32 UE::Net::TNetChunkedArray::NumChunks() const
```

Возвращает результат this->Chunks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает this->Chunks.Num()
```

<a id="sym-1493027"></a>

## UE::Net::TNetChunkedArray::Capacity

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 90 · function

```
int32 UE::Net::TNetChunkedArray::Capacity() const
```

AST · строки 90–93

```
92 Возвращает this->Chunks.Num() * this->NumElementsPerChunk
```

<a id="sym-1493028"></a>

## UE::Net::TNetChunkedArray::Empty

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 95 · function

```
void UE::Net::TNetChunkedArray::Empty(int32 Slack=0)
```

AST · строки 95–98

```
97 Вызывает checkf(false, TEXT("This function is not supported"))
```

<a id="sym-1493029"></a>

## UE::Net::TNetChunkedArray::Reset

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 100 · function

```
void UE::Net::TNetChunkedArray::Reset(int32 NewSize=0)
```

AST · строки 100–103

```
102 Вызывает checkf(false, TEXT("This function is not supported"))
```

<a id="sym-1493030"></a>

## UE::Net::TNetChunkedArray::AddToIndexUninitialized

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 111 · function

```
void UE::Net::TNetChunkedArray::AddToIndexUninitialized(int32 Index)
```

AST · строки 111–118

```
113 Если (Index >= this->NumElements)
115   Объявляет — int32 NewElementCount = (Index - this->NumElements) + 1;
116   Вызывает this->Add(NewElementCount)
```

<a id="sym-1493031"></a>

## UE::Net::TNetChunkedArray::AddToIndexZeroed

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 126 · function

```
void UE::Net::TNetChunkedArray::AddToIndexZeroed(int32 Index)
```

AST · строки 126–134

```
128 Объявляет — const int32 OldChunkCount = this->Chunks.Num();
129 Вызывает AddToIndexUninitialized(Index)
130 Цикл — for (int32 ChunkIndex = OldChunkCount; ChunkIndex < this->Chunks.Num(); ChunkIndex++)
132   Вызывает FMemory::Memset<typename Super::FChunk>(*this->Chunks.GetData()[ChunkIndex], 0)
```

<a id="sym-1493032"></a>

## UE::Net::TNetChunkedArray::InvalidatePreAllocatedChunks

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 148 · function

```
void UE::Net::TNetChunkedArray::InvalidatePreAllocatedChunks()
```

AST · строки 148–162

```
151 Объявляет — typename Super::FChunk* FirstChunk = nullptr;
152 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < NumPreAllocatedChunks; ChunkIndex++)
154   Записывает в FirstChunk значение (FirstChunk == nullptr) ? this->Chunks.GetData()[ChunkIndex] : FirstChunk
155   Записывает в this->Chunks.GetData()[ChunkIndex] значение nullptr
159 Операция — delete[] FirstChunk
161 Записывает в NumPreAllocatedChunks значение 0
```

<a id="sym-1493033"></a>

## UE::Net::TNetChunkedArray::CopyIncludingPreAllocatedChunks

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 168 · function

```
void UE::Net::TNetChunkedArray::CopyIncludingPreAllocatedChunks(const TNetChunkedArray & ChunkedArray)
```

AST · строки 168–199

```
171 Вызывает InvalidatePreAllocatedChunks()
173 Записывает в this->NumElements значение ChunkedArray.NumElements
174 Записывает в this->NumPreAllocatedChunks значение ChunkedArray.NumPreAllocatedChunks
177 Объявляет — const int32 NumChunks = ChunkedArray.Chunks.Num();
179 Вызывает this->Chunks.Empty(NumChunks)
182 Объявляет — typename Super::FChunk* PreAllocatedChunks = new typename Super::FChunk[this->NumPreAllocatedChunks];
183 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < this->NumPreAllocatedChunks; ChunkIndex++)
185   Объявляет — typename Super::FChunk* CurrentChunk = (PreAllocatedChunks + ChunkIndex);
187   Записывает в *CurrentChunk значение *ChunkedArray.Chunks.GetData()[ChunkIndex]
189   Вызывает this->Chunks.Add(CurrentChunk)
193 Цикл — for (int32 ChunkIndex = this->NumPreAllocatedChunks; ChunkIndex < NumChunks; ChunkIndex++)
195   Объявляет — const typename Super::FChunk* CurrentChunk = ChunkedArray.Chunks.GetData()[ChunkIndex];
197   Вызывает this->Chunks.Add(new typename Super::FChunk(*CurrentChunk))
```

<a id="sym-1493034"></a>

## UE::Net::TNetChunkedArray::MoveIncludingPreAllocatedChunks

Source/Runtime/Net/Iris/Public/Iris/Core/NetChunkedArray.h, строка 201 · function

```
void UE::Net::TNetChunkedArray::MoveIncludingPreAllocatedChunks(TNetChunkedArray & ChunkedArray)
```

AST · строки 201–209

```
203 Записывает в this->Chunks значение (typename Super::ChunksType&&)ChunkedArray.Chunks
204 Записывает в this->NumElements значение ChunkedArray.NumElements
205 Записывает в this->NumPreAllocatedChunks значение ChunkedArray.NumPreAllocatedChunks
207 Записывает в ChunkedArray.NumElements значение 0
208 Записывает в ChunkedArray.NumPreAllocatedChunks значение 0
```

<a id="sym-1493035"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 32 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(ENetObjectReferenceTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1493036"></a>

## UE::Net::FNetObjectReference::FNetObjectReference

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 40 · function

```
UE::Net::FNetObjectReference::FNetObjectReference()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1493037"></a>

## UE::Net::FNetObjectReference::IsValid

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 43 · function

```
bool UE::Net::FNetObjectReference::IsValid() const
```

AST · строки 43–43

```
43 Возвращает RefHandle.IsValid() || PathToken.IsValid()
```

<a id="sym-1493038"></a>

## UE::Net::FNetObjectReference::operator ==

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 45 · function

```
bool UE::Net::FNetObjectReference::operator ==(const FNetObjectReference & Other) const
```

AST · строки 45–45

```
45 Возвращает RefHandle == Other.GetRefHandle() && PathToken == Other.PathToken
```

<a id="sym-1493039"></a>

## UE::Net::FNetObjectReference::operator !=

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 47 · function

```
bool UE::Net::FNetObjectReference::operator !=(const FNetObjectReference & Other) const
```

AST · строки 47–47

```
47 Возвращает !(*this == Other)
```

<a id="sym-1493040"></a>

## UE::Net::FNetObjectReference::GetRefHandle

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 50 · function

```
FNetRefHandle UE::Net::FNetObjectReference::GetRefHandle() const
```

AST · строки 50–50

```
50 Возвращает RefHandle
```

<a id="sym-1493041"></a>

## UE::Net::FNetObjectReference::GetPathToken

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 52 · function

```
FNetToken UE::Net::FNetObjectReference::GetPathToken() const
```

AST · строки 52–52

```
52 Возвращает PathToken
```

<a id="sym-1493042"></a>

## UE::Net::FNetObjectReference::CanBeExported

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 54 · function

```
bool UE::Net::FNetObjectReference::CanBeExported() const
```

Возвращает результат EnumHasAnyFlags с аргументами Traits, ENetObjectReferenceTraits::CanBeExported. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает EnumHasAnyFlags(Traits, ENetObjectReferenceTraits::CanBeExported)
```

<a id="sym-1493043"></a>

## UE::Net::FNetObjectReference::ToString

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 57 · function

```
FString UE::Net::FNetObjectReference::ToString() const
```

AST · строки 57–76

```
59 Если (PathToken.IsValid())
61   Если (RefHandle.IsValid())
63     Объявляет — FString Result(PathToken.ToString());
64     Вызывает Result.Appendf(TEXT(" : %s"), ToCStr(RefHandle.ToString()))
65     Возвращает Result
67   Иначе
69     Возвращает PathToken.ToString()
72 Иначе
74   Возвращает RefHandle.ToString()
```

<a id="sym-1493044"></a>

## UE::Net::FNetObjectReference::FNetObjectReference

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 81 · function

```
UE::Net::FNetObjectReference::FNetObjectReference(FNetRefHandle InHandle,FNetToken InPathToken,ENetObjectReferenceTraits InTraits)
```

AST · строки 81–86

```
82 Инициализирует — : RefHandle(InHandle) , PathToken(InPathToken) , Traits(InTraits)
85 Пустое тело функции.
```

<a id="sym-1493045"></a>

## UE::Net::FNetObjectReference::FNetObjectReference

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 88 · function

```
UE::Net::FNetObjectReference::FNetObjectReference(FNetRefHandle Handle)
```

AST · строки 88–91

```
89 Инициализирует — : FNetObjectReference(Handle, FNetToken(), ENetObjectReferenceTraits::None)
90 Пустое тело функции.
```

<a id="sym-1493046"></a>

## UE::Net::FNetDependencyInfo::FNetDependencyInfo

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 101 · function

```
UE::Net::FNetDependencyInfo::FNetDependencyInfo(const FNetObjectReference & InObjectRef)
```

AST · строки 101–103

```
102 Инициализирует — : ObjectRef(InObjectRef)
103 Пустое тело функции.
```

<a id="sym-1493047"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/Core/NetObjectReference.h, строка 121 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(ENetObjectReferenceResolveResult)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1493048"></a>

## UDataStream::FInitParameters::FInitParameters

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 107 · prototype

```
UDataStream::FInitParameters::FInitParameters()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493049"></a>

## UDataStream::FInitParameters::FInitParameters

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 108 · function

```
UDataStream::FInitParameters::FInitParameters(UDataStreamManager * InDataStreamManager,const FInitParameters & InParams)
```

AST · строки 108–112

```
110 Записывает в *this значение InParams
111 Записывает в DataStreamManager значение InDataStreamManager
```

<a id="sym-1493050"></a>

## UDataStream::~UDataStream

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 140 · prototype

```
UDataStream::~UDataStream()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488170)

<a id="sym-1493051"></a>

## UDataStream::Init

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 143 · prototype

```
void UDataStream::Init(const FInitParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488173)

Комментарий исходника

```
Called before any other calls are made.
```

<a id="sym-1493052"></a>

## UDataStream::Deinit

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 146 · prototype

```
void UDataStream::Deinit()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488174)

Комментарий исходника

```
Called when a created stream is destroyed.
```

<a id="sym-1493053"></a>

## UDataStream::Update

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 151 · prototype

```
void UDataStream::Update(const FUpdateParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488175)

Комментарий исходника

```
Called to drive required updates during the ReplicationSystem update calls.
```

<a id="sym-1493054"></a>

## UDataStream::BeginWrite

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 157 · prototype

```
EWriteResult UDataStream::BeginWrite(const FBeginWriteParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488171)

Комментарий исходника

```
Called before any calls to potential WriteData, if it returns EWriteData::NoData no other calls will be made.
The purpose of the method is to enable a DataStream to setup data that can persist over multiple calls to WriteData if bandwidth allows.
```

<a id="sym-1493055"></a>

## UDataStream::WriteData

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 171 · prototype

```
EWriteResult UDataStream::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

Явное объявление · строки 171–171

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493056"></a>

## UDataStream::EndWrite

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 176 · prototype

```
void UDataStream::EndWrite()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488172)

Комментарий исходника

```
Called after the final call to WriteData this frame, allowing the DataStream to cleanup data setup during BeginWrite.
```

<a id="sym-1493057"></a>

## UDataStream::ReadData

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 182 · prototype

```
void UDataStream::ReadData(UE::Net::FNetSerializationContext & Context)
```

Явное объявление · строки 182–182

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493058"></a>

## UDataStream::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 190 · prototype

```
void UDataStream::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

Явное объявление · строки 190–190

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493059"></a>

## UDataStream::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 195 · prototype

```
bool UDataStream::HasAcknowledgedAllReliableData() const
```

Явное объявление · строки 195–195

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493060"></a>

## UDataStream::HasDebugDataToSend

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 200 · prototype

```
bool UDataStream::HasDebugDataToSend() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488176)

Комментарий исходника

```
@return true if the stream indicates that is has debug data to write.
```

<a id="sym-1493061"></a>

## UDataStream::GetDataStreamName

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 205 · function

```
FName UDataStream::GetDataStreamName() const
```

AST · строки 205–208

```
207 Возвращает DataStreamInitParameters.Name
```

<a id="sym-1493062"></a>

## UDataStream::RequestClose

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 215 · prototype

```
void UDataStream::RequestClose()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488179)

Комментарий исходника

```
Initiate close of DataStream. Note: This only applies to DataStreams that are flagged with bDynamicCreate in the DataStreamDefinition
@param Name The name of the DataStream. Names of valid DataStream are configured in UDataStreamDefinitions.
@see UDataStreamDefinitions
```

<a id="sym-1493063"></a>

## UDataStream::GetState

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 218 · prototype

```
const UDataStream::EDataStreamState UDataStream::GetState() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488178)

Комментарий исходника

```
Get the current state of the DataStream.
```

<a id="sym-1493064"></a>

## UDataStream::GetInitParameters

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 222 · function

```
const UDataStream::FInitParameters & UDataStream::GetInitParameters() const
```

Границы Ctags · строки 222–225

```
224 Возвращает DataStreamInitParameters
```

<a id="sym-1493065"></a>

## LexToString

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStream.h, строка 231 · prototype

```
const TCHAR * LexToString(const UDataStream::EDataStreamState State)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488177)

<a id="sym-1493066"></a>

## UDataStreamManager::~UDataStreamManager

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 44 · prototype

```
UDataStreamManager::~UDataStreamManager()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488234)

<a id="sym-1493067"></a>

## UDataStreamManager::Init

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 49 · prototype

```
void UDataStreamManager::Init(const FInitParameters & InitParams)
```

Комментарий исходника

```
Initializes the manager. No data stream can be created by the manager before this.
```

<a id="sym-1493068"></a>

## UDataStreamManager::Deinit

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 52 · prototype

```
void UDataStreamManager::Deinit()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488236)

Комментарий исходника

```
Prepare for destruction. Data streams will get ProcessPacketDeliveryStatus for outstanding packets and then marked as garbage.
```

<a id="sym-1493069"></a>

## UDataStreamManager::Update

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 54 · prototype

```
void UDataStreamManager::Update(const FUpdateParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488237)

<a id="sym-1493070"></a>

## UDataStreamManager::BeginWrite

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 57 · prototype

```
EWriteResult UDataStreamManager::BeginWrite(const FBeginWriteParameters & Params)
```

Комментарий исходника

```
Call BeginWrite on all active data streams.
```

<a id="sym-1493071"></a>

## UDataStreamManager::WriteData

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 60 · prototype

```
EWriteResult UDataStreamManager::WriteData(UE::Net::FNetSerializationContext & context,FDataStreamRecord const * & OutRecord)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488240)

Комментарий исходника

```
Call WriteData on all active data streams.
```

<a id="sym-1493072"></a>

## UDataStreamManager::EndWrite

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 63 · prototype

```
void UDataStreamManager::EndWrite()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488239)

Комментарий исходника

```
Call EndWrite on all active data streams.
```

<a id="sym-1493073"></a>

## UDataStreamManager::ReadData

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 66 · prototype

```
void UDataStreamManager::ReadData(UE::Net::FNetSerializationContext & context)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488241)

Комментарий исходника

```
When a packet is received call ReadData on all data streams that wrote something.
```

<a id="sym-1493074"></a>

## UDataStreamManager::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 69 · prototype

```
void UDataStreamManager::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488242)

Комментарий исходника

```
Called for all data streams that wrote to a packet whose delivery status is now known.
```

<a id="sym-1493075"></a>

## UDataStreamManager::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 72 · prototype

```
bool UDataStreamManager::HasAcknowledgedAllReliableData() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488243)

Комментарий исходника

```
Returns true if calling HasAcknowledgedAllReliableData on all data streams also returns true.
```

<a id="sym-1493076"></a>

## UDataStreamManager::HasDebugDataToSend

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 75 · prototype

```
bool UDataStreamManager::HasDebugDataToSend() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488244)

Комментарий исходника

```
Returns true if HasDebugDataToSend returns true for any data stream.
```

<a id="sym-1493077"></a>

## UDataStreamManager::IsKnownStreamDefinition

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 82 · prototype

```
bool UDataStreamManager::IsKnownStreamDefinition(const FName StreamName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488245)

Комментарий исходника

```
Returns true of the stream of with the specified name is present in the UDataStreamDefintions
```

<a id="sym-1493078"></a>

## UDataStreamManager::CreateStream

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 93 · prototype

```
ECreateDataStreamResult UDataStreamManager::CreateStream(const FName StreamName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488246)

Комментарий исходника

```
Creates a DataStream that has been configured via UDataStreamDefinitions.
@param StreamName The data stream name as configured in a FDataStreamDefinition.
       Each stream needs a unique name, but there can be multiple streams of the same class
       as long as each data stream name is unique.
@return Success if the stream was successfully created or an error code if it was not.
@see UDataStreamDefinitions
@note Calls need to be synchronized between the sending and receiving side.
```

<a id="sym-1493079"></a>

## UDataStreamManager::GetStream

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 100 · prototype

```
const UDataStream * UDataStreamManager::GetStream(const FName StreamName) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488248)

Комментарий исходника

```
Gets the data stream with a given name.
@param StreamName The name of the data stream as configured in UDataStreamDefinitions.
@return A pointer to a const data stream if it exists, nullptr if not.
```

<a id="sym-1493080"></a>

## UDataStreamManager::GetStream

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 107 · prototype

```
UDataStream * UDataStreamManager::GetStream(const FName StreamName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488247)

Комментарий исходника

```
Gets the data stream with a given name.
@param StreamName The name of the data stream as configured in UDataStreamDefinitions.
@return A pointer to the data stream if it exists, nullptr if not.
```

<a id="sym-1493081"></a>

## UDataStreamManager::CloseStream

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 114 · prototype

```
void UDataStreamManager::CloseStream(const FName StreamName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488249)

Комментарий исходника

```
Request that the dynamic data stream with the given name will be closed after handshake with remote peer. 
NOTE: This will not do anything for streams not marked as bDynamicCreate
@param StreamName The name of the data stream as configured in UDataStreamDefinitions.
```

<a id="sym-1493082"></a>

## UDataStreamManager::GetStreamState

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 117 · prototype

```
EDataStreamState UDataStreamManager::GetStreamState(const FName StreamName) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488250)

Комментарий исходника

```
Get the current state of a DataStream Returns Invalid if the stream isn't created.
```

<a id="sym-1493083"></a>

## UDataStreamManager::SetSendStatus

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 120 · prototype

```
void UDataStreamManager::SetSendStatus(const FName StreamName,EDataStreamSendStatus Status)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488251)

Комментарий исходника

```
Set the send status of an already created data stream.
```

<a id="sym-1493084"></a>

## UDataStreamManager::GetSendStatus

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 123 · prototype

```
EDataStreamSendStatus UDataStreamManager::GetSendStatus(const FName StreamName) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488252)

Комментарий исходника

```
Get the send status of an already created data stream. Returns Pause if the stream isn't created.
```

<a id="sym-1493085"></a>

## UDataStreamManager::GetNetExports

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 125 · prototype

```
UE::Net::Private::FNetExports & UDataStreamManager::GetNetExports()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488253)

<a id="sym-1493086"></a>

## UDataStreamManager::UDataStreamManager

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 128 · prototype

```
UDataStreamManager::UDataStreamManager()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488233)

<a id="sym-1493087"></a>

## UDataStreamManager::AddReferencedObjects

Source/Runtime/Net/Iris/Public/Iris/DataStream/DataStreamManager.h, строка 130 · prototype

```
void UDataStreamManager::AddReferencedObjects(UObject * Object,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488254)

<a id="sym-1493088"></a>

## UE::Net::ShouldUseIrisReplication

Source/Runtime/Net/Iris/Public/Iris/IrisConfig.h, строка 14 · prototype

```
bool UE::Net::ShouldUseIrisReplication()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488287)

Комментарий исходника

```
Returns if the preferred replication system should be Iris.
```

<a id="sym-1493089"></a>

## UE::Net::SetUseIrisReplication

Source/Runtime/Net/Iris/Public/Iris/IrisConfig.h, строка 17 · prototype

```
void UE::Net::SetUseIrisReplication(bool EnableIrisReplication)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488288)

Комментарий исходника

```
Set if the preferred replication system should be Iris or not.
```

<a id="sym-1493090"></a>

## UE::Net::GetUseIrisReplicationCmdlineValue

Source/Runtime/Net/Iris/Public/Iris/IrisConfig.h, строка 20 · prototype

```
EReplicationSystem UE::Net::GetUseIrisReplicationCmdlineValue()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488289)

Комментарий исходника

```
Returns what replication sytem was set to be used by the cmdline. Returns Default when the command line was not set.
```

<a id="sym-1493091"></a>

## UE::Net::IsSchedulingCreationDependenciesFirst

Source/Runtime/Net/Iris/Public/Iris/IrisConfig.h, строка 24 · prototype

```
UE_EXPERIMENTAL (5.7,"Experimental and subject for removal.")bool UE::Net::IsSchedulingCreationDependenciesFirst()
```

Реализация для этой записи пока не установлена.

<a id="sym-1493092"></a>

## UE::Net::FNetMetric::FNetMetric

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 34 · function

```
UE::Net::FNetMetric::FNetMetric()
```

AST · строки 34–37

```
35 Инициализирует — : Double(0.0) , DataType(EDataType::None)
37 Пустое тело функции.
```

<a id="sym-1493093"></a>

## UE::Net::FNetMetric::FNetMetric

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 40 · function

```
UE::Net::FNetMetric::FNetMetric(T InValue)
```

AST · строки 40–59

```
42 Операция — static_assert(std::is_integral_v<T> || std::is_floating_point_v<T>, "Only integers and floats are supported");
44 Если (std::is_integral_v<T> && std::is_signed_v<T>)
46   Записывает в DataType значение EDataType::Signed
47   Записывает в Signed значение InValue
49 Иначе
49   Если (std::is_integral_v<T> && std::is_unsigned_v<T>)
51     Записывает в DataType значение EDataType::Unsigned
52     Записывает в Unsigned значение InValue
54   Иначе
54     Если (std::is_floating_point_v<T>)
56       Записывает в DataType значение EDataType::Double
57       Записывает в Double значение InValue
```

<a id="sym-1493094"></a>

## UE::Net::FNetMetric::Set

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 62 · function

```
void UE::Net::FNetMetric::Set(T InValue)
```

AST · строки 62–66

```
64 Операция — static_assert(std::is_integral_v<T> || std::is_floating_point_v<T>, "Only integers and floats are supported");
65 Записывает в *this значение FNetMetric(InValue)
```

<a id="sym-1493095"></a>

## UE::Net::FNetMetric::GetDataType

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 68 · function

```
EDataType UE::Net::FNetMetric::GetDataType() const
```

AST · строки 68–71

```
70 Возвращает DataType
```

<a id="sym-1493096"></a>

## UE::Net::FNetMetric::GetSigned

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 73 · function

```
int32 UE::Net::FNetMetric::GetSigned() const
```

AST · строки 73–77

```
75 Вызывает check(DataType == EDataType::Signed)
76 Возвращает Signed
```

<a id="sym-1493097"></a>

## UE::Net::FNetMetric::GetUnsigned

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 79 · function

```
uint32 UE::Net::FNetMetric::GetUnsigned() const
```

AST · строки 79–83

```
81 Вызывает check(DataType == EDataType::Unsigned)
82 Возвращает Unsigned
```

<a id="sym-1493098"></a>

## UE::Net::FNetMetric::GetDouble

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 85 · function

```
double UE::Net::FNetMetric::GetDouble() const
```

AST · строки 85–89

```
87 Вызывает check(DataType == EDataType::Double)
88 Возвращает Double
```

<a id="sym-1493099"></a>

## UE::Net::FNetMetrics::EmplaceMetric

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 110 · function

```
void UE::Net::FNetMetrics::EmplaceMetric(FName InName,FNetMetric && InMetric)
```

AST · строки 110–110

```
110 Вызывает Metrics.Emplace(InName, MoveTemp(InMetric))
```

<a id="sym-1493100"></a>

## UE::Net::FNetMetrics::AddMetric

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 111 · function

```
void UE::Net::FNetMetrics::AddMetric(FName InName,const FNetMetric & InMetric)
```

Передаёт управление Metrics.Add с аргументами InName, InMetric. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает Metrics.Add(InName, InMetric)
```

<a id="sym-1493101"></a>

## UE::Net::FNetMetrics::GetMetrics

Source/Runtime/Net/Iris/Public/Iris/Metrics/NetMetrics.h, строка 113 · function

```
const TMap<FName,FNetMetric> & UE::Net::FNetMetrics::GetMetrics() const
```

Границы Ctags · строки 113–113

```
113 Возвращает Metrics
```

<a id="sym-1493102"></a>

## FIrisFastArraySerializer::FIrisFastArraySerializer

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 34 · prototype

```
FIrisFastArraySerializer::FIrisFastArraySerializer()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488434)

<a id="sym-1493103"></a>

## FIrisFastArraySerializer::~FIrisFastArraySerializer

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 36 · prototype

```
FIrisFastArraySerializer::~FIrisFastArraySerializer()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493104"></a>

## FIrisFastArraySerializer::FIrisFastArraySerializer

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 39 · prototype

```
FIrisFastArraySerializer::FIrisFastArraySerializer(const FIrisFastArraySerializer & Other)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488435)

Комментарий исходника

```
Will not copy replication state header
```

<a id="sym-1493105"></a>

## FIrisFastArraySerializer::operator =

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 42 · prototype

```
FIrisFastArraySerializer & FIrisFastArraySerializer::operator =(const FIrisFastArraySerializer & Other)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488437)

Комментарий исходника

```
We must make sure that we do not copy replication state header and must update dirtiness if bound
```

<a id="sym-1493106"></a>

## FIrisFastArraySerializer::FIrisFastArraySerializer

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 45 · prototype

```
FIrisFastArraySerializer::FIrisFastArraySerializer(const FIrisFastArraySerializer && Other)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488436)

Комментарий исходника

```
Will not copy replication state header
```

<a id="sym-1493107"></a>

## FIrisFastArraySerializer::operator =

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 48 · prototype

```
FIrisFastArraySerializer & FIrisFastArraySerializer::operator =(FIrisFastArraySerializer && Other)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488438)

Комментарий исходника

```
We must make sure that we do not move replication state header and must update dirtiness if bound
```

<a id="sym-1493108"></a>

## FIrisFastArraySerializer::MarkItemDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 51 · function

```
void FIrisFastArraySerializer::MarkItemDirty(FFastArraySerializerItem & Item)
```

AST · строки 51–59

```
53 Вызывает FFastArraySerializer::MarkItemDirty(Item)
54 Если (ReplicationStateHeader.IsBound())
57   Вызывает InternalMarkArrayAsDirty()
```

<a id="sym-1493109"></a>

## FIrisFastArraySerializer::MarkArrayDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 62 · function

```
void FIrisFastArraySerializer::MarkArrayDirty()
```

AST · строки 62–70

```
64 Вызывает FFastArraySerializer::MarkArrayDirty()
65 Если (ReplicationStateHeader.IsBound())
68   Вызывает InternalMarkArrayAsDirty()
```

<a id="sym-1493110"></a>

## FIrisFastArraySerializer::InitChangeMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 82 · prototype

```
void FIrisFastArraySerializer::InitChangeMask()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488439)

Комментарий исходника

```
Mark item at index as changed, and set the array as dirty
```

<a id="sym-1493111"></a>

## FIrisFastArraySerializer::InternalMarkItemChanged

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 83 · prototype

```
void FIrisFastArraySerializer::InternalMarkItemChanged(int32 ItemIdx)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488442)

<a id="sym-1493112"></a>

## FIrisFastArraySerializer::InternalMarkAllItemsChanged

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 84 · prototype

```
void FIrisFastArraySerializer::InternalMarkAllItemsChanged()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488440)

<a id="sym-1493113"></a>

## FIrisFastArraySerializer::InternalMarkArrayAsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/IrisFastArraySerializer.h, строка 85 · prototype

```
void FIrisFastArraySerializer::InternalMarkArrayAsDirty()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488441)

<a id="sym-1493114"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetChangeMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 23 · prototype

```
FNetBitArrayView UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetChangeMask(FIrisFastArraySerializer & Array)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488443)

<a id="sym-1493115"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetConditionalChangeMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 24 · prototype

```
FNetBitArrayView UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetConditionalChangeMask(FIrisFastArraySerializer & Array)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488444)

<a id="sym-1493116"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetReplicationStateHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 25 · function

```
FReplicationStateHeader & UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetReplicationStateHeader(FIrisFastArraySerializer & Array)
```

Границы Ctags · строки 25–25

```
25 Возвращает Array.ReplicationStateHeader
```

<a id="sym-1493117"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 30 · prototype

```
void UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayDirty(FIrisFastArraySerializer & Array)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488446)

Комментарий исходника

```
Mark array as dirty and notify DirtyObjectTracker that the object is dirty if it has not been done before
```

<a id="sym-1493118"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkAllArrayItemsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 35 · prototype

```
void UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkAllArrayItemsDirty(FIrisFastArraySerializer & Array,uint32 StartingIndex=0U)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488445)

Комментарий исходника

```
Mark array and all bits in changemask as dirty and notify DirtyObjectTracker that the object is dirty if it has not been done before
```

<a id="sym-1493119"></a>

## UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayItemDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 41 · prototype

```
void UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayItemDirty(FIrisFastArraySerializer & Array,int32 Index)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488447)

Комментарий исходника

```
Mark array dirty and mark changemask bit used for array Item as dirty and notify DirtyObjectTracker that the object is dirty if it has not been done before
Currently the same changemask bit might be used to indicate dirtiness for multiple array items
```

<a id="sym-1493120"></a>

## UE::Net::TIrisFastArrayEditor::TIrisFastArrayEditor

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 59 · function

```
UE::Net::TIrisFastArrayEditor::TIrisFastArrayEditor(FastArrayType & InFastArray)
```

AST · строки 59–59

```
59 Инициализирует — : FastArray(InFastArray)
59 Пустое тело функции.
```

<a id="sym-1493121"></a>

## UE::Net::TIrisFastArrayEditor::MarkItemDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 64 · prototype

```
void UE::Net::TIrisFastArrayEditor::MarkItemDirty(FastArrayItemType & Item)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493132)

Комментарий исходника

```
Forwards MarkItemDirty call to FastArray and if the FastArray is bound it will also update DirtyState tracking
```

<a id="sym-1493122"></a>

## UE::Net::TIrisFastArrayEditor::MarkArrayDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 69 · function

```
void UE::Net::TIrisFastArrayEditor::MarkArrayDirty()
```

Передаёт управление FastArray.MarkArrayDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает FastArray.MarkArrayDirty()
```

<a id="sym-1493123"></a>

## UE::Net::TIrisFastArrayEditor::AddLocal

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 74 · function

```
void UE::Net::TIrisFastArrayEditor::AddLocal(const FastArrayItemType & ItemEntry)
```

AST · строки 74–74

```
74 Вызывает FastArray.GetItemArray().Add(ItemEntry)
```

<a id="sym-1493124"></a>

## UE::Net::TIrisFastArrayEditor::EditLocal

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 79 · function

```
FastArrayItemType & UE::Net::TIrisFastArrayEditor::EditLocal(int32 ItemIdx)
```

Границы Ctags · строки 79–79

```
79 Возвращает FastArray.GetItemArray()[ItemIdx]
```

<a id="sym-1493125"></a>

## UE::Net::TIrisFastArrayEditor::Add

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 84 · prototype

```
void UE::Net::TIrisFastArrayEditor::Add(const FastArrayItemType & ItemEntry)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493133)

Комментарий исходника

```
Add Item to array and call MarkItemDirty
```

<a id="sym-1493126"></a>

## UE::Net::TIrisFastArrayEditor::Edit

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 89 · prototype

```
FastArrayItemType & UE::Net::TIrisFastArrayEditor::Edit(int32 ItemIdx)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493134)

Комментарий исходника

```
Edit Item in array and call MarkItemDirty
```

<a id="sym-1493127"></a>

## UE::Net::TIrisFastArrayEditor::operator []

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 94 · function

```
FastArrayItemType & UE::Net::TIrisFastArrayEditor::operator [](int32 ItemIdx)
```

Возвращает результат Edit с аргументами ItemIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–94

```
94 Возвращает Edit(ItemIdx)
```

<a id="sym-1493128"></a>

## UE::Net::TIrisFastArrayEditor::Remove

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 99 · prototype

```
void UE::Net::TIrisFastArrayEditor::Remove(int32 ItemIdx)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493135)

Комментарий исходника

```
Remove item at the specified index, will forward call to MarkArrayDirty, if bound will mark all potentially moved items as dirty
```

<a id="sym-1493129"></a>

## UE::Net::TIrisFastArrayEditor::RemoveAtSwap

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 104 · prototype

```
void UE::Net::TIrisFastArrayEditor::RemoveAtSwap(int32 ItemIdx)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493136)

Комментарий исходника

```
Remove item at the specified index, will only mark the affected item dirty
```

<a id="sym-1493130"></a>

## UE::Net::TIrisFastArrayEditor::Num

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 106 · function

```
int32 UE::Net::TIrisFastArrayEditor::Num() const
```

AST · строки 106–106

```
106 Возвращает FastArray.GetItemArray().Num()
```

<a id="sym-1493131"></a>

## UE::Net::TIrisFastArrayEditor::Empty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 111 · prototype

```
void UE::Net::TIrisFastArrayEditor::Empty()
```

[Разбор связанной реализации](symbols-1494.md#sym-1493137)

Комментарий исходника

```
Empty array and call MarkArrayDirty
```

<a id="sym-1493132"></a>

## UE::Net::TIrisFastArrayEditor::MarkItemDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 119 · function

```
void UE::Net::TIrisFastArrayEditor::MarkItemDirty(FastArrayItemType & Item)
```

AST · строки 119–167

```
121 Объявляет — const FReplicationStateHeader& Header = FIrisFastArraySerializerPrivateAccessor::GetReplicationStateHeader(FastArray);
122 Если (!Header.IsBound())
124   Вызывает FastArray.MarkItemDirty(Item)
125   Завершает вызов без значения
128 Объявляет — const FastArrayItemArrayType& Array = FastArray.GetItemArray();
129 Объявляет — const uint64 Index64 = &Item - Array.GetData();
130 Если (ensure((IntFitsIn<int32, uint64>(Index64))))
132   Объявляет — const int32 Index = static_cast<int32>(Index64);
133   Если (Array.IsValidIndex(Index))
136     Если ((Item.ReplicationID == INDEX_NONE) && (Index != (Array.Num() - 1)))
139       Перебор — for (FastArrayItemType& ArrayItem : MakeArrayView(&Item, Array.Num() - Index))
141         Объявляет — const bool bIsWritingOnClient = false;
142         Если (FastArray.template ShouldWriteFastArrayItem<FastArrayItemType, FastArrayType>(ArrayItem, bIsWritingOnClient))
144           Если (ArrayItem.ReplicationID == INDEX_NONE)
146             Вызывает FastArray.MarkItemDirty(ArrayItem)
149           Объявляет — const uint64 ItemIndex64 = &ArrayItem - Array.GetData();
150           Если (ensure((IntFitsIn<int32, uint64>(ItemIndex64))))
153             Вызывает FIrisFastArraySerializerPrivateAccessor::MarkArrayItemDirty(FastArray, static_cast<int32>(ItemIndex64))
158     Иначе
161       Вызывает FastArray.MarkItemDirty(Item)
163       Вызывает FIrisFastArraySerializerPrivateAccessor::MarkArrayItemDirty(FastArray, Index)
```

<a id="sym-1493133"></a>

## UE::Net::TIrisFastArrayEditor::Add

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 173 · function

```
void UE::Net::TIrisFastArrayEditor::Add(const FastArrayItemType & ItemEntry)
```

AST · строки 173–178

```
175 Объявляет — FastArrayItemArrayType& ItemArray = FastArray.GetItemArray();
176 Объявляет — int32 Idx = ItemArray.Add(ItemEntry);
177 Вызывает MarkItemDirty(ItemArray.GetData()[Idx])
```

<a id="sym-1493134"></a>

## UE::Net::TIrisFastArrayEditor::Edit

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 181 · function

```
TIrisFastArrayEditor<FastArrayType>::FastArrayItemType & UE::Net::TIrisFastArrayEditor::Edit(int32 ItemIdx)
```

Границы Ctags · строки 181–186

```
183 Объявляет — FastArrayItemType& Item = FastArray.GetItemArray()[ItemIdx];
184 Вызывает MarkItemDirty(Item)
185 Возвращает Item
```

<a id="sym-1493135"></a>

## UE::Net::TIrisFastArrayEditor::Remove

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 189 · function

```
void UE::Net::TIrisFastArrayEditor::Remove(int32 ItemIdx)
```

AST · строки 189–208

```
191 Объявляет — FastArrayItemArrayType& ItemArray = FastArray.GetItemArray();
193 Если (ItemIdx >= 0 && ItemArray.Num() > ItemIdx)
196   Вызывает ItemArray.RemoveAt(ItemIdx)
197   Вызывает MarkArrayDirty()
199   Если (ItemIdx < ItemArray.Num())
201     Объявляет — const FReplicationStateHeader& Header = FIrisFastArraySerializerPrivateAccessor::GetReplicationStateHeader(FastArray);
202     Если (Header.IsBound())
204       Вызывает FIrisFastArraySerializerPrivateAccessor::MarkAllArrayItemsDirty(FastArray, ItemIdx)
```

<a id="sym-1493136"></a>

## UE::Net::TIrisFastArrayEditor::RemoveAtSwap

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 211 · function

```
void UE::Net::TIrisFastArrayEditor::RemoveAtSwap(int32 ItemIdx)
```

AST · строки 211–229

```
213 Объявляет — FastArrayItemArrayType& ItemArray = FastArray.GetItemArray();
215 Если (ItemIdx >= 0 && ItemArray.Num() > ItemIdx)
217   Вызывает ItemArray.RemoveAtSwap(ItemIdx)
220   Если (ItemArray.Num() != 0)
222     Вызывает MarkItemDirty(ItemIdx)
224   Иначе
226     Вызывает MarkArrayDirty()
```

<a id="sym-1493137"></a>

## UE::Net::TIrisFastArrayEditor::Empty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/Private/IrisFastArraySerializerInternal.h, строка 232 · function

```
void UE::Net::TIrisFastArrayEditor::Empty()
```

AST · строки 232–236

```
234 Вызывает FastArray.GetItemArray().Empty()
235 Вызывает MarkArrayDirty()
```

<a id="sym-1493138"></a>

## UE::Net::IsDeclaredType

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 37 · function

```
decltype(sizeof (StructName)) UE::Net::IsDeclaredType(StructName *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-1493139"></a>

## UE::Net::IsDeclaredType

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 42 · function

```
auto UE::Net::IsDeclaredType(void *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1493140"></a>

## UE::Net::FPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 54 · function

```
const FFieldClass * UE::Net::FPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–54

```
54 Возвращает nullptr
```

<a id="sym-1493141"></a>

## UE::Net::FPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 55 · function

```
bool UE::Net::FPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-1493142"></a>

## UE::Net::FPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 56 · function

```
const FNetSerializer * UE::Net::FPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–56

```
56 Возвращает nullptr
```

<a id="sym-1493143"></a>

## UE::Net::FPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 57 · function

```
bool UE::Net::FPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1493144"></a>

## UE::Net::FPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 58 · function

```
const FNetSerializerConfig * UE::Net::FPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–58

```
58 Возвращает nullptr
```

<a id="sym-1493145"></a>

## UE::Net::FPropertyNetSerializerInfo::GetCreateAndRegisterReplicationFragmentFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 60 · function

```
CreateAndRegisterReplicationFragmentFunc UE::Net::FPropertyNetSerializerInfo::GetCreateAndRegisterReplicationFragmentFunction() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-1493146"></a>

## UE::Net::FPropertyNetSerializerInfo::IsSupportedStruct

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 62 · function

```
bool UE::Net::FPropertyNetSerializerInfo::IsSupportedStruct(FName InStructName) const
```

Результат определяет оператор == для левого операнда StructName и правого операнда InStructName.

AST · строки 62–65

```
64 Возвращает StructName == InStructName
```

<a id="sym-1493147"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Register

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 79 · prototype

```
void UE::Net::FPropertyNetSerializerInfoRegistry::Register(const FPropertyNetSerializerInfo * Info)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488453)

Комментарий исходника

```
Register FPropertyNetSerializerInfo in the registry
```

<a id="sym-1493148"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Unregister

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 80 · prototype

```
void UE::Net::FPropertyNetSerializerInfoRegistry::Unregister(const FPropertyNetSerializerInfo * Info)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488454)

<a id="sym-1493149"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Reset

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 83 · prototype

```
void UE::Net::FPropertyNetSerializerInfoRegistry::Reset()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488456)

Комментарий исходника

```
Reset the registry
```

<a id="sym-1493150"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::Freeze

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 86 · prototype

```
void UE::Net::FPropertyNetSerializerInfoRegistry::Freeze()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488457)

Комментарий исходника

```
Sort entries in registry on property type
```

<a id="sym-1493151"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::FindSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 89 · prototype

```
const FPropertyNetSerializerInfo * UE::Net::FPropertyNetSerializerInfoRegistry::FindSerializerInfo(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488486)

Комментарий исходника

```
Find the FPropertyNetSerializerInfo for the provided property
```

<a id="sym-1493152"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 92 · prototype

```
const FPropertyNetSerializerInfo * UE::Net::FPropertyNetSerializerInfoRegistry::FindStructSerializerInfo(const FName Name)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488488)

Комментарий исходника

```
Find StructSerializerInfo by name for non property based serialization
```

<a id="sym-1493153"></a>

## UE::Net::FPropertyNetSerializerInfoRegistry::GetNopNetSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 101 · prototype

```
const FPropertyNetSerializerInfo * UE::Net::FPropertyNetSerializerInfoRegistry::GetNopNetSerializerInfo()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488490)

Комментарий исходника

```
Get NopNetSerializerInfo. For when you want to use the NopNetSerializer. An example
could be that you want to give a system access to some meta data that should not be
replicated.

@see FNopNetSerializerConfig
```

<a id="sym-1493154"></a>

## UE::Net::TSimplePropertyNetSerializerInfo::TSimplePropertyNetSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 121 · function

```
UE::Net::TSimplePropertyNetSerializerInfo::TSimplePropertyNetSerializerInfo(const FNetSerializer & InSerializer)
```

AST · строки 121–121

```
121 Инициализирует — : Serializer(InSerializer)
121 Пустое тело функции.
```

<a id="sym-1493155"></a>

## UE::Net::TSimplePropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 122 · function

```
const FFieldClass * UE::Net::TSimplePropertyNetSerializerInfo::GetPropertyTypeClass() const
```

Возвращает результат T::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает T::StaticClass()
```

<a id="sym-1493156"></a>

## UE::Net::TSimplePropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 123 · function

```
const FNetSerializer * UE::Net::TSimplePropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

Применяет унарный оператор & к Serializer и возвращает результат.

AST · строки 123–123

```
123 Возвращает &Serializer
```

<a id="sym-1493157"></a>

## UE::Net::TSimplePropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 124 · function

```
FNetSerializerConfig * UE::Net::TSimplePropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 124–124

```
124 Возвращает new (NetSerializerConfigBuffer) ConfigType
```

<a id="sym-1493158"></a>

## UE::Net::FNamedStructPropertyNetSerializerInfo::FNamedStructPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 132 · function

```
UE::Net::FNamedStructPropertyNetSerializerInfo::FNamedStructPropertyNetSerializerInfo(const FName InPropertyFName,const FNetSerializer & InSerializer)
```

AST · строки 132–136

```
133 Инициализирует — : Super(InSerializer)
135 Записывает в StructName значение InPropertyFName
```

<a id="sym-1493159"></a>

## UE::Net::FNamedStructPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 138 · function

```
bool UE::Net::FNamedStructPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

AST · строки 138–142

```
140 Объявляет — const FStructProperty* StructProp = CastFieldChecked<const FStructProperty>(Property);
141 Возвращает IsSupportedStruct(StructProp->Struct->GetFName())
```

<a id="sym-1493160"></a>

## UE::Net::FNamedStructPropertyNetSerializerInfo::GetCreateAndRegisterReplicationFragmentFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 144 · function

```
CreateAndRegisterReplicationFragmentFunc UE::Net::FNamedStructPropertyNetSerializerInfo::GetCreateAndRegisterReplicationFragmentFunction() const
```

AST · строки 144–147

```
146 Возвращает CreateAndRegisterReplicationFragmentFunction
```

<a id="sym-1493161"></a>

## UE::Net::FNamedStructPropertyNetSerializerInfo::SetCreateAndRegisterReplicationFragmentFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 149 · function

```
void UE::Net::FNamedStructPropertyNetSerializerInfo::SetCreateAndRegisterReplicationFragmentFunction(CreateAndRegisterReplicationFragmentFunc InCreateAndRegisterReplicationFragmentFunction)
```

Выполняет присваивание CreateAndRegisterReplicationFragmentFunction из InCreateAndRegisterReplicationFragmentFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в CreateAndRegisterReplicationFragmentFunction значение InCreateAndRegisterReplicationFragmentFunction
```

<a id="sym-1493162"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::FLastResortPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 171 · prototype

```
UE::Net::FLastResortPropertyNetSerializerInfo::FLastResortPropertyNetSerializerInfo()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493163"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::FLastResortPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 172 · prototype

```
UE::Net::FLastResortPropertyNetSerializerInfo::FLastResortPropertyNetSerializerInfo(const FLastResortPropertyNetSerializerUserOptions & UserOptions)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488477)

<a id="sym-1493164"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 174 · prototype

```
const FFieldClass * UE::Net::FLastResortPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488478)

<a id="sym-1493165"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 175 · prototype

```
bool UE::Net::FLastResortPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488479)

<a id="sym-1493166"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::GetNetSerializer

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 176 · prototype

```
const FNetSerializer * UE::Net::FLastResortPropertyNetSerializerInfo::GetNetSerializer(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488480)

<a id="sym-1493167"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 177 · prototype

```
bool UE::Net::FLastResortPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488481)

<a id="sym-1493168"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 178 · prototype

```
FNetSerializerConfig * UE::Net::FLastResortPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488482)

<a id="sym-1493169"></a>

## UE::Net::FLastResortPropertyNetSerializerInfo::GetCreateAndRegisterReplicationFragmentFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 180 · function

```
CreateAndRegisterReplicationFragmentFunc UE::Net::FLastResortPropertyNetSerializerInfo::GetCreateAndRegisterReplicationFragmentFunction() const
```

AST · строки 180–183

```
182 Возвращает CreateAndRegisterReplicationFragmentFunction
```

<a id="sym-1493170"></a>

## UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::FNamedStructLastResortPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 197 · function

```
UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::FNamedStructLastResortPropertyNetSerializerInfo(const FName InPropertyFName)
```

AST · строки 197–201

```
198 Инициализирует — : FLastResortPropertyNetSerializerInfo()
200 Записывает в StructName значение InPropertyFName
```

<a id="sym-1493171"></a>

## UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::FNamedStructLastResortPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 203 · function

```
UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::FNamedStructLastResortPropertyNetSerializerInfo(const FName InPropertyFName,const FLastResortPropertyNetSerializerUserOptions & UserOptions)
```

AST · строки 203–207

```
204 Инициализирует — : FLastResortPropertyNetSerializerInfo(UserOptions)
206 Записывает в StructName значение InPropertyFName
```

<a id="sym-1493172"></a>

## UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::GetPropertyTypeClass

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 209 · prototype

```
const FFieldClass * UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::GetPropertyTypeClass() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488484)

<a id="sym-1493173"></a>

## UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::IsSupported

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 210 · prototype

```
bool UE::Net::FNamedStructLastResortPropertyNetSerializerInfo::IsSupported(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488485)

<a id="sym-1493174"></a>

## UE::Net::ValidateForwardingNetSerializerTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyNetSerializerInfoRegistry.h, строка 214 · prototype

```
void UE::Net::ValidateForwardingNetSerializerTraits(const FNetSerializer * Serializer,EReplicationStateTraits UsedReplicationStateTraits)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488491)

Комментарий исходника

```
Issue fatal error if matching trait found in UsedReplicationStateTraits is not set for the Serializer.
```

<a id="sym-1493175"></a>

## UE::Net::FPropertyReplicationState::FPropertyReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 28 · prototype

```
UE::Net::FPropertyReplicationState::FPropertyReplicationState(const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488494)

Комментарий исходника

```
Construct a new state, StateBuffer will be allocated and constructed according to data in the descriptor
```

<a id="sym-1493176"></a>

## UE::Net::FPropertyReplicationState::FPropertyReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 31 · prototype

```
UE::Net::FPropertyReplicationState::FPropertyReplicationState(const FReplicationStateDescriptor * Descriptor,uint8 * InStateBuffer)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488493)

Комментарий исходника

```
Construct a new state, using already constructed state in InStateBuffer
```

<a id="sym-1493177"></a>

## UE::Net::FPropertyReplicationState::~FPropertyReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 33 · prototype

```
UE::Net::FPropertyReplicationState::~FPropertyReplicationState()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488497)

<a id="sym-1493178"></a>

## UE::Net::FPropertyReplicationState::FPropertyReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 36 · prototype

```
UE::Net::FPropertyReplicationState::FPropertyReplicationState(const FPropertyReplicationState & Other)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488495)

Комментарий исходника

```
Copy constructor, will not copy internal data
```

<a id="sym-1493179"></a>

## UE::Net::FPropertyReplicationState::operator =

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 43 · prototype

```
FPropertyReplicationState & UE::Net::FPropertyReplicationState::operator =(const FPropertyReplicationState & Other)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488496)

Комментарий исходника

```
Assignment operator, it is debatable if this should be provided or not.
if we are copying to a bound state we will perform a Set which will do a full property compare to properly update dirtiness
if we are copying to a loose state we will just to a copy of all properties contained in the state, changemask will also be copied
```

<a id="sym-1493180"></a>

## UE::Net::FPropertyReplicationState::Set

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 46 · prototype

```
void UE::Net::FPropertyReplicationState::Set(const FPropertyReplicationState & Other)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488505)

Комментарий исходника

```
Set from Other this will update dirtiness by comparing all properties
```

<a id="sym-1493181"></a>

## UE::Net::FPropertyReplicationState::IsValid

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 51 · prototype

```
bool UE::Net::FPropertyReplicationState::IsValid() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488498)

Комментарий исходника

```
Either StateBuffer is initialized and owned by this instance, or we have been injected with a state from the network system
A default constructed state is not valid
```

<a id="sym-1493182"></a>

## UE::Net::FPropertyReplicationState::SetPropertyValue

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 64 · prototype

```
void UE::Net::FPropertyReplicationState::SetPropertyValue(uint32 Index,const void * SrcValue)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488507)

Комментарий исходника

```
Set the value at the provided Index, 
The UProperty is looked up from the descriptor using the index, if the value differs the statemask is updated
Mostly intended for test code
Normal use of this class is through the poll layer
TODO: It would be nice if we could provide some validation on property types
```

<a id="sym-1493183"></a>

## UE::Net::FPropertyReplicationState::GetPropertyValue

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 71 · prototype

```
void UE::Net::FPropertyReplicationState::GetPropertyValue(uint32 Index,void * DstValue) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488509)

Комментарий исходника

```
Retrieve the value at the provided Index by writing it to DstValue. 
The property is looked up from the descriptor using the index.
Mostly intended for test code. Normal use of this class is through the poll layer.
```

<a id="sym-1493184"></a>

## UE::Net::FPropertyReplicationState::IsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 74 · prototype

```
bool UE::Net::FPropertyReplicationState::IsDirty(uint32 Index) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488512)

Комментарий исходника

```
Is the property at the given index dirty, for properties with multiple bits in the statemask this will return true if any of those bits are set
```

<a id="sym-1493185"></a>

## UE::Net::FPropertyReplicationState::MarkDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 77 · prototype

```
void UE::Net::FPropertyReplicationState::MarkDirty(uint32 Index)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488510)

Комментарий исходника

```
Explicitly mark the property at the given Index as dirty, for properties with multiple bits in the statemask this will mark all bits dirty
```

<a id="sym-1493186"></a>

## UE::Net::FPropertyReplicationState::PollPropertyReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 88 · prototype

```
bool UE::Net::FPropertyReplicationState::PollPropertyReplicationState(const void * RESTRICT SrcData)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488514)

Комментарий исходника

```
Poll src data from properties in SrcData, where SrcData is a UClass/UStruct containing properties.
Compare and update representation in DstStateBuffer and update ChangeMask. This is currently used to track and update dirtiness for the properties.
@return True if any state is dirty, false if not.
@todo This requires some thought as the property offset we get in all are expressed from the base, but we do generate descriptors for all parts of the inheritance chain.
Do we carry around the base pointer or should we recalculate the offsets when we build the descriptor
```

<a id="sym-1493187"></a>

## UE::Net::FPropertyReplicationState::PollPushBasedPropertyReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 105 · prototype

```
bool UE::Net::FPropertyReplicationState::PollPushBasedPropertyReplicationState(const void * RESTRICT SrcData,const FPollParameters & PollParameters)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488515)

Комментарий исходника

```
Partial poll src data from properties in SrcData based on the state of the inlined per member pollmask
non-pushbased properties are always polled, 
Compare and update representation in DstStateBuffer and update ChangeMask. This is currently used to track and update dirtiness for the properties.
@SrcData is a UClass/UStruct containing properties.
@return True if any state is dirty, false if not.
@todo This requires some thought as the property offset we get in all are expressed from the base, but we do generate descriptors for all parts of the inheritance chain.
Do we carry around the base pointer or should we recalculate the offsets when we build the descriptor
```

<a id="sym-1493188"></a>

## UE::Net::FPropertyReplicationState::StoreCurrentPropertyReplicationStateForRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 110 · prototype

```
bool UE::Net::FPropertyReplicationState::StoreCurrentPropertyReplicationStateForRepNotifies(const void * RESTRICT SrcData,const FPropertyReplicationState * NewStateToBeApplied)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488516)

Комментарий исходника

```
Certain rep notifies requires the current state to be stored before we overwrite it, this method will copy property values from src data, , where SrcData is a UClass/UStruct containing properties
if the property is marked as dirty in NewStateToBeApplied
```

<a id="sym-1493189"></a>

## UE::Net::FPropertyReplicationState::PushPropertyReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 113 · prototype

```
void UE::Net::FPropertyReplicationState::PushPropertyReplicationState(const UObject * Owner,void * RESTRICT DstData,bool bPushAll=false) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488517)

Комментарий исходника

```
Push received state data to properties in DstData buffer. Note: DstData is a UClass/UStruct containing properties. Updates representation in DstStateBuffer and mark destination properties as dirty if updated.
```

<a id="sym-1493190"></a>

## UE::Net::FPropertyReplicationState::PollObjectReferences

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 121 · prototype

```
bool UE::Net::FPropertyReplicationState::PollObjectReferences(const void * RESTRICT SrcData)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488519)

Комментарий исходника

```
Poll data from object referencing properties in SrcData, Note: SrcData is a UObject containing properties.
Behaves like PollPropertyReplicationState when it comes to dirtiness and such.
@return True if any state is dirty, false if not.
```

<a id="sym-1493191"></a>

## UE::Net::FPropertyReplicationState::CopyDirtyProperties

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 126 · prototype

```
void UE::Net::FPropertyReplicationState::CopyDirtyProperties(const FPropertyReplicationState & Other)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488518)

Комментарий исходника

```
Copy dirty properties from the other state including changemask
```

<a id="sym-1493192"></a>

## UE::Net::FPropertyReplicationState::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 141 · prototype

```
void UE::Net::FPropertyReplicationState::CallRepNotifies(void * RESTRICT DstData,const FCallRepNotifiesParameters & Params) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488520)

Комментарий исходника

```
Invoke repnotifies for all dirty members
```

<a id="sym-1493193"></a>

## UE::Net::FPropertyReplicationState::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 142 · prototype

```
void UE::Net::FPropertyReplicationState::CallRepNotifies(void * RESTRICT DstData,const FPropertyReplicationState * PreviousState,bool bIsInit) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493209)

<a id="sym-1493194"></a>

## UE::Net::FPropertyReplicationState::ToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 145 · prototype

```
FString UE::Net::FPropertyReplicationState::ToString(bool bIncludeAll=true) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488522)

Комментарий исходника

```
Debug output state to FString
```

<a id="sym-1493195"></a>

## UE::Net::FPropertyReplicationState::ToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 148 · prototype

```
const TCHAR * UE::Net::FPropertyReplicationState::ToString(FStringBuilderBase & StringBuilder,bool bIncludeAll=true) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488521)

Комментарий исходника

```
Debug output state to StringBuilder
```

<a id="sym-1493196"></a>

## UE::Net::FPropertyReplicationState::GetReplicationStateDescriptor

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 150 · function

```
const FReplicationStateDescriptor * UE::Net::FPropertyReplicationState::GetReplicationStateDescriptor() const
```

AST · строки 150–150

```
150 Возвращает ReplicationStateDescriptor
```

<a id="sym-1493197"></a>

## UE::Net::FPropertyReplicationState::GetStateBuffer

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 151 · function

```
uint8 * UE::Net::FPropertyReplicationState::GetStateBuffer() const
```

AST · строки 151–151

```
151 Возвращает StateBuffer
```

<a id="sym-1493198"></a>

## UE::Net::FPropertyReplicationState::MarkArrayDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 155 · prototype

```
void UE::Net::FPropertyReplicationState::MarkArrayDirty(uint32 Index)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488513)

Комментарий исходника

```
Explicitly mark an array at the given Index as dirty. It will not mark element changemask bits as dirty.
```

<a id="sym-1493199"></a>

## UE::Net::FPropertyReplicationState::IsCustomConditionEnabled

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 174 · prototype

```
bool UE::Net::FPropertyReplicationState::IsCustomConditionEnabled(uint32 Index) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488523)

Комментарий исходника

```
If state has custom conditionals then this function will check whether the condition is enabled or not.
If state doesn't have custom conditionals it will return true.
```

<a id="sym-1493200"></a>

## UE::Net::FPropertyReplicationState::IsDirtyForPolling

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 179 · prototype

```
bool UE::Net::FPropertyReplicationState::IsDirtyForPolling() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488500)

Комментарий исходника

```
Returns true if state is marked dirty for polling
```

<a id="sym-1493201"></a>

## UE::Net::FPropertyReplicationState::IsDirtyForPolling

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 183 · prototype

```
bool UE::Net::FPropertyReplicationState::IsDirtyForPolling(uint32 Index) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488511)

Комментарий исходника

```
Returns true if member should be polled, returns true if memberpollmask is dirty or if changemask is dirty.
```

<a id="sym-1493202"></a>

## UE::Net::FPropertyReplicationState::IsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 186 · prototype

```
bool UE::Net::FPropertyReplicationState::IsDirty() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488501)

Комментарий исходника

```
Returns true if changemask or header of the state is marked dirty
```

<a id="sym-1493203"></a>

## UE::Net::FPropertyReplicationState::IsInitState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 187 · prototype

```
bool UE::Net::FPropertyReplicationState::IsInitState() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488499)

<a id="sym-1493204"></a>

## UE::Net::FPropertyReplicationState::ConstructStateInternal

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 188 · prototype

```
void UE::Net::FPropertyReplicationState::ConstructStateInternal()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488502)

<a id="sym-1493205"></a>

## UE::Net::FPropertyReplicationState::DestructStateInternal

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 189 · prototype

```
void UE::Net::FPropertyReplicationState::DestructStateInternal()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488503)

<a id="sym-1493206"></a>

## UE::Net::FPropertyReplicationState::InjectState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 190 · prototype

```
void UE::Net::FPropertyReplicationState::InjectState(const FReplicationStateDescriptor * Descriptor,uint8 * InStateBuffer)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488504)

<a id="sym-1493207"></a>

## UE::Net::FPropertyReplicationState::PollPropertyValue

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 191 · prototype

```
void UE::Net::FPropertyReplicationState::PollPropertyValue(uint32 Index,const void * SrcValue)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488506)

<a id="sym-1493208"></a>

## UE::Net::FPropertyReplicationState::PushPropertyValue

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 192 · prototype

```
void UE::Net::FPropertyReplicationState::PushPropertyValue(uint32 Index,void * DstValue) const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488508)

<a id="sym-1493209"></a>

## UE::Net::FPropertyReplicationState::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/PropertyReplicationState.h, строка 199 · function

```
void UE::Net::FPropertyReplicationState::CallRepNotifies(void * RESTRICT DstData,const FPropertyReplicationState * PreviousState,bool bIsInit) const
```

AST · строки 199–206

```
201 Объявляет — FCallRepNotifiesParameters Params;
203 Записывает в Params.PreviousState значение PreviousState
204 Записывает в Params.bIsInit значение bIsInit
205 Вызывает CallRepNotifies(DstData, Params)
```

<a id="sym-1493210"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 53 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(EReplicationStateMemberTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1493211"></a>

## UE::Net::FNetReferenceInfo::FNetReferenceInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 92 · function

```
UE::Net::FNetReferenceInfo::FNetReferenceInfo()
```

AST · строки 92–92

```
92 Инициализирует — : ResolveType(Invalid), Padding(0)
92 Пустое тело функции.
```

<a id="sym-1493212"></a>

## UE::Net::FNetReferenceInfo::FNetReferenceInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 93 · function

```
UE::Net::FNetReferenceInfo::FNetReferenceInfo(FNetReferenceInfo::EResolveType InResolveType)
```

AST · строки 93–93

```
93 Инициализирует — : ResolveType(InResolveType), Padding(0)
93 Пустое тело функции.
```

<a id="sym-1493213"></a>

## UE::Net::FReplicationStateIdentifier::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 122 · function

```
bool UE::Net::FReplicationStateIdentifier::operator ==(const FReplicationStateIdentifier & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 122–122

```
122 Возвращает Value == Other.Value
```

<a id="sym-1493214"></a>

## UE::Net::FReplicationStateIdentifier::operator <

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 123 · function

```
bool UE::Net::FReplicationStateIdentifier::operator <(const FReplicationStateIdentifier & Other) const
```

Результат определяет оператор < для левого операнда Value и правого операнда Other.Value.

AST · строки 123–123

```
123 Возвращает Value < Other.Value
```

<a id="sym-1493215"></a>

## UE::Net::FReplicationStateIdentifier::operator !=

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 124 · function

```
bool UE::Net::FReplicationStateIdentifier::operator !=(const FReplicationStateIdentifier & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 124–124

```
124 Возвращает Value != Other.Value
```

<a id="sym-1493216"></a>

## UE::Net::GetTypeHash

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 127 · function

```
uint32 UE::Net::GetTypeHash(const FReplicationStateIdentifier & Identifier)
```

AST · строки 127–130

```
129 Возвращает ::GetTypeHash(Identifier.Value)
```

<a id="sym-1493217"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 188 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(EReplicationStateTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1493218"></a>

## UE::Net::FReplicationStateDescriptor::AddRef

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 201 · prototype

```
void UE::Net::FReplicationStateDescriptor::AddRef() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488526)

Комментарий исходника

```
RefCounting required for runtime created descriptors
```

<a id="sym-1493219"></a>

## UE::Net::FReplicationStateDescriptor::Release

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 202 · prototype

```
void UE::Net::FReplicationStateDescriptor::Release() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488527)

<a id="sym-1493220"></a>

## UE::Net::FReplicationStateDescriptor::IsInitState

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 204 · function

```
bool UE::Net::FReplicationStateDescriptor::IsInitState() const
```

Возвращает результат EnumHasAnyFlags с аргументами Traits, EReplicationStateTraits::InitOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает EnumHasAnyFlags(Traits, EReplicationStateTraits::InitOnly)
```

<a id="sym-1493221"></a>

## UE::Net::FReplicationStateDescriptor::HasObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 205 · function

```
bool UE::Net::FReplicationStateDescriptor::HasObjectReference() const
```

Возвращает результат EnumHasAnyFlags с аргументами Traits, EReplicationStateTraits::HasObjectReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает EnumHasAnyFlags(Traits, EReplicationStateTraits::HasObjectReference)
```

<a id="sym-1493222"></a>

## UE::Net::FReplicationStateDescriptor::GetChangeMaskOffset

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 207 · function

```
uint32 UE::Net::FReplicationStateDescriptor::GetChangeMaskOffset() const
```

AST · строки 207–207

```
207 Возвращает ChangeMasksExternalOffset
```

<a id="sym-1493223"></a>

## UE::Net::FReplicationStateDescriptor::GetConditionalChangeMaskOffset

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 208 · function

```
uint32 UE::Net::FReplicationStateDescriptor::GetConditionalChangeMaskOffset() const
```

AST · строки 208–208

```
208 Возвращает ChangeMasksExternalOffset + 4U*((ChangeMaskBitCount + 31)/32)
```

<a id="sym-1493224"></a>

## UE::Net::FReplicationStateDescriptor::GetMemberPollMaskOffset

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 209 · function

```
uint32 UE::Net::FReplicationStateDescriptor::GetMemberPollMaskOffset() const
```

AST · строки 209–209

```
209 Возвращает GetConditionalChangeMaskOffset() + (EnumHasAnyFlags(Traits, EReplicationStateTraits::HasLifetimeConditionals) ? (4U*((ChangeMaskBitCount + 31)/32)) : 0U)
```

<a id="sym-1493225"></a>

## UE::Net::DescribeReplicationDescriptor

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptor.h, строка 282 · prototype

```
void UE::Net::DescribeReplicationDescriptor(FString & OutString,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488525)

<a id="sym-1493226"></a>

## UE::Net::FReplicationStateDescriptorBuilder::FParameters::FParameters

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorBuilder.h, строка 25 · prototype

```
UE::Net::FReplicationStateDescriptorBuilder::FParameters::FParameters()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488648)

<a id="sym-1493227"></a>

## UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorsForClass

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorBuilder.h, строка 62 · prototype

```
SIZE_T UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorsForClass(FResult & OutCreatedDescriptors,UClass * InClass,const FParameters & Parameters=FParameters ())
```

[Разбор связанной реализации](symbols-1489.md#sym-1488651)

Комментарий исходника

```
Create the descriptors from an optional template or the class CDO.

Done by processing reflection information at runtime for existing replicated properties.

Since we want to allow ReplicationStates to be shared as much as possible between different connection we do split them up based on
feature requirements, filtering, conditionals etc. We also keep Init states separate.

If a descriptor registry is provided, the functions below will search the registry before creating a new ReplicationStateDescriptor.
Any created ReplicationStateDescriptor will be registered in the provided registry.

Returns number of states created for the provided class.
```

<a id="sym-1493228"></a>

## UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorForStruct

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorBuilder.h, строка 70 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(const UStruct * InStruct,const FParameters & Parameters=FParameters ())
```

[Разбор связанной реализации](symbols-1489.md#sym-1488649)

Комментарий исходника

```
Create ReplicationStateDescriptor for a struct

If a descriptor registry is provided, the functions below will search the registry before creating a new ReplicationStateDescriptor.
Any new created ReplicationStateDescriptor will be registered in the provided registry.
```

<a id="sym-1493229"></a>

## UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorForFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorBuilder.h, строка 78 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::FReplicationStateDescriptorBuilder::CreateDescriptorForFunction(const UFunction * Function,const FParameters & Parameters=FParameters ())
```

[Разбор связанной реализации](symbols-1489.md#sym-1488650)

Комментарий исходника

```
Create ReplicationStateDescriptor for a function

If a descriptor registry is provided, the function below will search the registry before creating a new ReplicationStateDescriptor.
Any new created ReplicationStateDescriptor will be registered in the provided registry.
```

<a id="sym-1493230"></a>

## UReplicationStateDescriptorConfig::GetSupportsStructNetSerializerList

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorConfig.h, строка 39 · prototype

```
TConstArrayView<FSupportsStructNetSerializerConfig> UReplicationStateDescriptorConfig::GetSupportsStructNetSerializerList() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488655)

<a id="sym-1493231"></a>

## UReplicationStateDescriptorConfig::GetEnsureFullyPushModelClassNames

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorConfig.h, строка 41 · prototype

```
TConstArrayView<FReplicationStateDescriptorClassPushModelConfig> UReplicationStateDescriptorConfig::GetEnsureFullyPushModelClassNames() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488656)

<a id="sym-1493232"></a>

## UReplicationStateDescriptorConfig::EnsureAllClassesAreFullyPushModel

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorConfig.h, строка 43 · prototype

```
bool UReplicationStateDescriptorConfig::EnsureAllClassesAreFullyPushModel() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493234)

<a id="sym-1493233"></a>

## UReplicationStateDescriptorConfig::UReplicationStateDescriptorConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorConfig.h, строка 46 · prototype

```
UReplicationStateDescriptorConfig::UReplicationStateDescriptorConfig()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488654)

<a id="sym-1493234"></a>

## UReplicationStateDescriptorConfig::EnsureAllClassesAreFullyPushModel

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorConfig.h, строка 64 · function

```
bool UReplicationStateDescriptorConfig::EnsureAllClassesAreFullyPushModel() const
```

AST · строки 64–67

```
66 Возвращает bEnsureAllClassesAreFullyPushModel
```

<a id="sym-1493235"></a>

## UE::Net::Private::GetInternalMemberOffset

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorImplementationMacros.h, строка 27 · function

```
uint32 UE::Net::Private::GetInternalMemberOffset(const FReplicationStateMemberDescriptor * MemberDescriptors,const FInternalTypeInfo * InternalTypeInfo,uint32 MemberIndex)
```

AST · строки 27–30

```
29 Возвращает MemberIndex == 0 ? 0u : Align(MemberDescriptors[MemberIndex - 1].InternalMemberOffset + InternalTypeInfo[MemberIndex - 1].Size, InternalTypeInfo[MemberIndex].Alignment)
```

<a id="sym-1493236"></a>

## UE::Net::Private::GetInternalStateSize

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorImplementationMacros.h, строка 33 · function

```
uint32 UE::Net::Private::GetInternalStateSize(const T & MemberDescriptors,const FInternalTypeInfo * InternalTypeInfo)
```

AST · строки 33–43

```
35 Объявляет — const uint32 Count = UE_ARRAY_COUNT(MemberDescriptors);
37 Если (Count == 0)
39   Возвращает 0
42 Возвращает MemberDescriptors[Count - 1].InternalMemberOffset + InternalTypeInfo[Count - 1].Size
```

<a id="sym-1493237"></a>

## UE::Net::Private::GetInternalStateAlignment

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorImplementationMacros.h, строка 46 · function

```
uint16 UE::Net::Private::GetInternalStateAlignment(const T & MemberDescriptors,const FInternalTypeInfo * InternalTypeInfo)
```

AST · строки 46–58

```
48 Объявляет — const uint32 Count = UE_ARRAY_COUNT(MemberDescriptors);
50 Объявляет — uint16 Alignment = 1;
52 Цикл — for (uint32 It = 0; It < Count; ++It)
54   Записывает в Alignment значение FPlatformMath::Max<uint16>(Alignment, static_cast<uint16>(InternalTypeInfo[It].Alignment))
57 Возвращает Alignment
```

<a id="sym-1493238"></a>

## UE::Net::Private::GetMemberChangeMaskSize

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorImplementationMacros.h, строка 61 · function

```
uint32 UE::Net::Private::GetMemberChangeMaskSize(const T & MemberChangeMaskDescriptors)
```

AST · строки 61–65

```
63 Объявляет — constexpr uint32 Count = UE_ARRAY_COUNT(MemberChangeMaskDescriptors);
64 Возвращает Count > 0u ? MemberChangeMaskDescriptors[Count - 1].BitOffset + MemberChangeMaskDescriptors[Count - 1].BitCount : 0u
```

<a id="sym-1493239"></a>

## UE::Net::Private::CalculateWordCountForChangeMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateDescriptorMacros.h, строка 26 · function

```
uint32 UE::Net::Private::CalculateWordCountForChangeMask(const T & ChangeMaskDescriptors)
```

AST · строки 26–30

```
28 Объявляет — const uint32 Index = UE_ARRAY_COUNT(ChangeMaskDescriptors);
29 Возвращает Index == 0u ? 0u : UE::Net::FNetBitArrayView::CalculateRequiredWordCount(ChangeMaskDescriptors[Index - 1u].BitOffset + ChangeMaskDescriptors[Index - 1u].BitCount)
```

<a id="sym-1493240"></a>

## UE::Net::FReplicationStateHeader::FReplicationStateHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 22 · function

```
UE::Net::FReplicationStateHeader::FReplicationStateHeader()
```

AST · строки 22–22

```
22 Инициализирует — : NetHandleId(0), bInitStateIsDirty(0), bStateIsDirty(0)
22 Пустое тело функции.
```

<a id="sym-1493241"></a>

## UE::Net::FReplicationStateHeader::IsBound

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 25 · function

```
bool UE::Net::FReplicationStateHeader::IsBound() const
```

Результат определяет оператор != для левого операнда NetHandleId и правого операнда 0.

AST · строки 25–25

```
25 Возвращает NetHandleId != 0
```

<a id="sym-1493242"></a>

## UE::Net::Private::FReplicationStateHeaderAccessor::GetNetHandleId

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 46 · function

```
uint64 UE::Net::Private::FReplicationStateHeaderAccessor::GetNetHandleId(const FReplicationStateHeader & Header)
```

AST · строки 46–46

```
46 Возвращает Header.NetHandleId
```

<a id="sym-1493243"></a>

## UE::Net::Private::FReplicationStateHeaderAccessor::GetIsInitStateDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 47 · function

```
bool UE::Net::Private::FReplicationStateHeaderAccessor::GetIsInitStateDirty(const FReplicationStateHeader & Header)
```

AST · строки 47–47

```
47 Возвращает Header.bInitStateIsDirty
```

<a id="sym-1493244"></a>

## UE::Net::Private::FReplicationStateHeaderAccessor::GetIsStateDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 48 · function

```
bool UE::Net::Private::FReplicationStateHeaderAccessor::GetIsStateDirty(const FReplicationStateHeader & Header)
```

AST · строки 48–48

```
48 Возвращает Header.bStateIsDirty
```

<a id="sym-1493245"></a>

## UE::Net::Private::FReplicationStateHeaderAccessor::MarkInitStateDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 50 · function

```
void UE::Net::Private::FReplicationStateHeaderAccessor::MarkInitStateDirty(FReplicationStateHeader & Header)
```

Выполняет присваивание Header.bInitStateIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в Header.bInitStateIsDirty значение true
```

<a id="sym-1493246"></a>

## UE::Net::Private::FReplicationStateHeaderAccessor::MarkStateDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 51 · function

```
void UE::Net::Private::FReplicationStateHeaderAccessor::MarkStateDirty(FReplicationStateHeader & Header)
```

Выполняет присваивание Header.bStateIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в Header.bStateIsDirty значение true
```

<a id="sym-1493247"></a>

## UE::Net::Private::FReplicationStateHeaderAccessor::ClearAllStateIsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 54 · function

```
void UE::Net::Private::FReplicationStateHeaderAccessor::ClearAllStateIsDirty(FReplicationStateHeader & Header)
```

AST · строки 54–58

```
56 Записывает в Header.bInitStateIsDirty значение false
57 Записывает в Header.bStateIsDirty значение false
```

<a id="sym-1493248"></a>

## UE::Net::Private::FReplicationStateHeaderAccessor::SetNetHandleId

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 60 · prototype

```
void UE::Net::Private::FReplicationStateHeaderAccessor::SetNetHandleId(FReplicationStateHeader & Header,FNetHandle NetHandle)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493249)

<a id="sym-1493249"></a>

## UE::Net::Private::FReplicationStateHeaderAccessor::SetNetHandleId

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateFwd.h, строка 63 · function

```
void UE::Net::Private::FReplicationStateHeaderAccessor::SetNetHandleId(FReplicationStateHeader & Header,FNetHandle NetHandle)
```

AST · строки 63–71

```
65 Объявляет — const uint64 Id = NetHandle.GetId();
67 Объявляет — static constexpr uint64 LargestId = UE::Net::LargestBitValueForBits(FNetHandle::IdBits);
68 Вызывает ensureMsgf(static_cast<uint64>(Id) < LargestId, TEXT("Setting a NetHandle identifier %llu that cannot be packed into %lld bits (largest value of %llu)."), Id, FNetHandle::IdBits, LargestId)
70 Записывает в Header.NetHandleId значение Id
```

<a id="sym-1493250"></a>

## UE::Net::MarkNetObjectStateHeaderDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateUtil.h, строка 15 · function

```
void UE::Net::MarkNetObjectStateHeaderDirty(FReplicationStateHeader & Header)
```

Передаёт управление Private::FReplicationStateHeaderAccessor::MarkStateDirty с аргументами Header. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Private::FReplicationStateHeaderAccessor::MarkStateDirty(Header)
```

<a id="sym-1493251"></a>

## UE::Net::Private::GetReplicationStateHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateUtil.h, строка 28 · function

```
UE::Net::FReplicationStateHeader & UE::Net::Private::GetReplicationStateHeader(void * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

Границы Ctags · строки 28–33

```
31 Объявляет — const SIZE_T ReplicationStateHeaderOffset = (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsNativeFastArrayReplicationState) ? SIZE_T(Descriptor->ChangeMasksExternalOffset - sizeof(FReplicationStateHeader)) : SIZE_T(0));
32 Возвращает *reinterpret_cast<UE::Net::FReplicationStateHeader*>(reinterpret_cast<uint8*>(StateBuffer) + ReplicationStateHeaderOffset)
```

<a id="sym-1493252"></a>

## UE::Net::Private::IsReplicationStateBound

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateUtil.h, строка 35 · function

```
bool UE::Net::Private::IsReplicationStateBound(void * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 35–38

```
37 Возвращает GetReplicationStateHeader(StateBuffer, Descriptor).IsBound()
```

<a id="sym-1493253"></a>

## UE::Net::Private::GetMemberChangeMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateUtil.h, строка 43 · function

```
FNetBitArrayView UE::Net::Private::GetMemberChangeMask(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 43–46

```
45 Возвращает FNetBitArrayView((FNetBitArrayView::StorageWordType*)(StateBuffer + Descriptor->GetChangeMaskOffset()), Descriptor->ChangeMaskBitCount, FNetBitArrayView::NoResetNoValidate)
```

<a id="sym-1493254"></a>

## UE::Net::Private::GetMemberConditionalChangeMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateUtil.h, строка 51 · function

```
FNetBitArrayView UE::Net::Private::GetMemberConditionalChangeMask(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 51–54

```
53 Возвращает FNetBitArrayView((FNetBitArrayView::StorageWordType*)(StateBuffer + Descriptor->GetConditionalChangeMaskOffset()), Descriptor->ChangeMaskBitCount, FNetBitArrayView::NoResetNoValidate)
```

<a id="sym-1493255"></a>

## UE::Net::Private::GetMemberPollMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateUtil.h, строка 59 · function

```
FNetBitArrayView UE::Net::Private::GetMemberPollMask(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 59–62

```
61 Возвращает FNetBitArrayView((FNetBitArrayView::StorageWordType*)(StateBuffer + Descriptor->GetMemberPollMaskOffset()), Descriptor->MemberCount, FNetBitArrayView::NoResetNoValidate)
```

<a id="sym-1493256"></a>

## UE::Net::Private::ResetMemberPollMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateUtil.h, строка 67 · function

```
void UE::Net::Private::ResetMemberPollMask(uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 67–70

```
69 Вызывает FNetBitArrayView((FNetBitArrayView::StorageWordType*)(StateBuffer + Descriptor->GetMemberPollMaskOffset()), Descriptor->MemberCount, FNetBitArrayView::ResetOnInit)
```

<a id="sym-1493257"></a>

## UE::Net::Private::MarkDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationState/ReplicationStateUtil.h, строка 76 · function

```
void UE::Net::Private::MarkDirty(UE::Net::FReplicationStateHeader & InternalState,FNetBitArrayView & MemberChangeMask,const FReplicationStateMemberChangeMaskDescriptor & ChangeMaskInfo)
```

AST · строки 76–88

```
81 Если (InternalState.IsBound() && !MemberChangeMask.GetBit(ChangeMaskInfo.BitOffset))
83   Вызывает FReplicationStateHeaderAccessor::MarkStateDirty(InternalState)
84   Вызывает MarkNetObjectStateHeaderDirty(InternalState)
87 Вызывает MemberChangeMask.SetBits(ChangeMaskInfo.BitOffset, ChangeMaskInfo.BitCount)
```

<a id="sym-1493258"></a>

## FChunkedDataStreamExportWriteScope::FChunkedDataStreamExportWriteScope

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 23 · prototype

```
FChunkedDataStreamExportWriteScope::FChunkedDataStreamExportWriteScope(UChunkedDataStream * DataStream)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488963)

<a id="sym-1493259"></a>

## FChunkedDataStreamExportWriteScope::GetPackageMap

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 24 · prototype

```
UIrisObjectReferencePackageMap * FChunkedDataStreamExportWriteScope::GetPackageMap()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488964)

<a id="sym-1493260"></a>

## FChunkedDataStreamExportReadScope::FChunkedDataStreamExportReadScope

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 34 · prototype

```
FChunkedDataStreamExportReadScope::FChunkedDataStreamExportReadScope(UChunkedDataStream * DataStream)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488965)

<a id="sym-1493261"></a>

## FChunkedDataStreamExportReadScope::GetPackageMap

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 35 · prototype

```
UIrisObjectReferencePackageMap * FChunkedDataStreamExportReadScope::GetPackageMap()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488966)

<a id="sym-1493262"></a>

## UChunkedDataStream::EnqueuePayload

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 64 · prototype

```
bool UChunkedDataStream::EnqueuePayload(const TSharedPtr<TArray64<uint8>> & Payload)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488950)

Комментарий исходника

```
Enqueue Payload for sending,
Object References written to the payload by using the PackageMap associated with the DataStream will be appended to the payload.
@param Payload SharedPtr to Payload to send, The DataStream will hold a shared reference until the transfer is complete.
@return false if SendBuffer is full
```

<a id="sym-1493263"></a>

## UChunkedDataStream::DispatchReceivedPayload

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 71 · prototype

```
EDispatchResult UChunkedDataStream::DispatchReceivedPayload(TFunctionRef<void (TConstArrayView64<uint8>)> DispatchPayloadFunction)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488959)

Комментарий исходника

```
Dispatch received Payload
Object References can be read from the payload through the PackageMap associated with the DataStream.
@param DispatchDataChunkFunction Reference to TFunction to process Payload.
```

<a id="sym-1493264"></a>

## UChunkedDataStream::DispatchReceivedPayloads

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 78 · prototype

```
EDispatchResult UChunkedDataStream::DispatchReceivedPayloads(TFunctionRef<void (TConstArrayView64<uint8>)> DispatchPayloadFunction)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488958)

Комментарий исходника

```
Dispatch all received Payloads
Object References can be read from the payload through the PackageMap associated with the DataStream.
@param DispatchDataChunkFunction Reference to TFunction to process Payload.
```

<a id="sym-1493265"></a>

## UChunkedDataStream::GetNumReceivedPayloadsPendingDispatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 81 · prototype

```
uint32 UChunkedDataStream::GetNumReceivedPayloadsPendingDispatch() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488960)

Комментарий исходника

```
Get the number of received payloads that are ready for dispatch
```

<a id="sym-1493266"></a>

## UChunkedDataStream::GetPackageMap

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 84 · prototype

```
UIrisObjectReferencePackageMap * UChunkedDataStream::GetPackageMap()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488961)

Комментарий исходника

```
Get UIrisObjectReferencePackageMap associated with the DataStream
```

<a id="sym-1493267"></a>

## UChunkedDataStream::GetPackageMap

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 85 · prototype

```
const UIrisObjectReferencePackageMap * UChunkedDataStream::GetPackageMap() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488962)

<a id="sym-1493268"></a>

## UChunkedDataStream::GetQueuedByteCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 88 · prototype

```
uint32 UChunkedDataStream::GetQueuedByteCount() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488967)

Комментарий исходника

```
Get number of payload bytes that is yet to be acknowledged
```

<a id="sym-1493269"></a>

## UChunkedDataStream::SetMaxUndispatchedPayloadBytes

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 94 · prototype

```
void UChunkedDataStream::SetMaxUndispatchedPayloadBytes(uint32 MaxUndispatchedPayloadBytes)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488968)

Комментарий исходника

```
Set the maximum number of undispatched payload bytes we can have on the receiing side. 
@param MaxUndispatchedPayloadBytes Stream will be set in error state and close if we have received too much data without dispatching it
```

<a id="sym-1493270"></a>

## UChunkedDataStream::SetMaxEnqueuedPayloadBytes

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 100 · prototype

```
void UChunkedDataStream::SetMaxEnqueuedPayloadBytes(uint32 MaxEnqueuedPayloadBytes)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488969)

Комментарий исходника

```
Set the maximum number of enqueued payload bytes we can have on the sending side. 
@param MaxEnqueuedPayloadBytes Stream will be set in error state and close if we have received too much data without dispatching it
```

<a id="sym-1493271"></a>

## UChunkedDataStream::HasError

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 105 · prototype

```
bool UChunkedDataStream::HasError() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488970)

Комментарий исходника

```
Returns true if the stream is in an error state and should be closed.
```

<a id="sym-1493272"></a>

## UChunkedDataStream::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 110 · prototype

```
void UChunkedDataStream::Init(const UDataStream::FInitParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488951)

Комментарий исходника

```
UDataStream interface
```

<a id="sym-1493273"></a>

## UChunkedDataStream::Deinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 111 · prototype

```
void UChunkedDataStream::Deinit()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488952)

<a id="sym-1493274"></a>

## UChunkedDataStream::BeginWrite

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 113 · prototype

```
EWriteResult UChunkedDataStream::BeginWrite(const FBeginWriteParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488953)

<a id="sym-1493275"></a>

## UChunkedDataStream::WriteData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 114 · prototype

```
EWriteResult UChunkedDataStream::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488954)

<a id="sym-1493276"></a>

## UChunkedDataStream::ReadData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 116 · prototype

```
void UChunkedDataStream::ReadData(UE::Net::FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488955)

<a id="sym-1493277"></a>

## UChunkedDataStream::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 117 · prototype

```
void UChunkedDataStream::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488956)

<a id="sym-1493278"></a>

## UChunkedDataStream::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataStream.h, строка 118 · prototype

```
bool UChunkedDataStream::HasAcknowledgedAllReliableData() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488957)

<a id="sym-1493279"></a>

## UE::Net::TFastArrayReplicationFragment::TFastArrayReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 31 · prototype

```
UE::Net::TFastArrayReplicationFragment::TFastArrayReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor,bool bValidateDescriptor=true)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493302)

<a id="sym-1493280"></a>

## UE::Net::TFastArrayReplicationFragment::TFastArrayReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 35 · function

```
UE::Net::TFastArrayReplicationFragment::TFastArrayReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor,const EAllowAdditionalPropertiesType)
```

AST · строки 35–35

```
35 Инициализирует — : TFastArrayReplicationFragment(InTraits, InOwner, InDescriptor, false)
35 Пустое тело функции.
```

<a id="sym-1493281"></a>

## UE::Net::TFastArrayReplicationFragment::ApplyReplicatedStateForExtraProperties

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 38 · prototype

```
void UE::Net::TFastArrayReplicationFragment::ApplyReplicatedStateForExtraProperties(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493304)

Комментарий исходника

```
For the select few cases where we allow additional properties, this is a helper to deal with applying them directly from quantized state
```

<a id="sym-1493282"></a>

## UE::Net::TFastArrayReplicationFragment::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 41 · prototype

```
void UE::Net::TFastArrayReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493303)

Комментарий исходника

```
FReplicationFragment
```

<a id="sym-1493283"></a>

## UE::Net::TFastArrayReplicationFragment::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 42 · prototype

```
void UE::Net::TFastArrayReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493314)

<a id="sym-1493284"></a>

## UE::Net::TFastArrayReplicationFragment::PollReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 43 · prototype

```
bool UE::Net::TFastArrayReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493308)

<a id="sym-1493285"></a>

## UE::Net::TFastArrayReplicationFragment::ReplicatedStateToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 44 · prototype

```
void UE::Net::TFastArrayReplicationFragment::ReplicatedStateToString(FStringBuilderBase & StringBuilder,FReplicationStateApplyContext & Context,EReplicationStateToStringFlags Flags) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493310)

<a id="sym-1493286"></a>

## UE::Net::TFastArrayReplicationFragment::PollAllState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 48 · prototype

```
bool UE::Net::TFastArrayReplicationFragment::PollAllState(bool bForceFullCompare=false)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493309)

Комментарий исходника

```
Poll entire FastFrray
```

<a id="sym-1493287"></a>

## UE::Net::TFastArrayReplicationFragment::IsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 51 · prototype

```
bool UE::Net::TFastArrayReplicationFragment::IsDirty() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493311)

Комментарий исходника

```
Returns true if the FastArray is dirty
```

<a id="sym-1493288"></a>

## UE::Net::TFastArrayReplicationFragment::IsDirtyForPolling

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 54 · prototype

```
bool UE::Net::TFastArrayReplicationFragment::IsDirtyForPolling() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493312)

Комментарий исходника

```
Returns true if the FastArray should be polled
```

<a id="sym-1493289"></a>

## UE::Net::TFastArrayReplicationFragment::MarkDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 57 · prototype

```
void UE::Net::TFastArrayReplicationFragment::MarkDirty()
```

[Разбор связанной реализации](symbols-1494.md#sym-1493313)

Комментарий исходника

```
Mark FastArray dirty
```

<a id="sym-1493290"></a>

## UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 60 · prototype

```
FastArrayType * UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromOwner() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493305)

Комментарий исходника

```
Get FastArraySerializer from owner
```

<a id="sym-1493291"></a>

## UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 63 · prototype

```
FastArrayType * UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromReplicationState() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493307)

Комментарий исходника

```
Get FastArraySerializer from our cached ReplicationState
```

<a id="sym-1493292"></a>

## UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromApplyContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 66 · prototype

```
FastArrayType * UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromApplyContext(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493306)

Комментарий исходника

```
Get FastArraySerialzier from received state
```

<a id="sym-1493293"></a>

## UE::Net::TNativeFastArrayReplicationFragment::TNativeFastArrayReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 86 · prototype

```
UE::Net::TNativeFastArrayReplicationFragment::TNativeFastArrayReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493315)

<a id="sym-1493294"></a>

## UE::Net::TNativeFastArrayReplicationFragment::Register

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 87 · prototype

```
void UE::Net::TNativeFastArrayReplicationFragment::Register(FFragmentRegistrationContext & Fragments,EReplicationFragmentTraits Traits=EReplicationFragmentTraits::None)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493316)

<a id="sym-1493295"></a>

## UE::Net::TNativeFastArrayReplicationFragment::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 91 · prototype

```
void UE::Net::TNativeFastArrayReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493321)

Комментарий исходника

```
FReplicationFragment implementation
```

<a id="sym-1493296"></a>

## UE::Net::TNativeFastArrayReplicationFragment::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 92 · prototype

```
void UE::Net::TNativeFastArrayReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493317)

<a id="sym-1493297"></a>

## UE::Net::TNativeFastArrayReplicationFragment::PollReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 93 · prototype

```
bool UE::Net::TNativeFastArrayReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493318)

<a id="sym-1493298"></a>

## UE::Net::TNativeFastArrayReplicationFragment::ReplicatedStateToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 94 · prototype

```
void UE::Net::TNativeFastArrayReplicationFragment::ReplicatedStateToString(FStringBuilderBase & StringBuilder,FReplicationStateApplyContext & Context,EReplicationStateToStringFlags Flags) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493322)

<a id="sym-1493299"></a>

## UE::Net::TNativeFastArrayReplicationFragment::PollAllState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 97 · prototype

```
bool UE::Net::TNativeFastArrayReplicationFragment::PollAllState()
```

[Разбор связанной реализации](symbols-1494.md#sym-1493319)

<a id="sym-1493300"></a>

## UE::Net::TNativeFastArrayReplicationFragment::IsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 99 · prototype

```
bool UE::Net::TNativeFastArrayReplicationFragment::IsDirty() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493320)

<a id="sym-1493301"></a>

## UE::Net::TNativeFastArrayReplicationFragment::GetFastArraySerializerFromOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 102 · prototype

```
FastArrayType * UE::Net::TNativeFastArrayReplicationFragment::GetFastArraySerializerFromOwner() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493323)

Комментарий исходника

```
Get FastArraySerializer from owner
```

<a id="sym-1493302"></a>

## UE::Net::TFastArrayReplicationFragment::TFastArrayReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 113 · function

```
UE::Net::TFastArrayReplicationFragment::TFastArrayReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor,bool bValidateDescriptor)
```

AST · строки 113–119

```
113 Инициализирует — : FFastArrayReplicationFragmentBase(InTraits, InOwner, InDescriptor, bValidateDescriptor)
115 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReceive))
117   Записывает в AccumulatedReceivedState значение MakeUnique<FastArrayType>()
```

<a id="sym-1493303"></a>

## UE::Net::TFastArrayReplicationFragment::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 122 · function

```
void UE::Net::TFastArrayReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

AST · строки 122–138

```
125 Объявляет — FastArrayType* DstArraySerializer = GetFastArraySerializerFromOwner();
126 Объявляет — ItemArrayType* DstWrappedArray = reinterpret_cast<ItemArrayType*>(reinterpret_cast<uint8*>(DstArraySerializer) + WrappedArrayOffsetRelativeFastArraySerializerProperty);
130 Вызывает InternalPartialDequantizeFastArray(Context, reinterpret_cast<uint8*>(AccumulatedReceivedState.Get()), Context.StateBufferData.RawStateBuffer, GetFastArrayPropertyStructDescriptor())
133 Объявляет — FastArrayType* SrcArraySerializer = AccumulatedReceivedState.Get();
134 Объявляет — const ItemArrayType* SrcWrappedArray = reinterpret_cast<const ItemArrayType*>(reinterpret_cast<uint8*>(SrcArraySerializer) + WrappedArrayOffsetRelativeFastArraySerializerProperty);
137 Вызывает Private::FFastArrayReplicationFragmentHelper::ApplyReplicatedState(DstArraySerializer, DstWrappedArray, SrcArraySerializer, SrcWrappedArray, GetArrayElementDescriptor(), Context)
```

<a id="sym-1493304"></a>

## UE::Net::TFastArrayReplicationFragment::ApplyReplicatedStateForExtraProperties

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 141 · function

```
void UE::Net::TFastArrayReplicationFragment::ApplyReplicatedStateForExtraProperties(FReplicationStateApplyContext & Context) const
```

AST · строки 141–145

```
144 Вызывает InternalDequantizeExtraProperties(*Context.NetSerializationContext, reinterpret_cast<uint8*>(GetFastArraySerializerFromOwner()), Context.StateBufferData.RawStateBuffer, GetFastArrayPropertyStructDescriptor())
```

<a id="sym-1493305"></a>

## UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 148 · function

```
FastArrayType * UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromOwner() const
```

AST · строки 148–151

```
150 Возвращает reinterpret_cast<FastArrayType*>(reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC())
```

<a id="sym-1493306"></a>

## UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromApplyContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 154 · function

```
FastArrayType * UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromApplyContext(FReplicationStateApplyContext & Context) const
```

AST · строки 154–157

```
156 Возвращает reinterpret_cast<FastArrayType*>(Context.StateBufferData.ExternalStateBuffer + ReplicationStateDescriptor->MemberDescriptors[0].ExternalMemberOffset)
```

<a id="sym-1493307"></a>

## UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 160 · function

```
FastArrayType * UE::Net::TFastArrayReplicationFragment::GetFastArraySerializerFromReplicationState() const
```

AST · строки 160–164

```
162 Вызывает checkSlow(ReplicationState)
163 Возвращает ReplicationState ? reinterpret_cast<FastArrayType*>(ReplicationState->GetStateBuffer() + ReplicationStateDescriptor->MemberDescriptors[0].ExternalMemberOffset) : nullptr
```

<a id="sym-1493308"></a>

## UE::Net::TFastArrayReplicationFragment::PollReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 167 · function

```
bool UE::Net::TFastArrayReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

AST · строки 167–189

```
170 Если (EnumHasAnyFlags(PollOption, EReplicationFragmentPollFlags::ForceRefreshCachedObjectReferencesAfterGC))
172   Объявляет — constexpr bool bForceFullCompare = true;
173   Возвращает PollAllState(bForceFullCompare)
177 Объявляет — const bool bPoll = EnumHasAnyFlags(PollOption, EReplicationFragmentPollFlags::PollAllState) || (EnumHasAnyFlags(PollOption, EReplicationFragmentPollFlags::PollDirtyState) && (!EnumHasAnyFlags(EReplicationFragmentTraits::HasPushBasedDirtiness, Traits) || IsDirtyForPolling()));
180 Если (bPoll)
182   Объявляет — constexpr bool bForceFullCompare = false;
183   Возвращает PollAllState(bForceFullCompare)
185 Иначе
187   Возвращает IsDirty()
```

<a id="sym-1493309"></a>

## UE::Net::TFastArrayReplicationFragment::PollAllState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 192 · function

```
bool UE::Net::TFastArrayReplicationFragment::PollAllState(bool bForceFullCompare)
```

AST · строки 192–297

```
195 Объявляет — FastArrayType* SrcArraySerializer = GetFastArraySerializerFromOwner();
196 Объявляет — ItemArrayType* SrcWrappedArray = reinterpret_cast<ItemArrayType*>(reinterpret_cast<uint8*>(SrcArraySerializer) + WrappedArrayOffsetRelativeFastArraySerializerProperty);
198 Вызывает IRIS_PROFILER_PROTOCOL_NAME(ReplicationStateDescriptor->DebugName->Name)
201 Объявляет — FastArrayType* DstArraySerializer = GetFastArraySerializerFromReplicationState();
202 Объявляет — ItemArrayType* DstWrappedArray = reinterpret_cast<ItemArrayType*>(reinterpret_cast<uint8*>(DstArraySerializer) + WrappedArrayOffsetRelativeFastArraySerializerProperty);
205 Если (!bForceFullCompare && SrcArraySerializer->ArrayReplicationKey == DstArraySerializer->ArrayReplicationKey)
207   Возвращает IsDirty()
211 Объявляет — bool bMarkArrayDirty = false;
212 Объявляет — const uint32 ElementCount = SrcWrappedArray->Num();
213 Объявляет — const uint32 OldDstElementCount = DstWrappedArray->Num();
214 Если (DstWrappedArray->Num() != ElementCount)
216   Вызывает DstWrappedArray->SetNum(ElementCount)
219 Объявляет — const FReplicationStateDescriptor* ArrayElementDescriptor = GetArrayElementDescriptor();
220 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = ArrayElementDescriptor->MemberDescriptors;
225 Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::GetMemberChangeMask(ReplicationState->GetStateBuffer(), ReplicationStateDescriptor);
227 Объявляет — const FReplicationStateMemberChangeMaskDescriptor& MemberChangeMaskDescriptor = ReplicationStateDescriptor->MemberChangeMaskDescriptors[0];
228 Объявляет — const uint32 ChangeMaskBitOffset = MemberChangeMaskDescriptor.BitOffset + FIrisFastArraySerializer::IrisFastArrayChangeMaskBitOffset;
229 Объявляет — const uint32 ChangeMaskBitCount = MemberChangeMaskDescriptor.BitCount - FIrisFastArraySerializer::IrisFastArrayChangeMaskBitOffset;
231 Объявляет — FastArrayItemType* DstItems = DstWrappedArray->GetData();
232 Объявляет — FastArrayItemType* SrcItems = SrcWrappedArray->GetData();
235 Объявляет — int32 DstItemCount = 0;
237 Ветка препроцессора — #if WITH_PUSH_MODEL
240   Объявляет — TGuardValue DisablePushModel(SrcArraySerializer->RepIndex, (int32)INDEX_NONE);
244 Цикл — for (int32 ElementIt = 0, ElementEndIt = ElementCount; ElementIt < ElementEndIt; ++ElementIt)
246   Объявляет — const int32 DstElementIt = DstItemCount;
247   Объявляет — FastArrayItemType& SrcItem = SrcItems[ElementIt];
248   Объявляет — FastArrayItemType& DstItem = DstItems[DstElementIt];
250   Объявляет — const bool bIsWritingOnClient = false;
251   Если (SrcArraySerializer->template ShouldWriteFastArrayItem<FastArrayItemType, FastArrayType>(SrcItem, bIsWritingOnClient))
253     Если (SrcItem.ReplicationID == INDEX_NONE)
255       Вызывает SrcArraySerializer->MarkItemDirty(SrcItem)
258     Объявляет — const bool bReplicationKeyChanged = SrcItem.ReplicationKey != DstItem.ReplicationKey || SrcItem.ReplicationID != DstItem.ReplicationID;
259     Если (bReplicationKeyChanged || (bForceFullCompare && !InternalCompareArrayElement(ArrayElementDescriptor, &DstItem, &SrcItem)))
261       Вызывает InternalCopyArrayElement(ArrayElementDescriptor, &DstItem, &SrcItem)
262       Записывает в DstItem.ReplicationKey значение SrcItem.ReplicationKey
265       Если (ChangeMaskBitCount)
267         Вызывает MemberChangeMask.SetBit((DstElementIt % ChangeMaskBitCount) + ChangeMaskBitOffset)
269       Записывает в bMarkArrayDirty значение true
271     Операция — ++DstItemCount
277 Если (DstWrappedArray->Num() != DstItemCount)
280   Вызывает DstWrappedArray->SetNum(DstItemCount, EAllowShrinking::No)
284 Записывает в bMarkArrayDirty значение bMarkArrayDirty || (OldDstElementCount != DstItemCount)
287 Записывает в DstArraySerializer->ArrayReplicationKey значение SrcArraySerializer->ArrayReplicationKey
290 Если (bMarkArrayDirty && ReplicationState->IsCustomConditionEnabled(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex))
292   Вызывает MemberChangeMask.SetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex)
293   Вызывает MarkNetObjectStateHeaderDirty(UE::Net::Private::GetReplicationStateHeader(ReplicationState->GetStateBuffer(), ReplicationStateDescriptor))
296 Возвращает IsDirty()
```

<a id="sym-1493310"></a>

## UE::Net::TFastArrayReplicationFragment::ReplicatedStateToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 300 · function

```
void UE::Net::TFastArrayReplicationFragment::ReplicatedStateToString(FStringBuilderBase & StringBuilder,FReplicationStateApplyContext & Context,EReplicationStateToStringFlags Flags) const
```

AST · строки 300–310

```
303 Объявляет — FastArrayType ReceivedState;
306 Вызывает InternalDequantizeFastArray(*Context.NetSerializationContext, reinterpret_cast<uint8*>(&ReceivedState), Context.StateBufferData.RawStateBuffer, GetFastArrayPropertyStructDescriptor())
309 Вызывает ToString(StringBuilder, reinterpret_cast<uint8*>(&ReceivedState), GetFastArrayPropertyStructDescriptor())
```

<a id="sym-1493311"></a>

## UE::Net::TFastArrayReplicationFragment::IsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 313 · function

```
bool UE::Net::TFastArrayReplicationFragment::IsDirty() const
```

AST · строки 313–317

```
315 Объявляет — FReplicationStateHeader& ReplicationStateHeader = Private::GetReplicationStateHeader(ReplicationState->GetStateBuffer(), ReplicationStateDescriptor);
316 Возвращает Private::FReplicationStateHeaderAccessor::GetIsStateDirty(ReplicationStateHeader)
```

<a id="sym-1493312"></a>

## UE::Net::TFastArrayReplicationFragment::IsDirtyForPolling

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 320 · function

```
bool UE::Net::TFastArrayReplicationFragment::IsDirtyForPolling() const
```

AST · строки 320–325

```
322 Объявляет — FReplicationStateHeader& ReplicationStateHeader = Private::GetReplicationStateHeader(ReplicationState->GetStateBuffer(), ReplicationStateDescriptor);
323 Объявляет — bool bIsStateDirty = Private::FReplicationStateHeaderAccessor::GetIsStateDirty(ReplicationStateHeader);
324 Возвращает bIsStateDirty || Private::GetMemberPollMask(ReplicationState->GetStateBuffer(), ReplicationStateDescriptor).IsAnyBitSet()
```

<a id="sym-1493313"></a>

## UE::Net::TFastArrayReplicationFragment::MarkDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 328 · function

```
void UE::Net::TFastArrayReplicationFragment::MarkDirty()
```

AST · строки 328–337

```
331 Если (ReplicationState->IsCustomConditionEnabled(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex))
333   Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::GetMemberChangeMask(ReplicationState->GetStateBuffer(), ReplicationStateDescriptor);
334   Вызывает MemberChangeMask.SetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex)
335   Вызывает MarkNetObjectStateHeaderDirty(UE::Net::Private::GetReplicationStateHeader(ReplicationState->GetStateBuffer(), ReplicationStateDescriptor))
```

<a id="sym-1493314"></a>

## UE::Net::TFastArrayReplicationFragment::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 340 · function

```
void UE::Net::TFastArrayReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

AST · строки 340–362

```
342 Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
345 Если (const UFunction* RepNotifyFunction = Descriptor->MemberPropertyDescriptors[0].RepNotifyFunction)
348   Если (Context.bIsInit)
350     Объявляет — FastArrayType ReceivedState;
351     Объявляет — FastArrayType DefaultState;
352     Вызывает InternalDequantizeFastArray(*Context.NetSerializationContext, reinterpret_cast<uint8*>(&ReceivedState), Context.StateBufferData.RawStateBuffer, GetFastArrayPropertyStructDescriptor())
353     Вызывает InternalDequantizeExtraProperties(*Context.NetSerializationContext, reinterpret_cast<uint8*>(&ReceivedState), Context.StateBufferData.RawStateBuffer, GetFastArrayPropertyStructDescriptor())
354     Если (Descriptor->MemberProperties[0]->Identical(&ReceivedState, &DefaultState))
356       Завершает вызов без значения
360   Вызывает Owner->ProcessEvent(const_cast<UFunction*>(RepNotifyFunction), nullptr)
```

<a id="sym-1493315"></a>

## UE::Net::TNativeFastArrayReplicationFragment::TNativeFastArrayReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 368 · function

```
UE::Net::TNativeFastArrayReplicationFragment::TNativeFastArrayReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

AST · строки 368–376

```
369 Инициализирует — : FNativeFastArrayReplicationFragmentBase(InTraits, InOwner, InDescriptor)
371 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReplicate) && (PollingPolicy.GetPollingState() != nullptr))
374   Обновляет Traits операцией |= с EReplicationFragmentTraits::NeedsPoll
```

<a id="sym-1493316"></a>

## UE::Net::TNativeFastArrayReplicationFragment::Register

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 379 · function

```
void UE::Net::TNativeFastArrayReplicationFragment::Register(FFragmentRegistrationContext & Context,EReplicationFragmentTraits InTraits)
```

AST · строки 379–383

```
381 Обновляет Traits операцией |= с InTraits
382 Вызывает Context.RegisterReplicationFragment(this, ReplicationStateDescriptor.GetReference(), reinterpret_cast<uint8*>(GetFastArraySerializerFromOwner()))
```

<a id="sym-1493317"></a>

## UE::Net::TNativeFastArrayReplicationFragment::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 386 · function

```
void UE::Net::TNativeFastArrayReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

AST · строки 386–407

```
388 Объявляет — const FReplicationStateDescriptor* Descriptor = ReplicationStateDescriptor;
391 Если (const UFunction* RepNotifyFunction = Descriptor->MemberPropertyDescriptors[0].RepNotifyFunction)
394   Если (Context.bIsInit)
396     Объявляет — FastArrayType ReceivedState;
397     Объявляет — FastArrayType DefaultState;
398     Вызывает InternalDequantizeFastArray(*Context.NetSerializationContext, reinterpret_cast<uint8*>(&ReceivedState), Context.StateBufferData.RawStateBuffer, GetFastArrayPropertyStructDescriptor())
399     Если (Descriptor->MemberProperties[0]->Identical(&ReceivedState, &DefaultState))
401       Завершает вызов без значения
405   Вызывает Owner->ProcessEvent(const_cast<UFunction*>(RepNotifyFunction), nullptr)
```

<a id="sym-1493318"></a>

## UE::Net::TNativeFastArrayReplicationFragment::PollReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 410 · function

```
bool UE::Net::TNativeFastArrayReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

AST · строки 410–422

```
413 Если (EnumHasAnyFlags(PollOption, EReplicationFragmentPollFlags::PollAllState | EReplicationFragmentPollFlags::PollDirtyState))
415   Если (!EnumHasAnyFlags(EReplicationFragmentTraits::HasPushBasedDirtiness, Traits) || IsDirty())
417     Возвращает PollAllState()
421 Возвращает IsDirty()
```

<a id="sym-1493319"></a>

## UE::Net::TNativeFastArrayReplicationFragment::PollAllState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 425 · function

```
bool UE::Net::TNativeFastArrayReplicationFragment::PollAllState()
```

AST · строки 425–522

```
427 Операция — using FPollingState = FastArrayPollingPolicies::FPollingState;
428 Если (FPollingState* PollingState = PollingPolicy.GetPollingState())
431   Объявляет — FastArrayType* SrcArraySerializer = GetFastArraySerializerFromOwner();
432   Объявляет — ItemArrayType* SrcWrappedArray = reinterpret_cast<ItemArrayType*>(reinterpret_cast<uint8*>(SrcArraySerializer) + WrappedArrayOffsetRelativeFastArraySerializerProperty);
435   Если (SrcArraySerializer->ArrayReplicationKey == PollingState->ArrayReplicationKey)
437     Возвращает IsDirty()
441   Объявляет — bool bMarkArrayDirty = false;
442   Объявляет — const uint32 ElementCount = SrcWrappedArray->Num();
443   Если (PollingState->ItemPollData.Num() != ElementCount)
445     Вызывает PollingState->ItemPollData.SetNum(ElementCount)
446     Записывает в bMarkArrayDirty значение true
449   Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetChangeMask(*SrcArraySerializer);
454   Объявляет — const FReplicationStateMemberChangeMaskDescriptor& MemberChangeMaskDescriptor = ReplicationStateDescriptor->MemberChangeMaskDescriptors[0];
455   Объявляет — const uint32 ChangeMaskBitOffset = MemberChangeMaskDescriptor.BitOffset + FIrisFastArraySerializer::IrisFastArrayChangeMaskBitOffset;
456   Объявляет — const uint32 ChangeMaskBitCount = MemberChangeMaskDescriptor.BitCount - FIrisFastArraySerializer::IrisFastArrayChangeMaskBitOffset;
458   Объявляет — FPollingState::FEntry* DstItems = PollingState->ItemPollData.GetData();
459   Объявляет — FastArrayItemType* SrcItems = SrcWrappedArray->GetData();
462   Цикл — for (uint32 ElementIt = 0, ElementEndIt = ElementCount; ElementIt < ElementEndIt; ++ElementIt)
464     Объявляет — FastArrayItemType& SrcItem = SrcItems[ElementIt];
465     Объявляет — FPollingState::FEntry& DstItem = DstItems[ElementIt];
467     Объявляет — const bool bIsWritingOnClient = false;
468     Если (SrcArraySerializer->template ShouldWriteFastArrayItem<FastArrayItemType, FastArrayType>(SrcItem, bIsWritingOnClient))
470       Если (SrcItem.ReplicationID == INDEX_NONE)
472         Вызывает SrcArraySerializer->MarkItemDirty(SrcItem)
475       Если (SrcItem.ReplicationKey != DstItem.ReplicationKey || SrcItem.ReplicationID != DstItem.ReplicationID)
477         Записывает в DstItem.ReplicationKey значение SrcItem.ReplicationKey
478         Записывает в DstItem.ReplicationID значение SrcItem.ReplicationID
481         Если (ChangeMaskBitCount)
483           Вызывает MemberChangeMask.SetBit((ElementIt % ChangeMaskBitCount) + ChangeMaskBitOffset)
485         Записывает в bMarkArrayDirty значение true
488     Иначе
490       Вызывает ensureMsgf(false, TEXT("Native IrisFastArraySerializer does not support local non-replicated items, use FastArraySerializer intead if this is required."))
493       Если (SrcItem.ReplicationKey != DstItem.ReplicationKey || SrcItem.ReplicationID != DstItem.ReplicationID)
495         Записывает в DstItem.ReplicationKey значение SrcItem.ReplicationKey
496         Записывает в DstItem.ReplicationID значение SrcItem.ReplicationID
499         Если (ChangeMaskBitCount)
501           Вызывает MemberChangeMask.SetBit((ElementIt % ChangeMaskBitCount) + ChangeMaskBitOffset)
503         Записывает в bMarkArrayDirty значение true
509   Записывает в PollingState->ArrayReplicationKey значение SrcArraySerializer->ArrayReplicationKey
511   Если (bMarkArrayDirty)
513     Объявляет — const bool bHasCustomConditionals = EnumHasAnyFlags(ReplicationStateDescriptor->Traits, EReplicationStateTraits::HasLifetimeConditionals);
514     Если (!bHasCustomConditionals || UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::GetConditionalChangeMask(*SrcArraySerializer).GetBit(FIrisFastArraySerializer::IrisFastArrayPropertyBitIndex))
516       Вызывает UE::Net::Private::FIrisFastArraySerializerPrivateAccessor::MarkArrayDirty(*SrcArraySerializer)
521 Возвращает IsDirty()
```

<a id="sym-1493320"></a>

## UE::Net::TNativeFastArrayReplicationFragment::IsDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 525 · function

```
bool UE::Net::TNativeFastArrayReplicationFragment::IsDirty() const
```

AST · строки 525–530

```
527 Объявляет — FastArrayType* SrcArraySerializer = GetFastArraySerializerFromOwner();
528 Объявляет — const FReplicationStateHeader& ReplicationStateHeader = Private::FIrisFastArraySerializerPrivateAccessor::GetReplicationStateHeader(*SrcArraySerializer);
529 Возвращает Private::FReplicationStateHeaderAccessor::GetIsStateDirty(ReplicationStateHeader)
```

<a id="sym-1493321"></a>

## UE::Net::TNativeFastArrayReplicationFragment::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 533 · function

```
void UE::Net::TNativeFastArrayReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

AST · строки 533–552

```
537 Объявляет — FastArrayType ReceivedState;
540 Вызывает InternalDequantizeFastArray(*Context.NetSerializationContext, reinterpret_cast<uint8*>(&ReceivedState), Context.StateBufferData.RawStateBuffer, GetFastArrayPropertyStructDescriptor())
543 Объявляет — FastArrayType* DstArraySerializer = reinterpret_cast<FastArrayType*>(reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC());
544 Объявляет — ItemArrayType* DstWrappedArray = reinterpret_cast<ItemArrayType*>((uint8*)(DstArraySerializer) + WrappedArrayOffsetRelativeFastArraySerializerProperty);
547 Объявляет — FastArrayType* SrcArraySerializer = &ReceivedState;
548 Объявляет — const ItemArrayType* SrcWrappedArray = reinterpret_cast<const ItemArrayType*>(reinterpret_cast<uint8*>(&ReceivedState) + WrappedArrayOffsetRelativeFastArraySerializerProperty);
551 Вызывает Private::FFastArrayReplicationFragmentHelper::ApplyReplicatedState(DstArraySerializer, DstWrappedArray, SrcArraySerializer, SrcWrappedArray, GetArrayElementDescriptor(), Context)
```

<a id="sym-1493322"></a>

## UE::Net::TNativeFastArrayReplicationFragment::ReplicatedStateToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 555 · function

```
void UE::Net::TNativeFastArrayReplicationFragment::ReplicatedStateToString(FStringBuilderBase & StringBuilder,FReplicationStateApplyContext & Context,EReplicationStateToStringFlags Flags) const
```

AST · строки 555–565

```
558 Объявляет — FastArrayType ReceivedState;
561 Вызывает InternalDequantizeFastArray(*Context.NetSerializationContext, reinterpret_cast<uint8*>(&ReceivedState), Context.StateBufferData.RawStateBuffer, GetFastArrayPropertyStructDescriptor())
564 Вызывает ToString(StringBuilder, reinterpret_cast<uint8*>(&ReceivedState), GetFastArrayPropertyStructDescriptor())
```

<a id="sym-1493323"></a>

## UE::Net::TNativeFastArrayReplicationFragment::GetFastArraySerializerFromOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 568 · function

```
FastArrayType * UE::Net::TNativeFastArrayReplicationFragment::GetFastArraySerializerFromOwner() const
```

AST · строки 568–571

```
570 Возвращает reinterpret_cast<FastArrayType*>(reinterpret_cast<uint8*>(Owner) + ReplicationStateDescriptor->MemberProperties[0]->GetOffset_ForGC())
```

<a id="sym-1493324"></a>

## UE::Net::Private::CreateAndRegisterFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/FastArrayReplicationFragment.h, строка 576 · function

```
FReplicationFragment * UE::Net::Private::CreateAndRegisterFragment(UObject * Owner,const FReplicationStateDescriptor * Descriptor,FFragmentRegistrationContext & Context)
```

AST · строки 576–602

```
578 Объявляет — using namespace UE::Net;
579 Операция — static_assert(TFastArrayTypeHelper<FastArrayType>::HasValidFastArrayItemType(), "Invalid FastArrayItemType detected. Make sure that FastArraySerializer has a single replicated property that is a dynamic array of the expected type");
581 Если (TIsDerivedFrom<FastArrayType, FIrisFastArraySerializer>::IsDerived)
583   Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::IsNativeFastArrayReplicationState))
585     Операция — typedef TNativeFastArrayReplicationFragment<typename TFastArrayTypeHelper<FastArrayType>::FastArrayItemType, FastArrayType, FastArrayPollingPolicies::FNeedPollingPolicy> FFragmentType;
586     Если (FFragmentType* Fragment = new FFragmentType(Context.GetFragmentTraits(), Owner, Descriptor))
588       Вызывает Fragment->Register(Context, EReplicationFragmentTraits::DeleteWithInstanceProtocol)
589       Возвращает Fragment
591     Возвращает nullptr
595 Операция — typedef TFastArrayReplicationFragment<typename TFastArrayTypeHelper<FastArrayType>::FastArrayItemType, FastArrayType> FFragmentType;
596 Если (FFragmentType* Fragment = new FFragmentType(Context.GetFragmentTraits(), Owner, Descriptor))
598   Вызывает Fragment->Register(Context, EReplicationFragmentTraits::DeleteWithInstanceProtocol)
599   Возвращает Fragment
601 Возвращает nullptr
```

<a id="sym-1493325"></a>

## UAlwaysRelevantNetObjectFilter::OnInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.h, строка 21 · prototype

```
void UAlwaysRelevantNetObjectFilter::OnInit(const FNetObjectFilterInitParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489330)

Комментарий исходника

```
UNetObjectFilter interface
```

<a id="sym-1493326"></a>

## UAlwaysRelevantNetObjectFilter::OnDeinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.h, строка 22 · prototype

```
void UAlwaysRelevantNetObjectFilter::OnDeinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489331)

<a id="sym-1493327"></a>

## UAlwaysRelevantNetObjectFilter::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.h, строка 23 · prototype

```
bool UAlwaysRelevantNetObjectFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489332)

<a id="sym-1493328"></a>

## UAlwaysRelevantNetObjectFilter::RemoveObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.h, строка 24 · prototype

```
void UAlwaysRelevantNetObjectFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectFilteringInfo &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489333)

<a id="sym-1493329"></a>

## UAlwaysRelevantNetObjectFilter::UpdateObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.h, строка 25 · prototype

```
void UAlwaysRelevantNetObjectFilter::UpdateObjects(FNetObjectFilterUpdateParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489334)

<a id="sym-1493330"></a>

## UAlwaysRelevantNetObjectFilter::Filter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.h, строка 26 · prototype

```
void UAlwaysRelevantNetObjectFilter::Filter(FNetObjectFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489335)

<a id="sym-1493331"></a>

## UAlwaysRelevantNetObjectFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.h, строка 27 · prototype

```
void UAlwaysRelevantNetObjectFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489336)

<a id="sym-1493332"></a>

## UFilterOutNetObjectFilter::OnInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/FilterOutNetObjectFilter.h, строка 26 · function

```
void UFilterOutNetObjectFilter::OnInit(const FNetObjectFilterInitParams &)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1493333"></a>

## UFilterOutNetObjectFilter::OnDeinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/FilterOutNetObjectFilter.h, строка 27 · function

```
void UFilterOutNetObjectFilter::OnDeinit()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1493334"></a>

## UFilterOutNetObjectFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/FilterOutNetObjectFilter.h, строка 28 · function

```
void UFilterOutNetObjectFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1493335"></a>

## UFilterOutNetObjectFilter::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/FilterOutNetObjectFilter.h, строка 29 · function

```
bool UFilterOutNetObjectFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1493336"></a>

## UFilterOutNetObjectFilter::RemoveObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/FilterOutNetObjectFilter.h, строка 30 · function

```
void UFilterOutNetObjectFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectFilteringInfo &)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1493337"></a>

## UFilterOutNetObjectFilter::Filter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/FilterOutNetObjectFilter.h, строка 32 · prototype

```
void UFilterOutNetObjectFilter::Filter(FNetObjectFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489337)

<a id="sym-1493338"></a>

## UNetObjectConnectionFilter::SetReplicateToConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 38 · prototype

```
void UNetObjectConnectionFilter::SetReplicateToConnection(UE::Net::FNetRefHandle RefHandle,uint32 ConnectionId,UE::Net::ENetFilterStatus FilterStatus)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490897)

<a id="sym-1493339"></a>

## UNetObjectConnectionFilter::FFilteringInfo::SetLocalObjectIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 43 · function

```
void UNetObjectConnectionFilter::FFilteringInfo::SetLocalObjectIndex(uint16 Index)
```

AST · строки 43–43

```
43 Записывает в Data[0] значение Index
```

<a id="sym-1493340"></a>

## UNetObjectConnectionFilter::FFilteringInfo::GetLocalObjectIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 44 · function

```
uint16 UNetObjectConnectionFilter::FFilteringInfo::GetLocalObjectIndex() const
```

Возвращает результат индексирования Data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

AST · строки 44–44

```
44 Возвращает Data[0]
```

<a id="sym-1493341"></a>

## UNetObjectConnectionFilter::OnInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 53 · prototype

```
void UNetObjectConnectionFilter::OnInit(const FNetObjectFilterInitParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490898)

Комментарий исходника

```
UNetObjectFilter interface
```

<a id="sym-1493342"></a>

## UNetObjectConnectionFilter::OnDeinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 54 · prototype

```
void UNetObjectConnectionFilter::OnDeinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490899)

<a id="sym-1493343"></a>

## UNetObjectConnectionFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 55 · function

```
void UNetObjectConnectionFilter::OnMaxInternalNetRefIndexIncreased(uint32 NewMaxInternalIndex)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1493344"></a>

## UNetObjectConnectionFilter::AddConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 56 · prototype

```
void UNetObjectConnectionFilter::AddConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490900)

<a id="sym-1493345"></a>

## UNetObjectConnectionFilter::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 57 · prototype

```
void UNetObjectConnectionFilter::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490901)

<a id="sym-1493346"></a>

## UNetObjectConnectionFilter::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 58 · prototype

```
bool UNetObjectConnectionFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490902)

<a id="sym-1493347"></a>

## UNetObjectConnectionFilter::RemoveObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 59 · prototype

```
void UNetObjectConnectionFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectFilteringInfo &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490903)

<a id="sym-1493348"></a>

## UNetObjectConnectionFilter::PreFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 60 · prototype

```
void UNetObjectConnectionFilter::PreFilter(FNetObjectPreFilteringParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490904)

<a id="sym-1493349"></a>

## UNetObjectConnectionFilter::Filter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectConnectionFilter.h, строка 61 · prototype

```
void UNetObjectConnectionFilter::Filter(FNetObjectFilteringParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490906)

<a id="sym-1493350"></a>

## UE::Net::LexToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 48 · prototype

```
const TCHAR * UE::Net::LexToString(ENetFilterStatus Status)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489338)

<a id="sym-1493351"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 123 · prototype

```
ENUM_CLASS_FLAGS(ENetFilterTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1493352"></a>

## UNetObjectFilter::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 196 · prototype

```
void UNetObjectFilter::Init(const FNetObjectFilterInitParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489340)

<a id="sym-1493353"></a>

## UNetObjectFilter::Deinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 197 · prototype

```
void UNetObjectFilter::Deinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489341)

<a id="sym-1493354"></a>

## UNetObjectFilter::MaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 199 · prototype

```
void UNetObjectFilter::MaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex MaxInternalIndex,TArrayView<FNetObjectFilteringInfo> NewFilterInfoView)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489342)

<a id="sym-1493355"></a>

## UNetObjectFilter::AddConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 202 · prototype

```
void UNetObjectFilter::AddConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489343)

Комментарий исходника

```
A new connection has been added. An opportunity for the filter to allocate per connection info.
```

<a id="sym-1493356"></a>

## UNetObjectFilter::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 205 · prototype

```
void UNetObjectFilter::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489344)

Комментарий исходника

```
A new connection has been removed. An opportunity for the filter to deallocate per connection info.
```

<a id="sym-1493357"></a>

## UNetObjectFilter::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 208 · prototype

```
bool UNetObjectFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams &)
```

Явное объявление · строки 208–208

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493358"></a>

## UNetObjectFilter::PreFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 220 · prototype

```
void UNetObjectFilter::PreFilter(FNetObjectPreFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489346)

Комментарий исходника

```
If there are any connections being replicated and there's a chance Filter() will be called then PreFilter()
will be called exactly once before all calls to Filter().
```

<a id="sym-1493359"></a>

## UNetObjectFilter::Filter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 223 · prototype

```
void UNetObjectFilter::Filter(FNetObjectFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489347)

Комментарий исходника

```
Filter a batch of objects. There may be multiple calls to this function even for the same connection. Must be overriden.
```

<a id="sym-1493360"></a>

## UNetObjectFilter::PostFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 228 · prototype

```
void UNetObjectFilter::PostFilter(FNetObjectPostFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489348)

Комментарий исходника

```
If PreFilter() was called then PostFilter() will be called exactly once after all Filter() calls.
```

<a id="sym-1493361"></a>

## UNetObjectFilter::GetFilterTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 231 · function

```
ENetFilterTraits UNetObjectFilter::GetFilterTraits() const
```

AST · строки 231–231

```
231 Возвращает FilterTraits
```

<a id="sym-1493362"></a>

## UNetObjectFilter::HasFilterTrait

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 234 · function

```
bool UNetObjectFilter::HasFilterTrait(ENetFilterTraits FilterTrait) const
```

Возвращает результат EnumHasAnyFlags с аргументами FilterTraits, FilterTrait. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает EnumHasAnyFlags(FilterTraits, FilterTrait)
```

<a id="sym-1493363"></a>

## UNetObjectFilter::GetFilteredObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 237 · function

```
UE::Net::FNetBitArrayView UNetObjectFilter::GetFilteredObjects()
```

Возвращает результат MakeNetBitArrayView с аргументами FilteredObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает MakeNetBitArrayView(FilteredObjects)
```

<a id="sym-1493364"></a>

## UNetObjectFilter::PrintDebugInfoForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 252 · function

```
FString UNetObjectFilter::PrintDebugInfoForObject(const FDebugInfoParams & Params,uint32 ObjectIndex) const
```

Возвращает результат Params.FilterName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает Params.FilterName.ToString()
```

<a id="sym-1493365"></a>

## UNetObjectFilter::UNetObjectFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 255 · prototype

```
UNetObjectFilter::UNetObjectFilter()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489339)

<a id="sym-1493366"></a>

## UNetObjectFilter::OnInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 258 · prototype

```
void UNetObjectFilter::OnInit(const FNetObjectFilterInitParams &)
```

Явное объявление · строки 258–258

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493367"></a>

## UNetObjectFilter::OnDeinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 261 · prototype

```
void UNetObjectFilter::OnDeinit()
```

Явное объявление · строки 261–261

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493368"></a>

## UNetObjectFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 264 · prototype

```
void UNetObjectFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

Явное объявление · строки 264–264

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493369"></a>

## UNetObjectFilter::GetFilteringInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 267 · prototype

```
FNetObjectFilteringInfo * UNetObjectFilter::GetFilteringInfo(UE::Net::FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489349)

Комментарий исходника

```
Returns the filtering info for this object if it's handled by this filter, nullptr otherwise.
```

<a id="sym-1493370"></a>

## UNetObjectFilter::GetObjectIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 270 · prototype

```
UE::Net::FInternalNetRefIndex UNetObjectFilter::GetObjectIndex(UE::Net::FNetRefHandle NetRefHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489350)

Комментарий исходника

```
Returns the internal net ref index for the given NetRefHandle
```

<a id="sym-1493371"></a>

## UNetObjectFilter::IsObjectFiltered

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 273 · prototype

```
bool UNetObjectFilter::IsObjectFiltered(UE::Net::FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493376)

Комментарий исходника

```
Returns true if the object is assigned to be filtered by this filter.
```

<a id="sym-1493372"></a>

## UNetObjectFilter::AddFilterTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 276 · prototype

```
void UNetObjectFilter::AddFilterTraits(ENetFilterTraits Traits)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493377)

Комментарий исходника

```
Adds traits.
```

<a id="sym-1493373"></a>

## UNetObjectFilter::SetFilterTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 279 · prototype

```
void UNetObjectFilter::SetFilterTraits(ENetFilterTraits Traits,ENetFilterTraits TraitsMask)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493378)

Комментарий исходника

```
Sets the traits specified by TraitsMask to Traits.
```

<a id="sym-1493374"></a>

## UNetObjectFilter::GetNetRefIndexManager

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 282 · prototype

```
UE::Net::FInternalNetRefIndexManager UNetObjectFilter::GetNetRefIndexManager() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493379)

Комментарий исходника

```
Returns the public facade over Iris-internal data.
```

<a id="sym-1493375"></a>

## UNetObjectFilter::GetFilteredObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 284 · prototype

```
const UE::Net::FNetBitArrayView UNetObjectFilter::GetFilteredObjects() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493380)

<a id="sym-1493376"></a>

## UNetObjectFilter::IsObjectFiltered

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 297 · function

```
bool UNetObjectFilter::IsObjectFiltered(UE::Net::FInternalNetRefIndex ObjectIndex) const
```

AST · строки 297–300

```
299 Возвращает ObjectIndex < FilteredObjects.GetNumBits() && FilteredObjects.IsBitSet(ObjectIndex)
```

<a id="sym-1493377"></a>

## UNetObjectFilter::AddFilterTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 302 · function

```
void UNetObjectFilter::AddFilterTraits(ENetFilterTraits Traits)
```

AST · строки 302–305

```
304 Обновляет FilterTraits операцией |= с Traits
```

<a id="sym-1493378"></a>

## UNetObjectFilter::SetFilterTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 307 · function

```
void UNetObjectFilter::SetFilterTraits(ENetFilterTraits Traits,ENetFilterTraits TraitsMask)
```

AST · строки 307–311

```
309 Объявляет — const ENetFilterTraits NewFilterTraits = (FilterTraits & ~TraitsMask) | (Traits & TraitsMask);
310 Записывает в FilterTraits значение NewFilterTraits
```

<a id="sym-1493379"></a>

## UNetObjectFilter::GetNetRefIndexManager

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 313 · function

```
UE::Net::FInternalNetRefIndexManager UNetObjectFilter::GetNetRefIndexManager() const
```

AST · строки 313–317

```
315 Вызывает checkSlow(NetRefHandleManager != nullptr)
316 Возвращает UE::Net::FInternalNetRefIndexManager(*NetRefHandleManager)
```

<a id="sym-1493380"></a>

## UNetObjectFilter::GetFilteredObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilter.h, строка 319 · function

```
const UE::Net::FNetBitArrayView UNetObjectFilter::GetFilteredObjects() const
```

Возвращает результат UE::Net::MakeNetBitArrayView с аргументами FilteredObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает UE::Net::MakeNetBitArrayView(FilteredObjects)
```

<a id="sym-1493381"></a>

## UNetObjectFilterDefinitions::GetFilterDefinitions

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectFilterDefinitions.h, строка 42 · prototype

```
TConstArrayView<FNetObjectFilterDefinition> UNetObjectFilterDefinitions::GetFilterDefinitions() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489351)

Комментарий исходника

```
Returns the filter definitions exactly as configured. May contain invalid definitions, such as ClassNames not inheriting from UNetObjectFilter.
```

<a id="sym-1493382"></a>

## FNetObjectGridFilterProfile::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 43 · function

```
bool FNetObjectGridFilterProfile::operator ==(FName Key) const
```

Результат определяет оператор == для левого операнда FilterProfileName и правого операнда Key.

AST · строки 43–43

```
43 Возвращает FilterProfileName == Key
```

<a id="sym-1493383"></a>

## UNetObjectGridFilter::OnInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 94 · prototype

```
void UNetObjectGridFilter::OnInit(const FNetObjectFilterInitParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489352)

Комментарий исходника

```
UNetObjectFilter interface
```

<a id="sym-1493384"></a>

## UNetObjectGridFilter::OnDeinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 95 · prototype

```
void UNetObjectGridFilter::OnDeinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489353)

<a id="sym-1493385"></a>

## UNetObjectGridFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 96 · prototype

```
void UNetObjectGridFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493386"></a>

## UNetObjectGridFilter::AddConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 97 · prototype

```
void UNetObjectGridFilter::AddConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489355)

<a id="sym-1493387"></a>

## UNetObjectGridFilter::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 98 · prototype

```
void UNetObjectGridFilter::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489356)

<a id="sym-1493388"></a>

## UNetObjectGridFilter::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 99 · prototype

```
bool UNetObjectGridFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectNetIndex,FNetObjectFilterAddObjectParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489358)

<a id="sym-1493389"></a>

## UNetObjectGridFilter::RemoveObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 100 · prototype

```
void UNetObjectGridFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectNetIndex,const FNetObjectFilteringInfo &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489359)

<a id="sym-1493390"></a>

## UNetObjectGridFilter::PreFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 101 · prototype

```
void UNetObjectGridFilter::PreFilter(FNetObjectPreFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489360)

<a id="sym-1493391"></a>

## UNetObjectGridFilter::Filter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 102 · prototype

```
void UNetObjectGridFilter::Filter(FNetObjectFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489361)

<a id="sym-1493392"></a>

## UNetObjectGridFilter::PostFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 103 · prototype

```
void UNetObjectGridFilter::PostFilter(FNetObjectPostFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489362)

<a id="sym-1493393"></a>

## UNetObjectGridFilter::PrintDebugInfoForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 104 · prototype

```
FString UNetObjectGridFilter::PrintDebugInfoForObject(const FDebugInfoParams & Params,UE::Net::FInternalNetRefIndex ObjectNetIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1493394"></a>

## UNetObjectGridFilter::FObjectLocationInfo::SetInfoIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 116 · function

```
void UNetObjectGridFilter::FObjectLocationInfo::SetInfoIndex(uint32 Index)
```

AST · строки 116–116

```
116 Записывает в Data[2] значение Index & 65535U
116 Записывает в Data[3] значение Index >> 16U
```

<a id="sym-1493395"></a>

## UNetObjectGridFilter::FObjectLocationInfo::GetInfoIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 117 · function

```
uint32 UNetObjectGridFilter::FObjectLocationInfo::GetInfoIndex() const
```

AST · строки 117–117

```
117 Возвращает (uint32(Data[3]) << 16U) | uint32(Data[2])
```

<a id="sym-1493396"></a>

## UNetObjectGridFilter::AddCellInfoForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 120 · prototype

```
bool UNetObjectGridFilter::AddCellInfoForObject(const FObjectLocationInfo & ObjectInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489365)

<a id="sym-1493397"></a>

## UNetObjectGridFilter::RemoveCellInfoForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 121 · prototype

```
void UNetObjectGridFilter::RemoveCellInfoForObject(const FObjectLocationInfo & ObjectInfo)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489366)

<a id="sym-1493398"></a>

## UNetObjectGridFilter::UpdateCellInfoForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 122 · prototype

```
void UNetObjectGridFilter::UpdateCellInfoForObject(const FObjectLocationInfo & ObjectInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489367)

<a id="sym-1493399"></a>

## UNetObjectGridFilter::FCellBox::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 138 · prototype

```
bool UNetObjectGridFilter::FCellBox::operator ==(const FCellBox &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1493400"></a>

## UNetObjectGridFilter::FCellBox::operator !=

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 139 · prototype

```
bool UNetObjectGridFilter::FCellBox::operator !=(const FCellBox &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1493401"></a>

## UNetObjectGridFilter::FPerObjectInfo::GetCullDistance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 151 · function

```
float UNetObjectGridFilter::FPerObjectInfo::GetCullDistance() const
```

AST · строки 151–154

```
153 Возвращает CullDistance
```

<a id="sym-1493402"></a>

## UNetObjectGridFilter::FPerObjectInfo::GetCullDistanceSq

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 156 · function

```
float UNetObjectGridFilter::FPerObjectInfo::GetCullDistanceSq() const
```

AST · строки 156–159

```
158 Возвращает CullDistanceSq
```

<a id="sym-1493403"></a>

## UNetObjectGridFilter::FPerObjectInfo::SetCullDistance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 161 · function

```
void UNetObjectGridFilter::FPerObjectInfo::SetCullDistance(float Distance)
```

AST · строки 161–165

```
163 Записывает в CullDistance значение Distance
164 Записывает в CullDistanceSq значение Distance * Distance
```

<a id="sym-1493404"></a>

## UNetObjectGridFilter::FPerObjectInfo::SetCullDistanceSq

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 167 · function

```
void UNetObjectGridFilter::FPerObjectInfo::SetCullDistanceSq(float DistanceSq)
```

AST · строки 167–171

```
169 Записывает в CullDistance значение FPlatformMath::Sqrt(DistanceSq)
170 Записывает в CullDistanceSq значение DistanceSq
```

<a id="sym-1493405"></a>

## UNetObjectGridFilter::UpdateObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 179 · function

```
void UNetObjectGridFilter::UpdateObjectInfo(FPerObjectInfo & PerObjectInfo,const FObjectLocationInfo & ObjectLocationInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1493406"></a>

## UNetObjectGridFilter::BuildObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 182 · function

```
bool UNetObjectGridFilter::BuildObjectInfo(UE::Net::FInternalNetRefIndex ObjectNetIndex,FNetObjectFilterAddObjectParams & Params)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–182

```
182 Возвращает false
```

<a id="sym-1493407"></a>

## UNetObjectGridFilter::OnObjectRemoved

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 185 · function

```
void UNetObjectGridFilter::OnObjectRemoved(UE::Net::FInternalNetRefIndex ObjectNetIndex)
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1493408"></a>

## UNetObjectGridFilter::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 195 · function

```
bool UNetObjectGridFilter::operator ==(const FCellCoord & A,const FCellCoord & B)
```

AST · строки 195–198

```
197 Возвращает (A.X == B.X) & (A.Y == B.Y)
```

<a id="sym-1493409"></a>

## UNetObjectGridFilter::GetTypeHash

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 200 · function

```
uint32 UNetObjectGridFilter::GetTypeHash(const FCellCoord & Coords)
```

AST · строки 200–203

```
202 Возвращает ::GetTypeHash((uint64(uint32(Coords.X)) << 32U) | uint64(uint32(Coords.Y)))
```

<a id="sym-1493410"></a>

## UNetObjectGridFilter::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 217 · function

```
bool UNetObjectGridFilter::operator ==(const FCellAndTimestamp & A,const FCellAndTimestamp & B)
```

AST · строки 217–220

```
219 Возвращает (A.Cell == B.Cell) & (A.Timestamp == B.Timestamp)
```

<a id="sym-1493411"></a>

## UNetObjectGridFilter::FNetGridFilterStats::FNetGridFilterStats

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 235 · prototype

```
UNetObjectGridFilter::FNetGridFilterStats::FNetGridFilterStats()
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493412"></a>

## UNetObjectGridFilter::FNetGridFilterStats::Reset

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 237 · function

```
void UNetObjectGridFilter::FNetGridFilterStats::Reset()
```

AST · строки 237–237

```
237 Записывает в *this значение FNetGridFilterStats()
```

<a id="sym-1493413"></a>

## UNetObjectGridFilter::AllocObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 245 · prototype

```
uint32 UNetObjectGridFilter::AllocObjectInfo()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489363)

<a id="sym-1493414"></a>

## UNetObjectGridFilter::FreeObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 246 · prototype

```
void UNetObjectGridFilter::FreeObjectInfo(uint32 Index)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489364)

<a id="sym-1493415"></a>

## UNetObjectGridFilter::UpdatePositionAndCullDistance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 248 · prototype

```
void UNetObjectGridFilter::UpdatePositionAndCullDistance(const FObjectLocationInfo & ObjectLocationInfo,FPerObjectInfo & PerObjectInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 295](symbols-1490.md#sym-1489365) · [строка 362](symbols-1490.md#sym-1489367)

<a id="sym-1493416"></a>

## UNetObjectGridFilter::CalculateCellBox

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 249 · prototype

```
void UNetObjectGridFilter::CalculateCellBox(const FPerObjectInfo & PerObjectInfo,FCellBox & OutCellBox)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 307](symbols-1490.md#sym-1489365) · [строка 366](symbols-1490.md#sym-1489367)

<a id="sym-1493417"></a>

## UNetObjectGridFilter::CalculateCellCoord

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 250 · prototype

```
void UNetObjectGridFilter::CalculateCellCoord(FCellCoord & OutCoord,const FVector & Pos)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 151](symbols-1490.md#sym-1489361)

<a id="sym-1493418"></a>

## UNetObjectGridFilter::GetFrameCountBeforeCulling

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 252 · prototype

```
uint16 UNetObjectGridFilter::GetFrameCountBeforeCulling(FName ProfileName) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489357)

<a id="sym-1493419"></a>

## UNetObjectGridFilter::AreCellsDisjoint

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 254 · prototype

```
bool UNetObjectGridFilter::AreCellsDisjoint(const FCellBox & A,const FCellBox & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493420"></a>

## UNetObjectGridFilter::DoesCellContainCoord

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 255 · prototype

```
bool UNetObjectGridFilter::DoesCellContainCoord(const FCellBox & Cell,const FCellCoord & Coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493421"></a>

## UNetObjectGridWorldLocFilter::OnInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 299 · prototype

```
void UNetObjectGridWorldLocFilter::OnInit(const FNetObjectFilterInitParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489374)

<a id="sym-1493422"></a>

## UNetObjectGridWorldLocFilter::OnDeinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 300 · prototype

```
void UNetObjectGridWorldLocFilter::OnDeinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489375)

<a id="sym-1493423"></a>

## UNetObjectGridWorldLocFilter::PreFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 301 · prototype

```
void UNetObjectGridWorldLocFilter::PreFilter(FNetObjectPreFilteringParams &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489376)

<a id="sym-1493424"></a>

## UNetObjectGridWorldLocFilter::UpdateObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 302 · prototype

```
void UNetObjectGridWorldLocFilter::UpdateObjectInfo(FPerObjectInfo & PerObjectInfo,const UNetObjectGridFilter::FObjectLocationInfo & ObjectLocationInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493425"></a>

## UNetObjectGridWorldLocFilter::BuildObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 303 · prototype

```
bool UNetObjectGridWorldLocFilter::BuildObjectInfo(uint32 ObjectIndex,FNetObjectFilterAddObjectParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489379)

<a id="sym-1493426"></a>

## UNetObjectGridFilter::FCellBox::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 312 · function

```
bool UNetObjectGridFilter::FCellBox::operator ==(const UNetObjectGridFilter::FCellBox & Other) const
```

Границы Ctags · строки 312–315

```
314 Возвращает (MinX == Other.MinX) & (MinY == Other.MinY) & (MaxX == Other.MaxX) & (MaxY == Other.MaxY)
```

<a id="sym-1493427"></a>

## UNetObjectGridFilter::FCellBox::operator !=

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.h, строка 317 · function

```
bool UNetObjectGridFilter::FCellBox::operator !=(const UNetObjectGridFilter::FCellBox & Other) const
```

Границы Ctags · строки 317–320

```
319 Возвращает (MinX != Other.MinX) | (MinY != Other.MinY) | (MaxX != Other.MaxX) | (MaxY != Other.MaxY)
```

<a id="sym-1493428"></a>

## UNetObjectParentRelevancyGridFilter::OnInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 38 · prototype

```
void UNetObjectParentRelevancyGridFilter::OnInit(const FNetObjectFilterInitParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489460)

<a id="sym-1493429"></a>

## UNetObjectParentRelevancyGridFilter::OnDeinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 39 · prototype

```
void UNetObjectParentRelevancyGridFilter::OnDeinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489461)

<a id="sym-1493430"></a>

## UNetObjectParentRelevancyGridFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 40 · prototype

```
void UNetObjectParentRelevancyGridFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489462)

<a id="sym-1493431"></a>

## UNetObjectParentRelevancyGridFilter::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 41 · prototype

```
bool UNetObjectParentRelevancyGridFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectNetIndex,FNetObjectFilterAddObjectParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489463)

<a id="sym-1493432"></a>

## UNetObjectParentRelevancyGridFilter::RemoveObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 42 · prototype

```
void UNetObjectParentRelevancyGridFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectNetIndex,const FNetObjectFilteringInfo & Info)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489464)

<a id="sym-1493433"></a>

## UNetObjectParentRelevancyGridFilter::PreFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 43 · prototype

```
void UNetObjectParentRelevancyGridFilter::PreFilter(FNetObjectPreFilteringParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489465)

<a id="sym-1493434"></a>

## UNetObjectParentRelevancyGridFilter::Filter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 44 · prototype

```
void UNetObjectParentRelevancyGridFilter::Filter(FNetObjectFilteringParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489469)

<a id="sym-1493435"></a>

## UNetObjectParentRelevancyGridFilter::PrintDebugInfoForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 45 · prototype

```
FString UNetObjectParentRelevancyGridFilter::PrintDebugInfoForObject(const FDebugInfoParams & Params,UE::Net::FInternalNetRefIndex ObjectNetIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489471)

<a id="sym-1493436"></a>

## UNetObjectParentRelevancyGridFilter::BuildParentChain

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.h, строка 60 · prototype

```
void UNetObjectParentRelevancyGridFilter::BuildParentChain(UE::Net::FInternalNetRefIndex ChildNetIndex,FParentChain & OutChain,const UE::Net::FInternalNetRefIndexManager & NetRefIndexManager,const UE::Net::FNetBitArrayView ObjectsInFilter) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489468)

Комментарий исходника

```
Walks the creation-dependency graph of the replicated object and fills OutChain.
```

<a id="sym-1493437"></a>

## FObjectScopeHysteresisProfile::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 15 · function

```
bool FObjectScopeHysteresisProfile::operator ==(FName Name) const
```

Результат определяет оператор == для левого операнда FilterProfileName и правого операнда Name.

AST · строки 15–18

```
17 Возвращает FilterProfileName == Name
```

<a id="sym-1493438"></a>

## UReplicationFilteringConfig::IsObjectScopeHysteresisEnabled

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 52 · prototype

```
bool UReplicationFilteringConfig::IsObjectScopeHysteresisEnabled() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493442)

<a id="sym-1493439"></a>

## UReplicationFilteringConfig::GetDefaultHysteresisFrameCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 53 · prototype

```
uint8 UReplicationFilteringConfig::GetDefaultHysteresisFrameCount() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493443)

<a id="sym-1493440"></a>

## UReplicationFilteringConfig::GetHysteresisUpdateConnectionThrottling

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 54 · prototype

```
uint8 UReplicationFilteringConfig::GetHysteresisUpdateConnectionThrottling() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493444)

<a id="sym-1493441"></a>

## UReplicationFilteringConfig::GetHysteresisProfiles

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 56 · prototype

```
const TArray<FObjectScopeHysteresisProfile> & UReplicationFilteringConfig::GetHysteresisProfiles() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493445)

<a id="sym-1493442"></a>

## UReplicationFilteringConfig::IsObjectScopeHysteresisEnabled

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 79 · function

```
bool UReplicationFilteringConfig::IsObjectScopeHysteresisEnabled() const
```

AST · строки 79–82

```
81 Возвращает bEnableObjectScopeHysteresis
```

<a id="sym-1493443"></a>

## UReplicationFilteringConfig::GetDefaultHysteresisFrameCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 84 · function

```
uint8 UReplicationFilteringConfig::GetDefaultHysteresisFrameCount() const
```

AST · строки 84–87

```
86 Возвращает DefaultHysteresisFrameCount
```

<a id="sym-1493444"></a>

## UReplicationFilteringConfig::GetHysteresisUpdateConnectionThrottling

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 89 · function

```
uint8 UReplicationFilteringConfig::GetHysteresisUpdateConnectionThrottling() const
```

AST · строки 89–92

```
91 Возвращает FMath::Clamp<uint8>(HysteresisUpdateConnectionThrottling, 1U, 128U)
```

<a id="sym-1493445"></a>

## UReplicationFilteringConfig::GetHysteresisProfiles

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/ReplicationFilteringConfig.h, строка 94 · function

```
const TArray<FObjectScopeHysteresisProfile> & UReplicationFilteringConfig::GetHysteresisProfiles() const
```

Границы Ctags · строки 94–97

```
96 Возвращает HysteresisProfiles
```

<a id="sym-1493446"></a>

## UE::Net::FSharedConnectionFilterStatus::SetFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 24 · prototype

```
bool UE::Net::FSharedConnectionFilterStatus::SetFilterStatus(FConnectionHandle ConnectionHandle,ENetFilterStatus FilterStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489750)

Комментарий исходника

```
Returns true if the filter status could be successfully set for the ConnectionHandle. A return value of false indicates either the connection handle is invalid or its ParentConnectionId doesn't match prior calls to SetFilterStatus.
```

<a id="sym-1493447"></a>

## UE::Net::FSharedConnectionFilterStatus::GetFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 27 · prototype

```
ENetFilterStatus UE::Net::FSharedConnectionFilterStatus::GetFilterStatus() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493456)

Комментарий исходника

```
Returns Disallowed if no connections have set the filter status to Allowed and returns Allowed otherwise.
```

<a id="sym-1493448"></a>

## UE::Net::FSharedConnectionFilterStatus::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 30 · prototype

```
void UE::Net::FSharedConnectionFilterStatus::RemoveConnection(FConnectionHandle ConnectionHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489751)

Комментарий исходника

```
Removes the filter status for ConnectionHandle. If it's a parent connection it will act as if all child connections were removed too and allow the instance to be used with a different ParentConnectionId.
```

<a id="sym-1493449"></a>

## UE::Net::FSharedConnectionFilterStatus::GetParentConnectionId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 33 · prototype

```
uint32 UE::Net::FSharedConnectionFilterStatus::GetParentConnectionId() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493457)

Комментарий исходника

```
Returns the parent connection ID the group operates on or InvalidConnectionId if no valid connection handles ever set filter status.
```

<a id="sym-1493450"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::SetFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 45 · prototype

```
void UE::Net::FSharedConnectionFilterStatusCollection::SetFilterStatus(FConnectionHandle ConnectionHandle,ENetFilterStatus FilterStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489752)

<a id="sym-1493451"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::GetFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 48 · prototype

```
ENetFilterStatus UE::Net::FSharedConnectionFilterStatusCollection::GetFilterStatus(uint32 ParentConnectionId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489754)

Комментарий исходника

```
Returns Disallowed if no connections with the supplied ParentConnectionId have set the filter status to Allowed. If at least one connection with the ParentConnectionId allows replication then Allowed is returned.
```

<a id="sym-1493452"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 51 · prototype

```
void UE::Net::FSharedConnectionFilterStatusCollection::RemoveConnection(FConnectionHandle ConnectionHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489753)

Комментарий исходника

```
Remove a connection from filter status records. If it's a parent connection the corresponding FConnectionHandleFilterGroup will be removed altogether.
```

<a id="sym-1493453"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::FindSharedConnectionFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 54 · prototype

```
FSharedConnectionFilterStatus * UE::Net::FSharedConnectionFilterStatusCollection::FindSharedConnectionFilterStatus(uint32 ParentConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489755)

<a id="sym-1493454"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::FindSharedConnectionFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 55 · prototype

```
const FSharedConnectionFilterStatus * UE::Net::FSharedConnectionFilterStatusCollection::FindSharedConnectionFilterStatus(uint32 ParentConnectionId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489756)

<a id="sym-1493455"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::FindOrAddSharedConnectionFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 56 · prototype

```
FSharedConnectionFilterStatus & UE::Net::FSharedConnectionFilterStatusCollection::FindOrAddSharedConnectionFilterStatus(uint32 ParentConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489757)

<a id="sym-1493456"></a>

## UE::Net::FSharedConnectionFilterStatus::GetFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 61 · function

```
ENetFilterStatus UE::Net::FSharedConnectionFilterStatus::GetFilterStatus() const
```

AST · строки 61–64

```
63 Возвращает AllowConnections.IsEmpty() ? ENetFilterStatus::Disallow : ENetFilterStatus::Allow
```

<a id="sym-1493457"></a>

## UE::Net::FSharedConnectionFilterStatus::GetParentConnectionId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.h, строка 66 · function

```
uint32 UE::Net::FSharedConnectionFilterStatus::GetParentConnectionId() const
```

AST · строки 66–69

```
68 Возвращает ParentConnectionId
```

<a id="sym-1493458"></a>

## UE::Net::IsValidInternalNetRefIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/InternalNetRefIndexManager.h, строка 31 · function

```
bool UE::Net::IsValidInternalNetRefIndex(const FInternalNetRefIndex NetIndex)
```

Результат определяет оператор != для левого операнда NetIndex и правого операнда InvalidInternalNetRefIndex.

AST · строки 31–34

```
33 Возвращает NetIndex != InvalidInternalNetRefIndex
```

<a id="sym-1493459"></a>

## UE::Net::FInternalNetRefIndexManager::FInternalNetRefIndexManager

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/InternalNetRefIndexManager.h, строка 43 · prototype

```
UE::Net::FInternalNetRefIndexManager::FInternalNetRefIndexManager()
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1493460"></a>

## UE::Net::FInternalNetRefIndexManager::FInternalNetRefIndexManager

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/InternalNetRefIndexManager.h, строка 44 · prototype

```
UE::Net::FInternalNetRefIndexManager::FInternalNetRefIndexManager(const UE::Net::Private::FNetRefHandleManager & InNetRefHandleManager)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489758)

<a id="sym-1493461"></a>

## UE::Net::FInternalNetRefIndexManager::GetCreationDependencies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/InternalNetRefIndexManager.h, строка 50 · prototype

```
TConstArrayView<FInternalNetRefIndex> UE::Net::FInternalNetRefIndexManager::GetCreationDependencies(FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489759)

Комментарий исходника

```
Returns the creation-dependency parents of the replicated object.
Empty view if the object has none.
```

<a id="sym-1493462"></a>

## UE::Net::FInternalNetRefIndexManager::GetCreationDependents

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/InternalNetRefIndexManager.h, строка 56 · prototype

```
TConstArrayView<FInternalNetRefIndex> UE::Net::FInternalNetRefIndexManager::GetCreationDependents(FInternalNetRefIndex ParentIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489760)

Комментарий исходника

```
Returns the creation-dependent children of the replicated object.
Empty view if the object has none.
```

<a id="sym-1493463"></a>

## UE::Net::FInternalNetRefIndexManager::GetObjectsWithCreationDependencies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/InternalNetRefIndexManager.h, строка 59 · prototype

```
const FNetBitArrayView UE::Net::FInternalNetRefIndexManager::GetObjectsWithCreationDependencies() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489761)

Комментарий исходника

```
Returns the list of replicated objects that have creation dependencies.
```

<a id="sym-1493464"></a>

## UE::Net::FInternalNetRefIndexManager::GetObjectsWithDirtyCreationDependencies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/InternalNetRefIndexManager.h, строка 62 · prototype

```
const FNetBitArrayView UE::Net::FInternalNetRefIndexManager::GetObjectsWithDirtyCreationDependencies() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489762)

Комментарий исходника

```
Returns the list of replicated objects whose creation dependencies were mutated this frame. Cleared at end of PreSendUpdate.
```

<a id="sym-1493465"></a>

## UE::Net::FInternalNetRefIndexManager::PrintObjectFromIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/InternalNetRefIndexManager.h, строка 65 · prototype

```
FString UE::Net::FInternalNetRefIndexManager::PrintObjectFromIndex(FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489763)

Комментарий исходника

```
Returns the readable debug info identifying the replicated object. Useful for log, ensure, etc.
```

<a id="sym-1493466"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLog.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIrisCreationFlow,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1493467"></a>

## UE::Net::CreationFlowLog::IsTracedClass

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLog.h, строка 29 · prototype

```
bool UE::Net::CreationFlowLog::IsTracedClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489768)

Комментарий исходника

```
Returns true if Class or any of its parents matches the configured filter list.
```

<a id="sym-1493468"></a>

## UE::Net::CreationFlowLog::ShouldEmitForConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLog.h, строка 32 · prototype

```
bool UE::Net::CreationFlowLog::ShouldEmitForConnection(const UObject * Instance,uint32 OwningConnectionId,uint32 TargetConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489769)

Комментарий исходника

```
Returns true if Instance's Class is traced for TargetConnectionId
```

<a id="sym-1493469"></a>

## UE::Net::CreationFlowLog::ClearCache

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLog.h, строка 35 · prototype

```
void UE::Net::CreationFlowLog::ClearCache()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489770)

Комментарий исходника

```
Drop all cached match results so future lookups re-resolve against the current config.
```

<a id="sym-1493470"></a>

## UE::Net::CreationFlowLog::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLog.h, строка 38 · prototype

```
void UE::Net::CreationFlowLog::Init()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489771)

Комментарий исходника

```
Register the PostGarbageCollect prune hook. Called from FIrisCoreModule::StartupModule.
```

<a id="sym-1493471"></a>

## UE::Net::CreationFlowLog::Shutdown

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLog.h, строка 41 · prototype

```
void UE::Net::CreationFlowLog::Shutdown()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489772)

Комментарий исходника

```
Unregister the PostGarbageCollect prune hook. Called from FIrisCoreModule::ShutdownModule.
```

<a id="sym-1493472"></a>

## UIrisCreationFlowLogConfig::GetConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLogConfig.h, строка 37 · prototype

```
const UIrisCreationFlowLogConfig * UIrisCreationFlowLogConfig::GetConfig()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489773)

<a id="sym-1493473"></a>

## UIrisCreationFlowLogConfig::GetClassFilters

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLogConfig.h, строка 38 · prototype

```
TConstArrayView<FCreationFlowLogClassConfig> UIrisCreationFlowLogConfig::GetClassFilters() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489774)

<a id="sym-1493474"></a>

## UIrisCreationFlowLogConfig::PostReloadConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/IrisCreationFlowLogConfig.h, строка 40 · prototype

```
void UIrisCreationFlowLogConfig::PostReloadConfig(class FProperty * PropertyToLoad)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489775)

<a id="sym-1493475"></a>

## UE::Net::FNameTokenStore::UE_NONCOPYABLE

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 16 · prototype

```
UE::Net::FNameTokenStore::UE_NONCOPYABLE(FNameTokenStore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1493476"></a>

## UE::Net::FNameTokenStore::FNameTokenStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 18 · prototype

```
UE::Net::FNameTokenStore::FNameTokenStore(FNetTokenStore & TokenStore)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489806)

<a id="sym-1493477"></a>

## UE::Net::FNameTokenStore::GetOrCreateToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 21 · prototype

```
FNetToken UE::Net::FNameTokenStore::GetOrCreateToken(FName Name)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489804)

Комментарий исходника

```
Create a NetToken for the provided name
```

<a id="sym-1493478"></a>

## UE::Net::FNameTokenStore::ResolveToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 24 · prototype

```
FName UE::Net::FNameTokenStore::ResolveToken(FNetToken Token,const FNetTokenStoreState * RemoteTokenStoreState=nullptr) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489807)

Комментарий исходника

```
Resolve NetToken, to resolve remote tokens RemoteTokenStoreState must be valid
```

<a id="sym-1493479"></a>

## UE::Net::FNameTokenStore::GetTokenStoreName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 26 · function

```
FName UE::Net::FNameTokenStore::GetTokenStoreName()
```

AST · строки 26–29

```
28 Возвращает NameTokenStoreName
```

<a id="sym-1493480"></a>

## UE::Net::FNameTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 33 · prototype

```
void UE::Net::FNameTokenStore::WriteTokenData(FNetSerializationContext & Context,FNetTokenStoreKey TokenStoreKey) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489808)

Комментарий исходника

```
Serialize data for a token, note there is not validation in this function
```

<a id="sym-1493481"></a>

## UE::Net::FNameTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 34 · prototype

```
void UE::Net::FNameTokenStore::WriteTokenData(FArchive & Archive,FNetTokenStoreKey TokenStoreKey,UPackageMap * Map=nullptr) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489809)

<a id="sym-1493482"></a>

## UE::Net::FNameTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 37 · prototype

```
FNetTokenStoreKey UE::Net::FNameTokenStore::ReadTokenData(FNetSerializationContext & Context,const FNetToken & NetToken)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489810)

Комментарий исходника

```
Read data for a token, returns a valid StoreKey if successful read
```

<a id="sym-1493483"></a>

## UE::Net::FNameTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 38 · prototype

```
FNetTokenStoreKey UE::Net::FNameTokenStore::ReadTokenData(FArchive & Archive,const FNetToken & NetToken,UPackageMap * Map=nullptr)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489811)

<a id="sym-1493484"></a>

## UE::Net::FNameTokenStore::GetOrCreateTokenStoreKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NameTokenStore.h, строка 41 · prototype

```
FNetTokenStoreKey UE::Net::FNameTokenStore::GetOrCreateTokenStoreKey(FName Name)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489805)

Комментарий исходника

```
Create and store data for Token
```

<a id="sym-1493485"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 44 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(ENetBlobFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1493486"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 73 · prototype

```
UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493487"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 74 · prototype

```
UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState(const FQuantizedBlobState &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1493488"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 75 · prototype

```
UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState(FQuantizedBlobState &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493489"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 76 · prototype

```
UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState(uint32 Size,uint32 Alignment,EMemoryAllocationFlags MemoryAllocationFlags=EMemoryAllocationFlags::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493490"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::~FQuantizedBlobState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 77 · prototype

```
UE::Net::FNetBlob::FQuantizedBlobState::~FQuantizedBlobState()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489834)

<a id="sym-1493491"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::operator =

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 79 · prototype

```
FQuantizedBlobState & UE::Net::FNetBlob::FQuantizedBlobState::operator =(const FQuantizedBlobState &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1493492"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::operator =

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 80 · prototype

```
FQuantizedBlobState & UE::Net::FNetBlob::FQuantizedBlobState::operator =(FQuantizedBlobState &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493493"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::GetStateBuffer

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 82 · function

```
uint8 * UE::Net::FNetBlob::FQuantizedBlobState::GetStateBuffer()
```

AST · строки 82–82

```
82 Возвращает StateBuffer
```

<a id="sym-1493494"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::GetStateBuffer

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 83 · function

```
const uint8 * UE::Net::FNetBlob::FQuantizedBlobState::GetStateBuffer() const
```

AST · строки 83–83

```
83 Возвращает StateBuffer
```

<a id="sym-1493495"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::Protect

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 86 · prototype

```
void UE::Net::FNetBlob::FQuantizedBlobState::Protect()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489835)

Комментарий исходника

```
Protects the state buffer such that a page fault will occur if something tries to modify its contents. The state must have been constructed with EMemoryAllocationFlags::Protectable.
```

<a id="sym-1493496"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::Unprotect

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 89 · prototype

```
void UE::Net::FNetBlob::FQuantizedBlobState::Unprotect()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489836)

Комментарий исходника

```
Allows the state buffer to be modified again if it was protected.
```

<a id="sym-1493497"></a>

## UE::Net::FNetBlob::FNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 98 · prototype

```
UE::Net::FNetBlob::FNetBlob(const FNetBlobCreationInfo &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489812)

Комментарий исходника

```
Construct a NetBlob with reference count zero.
```

<a id="sym-1493498"></a>

## UE::Net::FNetBlob::SetState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 101 · prototype

```
void UE::Net::FNetBlob::SetState(const TRefCountPtr<const FReplicationStateDescriptor> & BlobDescriptor,FQuantizedBlobState && QuantizedBlobState)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489814)

Комментарий исходника

```
Set the blob state. Use when there's a descriptor to avoid having to override serialization functions.
```

<a id="sym-1493499"></a>

## UE::Net::FNetBlob::GetCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 104 · function

```
const FNetBlobCreationInfo & UE::Net::FNetBlob::GetCreationInfo() const
```

Границы Ctags · строки 104–104

```
104 Возвращает CreationInfo
```

<a id="sym-1493500"></a>

## UE::Net::FNetBlob::IsReliable

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 107 · function

```
bool UE::Net::FNetBlob::IsReliable() const
```

AST · строки 107–107

```
107 Возвращает EnumHasAnyFlags(GetCreationInfo().Flags, ENetBlobFlags::Reliable)
```

<a id="sym-1493501"></a>

## UE::Net::FNetBlob::GetReplicationStateDescriptor

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 110 · function

```
const FReplicationStateDescriptor * UE::Net::FNetBlob::GetReplicationStateDescriptor() const
```

Возвращает результат BlobDescriptor.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает BlobDescriptor.GetReference()
```

<a id="sym-1493502"></a>

## UE::Net::FNetBlob::SerializeCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 113 · prototype

```
void UE::Net::FNetBlob::SerializeCreationInfo(FNetSerializationContext & Context,const FNetBlobCreationInfo & CreationInfo)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489815)

Комментарий исходника

```
Serializes the necessary parts of the creation info so that the blob can be recreated on the receiving side.
```

<a id="sym-1493503"></a>

## UE::Net::FNetBlob::DeserializeCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 116 · prototype

```
void UE::Net::FNetBlob::DeserializeCreationInfo(FNetSerializationContext & Context,FNetBlobCreationInfo & OutCreationInfo)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489816)

Комментарий исходника

```
Deserializes the necessary parts of the creation info so that the correct blob can be created.
```

<a id="sym-1493504"></a>

## UE::Net::FNetBlob::SerializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 119 · prototype

```
void UE::Net::FNetBlob::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489817)

Комментарий исходника

```
Serialize the blob together with/targeting a specific object knowing the NetHandle has already been serialized.
```

<a id="sym-1493505"></a>

## UE::Net::FNetBlob::DeserializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 122 · prototype

```
void UE::Net::FNetBlob::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489818)

Комментарий исходника

```
Deserialize a blob that was serialized with SerializeWithObject.
```

<a id="sym-1493506"></a>

## UE::Net::FNetBlob::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 125 · prototype

```
void UE::Net::FNetBlob::Serialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489819)

Комментарий исходника

```
Serialize the blob.
```

<a id="sym-1493507"></a>

## UE::Net::FNetBlob::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 128 · prototype

```
void UE::Net::FNetBlob::Deserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489820)

Комментарий исходника

```
Deserialize a blob that was serialized with Serialize.
```

<a id="sym-1493508"></a>

## UE::Net::FNetBlob::CollectObjectReferences

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 131 · prototype

```
void UE::Net::FNetBlob::CollectObjectReferences(FNetSerializationContext & Context,FNetReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489821)

Комментарий исходника

```
Collect object references from quantized data
```

<a id="sym-1493509"></a>

## UE::Net::FNetBlob::AddRef

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 134 · function

```
void UE::Net::FNetBlob::AddRef() const
```

AST с фрагментами · строки 134–144

```
136 Операция — UE_AUTORTFM_OPEN { ++RefCount; }
140 Вложенное определение — UE_AUTORTFM_ONABORT(this)
143 Операция — ;
```

<a id="sym-1493510"></a>

## UE::Net::FNetBlob::Release

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 147 · prototype

```
void UE::Net::FNetBlob::Release() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489824)

Комментарий исходника

```
Removes a reference. When the reference count reaches zero the blob will be deleted. A blob is created with reference count zero.
```

<a id="sym-1493511"></a>

## UE::Net::FNetBlob::GetRefCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 150 · function

```
int32 UE::Net::FNetBlob::GetRefCount() const
```

AST с фрагментами · строки 150–158

```
152 Объявляет — int32 ReturnVal = 0;
153 Операция — UE_AUTORTFM_OPEN { ReturnVal = RefCount; }
157 Возвращает ReturnVal
```

<a id="sym-1493512"></a>

## UE::Net::FNetBlob::HasExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 161 · function

```
bool UE::Net::FNetBlob::HasExports() const
```

AST · строки 161–161

```
161 Возвращает EnumHasAnyFlags(GetCreationInfo().Flags, ENetBlobFlags::HasExports)
```

<a id="sym-1493513"></a>

## UE::Net::FNetBlob::CallGetNetObjectReferenceExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 164 · function

```
TArrayView<const FNetObjectReference> UE::Net::FNetBlob::CallGetNetObjectReferenceExports() const
```

Возвращает результат GetNetObjectReferenceExports без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает GetNetObjectReferenceExports()
```

<a id="sym-1493514"></a>

## UE::Net::FNetBlob::CallGetNetTokenExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 167 · function

```
TArrayView<const FNetToken> UE::Net::FNetBlob::CallGetNetTokenExports() const
```

Возвращает результат GetNetTokenExports без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает GetNetTokenExports()
```

<a id="sym-1493515"></a>

## UE::Net::FNetBlob::FNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 170 · prototype

```
UE::Net::FNetBlob::FNetBlob(const FNetBlob &)
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1493516"></a>

## UE::Net::FNetBlob::operator =

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 171 · prototype

```
FNetBlob & UE::Net::FNetBlob::operator =(const FNetBlob &)
```

Явное объявление · строки 171–171

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1493517"></a>

## UE::Net::FNetBlob::~FNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 174 · prototype

```
UE::Net::FNetBlob::~FNetBlob()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489813)

Комментарий исходника

```
The destructor will free dynamic state, if present, in the state buffer and remove a reference to the descriptor.
```

<a id="sym-1493518"></a>

## UE::Net::FNetBlob::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 177 · prototype

```
TArrayView<const FNetObjectReference> UE::Net::FNetBlob::GetNetObjectReferenceExports() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489825)

Комментарий исходника

```
Override to return the object references that need to be exported.
```

<a id="sym-1493519"></a>

## UE::Net::FNetBlob::GetNetTokenExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 180 · prototype

```
TArrayView<const FNetToken> UE::Net::FNetBlob::GetNetTokenExports() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489826)

Комментарий исходника

```
Override to return NetTokenExports that need to be exported, mostly relevant for pre-serialized blobs.
```

<a id="sym-1493520"></a>

## UE::Net::FNetBlob::SerializeBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 183 · prototype

```
void UE::Net::FNetBlob::SerializeBlob(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489822)

Комментарий исходника

```
Serializes the state if there's a valid descriptor and state buffer.
```

<a id="sym-1493521"></a>

## UE::Net::FNetBlob::DeserializeBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 186 · prototype

```
void UE::Net::FNetBlob::DeserializeBlob(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489823)

Комментарий исходника

```
Deserializes the state if there's a valid descriptor and state buffer.
```

<a id="sym-1493522"></a>

## UE::Net::FNetObjectAttachment::FNetObjectAttachment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 209 · prototype

```
UE::Net::FNetObjectAttachment::FNetObjectAttachment(const FNetBlobCreationInfo &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489827)

<a id="sym-1493523"></a>

## UE::Net::FNetObjectAttachment::GetNetObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 210 · function

```
const FNetObjectReference & UE::Net::FNetObjectAttachment::GetNetObjectReference() const
```

Границы Ctags · строки 210–210

```
210 Возвращает NetObjectReference
```

<a id="sym-1493524"></a>

## UE::Net::FNetObjectAttachment::GetTargetObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 211 · function

```
const FNetObjectReference & UE::Net::FNetObjectAttachment::GetTargetObjectReference() const
```

Границы Ctags · строки 211–211

```
211 Возвращает TargetObjectReference
```

<a id="sym-1493525"></a>

## UE::Net::FNetObjectAttachment::~FNetObjectAttachment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 214 · prototype

```
UE::Net::FNetObjectAttachment::~FNetObjectAttachment()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489828)

<a id="sym-1493526"></a>

## UE::Net::FNetObjectAttachment::SerializeObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 217 · prototype

```
void UE::Net::FNetObjectAttachment::SerializeObjectReference(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489829)

Комментарий исходника

```
Serializes the owner and subobject reference.
```

<a id="sym-1493527"></a>

## UE::Net::FNetObjectAttachment::DeserializeObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 220 · prototype

```
void UE::Net::FNetObjectAttachment::DeserializeObjectReference(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489830)

Комментарий исходника

```
Serializes the owner and subobject reference.
```

<a id="sym-1493528"></a>

## UE::Net::FNetObjectAttachment::SerializeSubObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 223 · prototype

```
void UE::Net::FNetObjectAttachment::SerializeSubObjectReference(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489831)

Комментарий исходника

```
Serializes only the subobject reference and assumes the passed NetHandle is the owner.
```

<a id="sym-1493529"></a>

## UE::Net::FNetObjectAttachment::DeserializeSubObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 226 · prototype

```
void UE::Net::FNetObjectAttachment::DeserializeSubObjectReference(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489832)

Комментарий исходника

```
Deserializes a subobject reference that was serialized using SerializeSubObjectReference with the same NetHandle.
```

<a id="sym-1493530"></a>

## UE::Net::FNetObjectAttachment::SetNetObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 229 · prototype

```
void UE::Net::FNetObjectAttachment::SetNetObjectReference(const FNetObjectReference & InQueueOwnerReference,const FNetObjectReference & InTargetObjectReference)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493533)

Комментарий исходника

```
Set the owner and subobject references.
```

<a id="sym-1493531"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 241 · function

```
UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState(FNetBlob::FQuantizedBlobState && Other)
```

Границы Ctags · строки 241–250

```
243 Записывает в StateBuffer значение Other.StateBuffer
244 Записывает в MemoryAllocationFlags значение Other.MemoryAllocationFlags
245 Записывает в AllocationSize значение Other.AllocationSize
247 Записывает в Other.StateBuffer значение nullptr
248 Записывает в Other.MemoryAllocationFlags значение EMemoryAllocationFlags::None
249 Записывает в Other.AllocationSize значение 0
```

<a id="sym-1493532"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::operator =

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 252 · function

```
FNetBlob::FQuantizedBlobState & UE::Net::FNetBlob::FQuantizedBlobState::operator =(FNetBlob::FQuantizedBlobState && Other)
```

Границы Ctags · строки 252–268

```
254 Если (StateBuffer)
256   Вызывает Unprotect()
257   Вызывает FMemory::Free(StateBuffer)
260 Записывает в StateBuffer значение Other.StateBuffer
261 Записывает в MemoryAllocationFlags значение Other.MemoryAllocationFlags
262 Записывает в AllocationSize значение Other.AllocationSize
264 Записывает в Other.StateBuffer значение nullptr
265 Записывает в Other.MemoryAllocationFlags значение EMemoryAllocationFlags::None
266 Записывает в Other.AllocationSize значение 0
267 Возвращает *this
```

<a id="sym-1493533"></a>

## UE::Net::FNetObjectAttachment::SetNetObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlob.h, строка 270 · function

```
void UE::Net::FNetObjectAttachment::SetNetObjectReference(const FNetObjectReference & InQueueOwnerReference,const FNetObjectReference & InTargetObjectReference)
```

AST · строки 270–277

```
272 Записывает в NetObjectReference значение InQueueOwnerReference
273 Если (InQueueOwnerReference != InTargetObjectReference)
275   Записывает в TargetObjectReference значение InTargetObjectReference
```

<a id="sym-1493534"></a>

## UE::Net::FNetBlobAssembler::FNetBlobAssembler

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.h, строка 24 · prototype

```
UE::Net::FNetBlobAssembler::FNetBlobAssembler()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489837)

<a id="sym-1493535"></a>

## UE::Net::FNetBlobAssembler::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.h, строка 27 · prototype

```
void UE::Net::FNetBlobAssembler::Init(const FNetBlobAssemblerInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489838)

Комментарий исходника

```
Initialize the NetBlobAssembler.
```

<a id="sym-1493536"></a>

## UE::Net::FNetBlobAssembler::AddPartialNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.h, строка 34 · prototype

```
void UE::Net::FNetBlobAssembler::AddPartialNetBlob(FNetSerializationContext & Context,FNetRefHandle RefHandle,const TRefCountPtr<FPartialNetBlob> & PartialNetBlob)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489839)

Комментарий исходника

```
Add the next expected part of the split blob. If it's the first part of a blob the effects of prior calls to this function are discarded.
@param Context FNetSerializationContext for error reporting. Call HasError() on it afterwards to check whether something went wrong.
@param NetHandle The NetHandle needs to remain constant for every call until the original blob has been assembled or the first part of a new blob is added.
```

<a id="sym-1493537"></a>

## UE::Net::FNetBlobAssembler::IsReadyToAssemble

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.h, строка 37 · function

```
bool UE::Net::FNetBlobAssembler::IsReadyToAssemble() const
```

AST · строки 37–37

```
37 Возвращает bIsReadyToAssemble
```

<a id="sym-1493538"></a>

## UE::Net::FNetBlobAssembler::IsSequenceBroken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.h, строка 40 · function

```
bool UE::Net::FNetBlobAssembler::IsSequenceBroken() const
```

AST · строки 40–40

```
40 Возвращает bIsBrokenSequence
```

<a id="sym-1493539"></a>

## UE::Net::FNetBlobAssembler::Assemble

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.h, строка 49 · prototype

```
TRefCountPtr<FNetBlob> UE::Net::FNetBlobAssembler::Assemble(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489840)

Комментарий исходника

```
Assemble all parts of the split blob.
@param Context FNetSerializationContext for error reporting. Call HasError() on it afterwards to check whether something went wrong.
@return The assembled blob.
@note IsReadyToAssemble() must return true before calling this function.
@note After this function has been called it may not be called again until a new blob is ready to be assembled.
```

<a id="sym-1493540"></a>

## INetBlobReceiver::CreateNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 29 · prototype

```
TRefCountPtr<UE::Net::FNetBlob> INetBlobReceiver::CreateNetBlob(const FNetBlobCreationInfo &) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1493541"></a>

## INetBlobReceiver::OnNetBlobReceived

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 30 · prototype

```
void INetBlobReceiver::OnNetBlobReceived(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> &)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1493542"></a>

## UNetBlobHandler::~UNetBlobHandler

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 48 · prototype

```
UNetBlobHandler::~UNetBlobHandler()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489842)

<a id="sym-1493543"></a>

## UNetBlobHandler::CreateNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 51 · prototype

```
TRefCountPtr<FNetBlob> UNetBlobHandler::CreateNetBlob(UE::Net::ENetBlobFlags Flags) const
```

Комментарий исходника

```
Create a blob that the handler can process. Forwards to the virtual CreateNetBlob.
```

<a id="sym-1493544"></a>

## UNetBlobHandler::GetNetBlobType

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 54 · function

```
UE::Net::FNetBlobType UNetBlobHandler::GetNetBlobType() const
```

AST · строки 54–54

```
54 Возвращает NetBlobType
```

<a id="sym-1493545"></a>

## UNetBlobHandler::AddConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 57 · prototype

```
void UNetBlobHandler::AddConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489843)

Комментарий исходника

```
Called when a connection is added. For handler specific connection handling.
```

<a id="sym-1493546"></a>

## UNetBlobHandler::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 60 · prototype

```
void UNetBlobHandler::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489844)

Комментарий исходника

```
Called when a connection is removed. For handler specific connection handling.
```

<a id="sym-1493547"></a>

## UNetBlobHandler::UNetBlobHandler

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 63 · prototype

```
UNetBlobHandler::UNetBlobHandler()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489841)

<a id="sym-1493548"></a>

## UNetBlobHandler::CreateNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 69 · prototype

```
TRefCountPtr<FNetBlob> UNetBlobHandler::CreateNetBlob(const FNetBlobCreationInfo &) const
```

Комментарий исходника

```
Override to create the NetBlob. This will be called when receiving a NetBlob of the type this handler is responsible for.
```

<a id="sym-1493549"></a>

## UNetBlobHandler::OnNetBlobReceived

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 72 · prototype

```
void UNetBlobHandler::OnNetBlobReceived(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> &)
```

Комментарий исходника

```
Override to process the NetBlob when it's received.
```

<a id="sym-1493550"></a>

## UNetBlobHandler::CreateNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/NetBlobHandler.h, строка 81 · function

```
TRefCountPtr<UE::Net::FNetBlob> UNetBlobHandler::CreateNetBlob(UE::Net::ENetBlobFlags Flags) const
```

AST · строки 81–87

```
83 Объявляет — FNetBlobCreationInfo CreationInfo;
84 Записывает в CreationInfo.Flags значение Flags
85 Записывает в CreationInfo.Type значение GetNetBlobType()
86 Возвращает CreateNetBlob(CreationInfo)
```

<a id="sym-1493551"></a>

## UE::Net::FPartialNetBlob::SplitNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 25 · prototype

```
bool UE::Net::FPartialNetBlob::SplitNetBlob(FNetSerializationContext & Context,const FNetBlobCreationInfo & CreationInfo,const FSplitParams & SplitParams,const TRefCountPtr<FNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs)
```

Комментарий исходника

```
Split a NetBlob into multiple PartialNetBlobs. The blob will be split even if the original one didn't need it.
```

<a id="sym-1493552"></a>

## UE::Net::FPartialNetBlob::SplitNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 28 · prototype

```
bool UE::Net::FPartialNetBlob::SplitNetBlob(const FNetBlobCreationInfo & CreationInfo,const FSplitParams & SplitParams,const TRefCountPtr<FRawDataNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490037)

Комментарий исходника

```
Split a RawDataNetBlob into multiple PartialNetBlobs. The blob will be split even if the original one didn't need it.
```

<a id="sym-1493553"></a>

## UE::Net::FPartialNetBlob::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 36 · prototype

```
UE::Net::FPartialNetBlob::FRIEND_ENUM_CLASS_FLAGS(ESequenceFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1493554"></a>

## UE::Net::FPartialNetBlob::FPartialNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 38 · prototype

```
UE::Net::FPartialNetBlob::FPartialNetBlob(const FNetBlobCreationInfo & CreationInfo)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490025)

<a id="sym-1493555"></a>

## UE::Net::FPartialNetBlob::GetPartCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 41 · function

```
uint32 UE::Net::FPartialNetBlob::GetPartCount() const
```

AST · строки 41–41

```
41 Возвращает (IsFirstPart() ? PartCount : 0U)
```

<a id="sym-1493556"></a>

## UE::Net::FPartialNetBlob::IsFirstPart

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 43 · function

```
bool UE::Net::FPartialNetBlob::IsFirstPart() const
```

Возвращает результат EnumHasAnyFlags с аргументами SequenceFlags, ESequenceFlags::IsFirstPart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает EnumHasAnyFlags(SequenceFlags, ESequenceFlags::IsFirstPart)
```

<a id="sym-1493557"></a>

## UE::Net::FPartialNetBlob::GetSequenceNumber

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 45 · function

```
uint32 UE::Net::FPartialNetBlob::GetSequenceNumber() const
```

AST · строки 45–45

```
45 Возвращает SequenceNumber
```

<a id="sym-1493558"></a>

## UE::Net::FPartialNetBlob::GetPayloadBitCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 47 · function

```
uint32 UE::Net::FPartialNetBlob::GetPayloadBitCount() const
```

AST · строки 47–47

```
47 Возвращает PayloadBitCount
```

<a id="sym-1493559"></a>

## UE::Net::FPartialNetBlob::GetPayload

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 48 · function

```
const uint32 * UE::Net::FPartialNetBlob::GetPayload() const
```

Возвращает результат Payload.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Payload.GetData()
```

<a id="sym-1493560"></a>

## UE::Net::FPartialNetBlob::GetOriginalCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 50 · function

```
const FNetBlobCreationInfo & UE::Net::FPartialNetBlob::GetOriginalCreationInfo() const
```

Границы Ctags · строки 50–50

```
50 Возвращает OriginalCreationInfo
```

<a id="sym-1493561"></a>

## UE::Net::FPartialNetBlob::SetDebugName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 52 · function

```
void UE::Net::FPartialNetBlob::SetDebugName(const FNetDebugName & InDebugName)
```

Выполняет присваивание DebugName из InDebugName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в DebugName значение InDebugName
```

<a id="sym-1493562"></a>

## UE::Net::FPartialNetBlob::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 56 · prototype

```
TArrayView<const FNetObjectReference> UE::Net::FPartialNetBlob::GetNetObjectReferenceExports() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490026)

<a id="sym-1493563"></a>

## UE::Net::FPartialNetBlob::GetNetTokenExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 57 · prototype

```
TArrayView<const FNetToken> UE::Net::FPartialNetBlob::GetNetTokenExports() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490027)

<a id="sym-1493564"></a>

## UE::Net::FPartialNetBlob::SerializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 59 · prototype

```
void UE::Net::FPartialNetBlob::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490028)

<a id="sym-1493565"></a>

## UE::Net::FPartialNetBlob::DeserializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 60 · prototype

```
void UE::Net::FPartialNetBlob::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490029)

<a id="sym-1493566"></a>

## UE::Net::FPartialNetBlob::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 62 · prototype

```
void UE::Net::FPartialNetBlob::Serialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490030)

<a id="sym-1493567"></a>

## UE::Net::FPartialNetBlob::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 63 · prototype

```
void UE::Net::FPartialNetBlob::Deserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490031)

<a id="sym-1493568"></a>

## UE::Net::FPartialNetBlob::InternalSerialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 65 · prototype

```
void UE::Net::FPartialNetBlob::InternalSerialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490032)

<a id="sym-1493569"></a>

## UE::Net::FPartialNetBlob::InternalDeserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 66 · prototype

```
void UE::Net::FPartialNetBlob::InternalDeserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490033)

<a id="sym-1493570"></a>

## UE::Net::FPartialNetBlob::InternalSerializeBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 68 · prototype

```
void UE::Net::FPartialNetBlob::InternalSerializeBlob(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490034)

<a id="sym-1493571"></a>

## UE::Net::FPartialNetBlob::InternalDeserializeBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 69 · prototype

```
void UE::Net::FPartialNetBlob::InternalDeserializeBlob(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490035)

<a id="sym-1493572"></a>

## UE::Net::FPartialNetBlob::SplitPayload

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/PartialNetBlob.h, строка 84 · prototype

```
void UE::Net::FPartialNetBlob::SplitPayload(const FPayloadSplitParams & SplitParams,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1491.md#sym-1490036) · [строка 264](symbols-1491.md#sym-1490037)

<a id="sym-1493573"></a>

## UE::Net::FRawDataNetBlob::FRawDataNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 20 · prototype

```
UE::Net::FRawDataNetBlob::FRawDataNetBlob(const FNetBlobCreationInfo &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490054)

<a id="sym-1493574"></a>

## UE::Net::FRawDataNetBlob::SetRawData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 29 · prototype

```
void UE::Net::FRawDataNetBlob::SetRawData(TArray<uint32> && RawData,uint32 RawDataBitCount)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490055)

Комментарий исходника

```
Set the raw data via moving an array.
@param RawData The array to be moved.
@param RawDataBitCount The number of bits that should be serialized.
       If RawDataBitCount is not a multiple of 32 then the (RawDataBitCount % 32)
       least significant bits of the last uint32 are serialized.
```

<a id="sym-1493575"></a>

## UE::Net::FRawDataNetBlob::SetRawData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 38 · prototype

```
void UE::Net::FRawDataNetBlob::SetRawData(const TArrayView<const uint32> RawData,uint32 RawDataBitCount)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490056)

Комментарий исходника

```
Set the raw data. The data is copied.
@param RawData The data to be copied.
@param RawDataBitCount The number of bits that should be serialized.
       If RawDataBitCount is not a multiple of 32 then the (RawDataBitCount % 32)
       least significant bits of the last uint32 are serialized.
```

<a id="sym-1493576"></a>

## UE::Net::FRawDataNetBlob::GetRawData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 41 · function

```
TArrayView<const uint32> UE::Net::FRawDataNetBlob::GetRawData() const
```

AST · строки 41–41

```
41 Возвращает MakeArrayView(RawData.GetData(), RawData.Num())
```

<a id="sym-1493577"></a>

## UE::Net::FRawDataNetBlob::GetRawDataBitCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 44 · function

```
uint32 UE::Net::FRawDataNetBlob::GetRawDataBitCount() const
```

AST · строки 44–44

```
44 Возвращает RawDataBitCount
```

<a id="sym-1493578"></a>

## UE::Net::FRawDataNetBlob::InternalSerialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 48 · prototype

```
void UE::Net::FRawDataNetBlob::InternalSerialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490057)

Комментарий исходника

```
Serializes the raw data.
```

<a id="sym-1493579"></a>

## UE::Net::FRawDataNetBlob::InternalDeserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 51 · prototype

```
void UE::Net::FRawDataNetBlob::InternalDeserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490058)

Комментарий исходника

```
Deserializes the raw data.
```

<a id="sym-1493580"></a>

## UE::Net::FRawDataNetBlob::SerializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 54 · prototype

```
void UE::Net::FRawDataNetBlob::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490059)

<a id="sym-1493581"></a>

## UE::Net::FRawDataNetBlob::DeserializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 55 · prototype

```
void UE::Net::FRawDataNetBlob::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490060)

<a id="sym-1493582"></a>

## UE::Net::FRawDataNetBlob::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 57 · prototype

```
void UE::Net::FRawDataNetBlob::Serialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490061)

<a id="sym-1493583"></a>

## UE::Net::FRawDataNetBlob::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.h, строка 58 · prototype

```
void UE::Net::FRawDataNetBlob::Deserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490062)

<a id="sym-1493584"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FSequence::FSequence

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 38 · prototype

```
UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FSequence::FSequence()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493585"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FSequence::FSequence

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 39 · function

```
UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FSequence::FSequence(uint16 Value)
```

AST · строки 39–43

```
41 Записывает в Number значение Value & ((1U << NumberBitCount) - 1U)
42 Записывает в Count значение Value >> NumberBitCount
```

<a id="sym-1493586"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FSequence::ToUint16

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 45 · function

```
uint16 UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FSequence::ToUint16() const
```

AST · строки 45–48

```
47 Возвращает static_cast<uint16>((Count << NumberBitCount) | Number)
```

<a id="sym-1493587"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FReplicationRecord

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 54 · prototype

```
UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FReplicationRecord()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493588"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FReplicationRecord

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 55 · function

```
UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::FReplicationRecord(uint64 Value)
```

AST · строки 55–62

```
57 Перебор — for (unsigned Index : {3U, 2U, 1U, 0U})
59   Записывает в Sequences[Index] значение FSequence(Value & 0xFFFFU)
60   Обновляет Value операцией >>= с 16U
```

<a id="sym-1493589"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::ToUint64

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 64 · function

```
uint64 UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::ToUint64() const
```

AST · строки 64–73

```
66 Объявляет — uint64 Value = 0;
67 Перебор — for (unsigned Index : {0U, 1U, 2U, 3U})
69   Записывает в Value значение (Value << 16U) | Sequences[Index].ToUint16()
72 Возвращает Value
```

<a id="sym-1493590"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::IsValid

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 75 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::FReplicationRecord::IsValid() const
```

AST · строки 75–75

```
75 Возвращает (Sequences[0].Count | Sequences[1].Count | Sequences[2].Count | Sequences[3].Count) != 0U
```

<a id="sym-1493591"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReliableNetBlobQueue

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 85 · prototype

```
UE::Net::Private::FReliableNetBlobQueue::FReliableNetBlobQueue()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490063)

<a id="sym-1493592"></a>

## UE::Net::Private::FReliableNetBlobQueue::~FReliableNetBlobQueue

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 86 · prototype

```
UE::Net::Private::FReliableNetBlobQueue::~FReliableNetBlobQueue()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490064)

<a id="sym-1493593"></a>

## UE::Net::Private::FReliableNetBlobQueue::GetUnsentBlobCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 89 · function

```
uint32 UE::Net::Private::FReliableNetBlobQueue::GetUnsentBlobCount() const
```

AST · строки 89–89

```
89 Возвращает UnsentBlobCount
```

<a id="sym-1493594"></a>

## UE::Net::Private::FReliableNetBlobQueue::HasUnsentBlobs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 92 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::HasUnsentBlobs() const
```

AST · строки 92–92

```
92 Возвращает GetUnsentBlobCount() > 0
```

<a id="sym-1493595"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsAllSentAndAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 95 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::IsAllSentAndAcked() const
```

AST · строки 95–95

```
95 Возвращает FirstSeq == LastSeq && GetUnsentBlobCount() == 0
```

<a id="sym-1493596"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsSendWindowFull

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 98 · prototype

```
bool UE::Net::Private::FReliableNetBlobQueue::IsSendWindowFull() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493628)

Комментарий исходника

```
Returns whether the send window is full or not.
```

<a id="sym-1493597"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsSafeToDestroy

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 101 · prototype

```
bool UE::Net::Private::FReliableNetBlobQueue::IsSafeToDestroy() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490065)

Комментарий исходника

```
Returns true if it's safe to destroy this queue.
```

<a id="sym-1493598"></a>

## UE::Net::Private::FReliableNetBlobQueue::Enqueue

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 104 · prototype

```
bool UE::Net::Private::FReliableNetBlobQueue::Enqueue(const TRefCountPtr<FNetBlob> & Blob)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490075)

Комментарий исходника

```
Put a blob to be sent in the queue. Returns true if the blob was successfully queued and false if the queue was full.
```

<a id="sym-1493599"></a>

## UE::Net::Private::FReliableNetBlobQueue::Peek

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 107 · prototype

```
const TRefCountPtr<FNetBlob> * UE::Net::Private::FReliableNetBlobQueue::Peek()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490076)

Комментарий исходника

```
On the receiving end this will return a pointer to the next blob that can be processed.
```

<a id="sym-1493600"></a>

## UE::Net::Private::FReliableNetBlobQueue::Pop

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 110 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::Pop()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490077)

Комментарий исходника

```
On the receiving end this will remove the next blob to be processed from the queue. Call after processing the blob returned from Peek().
```

<a id="sym-1493601"></a>

## UE::Net::Private::FReliableNetBlobQueue::DequeueUnreliable

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 113 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::DequeueUnreliable(TArray<TRefCountPtr<FNetBlob>> & Unreliable)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490078)

Комментарий исходника

```
On the receiving end this will move all received unreliable NetBlobs to the array and release them from the queue. This breaks the ordering guarantees provided by using Peek and Pop. Reliable NetBlobs are unaffected by this operation.
```

<a id="sym-1493602"></a>

## UE::Net::Private::FReliableNetBlobQueue::GetUnreliableCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 116 · prototype

```
SIZE_T UE::Net::Private::FReliableNetBlobQueue::GetUnreliableCount() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490070)

Комментарий исходника

```
Count all unreliable blobs
```

<a id="sym-1493603"></a>

## UE::Net::Private::FReliableNetBlobQueue::DropUnreliable

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 119 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::DropUnreliable()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490071)

Комментарий исходника

```
On sending side this will drop all unreliable in the queue to avoid creating a backlog of unsent unreliable blobs
```

<a id="sym-1493604"></a>

## UE::Net::Private::FReliableNetBlobQueue::SerializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 130 · prototype

```
uint32 UE::Net::Private::FReliableNetBlobQueue::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle,FReplicationRecord & OutRecord)
```

Комментарий исходника

```
Serializes as many blobs as possible using their respective SerializeWithObject() method. It is assumed the NetRefHandle will be 
reconstructed somehow on the receiving end and passed to DeserializeWithObject().
This provides an opportunity for FNetObjectAttachments, such as FNetRPCs, to avoid serializing the same NetRefHandle redundantly.
@param Context A FNetSerializationContext.
@param RefHandle The handle for the blobs' target object.
@param OutRecord The record to pass to CommitReplicationRecord() if a packet containing the serialized data was sent.
@return The number of blobs that were serialized.
```

<a id="sym-1493605"></a>

## UE::Net::Private::FReliableNetBlobQueue::DeserializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 137 · prototype

```
uint32 UE::Net::Private::FReliableNetBlobQueue::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490073)

Комментарий исходника

```
Deserializes blobs with object using their respective DeserializeWithObject() method.
@return The number of blobs that were deserialized.
@see SerializeWithObject
```

<a id="sym-1493606"></a>

## UE::Net::Private::FReliableNetBlobQueue::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 145 · prototype

```
uint32 UE::Net::Private::FReliableNetBlobQueue::Serialize(FNetSerializationContext & Context,FReplicationRecord & OutRecord)
```

Комментарий исходника

```
Serializes as many blobs as possible using their respective Serialize() method.
@param Context A FNetSerializationContext.
@param OutRecord The record to pass to CommitReplicationRecord() if a packet containing the serialized data was sent.
@return The number of blobs that were serialized.
```

<a id="sym-1493607"></a>

## UE::Net::Private::FReliableNetBlobQueue::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 152 · prototype

```
uint32 UE::Net::Private::FReliableNetBlobQueue::Deserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490072)

Комментарий исходника

```
Deserializes blobs with object using their respective Deserialize() method.
@return The number of blobs that were deserialized.
@see Serialize
```

<a id="sym-1493608"></a>

## UE::Net::Private::FReliableNetBlobQueue::CommitReplicationRecord

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 158 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::CommitReplicationRecord(const FReplicationRecord & Record)
```

Комментарий исходника

```
Call after a packet containing serialized data was sent.
@see SerializeWithObject, Serialize
```

<a id="sym-1493609"></a>

## UE::Net::Private::FReliableNetBlobQueue::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 167 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,const FReplicationRecord & Record)
```

Комментарий исходника

```
For each packet for which CommitReplicationRecord() was called ProcessPacketDeliveryStatus() needs
to be called in the same order when it's known whether the packet was delivered or not.
@param Status Whether the packet was delivered or not or if the record should simply be discarded due to closing a connection.
@param Record The record that was obtained via a Serialize/SerializeWithObject call and passed to CommitReplicationRecord.
@see CommitReplicationRecord
```

<a id="sym-1493610"></a>

## UE::Net::Private::FReliableNetBlobQueue::SequenceToIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 177 · prototype

```
uint32 UE::Net::Private::FReliableNetBlobQueue::SequenceToIndex(uint32 Seq) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493629)

<a id="sym-1493611"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsSequenceAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 179 · prototype

```
bool UE::Net::Private::FReliableNetBlobQueue::IsSequenceAcked(uint32 Seq) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493631)

<a id="sym-1493612"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsIndexAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 180 · prototype

```
bool UE::Net::Private::FReliableNetBlobQueue::IsIndexAcked(uint32 Index) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493630)

<a id="sym-1493613"></a>

## UE::Net::Private::FReliableNetBlobQueue::SetIndexIsAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 181 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::SetIndexIsAcked(uint32 Index)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493632)

<a id="sym-1493614"></a>

## UE::Net::Private::FReliableNetBlobQueue::SetSequenceIsAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 182 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::SetSequenceIsAcked(uint32 Index)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493633)

<a id="sym-1493615"></a>

## UE::Net::Private::FReliableNetBlobQueue::ClearIndexIsAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 183 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::ClearIndexIsAcked(uint32 Index)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493634)

<a id="sym-1493616"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsSequenceSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 185 · prototype

```
bool UE::Net::Private::FReliableNetBlobQueue::IsSequenceSent(uint32 Seq) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493636)

<a id="sym-1493617"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsIndexSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 186 · prototype

```
bool UE::Net::Private::FReliableNetBlobQueue::IsIndexSent(uint32 Index) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493635)

<a id="sym-1493618"></a>

## UE::Net::Private::FReliableNetBlobQueue::SetIndexIsSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 187 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::SetIndexIsSent(uint32 Index)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493637)

<a id="sym-1493619"></a>

## UE::Net::Private::FReliableNetBlobQueue::SetSequenceIsSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 188 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::SetSequenceIsSent(uint32 Index)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493638)

<a id="sym-1493620"></a>

## UE::Net::Private::FReliableNetBlobQueue::ClearSequenceIsSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 189 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::ClearSequenceIsSent(uint32 Seq)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493640)

<a id="sym-1493621"></a>

## UE::Net::Private::FReliableNetBlobQueue::ClearIndexIsSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 190 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::ClearIndexIsSent(uint32 Seq)
```

[Разбор связанной реализации](symbols-1494.md#sym-1493639)

<a id="sym-1493622"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsValidReceiveSequence

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 192 · prototype

```
bool UE::Net::Private::FReliableNetBlobQueue::IsValidReceiveSequence(uint32 Seq) const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493641)

<a id="sym-1493623"></a>

## UE::Net::Private::FReliableNetBlobQueue::SerializeInternal

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 194 · prototype

```
uint32 UE::Net::Private::FReliableNetBlobQueue::SerializeInternal(FNetSerializationContext & Context,FNetRefHandle RefHandle,FReliableNetBlobQueue::FReplicationRecord & OutRecord,const bool bSerializeWithObject)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490068)

<a id="sym-1493624"></a>

## UE::Net::Private::FReliableNetBlobQueue::DeserializeInternal

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 195 · prototype

```
uint32 UE::Net::Private::FReliableNetBlobQueue::DeserializeInternal(FNetSerializationContext & Context,FNetRefHandle RefHandle,const bool bSerializeWithObject)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490074)

<a id="sym-1493625"></a>

## UE::Net::Private::FReliableNetBlobQueue::OnPacketDelivered

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 197 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::OnPacketDelivered(const FReplicationRecord & Record)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 425](symbols-1491.md#sym-1490079)

<a id="sym-1493626"></a>

## UE::Net::Private::FReliableNetBlobQueue::OnPacketDropped

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 198 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::OnPacketDropped(const FReplicationRecord & Record)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 430](symbols-1491.md#sym-1490079)

<a id="sym-1493627"></a>

## UE::Net::Private::FReliableNetBlobQueue::PopInOrderAckedBlobs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 200 · prototype

```
void UE::Net::Private::FReliableNetBlobQueue::PopInOrderAckedBlobs()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490082)

<a id="sym-1493628"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsSendWindowFull

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 211 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::IsSendWindowFull() const
```

AST · строки 211–214

```
213 Возвращает (LastSeq - FirstSeq) >= MaxUnackedBlobCount
```

<a id="sym-1493629"></a>

## UE::Net::Private::FReliableNetBlobQueue::SequenceToIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 216 · function

```
uint32 UE::Net::Private::FReliableNetBlobQueue::SequenceToIndex(uint32 Seq) const
```

AST · строки 216–219

```
218 Возвращает Seq % MaxUnackedBlobCount
```

<a id="sym-1493630"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsIndexAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 221 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::IsIndexAcked(uint32 Index) const
```

AST · строки 221–224

```
223 Возвращает (Acked[Index >> 5U] & (1U << (Index & 31U))) != 0U
```

<a id="sym-1493631"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsSequenceAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 226 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::IsSequenceAcked(uint32 Seq) const
```

AST · строки 226–229

```
228 Возвращает IsIndexAcked(SequenceToIndex(Seq))
```

<a id="sym-1493632"></a>

## UE::Net::Private::FReliableNetBlobQueue::SetIndexIsAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 231 · function

```
void UE::Net::Private::FReliableNetBlobQueue::SetIndexIsAcked(uint32 Index)
```

AST · строки 231–234

```
233 Обновляет Acked[Index >> 5U] операцией |= с (1U << (Index & 31U))
```

<a id="sym-1493633"></a>

## UE::Net::Private::FReliableNetBlobQueue::SetSequenceIsAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 236 · function

```
void UE::Net::Private::FReliableNetBlobQueue::SetSequenceIsAcked(uint32 Seq)
```

AST · строки 236–239

```
238 Возвращает SetIndexIsAcked(SequenceToIndex(Seq))
```

<a id="sym-1493634"></a>

## UE::Net::Private::FReliableNetBlobQueue::ClearIndexIsAcked

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 241 · function

```
void UE::Net::Private::FReliableNetBlobQueue::ClearIndexIsAcked(uint32 Index)
```

AST · строки 241–244

```
243 Обновляет Acked[Index >> 5U] операцией &= с ~(1U << (Index & 31U))
```

<a id="sym-1493635"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsIndexSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 246 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::IsIndexSent(uint32 Index) const
```

AST · строки 246–249

```
248 Возвращает (Sent[Index >> 5U] & (1U << (Index & 31U))) != 0U
```

<a id="sym-1493636"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsSequenceSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 251 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::IsSequenceSent(uint32 Seq) const
```

AST · строки 251–254

```
253 Возвращает IsIndexSent(SequenceToIndex(Seq))
```

<a id="sym-1493637"></a>

## UE::Net::Private::FReliableNetBlobQueue::SetIndexIsSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 256 · function

```
void UE::Net::Private::FReliableNetBlobQueue::SetIndexIsSent(uint32 Index)
```

AST · строки 256–259

```
258 Обновляет Sent[Index >> 5U] операцией |= с (1U << (Index & 31U))
```

<a id="sym-1493638"></a>

## UE::Net::Private::FReliableNetBlobQueue::SetSequenceIsSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 261 · function

```
void UE::Net::Private::FReliableNetBlobQueue::SetSequenceIsSent(uint32 Seq)
```

AST · строки 261–264

```
263 Возвращает SetIndexIsSent(SequenceToIndex(Seq))
```

<a id="sym-1493639"></a>

## UE::Net::Private::FReliableNetBlobQueue::ClearIndexIsSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 266 · function

```
void UE::Net::Private::FReliableNetBlobQueue::ClearIndexIsSent(uint32 Index)
```

AST · строки 266–269

```
268 Обновляет Sent[Index >> 5U] операцией &= с ~(1U << (Index & 31U))
```

<a id="sym-1493640"></a>

## UE::Net::Private::FReliableNetBlobQueue::ClearSequenceIsSent

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 271 · function

```
void UE::Net::Private::FReliableNetBlobQueue::ClearSequenceIsSent(uint32 Seq)
```

AST · строки 271–274

```
273 Возвращает ClearIndexIsSent(SequenceToIndex(Seq))
```

<a id="sym-1493641"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsValidReceiveSequence

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.h, строка 276 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::IsValidReceiveSequence(uint32 Seq) const
```

AST · строки 276–279

```
278 Возвращает (Seq >= FirstSeq) & (Seq - FirstSeq < MaxUnackedBlobCount)
```

<a id="sym-1493642"></a>

## USequentialPartialNetBlobHandlerConfig::GetMaxPartBitCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 28 · function

```
uint32 USequentialPartialNetBlobHandlerConfig::GetMaxPartBitCount() const
```

AST · строки 28–28

```
28 Возвращает MaxPartBitCount
```

<a id="sym-1493643"></a>

## USequentialPartialNetBlobHandlerConfig::GetMaxPartCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 29 · function

```
uint32 USequentialPartialNetBlobHandlerConfig::GetMaxPartCount() const
```

AST · строки 29–29

```
29 Возвращает MaxPartCount
```

<a id="sym-1493644"></a>

## USequentialPartialNetBlobHandlerConfig::GetTotalMaxPayloadBitCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 30 · function

```
uint64 USequentialPartialNetBlobHandlerConfig::GetTotalMaxPayloadBitCount() const
```

AST · строки 30–30

```
30 Возвращает GetMaxPartBitCount()*uint64(GetMaxPartCount())
```

<a id="sym-1493645"></a>

## USequentialPartialNetBlobHandler::SplitNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 49 · prototype

```
bool USequentialPartialNetBlobHandler::SplitNetBlob(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs,const UE::Net::FNetDebugName * InDebugName=nullptr) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490085)

Комментарий исходника

```
Unconditionally splits a NetBlob into a sequence of PartialNetBlobs which are small in size. Calls FNetBlob::Serialize().
```

<a id="sym-1493646"></a>

## USequentialPartialNetBlobHandler::SplitNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 52 · prototype

```
bool USequentialPartialNetBlobHandler::SplitNetBlob(UE::Net::FNetSerializationContext & Context,const UE::Net::FNetObjectReference & NetObjectReference,const TRefCountPtr<FNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs,const UE::Net::FNetDebugName * InDebugName=nullptr) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490086)

Комментарий исходника

```
Unconditionally splits a NetBlob into a sequence of PartialNetBlobs which are small in size. Calls FNetBlob::SerializeWithObject().
```

<a id="sym-1493647"></a>

## USequentialPartialNetBlobHandler::USequentialPartialNetBlobHandler

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 55 · prototype

```
USequentialPartialNetBlobHandler::USequentialPartialNetBlobHandler()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490083)

<a id="sym-1493648"></a>

## USequentialPartialNetBlobHandler::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 57 · prototype

```
void USequentialPartialNetBlobHandler::Init(const FSequentialPartialNetBlobHandlerInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490084)

<a id="sym-1493649"></a>

## USequentialPartialNetBlobHandler::GetConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 59 · function

```
const USequentialPartialNetBlobHandlerConfig * USequentialPartialNetBlobHandler::GetConfig() const
```

AST · строки 59–59

```
59 Возвращает Config
```

<a id="sym-1493650"></a>

## USequentialPartialNetBlobHandler::CreateNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 70 · prototype

```
TRefCountPtr<FNetBlob> USequentialPartialNetBlobHandler::CreateNetBlob(const FNetBlobCreationInfo &) const
```

Комментарий исходника

```
UNetBlobHandler API. Not exposed to subclasses.
```

<a id="sym-1493651"></a>

## USequentialPartialNetBlobHandler::OnNetBlobReceived

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.h, строка 73 · prototype

```
void USequentialPartialNetBlobHandler::OnNetBlobReceived(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & NetBlob)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490088)

Комментарий исходника

```
A call will result in an error. Either override or use an external NetBlobAssembler instead and forward the final assembled blob to the appropriate handler.
```

<a id="sym-1493652"></a>

## UE::Net::FShrinkWrapNetBlob::FShrinkWrapNetBlob

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 23 · prototype

```
UE::Net::FShrinkWrapNetBlob::FShrinkWrapNetBlob(FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & OriginalBlob,TArray<uint32> && Payload,uint32 PayloadBitCount)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490089)

<a id="sym-1493653"></a>

## UE::Net::FShrinkWrapNetBlob::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 26 · prototype

```
TArrayView<const FNetObjectReference> UE::Net::FShrinkWrapNetBlob::GetNetObjectReferenceExports() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490090)

<a id="sym-1493654"></a>

## UE::Net::FShrinkWrapNetBlob::GetNetTokenExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 27 · prototype

```
TArrayView<const FNetToken> UE::Net::FShrinkWrapNetBlob::GetNetTokenExports() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490091)

<a id="sym-1493655"></a>

## UE::Net::FShrinkWrapNetBlob::SerializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 28 · prototype

```
void UE::Net::FShrinkWrapNetBlob::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490092)

<a id="sym-1493656"></a>

## UE::Net::FShrinkWrapNetBlob::DeserializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 29 · prototype

```
void UE::Net::FShrinkWrapNetBlob::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490093)

<a id="sym-1493657"></a>

## UE::Net::FShrinkWrapNetBlob::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 31 · prototype

```
void UE::Net::FShrinkWrapNetBlob::Serialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490094)

<a id="sym-1493658"></a>

## UE::Net::FShrinkWrapNetBlob::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 32 · prototype

```
void UE::Net::FShrinkWrapNetBlob::Deserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490095)

<a id="sym-1493659"></a>

## UE::Net::FShrinkWrapNetBlob::InternalSerialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 34 · prototype

```
void UE::Net::FShrinkWrapNetBlob::InternalSerialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490096)

<a id="sym-1493660"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::FShrinkWrapNetObjectAttachment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 45 · prototype

```
UE::Net::FShrinkWrapNetObjectAttachment::FShrinkWrapNetObjectAttachment(FNetSerializationContext & Context,const TRefCountPtr<FNetObjectAttachment> & OriginalBlob,TArray<uint32> && Payload,uint32 PayloadBitCount)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490097)

<a id="sym-1493661"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 48 · prototype

```
TArrayView<const FNetObjectReference> UE::Net::FShrinkWrapNetObjectAttachment::GetNetObjectReferenceExports() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490098)

<a id="sym-1493662"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::GetNetTokenExports

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 49 · prototype

```
TArrayView<const FNetToken> UE::Net::FShrinkWrapNetObjectAttachment::GetNetTokenExports() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490099)

<a id="sym-1493663"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::SerializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 50 · prototype

```
void UE::Net::FShrinkWrapNetObjectAttachment::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490100)

<a id="sym-1493664"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::DeserializeWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 51 · prototype

```
void UE::Net::FShrinkWrapNetObjectAttachment::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490101)

<a id="sym-1493665"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 53 · prototype

```
void UE::Net::FShrinkWrapNetObjectAttachment::Serialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490102)

<a id="sym-1493666"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 54 · prototype

```
void UE::Net::FShrinkWrapNetObjectAttachment::Deserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490103)

<a id="sym-1493667"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::InternalSerialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.h, строка 56 · prototype

```
void UE::Net::FShrinkWrapNetObjectAttachment::InternalSerialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490104)

<a id="sym-1493668"></a>

## UE::Net::FCreationHeaderContext::FCreationHeaderContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 64 · function

```
UE::Net::FCreationHeaderContext::FCreationHeaderContext(FNetRefHandle InHandle,UObjectReplicationBridge * InBridge,UNetObjectFactory * InFactory,FNetSerializationContext & InSerialization)
```

AST · строки 64–64

```
64 Инициализирует — : Handle(InHandle), Bridge(InBridge), Factory(InFactory), Serialization(InSerialization)
64 Пустое тело функции.
```

<a id="sym-1493669"></a>

## UE::Net::FNetObjectCreationHeader::~FNetObjectCreationHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 75 · prototype

```
UE::Net::FNetObjectCreationHeader::~FNetObjectCreationHeader()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493670"></a>

## UE::Net::FNetObjectCreationHeader::SetProtocolId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 77 · function

```
void UE::Net::FNetObjectCreationHeader::SetProtocolId(uint32 InId)
```

Выполняет присваивание ProtocolIdentifier из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в ProtocolIdentifier значение InId
```

<a id="sym-1493671"></a>

## UE::Net::FNetObjectCreationHeader::SetFactoryId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 78 · function

```
void UE::Net::FNetObjectCreationHeader::SetFactoryId(FNetObjectFactoryId InId)
```

Выполняет присваивание FactoryId из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в FactoryId значение InId
```

<a id="sym-1493672"></a>

## UE::Net::FNetObjectCreationHeader::GetProtocolId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 80 · function

```
FReplicationProtocolIdentifier UE::Net::FNetObjectCreationHeader::GetProtocolId() const
```

AST · строки 80–80

```
80 Возвращает ProtocolIdentifier
```

<a id="sym-1493673"></a>

## UE::Net::FNetObjectCreationHeader::GetNetFactoryId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 81 · function

```
FNetObjectFactoryId UE::Net::FNetObjectCreationHeader::GetNetFactoryId() const
```

AST · строки 81–81

```
81 Возвращает FactoryId
```

<a id="sym-1493674"></a>

## UE::Net::FNetObjectCreationHeader::ToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 84 · function

```
FString UE::Net::FNetObjectCreationHeader::ToString() const
```

Возвращает результат TEXT с аргументами "NotImplemented". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает TEXT("NotImplemented")
```

<a id="sym-1493675"></a>

## UNetObjectFactory::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 160 · prototype

```
void UNetObjectFactory::Init(UE::Net::FNetObjectFactoryId InId,UObjectReplicationBridge * InBridge)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490155)

<a id="sym-1493676"></a>

## UNetObjectFactory::Deinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 161 · prototype

```
void UNetObjectFactory::Deinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490156)

<a id="sym-1493677"></a>

## UNetObjectFactory::PostReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 162 · prototype

```
void UNetObjectFactory::PostReceiveUpdate()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490157)

<a id="sym-1493678"></a>

## UNetObjectFactory::CreateHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 180 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetObjectFactory::CreateHeader(UE::Net::FNetRefHandle Handle,UE::Net::FReplicationProtocolIdentifier ProtocolId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490158)

Комментарий исходника

```
Creates the header containing all information required to instantiate a remote version of the object represented by the handle.
@param Handle The handle of the object represented by the header
@param ProtocolId The protocol id to add to the header
@return Return a valid header filled with the information that will be sent to remote connections
```

<a id="sym-1493679"></a>

## UNetObjectFactory::WriteHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 188 · prototype

```
bool UNetObjectFactory::WriteHeader(UE::Net::FNetRefHandle Handle,UE::Net::FNetSerializationContext & Serialization,const UE::Net::FNetObjectCreationHeader * Header)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490160)

Комментарий исходника

```
Serializes a valid header so it can be replicated to remote connections 
@param Handle The handle of the object represented by the header
@param Header The filled header that will be serialized
@return Returns true if the serialization was a success
```

<a id="sym-1493680"></a>

## UNetObjectFactory::ReadHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 196 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetObjectFactory::ReadHeader(UE::Net::FNetRefHandle Handle,UE::Net::FNetSerializationContext & Serialization)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490161)

Комментарий исходника

```
Deserialize the header data received and return a valid header
@param Handle The handle of the object represented by the header
@param Serialization Gives access to the bitstream reader
@return Return a valid header filled with the information that represents the remote object
```

<a id="sym-1493681"></a>

## UNetObjectFactory::InstantiateReplicatedObjectFromHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 204 · prototype

```
FInstantiateResult UNetObjectFactory::InstantiateReplicatedObjectFromHeader(const FInstantiateContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

Явное объявление · строки 204–204

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493682"></a>

## UNetObjectFactory::PostInstantiation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 211 · function

```
void UNetObjectFactory::PostInstantiation(const FPostInstantiationContext & Context)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1493683"></a>

## UNetObjectFactory::PostInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 218 · function

```
void UNetObjectFactory::PostInit(const FPostInitContext & Context)
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1493684"></a>

## UNetObjectFactory::DetachedFromReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 221 · function

```
void UNetObjectFactory::DetachedFromReplication(const FDestroyedContext & Context)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1493685"></a>

## UNetObjectFactory::DetachedFromReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 230 · prototype

```
void UNetObjectFactory::DetachedFromReplication(const FDetachContext & Context,const TOptional<FSubObjectDetachContext> & SubObjectContext)
```

Явное объявление · строки 230–230

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493686"></a>

## UNetObjectFactory::SubObjectCreatedFromReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 240 · function

```
void UNetObjectFactory::SubObjectCreatedFromReplication(UE::Net::FNetRefHandle RootObject,UE::Net::FNetRefHandle SubObjectCreated)
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-1493687"></a>

## UNetObjectFactory::SubObjectDetachedFromReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 243 · function

```
void UNetObjectFactory::SubObjectDetachedFromReplication(const FDestroyedContext & Context)
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1493688"></a>

## UNetObjectFactory::SubObjectDetachedFromReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 252 · function

```
void UNetObjectFactory::SubObjectDetachedFromReplication(const FDetachContext & Context,const FSubObjectDetachContext & SubObjectContext)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1493689"></a>

## UNetObjectFactory::GetWorldInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 260 · prototype

```
TOptional<FWorldInfoData> UNetObjectFactory::GetWorldInfo(const FWorldInfoContext & Context) const
```

Явное объявление · строки 260–260

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493690"></a>

## UNetObjectFactory::GetPollFrequency

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 264 · function

```
float UNetObjectFactory::GetPollFrequency(UE::Net::FNetRefHandle RootObjectHandle,UObject * RootObjectInstance)
```

AST · строки 264–264

```
264 Возвращает 100.0f
```

<a id="sym-1493691"></a>

## UNetObjectFactory::FillRootObjectReplicationParams

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 266 · prototype

```
void UNetObjectFactory::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams)
```

Явное объявление · строки 266–266

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493692"></a>

## UNetObjectFactory::FInstantiateContext::FInstantiateContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 294 · function

```
UNetObjectFactory::FInstantiateContext::FInstantiateContext(UE::Net::FNetRefHandle InHandle,const UE::Net::FNetObjectResolveContext & InResolveContext,UE::Net::FNetRefHandle InRootObjectHandle)
```

AST · строки 294–294

```
294 Инициализирует — : Handle(InHandle), ResolveContext(InResolveContext), RootObjectOfSubObject(InRootObjectHandle)
294 Пустое тело функции.
```

<a id="sym-1493693"></a>

## UNetObjectFactory::FInstantiateContext::IsRootObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 297 · function

```
bool UNetObjectFactory::FInstantiateContext::IsRootObject() const
```

AST · строки 297–297

```
297 Возвращает !RootObjectOfSubObject.IsValid()
```

<a id="sym-1493694"></a>

## UNetObjectFactory::FInstantiateContext::IsSubObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 298 · function

```
bool UNetObjectFactory::FInstantiateContext::IsSubObject() const
```

AST · строки 298–298

```
298 Возвращает !IsRootObject()
```

<a id="sym-1493695"></a>

## UNetObjectFactory::OnInit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 401 · function

```
void UNetObjectFactory::OnInit()
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1493696"></a>

## UNetObjectFactory::OnDeinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 404 · function

```
void UNetObjectFactory::OnDeinit()
```

AST · строки 404–404

```
404 Пустое тело функции.
```

<a id="sym-1493697"></a>

## UNetObjectFactory::OnPostReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 407 · function

```
void UNetObjectFactory::OnPostReceiveUpdate()
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-1493698"></a>

## UNetObjectFactory::CreateAndFillHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 414 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetObjectFactory::CreateAndFillHeader(UE::Net::FNetRefHandle Handle)
```

Явное объявление · строки 414–414

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493699"></a>

## UNetObjectFactory::SerializeHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 422 · prototype

```
bool UNetObjectFactory::SerializeHeader(const UE::Net::FCreationHeaderContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

Явное объявление · строки 422–422

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493700"></a>

## UNetObjectFactory::CreateAndDeserializeHeader

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 429 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetObjectFactory::CreateAndDeserializeHeader(const UE::Net::FCreationHeaderContext & Context)
```

Явное объявление · строки 429–429

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493701"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 438 · prototype

```
ENUM_CLASS_FLAGS(UNetObjectFactory::EWorldInfoRequested)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1493702"></a>

## LexToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactory.h, строка 440 · prototype

```
const TCHAR * LexToString(UE::Net::EDetachReason Reason)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490162)

<a id="sym-1493703"></a>

## UE::Net::FNetObjectFactoryRegistry::RegisterFactory

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 34 · prototype

```
void UE::Net::FNetObjectFactoryRegistry::RegisterFactory(UClass * FactoryClass,FName FactoryName)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490164)

Комментарий исходника

```
Register a UNetObjectFactory class and associate with a specific name.
```

<a id="sym-1493704"></a>

## UE::Net::FNetObjectFactoryRegistry::UnregisterFactory

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 37 · prototype

```
void UE::Net::FNetObjectFactoryRegistry::UnregisterFactory(FName FactoryName)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490166)

Комментарий исходника

```
Unregister the UNetObjectFactory class associated with the name
```

<a id="sym-1493705"></a>

## UE::Net::FNetObjectFactoryRegistry::GetFactoryIdFromName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 40 · prototype

```
FNetObjectFactoryId UE::Net::FNetObjectFactoryRegistry::GetFactoryIdFromName(FName FactoryName)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490167)

Комментарий исходника

```
Find the FNetFactoryID that was assigned to name on registration
```

<a id="sym-1493706"></a>

## UE::Net::FNetObjectFactoryRegistry::IsValidFactoryId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 42 · prototype

```
bool UE::Net::FNetObjectFactoryRegistry::IsValidFactoryId(FNetObjectFactoryId Id)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490168)

<a id="sym-1493707"></a>

## UE::Net::FNetObjectFactoryRegistry::SetFactoryRegistrationAllowed

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 45 · prototype

```
void UE::Net::FNetObjectFactoryRegistry::SetFactoryRegistrationAllowed(bool bAllowed)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490163)

Комментарий исходника

```
The engine sets this false after it created an Iris replication system since its now illegal to register new factories
```

<a id="sym-1493708"></a>

## UE::Net::FNetObjectFactoryRegistry::GetMaxBits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 51 · function

```
uint32 UE::Net::FNetObjectFactoryRegistry::GetMaxBits()
```

Возвращает результат UE::Net::GetBitsNeeded с аргументами MaxFactories-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает UE::Net::GetBitsNeeded(MaxFactories-1)
```

<a id="sym-1493709"></a>

## UE::Net::FNetObjectFactoryRegistry::GetRegisteredFactories

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 64 · function

```
const TConstArrayView<FFactoryData> UE::Net::FNetObjectFactoryRegistry::GetRegisteredFactories()
```

AST · строки 64–64

```
64 Возвращает MakeConstArrayView(NetFactories.GetData(), NetFactories.Num())
```

<a id="sym-1493710"></a>

## UE::Net::FNetObjectFactoryRegistry::FNetObjectFactoryRegistry

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 68 · prototype

```
UE::Net::FNetObjectFactoryRegistry::FNetObjectFactoryRegistry()
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1493711"></a>

## UE::Net::FNetObjectFactoryRegistry::~FNetObjectFactoryRegistry

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectFactoryRegistry.h, строка 69 · prototype

```
UE::Net::FNetObjectFactoryRegistry::~FNetObjectFactoryRegistry()
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1493712"></a>

## UE::Net::FNetObjectGroupHandle::GetInvalid

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 41 · function

```
FNetObjectGroupHandle UE::Net::FNetObjectGroupHandle::GetInvalid()
```

Возвращает результат FNetObjectGroupHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FNetObjectGroupHandle()
```

<a id="sym-1493713"></a>

## UE::Net::FNetObjectGroupHandle::FNetObjectGroupHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 43 · function

```
UE::Net::FNetObjectGroupHandle::FNetObjectGroupHandle()
```

AST · строки 43–43

```
43 Инициализирует — : Value(0u)
43 Пустое тело функции.
```

<a id="sym-1493714"></a>

## UE::Net::FNetObjectGroupHandle::IsValid

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 47 · function

```
bool UE::Net::FNetObjectGroupHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0u.

AST · строки 47–47

```
47 Возвращает Value != 0u
```

<a id="sym-1493715"></a>

## UE::Net::FNetObjectGroupHandle::GetGroupIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 50 · function

```
FGroupIndexType UE::Net::FNetObjectGroupHandle::GetGroupIndex() const
```

Возвращает результат FGroupIndexType с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает FGroupIndexType(Index)
```

<a id="sym-1493716"></a>

## UE::Net::FNetObjectGroupHandle::GetUniqueId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 53 · function

```
uint32 UE::Net::FNetObjectGroupHandle::GetUniqueId() const
```

AST · строки 53–53

```
53 Возвращает UniqueId
```

<a id="sym-1493717"></a>

## UE::Net::FNetObjectGroupHandle::IsReservedNetObjectGroupIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 56 · function

```
bool UE::Net::FNetObjectGroupHandle::IsReservedNetObjectGroupIndex(FGroupIndexType GroupIndex)
```

AST · строки 56–56

```
56 Возвращает GroupIndex >= NotReplicatedNetObjectGroupIndex && GroupIndex <= NetGroupReplayNetObjectGroupIndex
```

<a id="sym-1493718"></a>

## UE::Net::FNetObjectGroupHandle::IsReservedNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 59 · function

```
bool UE::Net::FNetObjectGroupHandle::IsReservedNetObjectGroup() const
```

Возвращает результат FNetObjectGroupHandle::IsReservedNetObjectGroupIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает FNetObjectGroupHandle::IsReservedNetObjectGroupIndex(Index)
```

<a id="sym-1493719"></a>

## UE::Net::FNetObjectGroupHandle::IsNotReplicatedNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 62 · function

```
bool UE::Net::FNetObjectGroupHandle::IsNotReplicatedNetObjectGroup() const
```

Результат определяет оператор == для левого операнда Index и правого операнда NotReplicatedNetObjectGroupIndex.

AST · строки 62–62

```
62 Возвращает Index == NotReplicatedNetObjectGroupIndex
```

<a id="sym-1493720"></a>

## UE::Net::FNetObjectGroupHandle::IsAsyncStopReplicationNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 65 · function

```
bool UE::Net::FNetObjectGroupHandle::IsAsyncStopReplicationNetObjectGroup() const
```

Результат определяет оператор == для левого операнда Index и правого операнда AsyncStopReplicationNetObjectGroupIndex.

AST · строки 65–65

```
65 Возвращает Index == AsyncStopReplicationNetObjectGroupIndex
```

<a id="sym-1493721"></a>

## UE::Net::FNetObjectGroupHandle::IsNetGroupOwnerNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 68 · function

```
bool UE::Net::FNetObjectGroupHandle::IsNetGroupOwnerNetObjectGroup() const
```

Результат определяет оператор == для левого операнда Index и правого операнда NetGroupOwnerNetObjectGroupIndex.

AST · строки 68–68

```
68 Возвращает Index == NetGroupOwnerNetObjectGroupIndex
```

<a id="sym-1493722"></a>

## UE::Net::FNetObjectGroupHandle::IsNetGroupReplayNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 71 · function

```
bool UE::Net::FNetObjectGroupHandle::IsNetGroupReplayNetObjectGroup() const
```

Результат определяет оператор == для левого операнда Index и правого операнда NetGroupReplayNetObjectGroupIndex.

AST · строки 71–71

```
71 Возвращает Index == NetGroupReplayNetObjectGroupIndex
```

<a id="sym-1493723"></a>

## UE::Net::FNetObjectGroupHandle::GetRawValue

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 73 · function

```
uint64 UE::Net::FNetObjectGroupHandle::GetRawValue() const
```

AST · строки 73–76

```
75 Возвращает Value
```

<a id="sym-1493724"></a>

## UE::Net::FNetObjectGroupHandle::FNetObjectGroupHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 81 · function

```
UE::Net::FNetObjectGroupHandle::FNetObjectGroupHandle(FGroupIndexType IndexIn,FGroupIndexType EpochIn,uint32 InUniqueId)
```

AST · строки 81–93

```
83 Если (IndexIn == InvalidNetObjectGroupIndex)
85   Записывает в *this значение FNetObjectGroupHandle()
87 Иначе
89   Записывает в Index значение (uint32)IndexIn
90   Записывает в Epoch значение (uint32)EpochIn
91   Записывает в UniqueId значение InUniqueId
```

<a id="sym-1493725"></a>

## UE::Net::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 106 · function

```
bool UE::Net::operator ==(const FNetObjectGroupHandle & Lhs,const FNetObjectGroupHandle & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Value и правого операнда Rhs.Value.

AST · строки 106–106

```
106 Возвращает Lhs.Value == Rhs.Value
```

<a id="sym-1493726"></a>

## UE::Net::operator !=

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 107 · function

```
bool UE::Net::operator !=(const FNetObjectGroupHandle & Lhs,const FNetObjectGroupHandle & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Value и правого операнда Rhs.Value.

AST · строки 107–107

```
107 Возвращает Lhs.Value != Rhs.Value
```

<a id="sym-1493727"></a>

## UE::Net::GetTypeHash

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetObjectGroupHandle.h, строка 112 · function

```
uint32 UE::Net::GetTypeHash(const FNetObjectGroupHandle Handle)
```

AST · строки 112–115

```
114 Возвращает ::GetTypeHash(Handle.GetRawValue())
```

<a id="sym-1493728"></a>

## UE::Net::FNetRefHandle::GetInvalid

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 33 · function

```
FNetRefHandle UE::Net::FNetRefHandle::GetInvalid()
```

Возвращает результат FNetRefHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FNetRefHandle()
```

<a id="sym-1493729"></a>

## UE::Net::FNetRefHandle::GetId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 52 · function

```
uint64 UE::Net::FNetRefHandle::GetId() const
```

AST · строки 52–52

```
52 Возвращает (Fields.Serial << 1) | (Fields.Static & 1)
```

<a id="sym-1493730"></a>

## UE::Net::FNetRefHandle::GetSerial

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 53 · function

```
uint64 UE::Net::FNetRefHandle::GetSerial() const
```

AST · строки 53–53

```
53 Возвращает Fields.Serial
```

<a id="sym-1493731"></a>

## UE::Net::FNetRefHandle::GetReplicationSystemId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 54 · function

```
uint32 UE::Net::FNetRefHandle::GetReplicationSystemId() const
```

AST · строки 54–54

```
54 Вызывает check(Fields.ReplicationSystemId != 0)
54 Возвращает (uint32)(Fields.ReplicationSystemId - 1)
```

<a id="sym-1493732"></a>

## UE::Net::FNetRefHandle::IsValid

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 55 · function

```
bool UE::Net::FNetRefHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Fields.Serial и правого операнда InvalidValue.

AST · строки 55–55

```
55 Возвращает Fields.Serial != InvalidValue
```

<a id="sym-1493733"></a>

## UE::Net::FNetRefHandle::IsCompleteHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 58 · function

```
bool UE::Net::FNetRefHandle::IsCompleteHandle() const
```

AST · строки 58–58

```
58 Возвращает Fields.Serial != InvalidValue && Fields.ReplicationSystemId != 0U
```

<a id="sym-1493734"></a>

## UE::Net::FNetRefHandle::IsStatic

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 61 · function

```
bool UE::Net::FNetRefHandle::IsStatic() const
```

AST · строки 61–61

```
61 Возвращает Fields.Static
```

<a id="sym-1493735"></a>

## UE::Net::FNetRefHandle::IsDynamic

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 64 · function

```
bool UE::Net::FNetRefHandle::IsDynamic() const
```

AST · строки 64–64

```
64 Возвращает IsValid() && !IsStatic()
```

<a id="sym-1493736"></a>

## UE::Net::FNetRefHandle::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 66 · function

```
bool UE::Net::FNetRefHandle::operator ==(const FNetRefHandle & Other) const
```

AST · строки 66–66

```
66 Возвращает GetId() == Other.GetId()
```

<a id="sym-1493737"></a>

## UE::Net::FNetRefHandle::operator <

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 67 · function

```
bool UE::Net::FNetRefHandle::operator <(const FNetRefHandle & Other) const
```

AST · строки 67–67

```
67 Возвращает GetId() < Other.GetId()
```

<a id="sym-1493738"></a>

## UE::Net::FNetRefHandle::operator !=

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 68 · function

```
bool UE::Net::FNetRefHandle::operator !=(const FNetRefHandle & Other) const
```

AST · строки 68–68

```
68 Возвращает GetId() != Other.GetId()
```

<a id="sym-1493739"></a>

## UE::Net::FNetRefHandle::ToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 70 · prototype

```
FString UE::Net::FNetRefHandle::ToString() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490169)

<a id="sym-1493740"></a>

## UE::Net::FNetRefHandle::ToCompactString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 71 · prototype

```
FString UE::Net::FNetRefHandle::ToCompactString() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490170)

<a id="sym-1493741"></a>

## UE::Net::FNetRefHandle::FullCompare

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 73 · function

```
bool UE::Net::FNetRefHandle::FullCompare(FNetRefHandle A,FNetRefHandle B)
```

AST · строки 73–78

```
75 Возвращает A.Fields.Static == B.Fields.Static && A.Fields.Serial == B.Fields.Serial && A.Fields.ReplicationSystemId == B.Fields.ReplicationSystemId
```

<a id="sym-1493742"></a>

## UE::Net::GetTypeHash

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 92 · function

```
uint32 UE::Net::GetTypeHash(const FNetRefHandle & Handle)
```

AST · строки 92–95

```
94 Возвращает ::GetTypeHash(Handle.GetId())
```

<a id="sym-1493743"></a>

## UE::Net::GetObjectIdForNetTrace

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 97 · function

```
uint64 UE::Net::GetObjectIdForNetTrace(const FNetRefHandle & Handle)
```

Возвращает результат Handle.GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Handle.GetId()
```

<a id="sym-1493744"></a>

## operator <<

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 104 · prototype

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,const UE::Net::FNetRefHandle & NetHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490171)

<a id="sym-1493745"></a>

## operator <<

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 105 · prototype

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,const UE::Net::FNetRefHandle & NetHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490172)

<a id="sym-1493746"></a>

## operator <<

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandle.h, строка 106 · prototype

```
FArchive & operator <<(FArchive & Ar,UE::Net::FNetRefHandle & RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490173)

<a id="sym-1493747"></a>

## UNetRefHandleGenerator::~UNetRefHandleGenerator

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandleGenerator.h, строка 33 · prototype

```
UNetRefHandleGenerator::~UNetRefHandleGenerator()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1493748"></a>

## UNetRefHandleGenerator::Bind

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandleGenerator.h, строка 38 · prototype

```
void UNetRefHandleGenerator::Bind(UE::Net::FNetRefHandleGeneratorBindParams & Params)
```

Явное объявление · строки 38–38

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1493749"></a>

## URemoteObjectNetRefHandleGenerator::Bind

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandleGenerator.h, строка 52 · prototype

```
void URemoteObjectNetRefHandleGenerator::Bind(UE::Net::FNetRefHandleGeneratorBindParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490174)

<a id="sym-1493750"></a>

## UMultiServerNetRefHandleGenerator::Bind

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetRefHandleGenerator.h, строка 67 · prototype

```
void UMultiServerNetRefHandleGenerator::Bind(UE::Net::FNetRefHandleGeneratorBindParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490177)

<a id="sym-1493751"></a>

## FNetTokenStoreTypeIdPair::operator <

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 68 · function

```
bool FNetTokenStoreTypeIdPair::operator <(const FNetTokenStoreTypeIdPair & Other) const
```

Результат определяет оператор < для левого операнда TypeID и правого операнда Other.TypeID.

AST · строки 68–71

```
70 Возвращает TypeID < Other.TypeID
```

<a id="sym-1493752"></a>

## UNetTokenTypeIdConfig::GetTypeID

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 83 · prototype

```
uint32 UNetTokenTypeIdConfig::GetTypeID(const FString & TypeName) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490466)

<a id="sym-1493753"></a>

## UNetTokenTypeIdConfig::GetTypeID

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 84 · function

```
uint32 UNetTokenTypeIdConfig::GetTypeID(const FName & TypeName) const
```

AST · строки 84–87

```
86 Возвращает GetTypeID(TypeName.ToString())
```

<a id="sym-1493754"></a>

## UNetTokenTypeIdConfig::ReservedTypeIdsAppearValid

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 90 · prototype

```
bool UNetTokenTypeIdConfig::ReservedTypeIdsAppearValid() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490467)

<a id="sym-1493755"></a>

## UE::Net::FNetTokenDataStore::FNetTokenStoreKey::FNetTokenStoreKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 107 · function

```
UE::Net::FNetTokenDataStore::FNetTokenStoreKey::FNetTokenStoreKey()
```

AST · строки 107–110

```
108 Инициализирует — : KeyIndex(InvalidKeyIndex)
109 Пустое тело функции.
```

<a id="sym-1493756"></a>

## UE::Net::FNetTokenDataStore::FNetTokenStoreKey::FNetTokenStoreKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 112 · function

```
UE::Net::FNetTokenDataStore::FNetTokenStoreKey::FNetTokenStoreKey(uint32 InKeyIndex)
```

AST · строки 112–115

```
113 Инициализирует — : KeyIndex(InKeyIndex)
114 Пустое тело функции.
```

<a id="sym-1493757"></a>

## UE::Net::FNetTokenDataStore::FNetTokenStoreKey::GetKeyIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 117 · function

```
uint32 UE::Net::FNetTokenDataStore::FNetTokenStoreKey::GetKeyIndex() const
```

AST · строки 117–120

```
119 Возвращает KeyIndex
```

<a id="sym-1493758"></a>

## UE::Net::FNetTokenDataStore::FNetTokenStoreKey::IsValid

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 122 · function

```
bool UE::Net::FNetTokenDataStore::FNetTokenStoreKey::IsValid() const
```

Результат определяет оператор != для левого операнда KeyIndex и правого операнда InvalidKeyIndex.

AST · строки 122–125

```
124 Возвращает KeyIndex != InvalidKeyIndex
```

<a id="sym-1493759"></a>

## UE::Net::FNetTokenDataStore::FNetTokenStoreKey::operator ==

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 127 · prototype

```
bool UE::Net::FNetTokenDataStore::FNetTokenStoreKey::operator ==(const FNetTokenStoreKey & Other) const
```

Явное объявление · строки 127–127

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1493760"></a>

## UE::Net::FNetTokenDataStore::~FNetTokenDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 133 · prototype

```
UE::Net::FNetTokenDataStore::~FNetTokenDataStore()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490430)

<a id="sym-1493761"></a>

## UE::Net::FNetTokenDataStore::WriteNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 138 · prototype

```
void UE::Net::FNetTokenDataStore::WriteNetToken(UE::Net::FNetSerializationContext & Context,FNetToken Token) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490440)

Комментарий исходника

```
Write NetToken
```

<a id="sym-1493762"></a>

## UE::Net::FNetTokenDataStore::ReadNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 141 · prototype

```
FNetToken UE::Net::FNetTokenDataStore::ReadNetToken(UE::Net::FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490439)

Комментарий исходника

```
Read NetToken
```

<a id="sym-1493763"></a>

## UE::Net::FNetTokenDataStore::WriteNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 144 · prototype

```
void UE::Net::FNetTokenDataStore::WriteNetToken(FArchive & Ar,FNetToken Token)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490442)

Комментарий исходника

```
Write NetToken
```

<a id="sym-1493764"></a>

## UE::Net::FNetTokenDataStore::ReadNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 147 · prototype

```
FNetToken UE::Net::FNetTokenDataStore::ReadNetToken(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490441)

Комментарий исходника

```
Read NetToken
```

<a id="sym-1493765"></a>

## UE::Net::FNetTokenDataStore::FNetTokenDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 151 · prototype

```
UE::Net::FNetTokenDataStore::FNetTokenDataStore(FNetTokenStore & InTokenStore)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490429)

<a id="sym-1493766"></a>

## UE::Net::FNetTokenDataStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 153 · prototype

```
void UE::Net::FNetTokenDataStore::WriteTokenData(FNetSerializationContext & Context,FNetTokenStoreKey Key) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1493767"></a>

## UE::Net::FNetTokenDataStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 154 · prototype

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNetTokenDataStore::ReadTokenData(FNetSerializationContext & Context,const FNetToken & NetToken)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1493768"></a>

## UE::Net::FNetTokenDataStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 157 · prototype

```
void UE::Net::FNetTokenDataStore::WriteTokenData(FArchive & Ar,FNetTokenStoreKey Key,UPackageMap * Map=nullptr) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1493769"></a>

## UE::Net::FNetTokenDataStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 158 · prototype

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNetTokenDataStore::ReadTokenData(FArchive & Ar,const FNetToken & NetToken,UPackageMap * Map=nullptr)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1493770"></a>

## UE::Net::FNetTokenDataStore::GetTokenKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 160 · prototype

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNetTokenDataStore::GetTokenKey(FNetToken Token,const FNetTokenStoreState & TokenStoreState) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490431)

<a id="sym-1493771"></a>

## UE::Net::FNetTokenDataStore::GetTypeId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 162 · function

```
FNetToken::FTypeId UE::Net::FNetTokenDataStore::GetTypeId() const
```

AST · строки 162–165

```
164 Возвращает TypeId
```

<a id="sym-1493772"></a>

## UE::Net::FNetTokenDataStore::CreateAndStoreTokenForKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 168 · prototype

```
FNetToken UE::Net::FNetTokenDataStore::CreateAndStoreTokenForKey(FNetTokenStoreKey Key)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490432)

Комментарий исходника

```
Create new NetToken
```

<a id="sym-1493773"></a>

## UE::Net::FNetTokenDataStore::StoreTokenForKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 169 · prototype

```
void UE::Net::FNetTokenDataStore::StoreTokenForKey(FNetTokenStoreKey Key,FNetToken NetToken)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490433)

<a id="sym-1493774"></a>

## UE::Net::FNetTokenDataStore::GetNetTokenFromKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 170 · prototype

```
FNetToken UE::Net::FNetTokenDataStore::GetNetTokenFromKey(FNetTokenStoreKey) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490434)

<a id="sym-1493775"></a>

## UE::Net::FNetTokenDataStore::GetNextNetTokenStoreKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 173 · prototype

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNetTokenDataStore::GetNextNetTokenStoreKey()
```

[Разбор связанной реализации](symbols-1494.md#sym-1493817)

Комментарий исходника

```
Allocate next TokenStoreKey
```

<a id="sym-1493776"></a>

## UE::Net::FScopedNetTokenStoreAccess::FScopedNetTokenStoreAccess

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 193 · prototype

```
UE::Net::FScopedNetTokenStoreAccess::FScopedNetTokenStoreAccess(const FNetTokenStore * InTokenStore)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490464)

<a id="sym-1493777"></a>

## UE::Net::FScopedNetTokenStoreAccess::~FScopedNetTokenStoreAccess

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 195 · prototype

```
UE::Net::FScopedNetTokenStoreAccess::~FScopedNetTokenStoreAccess()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490465)

<a id="sym-1493778"></a>

## UE::Net::FNetTokenStore::UE_NONCOPYABLE

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 208 · prototype

```
UE::Net::FNetTokenStore::UE_NONCOPYABLE(FNetTokenStore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1493779"></a>

## UE::Net::FNetTokenStore::FNetTokenStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 210 · prototype

```
UE::Net::FNetTokenStore::FNetTokenStore()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490443)

<a id="sym-1493780"></a>

## UE::Net::FNetTokenStore::~FNetTokenStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 211 · prototype

```
UE::Net::FNetTokenStore::~FNetTokenStore()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490444)

<a id="sym-1493781"></a>

## UE::Net::FNetTokenStore::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 219 · prototype

```
void UE::Net::FNetTokenStore::Init(FInitParams & InitParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493782"></a>

## UE::Net::FNetTokenStore::IsAuthority

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 222 · function

```
bool UE::Net::FNetTokenStore::IsAuthority() const
```

Результат определяет оператор == для левого операнда Params.Authority и правого операнда FNetToken::ENetTokenAuthority::Authority.

AST · строки 222–225

```
224 Возвращает Params.Authority == FNetToken::ENetTokenAuthority::Authority
```

<a id="sym-1493783"></a>

## UE::Net::FNetTokenStore::IsLocalToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 228 · function

```
bool UE::Net::FNetTokenStore::IsLocalToken(const FNetToken NetToken) const
```

AST · строки 228–231

```
230 Возвращает !NetToken.IsValid() || IsAuthority() == NetToken.IsAssignedByAuthority()
```

<a id="sym-1493784"></a>

## UE::Net::FNetTokenStore::RegisterDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 234 · prototype

```
bool UE::Net::FNetTokenStore::RegisterDataStore(TUniquePtr<FNetTokenDataStore> DataStore,FName TokenStoreName)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490453)

Комментарий исходника

```
Register DataStore and return true if it was registered.
```

<a id="sym-1493785"></a>

## UE::Net::FNetTokenStore::UnRegisterDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 237 · prototype

```
bool UE::Net::FNetTokenStore::UnRegisterDataStore(FName TokenStoreName)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490454)

Комментарий исходника

```
UnRegister  a DataStore and return true if it was registered.
```

<a id="sym-1493786"></a>

## UE::Net::FNetTokenStore::GetDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 240 · prototype

```
const FNetTokenDataStore * UE::Net::FNetTokenStore::GetDataStore(FName Name) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490449)

Комментарий исходника

```
Get const access to data store by name.
```

<a id="sym-1493787"></a>

## UE::Net::FNetTokenStore::GetDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 243 · prototype

```
FNetTokenDataStore * UE::Net::FNetTokenStore::GetDataStore(FName Name)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490451)

Комментарий исходника

```
Get data store by name.
```

<a id="sym-1493788"></a>

## UE::Net::FNetTokenStore::CreateAndRegisterDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 247 · function

```
bool UE::Net::FNetTokenStore::CreateAndRegisterDataStore()
```

AST · строки 247–252

```
249 Объявляет — TUniquePtr<FNetTokenDataStore> NetTokenDataStore(MakeUnique<T>(*this));
251 Возвращает RegisterDataStore(MakeUnique<T>(*this), T::GetTokenStoreName())
```

<a id="sym-1493789"></a>

## UE::Net::FNetTokenStore::DeleteAndUnRegisterDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 256 · function

```
bool UE::Net::FNetTokenStore::DeleteAndUnRegisterDataStore()
```

AST · строки 256–259

```
258 Возвращает UnRegisterDataStore(T::GetTokenStoreName())
```

<a id="sym-1493790"></a>

## UE::Net::FNetTokenStore::GetDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 263 · function

```
T * UE::Net::FNetTokenStore::GetDataStore()
```

AST · строки 263–266

```
265 Возвращает static_cast<T*>(GetDataStore(T::GetTokenStoreName()))
```

<a id="sym-1493791"></a>

## UE::Net::FNetTokenStore::GetDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 270 · function

```
const T * UE::Net::FNetTokenStore::GetDataStore() const
```

AST · строки 270–273

```
272 Возвращает static_cast<const T*>(GetDataStore(T::GetTokenStoreName()))
```

<a id="sym-1493792"></a>

## UE::Net::FNetTokenStore::GetLocalNetTokenStoreState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 279 · function

```
const FNetTokenStoreState * UE::Net::FNetTokenStore::GetLocalNetTokenStoreState() const
```

Возвращает результат LocalNetTokenStoreState.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает LocalNetTokenStoreState.Get()
```

<a id="sym-1493793"></a>

## UE::Net::FNetTokenStore::GetLocalNetTokenStoreState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 285 · function

```
FNetTokenStoreState * UE::Net::FNetTokenStore::GetLocalNetTokenStoreState()
```

Возвращает результат LocalNetTokenStoreState.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает LocalNetTokenStoreState.Get()
```

<a id="sym-1493794"></a>

## UE::Net::FNetTokenStore::InitRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 291 · prototype

```
void UE::Net::FNetTokenStore::InitRemoteNetTokenStoreState(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490446)

Комментарий исходника

```
Init RemoteNetTokenStoreState for given ConnectionId, if it already exists it will be reset.
```

<a id="sym-1493795"></a>

## UE::Net::FNetTokenStore::GetRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 294 · prototype

```
const FNetTokenStoreState * UE::Net::FNetTokenStore::GetRemoteNetTokenStoreState(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490447)

Комментарий исходника

```
Get const access to RemoteNetTokenStoreState for given ConnectionId.
```

<a id="sym-1493796"></a>

## UE::Net::FNetTokenStore::GetRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 297 · prototype

```
FNetTokenStoreState * UE::Net::FNetTokenStore::GetRemoteNetTokenStoreState(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490448)

Комментарий исходника

```
Get RemoteNetTokenStoreState for given ConnectionId.
```

<a id="sym-1493797"></a>

## UE::Net::FNetTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 300 · prototype

```
void UE::Net::FNetTokenStore::WriteTokenData(FNetSerializationContext & Context,const FNetToken NetToken) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490455)

Комментарий исходника

```
Write data associated with the NetToken.
```

<a id="sym-1493798"></a>

## UE::Net::FNetTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 303 · prototype

```
void UE::Net::FNetTokenStore::ReadTokenData(FNetSerializationContext & Context,const FNetToken NetToken,FNetTokenStoreState & RemoteNetTokenStoreState)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490458)

Комментарий исходника

```
Read data associated with the NetToken.
```

<a id="sym-1493799"></a>

## UE::Net::FNetTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 306 · prototype

```
void UE::Net::FNetTokenStore::WriteTokenData(FArchive & Ar,const FNetToken NetToken,UPackageMap * Map=nullptr) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490456)

Комментарий исходника

```
Write data associated with the NetToken. Do not export anything via the UPackageMap.
```

<a id="sym-1493800"></a>

## UE::Net::FNetTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 309 · prototype

```
void UE::Net::FNetTokenStore::ReadTokenData(FArchive & Ar,const FNetToken NetToken,FNetTokenStoreState & RemoteNetTokenStoreState,UPackageMap * Map=nullptr)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490459)

Комментарий исходника

```
Read data associated with the NetToken. Do not export anything via the UPackageMap.
```

<a id="sym-1493801"></a>

## UE::Net::FNetTokenStore::ConditionalWriteNetTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 312 · prototype

```
void UE::Net::FNetTokenStore::ConditionalWriteNetTokenData(FNetSerializationContext & Context,Private::FNetExportContext * ExportContext,const FNetToken NetToken) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490460)

Комментарий исходника

```
Conditionally write NetTokenData unless already exported.
```

<a id="sym-1493802"></a>

## UE::Net::FNetTokenStore::ConditionalReadNetTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 315 · prototype

```
void UE::Net::FNetTokenStore::ConditionalReadNetTokenData(FNetSerializationContext & Context,const FNetToken NetToken)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490461)

Комментарий исходника

```
Conditionally read NetTokenData if exported.
```

<a id="sym-1493803"></a>

## UE::Net::FNetTokenStore::AppendExport

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 318 · prototype

```
void UE::Net::FNetTokenStore::AppendExport(FNetSerializationContext &,FNetToken NetToken)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490462)

Комментарий исходника

```
Utility methods, consolidate with other changes to NetTokenStore as next step.
```

<a id="sym-1493804"></a>

## UE::Net::FNetTokenStore::WriteNetTokenWithKnownType

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 325 · function

```
void UE::Net::FNetTokenStore::WriteNetTokenWithKnownType(FNetSerializationContext & Context,FNetToken NetToken)
```

AST · строки 325–342

```
327 Ветка препроцессора — #if UE_NET_VALIDATE_NETTOKENTYPE
329   Если (NetToken.IsValid())
331     Объявляет — const T* DataStore = GetDataStore<T>();
332     Если (!DataStore || (DataStore->GetTypeId() != NetToken.GetTypeId()))
334       Вызывает UE_LOGF(LogNetToken, Error, "Tried to write NetToken %ls using invalid NetTokenStore %ls", *NetToken.ToString(), *(T::GetTokenStoreName().ToString()))
336       Вызывает ensure(DataStore && (DataStore->GetTypeId() == NetToken.GetTypeId()))
340 Объявляет — const bool bWriteTypeId = false;
341 Вызывает FNetTokenStore::InternalWriteNetToken(Context, NetToken, bWriteTypeId)
```

<a id="sym-1493805"></a>

## UE::Net::FNetTokenStore::ReadNetTokenWithKnownType

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 348 · function

```
FNetToken UE::Net::FNetTokenStore::ReadNetTokenWithKnownType(FNetSerializationContext & Context)
```

AST · строки 348–363

```
350 Объявляет — FNetToken NetToken;
351 Если (T* DataStore = GetDataStore<T>())
353   Записывает в NetToken значение DataStore->ReadNetToken(Context)
355 Иначе
357   Вызывает UE_LOGF(LogNetToken, Error, "ReadNetTokenWithKnownType Tried to read NetToken using invalid NetTokenStore %ls", *(T::GetTokenStoreName().ToString()))
359   Вызывает ensure(DataStore)
362 Возвращает NetToken
```

<a id="sym-1493806"></a>

## UE::Net::FNetTokenStore::WriteNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 366 · function

```
void UE::Net::FNetTokenStore::WriteNetToken(FNetSerializationContext & Context,FNetToken NetToken) const
```

AST · строки 366–370

```
368 Объявляет — const bool bWriteTypeId = true;
369 Вызывает FNetTokenStore::InternalWriteNetToken(Context, NetToken, bWriteTypeId)
```

<a id="sym-1493807"></a>

## UE::Net::FNetTokenStore::ReadNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 373 · function

```
FNetToken UE::Net::FNetTokenStore::ReadNetToken(FNetSerializationContext & Context) const
```

Возвращает результат InternalReadNetToken с аргументами Context, FNetToken::InvalidTokenTypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает InternalReadNetToken(Context, FNetToken::InvalidTokenTypeId)
```

<a id="sym-1493808"></a>

## UE::Net::FNetTokenStore::WriteNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 379 · function

```
void UE::Net::FNetTokenStore::WriteNetToken(FArchive & Ar,FNetToken NetToken) const
```

AST · строки 379–383

```
381 Объявляет — const bool bWriteTypeId = true;
382 Вызывает FNetTokenStore::InternalWriteNetToken(Ar, NetToken, bWriteTypeId)
```

<a id="sym-1493809"></a>

## UE::Net::FNetTokenStore::ReadNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 386 · function

```
FNetToken UE::Net::FNetTokenStore::ReadNetToken(FArchive & Ar) const
```

Возвращает результат InternalReadNetToken с аргументами Ar, FNetToken::InvalidTokenTypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает InternalReadNetToken(Ar, FNetToken::InvalidTokenTypeId)
```

<a id="sym-1493810"></a>

## UE::Net::FNetTokenStore::InternalWriteNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 407 · prototype

```
void UE::Net::FNetTokenStore::InternalWriteNetToken(UE::Net::FNetSerializationContext & Context,FNetToken Token,bool bWriteTokenType)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490436)

Комментарий исходника

```
Internal method to write a NetToken, if bWriteTokenType is true it will write the TypeId as well.
```

<a id="sym-1493811"></a>

## UE::Net::FNetTokenStore::InternalWriteNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 408 · prototype

```
void UE::Net::FNetTokenStore::InternalWriteNetToken(FArchive & Ar,FNetToken Token,bool bWriteTokenType)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490438)

<a id="sym-1493812"></a>

## UE::Net::FNetTokenStore::InternalReadNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 411 · prototype

```
FNetToken UE::Net::FNetTokenStore::InternalReadNetToken(UE::Net::FNetSerializationContext & Context,FNetToken::FTypeId TokenTypeId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490435)

Комментарий исходника

```
Internal method to read a NetToken, if the TokenTypeId is valid it will be used instead of reading it from the bitstream
```

<a id="sym-1493813"></a>

## UE::Net::FNetTokenStore::InternalReadNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 412 · prototype

```
FNetToken UE::Net::FNetTokenStore::InternalReadNetToken(FArchive & Ar,FNetToken::FTypeId TokenTypeId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490437)

<a id="sym-1493814"></a>

## UE::Net::FNetTokenStore::ValidateAndStoreNetTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 414 · prototype

```
bool UE::Net::FNetTokenStore::ValidateAndStoreNetTokenData(FNetTokenDataStore & DataStore,FNetTokenStoreState & RemoteNetTokenStoreState,const FNetToken NetToken,const FNetTokenStoreKey StoreKey)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490457)

<a id="sym-1493815"></a>

## UE::Net::FNetTokenStore::GetAllNetTokens

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 416 · prototype

```
TArray<FNetToken> UE::Net::FNetTokenStore::GetAllNetTokens() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490463)

<a id="sym-1493816"></a>

## UE::Net::FNetTokenStore::MakeNetToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 418 · function

```
FNetToken UE::Net::FNetTokenStore::MakeNetToken(uint32 TypeId,uint32 Index,FNetToken::ENetTokenAuthority Authority)
```

AST · строки 418–426

```
420 Если ((TypeId < FNetToken::MaxTypeIdCount) && (Index < FNetToken::MaxNetTokenCount))
422   Возвращает FNetToken(TypeId, Index, Authority)
425 Возвращает FNetToken()
```

<a id="sym-1493817"></a>

## UE::Net::FNetTokenDataStore::GetNextNetTokenStoreKey

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/NetTokenStore.h, строка 434 · function

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNetTokenDataStore::GetNextNetTokenStoreKey()
```

AST с фрагментами · строки 434–449

```
436 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(&TokenStore))
436 Операция — ;
437 Объявляет — uint32 NextTokenStoreKeyIndex = (uint32)StoredTokens.Num();
438 Если (ensure(NextTokenStoreKeyIndex < FNetToken::MaxNetTokenCount))
440   Объявляет — FNetTokenStoreKey TokenKey(NextTokenStoreKeyIndex);
443   Вызывает StoredTokens.Add(FNetToken())
445   Возвращает TokenKey
448 Возвращает FNetTokenStoreKey()
```

<a id="sym-1493818"></a>

## GetIrisAsyncLoadingPriorityBits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReferenceTypes.h, строка 27 · function

```
uint32 GetIrisAsyncLoadingPriorityBits()
```

Возвращает результат UE::Net::GetBitsNeeded с аргументами EIrisAsyncLoadingPriority::Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UE::Net::GetBitsNeeded(EIrisAsyncLoadingPriority::Max)
```

<a id="sym-1493819"></a>

## ConvertAsyncLoadingPriority

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReferenceTypes.h, строка 32 · prototype

```
TAsyncLoadPriority ConvertAsyncLoadingPriority(EIrisAsyncLoadingPriority IrisPriority)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490642)

<a id="sym-1493820"></a>

## LexToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReferenceTypes.h, строка 34 · function

```
const TCHAR * LexToString(EIrisAsyncLoadingPriority Priority)
```

AST · строки 34–64

```
36 Выбор ветви — switch(Priority)
38   Ветка EIrisAsyncLoadingPriority::Default
40     Возвращает TEXT("Default")
41     Выходит из ближайшего цикла или switch — break;
43   Ветка EIrisAsyncLoadingPriority::High
45     Возвращает TEXT("High")
46     Выходит из ближайшего цикла или switch — break;
48   Ветка EIrisAsyncLoadingPriority::VeryHigh
50     Возвращает TEXT("VeryHigh")
51     Выходит из ближайшего цикла или switch — break;
53   Ветка EIrisAsyncLoadingPriority::Invalid
55     Возвращает TEXT("Invalid")
56     Выходит из ближайшего цикла или switch — break;
58   Ветка default
60     Вызывает ensure(false)
61     Возвращает TEXT("Missing")
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1493821"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIrisFilterConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1493822"></a>

## UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectPostInitDelegate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 91 · prototype

```
FOnRootObjectPostInit::RegistrationType & UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectPostInitDelegate(UObjectReplicationBridge * Bridge)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490647)

Комментарий исходника

```
(Client only) After a root object has been attached and initialized.
```

<a id="sym-1493823"></a>

## UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectDetachedDelegate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 93 · prototype

```
FOnRootObjectDetached::RegistrationType & UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectDetachedDelegate(UObjectReplicationBridge * Bridge)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490648)

Комментарий исходника

```
(Client only) Before a root object is detached; any sub-objects that are part of this root will also be detached before the root.
```

<a id="sym-1493824"></a>

## UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectPostInitDelegate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 95 · prototype

```
FOnSubObjectPostInit::RegistrationType & UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectPostInitDelegate(UObjectReplicationBridge * Bridge)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490649)

Комментарий исходника

```
(Client only) After a sub-object has been attached and initialized.
```

<a id="sym-1493825"></a>

## UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectDetachedDelegate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 97 · prototype

```
FOnSubObjectDetached::RegistrationType & UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectDetachedDelegate(UObjectReplicationBridge * Bridge)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490650)

Комментарий исходника

```
(Client only) Before a sub-object is detached, either on it's own or before it's parent root object is detached.
```

<a id="sym-1493826"></a>

## UObjectReplicationBridge::UObjectReplicationBridge

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 128 · prototype

```
UObjectReplicationBridge::UObjectReplicationBridge()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490651)

<a id="sym-1493827"></a>

## UObjectReplicationBridge::GetReplicatedObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 131 · prototype

```
UObject * UObjectReplicationBridge::GetReplicatedObject(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490674)

Комментарий исходника

```
Get the Object from a replicated handle, if the handle is invalid or not is a replicated handle the function will return nullptr
```

<a id="sym-1493828"></a>

## UObjectReplicationBridge::GetReplicatedRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 134 · prototype

```
FNetRefHandle UObjectReplicationBridge::GetReplicatedRefHandle(const UObject * Object,EGetRefHandleFlags GetRefHandleFlags=EGetRefHandleFlags::None) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490676)

Комментарий исходника

```
Get NetRefHandle from a replicated UObject.
```

<a id="sym-1493829"></a>

## UObjectReplicationBridge::GetReplicatedRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 137 · prototype

```
FNetRefHandle UObjectReplicationBridge::GetReplicatedRefHandle(FNetHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490677)

Комментарий исходника

```
Get NetRefHandle from a NetHandle.
```

<a id="sym-1493830"></a>

## UObjectReplicationBridge::ResolveObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 140 · prototype

```
UObject * UObjectReplicationBridge::ResolveObjectReference(const UE::Net::FNetObjectReference & ObjectRef,const UE::Net::FNetObjectResolveContext & ResolveContext)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490664)

Комментарий исходника

```
Try to resolve UObject from NetObjectReference, this function tries to resolve the object by loading if necessary.
```

<a id="sym-1493831"></a>

## UObjectReplicationBridge::DescribeObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 143 · prototype

```
FString UObjectReplicationBridge::DescribeObjectReference(const UE::Net::FNetObjectReference & ObjectRef,const UE::Net::FNetObjectResolveContext & ResolveContext)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490665)

Комментарий исходника

```
Describe the NetObjectReference
```

<a id="sym-1493832"></a>

## UObjectReplicationBridge::GetOrCreateObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 146 · prototype

```
UE::Net::FNetObjectReference UObjectReplicationBridge::GetOrCreateObjectReference(const UObject * Instance) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490666)

Комментарий исходника

```
Get or create NetObjectReference for object instance.
```

<a id="sym-1493833"></a>

## UObjectReplicationBridge::GetOrCreateObjectReference

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 149 · prototype

```
UE::Net::FNetObjectReference UObjectReplicationBridge::GetOrCreateObjectReference(const FString & Path,const UObject * Outer) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490667)

Комментарий исходника

```
Get or create NetObjectReference for object identified by path relative to outer.
```

<a id="sym-1493834"></a>

## UObjectReplicationBridge::StartReplicatingRootObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 160 · prototype

```
FNetRefHandle UObjectReplicationBridge::StartReplicatingRootObject(UObject * Instance,const FRootObjectReplicationParams & Params,UE::Net::FNetObjectFactoryId NetFactoryId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490684)

Комментарий исходника

```
Start replicating a RootObject and return a valid NetRefHandle if successful. 

@param Instance The instance that needs to be replicated
@param Params Optional configuration parameters to specify how the root object will be replicated.
@param NetFactoryId NetFactory to use for this object.
@return The NetRefHandle associated to this object if the operation succeeded.
```

<a id="sym-1493835"></a>

## UObjectReplicationBridge::StartReplicatingRootObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 169 · prototype

```
FNetRefHandle UObjectReplicationBridge::StartReplicatingRootObject(UObject * Instance,UE::Net::FNetObjectFactoryId NetFactoryId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490685)

Комментарий исходника

```
Start replicating a RootObject and return a valid NetRefHandle if successful. 

@param Instance The instance that needs to be replicated
@param NetFactoryId NetFactory to use for this object.
@return The NetRefHandle associated to this object if the operation succeeded.
```

<a id="sym-1493836"></a>

## UObjectReplicationBridge::StartReplicatingSubObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 179 · prototype

```
FNetRefHandle UObjectReplicationBridge::StartReplicatingSubObject(UObject * Instance,const FSubObjectReplicationParams & Params,UE::Net::FNetObjectFactoryId NetFactoryId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490687)

Комментарий исходника

```
Start replicating a SubObject and return a valid NetRefHandle if successful.

@param Instance, the object that should be replicated as a SubObject
@param Params, See FSubObjectReplicationParams for details.
@param NetFactoryId NetFactory to use for this SubObject.
@return The NetRefHandle of the subobject if successful.
```

<a id="sym-1493837"></a>

## UObjectReplicationBridge::StopReplicatingNetObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 186 · prototype

```
void UObjectReplicationBridge::StopReplicatingNetObject(UObject * Instance,EEndReplicationFlags EndReplicationFlags=EEndReplicationFlags::Destroy)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490701)

Комментарий исходника

```
Stop replicating any type of NetObject. @see UReplicationBridge::StopReplicatingNetObject for more details.
@param Instance The instance that won't be replicated anymore
@param EndReplicationFlags Optional settings to modify the function behavior. Defaults to destroy the  instance on remote clients.
```

<a id="sym-1493838"></a>

## UObjectReplicationBridge::SetSubObjectNetCondition

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 193 · prototype

```
void UObjectReplicationBridge::SetSubObjectNetCondition(FNetRefHandle SubObjectHandle,ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490691)

Комментарий исходника

```
Set NetCondition for a subobject, the condition is used to determine if the SubObject should replicate or not.
@note As the filtering is done at the serialization level it is typically more efficient to use a separate NetObject for connection 
specific data as filtering can then be done at a higher level.
```

<a id="sym-1493839"></a>

## UObjectReplicationBridge::IsRootObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 196 · prototype

```
bool UObjectReplicationBridge::IsRootObject(FNetRefHandle RootObjectHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490692)

Комментарий исходника

```
Returns true if the handle is valid and associated with a root object
```

<a id="sym-1493840"></a>

## UObjectReplicationBridge::GetRootObjectOfAnyObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 203 · prototype

```
FNetRefHandle UObjectReplicationBridge::GetRootObjectOfAnyObject(FNetRefHandle NetRefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490693)

Комментарий исходника

```
Returns the root object handle associated with any object. 
If the passed handle is a subobject it will return its root.  
If the passed handle is a rootobject it will return the same handle.
```

<a id="sym-1493841"></a>

## UObjectReplicationBridge::GetRootObjectOfSubObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 206 · prototype

```
FNetRefHandle UObjectReplicationBridge::GetRootObjectOfSubObject(FNetRefHandle SubObjectHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490694)

Комментарий исходника

```
Get the handle of the root object of any replicated subobject. SubObjectHandle MUST be binded to a subobject
```

<a id="sym-1493842"></a>

## UObjectReplicationBridge::GetNetFactory

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 209 · prototype

```
UNetObjectFactory * UObjectReplicationBridge::GetNetFactory(UE::Net::FNetObjectFactoryId FactoryId) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490661)

Комментарий исходника

```
Returns the associated factory created for this bridge.
```

<a id="sym-1493843"></a>

## UObjectReplicationBridge::AddStaticDestructionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 212 · prototype

```
void UObjectReplicationBridge::AddStaticDestructionInfo(const FString & ObjectPath,const UObject * Outer,const UE::Net::FDestructionParameters & Parameters)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490668)

Комментарий исходника

```
Add static destruction info, this is used when stably named objects are destroyed prior to starting replication
```

<a id="sym-1493844"></a>

## UObjectReplicationBridge::StoreDestructionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 215 · prototype

```
FNetRefHandle UObjectReplicationBridge::StoreDestructionInfo(FNetRefHandle Handle,const UE::Net::FDestructionParameters & Parameters)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490669)

Комментарий исходника

```
Store static destruction info for the replicated object.
```

<a id="sym-1493845"></a>

## UObjectReplicationBridge::RemoveDestructionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 218 · prototype

```
void UObjectReplicationBridge::RemoveDestructionInfo(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490670)

Комментарий исходника

```
Remove static destruction info for the replicated object.
```

<a id="sym-1493846"></a>

## UObjectReplicationBridge::RemapPathForPIE

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 221 · function

```
bool UObjectReplicationBridge::RemapPathForPIE(uint32 ConnectionId,FString & Path,bool bReading) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 221–221

```
221 Возвращает false
```

<a id="sym-1493847"></a>

## UObjectReplicationBridge::ObjectLevelHasFinishedLoading

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 225 · function

```
bool UObjectReplicationBridge::ObjectLevelHasFinishedLoading(UObject * Object) const
```

Возвращает результат ObjectContainerHasFinishedLoading с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает ObjectContainerHasFinishedLoading(Object)
```

<a id="sym-1493848"></a>

## UObjectReplicationBridge::ObjectContainerHasFinishedLoading

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 228 · function

```
bool UObjectReplicationBridge::ObjectContainerHasFinishedLoading(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–228

```
228 Возвращает true
```

<a id="sym-1493849"></a>

## UObjectReplicationBridge::AddDependentObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 235 · prototype

```
void UObjectReplicationBridge::AddDependentObject(FNetRefHandle Parent,FNetRefHandle DependentObject,UE::Net::EDependentObjectSchedulingHint SchedulingHint=UE::Net::EDependentObjectSchedulingHint::Default)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490695)

Комментарий исходника

```
Adds a dependent object. A dependent object can replicate separately or if a parent replicates.
Dependent objects cannot be filtered out by dynamic filtering unless the parent is also filtered out.
@note: There is no guarantee that the data will end up in the same packet so it is a very loose form of dependency.
```

<a id="sym-1493850"></a>

## UObjectReplicationBridge::RemoveDependentObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 238 · prototype

```
void UObjectReplicationBridge::RemoveDependentObject(FNetRefHandle Parent,FNetRefHandle DependentObject)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490696)

Комментарий исходника

```
Remove dependent object from parent. The dependent object will function as a standard standalone replicated object.
```

<a id="sym-1493851"></a>

## UObjectReplicationBridge::AddCreationDependencyLink

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 241 · prototype

```
void UObjectReplicationBridge::AddCreationDependencyLink(FNetRefHandle Parent,FNetRefHandle Child)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490697)

Комментарий исходника

```
Force the child to only be created after the parent exists on a client. This also forces the child to never be relevant if their parents are not also relevant at the same time.
```

<a id="sym-1493852"></a>

## UObjectReplicationBridge::RemoveCreationDependencyLink

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 244 · prototype

```
void UObjectReplicationBridge::RemoveCreationDependencyLink(FNetRefHandle Parent,FNetRefHandle Child)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490698)

Комментарий исходника

```
Remove a creation dependency link on the child
```

<a id="sym-1493853"></a>

## UObjectReplicationBridge::SetObjectWantsToBeDormant

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 249 · prototype

```
void UObjectReplicationBridge::SetObjectWantsToBeDormant(FNetRefHandle Handle,bool bWantsToBeDormant)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490737)

Комментарий исходника

```
Set whether object should go dormant. If dormancy is enabled any dirty state will be replicated first.
```

<a id="sym-1493854"></a>

## UObjectReplicationBridge::GetObjectWantsToBeDormant

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 252 · prototype

```
bool UObjectReplicationBridge::GetObjectWantsToBeDormant(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490736)

Комментарий исходника

```
Returns whether the object wants to be dormant.
```

<a id="sym-1493855"></a>

## UObjectReplicationBridge::NetFlushDormantObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 255 · prototype

```
void UObjectReplicationBridge::NetFlushDormantObject(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490738)

Комментарий исходника

```
Trigger a single poll to refresh the dirty values of a dormant object.
```

<a id="sym-1493856"></a>

## UObjectReplicationBridge::SetPollFrequency

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 258 · prototype

```
void UObjectReplicationBridge::SetPollFrequency(FNetRefHandle RootHandle,float PollFrequency)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490766)

Комментарий исходника

```
Set poll frequency on root object and its subobjects. They will be polled on the same frame.
```

<a id="sym-1493857"></a>

## UObjectReplicationBridge::SetClassDynamicFilterConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 261 · prototype

```
void UObjectReplicationBridge::SetClassDynamicFilterConfig(FName ClassPathName,const UE::Net::FNetObjectFilterHandle FilterHandle,FName FilterProfile=NAME_None)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490753)

Комментарий исходника

```
Set the object filter to use for objects of this class and any derived classes without an explicit config.
```

<a id="sym-1493858"></a>

## UObjectReplicationBridge::SetClassDynamicFilterConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 262 · prototype

```
void UObjectReplicationBridge::SetClassDynamicFilterConfig(FName ClassPathName,FName FilterName,FName FilterProfile=NAME_None)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490754)

<a id="sym-1493859"></a>

## UObjectReplicationBridge::SetClassTypeStatsConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 265 · prototype

```
void UObjectReplicationBridge::SetClassTypeStatsConfig(FName ClassPathName,FName TypeStatsName)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490751)

Комментарий исходника

```
Set the TypeStats to use for specified class and any derived classes without explicit config
```

<a id="sym-1493860"></a>

## UObjectReplicationBridge::SetClassTypeStatsConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 266 · prototype

```
void UObjectReplicationBridge::SetClassTypeStatsConfig(const FString & ClassPathName,const FString & TypeStatsName)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490752)

<a id="sym-1493861"></a>

## UObjectReplicationBridge::ShouldUseVerboseCsvStats

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 269 · prototype

```
bool UObjectReplicationBridge::ShouldUseVerboseCsvStats() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490655)

Комментарий исходника

```
Getter for CVar net.Iris.UseVerboseIrisCsvStats which is true if we want per-class iris stats output to CSV
```

<a id="sym-1493862"></a>

## UObjectReplicationBridge::GetDefaultSpatialFilterName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 272 · function

```
FName UObjectReplicationBridge::GetDefaultSpatialFilterName() const
```

AST · строки 272–272

```
272 Возвращает DefaultSpatialFilterName
```

<a id="sym-1493863"></a>

## UObjectReplicationBridge::IsNetRefHandlePreRegistered

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 275 · prototype

```
bool UObjectReplicationBridge::IsNetRefHandlePreRegistered(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490678)

Комментарий исходника

```
Return true only if Handle was registered via PreRegisterNewObjectReferenceHandle or PreregisterObjectWithReferenceHandle
```

<a id="sym-1493864"></a>

## UObjectReplicationBridge::GetPreRegisteredObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 278 · prototype

```
UObject * UObjectReplicationBridge::GetPreRegisteredObject(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490675)

Комментарий исходника

```
Get the Object from a handle, even if the object was pre-registered and hasn't replicated yet.
```

<a id="sym-1493865"></a>

## UObjectReplicationBridge::SendErrorWithNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 281 · function

```
void UObjectReplicationBridge::SendErrorWithNetRefHandle(UE::Net::ENetRefHandleError ErrorType,FNetRefHandle RefHandle,uint32 ConnectionId,TConstArrayView<const FNetRefHandle> ExtraNetRefHandle={},const UE::Net::FNetErrorContext & ErrorContext=UE::Net::FNetErrorContext ())
```

AST · строки 281–281

```
281 Пустое тело функции.
```

<a id="sym-1493866"></a>

## UObjectReplicationBridge::PreRegisterNewObjectReferenceHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 291 · prototype

```
UE::Net::FNetRefHandle UObjectReplicationBridge::PreRegisterNewObjectReferenceHandle(UObject * Instance)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490679)

Комментарий исходника

```
Creates a NetRefHandle explicitly for object Instance and flags it as pre-registered in the ObjectReferenceCache.
If supported by an object factory, the pre-registered flag is meant to be serialized in a root object creation header
and when a client receives a dynamic object header with this flag, it will look for an instance already registered by
PreRegisterObjectWithReferenceHandle instead of creating a new instance of the object.
Meant for use by the NetDriver's CreateNetIDForObject function.
@see UNetDriver::CreateNetIDForObject, UObjectReplicationBridge::PreRegisterObjectWithReferenceHandle
```

<a id="sym-1493867"></a>

## UObjectReplicationBridge::PreRegisterObjectWithReferenceHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 301 · prototype

```
void UObjectReplicationBridge::PreRegisterObjectWithReferenceHandle(const UObject * Instance,FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490680)

Комментарий исходника

```
Directly assigns Handle to object Instance and flags it as pre-registered in the ObjectReferenceCache.
If supported by the object factory, clients receiving an object creation header with the pre-registered flag
will look for existing instances registered by this function instead of creating a new instance and
use the found instance for replication.
Meant for use by the NetDriver's AssignNetIDToObject function.
@see UNetDriver::AssignNetIDToObject, UObjectReplicationBridge::PreRegisterNewObjectReferenceHandle
```

<a id="sym-1493868"></a>

## UObjectReplicationBridge::ReloadConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 304 · prototype

```
void UObjectReplicationBridge::ReloadConfig()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490757)

Комментарий исходника

```
Re-initialize config-driven parameters found in ObjectReplicationBridgeConfig.
```

<a id="sym-1493869"></a>

## UObjectReplicationBridge::PrintDynamicFilterClassConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 348 · prototype

```
void UObjectReplicationBridge::PrintDynamicFilterClassConfig(uint32 ArgTraits)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490815)

Комментарий исходника

```
Debug functions that are triggered via console commands declared in ObjectReplicationBridgeDebugging.cpp
```

<a id="sym-1493870"></a>

## UObjectReplicationBridge::PrintReplicatedObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 349 · prototype

```
void UObjectReplicationBridge::PrintReplicatedObjects(uint32 ArgTraits) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490818)

<a id="sym-1493871"></a>

## UObjectReplicationBridge::PrintAlwaysRelevantObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 350 · prototype

```
void UObjectReplicationBridge::PrintAlwaysRelevantObjects(uint32 ArgTraits) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490823)

<a id="sym-1493872"></a>

## UObjectReplicationBridge::PrintRelevantObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 351 · prototype

```
void UObjectReplicationBridge::PrintRelevantObjects(uint32 ArgTraits) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490821)

<a id="sym-1493873"></a>

## UObjectReplicationBridge::PrintRelevantObjectsForConnections

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 352 · prototype

```
void UObjectReplicationBridge::PrintRelevantObjectsForConnections(const TArray<FString> & Args) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490825)

<a id="sym-1493874"></a>

## UObjectReplicationBridge::PrintNetCullDistances

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 353 · prototype

```
void UObjectReplicationBridge::PrintNetCullDistances(const TArray<FString> & Args) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490830)

<a id="sym-1493875"></a>

## UObjectReplicationBridge::PrintPushBasedStatuses

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 354 · prototype

```
void UObjectReplicationBridge::PrintPushBasedStatuses() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490838)

<a id="sym-1493876"></a>

## UObjectReplicationBridge::PrintDebugInfoForNetRefHandlesAndConnections

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 356 · prototype

```
void UObjectReplicationBridge::PrintDebugInfoForNetRefHandlesAndConnections(const TArray<FNetRefHandle> & NetHandles,const TArray<FString> & Args,EPrintDebugInfoTraits PrintTraits)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490842)

<a id="sym-1493877"></a>

## UObjectReplicationBridge::PrintDebugInfoForNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 357 · prototype

```
void UObjectReplicationBridge::PrintDebugInfoForNetRefHandle(const FNetRefHandle NetHandle,uint32 ConnectionId,EPrintDebugInfoTraits PrintTraits=EPrintDebugInfoTraits::Default) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490844)

<a id="sym-1493878"></a>

## UObjectReplicationBridge::~UObjectReplicationBridge

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 360 · prototype

```
UObjectReplicationBridge::~UObjectReplicationBridge()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490654)

<a id="sym-1493879"></a>

## UObjectReplicationBridge::Initialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 364 · prototype

```
void UObjectReplicationBridge::Initialize(UReplicationSystem * InReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490656)

<a id="sym-1493880"></a>

## UObjectReplicationBridge::Deinitialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 365 · prototype

```
void UObjectReplicationBridge::Deinitialize()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490657)

<a id="sym-1493881"></a>

## UObjectReplicationBridge::PreSendUpdateSingleHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 366 · prototype

```
void UObjectReplicationBridge::PreSendUpdateSingleHandle(FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490708)

<a id="sym-1493882"></a>

## UObjectReplicationBridge::PreSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 367 · prototype

```
void UObjectReplicationBridge::PreSendUpdate()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490710)

<a id="sym-1493883"></a>

## UObjectReplicationBridge::OnStartPreSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 368 · prototype

```
void UObjectReplicationBridge::OnStartPreSendUpdate()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490709)

<a id="sym-1493884"></a>

## UObjectReplicationBridge::OnPostSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 369 · prototype

```
void UObjectReplicationBridge::OnPostSendUpdate()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490711)

<a id="sym-1493885"></a>

## UObjectReplicationBridge::OnPostReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 370 · prototype

```
void UObjectReplicationBridge::OnPostReceiveUpdate()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490712)

<a id="sym-1493886"></a>

## UObjectReplicationBridge::UpdateInstancesWorldLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 371 · prototype

```
void UObjectReplicationBridge::UpdateInstancesWorldLocation()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490733)

<a id="sym-1493887"></a>

## UObjectReplicationBridge::PruneStaleObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 372 · prototype

```
void UObjectReplicationBridge::PruneStaleObjects()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490713)

<a id="sym-1493888"></a>

## UObjectReplicationBridge::CacheNetRefHandleCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 373 · prototype

```
bool UObjectReplicationBridge::CacheNetRefHandleCreationInfo(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490700)

<a id="sym-1493889"></a>

## UObjectReplicationBridge::OnProtocolMismatchReported

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 374 · prototype

```
void UObjectReplicationBridge::OnProtocolMismatchReported(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<uint8> & ClientCDOStateBytes=TArray<uint8> ())
```

[Разбор связанной реализации](symbols-1491.md#sym-1490767)

<a id="sym-1493890"></a>

## UObjectReplicationBridge::OnErrorWithNetRefHandleReported

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 375 · prototype

```
void UObjectReplicationBridge::OnErrorWithNetRefHandleReported(UE::Net::ENetRefHandleError ErrorType,FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<FNetRefHandle> & ExtraHandles,const FString & DiagnosticMessage)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490768)

<a id="sym-1493891"></a>

## UObjectReplicationBridge::RemoveDestructionInfosForGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 376 · prototype

```
void UObjectReplicationBridge::RemoveDestructionInfosForGroup(UE::Net::FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490671)

<a id="sym-1493892"></a>

## UObjectReplicationBridge::RemoveDestructionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 377 · prototype

```
void UObjectReplicationBridge::RemoveDestructionInfo(UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490672)

<a id="sym-1493893"></a>

## UObjectReplicationBridge::OnErrorBitstreamCorrupted

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 381 · prototype

```
void UObjectReplicationBridge::OnErrorBitstreamCorrupted(FNetRefHandle RefHandle,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490769)

<a id="sym-1493894"></a>

## UObjectReplicationBridge::OnErrorCannotReplicateObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 382 · prototype

```
void UObjectReplicationBridge::OnErrorCannotReplicateObject(FNetRefHandle RefHandle,uint32 ConnectionId,const FString & ClientDiagnosticMessage)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490770)

<a id="sym-1493895"></a>

## UObjectReplicationBridge::OnErrorBlockedByAsyncLoading

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 383 · prototype

```
void UObjectReplicationBridge::OnErrorBlockedByAsyncLoading(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<FNetRefHandle> & MustBeMappedRefs)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490771)

<a id="sym-1493896"></a>

## UObjectReplicationBridge::OnErrorBlockedByParents

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 384 · prototype

```
void UObjectReplicationBridge::OnErrorBlockedByParents(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<FNetRefHandle> & BlockedParents)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490772)

<a id="sym-1493897"></a>

## UObjectReplicationBridge::OnProtocolMismatchDetected

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 389 · function

```
void UObjectReplicationBridge::OnProtocolMismatchDetected(FNetRefHandle ObjectHandle,const TArray<uint8> & CDOStateBytes=TArray<uint8> ())
```

AST · строки 389–389

```
389 Пустое тело функции.
```

<a id="sym-1493898"></a>

## UObjectReplicationBridge::GetObjectFromReferenceHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 392 · prototype

```
UObject * UObjectReplicationBridge::GetObjectFromReferenceHandle(FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490663)

Комментарий исходника

```
Lookup the UObject associated with the provided Handle. This function will not try to resolve the reference.
```

<a id="sym-1493899"></a>

## UObjectReplicationBridge::SetInstancePreUpdateFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 398 · prototype

```
void UObjectReplicationBridge::SetInstancePreUpdateFunction(FInstancePreUpdateFunction InPreUpdateFunction)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490715)

Комментарий исходника

```
Set the function that we should call before copying state data.
```

<a id="sym-1493900"></a>

## UObjectReplicationBridge::GetInstancePreUpdateFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 401 · prototype

```
FInstancePreUpdateFunction UObjectReplicationBridge::GetInstancePreUpdateFunction() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490716)

Комментарий исходника

```
Get the function that we should call before copying state data.
```

<a id="sym-1493901"></a>

## UObjectReplicationBridge::SetPollWithObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 406 · prototype

```
void UObjectReplicationBridge::SetPollWithObject(FNetRefHandle ObjectToPollWith,FNetRefHandle Object)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490735)

Комментарий исходника

```
Force polling of Object when ObjectToPollWith is polled.
```

<a id="sym-1493902"></a>

## UObjectReplicationBridge::ConvertPollFrequencyIntoFrames

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 410 · prototype

```
uint8 UObjectReplicationBridge::ConvertPollFrequencyIntoFrames(float PollFrequency) const
```

Комментарий исходника

```
Transform a poll frequency (in updates per second) to an equivalent number of frames.
```

<a id="sym-1493903"></a>

## UObjectReplicationBridge::ReinitPollFrequency

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 414 · prototype

```
void UObjectReplicationBridge::ReinitPollFrequency()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490765)

Комментарий исходника

```
Re-initialize the poll frequency of all replicated root objects.
```

<a id="sym-1493904"></a>

## UObjectReplicationBridge::LoadConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 417 · prototype

```
void UObjectReplicationBridge::LoadConfig()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490758)

Комментарий исходника

```
Re-initialize config-driven parameters found in ObjectReplicationBridgeConfig.
```

<a id="sym-1493905"></a>

## UObjectReplicationBridge::ForceUpdateWorldLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 420 · prototype

```
void UObjectReplicationBridge::ForceUpdateWorldLocation(FNetRefHandle NetRefHandle,UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490731)

Комментарий исходника

```
Force the specified object to update it's cached WorldLocation data.
```

<a id="sym-1493906"></a>

## UObjectReplicationBridge::SetShouldUseDefaultSpatialFilterFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 426 · prototype

```
void UObjectReplicationBridge::SetShouldUseDefaultSpatialFilterFunction(TFunction<bool (const UClass *)>)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490760)

Комментарий исходника

```
Set the function used to determine whether an object should use the default spatial filter
unless the class is configured to use some other filter.
```

<a id="sym-1493907"></a>

## UObjectReplicationBridge::SetShouldSubclassUseSameFilterFunction

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 429 · prototype

```
void UObjectReplicationBridge::SetShouldSubclassUseSameFilterFunction(TFunction<bool (const UClass * Class,const UClass * Subclass)>)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490761)

Комментарий исходника

```
Set the function used to determine whether two classes are to be considered equal when it comes to filtering. Used on subclasses.
```

<a id="sym-1493908"></a>

## UObjectReplicationBridge::FindOrCachePollFrequency

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 432 · prototype

```
bool UObjectReplicationBridge::FindOrCachePollFrequency(const UClass * Class,float & OutPollPeriod)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490741)

Комментарий исходника

```
Finds the final poll frequency for a class and cache it for future lookups. OutPollPeriod will only be modified if this method returns true.
```

<a id="sym-1493909"></a>

## UObjectReplicationBridge::GetClassPollFrequency

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 439 · prototype

```
bool UObjectReplicationBridge::GetClassPollFrequency(const UClass * Class,float & OutPollPeriod) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490740)

Комментарий исходника

```
Find the poll period of a class if it was configured with an override. 
Use this only if all class configs have been properly cached.
OutPollPeriod will only be modified if this method returns true.
```

<a id="sym-1493910"></a>

## UObjectReplicationBridge::GetClassIrisAsyncLoadingPriority

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 442 · prototype

```
EIrisAsyncLoadingPriority UObjectReplicationBridge::GetClassIrisAsyncLoadingPriority(const UClass * Class)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490742)

Комментарий исходника

```
Find the configured async loading priority for a given class.  Will return EIrisAsyncLoadingPriority::Default if no class config exist
```

<a id="sym-1493911"></a>

## UObjectReplicationBridge::IsClassCritical

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 445 · prototype

```
bool UObjectReplicationBridge::IsClassCritical(const UClass * Class)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490745)

Комментарий исходника

```
Returns true if the class is considered critical and we force a disconnection if a protocol mismatch prevents instances of this class from replicating.
```

<a id="sym-1493912"></a>

## UObjectReplicationBridge::IsClassReplicatedByDefault

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 448 · prototype

```
bool UObjectReplicationBridge::IsClassReplicatedByDefault(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490746)

Комментарий исходника

```
Returns true if the class is replicated by default. This bridge will assume so.
```

<a id="sym-1493913"></a>

## UObjectReplicationBridge::PrintConnectionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 451 · prototype

```
FString UObjectReplicationBridge::PrintConnectionInfo(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490747)

Комментарий исходника

```
Returns the most relevant description of the client tied to this connection id.
```

<a id="sym-1493914"></a>

## UObjectReplicationBridge::GetMaxTickRate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 454 · function

```
float UObjectReplicationBridge::GetMaxTickRate() const
```

AST · строки 454–454

```
454 Возвращает MaxTickRate
```

<a id="sym-1493915"></a>

## UObjectReplicationBridge::SetMaxTickRate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 457 · prototype

```
void UObjectReplicationBridge::SetMaxTickRate(float InMaxTickRate)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490748)

Комментарий исходника

```
Change the max tick rate to match the one from the engine
```

<a id="sym-1493916"></a>

## UObjectReplicationBridge::FindConnectionsFromArgs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 463 · prototype

```
TArray<uint32> UObjectReplicationBridge::FindConnectionsFromArgs(const TArray<FString> & Args) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490773)

Комментарий исходника

```
Parses a list of arguments and returns a list of Connection's that match them
Ex: ConnectionId=1 or ConnectionId=1,5,7
```

<a id="sym-1493917"></a>

## UObjectReplicationBridge::GetDynamicFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 466 · prototype

```
UE::Net::FNetObjectFilterHandle UObjectReplicationBridge::GetDynamicFilter(const UClass * Class,bool bRequireForceEnabled,FName & OutFilterProfile)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490755)

Комментарий исходника

```
Retrieves the dynamic filter to set for the given class. Will return an invalid handle if no dynamic filter should be set.
```

<a id="sym-1493918"></a>

## UObjectReplicationBridge::ForcePollObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 471 · prototype

```
void UObjectReplicationBridge::ForcePollObject(FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490717)

Комментарий исходника

```
Forcibly poll a single replicated object
```

<a id="sym-1493919"></a>

## UObjectReplicationBridge::BuildPollList

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 474 · prototype

```
void UObjectReplicationBridge::BuildPollList(UE::Net::FNetBitArrayView ObjectsConsideredForPolling)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490718)

Комментарий исходника

```
Build the list of relevant objects who hit their polling period or were flagged ForceNetUpdate.
```

<a id="sym-1493920"></a>

## UObjectReplicationBridge::PreUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 477 · prototype

```
void UObjectReplicationBridge::PreUpdate(const UE::Net::FNetBitArrayView ObjectsConsideredForPolling)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490724)

Комментарий исходника

```
Call the user function PreUpdate (aka PreReplication) on objects about to be polled.
```

<a id="sym-1493921"></a>

## UObjectReplicationBridge::FinalizeDirtyObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 480 · prototype

```
void UObjectReplicationBridge::FinalizeDirtyObjects()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490727)

Комментарий исходника

```
Find any objects that got set dirty by user code during PreUpdate then lock future modifications to the global dirty list
```

<a id="sym-1493922"></a>

## UObjectReplicationBridge::ReconcileNewSubObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 483 · prototype

```
void UObjectReplicationBridge::ReconcileNewSubObjects(UE::Net::FNetBitArrayView ObjectsConsideredForPolling)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490728)

Комментарий исходника

```
Find any new subobjects created inside PreUpdate and ensure they will be replicated this frame
```

<a id="sym-1493923"></a>

## UObjectReplicationBridge::PollAndCopy

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 486 · prototype

```
void UObjectReplicationBridge::PollAndCopy(const UE::Net::FNetBitArrayView ObjectsConsideredForPolling)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490726)

Комментарий исходника

```
Poll all objects in the list and copy the dirty source data into the ReplicationState buffers
```

<a id="sym-1493924"></a>

## UObjectReplicationBridge::RegisterRemoteInstance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 489 · prototype

```
void UObjectReplicationBridge::RegisterRemoteInstance(FNetRefHandle RefHandle,UObject * InstancePtr,const UE::Net::FReplicationProtocol * Protocol,UE::Net::FReplicationInstanceProtocol * InstanceProtocol,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490704)

Комментарий исходника

```
Register instance received from remote, binding RefHandle, instance and protocol together
```

<a id="sym-1493925"></a>

## UObjectReplicationBridge::DetachRootObjectFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 498 · prototype

```
void UObjectReplicationBridge::DetachRootObjectFromRemote(FNetRefHandle RootObjectHandle,UE::Net::EDetachReason DetachReason,UE::Net::FNetObjectFactoryId NetFactoryId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490702)

Комментарий исходника

```
Called when the authority tells a client that a root object is no longer replicated to this client.
Will remove the root object and all it's subobjects from the replication system locally and ask the factory to deal with the instance of the object.
@param RootObjectHandle The handle of the root object
@param DetachReason The reason why the object is no longer replicated
@param NetFactoryId The netobjectfactory of the detached object
```

<a id="sym-1493926"></a>

## UObjectReplicationBridge::DetachSubObjectFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 506 · prototype

```
void UObjectReplicationBridge::DetachSubObjectFromRemote(FNetRefHandle SubObjectHandle,UE::Net::EDetachReason DetachReason,UE::Net::FNetObjectFactoryId NetFactoryId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490703)

Комментарий исходника

```
Called when the authority tells a client that a specific subobject is no longer replicated to this client.
@param SubObjectHandle The handle of the sub object
@param DetachReason The reason why the object is no longer replicated
@param NetFactoryId The netobjectfactory of the detached object
```

<a id="sym-1493927"></a>

## UObjectReplicationBridge::DetachInstanceFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 516 · prototype

```
void UObjectReplicationBridge::DetachInstanceFromRemote(FNetRefHandle Handle,EReplicationBridgeDestroyInstanceReason DestroyReason,EReplicationBridgeDestroyInstanceFlags DestroyFlags,UE::Net::FNetObjectFactoryId NetFactoryId)
```

Комментарий исходника

```
Called when the instance is detached from the protocol on request by the remote. 
@param Handle The handle of the object to destroy or tear off.
@param DestroyReason Reason for destroying the instance. 
@param DestroyFlags Special flags such as whether the instance may be destroyed when reason is TearOff, which may revert to destroying, or Destroy.
```

<a id="sym-1493928"></a>

## UObjectReplicationBridge::DetachSubObjectInstancesFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 519 · prototype

```
void UObjectReplicationBridge::DetachSubObjectInstancesFromRemote(UE::Net::FInternalNetRefIndex RootObjectIndex,EReplicationBridgeDestroyInstanceReason DestroyReason,EReplicationBridgeDestroyInstanceFlags DestroyFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1493929"></a>

## UObjectReplicationBridge::SetNetPushIdOnInstance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 521 · prototype

```
void UObjectReplicationBridge::SetNetPushIdOnInstance(UE::Net::FReplicationInstanceProtocol * InstanceProtocol,FNetHandle NetHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490739)

<a id="sym-1493930"></a>

## UObjectReplicationBridge::FindClassesInPollPeriodOverrides

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 524 · prototype

```
void UObjectReplicationBridge::FindClassesInPollPeriodOverrides()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490759)

Комментарий исходника

```
Tries to load the classes used in poll period overrides.
```

<a id="sym-1493931"></a>

## UObjectReplicationBridge::InternalStartReplicatingRootObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 526 · prototype

```
FNetRefHandle UObjectReplicationBridge::InternalStartReplicatingRootObject(UObject * Instance,const FRootObjectReplicationParams & Params,UE::Net::FNetObjectFactoryId NetFactoryId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490683)

<a id="sym-1493932"></a>

## UObjectReplicationBridge::StartReplicatingNetObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 529 · prototype

```
UE::Net::FNetRefHandle UObjectReplicationBridge::StartReplicatingNetObject(UObject * Instance,UE::Net::EReplicationFragmentTraits Traits,UE::Net::FNetObjectFactoryId NetFactoryId,bool bForceNewHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490682)

Комментарий исходника

```
Does all that is necessary to replicate any given UObject. Returns the object's handle if successful
```

<a id="sym-1493933"></a>

## UObjectReplicationBridge::GetPrioritizer

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 532 · prototype

```
UE::Net::FNetObjectPrioritizerHandle UObjectReplicationBridge::GetPrioritizer(const UClass * Class,bool bRequireForceEnabled)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490756)

Комментарий исходника

```
Retrieves the prioritizer to set for the given class. If bRequireForceEnabled the config needs to have bForceEnableOnAllInstances set in order for this method to return the configured prioritizer. Returns an invalid handle if no prioritizer should be set.
```

<a id="sym-1493934"></a>

## UObjectReplicationBridge::AssignDynamicFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 535 · prototype

```
void UObjectReplicationBridge::AssignDynamicFilter(UObject * Instance,const FRootObjectReplicationParams & Params,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490686)

Комментарий исходника

```
Assign the proper dynamic filter to a new object
```

<a id="sym-1493935"></a>

## UObjectReplicationBridge::ShouldClassBeDeltaCompressed

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 538 · prototype

```
bool UObjectReplicationBridge::ShouldClassBeDeltaCompressed(const UClass * Class)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490744)

Комментарий исходника

```
Returns true if instances of this class should be delta compressed
```

<a id="sym-1493936"></a>

## UObjectReplicationBridge::SetSubObjectDormancyStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 541 · prototype

```
void UObjectReplicationBridge::SetSubObjectDormancyStatus(FNetRefHandle SubObjectRefHandle,FNetRefHandle OwnerRefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490690)

Комментарий исходника

```
Set the initial dormancy status of a subobject
```

<a id="sym-1493937"></a>

## UObjectReplicationBridge::OptionallySetObjectRequiresFrequentWorldLocationUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 544 · prototype

```
void UObjectReplicationBridge::OptionallySetObjectRequiresFrequentWorldLocationUpdate(FNetRefHandle RefHandle,bool bDesiresFrequentWorldLocationUpdate)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490749)

Комментарий исходника

```
Marks a spatially filtered object as requiring or not requiring frequent world location updates independent of it having dirty replicated properties
```

<a id="sym-1493938"></a>

## UObjectReplicationBridge::UpdateRootObjectWorldInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 553 · prototype

```
void UObjectReplicationBridge::UpdateRootObjectWorldInfo(const FUpdateWorldInfoContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490732)

Комментарий исходника

```
Update the WorldLocationInfo of a specific root object
```

<a id="sym-1493939"></a>

## UObjectReplicationBridge::GetTypeStatsIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 556 · prototype

```
int32 UObjectReplicationBridge::GetTypeStatsIndex(const UClass * Class)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490750)

Комментарий исходника

```
Returns the TypeStatsIndex this class should use
```

<a id="sym-1493940"></a>

## UObjectReplicationBridge::GetConfigClassPathName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 560 · prototype

```
FName UObjectReplicationBridge::GetConfigClassPathName(const UClass * Class)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490743)

<a id="sym-1493941"></a>

## UObjectReplicationBridge::CreateDestructionProtocol

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 562 · prototype

```
void UObjectReplicationBridge::CreateDestructionProtocol()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490658)

<a id="sym-1493942"></a>

## UObjectReplicationBridge::InitConditionalPropertyDelegates

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 563 · prototype

```
void UObjectReplicationBridge::InitConditionalPropertyDelegates()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490762)

<a id="sym-1493943"></a>

## UObjectReplicationBridge::InitNetObjectFactories

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 564 · prototype

```
void UObjectReplicationBridge::InitNetObjectFactories()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490659)

<a id="sym-1493944"></a>

## UObjectReplicationBridge::DeinitNetObjectFactories

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 565 · prototype

```
void UObjectReplicationBridge::DeinitNetObjectFactories()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490660)

<a id="sym-1493945"></a>

## UObjectReplicationBridge::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 567 · prototype

```
void UObjectReplicationBridge::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490662)

<a id="sym-1493946"></a>

## UObjectReplicationBridge::GetStaticDestructionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 578 · function

```
const UE::Net::Private::FStaticDestructionInfo * UObjectReplicationBridge::GetStaticDestructionInfo(UE::Net::FNetRefHandle Handle) const
```

Возвращает результат StaticObjectsPendingDestroy.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает StaticObjectsPendingDestroy.Find(Handle)
```

<a id="sym-1493947"></a>

## UObjectReplicationBridge::WriteNetRefHandleCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 589 · prototype

```
bool UObjectReplicationBridge::WriteNetRefHandleCreationInfo(FReplicationBridgeSerializationContext & Context,FNetRefHandle Handle,UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490699)

Комментарий исходника

```
Write data required to instantiate NetObject remotely to bitstream.
@param Context The serialization context parameters.
@param Handle The handle of the object to write creation data for.
@param InternalObjectIndex the internalindex we are currently writing creation info for.
```

<a id="sym-1493948"></a>

## UObjectReplicationBridge::DestroyNetObjectFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 596 · prototype

```
void UObjectReplicationBridge::DestroyNetObjectFromRemote(UE::Net::FInternalNetRefIndex InternalObjectIndex,UE::Net::Private::EInternalDetachReason InternalDetachReason)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490689)

Комментарий исходника

```
Client only function that executes the EndReplication request by the authority
@param InternalObjectIndex The index of the object to destroy
@param InternalDetachReason Reason the object is no longer replicated
```

<a id="sym-1493949"></a>

## UObjectReplicationBridge::ReadAndExecuteDestructionInfoFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 598 · prototype

```
void UObjectReplicationBridge::ReadAndExecuteDestructionInfoFromRemote(FReplicationBridgeSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490673)

<a id="sym-1493950"></a>

## UObjectReplicationBridge::CreateNetRefHandleFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 601 · prototype

```
FReplicationBridgeCreateNetRefHandleResult UObjectReplicationBridge::CreateNetRefHandleFromRemote(FNetRefHandle RootObjectNetHandle,FNetRefHandle WantedNetHandle,FReplicationBridgeSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490705)

Комментарий исходника

```
Read data required to instantiate NetObject from bitstream.
```

<a id="sym-1493951"></a>

## UObjectReplicationBridge::PostApplyInitialState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 604 · prototype

```
void UObjectReplicationBridge::PostApplyInitialState(UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490707)

Комментарий исходника

```
Invoked after we have applied the initial state for an object.
```

<a id="sym-1493952"></a>

## UObjectReplicationBridge::SubObjectCreatedFromReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 607 · prototype

```
void UObjectReplicationBridge::SubObjectCreatedFromReplication(UE::Net::FInternalNetRefIndex RootObjectIndex,FNetRefHandle SubObjectCreated)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490706)

Комментарий исходника

```
Invoked right before we apply the state for a new received subobject but after we have applied state on the root object.
```

<a id="sym-1493953"></a>

## UObjectReplicationBridge::IsReplicatingTransactionally

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 610 · prototype

```
bool UObjectReplicationBridge::IsReplicatingTransactionally() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490681)

Комментарий исходника

```
Gets the bReplicateTransactionally flag from the ReplicationSystem
```

<a id="sym-1493954"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 742 · prototype

```
ENUM_CLASS_FLAGS(UObjectReplicationBridge::EPrintDebugInfoTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1493955"></a>

## UE::Net::Private::FAsyncLoadingSimulator::AddStalledObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 752 · function

```
void UE::Net::Private::FAsyncLoadingSimulator::AddStalledObject(UObjectReplicationBridge * Bridge,FNetRefHandle ReplicatedObject)
```

AST · строки 752–759

```
754 Вызывает check(Bridge)
755 Если (ReplicatedObject.IsValid())
757   Вызывает Bridge->DebugObjectsForcedToStall.AddUnique(ReplicatedObject)
```

<a id="sym-1493956"></a>

## UE::Net::Private::FAsyncLoadingSimulator::RemoveStalledObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 761 · function

```
void UE::Net::Private::FAsyncLoadingSimulator::RemoveStalledObject(UObjectReplicationBridge * Bridge,FNetRefHandle ReplicatedObject)
```

AST · строки 761–765

```
763 Вызывает check(Bridge)
764 Вызывает Bridge->DebugObjectsForcedToStall.Remove(ReplicatedObject)
```

<a id="sym-1493957"></a>

## UE::Net::Private::FAsyncLoadingSimulator::RemoveAllStalledObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 767 · function

```
void UE::Net::Private::FAsyncLoadingSimulator::RemoveAllStalledObjects(UObjectReplicationBridge * Bridge)
```

AST · строки 767–771

```
769 Вызывает check(Bridge)
770 Вызывает Bridge->DebugObjectsForcedToStall.Empty()
```

<a id="sym-1493958"></a>

## UE::Net::Private::FAsyncLoadingSimulator::HasStalledObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 773 · function

```
bool UE::Net::Private::FAsyncLoadingSimulator::HasStalledObjects(UObjectReplicationBridge * Bridge)
```

AST · строки 773–777

```
775 Вызывает check(Bridge)
776 Возвращает !Bridge->DebugObjectsForcedToStall.IsEmpty()
```

<a id="sym-1493959"></a>

## UE::Net::Private::FAsyncLoadingSimulator::IsObjectStalled

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 779 · function

```
bool UE::Net::Private::FAsyncLoadingSimulator::IsObjectStalled(UObjectReplicationBridge * Bridge,FNetRefHandle Handle)
```

AST · строки 779–783

```
781 Вызывает check(Bridge)
782 Возвращает Bridge->DebugObjectsForcedToStall.Contains(Handle)
```

<a id="sym-1493960"></a>

## UE::Net::Private::FAsyncLoadingSimulator::CreateNetRefHandleFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 785 · function

```
FReplicationBridgeCreateNetRefHandleResult UE::Net::Private::FAsyncLoadingSimulator::CreateNetRefHandleFromRemote(UObjectReplicationBridge * Bridge,FNetRefHandle RootObjectNetHandle,FNetRefHandle WantedNetHandle,FReplicationBridgeSerializationContext & Context)
```

AST · строки 785–789

```
787 Вызывает check(Bridge)
788 Возвращает Bridge->CreateNetRefHandleFromRemote(RootObjectNetHandle, WantedNetHandle, Context)
```

<a id="sym-1493961"></a>

## UE::Net::Private::FBridgeSerialization::WriteNetRefHandleCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 802 · function

```
bool UE::Net::Private::FBridgeSerialization::WriteNetRefHandleCreationInfo(UObjectReplicationBridge * Bridge,FReplicationBridgeSerializationContext & Context,FNetRefHandle Handle,FInternalNetRefIndex InternalObjectIndex)
```

Возвращает результат Bridge->WriteNetRefHandleCreationInfo с аргументами Context, Handle, InternalObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–805

```
804 Возвращает Bridge->WriteNetRefHandleCreationInfo(Context, Handle, InternalObjectIndex)
```

<a id="sym-1493962"></a>

## UE::Net::Private::FBridgeSerialization::GetStaticDestructionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 807 · function

```
const UE::Net::Private::FStaticDestructionInfo * UE::Net::Private::FBridgeSerialization::GetStaticDestructionInfo(UObjectReplicationBridge * Bridge,UE::Net::FNetRefHandle Handle)
```

Возвращает результат Bridge->GetStaticDestructionInfo с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–810

```
809 Возвращает Bridge->GetStaticDestructionInfo(Handle)
```

<a id="sym-1493963"></a>

## UE::Net::Private::FBridgeSerialization::DestroyNetObjectFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 812 · function

```
void UE::Net::Private::FBridgeSerialization::DestroyNetObjectFromRemote(UObjectReplicationBridge * Bridge,FInternalNetRefIndex InternalObjectIndex,EInternalDetachReason InternalDetachReason)
```

Передаёт управление Bridge->DestroyNetObjectFromRemote с аргументами InternalObjectIndex, InternalDetachReason. Сам вызов записан как отдельная инструкция.

AST · строки 812–815

```
814 Вызывает Bridge->DestroyNetObjectFromRemote(InternalObjectIndex, InternalDetachReason)
```

<a id="sym-1493964"></a>

## UE::Net::Private::FBridgeSerialization::ReadAndExecuteDestructionInfoFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 817 · function

```
void UE::Net::Private::FBridgeSerialization::ReadAndExecuteDestructionInfoFromRemote(UObjectReplicationBridge * Bridge,FReplicationBridgeSerializationContext & Context)
```

Передаёт управление Bridge->ReadAndExecuteDestructionInfoFromRemote с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 817–820

```
819 Вызывает Bridge->ReadAndExecuteDestructionInfoFromRemote(Context)
```

<a id="sym-1493965"></a>

## UE::Net::Private::FBridgeSerialization::CreateNetRefHandleFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 822 · function

```
FReplicationBridgeCreateNetRefHandleResult UE::Net::Private::FBridgeSerialization::CreateNetRefHandleFromRemote(UObjectReplicationBridge * Bridge,FNetRefHandle RootObjectNetHandle,FNetRefHandle WantedNetHandle,FReplicationBridgeSerializationContext & Context)
```

Возвращает результат Bridge->CreateNetRefHandleFromRemote с аргументами RootObjectNetHandle, WantedNetHandle, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает Bridge->CreateNetRefHandleFromRemote(RootObjectNetHandle, WantedNetHandle, Context)
```

<a id="sym-1493966"></a>

## UE::Net::Private::FBridgeSerialization::PostApplyInitialState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 827 · function

```
void UE::Net::Private::FBridgeSerialization::PostApplyInitialState(UObjectReplicationBridge * Bridge,FInternalNetRefIndex InternalObjectIndex)
```

Возвращает результат Bridge->PostApplyInitialState с аргументами InternalObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает Bridge->PostApplyInitialState(InternalObjectIndex)
```

<a id="sym-1493967"></a>

## UE::Net::Private::FBridgeSerialization::SubObjectCreatedFromReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 832 · function

```
void UE::Net::Private::FBridgeSerialization::SubObjectCreatedFromReplication(UObjectReplicationBridge * Bridge,UE::Net::FInternalNetRefIndex RootObjectIndex,FNetRefHandle SubObjectCreated)
```

Возвращает результат Bridge->SubObjectCreatedFromReplication с аргументами RootObjectIndex, SubObjectCreated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает Bridge->SubObjectCreatedFromReplication(RootObjectIndex, SubObjectCreated)
```

<a id="sym-1493968"></a>

## UE::Net::Private::FBridgeSerialization::IsReplicatingTransactionally

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridge.h, строка 837 · function

```
bool UE::Net::Private::FBridgeSerialization::IsReplicatingTransactionally(const UObjectReplicationBridge * Bridge)
```

Возвращает результат Bridge->IsReplicatingTransactionally без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает Bridge->IsReplicatingTransactionally()
```

<a id="sym-1493969"></a>

## UObjectReplicationBridgeConfig::GetConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 148 · prototype

```
const UObjectReplicationBridgeConfig * UObjectReplicationBridgeConfig::GetConfig()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490776)

<a id="sym-1493970"></a>

## UObjectReplicationBridgeConfig::GetPollConfigs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 150 · prototype

```
TConstArrayView<FObjectReplicationBridgePollConfig> UObjectReplicationBridgeConfig::GetPollConfigs() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490777)

<a id="sym-1493971"></a>

## UObjectReplicationBridgeConfig::GetFilterConfigs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 151 · prototype

```
TConstArrayView<FObjectReplicationBridgeFilterConfig> UObjectReplicationBridgeConfig::GetFilterConfigs() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490778)

<a id="sym-1493972"></a>

## UObjectReplicationBridgeConfig::GetPrioritizerConfigs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 152 · prototype

```
TConstArrayView<FObjectReplicationBridgePrioritizerConfig> UObjectReplicationBridgeConfig::GetPrioritizerConfigs() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490779)

<a id="sym-1493973"></a>

## UObjectReplicationBridgeConfig::GetDeltaCompressionConfigs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 153 · prototype

```
TConstArrayView<FObjectReplicationBridgeDeltaCompressionConfig> UObjectReplicationBridgeConfig::GetDeltaCompressionConfigs() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490780)

<a id="sym-1493974"></a>

## UObjectReplicationBridgeConfig::GetCriticalClassConfigs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 154 · prototype

```
TConstArrayView<FObjectReplicatedBridgeCriticalClassConfig> UObjectReplicationBridgeConfig::GetCriticalClassConfigs() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490781)

<a id="sym-1493975"></a>

## UObjectReplicationBridgeConfig::GetTypeStatsConfigs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 155 · prototype

```
TConstArrayView<FObjectReplicationBridgeTypeStatsConfig> UObjectReplicationBridgeConfig::GetTypeStatsConfigs() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490782)

<a id="sym-1493976"></a>

## UObjectReplicationBridgeConfig::GetAsyncLoadingClassConfigs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 156 · prototype

```
TConstArrayView<FObjectReplicationBridgeAsyncLoadingClassConfig> UObjectReplicationBridgeConfig::GetAsyncLoadingClassConfigs() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490783)

<a id="sym-1493977"></a>

## UObjectReplicationBridgeConfig::GetNetRefHandleGeneratorClass

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 158 · function

```
UClass * UObjectReplicationBridgeConfig::GetNetRefHandleGeneratorClass() const
```

AST · строки 158–158

```
158 Возвращает NetRefHandleGeneratorClass
```

<a id="sym-1493978"></a>

## UObjectReplicationBridgeConfig::GetDefaultSpatialFilterName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 160 · prototype

```
FName UObjectReplicationBridgeConfig::GetDefaultSpatialFilterName() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493982)

<a id="sym-1493979"></a>

## UObjectReplicationBridgeConfig::GetRequiredNetDriverChannelClassName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 161 · prototype

```
FName UObjectReplicationBridgeConfig::GetRequiredNetDriverChannelClassName() const
```

[Разбор связанной реализации](symbols-1494.md#sym-1493983)

<a id="sym-1493980"></a>

## UObjectReplicationBridgeConfig::AreAllClassesCritical

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 164 · function

```
bool UObjectReplicationBridgeConfig::AreAllClassesCritical() const
```

AST · строки 164–164

```
164 Возвращает bAllClassesCritical
```

<a id="sym-1493981"></a>

## UObjectReplicationBridgeConfig::UObjectReplicationBridgeConfig

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 167 · prototype

```
UObjectReplicationBridgeConfig::UObjectReplicationBridgeConfig()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490775)

<a id="sym-1493982"></a>

## UObjectReplicationBridgeConfig::GetDefaultSpatialFilterName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 241 · function

```
FName UObjectReplicationBridgeConfig::GetDefaultSpatialFilterName() const
```

AST · строки 241–244

```
243 Возвращает DefaultSpatialFilterName
```

<a id="sym-1493983"></a>

## UObjectReplicationBridgeConfig::GetRequiredNetDriverChannelClassName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.h, строка 246 · function

```
FName UObjectReplicationBridgeConfig::GetRequiredNetDriverChannelClassName() const
```

AST · строки 246–249

```
248 Возвращает RequiredNetDriverChannelClassName
```

<a id="sym-1493984"></a>

## UFieldOfViewNetObjectPrioritizer::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.h, строка 81 · prototype

```
void UFieldOfViewNetObjectPrioritizer::Init(FNetObjectPrioritizerInitParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490877)

Комментарий исходника

```
UNetObjectPrioritizer interface
```

<a id="sym-1493985"></a>

## UFieldOfViewNetObjectPrioritizer::Deinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.h, строка 82 · prototype

```
void UFieldOfViewNetObjectPrioritizer::Deinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490878)

<a id="sym-1493986"></a>

## UFieldOfViewNetObjectPrioritizer::Prioritize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.h, строка 83 · prototype

```
void UFieldOfViewNetObjectPrioritizer::Prioritize(FNetObjectPrioritizationParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490879)

<a id="sym-1493987"></a>

## UFieldOfViewNetObjectPrioritizer::PrepareBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.h, строка 129 · prototype

```
void UFieldOfViewNetObjectPrioritizer::PrepareBatch(FBatchParams & BatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490880)

<a id="sym-1493988"></a>

## UFieldOfViewNetObjectPrioritizer::PrioritizeBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.h, строка 130 · prototype

```
void UFieldOfViewNetObjectPrioritizer::PrioritizeBatch(FBatchParams & BatchParams)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490881)

<a id="sym-1493989"></a>

## UFieldOfViewNetObjectPrioritizer::FinishBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.h, строка 131 · prototype

```
void UFieldOfViewNetObjectPrioritizer::FinishBatch(const FBatchParams & BatchParams,FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490882)

<a id="sym-1493990"></a>

## UFieldOfViewNetObjectPrioritizer::SetupBatchParams

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.h, строка 132 · prototype

```
void UFieldOfViewNetObjectPrioritizer::SetupBatchParams(FBatchParams & OutBatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 MaxBatchObjectCount,FMemStackBase & Mem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490883)

<a id="sym-1493991"></a>

## UFieldOfViewNetObjectPrioritizer::SetupCalculationConstants

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.h, строка 133 · prototype

```
void UFieldOfViewNetObjectPrioritizer::SetupCalculationConstants(FPriorityCalculationConstants & OutConstants)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490884)

<a id="sym-1493992"></a>

## ULocationBasedNetObjectPrioritizer::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 23 · prototype

```
void ULocationBasedNetObjectPrioritizer::Init(FNetObjectPrioritizerInitParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490886)

Комментарий исходника

```
UNetObjectPrioritizer interface
```

<a id="sym-1493993"></a>

## ULocationBasedNetObjectPrioritizer::Deinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 24 · prototype

```
void ULocationBasedNetObjectPrioritizer::Deinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490887)

<a id="sym-1493994"></a>

## ULocationBasedNetObjectPrioritizer::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 25 · prototype

```
void ULocationBasedNetObjectPrioritizer::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490888)

<a id="sym-1493995"></a>

## ULocationBasedNetObjectPrioritizer::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 26 · prototype

```
bool ULocationBasedNetObjectPrioritizer::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectPrioritizerAddObjectParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490889)

<a id="sym-1493996"></a>

## ULocationBasedNetObjectPrioritizer::RemoveObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 27 · prototype

```
void ULocationBasedNetObjectPrioritizer::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectPrioritizationInfo & Info)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490890)

<a id="sym-1493997"></a>

## ULocationBasedNetObjectPrioritizer::UpdateObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 28 · prototype

```
void ULocationBasedNetObjectPrioritizer::UpdateObjects(FNetObjectPrioritizerUpdateParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490891)

<a id="sym-1493998"></a>

## ULocationBasedNetObjectPrioritizer::ULocationBasedNetObjectPrioritizer

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 31 · prototype

```
ULocationBasedNetObjectPrioritizer::ULocationBasedNetObjectPrioritizer()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490885)

<a id="sym-1493999"></a>

## ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::IsUsingWorldLocations

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 35 · function

```
bool ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::IsUsingWorldLocations() const
```

AST · строки 35–35

```
35 Возвращает GetLocationStateIndex() == InvalidStateIndex
```

<a id="sym-1494000"></a>

## ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::IsUsingLocationInState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 36 · function

```
bool ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::IsUsingLocationInState() const
```

AST · строки 36–36

```
36 Возвращает GetLocationStateIndex() != InvalidStateIndex
```

