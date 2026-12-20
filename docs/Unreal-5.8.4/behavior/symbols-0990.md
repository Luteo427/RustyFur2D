# Записи 989001–990000

[По модулям](README.md) · [Предыдущий том](symbols-0989.md) · [Следующий том](symbols-0991.md)

<a id="sym-989001"></a>

## TraceServices::INetProfilerProvider::~INetProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 251 · prototype

```
TraceServices::INetProfilerProvider::~INetProfilerProvider()
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989002"></a>

## TraceServices::INetProfilerProvider::GetNetTraceVersion

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 255 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetNetTraceVersion() const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989003"></a>

## TraceServices::INetProfilerProvider::GetNameCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 258 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetNameCount() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989004"></a>

## TraceServices::INetProfilerProvider::ReadNames

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 259 · prototype

```
void TraceServices::INetProfilerProvider::ReadNames(TFunctionRef<void (const FNetProfilerName *,uint64)> Callback) const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989005"></a>

## TraceServices::INetProfilerProvider::ReadName

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 260 · prototype

```
void TraceServices::INetProfilerProvider::ReadName(uint32 NameIndex,TFunctionRef<void (const FNetProfilerName &)> Callback) const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989006"></a>

## TraceServices::INetProfilerProvider::GetEventTypesCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 263 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetEventTypesCount() const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989007"></a>

## TraceServices::INetProfilerProvider::ReadEventTypes

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 264 · prototype

```
void TraceServices::INetProfilerProvider::ReadEventTypes(TFunctionRef<void (const FNetProfilerEventType *,uint64)> Callback) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989008"></a>

## TraceServices::INetProfilerProvider::ReadEventType

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 265 · prototype

```
void TraceServices::INetProfilerProvider::ReadEventType(uint32 EventTypeIndex,TFunctionRef<void (const FNetProfilerEventType &)> Callback) const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989009"></a>

## TraceServices::INetProfilerProvider::GetGameInstanceCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 268 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetGameInstanceCount() const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989010"></a>

## TraceServices::INetProfilerProvider::ReadGameInstances

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 269 · prototype

```
void TraceServices::INetProfilerProvider::ReadGameInstances(TFunctionRef<void (const FNetProfilerGameInstance &)> Callback) const
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989011"></a>

## TraceServices::INetProfilerProvider::GetGameInstanceChangeCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 270 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetGameInstanceChangeCount() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989012"></a>

## TraceServices::INetProfilerProvider::GetConnectionCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 273 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetConnectionCount(uint32 GameInstanceIndex) const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989013"></a>

## TraceServices::INetProfilerProvider::ReadConnections

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 274 · prototype

```
void TraceServices::INetProfilerProvider::ReadConnections(uint32 GameInstanceIndex,TFunctionRef<void (const FNetProfilerConnection &)> Callback) const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989014"></a>

## TraceServices::INetProfilerProvider::ReadConnection

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 275 · prototype

```
void TraceServices::INetProfilerProvider::ReadConnection(uint32 ConnectionIndex,TFunctionRef<void (const FNetProfilerConnection &)> Callback) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989015"></a>

## TraceServices::INetProfilerProvider::GetConnectionChangeCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 276 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetConnectionChangeCount() const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989016"></a>

## TraceServices::INetProfilerProvider::GetObjectCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 279 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetObjectCount(uint32 GameInstanceIndex) const
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989017"></a>

## TraceServices::INetProfilerProvider::ReadObjects

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 280 · prototype

```
void TraceServices::INetProfilerProvider::ReadObjects(uint32 GameInstanceIndex,TFunctionRef<void (const FNetProfilerObjectInstance &)> Callback) const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989018"></a>

## TraceServices::INetProfilerProvider::ReadObject

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 281 · prototype

```
void TraceServices::INetProfilerProvider::ReadObject(uint32 GameInstanceIndex,uint32 ObjectIndex,TFunctionRef<void (const FNetProfilerObjectInstance &)> Callback) const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989019"></a>

## TraceServices::INetProfilerProvider::GetObjectsChangeCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 282 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetObjectsChangeCount(uint32 GameInstanceIndex) const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989020"></a>

## TraceServices::INetProfilerProvider::FindPacketIndexFromPacketSequence

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 285 · prototype

```
int32 TraceServices::INetProfilerProvider::FindPacketIndexFromPacketSequence(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 SequenceNumber) const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989021"></a>

## TraceServices::INetProfilerProvider::GetPacketCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 288 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetPacketCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989022"></a>

## TraceServices::INetProfilerProvider::EnumeratePackets

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 291 · prototype

```
void TraceServices::INetProfilerProvider::EnumeratePackets(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd,TFunctionRef<void (const FNetProfilerPacket &)> Callback) const
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989023"></a>

## TraceServices::INetProfilerProvider::GetPacketChangeCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 293 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetPacketChangeCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989024"></a>

## TraceServices::INetProfilerProvider::EnumeratePacketContentEventsByIndex

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 296 · prototype

```
void TraceServices::INetProfilerProvider::EnumeratePacketContentEventsByIndex(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 StartEventIndex,uint32 EndEventIndex,TFunctionRef<void (const FNetProfilerContentEvent &)> Callback) const
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989025"></a>

## TraceServices::INetProfilerProvider::EnumeratePacketContentEventsByPosition

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 298 · prototype

```
void TraceServices::INetProfilerProvider::EnumeratePacketContentEventsByPosition(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndex,uint32 StartPosition,uint32 EndPosition,TFunctionRef<void (const FNetProfilerContentEvent &)> Callback) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989026"></a>

## TraceServices::INetProfilerProvider::GetPacketContentEventChangeCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 300 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetPacketContentEventChangeCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989027"></a>

## TraceServices::INetProfilerProvider::GetNetStatsCounterTypesCount

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 303 · prototype

```
uint32 TraceServices::INetProfilerProvider::GetNetStatsCounterTypesCount() const
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989028"></a>

## TraceServices::INetProfilerProvider::ReadNetStatsCounterTypes

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 304 · prototype

```
void TraceServices::INetProfilerProvider::ReadNetStatsCounterTypes(TFunctionRef<void (const FNetProfilerStatsCounterType *,uint64)> Callback) const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989029"></a>

## TraceServices::INetProfilerProvider::ReadNetStatsCounterType

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 305 · prototype

```
void TraceServices::INetProfilerProvider::ReadNetStatsCounterType(uint32 TypeIndex,TFunctionRef<void (const FNetProfilerStatsCounterType &)> Callback) const
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989030"></a>

## TraceServices::INetProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 310 · prototype

```
ITable<FNetProfilerAggregatedStats> * TraceServices::INetProfilerProvider::CreateAggregation(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd,uint32 StartPosition,uint32 EndPosition) const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989031"></a>

## TraceServices::INetProfilerProvider::CreateStatsCountersAggregation

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 314 · prototype

```
ITable<FNetProfilerAggregatedStatsCounterStats> * TraceServices::INetProfilerProvider::CreateStatsCountersAggregation(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989032"></a>

## TraceServices::GetNetProfilerProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 317 · prototype

```
FName TraceServices::GetNetProfilerProviderName()
```

[Разбор связанной реализации](symbols-0988.md#sym-987383)

<a id="sym-989033"></a>

## TraceServices::ReadNetProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/NetProfiler.h, строка 318 · prototype

```
const INetProfilerProvider * TraceServices::ReadNetProfilerProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987384)

<a id="sym-989034"></a>

## TraceServices::FunctionFlagsToUtf8String

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 16 · prototype

```
FUtf8String TraceServices::FunctionFlagsToUtf8String(uint32 Flags)
```

[Разбор связанной реализации](symbols-0988.md#sym-987464)

<a id="sym-989035"></a>

## TraceServices::ENUM_CLASS_FLAGS

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 27 · prototype

```
TraceServices::ENUM_CLASS_FLAGS(EObjectInfoFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-989036"></a>

## TraceServices::IObjectSnapshot::~IObjectSnapshot

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 67 · prototype

```
TraceServices::IObjectSnapshot::~IObjectSnapshot()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989037"></a>

## TraceServices::IObjectSnapshot::GetId

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 68 · prototype

```
uint32 TraceServices::IObjectSnapshot::GetId() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989038"></a>

## TraceServices::IObjectSnapshot::GetStartTime

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 69 · prototype

```
double TraceServices::IObjectSnapshot::GetStartTime() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989039"></a>

## TraceServices::IObjectSnapshot::GetEndTime

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 70 · prototype

```
double TraceServices::IObjectSnapshot::GetEndTime() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989040"></a>

## TraceServices::IObjectSnapshot::GetObject

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 71 · prototype

```
const FObjectInfo * TraceServices::IObjectSnapshot::GetObject(uint32 Id) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989041"></a>

## TraceServices::IObjectSnapshot::GetObjectArrayNum

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 72 · prototype

```
uint32 TraceServices::IObjectSnapshot::GetObjectArrayNum() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989042"></a>

## TraceServices::IObjectSnapshot::GetObjectCount

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 73 · prototype

```
uint32 TraceServices::IObjectSnapshot::GetObjectCount() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989043"></a>

## TraceServices::IObjectSnapshot::GetNumReferences

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 74 · prototype

```
uint32 TraceServices::IObjectSnapshot::GetNumReferences() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989044"></a>

## TraceServices::IObjectSnapshot::GetTracedObjectArrayNum

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 75 · prototype

```
uint32 TraceServices::IObjectSnapshot::GetTracedObjectArrayNum() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989045"></a>

## TraceServices::IObjectSnapshot::GetTracedObjectArrayNumMinusAvailable

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 76 · prototype

```
uint32 TraceServices::IObjectSnapshot::GetTracedObjectArrayNumMinusAvailable() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989046"></a>

## TraceServices::IObjectSnapshot::GetTracedObjectArrayNumPermanent

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 77 · prototype

```
uint32 TraceServices::IObjectSnapshot::GetTracedObjectArrayNumPermanent() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989047"></a>

## TraceServices::IObjectSnapshot::HasTotalMemorySizes

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 78 · prototype

```
bool TraceServices::IObjectSnapshot::HasTotalMemorySizes() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989048"></a>

## TraceServices::IObjectSnapshot::GetObjectsArray

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 79 · prototype

```
TConstArrayView<FObjectInfo> TraceServices::IObjectSnapshot::GetObjectsArray() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989049"></a>

## TraceServices::IObjectSnapshot::GetReferencesArray

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 80 · prototype

```
TConstArrayView<FObjectReferenceInfo> TraceServices::IObjectSnapshot::GetReferencesArray() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989050"></a>

## TraceServices::IObjectSnapshot::SaveAs

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 81 · prototype

```
void TraceServices::IObjectSnapshot::SaveAs(const TCHAR * CsvFileName) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989051"></a>

## TraceServices::IObjectEditableSnapshot::~IObjectEditableSnapshot

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 87 · prototype

```
TraceServices::IObjectEditableSnapshot::~IObjectEditableSnapshot()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989052"></a>

## TraceServices::IObjectEditableSnapshot::GetEditableObject

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 89 · prototype

```
FObjectInfo * TraceServices::IObjectEditableSnapshot::GetEditableObject(uint32 ObjectId)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989053"></a>

## TraceServices::IObjectEditableSnapshot::EnableTotalMemorySizes

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 90 · prototype

```
void TraceServices::IObjectEditableSnapshot::EnableTotalMemorySizes()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989054"></a>

## TraceServices::IObjectEditableSnapshot::SetTracedObjectArrayNum

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 91 · prototype

```
void TraceServices::IObjectEditableSnapshot::SetTracedObjectArrayNum(uint32 Count)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989055"></a>

## TraceServices::IObjectEditableSnapshot::SetTracedObjectArrayNumMinusAvailable

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 92 · prototype

```
void TraceServices::IObjectEditableSnapshot::SetTracedObjectArrayNumMinusAvailable(uint32 Count)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989056"></a>

## TraceServices::IObjectEditableSnapshot::SetTracedObjectArrayNumPermanent

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 93 · prototype

```
void TraceServices::IObjectEditableSnapshot::SetTracedObjectArrayNumPermanent(uint32 Count)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989057"></a>

## TraceServices::IObjectProvider::~IObjectProvider

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 99 · prototype

```
TraceServices::IObjectProvider::~IObjectProvider()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989058"></a>

## TraceServices::IObjectProvider::BeginRead

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 101 · prototype

```
void TraceServices::IObjectProvider::BeginRead() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989059"></a>

## TraceServices::IObjectProvider::EndRead

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 102 · prototype

```
void TraceServices::IObjectProvider::EndRead() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989060"></a>

## TraceServices::IObjectProvider::ReadAccessCheck

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 103 · prototype

```
void TraceServices::IObjectProvider::ReadAccessCheck() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989061"></a>

## TraceServices::IObjectProvider::EnumerateObjects

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 109 · prototype

```
void TraceServices::IObjectProvider::EnumerateObjects(uint32 SnapshotId,TFunctionRef<bool (const FObjectInfo &)> Callback) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989062"></a>

## TraceServices::IObjectProvider::GetObject

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 115 · prototype

```
const FObjectInfo * TraceServices::IObjectProvider::GetObject(uint32 SnapshotId,uint32 ObjectId) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989063"></a>

## TraceServices::IObjectProvider::FindObject

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 121 · prototype

```
const FObjectInfo * TraceServices::IObjectProvider::FindObject(uint32 SnapshotId,FStringView Name) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989064"></a>

## TraceServices::IObjectProvider::GetCurrentSnapshotObjectCount

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 126 · prototype

```
uint32 TraceServices::IObjectProvider::GetCurrentSnapshotObjectCount() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989065"></a>

## TraceServices::IObjectProvider::GetCurrentSnapshotTotalObjectCount

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 131 · prototype

```
uint32 TraceServices::IObjectProvider::GetCurrentSnapshotTotalObjectCount() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989066"></a>

## TraceServices::IObjectProvider::GetNumSnapshots

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 136 · prototype

```
uint32 TraceServices::IObjectProvider::GetNumSnapshots() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989067"></a>

## TraceServices::IObjectProvider::EnumerateSnapshots

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 142 · prototype

```
void TraceServices::IObjectProvider::EnumerateSnapshots(TFunctionRef<bool (const IObjectSnapshot &)> Callback) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989068"></a>

## TraceServices::IObjectProvider::GetSnapshot

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 148 · prototype

```
const IObjectSnapshot * TraceServices::IObjectProvider::GetSnapshot(uint32 SnapshotId) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989069"></a>

## TraceServices::IObjectProvider::IsCurrentSnapshotValid

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 153 · prototype

```
bool TraceServices::IObjectProvider::IsCurrentSnapshotValid() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989070"></a>

## TraceServices::IObjectProvider::GetLowerBoundSnapshot

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 159 · prototype

```
const IObjectSnapshot * TraceServices::IObjectProvider::GetLowerBoundSnapshot(double Time) const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989071"></a>

## TraceServices::IEditableObjectProvider::~IEditableObjectProvider

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 165 · prototype

```
TraceServices::IEditableObjectProvider::~IEditableObjectProvider()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989072"></a>

## TraceServices::IEditableObjectProvider::GetCurrentSnapshot

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 171 · prototype

```
IObjectEditableSnapshot * TraceServices::IEditableObjectProvider::GetCurrentSnapshot()
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989073"></a>

## TraceServices::IEditableObjectProvider::BeginSnapshot

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 177 · prototype

```
IObjectEditableSnapshot * TraceServices::IEditableObjectProvider::BeginSnapshot(double Time)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989074"></a>

## TraceServices::IEditableObjectProvider::EndSnapshot

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 183 · prototype

```
IObjectEditableSnapshot * TraceServices::IEditableObjectProvider::EndSnapshot(double Time)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989075"></a>

## TraceServices::IEditableObjectProvider::AddObject

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 190 · prototype

```
FObjectInfo * TraceServices::IEditableObjectProvider::AddObject(uint32 ObjectId,uint32 ClassId,uint32 OuterId,uint32 Flags,const TCHAR * PersistentName)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989076"></a>

## TraceServices::IEditableObjectProvider::GetEditableObject

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 197 · prototype

```
FObjectInfo * TraceServices::IEditableObjectProvider::GetEditableObject(uint32 Id)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989077"></a>

## TraceServices::IEditableObjectProvider::AddObjectReference

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 204 · prototype

```
FObjectReferenceInfo * TraceServices::IEditableObjectProvider::AddObjectReference(uint32 ReferencerId,uint32 ObjectId)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989078"></a>

## TraceServices::IEditableObjectProvider::GetReadProvider

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 210 · function

```
const IObjectProvider * TraceServices::IEditableObjectProvider::GetReadProvider() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 210–210

```
210 Возвращает nullptr
```

<a id="sym-989079"></a>

## TraceServices::GetObjectProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 213 · prototype

```
FName TraceServices::GetObjectProviderName()
```

[Разбор связанной реализации](symbols-0989.md#sym-988235)

<a id="sym-989080"></a>

## TraceServices::ReadObjectProvider

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 214 · prototype

```
const IObjectProvider * TraceServices::ReadObjectProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988236)

<a id="sym-989081"></a>

## TraceServices::EditObjectProvider

Source/Developer/TraceServices/Public/TraceServices/Model/ObjectProvider.h, строка 215 · prototype

```
IEditableObjectProvider * TraceServices::EditObjectProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988237)

<a id="sym-989082"></a>

## TraceServices::FRegionLane::FRegionLane

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 55 · function

```
TraceServices::FRegionLane::FRegionLane(ILinearAllocator & InAllocator)
```

AST · строки 55–55

```
55 Инициализирует — : Regions(InAllocator, 512)
55 Пустое тело функции.
```

<a id="sym-989083"></a>

## TraceServices::FRegionLane::Num

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 57 · function

```
int32 TraceServices::FRegionLane::Num() const
```

AST · строки 57–57

```
57 Возвращает static_cast<int32>(Regions.Num())
```

<a id="sym-989084"></a>

## TraceServices::FRegionLane::EnumerateRegions

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 64 · prototype

```
UE_API bool TraceServices::FRegionLane::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987604)

Комментарий исходника

```
Call Callback for every region overlapping the interval defined by IntervalStart and IntervalEnd
@param Callback a callback called for each region. Return false to abort iteration.
@returns true if the enumeration finished, false if it was aborted by the callback returning false
```

<a id="sym-989085"></a>

## TraceServices::FRegionLane::EnumerateRegionsBackwards

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 71 · prototype

```
UE_API bool TraceServices::FRegionLane::EnumerateRegionsBackwards(double IntervalEnd,double IntervalStart,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987607)

Комментарий исходника

```
Call Callback for every region overlapping the interval defined by IntervalEnd and IntervalStart
@param Callback a callback called for each region. Return false to abort iteration.
@returns true if the enumeration finished, false if it was aborted by the callback returning false
```

<a id="sym-989086"></a>

## TraceServices::FLaneEnumeration::operator <

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 83 · function

```
bool TraceServices::FLaneEnumeration::operator <(const FLaneEnumeration & rhs) const
```

AST · строки 83–86

```
85 Возвращает Lane.Regions[IntervalStart].BeginTime < rhs.Lane.Regions[rhs.IntervalStart].BeginTime
```

<a id="sym-989087"></a>

## TraceServices::FLaneEnumeration::operator >

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 88 · function

```
bool TraceServices::FLaneEnumeration::operator >(const FLaneEnumeration & rhs) const
```

AST · строки 88–91

```
90 Возвращает Lane.Regions[IntervalStart].BeginTime > rhs.Lane.Regions[rhs.IntervalStart].BeginTime
```

<a id="sym-989088"></a>

## TraceServices::IRegionTimeline::GetCategoryName

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 103 · prototype

```
const TCHAR * TraceServices::IRegionTimeline::GetCategoryName() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989089"></a>

## TraceServices::IRegionTimeline::GetCategory

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 108 · prototype

```
const FRegionCategory * TraceServices::IRegionTimeline::GetCategory() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989090"></a>

## TraceServices::IRegionTimeline::GetLaneCount

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 113 · prototype

```
int32 TraceServices::IRegionTimeline::GetLaneCount() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989091"></a>

## TraceServices::IRegionTimeline::GetLane

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 120 · prototype

```
const FRegionLane * TraceServices::IRegionTimeline::GetLane(int32 Index) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989092"></a>

## TraceServices::IRegionTimeline::EnumerateRegions

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 128 · prototype

```
bool TraceServices::IRegionTimeline::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989093"></a>

## TraceServices::IRegionTimeline::EnumerateRegionsBackwards

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 136 · prototype

```
bool TraceServices::IRegionTimeline::EnumerateRegionsBackwards(double IntervalEnd,double IntervalStart,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989094"></a>

## TraceServices::IRegionTimeline::EnumerateLanes

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 140 · prototype

```
void TraceServices::IRegionTimeline::EnumerateLanes(TFunctionRef<void (const FRegionLane &,const int32)> Callback) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989095"></a>

## TraceServices::IRegionProvider::~IRegionProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 147 · prototype

```
TraceServices::IRegionProvider::~IRegionProvider()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989096"></a>

## TraceServices::IRegionProvider::EnumerateCategories

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 154 · prototype

```
bool TraceServices::IRegionProvider::EnumerateCategories(TFunctionRef<bool (const FRegionCategory &)> Callback) const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989097"></a>

## TraceServices::IRegionProvider::EnumerateTimers

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 161 · prototype

```
bool TraceServices::IRegionProvider::EnumerateTimers(TFunctionRef<bool (const FRegionTimer &)> Callback) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989098"></a>

## TraceServices::IRegionProvider::EnumerateTimelinesByCategory

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 167 · prototype

```
void TraceServices::IRegionProvider::EnumerateTimelinesByCategory(TFunctionRef<void (const IRegionTimeline &,const TCHAR *)> Callback) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989099"></a>

## TraceServices::IRegionProvider::GetDefaultTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 172 · prototype

```
const IRegionTimeline & TraceServices::IRegionProvider::GetDefaultTimeline() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989100"></a>

## TraceServices::IRegionProvider::GetTimelineForCategory

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 177 · prototype

```
const IRegionTimeline * TraceServices::IRegionProvider::GetTimelineForCategory(const TCHAR * Category) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989101"></a>

## TraceServices::IRegionProvider::GetUncategorizedRegionCategoryName

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 182 · prototype

```
const TCHAR * TraceServices::IRegionProvider::GetUncategorizedRegionCategoryName() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989102"></a>

## TraceServices::IRegionProvider::GetRegionCount

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 187 · prototype

```
uint64 TraceServices::IRegionProvider::GetRegionCount() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989103"></a>

## TraceServices::IRegionProvider::GetLaneCount

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 193 · prototype

```
int32 TraceServices::IRegionProvider::GetLaneCount() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989104"></a>

## TraceServices::IRegionProvider::GetLane

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 201 · prototype

```
const FRegionLane * TraceServices::IRegionProvider::GetLane(int32 Index) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989105"></a>

## TraceServices::IRegionProvider::EnumerateRegions

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 210 · prototype

```
bool TraceServices::IRegionProvider::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989106"></a>

## TraceServices::IRegionProvider::EnumerateLanes

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 216 · prototype

```
void TraceServices::IRegionProvider::EnumerateLanes(TFunctionRef<void (const FRegionLane &,const int32)> Callback) const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989107"></a>

## TraceServices::IRegionProvider::GetUpdateCounter

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 222 · prototype

```
uint64 TraceServices::IRegionProvider::GetUpdateCounter() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989108"></a>

## TraceServices::IEditableRegionProvider::~IEditableRegionProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 232 · prototype

```
TraceServices::IEditableRegionProvider::~IEditableRegionProvider()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989109"></a>

## TraceServices::IEditableRegionProvider::RegisterRegionCategory

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 234 · prototype

```
const FRegionCategory * TraceServices::IEditableRegionProvider::RegisterRegionCategory(const TCHAR * Name)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989110"></a>

## TraceServices::IEditableRegionProvider::RegisterRegionTimer

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 235 · prototype

```
const FRegionTimer * TraceServices::IEditableRegionProvider::RegisterRegionTimer(const TCHAR * Name,const FRegionCategory * Category=nullptr)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989111"></a>

## TraceServices::IEditableRegionProvider::AppendRegionBegin

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 245 · prototype

```
void TraceServices::IEditableRegionProvider::AppendRegionBegin(const TCHAR * Name,double Time,const TCHAR * Category=nullptr)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989112"></a>

## TraceServices::IEditableRegionProvider::AppendRegionBeginWithId

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 256 · prototype

```
void TraceServices::IEditableRegionProvider::AppendRegionBeginWithId(const TCHAR * Name,uint64 Id,double Time,const TCHAR * Category=nullptr)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989113"></a>

## TraceServices::IEditableRegionProvider::AppendRegionEnd

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 265 · prototype

```
void TraceServices::IEditableRegionProvider::AppendRegionEnd(const TCHAR * Name,double Time)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989114"></a>

## TraceServices::IEditableRegionProvider::AppendRegionEndWithId

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 273 · prototype

```
void TraceServices::IEditableRegionProvider::AppendRegionEndWithId(const uint64 Id,double Time)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989115"></a>

## TraceServices::IEditableRegionProvider::OnAnalysisSessionEnded

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 279 · prototype

```
void TraceServices::IEditableRegionProvider::OnAnalysisSessionEnded()
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989116"></a>

## TraceServices::GetRegionProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 284 · prototype

```
UE_API FName TraceServices::GetRegionProviderName()
```

[Разбор связанной реализации](symbols-0988.md#sym-987610)

<a id="sym-989117"></a>

## TraceServices::ReadRegionProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 285 · prototype

```
UE_API const IRegionProvider & TraceServices::ReadRegionProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987611)

<a id="sym-989118"></a>

## TraceServices::EditRegionProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Regions.h, строка 286 · prototype

```
UE_API IEditableRegionProvider & TraceServices::EditRegionProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987612)

<a id="sym-989119"></a>

## TraceServices::IScreenshotProvider::~IScreenshotProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Screenshot.h, строка 31 · prototype

```
TraceServices::IScreenshotProvider::~IScreenshotProvider()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989120"></a>

## TraceServices::IScreenshotProvider::GetScreenshot

Source/Developer/TraceServices/Public/TraceServices/Model/Screenshot.h, строка 33 · prototype

```
const TSharedPtr<const FScreenshot> TraceServices::IScreenshotProvider::GetScreenshot(uint32 Id) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989121"></a>

## TraceServices::GetScreenshotProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Screenshot.h, строка 36 · prototype

```
FName TraceServices::GetScreenshotProviderName()
```

[Разбор связанной реализации](symbols-0988.md#sym-987702)

<a id="sym-989122"></a>

## TraceServices::ReadScreenshotProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Screenshot.h, строка 37 · prototype

```
const IScreenshotProvider & TraceServices::ReadScreenshotProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987703)

<a id="sym-989123"></a>

## TraceServices::IStackSamplesProvider::~IStackSamplesProvider

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 39 · prototype

```
TraceServices::IStackSamplesProvider::~IStackSamplesProvider()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989124"></a>

## TraceServices::IStackSamplesProvider::GetStackFrameCount

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 41 · prototype

```
uint32 TraceServices::IStackSamplesProvider::GetStackFrameCount() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989125"></a>

## TraceServices::IStackSamplesProvider::EnumerateStackFrames

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 42 · prototype

```
void TraceServices::IStackSamplesProvider::EnumerateStackFrames(TFunctionRef<void (const FStackSampleFrame & Frame)> Callback) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989126"></a>

## TraceServices::IStackSamplesProvider::GetThreadCount

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 44 · prototype

```
uint32 TraceServices::IStackSamplesProvider::GetThreadCount() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989127"></a>

## TraceServices::IStackSamplesProvider::EnumerateThreads

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 45 · prototype

```
void TraceServices::IStackSamplesProvider::EnumerateThreads(TFunctionRef<void (const FStackSampleThread & Thread)> Callback) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989128"></a>

## TraceServices::IStackSamplesProvider::GetTimelineCount

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 47 · prototype

```
uint32 TraceServices::IStackSamplesProvider::GetTimelineCount() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989129"></a>

## TraceServices::IStackSamplesProvider::EnumerateTimelines

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 48 · prototype

```
void TraceServices::IStackSamplesProvider::EnumerateTimelines(TFunctionRef<void (const FStackSampleTimeline & Timeline,const FStackSampleThread & Thread)> Callback) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989130"></a>

## TraceServices::IStackSamplesProvider::GetTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 49 · prototype

```
const FStackSampleTimeline * TraceServices::IStackSamplesProvider::GetTimeline(uint32 SystemThreadId) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989131"></a>

## TraceServices::GetStackSamplesProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 52 · prototype

```
FName TraceServices::GetStackSamplesProviderName()
```

[Разбор связанной реализации](symbols-0988.md#sym-987727)

<a id="sym-989132"></a>

## TraceServices::ReadStackSamplesProvider

Source/Developer/TraceServices/Public/TraceServices/Model/StackSamples.h, строка 53 · prototype

```
const IStackSamplesProvider * TraceServices::ReadStackSamplesProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987728)

<a id="sym-989133"></a>

## TraceServices::FStringDefinition::ToString

Source/Developer/TraceServices/Public/TraceServices/Model/Strings.h, строка 16 · function

```
FString TraceServices::FStringDefinition::ToString(const void * Data)
```

AST · строки 16–20

```
18 Объявляет — const FStringDefinition* Def = (const FStringDefinition*) Data;
19 Возвращает FString(Def->Display)
```

<a id="sym-989134"></a>

## TraceServices::ITableImportData::GetTable

Source/Developer/TraceServices/Public/TraceServices/Model/TableImport.h, строка 17 · prototype

```
TSharedPtr<ITable<FImportTableRow>> TraceServices::ITableImportData::GetTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-989135"></a>

## TraceServices::FTableImportService::ImportTable

Source/Developer/TraceServices/Public/TraceServices/Model/TableImport.h, строка 39 · prototype

```
void TraceServices::FTableImportService::ImportTable(const FString & InPath,FName TableId,TableImportCallback InCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-989136"></a>

## TraceServices::FTableMergeService::MergeTables

Source/Developer/TraceServices/Public/TraceServices/Model/TableMerge.h, строка 30 · prototype

```
void TraceServices::FTableMergeService::MergeTables(const TSharedPtr<IUntypedTable> & TableA,const TSharedPtr<IUntypedTable> & TableB,TableDiffCallback InCallback)
```

[Разбор связанной реализации](symbols-0988.md#sym-987858)

<a id="sym-989137"></a>

## TraceServices::FTaskInfo::FTaskInfo

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 19 · prototype

```
TraceServices::FTaskInfo::FTaskInfo()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989138"></a>

## TraceServices::FTaskInfo::FRelationInfo::FRelationInfo

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 60 · function

```
TraceServices::FTaskInfo::FRelationInfo::FRelationInfo(TaskTrace::FId InRelativeId,double InTimestamp,uint32 InThreadId)
```

AST · строки 60–65

```
61 Инициализирует — : RelativeId(InRelativeId) , Timestamp(InTimestamp) , ThreadId(InThreadId)
64 Пустое тело функции.
```

<a id="sym-989139"></a>

## TraceServices::ITasksProvider::~ITasksProvider

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 114 · prototype

```
TraceServices::ITasksProvider::~ITasksProvider()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989140"></a>

## TraceServices::ITasksProvider::TryGetTask

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 117 · prototype

```
const FTaskInfo * TraceServices::ITasksProvider::TryGetTask(uint32 ThreadId,double Timestamp) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989141"></a>

## TraceServices::ITasksProvider::TryGetTask

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 119 · prototype

```
const FTaskInfo * TraceServices::ITasksProvider::TryGetTask(TaskTrace::FId TaskId) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989142"></a>

## TraceServices::ITasksProvider::TryGetWaiting

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 122 · prototype

```
const FWaitingForTasks * TraceServices::ITasksProvider::TryGetWaiting(const TCHAR * TimerName,uint32 ThreadId,double Timestamp) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989143"></a>

## TraceServices::ITasksProvider::TryGetParallelForTasks

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 125 · prototype

```
TArray<TaskTrace::FId> TraceServices::ITasksProvider::TryGetParallelForTasks(const TCHAR * TimerName,uint32 ThreadId,double StartTime,double EndTime) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989144"></a>

## TraceServices::ITasksProvider::GetNumTasks

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 128 · prototype

```
int64 TraceServices::ITasksProvider::GetNumTasks() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989145"></a>

## TraceServices::ITasksProvider::EnumerateTasks

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 131 · prototype

```
void TraceServices::ITasksProvider::EnumerateTasks(double StartTime,double EndTime,ETaskEnumerationOption EnumerationOption,TaskCallback Callback) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989146"></a>

## TraceServices::GetTaskProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 134 · prototype

```
FName TraceServices::GetTaskProviderName()
```

[Разбор связанной реализации](symbols-0989.md#sym-988250)

<a id="sym-989147"></a>

## TraceServices::ReadTasksProvider

Source/Developer/TraceServices/Public/TraceServices/Model/TasksProfiler.h, строка 135 · prototype

```
const ITasksProvider * TraceServices::ReadTasksProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988251)

<a id="sym-989148"></a>

## TraceServices::IThreadProvider::~IThreadProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 25 · prototype

```
TraceServices::IThreadProvider::~IThreadProvider()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989149"></a>

## TraceServices::IThreadProvider::GetModCount

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 26 · prototype

```
uint64 TraceServices::IThreadProvider::GetModCount() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989150"></a>

## TraceServices::IThreadProvider::EnumerateThreads

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 27 · prototype

```
void TraceServices::IThreadProvider::EnumerateThreads(TFunctionRef<void (const FThreadInfo &)> Callback) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989151"></a>

## TraceServices::IThreadProvider::GetThreadName

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 28 · prototype

```
const TCHAR * TraceServices::IThreadProvider::GetThreadName(uint32 ThreadId) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989152"></a>

## TraceServices::IEditableThreadProvider::~IEditableThreadProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 38 · prototype

```
TraceServices::IEditableThreadProvider::~IEditableThreadProvider()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989153"></a>

## TraceServices::IEditableThreadProvider::AddThread

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 47 · prototype

```
void TraceServices::IEditableThreadProvider::AddThread(uint32 Id,const TCHAR * Name,EThreadPriority Priority)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989154"></a>

## TraceServices::IEditableThreadProvider::GetReadProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 53 · function

```
const IThreadProvider * TraceServices::IEditableThreadProvider::GetReadProvider() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–53

```
53 Возвращает nullptr
```

<a id="sym-989155"></a>

## TraceServices::GetThreadProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 56 · prototype

```
FName TraceServices::GetThreadProviderName()
```

[Разбор связанной реализации](symbols-0989.md#sym-988006)

<a id="sym-989156"></a>

## TraceServices::ReadThreadProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 57 · prototype

```
const IThreadProvider & TraceServices::ReadThreadProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988007)

<a id="sym-989157"></a>

## TraceServices::EditThreadProvider

Source/Developer/TraceServices/Public/TraceServices/Model/Threads.h, строка 58 · prototype

```
IEditableThreadProvider & TraceServices::EditThreadProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988008)

<a id="sym-989158"></a>

## TraceServices::FTimingProfilerTimer::HasValidMetadataSpecId

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 74 · function

```
bool TraceServices::FTimingProfilerTimer::HasValidMetadataSpecId() const
```

Результат определяет оператор != для левого операнда MetadataSpecId и правого операнда FMetadataSpec::InvalidMetadataSpecId.

AST · строки 74–77

```
76 Возвращает MetadataSpecId != FMetadataSpec::InvalidMetadataSpecId
```

<a id="sym-989159"></a>

## TraceServices::ITimingProfilerButterfly::~ITimingProfilerButterfly

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 192 · prototype

```
TraceServices::ITimingProfilerButterfly::~ITimingProfilerButterfly()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989160"></a>

## TraceServices::ITimingProfilerButterfly::GenerateCallersTree

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 193 · prototype

```
const FTimingProfilerButterflyNode & TraceServices::ITimingProfilerButterfly::GenerateCallersTree(uint32 TimerId)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989161"></a>

## TraceServices::ITimingProfilerButterfly::GenerateCalleesTree

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 194 · prototype

```
const FTimingProfilerButterflyNode & TraceServices::ITimingProfilerButterfly::GenerateCalleesTree(uint32 TimerId)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989162"></a>

## TraceServices::ITimingProfilerTimerReader::GetTimerCount

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 204 · prototype

```
uint32 TraceServices::ITimingProfilerTimerReader::GetTimerCount() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989163"></a>

## TraceServices::ITimingProfilerTimerReader::GetTimer

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 212 · prototype

```
const FTimingProfilerTimer * TraceServices::ITimingProfilerTimerReader::GetTimer(uint32 TimerId) const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989164"></a>

## TraceServices::ITimingProfilerTimerReader::GetOriginalTimerIdFromMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 214 · function

```
uint32 TraceServices::ITimingProfilerTimerReader::GetOriginalTimerIdFromMetadata(uint32 MetadataTimerId) const
```

AST · строки 214–214

```
214 Возвращает MetadataTimerId
```

<a id="sym-989165"></a>

## TraceServices::ITimingProfilerTimerReader::GetMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 216 · function

```
TArrayView<const uint8> TraceServices::ITimingProfilerTimerReader::GetMetadata(uint32 MetadataTimerId) const
```

AST · строки 216–216

```
216 Возвращает TArrayView<const uint8>()
```

<a id="sym-989166"></a>

## TraceServices::FGpuQueueInfo::GetDisplayName

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 254 · function

```
FString TraceServices::FGpuQueueInfo::GetDisplayName() const
```

AST · строки 254–257

```
256 Возвращает FString::Printf(TEXT("GPU%u-%s%u"), GPU, Name, Index)
```

<a id="sym-989167"></a>

## TraceServices::ITimingProfilerProvider::~ITimingProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 276 · prototype

```
TraceServices::ITimingProfilerProvider::~ITimingProfilerProvider()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989168"></a>

## TraceServices::ITimingProfilerProvider::ReadTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 281 · prototype

```
bool TraceServices::ITimingProfilerProvider::ReadTimeline(uint32 Index,TFunctionRef<void (const Timeline &)> Callback) const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989169"></a>

## TraceServices::ITimingProfilerProvider::GetTimelineCount

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 282 · prototype

```
uint32 TraceServices::ITimingProfilerProvider::GetTimelineCount() const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989170"></a>

## TraceServices::ITimingProfilerProvider::EnumerateTimelines

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 283 · prototype

```
void TraceServices::ITimingProfilerProvider::EnumerateTimelines(TFunctionRef<void (const Timeline &)> Callback) const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989171"></a>

## TraceServices::ITimingProfilerProvider::ReadTimers

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 289 · function

```
void TraceServices::ITimingProfilerProvider::ReadTimers(TFunctionRef<void (const ITimingProfilerTimerReader &)> Callback) const
```

AST · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-989172"></a>

## TraceServices::ITimingProfilerProvider::GetTimerReader

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 297 · function

```
const ITimingProfilerTimerReader & TraceServices::ITimingProfilerProvider::GetTimerReader() const
```

Границы Ctags · строки 297–308

```
301 Вызывает ensure(!"Please override GetTimerReader()!")
302 Объявляет — const ITimingProfilerTimerReader* TimerReader = nullptr;
303 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ReadTimers([&TimerReader](const TraceServices::ITimingProfilerTimerReader& Out) { TimerReader = &Out; });
305 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS check(TimerReader != nullptr);
307 Возвращает *TimerReader
```

<a id="sym-989173"></a>

## TraceServices::ITimingProfilerProvider::GetTimerReader::__anonb75ab62d0302

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 304 · function

```
TraceServices::ITimingProfilerProvider::GetTimerReader::__anonb75ab62d0302(const TraceServices::ITimingProfilerTimerReader& Out)
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [&TimerReader]
304 Записывает в TimerReader значение &Out
```

<a id="sym-989174"></a>

## TraceServices::ITimingProfilerProvider::GetOriginalTimerIdFromMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 313 · function

```
uint32 TraceServices::ITimingProfilerProvider::GetOriginalTimerIdFromMetadata(uint32 MetadataTimerId) const
```

AST · строки 313–313

```
313 Возвращает MetadataTimerId
```

<a id="sym-989175"></a>

## TraceServices::ITimingProfilerProvider::GetMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 314 · function

```
TArrayView<const uint8> TraceServices::ITimingProfilerProvider::GetMetadata(uint32 MetadataTimerId) const
```

AST · строки 314–314

```
314 Возвращает TArrayView<const uint8>()
```

<a id="sym-989176"></a>

## TraceServices::ITimingProfilerProvider::GetMetadataSpec

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 322 · function

```
const FMetadataSpec * TraceServices::ITimingProfilerProvider::GetMetadataSpec(uint32 MetadataSpecId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 322–322

```
322 Возвращает nullptr
```

<a id="sym-989177"></a>

## TraceServices::ITimingProfilerProvider::MakeTimerDisplayName

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 330 · function

```
void TraceServices::ITimingProfilerProvider::MakeTimerDisplayName(const FTimingProfilerTimer & InTimer,TStringBuilder<1024> & InOutDisplayName) const
```

AST · строки 330–330

```
330 Пустое тело функции.
```

<a id="sym-989178"></a>

## TraceServices::ITimingProfilerProvider::HasGpuTiming

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 335 · function

```
bool TraceServices::ITimingProfilerProvider::HasGpuTiming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 335–335

```
335 Возвращает false
```

<a id="sym-989179"></a>

## TraceServices::ITimingProfilerProvider::GetGpuTimelineIndex

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 338 · function

```
bool TraceServices::ITimingProfilerProvider::GetGpuTimelineIndex(uint32 & OutTimelineIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 338–338

```
338 Возвращает false
```

<a id="sym-989180"></a>

## TraceServices::ITimingProfilerProvider::GetGpu2TimelineIndex

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 340 · function

```
bool TraceServices::ITimingProfilerProvider::GetGpu2TimelineIndex(uint32 & OutTimelineIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 340–340

```
340 Возвращает false
```

<a id="sym-989181"></a>

## TraceServices::ITimingProfilerProvider::EnumerateGpuQueues

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 342 · function

```
void TraceServices::ITimingProfilerProvider::EnumerateGpuQueues(TFunctionRef<void (const FGpuQueueInfo &)> Callback) const
```

AST · строки 342–342

```
342 Пустое тело функции.
```

<a id="sym-989182"></a>

## TraceServices::ITimingProfilerProvider::GetGpuQueueTimelineIndex

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 343 · function

```
bool TraceServices::ITimingProfilerProvider::GetGpuQueueTimelineIndex(uint32 QueueId,uint32 & OutTimelineIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 343–343

```
343 Возвращает false
```

<a id="sym-989183"></a>

## TraceServices::ITimingProfilerProvider::EnumerateGpuSignalFences

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 345 · function

```
void TraceServices::ITimingProfilerProvider::EnumerateGpuSignalFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuSignalFencesCallback Callback) const
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-989184"></a>

## TraceServices::ITimingProfilerProvider::EnumerateGpuWaitFences

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 346 · function

```
void TraceServices::ITimingProfilerProvider::EnumerateGpuWaitFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuWaitFencesCallback Callback) const
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-989185"></a>

## TraceServices::ITimingProfilerProvider::EnumerateGpuFences

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 347 · function

```
void TraceServices::ITimingProfilerProvider::EnumerateGpuFences(uint32 QueueId,double StartTime,double EndTime,EnumerateGpuFencesCallback Callback) const
```

AST · строки 347–347

```
347 Пустое тело функции.
```

<a id="sym-989186"></a>

## TraceServices::ITimingProfilerProvider::EnumerateResolvedGpuFences

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 348 · function

```
void TraceServices::ITimingProfilerProvider::EnumerateResolvedGpuFences(uint32 QueueId,double StartTime,double EndTime,EnumerateResolvedGpuFencesCallback Callback) const
```

AST · строки 348–348

```
348 Пустое тело функции.
```

<a id="sym-989187"></a>

## TraceServices::ITimingProfilerProvider::HasVerseTiming

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 353 · function

```
bool TraceServices::ITimingProfilerProvider::HasVerseTiming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 353–353

```
353 Возвращает false
```

<a id="sym-989188"></a>

## TraceServices::ITimingProfilerProvider::GetVerseTimelineIndex

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 355 · function

```
bool TraceServices::ITimingProfilerProvider::GetVerseTimelineIndex(uint32 & OutTimelineIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 355–355

```
355 Возвращает false
```

<a id="sym-989189"></a>

## TraceServices::ITimingProfilerProvider::HasCpuTiming

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 360 · function

```
bool TraceServices::ITimingProfilerProvider::HasCpuTiming() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 360–360

```
360 Возвращает true
```

<a id="sym-989190"></a>

## TraceServices::ITimingProfilerProvider::GetCpuThreadTimelineIndex

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 362 · prototype

```
bool TraceServices::ITimingProfilerProvider::GetCpuThreadTimelineIndex(uint32 ThreadId,uint32 & OutTimelineIndex) const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989191"></a>

## TraceServices::ITimingProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 372 · function

```
ITable<FTimingProfilerAggregatedStats> * TraceServices::ITimingProfilerProvider::CreateAggregation(const FCreateAggregationParams & Params) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 372–372

```
372 Возвращает nullptr
```

<a id="sym-989192"></a>

## TraceServices::ITimingProfilerProvider::CreateButterfly

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 379 · function

```
ITimingProfilerButterfly * TraceServices::ITimingProfilerProvider::CreateButterfly(const FCreateButterflyParams & Params) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 379–379

```
379 Возвращает nullptr
```

<a id="sym-989193"></a>

## TraceServices::ITimingProfilerProvider::CreateButterfly

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 382 · function

```
ITimingProfilerButterfly * TraceServices::ITimingProfilerProvider::CreateButterfly(double IntervalStart,double IntervalEnd,TFunctionRef<bool (uint32)> CpuThreadFilter,bool bIncludeGpu) const
```

AST · строки 382–391

```
384 Объявляет — FCreateButterflyParams Params;
385 Записывает в Params.IntervalStart значение IntervalStart
386 Записывает в Params.IntervalEnd значение IntervalEnd
387 Записывает в Params.bIncludeOldGpu1 значение bIncludeGpu
388 Записывает в Params.bIncludeOldGpu2 значение bIncludeGpu
389 Записывает в Params.CpuThreadFilter значение [CpuThreadFilter](uint32 QueueId) { return CpuThreadFilter(QueueId); }
390 Возвращает CreateButterfly(Params)
```

<a id="sym-989194"></a>

## TraceServices::ITimingProfilerProvider::CreateButterfly::__anonb75ab62d0402

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 389 · function

```
TraceServices::ITimingProfilerProvider::CreateButterfly::__anonb75ab62d0402(uint32 QueueId)
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [CpuThreadFilter]
389 Возвращает CpuThreadFilter(QueueId)
```

<a id="sym-989195"></a>

## TraceServices::ITimingProfilerProvider::GetRatioOfThreadsToUse

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 400 · function

```
double TraceServices::ITimingProfilerProvider::GetRatioOfThreadsToUse() const
```

AST · строки 400–400

```
400 Возвращает 0.75
```

<a id="sym-989196"></a>

## TraceServices::IEditableTimingProfilerProvider::~IEditableTimingProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 407 · prototype

```
TraceServices::IEditableTimingProfilerProvider::~IEditableTimingProfilerProvider()
```

Явное объявление · строки 407–407

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989197"></a>

## TraceServices::IEditableTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 418 · function

```
uint32 TraceServices::IEditableTimingProfilerProvider::AddTimer(ETimingProfilerTimerType Type)
```

AST · строки 418–418

```
418 Возвращает 0
```

<a id="sym-989198"></a>

## TraceServices::IEditableTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 427 · function

```
uint32 TraceServices::IEditableTimingProfilerProvider::AddTimer(ETimingProfilerTimerType Type,FStringView Name)
```

AST · строки 427–435

```
429 Объявляет — const uint32 TimerId = AddTimer(Type);
430 Если (TimerId != 0)
432   Вызывает SetTimerName(TimerId, Name)
434 Возвращает TimerId
```

<a id="sym-989199"></a>

## TraceServices::IEditableTimingProfilerProvider::AddTimer

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 446 · function

```
uint32 TraceServices::IEditableTimingProfilerProvider::AddTimer(ETimingProfilerTimerType Type,FStringView Name,const TCHAR * File,uint32 Line)
```

AST · строки 446–454

```
448 Объявляет — const uint32 TimerId = AddTimer(Type);
449 Если (TimerId != 0)
451   Вызывает SetTimerNameAndLocation(TimerId, Name, File, Line)
453 Возвращает TimerId
```

<a id="sym-989200"></a>

## TraceServices::IEditableTimingProfilerProvider::SetTimerName

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 462 · prototype

```
void TraceServices::IEditableTimingProfilerProvider::SetTimerName(uint32 TimerId,FStringView Name)
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989201"></a>

## TraceServices::IEditableTimingProfilerProvider::SetTimerNameAndLocation

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 472 · function

```
void TraceServices::IEditableTimingProfilerProvider::SetTimerNameAndLocation(uint32 TimerId,FStringView Name,const TCHAR * File,uint32 Line)
```

AST · строки 472–476

```
474 Вызывает SetTimerName(TimerId, Name)
475 Вызывает SetTimerLocation(TimerId, File, Line)
```

<a id="sym-989202"></a>

## TraceServices::IEditableTimingProfilerProvider::SetTimerLocation

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 485 · function

```
void TraceServices::IEditableTimingProfilerProvider::SetTimerLocation(uint32 TimerId,const TCHAR * File,uint32 Line)
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-989203"></a>

## TraceServices::IEditableTimingProfilerProvider::SetMetadataSpec

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 496 · function

```
void TraceServices::IEditableTimingProfilerProvider::SetMetadataSpec(uint32 TimerId,uint32 MetadataSpecId)
```

AST · строки 496–496

```
496 Пустое тело функции.
```

<a id="sym-989204"></a>

## TraceServices::IEditableTimingProfilerProvider::AddMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 506 · prototype

```
uint32 TraceServices::IEditableTimingProfilerProvider::AddMetadata(uint32 OriginalTimerId,TArray<uint8> && Metadata)
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989205"></a>

## TraceServices::IEditableTimingProfilerProvider::SetMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 517 · function

```
void TraceServices::IEditableTimingProfilerProvider::SetMetadata(uint32 MetadataTimerId,TArray<uint8> && Metadata)
```

AST · строки 517–517

```
517 Пустое тело функции.
```

<a id="sym-989206"></a>

## TraceServices::IEditableTimingProfilerProvider::SetMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 529 · function

```
void TraceServices::IEditableTimingProfilerProvider::SetMetadata(uint32 MetadataTimerId,TArray<uint8> && Metadata,uint32 NewTimerId)
```

AST · строки 529–529

```
529 Пустое тело функции.
```

<a id="sym-989207"></a>

## TraceServices::IEditableTimingProfilerProvider::GetEditableMetadata

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 538 · prototype

```
TArrayView<uint8> TraceServices::IEditableTimingProfilerProvider::GetEditableMetadata(uint32 MetadataTimerId)
```

Явное объявление · строки 538–538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989208"></a>

## TraceServices::IEditableTimingProfilerProvider::AddMetadataSpec

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 547 · function

```
uint32 TraceServices::IEditableTimingProfilerProvider::AddMetadataSpec(FMetadataSpec && Metadata)
```

AST · строки 547–547

```
547 Возвращает 0
```

<a id="sym-989209"></a>

## TraceServices::IEditableTimingProfilerProvider::AddGpuTimer

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 561 · function

```
uint32 TraceServices::IEditableTimingProfilerProvider::AddGpuTimer(FStringView Name)
```

Возвращает результат AddTimer с аргументами ETimingProfilerTimerType::GpuScope, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает AddTimer(ETimingProfilerTimerType::GpuScope, Name)
```

<a id="sym-989210"></a>

## TraceServices::IEditableTimingProfilerProvider::AddGpuQueue

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 571 · function

```
void TraceServices::IEditableTimingProfilerProvider::AddGpuQueue(uint32 QueueId,uint8 GPU,uint8 Index,uint8 Type,const TCHAR * Name)
```

AST · строки 571–571

```
571 Пустое тело функции.
```

<a id="sym-989211"></a>

## TraceServices::IEditableTimingProfilerProvider::AddGpuSignalFence

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 579 · function

```
void TraceServices::IEditableTimingProfilerProvider::AddGpuSignalFence(uint32 QueueId,const FGpuSignalFence & SignalFence)
```

Границы Ctags · строки 579–579

```
579 Пустое тело функции.
```

<a id="sym-989212"></a>

## TraceServices::IEditableTimingProfilerProvider::AddGpuWaitFence

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 587 · function

```
void TraceServices::IEditableTimingProfilerProvider::AddGpuWaitFence(uint32 QueueId,const FGpuWaitFence & WaitFence)
```

Границы Ctags · строки 587–587

```
587 Пустое тело функции.
```

<a id="sym-989213"></a>

## TraceServices::IEditableTimingProfilerProvider::GetGpuQueueEditableTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 596 · function

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::IEditableTimingProfilerProvider::GetGpuQueueEditableTimeline(uint32 QueueId)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 596–596

```
596 Возвращает nullptr
```

<a id="sym-989214"></a>

## TraceServices::IEditableTimingProfilerProvider::GetGpuQueueWorkEditableTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 605 · function

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::IEditableTimingProfilerProvider::GetGpuQueueWorkEditableTimeline(uint32 QueueId)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 605–605

```
605 Возвращает nullptr
```

<a id="sym-989215"></a>

## TraceServices::IEditableTimingProfilerProvider::AddVerseTimer

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 617 · function

```
uint32 TraceServices::IEditableTimingProfilerProvider::AddVerseTimer(FStringView Name)
```

Возвращает результат AddTimer с аргументами ETimingProfilerTimerType::VerseSampling, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает AddTimer(ETimingProfilerTimerType::VerseSampling, Name)
```

<a id="sym-989216"></a>

## TraceServices::IEditableTimingProfilerProvider::GetVerseEditableTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 627 · function

```
IEditableTimeline<FTimingProfilerEvent> * TraceServices::IEditableTimingProfilerProvider::GetVerseEditableTimeline()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 627–627

```
627 Возвращает nullptr
```

<a id="sym-989217"></a>

## TraceServices::IEditableTimingProfilerProvider::AddCpuTimer

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 641 · function

```
uint32 TraceServices::IEditableTimingProfilerProvider::AddCpuTimer(FStringView Name,const TCHAR * File,uint32 Line)
```

Возвращает результат AddTimer с аргументами ETimingProfilerTimerType::CpuScope, Name, File, Line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает AddTimer(ETimingProfilerTimerType::CpuScope, Name, File, Line)
```

<a id="sym-989218"></a>

## TraceServices::IEditableTimingProfilerProvider::GetCpuThreadEditableTimeline

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 653 · prototype

```
IEditableTimeline<FTimingProfilerEvent> & TraceServices::IEditableTimingProfilerProvider::GetCpuThreadEditableTimeline(uint32 ThreadId)
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989219"></a>

## TraceServices::IEditableTimingProfilerProvider::SetRatioOfThreadsToUse

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 662 · function

```
void TraceServices::IEditableTimingProfilerProvider::SetRatioOfThreadsToUse(double InRatioOfThreadsToUse)
```

AST · строки 662–662

```
662 Пустое тело функции.
```

<a id="sym-989220"></a>

## TraceServices::IEditableTimingProfilerProvider::GetReadProvider

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 668 · function

```
const ITimingProfilerProvider * TraceServices::IEditableTimingProfilerProvider::GetReadProvider() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 668–668

```
668 Возвращает nullptr
```

<a id="sym-989221"></a>

## TraceServices::GetTimingProfilerProviderName

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 671 · prototype

```
FName TraceServices::GetTimingProfilerProviderName()
```

[Разбор связанной реализации](symbols-0989.md#sym-988258)

<a id="sym-989222"></a>

## TraceServices::ReadTimingProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 672 · prototype

```
const ITimingProfilerProvider * TraceServices::ReadTimingProfilerProvider(const IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988259)

<a id="sym-989223"></a>

## TraceServices::EditTimingProfilerProvider

Source/Developer/TraceServices/Public/TraceServices/Model/TimingProfiler.h, строка 673 · prototype

```
IEditableTimingProfilerProvider * TraceServices::EditTimingProfilerProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0989.md#sym-988260)

<a id="sym-989224"></a>

## TraceServices::IModule::GetModuleInfo

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 34 · prototype

```
void TraceServices::IModule::GetModuleInfo(FModuleInfo & OutModuleInfo)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989225"></a>

## TraceServices::IModule::ShouldBeEnabledByDefault

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 35 · function

```
bool TraceServices::IModule::ShouldBeEnabledByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-989226"></a>

## TraceServices::IModule::GetLoggers

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 36 · function

```
void TraceServices::IModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-989227"></a>

## TraceServices::IModule::GetCommandLineArgument

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 37 · function

```
const TCHAR * TraceServices::IModule::GetCommandLineArgument()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-989228"></a>

## TraceServices::IModule::OnAnalysisBegin

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 38 · prototype

```
void TraceServices::IModule::OnAnalysisBegin(IAnalysisSession & Session)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989229"></a>

## TraceServices::IModule::GenerateReports

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 39 · function

```
void TraceServices::IModule::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-989230"></a>

## TraceServices::IModuleService::~IModuleService

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 45 · prototype

```
TraceServices::IModuleService::~IModuleService()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989231"></a>

## TraceServices::IModuleService::GetAvailableModules

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 46 · prototype

```
void TraceServices::IModuleService::GetAvailableModules(TArray<FModuleInfo> & OutModules)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989232"></a>

## TraceServices::IModuleService::GetAvailableModulesEx

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 47 · prototype

```
void TraceServices::IModuleService::GetAvailableModulesEx(TArray<FModuleInfoEx> & OutModules)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989233"></a>

## TraceServices::IModuleService::GetEnabledModules

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 48 · prototype

```
void TraceServices::IModuleService::GetEnabledModules(TArray<FModuleInfo> & OutModules)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989234"></a>

## TraceServices::IModuleService::SetModuleEnabled

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 49 · prototype

```
void TraceServices::IModuleService::SetModuleEnabled(const FName & ModuleName,bool bEnabled)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989235"></a>

## TraceServices::IModuleService::GenerateReports

Source/Developer/TraceServices/Public/TraceServices/ModuleService.h, строка 50 · prototype

```
void TraceServices::IModuleService::GenerateReports(const IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989236"></a>

## TraceServices::ITrimAnalysisProcessor::ITrimAnalysisProcessor

Source/Developer/TraceServices/Public/TraceServices/TraceTrimmer.h, строка 55 · prototype

```
TraceServices::ITrimAnalysisProcessor::ITrimAnalysisProcessor()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989237"></a>

## TraceServices::ITrimAnalysisProcessor::~ITrimAnalysisProcessor

Source/Developer/TraceServices/Public/TraceServices/TraceTrimmer.h, строка 56 · prototype

```
TraceServices::ITrimAnalysisProcessor::~ITrimAnalysisProcessor()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989238"></a>

## TraceServices::ITrimAnalysisProcessor::IsActive

Source/Developer/TraceServices/Public/TraceServices/TraceTrimmer.h, строка 59 · prototype

```
bool TraceServices::ITrimAnalysisProcessor::IsActive() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989239"></a>

## TraceServices::ITrimAnalysisProcessor::Stop

Source/Developer/TraceServices/Public/TraceServices/TraceTrimmer.h, строка 62 · prototype

```
void TraceServices::ITrimAnalysisProcessor::Stop()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989240"></a>

## TraceServices::ITrimAnalysisProcessor::Wait

Source/Developer/TraceServices/Public/TraceServices/TraceTrimmer.h, строка 65 · prototype

```
void TraceServices::ITrimAnalysisProcessor::Wait()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989241"></a>

## TraceServices::ITrimAnalysisProcessor::Pause

Source/Developer/TraceServices/Public/TraceServices/TraceTrimmer.h, строка 69 · prototype

```
void TraceServices::ITrimAnalysisProcessor::Pause(bool bState)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989242"></a>

## TraceServices::TrimAsync

Source/Developer/TraceServices/Public/TraceServices/TraceTrimmer.h, строка 83 · prototype

```
UE_API TUniquePtr<ITrimAnalysisProcessor> TraceServices::TrimAsync(FTrimParameters & Parameters,UE::Trace::IInDataStream & InputDataStream,UE::Trace::IOutDataStream & OutputDataStream)
```

[Разбор связанной реализации](symbols-0987.md#sym-986167)

Комментарий исходника

```
Trims a trace stream using the provided parameters.
The function starts the trimming process and returns immediately a unique pointer
to the trim analysis processor object.
The caller is responsible for waiting the processor to complete.

@param Parameters The trim process parameters
@param InputDataStream The input data stream
@param OutputDataStream The output data stream
@returns a unique pointer to the trim analysis processor object
```

<a id="sym-989243"></a>

## TraceServices::Trim

Source/Developer/TraceServices/Public/TraceServices/TraceTrimmer.h, строка 94 · prototype

```
UE_API int32 TraceServices::Trim(FTrimParameters & Parameters,UE::Trace::IInDataStream & InputDataStream,UE::Trace::IOutDataStream & OutputDataStream)
```

[Разбор связанной реализации](symbols-0987.md#sym-986174)

Комментарий исходника

```
Trims a trace stream using the provided parameters.
The function waits for the trimming process to complete, before returning.

@param Parameters The trim process parameters
@param InputDataStream The input data stream
@param OutputDataStream The output data stream
@returns 0 if the trim process is completed successfully, non-zero otherwise
```

<a id="sym-989244"></a>

## TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString

Source/Developer/TraceServices/Public/TraceServices/Utils.h, строка 13 · function

```
FString TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString(const ANSICHAR * FieldName,const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 13–25

```
17 Объявляет — FString Out;
18 Если (!Context.EventData.GetString(FieldName, Out))
20   Записывает в Out значение FString::ConstructFromPtrSize( (const AttachedCharType*)(Context.EventData.GetAttachment()), Context.EventData.GetAttachmentSize() / sizeof(AttachedCharType))
24 Возвращает Out
```

<a id="sym-989245"></a>

## TraceServices::FTraceAnalyzerUtils::LegacyAttachmentArray

Source/Developer/TraceServices/Public/TraceServices/Utils.h, строка 27 · function

```
TArrayView<const uint8> TraceServices::FTraceAnalyzerUtils::LegacyAttachmentArray(const ANSICHAR * FieldName,const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 27–39

```
31 Объявляет — TArrayView<const uint8> Out = Context.EventData.GetArrayView<uint8>(FieldName);
32 Если (Out.GetData() == nullptr)
34   Записывает в Out значение TArrayView<const uint8>( Context.EventData.GetAttachment(), Context.EventData.GetAttachmentSize())
38 Возвращает Out
```

<a id="sym-989246"></a>

## TraceServices::StringFormat

Source/Developer/TraceServices/Public/TraceServices/Utils.h, строка 43 · prototype

```
void TraceServices::StringFormat(TCHAR * Out,uint64 MaxOut,TCHAR * Temp,uint64 MaxTemp,const TCHAR * FormatString,const uint8 * FormatArgs)
```

[Разбор связанной реализации](symbols-0987.md#sym-986299)

<a id="sym-989247"></a>

## UE::TraceTools::ITraceFilterPreset::~ITraceFilterPreset

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 16 · prototype

```
UE::TraceTools::ITraceFilterPreset::~ITraceFilterPreset()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989248"></a>

## UE::TraceTools::ITraceFilterPreset::GetName

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 18 · prototype

```
FString UE::TraceTools::ITraceFilterPreset::GetName() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989249"></a>

## UE::TraceTools::ITraceFilterPreset::GetDisplayText

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 19 · prototype

```
FText UE::TraceTools::ITraceFilterPreset::GetDisplayText() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989250"></a>

## UE::TraceTools::ITraceFilterPreset::GetDescription

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 20 · prototype

```
FText UE::TraceTools::ITraceFilterPreset::GetDescription() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989251"></a>

## UE::TraceTools::ITraceFilterPreset::GetAllowlistedNames

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 23 · prototype

```
void UE::TraceTools::ITraceFilterPreset::GetAllowlistedNames(TArray<FString> & OutNames) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989252"></a>

## UE::TraceTools::ITraceFilterPreset::CanDelete

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 25 · prototype

```
bool UE::TraceTools::ITraceFilterPreset::CanDelete() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989253"></a>

## UE::TraceTools::ITraceFilterPreset::IsLocal

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 27 · prototype

```
bool UE::TraceTools::ITraceFilterPreset::IsLocal() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989254"></a>

## UE::TraceTools::ITraceFilterPreset::IsEnginePreset

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 29 · prototype

```
bool UE::TraceTools::ITraceFilterPreset::IsEnginePreset() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989255"></a>

## UE::TraceTools::ITraceFilterPreset::Save

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 32 · prototype

```
void UE::TraceTools::ITraceFilterPreset::Save(const TArray<TSharedPtr<ITraceObject>> & InObjects)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989256"></a>

## UE::TraceTools::ITraceFilterPreset::Save

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 34 · prototype

```
void UE::TraceTools::ITraceFilterPreset::Save()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989257"></a>

## UE::TraceTools::ITraceFilterPreset::Rename

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 36 · prototype

```
void UE::TraceTools::ITraceFilterPreset::Rename(const FString & InNewName)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989258"></a>

## UE::TraceTools::ITraceFilterPreset::Delete

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 37 · prototype

```
bool UE::TraceTools::ITraceFilterPreset::Delete()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989259"></a>

## UE::TraceTools::ITraceFilterPreset::MakeShared

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 40 · prototype

```
bool UE::TraceTools::ITraceFilterPreset::MakeShared()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989260"></a>

## UE::TraceTools::ITraceFilterPreset::MakeLocal

Source/Developer/TraceTools/Private/Models/ITraceFilterPreset.h, строка 41 · prototype

```
bool UE::TraceTools::ITraceFilterPreset::MakeLocal()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989261"></a>

## UE::TraceTools::ITraceObject::~ITraceObject

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 13 · prototype

```
UE::TraceTools::ITraceObject::~ITraceObject()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989262"></a>

## UE::TraceTools::ITraceObject::GetName

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 16 · prototype

```
FString UE::TraceTools::ITraceObject::GetName() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989263"></a>

## UE::TraceTools::ITraceObject::GetDescription

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 19 · prototype

```
FString UE::TraceTools::ITraceObject::GetDescription() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989264"></a>

## UE::TraceTools::ITraceObject::GetDisplayText

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 22 · prototype

```
FText UE::TraceTools::ITraceObject::GetDisplayText() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989265"></a>

## UE::TraceTools::ITraceObject::GetTooltipText

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 25 · prototype

```
FText UE::TraceTools::ITraceObject::GetTooltipText() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989266"></a>

## UE::TraceTools::ITraceObject::SetIsFiltered

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 28 · prototype

```
void UE::TraceTools::ITraceObject::SetIsFiltered(bool bState)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989267"></a>

## UE::TraceTools::ITraceObject::IsReadOnly

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 31 · prototype

```
bool UE::TraceTools::ITraceObject::IsReadOnly() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989268"></a>

## UE::TraceTools::ITraceObject::SetPending

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 34 · prototype

```
void UE::TraceTools::ITraceObject::SetPending()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989269"></a>

## UE::TraceTools::ITraceObject::IsFiltered

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 37 · prototype

```
bool UE::TraceTools::ITraceObject::IsFiltered() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989270"></a>

## UE::TraceTools::ITraceObject::IsPending

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 40 · prototype

```
bool UE::TraceTools::ITraceObject::IsPending() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989271"></a>

## UE::TraceTools::ITraceObject::GetSearchString

Source/Developer/TraceTools/Private/Models/ITraceObject.h, строка 43 · prototype

```
void UE::TraceTools::ITraceObject::GetSearchString(TArray<FString> & OutFilterStrings) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989272"></a>

## UE::TraceTools::FTraceChannel::FTraceChannel

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 16 · function

```
UE::TraceTools::FTraceChannel::FTraceChannel(FString InName,FString InDescription,FString InParentName,uint32 InId,bool bInEnabled,bool bInReadOnly,TSharedPtr<ISessionTraceFilterService> InFilterService)
```

AST · строки 16–32

```
23 Инициализирует — : Name(InName), Description(InDescription), ParentName(InParentName), Id(InId), bFiltered(!bInEnabled), bIsPending(false), bReadOnly(bInReadOnly), FilterService(InFilterService)
31 Пустое тело функции.
```

<a id="sym-989273"></a>

## UE::TraceTools::FTraceChannel::GetDisplayText

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 34 · function

```
FText UE::TraceTools::FTraceChannel::GetDisplayText() const
```

Возвращает результат FText::FromString с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FText::FromString(Name)
```

<a id="sym-989274"></a>

## UE::TraceTools::FTraceChannel::GetTooltipText

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 39 · function

```
FText UE::TraceTools::FTraceChannel::GetTooltipText() const
```

AST · строки 39–55

```
41 Объявляет — FText ChannelTooltip = FText::FromString(Description);
42 Если (bReadOnly)
44   Если (Description.EndsWith("."))
46     Записывает в ChannelTooltip значение FText::Format(LOCTEXT("ChannelTooltipFmt1", "{0} This channel is readonly and can only be enabled from the command line."), FText::FromString(Description))
48   Иначе
50     Записывает в ChannelTooltip значение FText::Format(LOCTEXT("ChannelTooltipFmt2", "{0}. This channel is readonly and can only be enabled from the command line."), FText::FromString(Description))
54 Возвращает ChannelTooltip
```

<a id="sym-989275"></a>

## UE::TraceTools::FTraceChannel::GetName

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 57 · function

```
FString UE::TraceTools::FTraceChannel::GetName() const
```

AST · строки 57–60

```
59 Возвращает Name
```

<a id="sym-989276"></a>

## UE::TraceTools::FTraceChannel::GetDescription

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 62 · function

```
FString UE::TraceTools::FTraceChannel::GetDescription() const
```

AST · строки 62–65

```
64 Возвращает Description
```

<a id="sym-989277"></a>

## UE::TraceTools::FTraceChannel::SetPending

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 67 · function

```
void UE::TraceTools::FTraceChannel::SetPending()
```

Выполняет присваивание bIsPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в bIsPending значение true
```

<a id="sym-989278"></a>

## UE::TraceTools::FTraceChannel::IsReadOnly

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 72 · function

```
bool UE::TraceTools::FTraceChannel::IsReadOnly() const
```

AST · строки 72–75

```
74 Возвращает bReadOnly
```

<a id="sym-989279"></a>

## UE::TraceTools::FTraceChannel::SetIsFiltered

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 77 · function

```
void UE::TraceTools::FTraceChannel::SetIsFiltered(bool bState)
```

AST · строки 77–81

```
79 Вызывает SetPending()
80 Вызывает FilterService->SetObjectFilterState(Name, !bState)
```

<a id="sym-989280"></a>

## UE::TraceTools::FTraceChannel::IsFiltered

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 83 · function

```
bool UE::TraceTools::FTraceChannel::IsFiltered() const
```

AST · строки 83–86

```
85 Возвращает bFiltered
```

<a id="sym-989281"></a>

## UE::TraceTools::FTraceChannel::IsPending

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 88 · function

```
bool UE::TraceTools::FTraceChannel::IsPending() const
```

AST · строки 88–91

```
90 Возвращает bIsPending
```

<a id="sym-989282"></a>

## UE::TraceTools::FTraceChannel::GetSearchString

Source/Developer/TraceTools/Private/Models/TraceChannel.cpp, строка 93 · function

```
void UE::TraceTools::FTraceChannel::GetSearchString(TArray<FString> & OutFilterStrings) const
```

Передаёт управление OutFilterStrings.Add с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает OutFilterStrings.Add(Name)
```

<a id="sym-989283"></a>

## UE::TraceTools::FTraceChannel::FTraceChannel

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 15 · prototype

```
UE::TraceTools::FTraceChannel::FTraceChannel(FString InName,FString InDescription,FString InParentName,uint32 InId,bool bInEnabled,bool bInReadOnly,TSharedPtr<ISessionTraceFilterService> InFilterService)
```

[Разбор связанной реализации](symbols-0990.md#sym-989272)

<a id="sym-989284"></a>

## UE::TraceTools::FTraceChannel::GetDisplayText

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 18 · prototype

```
FText UE::TraceTools::FTraceChannel::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989273)

Комментарий исходника

```
Begin ITraceObject overrides
```

<a id="sym-989285"></a>

## UE::TraceTools::FTraceChannel::GetTooltipText

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 19 · prototype

```
FText UE::TraceTools::FTraceChannel::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989274)

<a id="sym-989286"></a>

## UE::TraceTools::FTraceChannel::GetName

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 20 · prototype

```
FString UE::TraceTools::FTraceChannel::GetName() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989275)

<a id="sym-989287"></a>

## UE::TraceTools::FTraceChannel::GetDescription

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 21 · prototype

```
FString UE::TraceTools::FTraceChannel::GetDescription() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989276)

<a id="sym-989288"></a>

## UE::TraceTools::FTraceChannel::SetPending

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 22 · prototype

```
void UE::TraceTools::FTraceChannel::SetPending()
```

[Разбор связанной реализации](symbols-0990.md#sym-989277)

<a id="sym-989289"></a>

## UE::TraceTools::FTraceChannel::IsReadOnly

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 23 · prototype

```
bool UE::TraceTools::FTraceChannel::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989278)

<a id="sym-989290"></a>

## UE::TraceTools::FTraceChannel::SetIsFiltered

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 24 · prototype

```
void UE::TraceTools::FTraceChannel::SetIsFiltered(bool bState)
```

[Разбор связанной реализации](symbols-0990.md#sym-989279)

<a id="sym-989291"></a>

## UE::TraceTools::FTraceChannel::IsFiltered

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 25 · prototype

```
bool UE::TraceTools::FTraceChannel::IsFiltered() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989280)

<a id="sym-989292"></a>

## UE::TraceTools::FTraceChannel::IsPending

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 26 · prototype

```
bool UE::TraceTools::FTraceChannel::IsPending() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989281)

<a id="sym-989293"></a>

## UE::TraceTools::FTraceChannel::GetSearchString

Source/Developer/TraceTools/Private/Models/TraceChannel.h, строка 27 · prototype

```
void UE::TraceTools::FTraceChannel::GetSearchString(TArray<FString> & OutFilterStrings) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989282)

<a id="sym-989294"></a>

## UE::TraceTools::FTraceControlCommands::FTraceControlCommands

Source/Developer/TraceTools/Private/Models/TraceControlCommands.h, строка 21 · function

```
UE::TraceTools::FTraceControlCommands::FTraceControlCommands()
```

AST · строки 21–27

```
22 Инициализирует — : TCommands<FTraceControlCommands>( "TraceControl", NSLOCTEXT("Contexts", "TraceControl", "Trace Control"), NAME_None, FTraceToolsStyle::GetStyleSetName() )
27 Пустое тело функции.
```

<a id="sym-989295"></a>

## UE::TraceTools::FTraceControlCommands::RegisterCommands

Source/Developer/TraceTools/Private/Models/TraceControlCommands.h, строка 31 · function

```
void UE::TraceTools::FTraceControlCommands::RegisterCommands()
```

AST · строки 31–44

```
33 Вызывает UI_COMMAND(SetTraceTargetServer, "Trace Server", "Set the trace server as the trace target.", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(SetTraceTargetFile, "File", "Set file as the trace target.", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(StartTrace, "Start Trace", "Start trace on the selected session.", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(StopTrace, "Stop Trace", "Stop trace on the selected session.", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(TraceSnapshot, "Snapshot", "Save a trace snapshot on the selected session.", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(TraceBookmark, "Bookmark", "Trace a bookmark with a predefined name.", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(TraceScreenshot, "Screenshot", "Trace a screenshot with a predefined name.", EUserInterfaceActionType::Button, FInputChord())
43 Вызывает UI_COMMAND(ToggleStatNamedEvents, "Stat Named Events", "Significantly increases the number of CPU profiler events by activating tracing for the named events system.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-989296"></a>

## USharedTraceFilterPresetContainer::GetSharedUserPresets

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 16 · function

```
void USharedTraceFilterPresetContainer::GetSharedUserPresets(TArray<TSharedPtr<UE::TraceTools::ITraceFilterPreset>> & OutPresets)
```

AST · строки 16–22

```
18 Перебор — for (FTraceFilterData& FilterData : SharedPresets)
20   Вызывает OutPresets.Add(MakeShared<UE::TraceTools::FUserFilterPreset>(FilterData.Name, FilterData))
```

<a id="sym-989297"></a>

## USharedTraceFilterPresetContainer::AddFilterData

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 24 · function

```
void USharedTraceFilterPresetContainer::AddFilterData(const FTraceFilterData & InFilterData)
```

AST · строки 24–28

```
26 Объявляет — USharedTraceFilterPresetContainer* SharedPresetsContainer = GetMutableDefault<USharedTraceFilterPresetContainer>();
27 Вызывает SharedPresetsContainer->SharedPresets.Add(InFilterData)
```

<a id="sym-989298"></a>

## USharedTraceFilterPresetContainer::RemoveFilterData

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 30 · function

```
bool USharedTraceFilterPresetContainer::RemoveFilterData(const FTraceFilterData & InFilterData)
```

AST · строки 30–34

```
32 Объявляет — USharedTraceFilterPresetContainer* SharedPresetsContainer = GetMutableDefault<USharedTraceFilterPresetContainer>();
33 Возвращает SharedPresetsContainer->SharedPresets.RemoveSingle(InFilterData) == 1
```

<a id="sym-989299"></a>

## USharedTraceFilterPresetContainer::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 36 · function

```
void USharedTraceFilterPresetContainer::Save()
```

AST · строки 36–40

```
38 Объявляет — USharedTraceFilterPresetContainer* SharedPresetsContainer = GetMutableDefault<USharedTraceFilterPresetContainer>();
39 Вызывает SharedPresetsContainer->TryUpdateDefaultConfigFile()
```

<a id="sym-989300"></a>

## ULocalTraceFilterPresetContainer::GetUserPresets

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 42 · function

```
void ULocalTraceFilterPresetContainer::GetUserPresets(TArray<TSharedPtr<UE::TraceTools::ITraceFilterPreset>> & OutPresets)
```

AST · строки 42–49

```
44 Перебор — for (FTraceFilterData& FilterData : UserPresets)
46   Объявляет — const bool bIsLocal = true;
47   Вызывает OutPresets.Add(MakeShared<UE::TraceTools::FUserFilterPreset>(FilterData.Name, FilterData, bIsLocal))
```

<a id="sym-989301"></a>

## ULocalTraceFilterPresetContainer::AddFilterData

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 51 · function

```
void ULocalTraceFilterPresetContainer::AddFilterData(const FTraceFilterData & InFilterData)
```

AST · строки 51–55

```
53 Объявляет — ULocalTraceFilterPresetContainer* LocalPresetsContained = GetMutableDefault<ULocalTraceFilterPresetContainer>();
54 Вызывает LocalPresetsContained->UserPresets.Add(InFilterData)
```

<a id="sym-989302"></a>

## ULocalTraceFilterPresetContainer::RemoveFilterData

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 57 · function

```
bool ULocalTraceFilterPresetContainer::RemoveFilterData(const FTraceFilterData & InFilterData)
```

AST · строки 57–61

```
59 Объявляет — ULocalTraceFilterPresetContainer* LocalPresetsContained = GetMutableDefault<ULocalTraceFilterPresetContainer>();
60 Возвращает LocalPresetsContained->UserPresets.RemoveSingle(InFilterData) == 1
```

<a id="sym-989303"></a>

## ULocalTraceFilterPresetContainer::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 63 · function

```
void ULocalTraceFilterPresetContainer::Save()
```

AST · строки 63–67

```
65 Объявляет — ULocalTraceFilterPresetContainer* LocalPresetsContainer = GetMutableDefault<ULocalTraceFilterPresetContainer>();
66 Вызывает LocalPresetsContainer->SaveConfig()
```

<a id="sym-989304"></a>

## UE::TraceTools::FFilterPresetHelpers::CreateNewPreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 72 · function

```
void UE::TraceTools::FFilterPresetHelpers::CreateNewPreset(const TArray<TSharedPtr<ITraceObject>> & InObjects)
```

AST · строки 72–120

```
74 Объявляет — ULocalTraceFilterPresetContainer* LocalPresetsContainer = GetMutableDefault<ULocalTraceFilterPresetContainer>();
75 Объявляет — USharedTraceFilterPresetContainer* SharedPresetsContainer = GetMutableDefault<USharedTraceFilterPresetContainer>();
77 Объявляет — FTraceFilterData& NewUserFilter = LocalPresetsContainer->UserPresets.AddDefaulted_GetRef();
79 Объявляет — bool bFoundValidName = false;
80 Объявляет — int32 ProfileAppendNum = LocalPresetsContainer->UserPresets.Num();
81 Объявляет — FString NewFilterName;
82 Цикл с условием — while (!bFoundValidName)
84   Записывает в NewFilterName значение FString::Printf(TEXT("UserPreset_%i"), ProfileAppendNum)
86   Объявляет — bool bValidName = true;
87   Перебор — for (const FTraceFilterData& Filter : LocalPresetsContainer->UserPresets)
89     Если (Filter.Name == NewFilterName)
91       Записывает в bValidName значение false
92       Выходит из ближайшего цикла или switch — break;
96   Перебор — for (const FTraceFilterData& Filter : SharedPresetsContainer->SharedPresets)
98     Если (Filter.Name == NewFilterName)
100       Записывает в bValidName значение false
101       Выходит из ближайшего цикла или switch — break;
105   Если (!bValidName)
107     Операция — ++ProfileAppendNum
110   Записывает в bFoundValidName значение bValidName
113 Записывает в NewUserFilter.Name значение NewFilterName
115 Объявляет — TArray<FString> Names;
116 Вызывает ExtractEnabledObjectNames(InObjects, Names)
117 Записывает в NewUserFilter.AllowlistedNames значение Names
119 Вызывает ULocalTraceFilterPresetContainer::Save()
```

<a id="sym-989305"></a>

## UE::TraceTools::FFilterPresetHelpers::CanModifySharedPreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 122 · function

```
bool UE::TraceTools::FFilterPresetHelpers::CanModifySharedPreset()
```

AST · строки 122–126

```
124 Объявляет — const USharedTraceFilterPresetContainer* SharedContainer = GetDefault<USharedTraceFilterPresetContainer>();
125 Возвращает !FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*SharedContainer->GetDefaultConfigFilename())
```

<a id="sym-989306"></a>

## UE::TraceTools::FFilterPresetHelpers::ExtractEnabledObjectNames

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 128 · function

```
void UE::TraceTools::FFilterPresetHelpers::ExtractEnabledObjectNames(const TArray<TSharedPtr<ITraceObject>> & InObjects,TArray<FString> & OutNames)
```

AST · строки 128–137

```
130 Перебор — for (const TSharedPtr<ITraceObject>& Object : InObjects)
132   Если (!Object->IsFiltered())
134     Вызывает OutNames.Add(Object->GetName())
```

<a id="sym-989307"></a>

## UE::TraceTools::FUserFilterPreset::CanDelete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 139 · function

```
bool UE::TraceTools::FUserFilterPreset::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–142

```
141 Возвращает true
```

<a id="sym-989308"></a>

## UE::TraceTools::FUserFilterPreset::Delete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 144 · function

```
bool UE::TraceTools::FUserFilterPreset::Delete()
```

AST · строки 144–160

```
146 Объявляет — bool bRemoved = false;
148 Если (IsLocal())
150   Записывает в bRemoved значение ULocalTraceFilterPresetContainer::RemoveFilterData(FilterData)
151   Вызывает ULocalTraceFilterPresetContainer::Save()
153 Иначе
155   Записывает в bRemoved значение USharedTraceFilterPresetContainer::RemoveFilterData(FilterData)
156   Вызывает USharedTraceFilterPresetContainer::Save()
159 Возвращает ensure(bRemoved)
```

<a id="sym-989309"></a>

## UE::TraceTools::FUserFilterPreset::MakeShared

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 162 · function

```
bool UE::TraceTools::FUserFilterPreset::MakeShared()
```

AST · строки 162–173

```
164 Вызывает ensure(IsLocal())
166 Вызывает USharedTraceFilterPresetContainer::AddFilterData(FilterData)
167 Вызывает ensure(ULocalTraceFilterPresetContainer::RemoveFilterData(FilterData))
169 Вызывает USharedTraceFilterPresetContainer::Save()
170 Вызывает ULocalTraceFilterPresetContainer::Save()
172 Возвращает true
```

<a id="sym-989310"></a>

## UE::TraceTools::FUserFilterPreset::MakeLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 175 · function

```
bool UE::TraceTools::FUserFilterPreset::MakeLocal()
```

AST · строки 175–186

```
177 Вызывает ensure(!IsLocal())
179 Вызывает ULocalTraceFilterPresetContainer::AddFilterData(FilterData)
180 Вызывает ensure(USharedTraceFilterPresetContainer::RemoveFilterData(FilterData))
182 Вызывает USharedTraceFilterPresetContainer::Save()
183 Вызывает ULocalTraceFilterPresetContainer::Save()
185 Возвращает true
```

<a id="sym-989311"></a>

## UE::TraceTools::FUserFilterPreset::IsLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 188 · function

```
bool UE::TraceTools::FUserFilterPreset::IsLocal() const
```

AST · строки 188–191

```
190 Возвращает bIsLocalPreset
```

<a id="sym-989312"></a>

## UE::TraceTools::FUserFilterPreset::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 193 · function

```
void UE::TraceTools::FUserFilterPreset::Save(const TArray<TSharedPtr<ITraceObject>> & InObjects)
```

AST · строки 193–202

```
195 Объявляет — TArray<FString> Names;
196 Вызывает FFilterPresetHelpers::ExtractEnabledObjectNames(InObjects, Names)
198 Записывает в FilterData.AllowlistedNames значение Names
200 Вызывает USharedTraceFilterPresetContainer::Save()
201 Вызывает ULocalTraceFilterPresetContainer::Save()
```

<a id="sym-989313"></a>

## UE::TraceTools::FUserFilterPreset::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 204 · function

```
void UE::TraceTools::FUserFilterPreset::Save()
```

AST · строки 204–208

```
206 Вызывает USharedTraceFilterPresetContainer::Save()
207 Вызывает ULocalTraceFilterPresetContainer::Save()
```

<a id="sym-989314"></a>

## UE::TraceTools::FFilterPreset::GetName

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 210 · function

```
FString UE::TraceTools::FFilterPreset::GetName() const
```

AST · строки 210–213

```
212 Возвращает Name
```

<a id="sym-989315"></a>

## UE::TraceTools::FFilterPreset::GetDisplayText

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 215 · function

```
FText UE::TraceTools::FFilterPreset::GetDisplayText() const
```

Возвращает результат FText::FromString с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает FText::FromString(Name)
```

<a id="sym-989316"></a>

## UE::TraceTools::FFilterPresetBase::GetDescription

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 220 · function

```
FText UE::TraceTools::FFilterPresetBase::GetDescription() const
```

AST · строки 220–238

```
222 Объявляет — TStringBuilder<256> NamesList;
223 Объявляет — TArray<FString> Names;
224 Вызывает GetAllowlistedNames(Names)
226 Перебор — for (const FString& NameEntry : Names)
228   Вызывает NamesList.Append(NameEntry)
229   Вызывает NamesList.Append(TEXT(", "))
232 Если (NamesList.Len() > 1)
234   Вызывает NamesList.RemoveSuffix(2)
237 Возвращает FText::FormatOrdered(LOCTEXT("FilterPresetDescriptionFormat", "Name: {0}\nType: {1}\nAllowlist: {2}"), FText::FromString(Name), CanDelete() ? (IsLocal() ? LOCTEXT("LocalPreset", "Local") : LOCTEXT("SharedPreset", "Shared")) : LOCTEXT("EnginePreset", "Engine"), FText::FromString(NamesList.ToString()))
```

<a id="sym-989317"></a>

## UE::TraceTools::FFilterPreset::GetAllowlistedNames

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 240 · function

```
void UE::TraceTools::FFilterPreset::GetAllowlistedNames(TArray<FString> & OutNames) const
```

Передаёт управление OutNames.Append с аргументами FilterData.AllowlistedNames. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает OutNames.Append(FilterData.AllowlistedNames)
```

<a id="sym-989318"></a>

## UE::TraceTools::FFilterPreset::CanDelete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 245 · function

```
bool UE::TraceTools::FFilterPreset::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–248

```
247 Возвращает false
```

<a id="sym-989319"></a>

## UE::TraceTools::FFilterPreset::Rename

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 250 · function

```
void UE::TraceTools::FFilterPreset::Rename(const FString & InNewName)
```

AST · строки 250–256

```
252 Записывает в Name значение InNewName
253 Записывает в FilterData.Name значение InNewName
255 Вызывает Save()
```

<a id="sym-989320"></a>

## UE::TraceTools::FFilterPreset::Delete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 258 · function

```
bool UE::TraceTools::FFilterPreset::Delete()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 258–261

```
260 Возвращает false
```

<a id="sym-989321"></a>

## UE::TraceTools::FFilterPreset::MakeShared

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 263 · function

```
bool UE::TraceTools::FFilterPreset::MakeShared()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 263–266

```
265 Возвращает false
```

<a id="sym-989322"></a>

## UE::TraceTools::FFilterPreset::MakeLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 268 · function

```
bool UE::TraceTools::FFilterPreset::MakeLocal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–271

```
270 Возвращает false
```

<a id="sym-989323"></a>

## UE::TraceTools::FFilterPreset::IsLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 273 · function

```
bool UE::TraceTools::FFilterPreset::IsLocal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–276

```
275 Возвращает false
```

<a id="sym-989324"></a>

## UE::TraceTools::FEngineFilterPreset::GetAllowlistedNames

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.cpp, строка 278 · function

```
void UE::TraceTools::FEngineFilterPreset::GetAllowlistedNames(TArray<FString> & OutNames) const
```

Передаёт управление OutNames.Insert с аргументами AllowListedNames, 0. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает OutNames.Insert(AllowListedNames, 0)
```

<a id="sym-989325"></a>

## UE::TraceTools::FFilterPresetHelpers::CreateNewPreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 14 · prototype

```
void UE::TraceTools::FFilterPresetHelpers::CreateNewPreset(const TArray<TSharedPtr<ITraceObject>> & InObjects)
```

[Разбор связанной реализации](symbols-0990.md#sym-989304)

Комментарий исходника

```
Creates a new filtering preset according to the specific object names
```

<a id="sym-989326"></a>

## UE::TraceTools::FFilterPresetHelpers::ExtractEnabledObjectNames

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 16 · prototype

```
void UE::TraceTools::FFilterPresetHelpers::ExtractEnabledObjectNames(const TArray<TSharedPtr<ITraceObject>> & InObjects,TArray<FString> & OutNames)
```

[Разбор связанной реализации](symbols-0990.md#sym-989306)

Комментарий исходника

```
Creates a set of strings, corresponding to set of non-filtered out object as part of InObjects
```

<a id="sym-989327"></a>

## UE::TraceTools::FFilterPresetHelpers::CanModifySharedPreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 18 · prototype

```
bool UE::TraceTools::FFilterPresetHelpers::CanModifySharedPreset()
```

[Разбор связанной реализации](symbols-0990.md#sym-989305)

Комментарий исходника

```
Returns whether or not shared presets can be modified, requires write-flag on default confing files
```

<a id="sym-989328"></a>

## FTraceFilterData::operator ==

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 34 · function

```
bool FTraceFilterData::operator ==(const FTraceFilterData & Other) const
```

AST · строки 34–37

```
36 Возвращает Name == Other.Name && AllowlistedNames == Other.AllowlistedNames
```

<a id="sym-989329"></a>

## ULocalTraceFilterPresetContainer::GetUserPresets

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 48 · prototype

```
void ULocalTraceFilterPresetContainer::GetUserPresets(TArray<TSharedPtr<UE::TraceTools::ITraceFilterPreset>> & OutPresets)
```

[Разбор связанной реализации](symbols-0990.md#sym-989300)

<a id="sym-989330"></a>

## ULocalTraceFilterPresetContainer::AddFilterData

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 50 · prototype

```
void ULocalTraceFilterPresetContainer::AddFilterData(const FTraceFilterData & InFilterData)
```

[Разбор связанной реализации](symbols-0990.md#sym-989301)

<a id="sym-989331"></a>

## ULocalTraceFilterPresetContainer::RemoveFilterData

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 51 · prototype

```
bool ULocalTraceFilterPresetContainer::RemoveFilterData(const FTraceFilterData & InFilterData)
```

[Разбор связанной реализации](symbols-0990.md#sym-989302)

<a id="sym-989332"></a>

## ULocalTraceFilterPresetContainer::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 52 · prototype

```
void ULocalTraceFilterPresetContainer::Save()
```

[Разбор связанной реализации](symbols-0990.md#sym-989303)

<a id="sym-989333"></a>

## USharedTraceFilterPresetContainer::GetSharedUserPresets

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 65 · prototype

```
void USharedTraceFilterPresetContainer::GetSharedUserPresets(TArray<TSharedPtr<UE::TraceTools::ITraceFilterPreset>> & OutPresets)
```

[Разбор связанной реализации](symbols-0990.md#sym-989296)

<a id="sym-989334"></a>

## USharedTraceFilterPresetContainer::AddFilterData

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 67 · prototype

```
void USharedTraceFilterPresetContainer::AddFilterData(const FTraceFilterData & InFilterData)
```

[Разбор связанной реализации](symbols-0990.md#sym-989297)

<a id="sym-989335"></a>

## USharedTraceFilterPresetContainer::RemoveFilterData

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 68 · prototype

```
bool USharedTraceFilterPresetContainer::RemoveFilterData(const FTraceFilterData & InFilterData)
```

[Разбор связанной реализации](symbols-0990.md#sym-989298)

<a id="sym-989336"></a>

## USharedTraceFilterPresetContainer::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 69 · prototype

```
void USharedTraceFilterPresetContainer::Save()
```

[Разбор связанной реализации](symbols-0990.md#sym-989299)

<a id="sym-989337"></a>

## UE::TraceTools::FFilterPresetBase::FFilterPresetBase

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 82 · function

```
UE::TraceTools::FFilterPresetBase::FFilterPresetBase(const FString & InName)
```

AST · строки 82–82

```
82 Инициализирует — : Name(InName)
82 Пустое тело функции.
```

<a id="sym-989338"></a>

## UE::TraceTools::FFilterPresetBase::GetDescription

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 83 · prototype

```
FText UE::TraceTools::FFilterPresetBase::GetDescription() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989316)

<a id="sym-989339"></a>

## UE::TraceTools::FFilterPreset::FFilterPreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 92 · function

```
UE::TraceTools::FFilterPreset::FFilterPreset(const FString & InName,FTraceFilterData & InFilterData)
```

AST · строки 92–92

```
92 Инициализирует — : FFilterPresetBase(InName), FilterData(InFilterData)
92 Пустое тело функции.
```

<a id="sym-989340"></a>

## UE::TraceTools::FFilterPreset::GetName

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 95 · prototype

```
FString UE::TraceTools::FFilterPreset::GetName() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989314)

Комментарий исходника

```
Begin ITraceFilterPreset overrides
```

<a id="sym-989341"></a>

## UE::TraceTools::FFilterPreset::GetDisplayText

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 96 · prototype

```
FText UE::TraceTools::FFilterPreset::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989315)

<a id="sym-989342"></a>

## UE::TraceTools::FFilterPreset::GetAllowlistedNames

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 97 · prototype

```
void UE::TraceTools::FFilterPreset::GetAllowlistedNames(TArray<FString> & OutNames) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989317)

<a id="sym-989343"></a>

## UE::TraceTools::FFilterPreset::CanDelete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 98 · prototype

```
bool UE::TraceTools::FFilterPreset::CanDelete() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989318)

<a id="sym-989344"></a>

## UE::TraceTools::FFilterPreset::Rename

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 99 · prototype

```
void UE::TraceTools::FFilterPreset::Rename(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0990.md#sym-989319)

<a id="sym-989345"></a>

## UE::TraceTools::FFilterPreset::Delete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 100 · prototype

```
bool UE::TraceTools::FFilterPreset::Delete()
```

[Разбор связанной реализации](symbols-0990.md#sym-989320)

<a id="sym-989346"></a>

## UE::TraceTools::FFilterPreset::MakeShared

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 101 · prototype

```
bool UE::TraceTools::FFilterPreset::MakeShared()
```

[Разбор связанной реализации](symbols-0990.md#sym-989321)

<a id="sym-989347"></a>

## UE::TraceTools::FFilterPreset::MakeLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 102 · prototype

```
bool UE::TraceTools::FFilterPreset::MakeLocal()
```

[Разбор связанной реализации](symbols-0990.md#sym-989322)

<a id="sym-989348"></a>

## UE::TraceTools::FFilterPreset::IsLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 103 · prototype

```
bool UE::TraceTools::FFilterPreset::IsLocal() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989323)

<a id="sym-989349"></a>

## UE::TraceTools::FFilterPreset::IsEnginePreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 104 · function

```
bool UE::TraceTools::FFilterPreset::IsEnginePreset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-989350"></a>

## UE::TraceTools::FFilterPreset::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 105 · function

```
void UE::TraceTools::FFilterPreset::Save(const TArray<TSharedPtr<TraceTools::ITraceObject>> & InObjects)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-989351"></a>

## UE::TraceTools::FFilterPreset::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 106 · function

```
void UE::TraceTools::FFilterPreset::Save()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-989352"></a>

## UE::TraceTools::FEngineFilterPreset::FEngineFilterPreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 116 · function

```
UE::TraceTools::FEngineFilterPreset::FEngineFilterPreset(const FString & InName,const TArray<FString> & InAllowListedNames)
```

AST · строки 116–116

```
116 Инициализирует — : FFilterPresetBase(InName), AllowListedNames(InAllowListedNames)
116 Пустое тело функции.
```

<a id="sym-989353"></a>

## UE::TraceTools::FEngineFilterPreset::GetName

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 119 · function

```
FString UE::TraceTools::FEngineFilterPreset::GetName() const
```

AST · строки 119–119

```
119 Возвращает Name
```

<a id="sym-989354"></a>

## UE::TraceTools::FEngineFilterPreset::GetDisplayText

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 120 · function

```
FText UE::TraceTools::FEngineFilterPreset::GetDisplayText() const
```

Возвращает результат FText::FromString с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает FText::FromString(Name)
```

<a id="sym-989355"></a>

## UE::TraceTools::FEngineFilterPreset::GetAllowlistedNames

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 121 · prototype

```
void UE::TraceTools::FEngineFilterPreset::GetAllowlistedNames(TArray<FString> & OutNames) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989324)

<a id="sym-989356"></a>

## UE::TraceTools::FEngineFilterPreset::CanDelete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 122 · function

```
bool UE::TraceTools::FEngineFilterPreset::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-989357"></a>

## UE::TraceTools::FEngineFilterPreset::Rename

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 123 · function

```
void UE::TraceTools::FEngineFilterPreset::Rename(const FString & InNewName)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-989358"></a>

## UE::TraceTools::FEngineFilterPreset::Delete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 124 · function

```
bool UE::TraceTools::FEngineFilterPreset::Delete()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-989359"></a>

## UE::TraceTools::FEngineFilterPreset::MakeShared

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 125 · function

```
bool UE::TraceTools::FEngineFilterPreset::MakeShared()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-989360"></a>

## UE::TraceTools::FEngineFilterPreset::MakeLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 126 · function

```
bool UE::TraceTools::FEngineFilterPreset::MakeLocal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-989361"></a>

## UE::TraceTools::FEngineFilterPreset::IsLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 127 · function

```
bool UE::TraceTools::FEngineFilterPreset::IsLocal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-989362"></a>

## UE::TraceTools::FEngineFilterPreset::IsEnginePreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 128 · function

```
bool UE::TraceTools::FEngineFilterPreset::IsEnginePreset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-989363"></a>

## UE::TraceTools::FEngineFilterPreset::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 129 · function

```
void UE::TraceTools::FEngineFilterPreset::Save(const TArray<TSharedPtr<TraceTools::ITraceObject>> & InObjects)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-989364"></a>

## UE::TraceTools::FEngineFilterPreset::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 130 · function

```
void UE::TraceTools::FEngineFilterPreset::Save()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-989365"></a>

## UE::TraceTools::FUserFilterPreset::FUserFilterPreset

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 141 · function

```
UE::TraceTools::FUserFilterPreset::FUserFilterPreset(const FString & InName,FTraceFilterData & InFilterData,bool bInLocal=false)
```

AST · строки 141–141

```
141 Инициализирует — : FFilterPreset(InName, InFilterData), bIsLocalPreset(bInLocal)
141 Пустое тело функции.
```

<a id="sym-989366"></a>

## UE::TraceTools::FUserFilterPreset::CanDelete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 144 · prototype

```
bool UE::TraceTools::FUserFilterPreset::CanDelete() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989307)

Комментарий исходника

```
Begin ITraceFilterPreset overrides
```

<a id="sym-989367"></a>

## UE::TraceTools::FUserFilterPreset::Delete

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 145 · prototype

```
bool UE::TraceTools::FUserFilterPreset::Delete()
```

[Разбор связанной реализации](symbols-0990.md#sym-989308)

<a id="sym-989368"></a>

## UE::TraceTools::FUserFilterPreset::MakeShared

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 146 · prototype

```
bool UE::TraceTools::FUserFilterPreset::MakeShared()
```

[Разбор связанной реализации](symbols-0990.md#sym-989309)

<a id="sym-989369"></a>

## UE::TraceTools::FUserFilterPreset::MakeLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 147 · prototype

```
bool UE::TraceTools::FUserFilterPreset::MakeLocal()
```

[Разбор связанной реализации](symbols-0990.md#sym-989310)

<a id="sym-989370"></a>

## UE::TraceTools::FUserFilterPreset::IsLocal

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 148 · prototype

```
bool UE::TraceTools::FUserFilterPreset::IsLocal() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989311)

<a id="sym-989371"></a>

## UE::TraceTools::FUserFilterPreset::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 149 · prototype

```
void UE::TraceTools::FUserFilterPreset::Save(const TArray<TSharedPtr<TraceTools::ITraceObject>> & InObjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-989372"></a>

## UE::TraceTools::FUserFilterPreset::Save

Source/Developer/TraceTools/Private/Models/TraceFilterPresets.h, строка 150 · prototype

```
void UE::TraceTools::FUserFilterPreset::Save()
```

[Разбор связанной реализации](symbols-0990.md#sym-989313)

<a id="sym-989373"></a>

## UE::TraceTools::FTraceObjectInfo::operator <

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 25 · function

```
bool UE::TraceTools::FTraceObjectInfo::operator <(const FTraceObjectInfo & Other) const
```

AST · строки 25–28

```
27 Возвращает Name.Compare(Other.Name) < 0
```

<a id="sym-989374"></a>

## UE::TraceTools::ISessionTraceFilterService::~ISessionTraceFilterService

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 44 · prototype

```
UE::TraceTools::ISessionTraceFilterService::~ISessionTraceFilterService()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989375"></a>

## UE::TraceTools::ISessionTraceFilterService::GetRootObjects

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 47 · prototype

```
void UE::TraceTools::ISessionTraceFilterService::GetRootObjects(TArray<FTraceObjectInfo> & OutObjects) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989376"></a>

## UE::TraceTools::ISessionTraceFilterService::GetObject

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 50 · prototype

```
const FTraceObjectInfo * UE::TraceTools::ISessionTraceFilterService::GetObject(const FString & Name) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989377"></a>

## UE::TraceTools::ISessionTraceFilterService::SetObjectFilterState

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 53 · prototype

```
void UE::TraceTools::ISessionTraceFilterService::SetObjectFilterState(const FString & InObjectName,const bool bFilterState)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989378"></a>

## UE::TraceTools::ISessionTraceFilterService::GetChannelsUpdateTimestamp

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 56 · prototype

```
const FDateTime & UE::TraceTools::ISessionTraceFilterService::GetChannelsUpdateTimestamp() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989379"></a>

## UE::TraceTools::ISessionTraceFilterService::UpdateFilterPreset

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 59 · prototype

```
void UE::TraceTools::ISessionTraceFilterService::UpdateFilterPreset(const TSharedPtr<ITraceFilterPreset> InPreset,bool IsEnabled)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989380"></a>

## UE::TraceTools::ISessionTraceFilterService::HasSettings

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 62 · prototype

```
bool UE::TraceTools::ISessionTraceFilterService::HasSettings() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989381"></a>

## UE::TraceTools::ISessionTraceFilterService::GetSettings

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 65 · prototype

```
const FTraceStatus::FSettings & UE::TraceTools::ISessionTraceFilterService::GetSettings() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989382"></a>

## UE::TraceTools::ISessionTraceFilterService::HasStats

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 68 · prototype

```
bool UE::TraceTools::ISessionTraceFilterService::HasStats() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989383"></a>

## UE::TraceTools::ISessionTraceFilterService::GetStats

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 71 · prototype

```
const FTraceStats & UE::TraceTools::ISessionTraceFilterService::GetStats() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989384"></a>

## UE::TraceTools::ISessionTraceFilterService::GetTraceEndpoint

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 74 · prototype

```
const FString & UE::TraceTools::ISessionTraceFilterService::GetTraceEndpoint() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989385"></a>

## UE::TraceTools::ISessionTraceFilterService::GetTraceSystemStatus

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 77 · prototype

```
FTraceStatus::ETraceSystemStatus UE::TraceTools::ISessionTraceFilterService::GetTraceSystemStatus() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989386"></a>

## UE::TraceTools::ISessionTraceFilterService::SetInstanceId

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 80 · prototype

```
void UE::TraceTools::ISessionTraceFilterService::SetInstanceId(const FGuid & Id)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989387"></a>

## UE::TraceTools::ISessionTraceFilterService::HasAvailableInstance

Source/Developer/TraceTools/Private/Services/ISessionTraceFilterService.h, строка 83 · prototype

```
bool UE::TraceTools::ISessionTraceFilterService::HasAvailableInstance() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989388"></a>

## UE::TraceTools::HashName

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 14 · function

```
uint64 UE::TraceTools::HashName(FStringView Name)
```

AST · строки 14–22

```
17 Объявляет — TStringBuilder<48> TransformedBuffer;
18 Операция — TransformedBuffer << (Name.EndsWith('s') ? Name.LeftChop(1) : Name)
19 Вызывает FCString::Strupr(TransformedBuffer.GetData(), TransformedBuffer.Len())
21 Возвращает FXxHash64::HashBuffer(TransformedBuffer.GetData(), TransformedBuffer.Len() * sizeof(TCHAR)).Hash
```

<a id="sym-989389"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::FSessionTraceControllerFilterService

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 24 · function

```
UE::TraceTools::FSessionTraceControllerFilterService::FSessionTraceControllerFilterService(TSharedPtr<ITraceController> InTraceController)
```

AST · строки 24–30

```
26 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FSessionTraceControllerFilterService::OnApplyChannelChanges)
28 Записывает в TraceController значение InTraceController
29 Вызывает TraceController->OnStatusReceived().AddRaw(this, &FSessionTraceControllerFilterService::OnTraceStatusUpdated)
```

<a id="sym-989390"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::~FSessionTraceControllerFilterService

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 32 · function

```
UE::TraceTools::FSessionTraceControllerFilterService::~FSessionTraceControllerFilterService()
```

AST · строки 32–36

```
34 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
35 Вызывает TraceController->OnStatusReceived().RemoveAll(this)
```

<a id="sym-989391"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetRootObjects

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 38 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::GetRootObjects(TArray<FTraceObjectInfo> & OutObjects) const
```

AST · строки 38–44

```
40 Перебор — for (auto& Pair : Objects)
42   Вызывает OutObjects.Add(Pair.Value)
```

<a id="sym-989392"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetObject

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 46 · function

```
const FTraceObjectInfo * UE::TraceTools::FSessionTraceControllerFilterService::GetObject(const FString & Name) const
```

AST · строки 46–49

```
48 Возвращает Objects.Find(HashName(Name))
```

<a id="sym-989393"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetChannelsUpdateTimestamp

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 51 · function

```
const FDateTime & UE::TraceTools::FSessionTraceControllerFilterService::GetChannelsUpdateTimestamp() const
```

Границы Ctags · строки 51–54

```
53 Возвращает ChannelsTimestamp
```

<a id="sym-989394"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::SetObjectFilterState

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 56 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::SetObjectFilterState(const FString & InObjectName,const bool bFilterState)
```

AST · строки 56–68

```
58 Если (bFilterState)
60   Вызывает FrameDisabledChannels.Remove(InObjectName)
61   Вызывает FrameEnabledChannels.Add(InObjectName)
63 Иначе
65   Вызывает FrameEnabledChannels.Remove(InObjectName)
66   Вызывает FrameDisabledChannels.Add(InObjectName)
```

<a id="sym-989395"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::UpdateFilterPreset

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 70 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::UpdateFilterPreset(const TSharedPtr<ITraceFilterPreset> Preset,bool IsEnabled)
```

AST · строки 70–92

```
72 Объявляет — TArray<FString> Names;
73 Вызывает Preset->GetAllowlistedNames(Names)
74 Если (IsEnabled)
76   Вызывает FrameEnabledChannels.Append(Names)
78   Перебор — for (const FString& Name : Names)
80     Вызывает FrameDisabledChannels.Remove(Name)
83 Иначе
85   Вызывает FrameDisabledChannels.Append(Names)
87   Перебор — for (const FString& Name : Names)
89     Вызывает FrameEnabledChannels.Remove(Name)
```

<a id="sym-989396"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::DisableAllChannels

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 94 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::DisableAllChannels()
```

AST · строки 94–100

```
96 Перебор — for (auto& ObjectInfo : Objects)
98   Записывает в ObjectInfo.Value.bEnabled значение false
```

<a id="sym-989397"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::OnTraceStatusUpdated

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 102 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::OnTraceStatusUpdated(const FTraceStatus & InStatus,FTraceStatus::EUpdateType InUpdateType,ITraceControllerCommands & Commands)
```

AST · строки 102–149

```
104 Если (!InstanceId.IsValid() || InStatus.InstanceId != InstanceId)
106   Завершает вызов без значения
109 Если (!TraceController->HasAvailableInstance(InstanceId))
111   Завершает вызов без значения
114 Если (EnumHasAnyFlags(InUpdateType, FTraceStatus::EUpdateType::ChannelsDesc) || (EnumHasAnyFlags(InUpdateType, FTraceStatus::EUpdateType::ChannelsStatus)))
117   Вызывает UpdateChannels(InStatus)
120 Если (EnumHasAnyFlags(InUpdateType, FTraceStatus::EUpdateType::Settings))
122   Записывает в Settings значение InStatus.Settings
123   Записывает в bHasSettings значение true
126 Если (EnumHasAnyFlags(InUpdateType, FTraceStatus::EUpdateType::Status))
128   Записывает в TraceEndpoint значение InStatus.Endpoint
129   Записывает в TraceSystemStatus значение InStatus.TraceSystemStatus
131   Записывает в Stats.BytesSentPerSecond значение 0
132   Записывает в Stats.BytesTracedPerSecond значение 0
134   Объявляет — double DeltaTimeSeconds = (InStatus.StatusTimestamp - StatusTimestamp).GetTotalSeconds();
136   Если (DeltaTimeSeconds > 0.0f)
138     Записывает в Stats.BytesSentPerSecond значение FMath::Max(0ull, InStatus.Stats.BytesSent - Stats.StandardStats.BytesSent)
139     Записывает в Stats.BytesSentPerSecond значение (uint64) ((double)Stats.BytesSentPerSecond / DeltaTimeSeconds)
141     Записывает в Stats.BytesTracedPerSecond значение FMath::Max(0ull, InStatus.Stats.BytesTraced - Stats.StandardStats.BytesTraced)
142     Записывает в Stats.BytesTracedPerSecond значение (uint64) ((double)Stats.BytesTracedPerSecond / DeltaTimeSeconds)
145   Записывает в Stats.StandardStats значение InStatus.Stats
146   Записывает в StatusTimestamp значение InStatus.StatusTimestamp
147   Записывает в bHasStats значение true
```

<a id="sym-989398"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::UpdateChannels

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 151 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::UpdateChannels(const FTraceStatus & InStatus)
```

AST · строки 151–198

```
153 Объявляет — const TMap<uint32, FTraceStatus::FChannel>& Channels = InStatus.Channels;
155 Если (Channels.Num())
157   Записывает в bChannelsReceived значение true
160 Объявляет — bool bChanged = bHasPendingChannelChanges || Channels.Num() != Objects.Num();
161 Записывает в bHasPendingChannelChanges значение false
163 Объявляет — TMap<uint64, FTraceObjectInfo> NewObjects;
164 Вызывает NewObjects.Reserve(Channels.Num())
166 Перебор — for (const auto& Entry : Channels)
168   Объявляет — const uint64 Hash = HashName(Entry.Value.Name);
169   Объявляет — FTraceObjectInfo& NewInfo = NewObjects.Add(Hash);
171   Если (!bChanged)
173     Если (const FTraceObjectInfo* Existing = Objects.Find(Hash))
175       Если (Existing->bEnabled != Entry.Value.bEnabled)
177         Записывает в bChanged значение true
180     Иначе
182       Записывает в bChanged значение true
186   Записывает в NewInfo.Name значение Entry.Value.Name
187   Записывает в NewInfo.Description значение Entry.Value.Description
188   Записывает в NewInfo.bEnabled значение Entry.Value.bEnabled
189   Записывает в NewInfo.bReadOnly значение Entry.Value.bReadOnly
190   Записывает в NewInfo.Id значение Entry.Value.Id
193 Если (bChanged)
195   Записывает в ChannelsTimestamp значение FDateTime::Now()
196   Записывает в Objects значение MoveTemp(NewObjects)
```

<a id="sym-989399"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::OnApplyChannelChanges

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 200 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::OnApplyChannelChanges()
```

AST · строки 200–219

```
202 Если (!TraceController->HasAvailableInstance(InstanceId) || !bChannelsReceived)
204   Завершает вызов без значения
207 Если (FrameEnabledChannels.Num() || FrameDisabledChannels.Num())
209   Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.SetChannels(FrameEnabledChannels.Array(), FrameDisabledChannels.Array()); })
214   Вызывает FrameEnabledChannels.Empty()
215   Вызывает FrameDisabledChannels.Empty()
217   Записывает в bHasPendingChannelChanges значение true
```

<a id="sym-989400"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::OnApplyChannelChanges::__anon18a5b0250102

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 210 · function

```
UE::TraceTools::FSessionTraceControllerFilterService::OnApplyChannelChanges::__anon18a5b0250102(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [&]
211 Вызывает Commands.SetChannels(FrameEnabledChannels.Array(), FrameDisabledChannels.Array())
```

<a id="sym-989401"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::HasSettings

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 221 · function

```
bool UE::TraceTools::FSessionTraceControllerFilterService::HasSettings() const
```

AST · строки 221–224

```
223 Возвращает bHasSettings
```

<a id="sym-989402"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetSettings

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 226 · function

```
const FTraceStatus::FSettings & UE::TraceTools::FSessionTraceControllerFilterService::GetSettings() const
```

Границы Ctags · строки 226–229

```
228 Возвращает Settings
```

<a id="sym-989403"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::HasStats

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 231 · function

```
bool UE::TraceTools::FSessionTraceControllerFilterService::HasStats() const
```

AST · строки 231–234

```
233 Возвращает bHasStats
```

<a id="sym-989404"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetStats

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 236 · function

```
const FTraceStats & UE::TraceTools::FSessionTraceControllerFilterService::GetStats() const
```

Границы Ctags · строки 236–239

```
238 Возвращает Stats
```

<a id="sym-989405"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::Reset

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 241 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::Reset()
```

AST · строки 241–251

```
243 Вызывает Objects.Empty(Objects.Num())
245 Записывает в bHasStats значение false
246 Записывает в bHasSettings значение false
247 Вызывает TraceEndpoint.Empty()
248 Записывает в ChannelsTimestamp значение FDateTime()
249 Записывает в StatusTimestamp значение FDateTime()
250 Записывает в bHasPendingChannelChanges значение false
```

<a id="sym-989406"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::SetInstanceId

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 253 · function

```
void UE::TraceTools::FSessionTraceControllerFilterService::SetInstanceId(const FGuid & Id)
```

AST · строки 253–257

```
255 Записывает в InstanceId значение Id
256 Вызывает Reset()
```

<a id="sym-989407"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::HasAvailableInstance

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.cpp, строка 259 · function

```
bool UE::TraceTools::FSessionTraceControllerFilterService::HasAvailableInstance() const
```

AST · строки 259–267

```
261 Если (InstanceId.IsValid())
263   Возвращает TraceController->HasAvailableInstance(InstanceId)
266 Возвращает false
```

<a id="sym-989408"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::FSessionTraceControllerFilterService

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 23 · prototype

```
UE::TraceTools::FSessionTraceControllerFilterService::FSessionTraceControllerFilterService(TSharedPtr<ITraceController> InTraceController)
```

[Разбор связанной реализации](symbols-0990.md#sym-989389)

<a id="sym-989409"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::~FSessionTraceControllerFilterService

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 24 · prototype

```
UE::TraceTools::FSessionTraceControllerFilterService::~FSessionTraceControllerFilterService()
```

[Разбор связанной реализации](symbols-0990.md#sym-989390)

<a id="sym-989410"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetRootObjects

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 27 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::GetRootObjects(TArray<FTraceObjectInfo> & OutObjects) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989391)

Комментарий исходника

```
Begin ISessionTraceFilterService overrides
```

<a id="sym-989411"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetObject

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 28 · prototype

```
const FTraceObjectInfo * UE::TraceTools::FSessionTraceControllerFilterService::GetObject(const FString & Name) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989392)

<a id="sym-989412"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetChannelsUpdateTimestamp

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 30 · prototype

```
const FDateTime & UE::TraceTools::FSessionTraceControllerFilterService::GetChannelsUpdateTimestamp() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989393)

<a id="sym-989413"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::SetObjectFilterState

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 31 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::SetObjectFilterState(const FString & InObjectName,const bool bFilterState)
```

[Разбор связанной реализации](symbols-0990.md#sym-989394)

<a id="sym-989414"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::UpdateFilterPreset

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 32 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::UpdateFilterPreset(const TSharedPtr<ITraceFilterPreset> InPreset,bool IsEnabled)
```

[Разбор связанной реализации](symbols-0990.md#sym-989395)

<a id="sym-989415"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::HasSettings

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 34 · prototype

```
bool UE::TraceTools::FSessionTraceControllerFilterService::HasSettings() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989401)

<a id="sym-989416"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetSettings

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 35 · prototype

```
const FTraceStatus::FSettings & UE::TraceTools::FSessionTraceControllerFilterService::GetSettings() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989402)

<a id="sym-989417"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::HasStats

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 37 · prototype

```
bool UE::TraceTools::FSessionTraceControllerFilterService::HasStats() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989403)

<a id="sym-989418"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetStats

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 38 · prototype

```
const FTraceStats & UE::TraceTools::FSessionTraceControllerFilterService::GetStats() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989404)

<a id="sym-989419"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetTraceEndpoint

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 40 · function

```
const FString & UE::TraceTools::FSessionTraceControllerFilterService::GetTraceEndpoint() const
```

Границы Ctags · строки 40–40

```
40 Возвращает TraceEndpoint
```

<a id="sym-989420"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::GetTraceSystemStatus

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 41 · function

```
FTraceStatus::ETraceSystemStatus UE::TraceTools::FSessionTraceControllerFilterService::GetTraceSystemStatus() const
```

AST · строки 41–41

```
41 Возвращает TraceSystemStatus
```

<a id="sym-989421"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::SetInstanceId

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 43 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::SetInstanceId(const FGuid & Id)
```

[Разбор связанной реализации](symbols-0990.md#sym-989406)

<a id="sym-989422"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::HasAvailableInstance

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 44 · prototype

```
bool UE::TraceTools::FSessionTraceControllerFilterService::HasAvailableInstance() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989407)

<a id="sym-989423"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::OnApplyChannelChanges

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 50 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::OnApplyChannelChanges()
```

[Разбор связанной реализации](symbols-0990.md#sym-989399)

Комментарий исходника

```
Callback at end of engine frame, used to dispatch all enabled/disabled channels
```

<a id="sym-989424"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::DisableAllChannels

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 53 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::DisableAllChannels()
```

[Разбор связанной реализации](symbols-0990.md#sym-989396)

Комментарий исходника

```
Retrieves channels names from provider and marks them all as disabled
```

<a id="sym-989425"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::OnTraceStatusUpdated

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 55 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::OnTraceStatusUpdated(const FTraceStatus & InStatus,FTraceStatus::EUpdateType InUpdateType,ITraceControllerCommands & Commands)
```

[Разбор связанной реализации](symbols-0990.md#sym-989397)

<a id="sym-989426"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::UpdateChannels

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 57 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::UpdateChannels(const FTraceStatus & InStatus)
```

[Разбор связанной реализации](symbols-0990.md#sym-989398)

<a id="sym-989427"></a>

## UE::TraceTools::FSessionTraceControllerFilterService::Reset

Source/Developer/TraceTools/Private/Services/SessionTraceControllerFilterService.h, строка 59 · prototype

```
void UE::TraceTools::FSessionTraceControllerFilterService::Reset()
```

[Разбор связанной реализации](symbols-0990.md#sym-989405)

<a id="sym-989428"></a>

## IMPLEMENT_MODULE

Source/Developer/TraceTools/Private/TraceToolsModule.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FTraceToolsModule,TraceTools)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-989429"></a>

## FTraceToolsModule::StartupModule

Source/Developer/TraceTools/Private/TraceToolsModule.cpp, строка 17 · function

```
void FTraceToolsModule::StartupModule()
```

AST · строки 17–24

```
19 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/TraceTools"))
21 Вызывает UE::TraceTools::FTraceToolsStyle::Initialize()
23 Записывает в TraceFiltersIni значение GEngineIni
```

<a id="sym-989430"></a>

## FTraceToolsModule::ShutdownModule

Source/Developer/TraceTools/Private/TraceToolsModule.cpp, строка 26 · function

```
void FTraceToolsModule::ShutdownModule()
```

AST · строки 26–31

```
28 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/TraceTools"))
30 Вызывает UE::TraceTools::FTraceToolsStyle::Shutdown()
```

<a id="sym-989431"></a>

## FTraceToolsModule::CreateTraceControlWidget

Source/Developer/TraceTools/Private/TraceToolsModule.cpp, строка 33 · function

```
TSharedRef<SWidget> FTraceToolsModule::CreateTraceControlWidget(TSharedPtr<ITraceController> InTraceController)
```

AST · строки 33–37

```
35 Возвращает SNew(UE::TraceTools::STraceControl, InTraceController) .AutoDetectSelectedSession(true)
```

<a id="sym-989432"></a>

## FTraceToolsModule::CreateTraceControlWidget

Source/Developer/TraceTools/Private/TraceToolsModule.cpp, строка 39 · function

```
TSharedRef<SWidget> FTraceToolsModule::CreateTraceControlWidget(TSharedPtr<ITraceController> InTraceController,FGuid InstanceId)
```

AST · строки 39–45

```
41 Объявляет — TSharedRef<UE::TraceTools::STraceControl> TraceControlWidget = SNew(UE::TraceTools::STraceControl, InTraceController);
42 Вызывает TraceControlWidget->SetInstanceId(InstanceId)
44 Возвращает TraceControlWidget
```

<a id="sym-989433"></a>

## FTraceToolsModule::SetTraceControlWidgetInstanceId

Source/Developer/TraceTools/Private/TraceToolsModule.cpp, строка 47 · function

```
void FTraceToolsModule::SetTraceControlWidgetInstanceId(TSharedRef<SWidget> Widget,FGuid InstanceId)
```

AST · строки 47–51

```
49 Объявляет — TSharedRef<UE::TraceTools::STraceControl> TraceControl = StaticCastSharedRef<UE::TraceTools::STraceControl>(Widget);
50 Вызывает TraceControl->SetInstanceId(InstanceId)
```

<a id="sym-989434"></a>

## FTraceToolsModule::StartupModule

Source/Developer/TraceTools/Private/TraceToolsModule.h, строка 17 · prototype

```
void FTraceToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0990.md#sym-989429)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-989435"></a>

## FTraceToolsModule::ShutdownModule

Source/Developer/TraceTools/Private/TraceToolsModule.h, строка 18 · prototype

```
void FTraceToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0990.md#sym-989430)

<a id="sym-989436"></a>

## FTraceToolsModule::CreateTraceControlWidget

Source/Developer/TraceTools/Private/TraceToolsModule.h, строка 20 · prototype

```
TSharedRef<SWidget> FTraceToolsModule::CreateTraceControlWidget(TSharedPtr<ITraceController> InTraceController)
```

[Разбор связанной реализации](symbols-0990.md#sym-989431)

<a id="sym-989437"></a>

## FTraceToolsModule::CreateTraceControlWidget

Source/Developer/TraceTools/Private/TraceToolsModule.h, строка 21 · prototype

```
TSharedRef<SWidget> FTraceToolsModule::CreateTraceControlWidget(TSharedPtr<ITraceController> InTraceController,FGuid InstanceId)
```

[Разбор связанной реализации](symbols-0990.md#sym-989432)

<a id="sym-989438"></a>

## FTraceToolsModule::SetTraceControlWidgetInstanceId

Source/Developer/TraceTools/Private/TraceToolsModule.h, строка 23 · prototype

```
void FTraceToolsModule::SetTraceControlWidgetInstanceId(TSharedRef<SWidget> Widget,FGuid InstanceId)
```

[Разбор связанной реализации](symbols-0990.md#sym-989433)

<a id="sym-989439"></a>

## UE::TraceTools::FTraceToolsStyle::Initialize

Source/Developer/TraceTools/Private/TraceToolsStyle.cpp, строка 47 · function

```
void UE::TraceTools::FTraceToolsStyle::Initialize()
```

AST · строки 47–206

```
49 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/TraceTools"))
52 Если ( StyleSet.IsValid() )
54   Завершает вызов без значения
57 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("TraceToolsStyle") )
59 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
60 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
62 Вызывает StyleSet->Set("EventFilter.GroupBorder", new BOX_BRUSH("Common/GroupBorder", FMargin(4.0f / 16.0f)))
64 Записывает в NormalText значение FTextBlockStyle() .SetFont(DEFAULT_FONT("Regular", FCoreStyle::RegularTextSize)) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor(FLinearColor(0.02f, 0.3f, 0.0f)) .SetHighlightShape(BOX_BRUSH("Common/TextBlockHighlightShape", FMargin(3.f / 8.f)))
74 Вызывает StyleSet->Set("EventFilter.EnginePreset", FLinearColor(0.728f, 0.364f, 0.003f))
75 Вызывает StyleSet->Set("EventFilter.SharedPreset", FLinearColor(0.003f, 0.364f, 0.728f))
76 Вызывает StyleSet->Set("EventFilter.LocalPreset", FLinearColor(0.003f, 0.728f, 0.364f))
81 Вызывает StyleSet->Set("EventFilter.State.Enabled", new IMAGE_BRUSH("Common/CheckBox_Checked", Icon16x16))
82 Вызывает StyleSet->Set("EventFilter.State.Enabled_Hovered", new IMAGE_BRUSH("Common/CheckBox_Checked_Hovered", Icon16x16))
84 Вызывает StyleSet->Set("EventFilter.State.Disabled", new IMAGE_BRUSH("Common/CheckBox", Icon16x16))
85 Вызывает StyleSet->Set("EventFilter.State.Disabled_Hovered", new IMAGE_BRUSH("Common/CheckBox_Hovered", Icon16x16))
87 Вызывает StyleSet->Set("EventFilter.State.Pending", new IMAGE_BRUSH("Common/CheckBox_Undetermined", Icon16x16))
88 Вызывает StyleSet->Set("EventFilter.State.Pending_Hovered", new IMAGE_BRUSH("Common/CheckBox_Undetermined_Hovered", Icon16x16))
90 Вызывает StyleSet->Set("EventFilter.TabIcon", new IMAGE_BRUSH_SVG("Starship/Common/TraceDataFiltering", Icon16x16))
93 Объявляет — FButtonStyle Button = FButtonStyle() .SetNormal(BOX_BRUSH("Common/Button", FVector2D(32, 32), 8.0f / 32.0f)) .SetHovered(BOX_BRUSH("Common/Button_Hovered", FVector2D(32, 32), 8.0f / 32.0f)) .SetPressed(BOX_BRUSH("Common/Button_Pressed", FVector2D(32, 32), 8.0f / 32.0f)) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
100 Вызывает StyleSet->Set("ToggleButton", FButtonStyle(Button) .SetNormal(FSlateNoResource()) .SetHovered(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.701f, 0.225f, 0.003f))) .SetPressed(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.701f, 0.225f, 0.003f))) )
106 Объявляет — FComboButtonStyle ToolbarComboButton = FComboButtonStyle() .SetButtonStyle(StyleSet->GetWidgetStyle<FButtonStyle>("ToggleButton")) .SetDownArrowImage(IMAGE_BRUSH("Common/ShadowComboArrow", Icon8x8)) .SetMenuBorderBrush(BOX_BRUSH("Old/Menu_Background", FMargin(8.0f / 64.0f))) .SetMenuBorderPadding(FMargin(0.0f));
111 Вызывает StyleSet->Set("EventFilter.ComboButton", ToolbarComboButton)
113 Вызывает StyleSet->Set("EventFilter.TextStyle", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 9)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.9f)) .SetShadowOffset(FVector2D(1, 1)) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)))
121 Объявляет — FToolBarStyle TraceControlToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
123 Вызывает TraceControlToolbarStyle.SetBackgroundPadding(FMargin(4.0f, 4.0f))
124 Вызывает TraceControlToolbarStyle.SetBlockPadding(FMargin(2.0f, 2.0f))
125 Вызывает TraceControlToolbarStyle.SetButtonPadding(FMargin(2.0f, 2.0f))
126 Вызывает TraceControlToolbarStyle.SetCheckBoxPadding(FMargin(2.0f, 2.0f))
127 Вызывает TraceControlToolbarStyle.SetComboButtonPadding(FMargin(2.0f, 2.0f))
128 Вызывает TraceControlToolbarStyle.SetIndentedBlockPadding(FMargin(2.0f, 2.0f))
129 Вызывает TraceControlToolbarStyle.SetLabelPadding(FMargin(2.0f, 2.0f))
131 Вызывает TraceControlToolbarStyle.ToggleButton.SetPadding(FMargin(2.0f, 2.0f))
133 Вызывает TraceControlToolbarStyle.ButtonStyle.SetNormalPadding(FMargin(6.0f, 2.0f, 4.0f, 2.0f))
134 Вызывает TraceControlToolbarStyle.ButtonStyle.SetPressedPadding(FMargin(6.0f, 2.0f, 4.0f, 2.0f))
136 Вызывает TraceControlToolbarStyle.IconSize.Set(20.0f, 20.0f)
138 Вызывает StyleSet->Set("TraceControlToolbar", TraceControlToolbarStyle)
140 Вызывает StyleSet->Set("TraceControlToolbar.MinUniformToolbarSize", 40.0f)
141 Вызывает StyleSet->Set("TraceControlToolbar.MaxUniformToolbarSize", 40.0f)
146 Объявляет — const FCheckBoxStyle FilterButtonCheckBoxStyle = FCheckBoxStyle() .SetUncheckedImage(IMAGE_BRUSH("ContentBrowser/FilterUnchecked", FVector2D(10.0f, 20.0f))) .SetUncheckedHoveredImage(IMAGE_BRUSH("ContentBrowser/FilterUnchecked", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetUncheckedPressedImage(IMAGE_BRUSH("ContentBrowser/FilterUnchecked", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedImage(IMAGE_BRUSH("ContentBrowser/FilterChecked", FVector2D(10.0f, 20.0f))) .SetCheckedHoveredImage(IMAGE_BRUSH("ContentBrowser/FilterChecked", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))) .SetCheckedPressedImage(IMAGE_BRUSH("ContentBrowser/FilterChecked", FVector2D(10.0f, 20.0f), FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)));
154 Вызывает StyleSet->Set("FilterPresets.FilterButton", FilterButtonCheckBoxStyle)
156 Вызывает StyleSet->Set("FilterPresets.FilterNameFont", DEFAULT_FONT("Regular", 10))
157 Вызывает StyleSet->Set("FilterPresets.FilterButtonBorder", new BOX_BRUSH("Common/RoundedSelection_16x", FMargin(4.0f / 16.0f)))
159 Вызывает StyleSet->Set("FilterPresets.TableBackground", new BOX_BRUSH("Common/TableViewMajorColumn", FMargin(4.0f / 16.0f)))
160 Вызывает StyleSet->Set("FilterPresets.SessionWarningBorder", new BOX_BRUSH("Common/GroupBorder", FMargin(4.0f / 16.0f)))
161 Вызывает StyleSet->Set("FilterPresets.BackgroundBorder", new BOX_BRUSH("Common/DarkGroupBorder", FMargin(4.0f / 16.0f)))
162 Вызывает StyleSet->Set("FilterPresets.WarningIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/alert-circle", Icon40x40, FStyleColors::Warning))
164 Вызывает StyleSet->Set("FontAwesome.9", REGULAR_ICON_FONT(9))
166 Вызывает StyleSet->Set("TraceControl.StartTrace", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TraceStart", Icon40x40))
167 Вызывает StyleSet->Set("TraceControl.StartTrace.Small", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TraceStart", Icon20x20))
169 Вызывает StyleSet->Set("TraceControl.PauseTrace", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TracePause", Icon40x40))
170 Вызывает StyleSet->Set("TraceControl.PauseTrace.Small", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TracePause", Icon20x20))
172 Вызывает StyleSet->Set("TraceControl.ResumeTrace", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TraceResume", Icon40x40))
173 Вызывает StyleSet->Set("TraceControl.ResumeTrace.Small", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TraceResume", Icon20x20))
175 Вызывает StyleSet->Set("TraceControl.TraceSnapshot", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TraceSnapshot", Icon40x40))
176 Вызывает StyleSet->Set("TraceControl.TraceSnapshot.Small", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TraceSnapshot", Icon20x20))
178 Вызывает StyleSet->Set("TraceControl.SetTraceTargetServer", new CORE_IMAGE_BRUSH_SVG("Starship/Common/server", Icon40x40))
179 Вызывает StyleSet->Set("TraceControl.SetTraceTargetServer.Small", new CORE_IMAGE_BRUSH_SVG("Starship/Common/server", Icon20x20))
181 Вызывает StyleSet->Set("TraceControl.SetTraceTargetFile", new CORE_IMAGE_BRUSH_SVG("Starship/Common/file", Icon40x40))
182 Вызывает StyleSet->Set("TraceControl.SetTraceTargetFile.Small", new CORE_IMAGE_BRUSH_SVG("Starship/Common/file", Icon20x20))
184 Вызывает StyleSet->Set("TraceControl.TraceScreenshot", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/HighResolutionScreenshot", Icon40x40))
185 Вызывает StyleSet->Set("TraceControl.TraceScreenshot.Small", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/HighResolutionScreenshot", Icon20x20))
187 Вызывает StyleSet->Set("TraceControl.TraceBookmark", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/Bookmarks", Icon40x40))
188 Вызывает StyleSet->Set("TraceControl.TraceBookmark.Small", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/Bookmarks", Icon20x20))
190 Вызывает StyleSet->Set("TraceControl.ToggleStatNamedEvents", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/Statistics", Icon40x40))
191 Вызывает StyleSet->Set("TraceControl.ToggleStatNamedEvents.Small", new CORE_IMAGE_BRUSH_SVG("../Editor/Slate/Starship/Common/Statistics", Icon20x20))
193 Вызывает StyleSet->Set("ToggleTraceButton.RecordTraceCenter.StatusBar", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/RecordTraceCenter", Icon16x16))
194 Вызывает StyleSet->Set("ToggleTraceButton.RecordTraceOutline.StatusBar", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/RecordTraceOutline", Icon16x16))
195 Вызывает StyleSet->Set("ToggleTraceButton.RecordTraceRecording.StatusBar", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/RecordTraceRecording", Icon16x16))
196 Вызывает StyleSet->Set("ToggleTraceButton.TraceStop.StatusBar", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TraceStop", Icon16x16, FStyleColors::Error))
198 Вызывает StyleSet->Set("ToggleTraceButton.RecordTraceCenter.SlimToolbar", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/RecordTraceCenter", Icon20x20))
199 Вызывает StyleSet->Set("ToggleTraceButton.RecordTraceOutline.SlimToolbar", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/RecordTraceOutline", Icon20x20))
200 Вызывает StyleSet->Set("ToggleTraceButton.RecordTraceRecording.SlimToolbar", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/RecordTraceRecording", Icon20x20))
201 Вызывает StyleSet->Set("ToggleTraceButton.TraceStop.SlimToolbar", new CORE_IMAGE_BRUSH_SVG("Starship/Insights/TraceTools/TraceStop", Icon20x20, FStyleColors::Error))
203 Вызывает StyleSet->Set("TraceStatistics.CopyEndpoint", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Copy", FVector2D(10.0f, 10.0f)))
205 Вызывает FSlateStyleRegistry::RegisterSlateStyle( *StyleSet.Get() )
```

<a id="sym-989440"></a>

## UE::TraceTools::FTraceToolsStyle::Shutdown

Source/Developer/TraceTools/Private/TraceToolsStyle.cpp, строка 211 · function

```
void UE::TraceTools::FTraceToolsStyle::Shutdown()
```

AST · строки 211–219

```
213 Если ( StyleSet.IsValid() )
215   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *StyleSet.Get() )
216   Вызывает ensure( StyleSet.IsUnique() )
217   Вызывает StyleSet.Reset()
```

<a id="sym-989441"></a>

## UE::TraceTools::FTraceToolsStyle::Get

Source/Developer/TraceTools/Private/TraceToolsStyle.cpp, строка 221 · function

```
const ISlateStyle & UE::TraceTools::FTraceToolsStyle::Get()
```

Границы Ctags · строки 221–224

```
223 Возвращает *( StyleSet.Get() )
```

<a id="sym-989442"></a>

## UE::TraceTools::FTraceToolsStyle::GetStyleSetName

Source/Developer/TraceTools/Private/TraceToolsStyle.cpp, строка 226 · function

```
const FName & UE::TraceTools::FTraceToolsStyle::GetStyleSetName()
```

Возвращает результат StyleSet->GetStyleSetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 226–229

```
228 Возвращает StyleSet->GetStyleSetName()
```

<a id="sym-989443"></a>

## UE::TraceTools::FTraceToolsStyle::Initialize

Source/Developer/TraceTools/Private/TraceToolsStyle.h, строка 16 · prototype

```
void UE::TraceTools::FTraceToolsStyle::Initialize()
```

[Разбор связанной реализации](symbols-0990.md#sym-989439)

<a id="sym-989444"></a>

## UE::TraceTools::FTraceToolsStyle::Shutdown

Source/Developer/TraceTools/Private/TraceToolsStyle.h, строка 17 · prototype

```
void UE::TraceTools::FTraceToolsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0990.md#sym-989440)

<a id="sym-989445"></a>

## UE::TraceTools::FTraceToolsStyle::Get

Source/Developer/TraceTools/Private/TraceToolsStyle.h, строка 19 · prototype

```
const ISlateStyle & UE::TraceTools::FTraceToolsStyle::Get()
```

[Разбор связанной реализации](symbols-0990.md#sym-989441)

<a id="sym-989446"></a>

## UE::TraceTools::FTraceToolsStyle::GetStyleSetName

Source/Developer/TraceTools/Private/TraceToolsStyle.h, строка 20 · prototype

```
const FName & UE::TraceTools::FTraceToolsStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0990.md#sym-989442)

<a id="sym-989447"></a>

## UE::TraceTools::FTraceToolsStyle::GetBrush

Source/Developer/TraceTools/Private/TraceToolsStyle.h, строка 21 · function

```
const FSlateBrush * UE::TraceTools::FTraceToolsStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleSet->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает StyleSet->GetBrush(PropertyName, Specifier)
```

<a id="sym-989448"></a>

## UE::TraceTools::SFilterPreset::~SFilterPreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 18 · function

```
UE::TraceTools::SFilterPreset::~SFilterPreset()
```

AST · строки 18–24

```
20 Если (IsHovered())
22   Вызывает OnHighlightPreset.ExecuteIfBound(nullptr)
```

<a id="sym-989449"></a>

## UE::TraceTools::SFilterPreset::Construct

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 26 · function

```
void UE::TraceTools::SFilterPreset::Construct(const FArguments & InArgs)
```

AST · строки 26–92

```
28 Записывает в bEnabled значение false
29 Записывает в bHighlighted значение false
30 Записывает в OnPresetChanged значение InArgs._OnPresetChanged
31 Записывает в OnRequestRemove значение InArgs._OnRequestRemove
32 Записывает в OnRequestEnableOnly значение InArgs._OnRequestEnableOnly
33 Записывает в OnRequestEnableAll значение InArgs._OnRequestEnableAll
34 Записывает в OnRequestDisableAll значение InArgs._OnRequestDisableAll
35 Записывает в OnRequestRemoveAll значение InArgs._OnRequestRemoveAll
36 Записывает в OnRequestDelete значение InArgs._OnRequestDelete
37 Записывает в OnRequestSave значение InArgs._OnRequestSave
38 Записывает в OnHighlightPreset значение InArgs._OnHighlightPreset
40 Записывает в FilterPreset значение InArgs._FilterPreset
42 Объявляет — const FName ColorName = [this]() { if (FilterPreset->CanDelete()) { // User preset if (FilterPreset->IsLocal()) { return FName("EventFilter.LocalPreset"); } return FName("EventFilter.SharedPreset"); } // Engine preset return FName("EventFilter.EnginePreset"); }();
59 Записывает в FilterColor значение FTraceToolsStyle::Get().GetColor(ColorName)
61 Операция — ChildSlot [ SNew(SBorder) .Padding(0) .BorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 0.2f)) .BorderImage(FTraceToolsStyle::GetBrush("FilterPresets.FilterButtonBorder")) [ SAssignNew(ToggleButtonPtr, SFilterPresetCheckBox) .Style(FTraceToolsStyle::Get(), "FilterPresets.FilterButton") .Padding(this, &SFilterPreset::GetNameLabelPadding) .IsChecked(this, &SFilterPreset::IsChecked) .OnCheckStateChanged(this, &SFilterPreset::PresetToggled) .OnGetMenuContent(this, &SFilterPreset::GetRightClickMenuContent) .ForegroundColor(this, &SFilterPreset::GetPresetForegroundColor) [ SNew(STextBlock) .ColorAndOpacity(this, &SFilterPreset::GetNameLabelColorAndOpacity) .Font(FTraceToolsStyle::Get().GetFontStyle("FilterPresets.FilterNameFont")) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &SFilterPreset::GetPresetName) ] ] ]
85 Вызывает ToggleButtonPtr->SetOnFilterCtrlClicked(FOnClicked::CreateSP(this, &SFilterPreset::FilterCtrlClicked))
86 Вызывает ToggleButtonPtr->SetOnFilterAltClicked(FOnClicked::CreateSP(this, &SFilterPreset::FilterAltClicked))
87 Вызывает ToggleButtonPtr->SetOnFilterDoubleClicked(FOnClicked::CreateSP(this, &SFilterPreset::FilterDoubleClicked))
88 Вызывает ToggleButtonPtr->SetOnFilterMiddleButtonClicked(FOnClicked::CreateSP(this, &SFilterPreset::FilterMiddleButtonClicked))
90 Объявляет — TAttribute<FText> Attribute = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SFilterPreset::GetToolTipText));
91 Вызывает ToggleButtonPtr->SetToolTipText(Attribute)
```

<a id="sym-989450"></a>

## UE::TraceTools::SFilterPreset::Construct::__anona7758a960102

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 43 · function

```
UE::TraceTools::SFilterPreset::Construct::__anona7758a960102()
```

Лямбда AST · строки 43–57

```
42 Захват лямбды — [this]
44 Если (FilterPreset->CanDelete())
47   Если (FilterPreset->IsLocal())
49     Возвращает FName("EventFilter.LocalPreset")
52   Возвращает FName("EventFilter.SharedPreset")
56 Возвращает FName("EventFilter.EnginePreset")
```

<a id="sym-989451"></a>

## UE::TraceTools::SFilterPreset::SetEnabled

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 94 · function

```
void UE::TraceTools::SFilterPreset::SetEnabled(bool InEnabled)
```

AST · строки 94–101

```
96 Если (InEnabled != bEnabled)
98   Записывает в bEnabled значение InEnabled
99   Вызывает OnPresetChanged.ExecuteIfBound(*this)
```

<a id="sym-989452"></a>

## UE::TraceTools::SFilterPreset::IsEnabled

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 103 · function

```
bool UE::TraceTools::SFilterPreset::IsEnabled() const
```

AST · строки 103–106

```
105 Возвращает bEnabled
```

<a id="sym-989453"></a>

## UE::TraceTools::SFilterPreset::MarkAsEnabled

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 108 · function

```
void UE::TraceTools::SFilterPreset::MarkAsEnabled(bool InEnabled)
```

Выполняет присваивание bEnabled из InEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в bEnabled значение InEnabled
```

<a id="sym-989454"></a>

## UE::TraceTools::SFilterPreset::GetFilterPreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 113 · function

```
const TSharedPtr<ITraceFilterPreset> & UE::TraceTools::SFilterPreset::GetFilterPreset() const
```

Границы Ctags · строки 113–116

```
115 Возвращает FilterPreset
```

<a id="sym-989455"></a>

## UE::TraceTools::SFilterPreset::OnMouseLeave

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 118 · function

```
void UE::TraceTools::SFilterPreset::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 118–128

```
120 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
122 Если (bHighlighted)
124   Вызывает OnHighlightPreset.ExecuteIfBound(nullptr)
127 Записывает в bHighlighted значение false
```

<a id="sym-989456"></a>

## UE::TraceTools::SFilterPreset::OnMouseMove

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 130 · function

```
FReply UE::TraceTools::SFilterPreset::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 130–143

```
132 Если (IsHovered())
134   Объявляет — const bool bWasHighlighted = bHighlighted;
135   Записывает в bHighlighted значение MouseEvent.IsControlDown()
136   Если (bHighlighted || bWasHighlighted)
138     Вызывает OnHighlightPreset.ExecuteIfBound(bHighlighted ? FilterPreset : nullptr)
142 Возвращает SCompoundWidget::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-989457"></a>

## UE::TraceTools::SFilterPreset::PresetToggled

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 145 · function

```
void UE::TraceTools::SFilterPreset::PresetToggled(ECheckBoxState NewState)
```

Передаёт управление SetEnabled с аргументами NewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает SetEnabled(NewState == ECheckBoxState::Checked)
```

<a id="sym-989458"></a>

## UE::TraceTools::SFilterPreset::FilterCtrlClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 150 · function

```
FReply UE::TraceTools::SFilterPreset::FilterCtrlClicked()
```

AST · строки 150–154

```
152 Вызывает OnRequestEnableAll.ExecuteIfBound()
153 Возвращает FReply::Handled()
```

<a id="sym-989459"></a>

## UE::TraceTools::SFilterPreset::FilterAltClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 156 · function

```
FReply UE::TraceTools::SFilterPreset::FilterAltClicked()
```

AST · строки 156–160

```
158 Вызывает OnRequestDisableAll.ExecuteIfBound()
159 Возвращает FReply::Handled()
```

<a id="sym-989460"></a>

## UE::TraceTools::SFilterPreset::FilterDoubleClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 162 · function

```
FReply UE::TraceTools::SFilterPreset::FilterDoubleClicked()
```

AST · строки 162–168

```
165 Вызывает OnRequestDisableAll.ExecuteIfBound()
166 Вызывает SetEnabled(true)
167 Возвращает FReply::Handled()
```

<a id="sym-989461"></a>

## UE::TraceTools::SFilterPreset::FilterMiddleButtonClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 170 · function

```
FReply UE::TraceTools::SFilterPreset::FilterMiddleButtonClicked()
```

AST · строки 170–174

```
172 Вызывает RemovePreset()
173 Возвращает FReply::Handled()
```

<a id="sym-989462"></a>

## UE::TraceTools::SFilterPreset::GetToolTipText

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 176 · function

```
FText UE::TraceTools::SFilterPreset::GetToolTipText() const
```

AST · строки 176–179

```
178 Возвращает bHighlighted ? FilterPreset->GetDescription() : FText::Format(LOCTEXT("FilterPresetTooltipText", "{0}\nHold CTRL to highlight allowlisted items."), FilterPreset->GetDescription())
```

<a id="sym-989463"></a>

## UE::TraceTools::SFilterPreset::GetRightClickMenuContent

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 181 · function

```
TSharedRef<SWidget> UE::TraceTools::SFilterPreset::GetRightClickMenuContent()
```

AST · строки 181–253

```
183 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, NULL);
185 Вызывает MenuBuilder.BeginSection("PresetOptions", LOCTEXT("FilterContextHeading", "Preset Options"))
187 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("RemovePreset", "Remove: {0}"), GetPresetName()), LOCTEXT("RemovePresetTooltip", "Remove this preset from the list. It can be added again in the presets menu."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilterPreset::RemovePreset)) )
194 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("EnableOnlyThisPreset", "Enable this only: {0}"), GetPresetName()), LOCTEXT("EnableOnlyThisPresetTooltip", "Enable only this prest from the list."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilterPreset::EnableOnly)) )
202 Вызывает MenuBuilder.EndSection()
204 Вызывает MenuBuilder.BeginSection("PresetBulkOptions", LOCTEXT("BulkFilterContextHeading", "Bulk Preset Options"))
206 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableAllPresets", "Enable All Presets"), LOCTEXT("EnableAllPresetsTooltip", "Enables all presets."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilterPreset::EnableAllPresets)) )
213 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisableAllPresets", "Disable All Presets"), LOCTEXT("DisableAllPresetsTooltip", "Disables all active presets."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilterPreset::DisableAllPresets)) )
220 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveAllPresets", "Remove All Presets"), LOCTEXT("RemoveAllPresetsTooltip", "Removes all presets from the list."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilterPreset::RemoveAllPresets)) )
227 Вызывает MenuBuilder.EndSection()
230 Вызывает MenuBuilder.BeginSection("UserPresetOptions", LOCTEXT("UserPresetsContextHeading", "User Presets"))
232 Если (FilterPreset->CanDelete())
234   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("DeletePreset", "Delete User Preset: {0}"), GetPresetName()), LOCTEXT("DeleteFilterTooltip", "Deletes this User Preset."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilterPreset::DeletePreset)) )
241   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("SavePreset", "Save User Preset: {0}"), GetPresetName()), LOCTEXT("SaveFilterTooltip", "Saves the currently filtering state as the selected User Preset."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilterPreset::SavePreset)) )
249 Вызывает MenuBuilder.EndSection()
252 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-989464"></a>

## UE::TraceTools::SFilterPreset::RemovePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 255 · function

```
void UE::TraceTools::SFilterPreset::RemovePreset()
```

AST · строки 255–259

```
257 Объявляет — TSharedRef<SFilterPreset> Self = SharedThis(this);
258 Вызывает OnRequestRemove.ExecuteIfBound(Self)
```

<a id="sym-989465"></a>

## UE::TraceTools::SFilterPreset::EnableOnly

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 261 · function

```
void UE::TraceTools::SFilterPreset::EnableOnly()
```

AST · строки 261–265

```
263 Объявляет — TSharedRef<SFilterPreset> Self = SharedThis(this);
264 Вызывает OnRequestEnableOnly.ExecuteIfBound(Self)
```

<a id="sym-989466"></a>

## UE::TraceTools::SFilterPreset::EnableAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 267 · function

```
void UE::TraceTools::SFilterPreset::EnableAllPresets()
```

Передаёт управление OnRequestEnableAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает OnRequestEnableAll.ExecuteIfBound()
```

<a id="sym-989467"></a>

## UE::TraceTools::SFilterPreset::DisableAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 272 · function

```
void UE::TraceTools::SFilterPreset::DisableAllPresets()
```

Передаёт управление OnRequestDisableAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает OnRequestDisableAll.ExecuteIfBound()
```

<a id="sym-989468"></a>

## UE::TraceTools::SFilterPreset::RemoveAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 277 · function

```
void UE::TraceTools::SFilterPreset::RemoveAllPresets()
```

Передаёт управление OnRequestRemoveAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает OnRequestRemoveAll.ExecuteIfBound()
```

<a id="sym-989469"></a>

## UE::TraceTools::SFilterPreset::SavePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 282 · function

```
void UE::TraceTools::SFilterPreset::SavePreset()
```

AST · строки 282–286

```
284 Объявляет — TSharedRef<SFilterPreset> Self = SharedThis(this);
285 Вызывает OnRequestSave.ExecuteIfBound(Self)
```

<a id="sym-989470"></a>

## UE::TraceTools::SFilterPreset::DeletePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 288 · function

```
void UE::TraceTools::SFilterPreset::DeletePreset()
```

AST · строки 288–292

```
290 Объявляет — TSharedRef<SFilterPreset> Self = SharedThis(this);
291 Вызывает OnRequestDelete.ExecuteIfBound(Self)
```

<a id="sym-989471"></a>

## UE::TraceTools::SFilterPreset::IsChecked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 294 · function

```
ECheckBoxState UE::TraceTools::SFilterPreset::IsChecked() const
```

Выбирает возвращаемое выражение по условию bEnabled. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 294–297

```
296 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-989472"></a>

## UE::TraceTools::SFilterPreset::GetPresetForegroundColor

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 299 · function

```
FSlateColor UE::TraceTools::SFilterPreset::GetPresetForegroundColor() const
```

AST · строки 299–302

```
301 Возвращает IsChecked() == ECheckBoxState::Checked ? FilterColor : FLinearColor::White
```

<a id="sym-989473"></a>

## UE::TraceTools::SFilterPreset::GetNameLabelPadding

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 304 · function

```
FMargin UE::TraceTools::SFilterPreset::GetNameLabelPadding() const
```

AST · строки 304–307

```
306 Возвращает ToggleButtonPtr->IsPressed() ? FMargin(3, 2, 4, 0) : FMargin(3, 1, 4, 1)
```

<a id="sym-989474"></a>

## UE::TraceTools::SFilterPreset::GetNameLabelColorAndOpacity

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 309 · function

```
FSlateColor UE::TraceTools::SFilterPreset::GetNameLabelColorAndOpacity() const
```

AST · строки 309–313

```
311 Объявляет — const float DimFactor = 0.75f;
312 Возвращает IsHovered() ? FLinearColor(DimFactor, DimFactor, DimFactor, 1.0f) : FLinearColor::White
```

<a id="sym-989475"></a>

## UE::TraceTools::SFilterPreset::GetPresetName

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.cpp, строка 315 · function

```
FText UE::TraceTools::SFilterPreset::GetPresetName() const
```

AST · строки 315–325

```
317 Объявляет — FText PresetDisplayText = FilterPreset->GetDisplayText();
319 Если (PresetDisplayText.IsEmpty())
321   Записывает в PresetDisplayText значение LOCTEXT("UnknownPresetName", "???")
324 Возвращает PresetDisplayText
```

<a id="sym-989476"></a>

## UE::TraceTools::DECLARE_DELEGATE_OneParam

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 14 · prototype

```
UE::TraceTools::DECLARE_DELEGATE_OneParam(FOnPresetChanged,const class SFilterPreset &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPresetChanged,const class SFilterPreset &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-989477"></a>

## UE::TraceTools::SFilterPresetCheckBox::SetOnFilterCtrlClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 21 · function

```
void UE::TraceTools::SFilterPresetCheckBox::SetOnFilterCtrlClicked(const FOnClicked & NewFilterCtrlClicked)
```

Выполняет присваивание OnFilterCtrlClicked из NewFilterCtrlClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в OnFilterCtrlClicked значение NewFilterCtrlClicked
```

<a id="sym-989478"></a>

## UE::TraceTools::SFilterPresetCheckBox::SetOnFilterAltClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 26 · function

```
void UE::TraceTools::SFilterPresetCheckBox::SetOnFilterAltClicked(const FOnClicked & NewFilteAltClicked)
```

Выполняет присваивание OnFilterAltClicked из NewFilteAltClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в OnFilterAltClicked значение NewFilteAltClicked
```

<a id="sym-989479"></a>

## UE::TraceTools::SFilterPresetCheckBox::SetOnFilterDoubleClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 31 · function

```
void UE::TraceTools::SFilterPresetCheckBox::SetOnFilterDoubleClicked(const FOnClicked & NewFilterDoubleClicked)
```

Выполняет присваивание OnFilterDoubleClicked из NewFilterDoubleClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в OnFilterDoubleClicked значение NewFilterDoubleClicked
```

<a id="sym-989480"></a>

## UE::TraceTools::SFilterPresetCheckBox::SetOnFilterMiddleButtonClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 36 · function

```
void UE::TraceTools::SFilterPresetCheckBox::SetOnFilterMiddleButtonClicked(const FOnClicked & NewFilterMiddleButtonClicked)
```

Выполняет присваивание OnFilterMiddleButtonClicked из NewFilterMiddleButtonClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в OnFilterMiddleButtonClicked значение NewFilterMiddleButtonClicked
```

<a id="sym-989481"></a>

## UE::TraceTools::SFilterPresetCheckBox::OnMouseButtonDoubleClick

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 41 · function

```
FReply UE::TraceTools::SFilterPresetCheckBox::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 41–52

```
44 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && OnFilterDoubleClicked.IsBound())
46   Возвращает OnFilterDoubleClicked.Execute()
48 Иначе
50   Возвращает SCheckBox::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-989482"></a>

## UE::TraceTools::SFilterPresetCheckBox::OnMouseButtonUp

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 54 · function

```
FReply UE::TraceTools::SFilterPresetCheckBox::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 54–74

```
56 Вызывает SCheckBox::OnMouseButtonUp(InMyGeometry, InMouseEvent)
58 Если (InMouseEvent.IsControlDown() && OnFilterCtrlClicked.IsBound())
60   Возвращает OnFilterCtrlClicked.Execute()
62 Иначе
62   Если (InMouseEvent.IsAltDown() && OnFilterAltClicked.IsBound())
64     Возвращает OnFilterAltClicked.Execute()
66   Иначе
66     Если (InMouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OnFilterMiddleButtonClicked.IsBound())
68       Возвращает OnFilterMiddleButtonClicked.Execute()
70     Иначе
72       Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-989483"></a>

## UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 89 · prototype

```
UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam(FOnRequestRemove,const TSharedRef<SFilterPreset> &)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRemove,const TSharedRef<SFilterPreset> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-989484"></a>

## UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 90 · prototype

```
UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam(FOnRequestEnableOnly,const TSharedRef<SFilterPreset> &)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestEnableOnly,const TSharedRef<SFilterPreset> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-989485"></a>

## UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 91 · prototype

```
UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam(FOnRequestDelete,const TSharedRef<SFilterPreset> &)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestDelete,const TSharedRef<SFilterPreset> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-989486"></a>

## UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 92 · prototype

```
UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam(FOnRequestSave,const TSharedRef<SFilterPreset> &)
```

Явное объявление · строки 92–92

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestSave,const TSharedRef<SFilterPreset> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-989487"></a>

## UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 93 · prototype

```
UE::TraceTools::SFilterPreset::DECLARE_DELEGATE_OneParam(FOnHighlightPreset,const TSharedPtr<ITraceFilterPreset> &)
```

Явное объявление · строки 93–93

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHighlightPreset,const TSharedPtr<ITraceFilterPreset> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-989488"></a>

## UE::TraceTools::SFilterPreset::DECLARE_DELEGATE

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 94 · prototype

```
UE::TraceTools::SFilterPreset::DECLARE_DELEGATE(FOnRequestEnableAll)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestEnableAll). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-989489"></a>

## UE::TraceTools::SFilterPreset::DECLARE_DELEGATE

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 95 · prototype

```
UE::TraceTools::SFilterPreset::DECLARE_DELEGATE(FOnRequestDisableAll)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestDisableAll). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-989490"></a>

## UE::TraceTools::SFilterPreset::DECLARE_DELEGATE

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 96 · prototype

```
UE::TraceTools::SFilterPreset::DECLARE_DELEGATE(FOnRequestRemoveAll)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRemoveAll). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-989491"></a>

## UE::TraceTools::SFilterPreset::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 98 · function

```
UE::TraceTools::SFilterPreset::SLATE_BEGIN_ARGS(SFilterPreset)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-989492"></a>

## UE::TraceTools::SFilterPreset::SLATE_ARGUMENT

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 100 · prototype

```
UE::TraceTools::SFilterPreset::SLATE_ARGUMENT(TSharedPtr<ITraceFilterPreset>,FilterPreset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Filter preset this widget represents
```

<a id="sym-989493"></a>

## UE::TraceTools::SFilterPreset::SLATE_EVENT

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 115 · prototype

```
UE::TraceTools::SFilterPreset::SLATE_EVENT(FOnRequestSave,OnRequestSave)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked when a request to save the current filtering state as this preset originated from within this widget
```

<a id="sym-989494"></a>

## UE::TraceTools::SFilterPreset::SLATE_EVENT

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 118 · prototype

```
UE::TraceTools::SFilterPreset::SLATE_EVENT(FOnHighlightPreset,OnHighlightPreset)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked when a request to highlight this preset originated from within this widget
```

<a id="sym-989495"></a>

## UE::TraceTools::SFilterPreset::Construct

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 133 · prototype

```
void UE::TraceTools::SFilterPreset::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0990.md#sym-989449)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-989496"></a>

## UE::TraceTools::SFilterPreset::OnMouseLeave

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 136 · prototype

```
void UE::TraceTools::SFilterPreset::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0990.md#sym-989455)

Комментарий исходника

```
Begin SCompoundWidget overrides
```

<a id="sym-989497"></a>

## UE::TraceTools::SFilterPreset::OnMouseMove

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 137 · prototype

```
FReply UE::TraceTools::SFilterPreset::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0990.md#sym-989456)

<a id="sym-989498"></a>

## UE::TraceTools::SFilterPreset::MarkAsEnabled

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 141 · prototype

```
void UE::TraceTools::SFilterPreset::MarkAsEnabled(bool InEnabled)
```

[Разбор связанной реализации](symbols-0990.md#sym-989453)

Комментарий исходника

```
Sets the enabled state but doesn't call the callback that changes the channel's state
```

<a id="sym-989499"></a>

## UE::TraceTools::SFilterPreset::SetEnabled

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 144 · prototype

```
void UE::TraceTools::SFilterPreset::SetEnabled(bool InEnabled)
```

[Разбор связанной реализации](symbols-0990.md#sym-989451)

Комментарий исходника

```
Sets whether or not this preset is applied to the combined filtering state
```

<a id="sym-989500"></a>

## UE::TraceTools::SFilterPreset::IsEnabled

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 147 · prototype

```
bool UE::TraceTools::SFilterPreset::IsEnabled() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989452)

Комментарий исходника

```
Returns true if this preset contributes to the combined filtering state
```

<a id="sym-989501"></a>

## UE::TraceTools::SFilterPreset::GetFilterPreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 150 · prototype

```
const TSharedPtr<ITraceFilterPreset> & UE::TraceTools::SFilterPreset::GetFilterPreset() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989454)

Комментарий исходника

```
Get the preset object this widget represents
```

<a id="sym-989502"></a>

## UE::TraceTools::SFilterPreset::PresetToggled

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 153 · prototype

```
void UE::TraceTools::SFilterPreset::PresetToggled(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0990.md#sym-989457)

Комментарий исходника

```
Handler for when the preset checkbox is clicked
```

<a id="sym-989503"></a>

## UE::TraceTools::SFilterPreset::FilterCtrlClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 156 · prototype

```
FReply UE::TraceTools::SFilterPreset::FilterCtrlClicked()
```

[Разбор связанной реализации](symbols-0990.md#sym-989458)

Комментарий исходника

```
Handler for when the preset checkbox is clicked and a control key is pressed
```

<a id="sym-989504"></a>

## UE::TraceTools::SFilterPreset::FilterAltClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 159 · prototype

```
FReply UE::TraceTools::SFilterPreset::FilterAltClicked()
```

[Разбор связанной реализации](symbols-0990.md#sym-989459)

Комментарий исходника

```
Handler for when the preset checkbox is clicked and an alt key is pressed
```

<a id="sym-989505"></a>

## UE::TraceTools::SFilterPreset::FilterDoubleClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 162 · prototype

```
FReply UE::TraceTools::SFilterPreset::FilterDoubleClicked()
```

[Разбор связанной реализации](symbols-0990.md#sym-989460)

Комментарий исходника

```
Handler for when the preset checkbox is double clicked
```

<a id="sym-989506"></a>

## UE::TraceTools::SFilterPreset::FilterMiddleButtonClicked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 165 · prototype

```
FReply UE::TraceTools::SFilterPreset::FilterMiddleButtonClicked()
```

[Разбор связанной реализации](symbols-0990.md#sym-989461)

Комментарий исходника

```
Handler for when the preset checkbox is middle button clicked
```

<a id="sym-989507"></a>

## UE::TraceTools::SFilterPreset::GetToolTipText

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 167 · prototype

```
FText UE::TraceTools::SFilterPreset::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989462)

<a id="sym-989508"></a>

## UE::TraceTools::SFilterPreset::GetRightClickMenuContent

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 170 · prototype

```
TSharedRef<SWidget> UE::TraceTools::SFilterPreset::GetRightClickMenuContent()
```

[Разбор связанной реализации](symbols-0990.md#sym-989463)

Комментарий исходника

```
Handler to create a right click menu
```

<a id="sym-989509"></a>

## UE::TraceTools::SFilterPreset::RemovePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 173 · prototype

```
void UE::TraceTools::SFilterPreset::RemovePreset()
```

[Разбор связанной реализации](symbols-0990.md#sym-989464)

Комментарий исходника

```
Removes this preset from the presets list
```

<a id="sym-989510"></a>

## UE::TraceTools::SFilterPreset::EnableOnly

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 176 · prototype

```
void UE::TraceTools::SFilterPreset::EnableOnly()
```

[Разбор связанной реализации](symbols-0990.md#sym-989465)

Комментарий исходника

```
Enables only this preset from the presets list
```

<a id="sym-989511"></a>

## UE::TraceTools::SFilterPreset::EnableAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 179 · prototype

```
void UE::TraceTools::SFilterPreset::EnableAllPresets()
```

[Разбор связанной реализации](symbols-0990.md#sym-989466)

Комментарий исходника

```
Enables all presets in the list
```

<a id="sym-989512"></a>

## UE::TraceTools::SFilterPreset::DisableAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 182 · prototype

```
void UE::TraceTools::SFilterPreset::DisableAllPresets()
```

[Разбор связанной реализации](symbols-0990.md#sym-989467)

Комментарий исходника

```
Disables all active presets in the list
```

<a id="sym-989513"></a>

## UE::TraceTools::SFilterPreset::RemoveAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 185 · prototype

```
void UE::TraceTools::SFilterPreset::RemoveAllPresets()
```

[Разбор связанной реализации](symbols-0990.md#sym-989468)

Комментарий исходника

```
Removes all presets in the list
```

<a id="sym-989514"></a>

## UE::TraceTools::SFilterPreset::SavePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 188 · prototype

```
void UE::TraceTools::SFilterPreset::SavePreset()
```

[Разбор связанной реализации](symbols-0990.md#sym-989469)

Комментарий исходника

```
Saves the current filtering state as this preset
```

<a id="sym-989515"></a>

## UE::TraceTools::SFilterPreset::DeletePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 191 · prototype

```
void UE::TraceTools::SFilterPreset::DeletePreset()
```

[Разбор связанной реализации](symbols-0990.md#sym-989470)

Комментарий исходника

```
Deletes this preset
```

<a id="sym-989516"></a>

## UE::TraceTools::SFilterPreset::IsChecked

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 194 · prototype

```
ECheckBoxState UE::TraceTools::SFilterPreset::IsChecked() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989471)

Комментарий исходника

```
Handler to determine the "checked" state of the preset checkbox
```

<a id="sym-989517"></a>

## UE::TraceTools::SFilterPreset::GetPresetForegroundColor

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 197 · prototype

```
FSlateColor UE::TraceTools::SFilterPreset::GetPresetForegroundColor() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989472)

Комментарий исходника

```
Handler to determine the color of the checkbox when it is checked
```

<a id="sym-989518"></a>

## UE::TraceTools::SFilterPreset::GetNameLabelPadding

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 200 · prototype

```
FMargin UE::TraceTools::SFilterPreset::GetNameLabelPadding() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989473)

Комментарий исходника

```
Handler to determine the padding of the checkbox text when it is pressed
```

<a id="sym-989519"></a>

## UE::TraceTools::SFilterPreset::GetNameLabelColorAndOpacity

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 203 · prototype

```
FSlateColor UE::TraceTools::SFilterPreset::GetNameLabelColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989474)

Комментарий исходника

```
Handler to determine the color of the checkbox text when it is hovered
```

<a id="sym-989520"></a>

## UE::TraceTools::SFilterPreset::GetPresetName

Source/Developer/TraceTools/Private/Widgets/SFilterPreset.h, строка 206 · prototype

```
FText UE::TraceTools::SFilterPreset::GetPresetName() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989475)

Комментарий исходника

```
Returns the display name for this filter
```

<a id="sym-989521"></a>

## UE::TraceTools::SFilterPresetList::Construct

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 26 · function

```
void UE::TraceTools::SFilterPresetList::Construct(const FArguments & InArgs,TSharedPtr<ISessionTraceFilterService> InSessionFilterService)
```

AST · строки 26–49

```
28 Записывает в OnPresetChanged значение InArgs._OnPresetChanged
29 Записывает в OnSavePreset значение InArgs._OnSavePreset
30 Записывает в OnHighlightPreset значение InArgs._OnHighlightPreset
32 Записывает в SessionFilterService значение InSessionFilterService
34 Записывает в FilterBox значение SNew(SWrapBox) .UseAllottedSize(true)
37 Вызывает LoadSettings(FTraceToolsModule::TraceFiltersIni)
39 Записывает в PresetContainer значение GetMutableDefault<ULocalTraceFilterPresetContainer>()
40 Записывает в SharedPresetContainer значение GetMutableDefault<USharedTraceFilterPresetContainer>()
42 Вызывает RefreshFilterPresets()
44 Операция — ChildSlot [ FilterBox.ToSharedRef() ]
```

<a id="sym-989522"></a>

## UE::TraceTools::SFilterPresetList::~SFilterPresetList

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 51 · function

```
UE::TraceTools::SFilterPresetList::~SFilterPresetList()
```

Передаёт управление SaveSettings с аргументами FTraceToolsModule::TraceFiltersIni. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает SaveSettings(FTraceToolsModule::TraceFiltersIni)
```

<a id="sym-989523"></a>

## UE::TraceTools::SFilterPresetList::RefreshPresetEnabledState

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 56 · function

```
void UE::TraceTools::SFilterPresetList::RefreshPresetEnabledState()
```

AST · строки 56–77

```
58 Объявляет — TArray<FString> Names;
60 Перебор — for (TSharedRef<SFilterPreset> PresetWidget : Presets)
62   Вызывает Names.Empty()
63   Объявляет — bool bPresetIsEnabled = true;
64   Вызывает PresetWidget->GetFilterPreset()->GetAllowlistedNames(Names)
65   Перебор — for (const FString& Name : Names)
67     Объявляет — const FTraceObjectInfo* Object = SessionFilterService->GetObject(Name);
68     Если (Object == nullptr || !Object->bEnabled)
70       Записывает в bPresetIsEnabled значение false
71       Выходит из ближайшего цикла или switch — break;
75   Вызывает PresetWidget->MarkAsEnabled(bPresetIsEnabled)
```

<a id="sym-989524"></a>

## UE::TraceTools::SFilterPresetList::RefreshFilterPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 79 · function

```
void UE::TraceTools::SFilterPresetList::RefreshFilterPresets()
```

AST · строки 79–120

```
81 Вызывает FSlateApplication::Get().DismissAllMenus()
83 Если (HasAnyPresets())
85   Цикл — for (auto FilterIt = Presets.CreateConstIterator(); FilterIt; ++FilterIt)
87     Объявляет — const TSharedRef<SFilterPreset>& FilterToRemove = *FilterIt;
88     Вызывает CurrentActiveFilterNames.Add(FilterToRemove->GetFilterPreset()->GetName())
91   Вызывает FilterBox->ClearChildren()
92   Вызывает Presets.Empty()
95 Вызывает Presets.Empty()
96 Вызывает EngineFilterPresets.Empty()
97 Вызывает UserFilterPresets.Empty()
98 Вызывает SharedUserFilterPresets.Empty()
99 Вызывает AllFilterPresets.Empty()
101 Вызывает LoadEnginePresets()
103 Вызывает PresetContainer->GetUserPresets(UserFilterPresets)
104 Вызывает SharedPresetContainer->GetSharedUserPresets(SharedUserFilterPresets)
106 Вызывает AllFilterPresets.Append(EngineFilterPresets)
107 Вызывает AllFilterPresets.Append(UserFilterPresets)
108 Вызывает AllFilterPresets.Append(SharedUserFilterPresets)
110 Перебор — for (const TSharedPtr<ITraceFilterPreset>& Preset : AllFilterPresets)
112   Если (CurrentActiveFilterNames.Contains(Preset->GetName()))
114     Объявляет — TSharedRef<SFilterPreset> Filter = AddFilterPreset(Preset);
115     Вызывает CurrentActiveFilterNames.Remove(Preset->GetName())
119 Вызывает RefreshPresetEnabledState()
```

<a id="sym-989525"></a>

## UE::TraceTools::SFilterPresetList::OnMouseButtonUp

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 122 · function

```
FReply UE::TraceTools::SFilterPresetList::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 122–142

```
124 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
126   Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
129   Объявляет — TSharedPtr<SWidget> MenuContent = MakeFilterPresetsMenu();
131   Если ( MenuContent.IsValid() )
133     Объявляет — FVector2D SummonLocation = MouseEvent.GetScreenSpacePosition();
134     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
135     Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
138   Возвращает Reply
141 Возвращает FReply::Unhandled()
```

<a id="sym-989526"></a>

## UE::TraceTools::SFilterPresetList::SaveSettings

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 144 · function

```
void UE::TraceTools::SFilterPresetList::SaveSettings(const FString & IniFilename) const
```

AST · строки 144–169

```
146 Если (GConfig == nullptr)
148   Завершает вызов без значения
151 Объявляет — FStringView IniSectionName = TEXTVIEW("Trace.FilterPresetList");
152 Объявляет — FStringView IniActivePresetsKey = TEXTVIEW("ActivePresets");
154 Объявляет — FStringView Separator = TEXTVIEW(";");
156 Объявляет — FString ActivePresetsString;
158 Перебор — for (const TSharedRef<SFilterPreset>& Preset : Presets)
160   Вызывает ActivePresetsString.Append(Preset->GetFilterPreset()->GetName())
161   Вызывает ActivePresetsString.Append(Separator)
164 Вызывает ActivePresetsString.RemoveFromEnd(Separator)
166 Вызывает GConfig->SetString(IniSectionName.GetData(), IniActivePresetsKey.GetData(), *ActivePresetsString, IniFilename)
168 Вызывает GConfig->Flush(false, IniFilename)
```

<a id="sym-989527"></a>

## UE::TraceTools::SFilterPresetList::LoadSettings

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 171 · function

```
void UE::TraceTools::SFilterPresetList::LoadSettings(const FString & IniFilename)
```

AST · строки 171–182

```
173 Объявляет — FStringView IniSectionName = TEXTVIEW("Trace.FilterPresetList");
174 Объявляет — FStringView IniActivePresetsKey = TEXT("ActivePresets");
176 Объявляет — FString ActivePresetsString;
177 Объявляет — FString EnabledPresetsString;
178 Вызывает GConfig->GetString(IniSectionName.GetData(), IniActivePresetsKey.GetData(), ActivePresetsString, IniFilename)
180 Объявляет — FStringView Separator = TEXT(";");
181 Вызывает ActivePresetsString.ParseIntoArray(CurrentActiveFilterNames, Separator.GetData())
```

<a id="sym-989528"></a>

## UE::TraceTools::SFilterPresetList::HasAnyPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 184 · function

```
bool UE::TraceTools::SFilterPresetList::HasAnyPresets() const
```

AST · строки 184–187

```
186 Возвращает Presets.Num() > 0
```

<a id="sym-989529"></a>

## UE::TraceTools::SFilterPresetList::EnableAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 189 · function

```
void UE::TraceTools::SFilterPresetList::EnableAllPresets()
```

AST · строки 189–195

```
191 Цикл — for (auto FilterIt = Presets.CreateConstIterator(); FilterIt; ++FilterIt)
193   Вызывает (*FilterIt)->SetEnabled(true)
```

<a id="sym-989530"></a>

## UE::TraceTools::SFilterPresetList::DisableAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 197 · function

```
void UE::TraceTools::SFilterPresetList::DisableAllPresets()
```

AST · строки 197–203

```
199 Цикл — for ( auto FilterIt = Presets.CreateConstIterator(); FilterIt; ++FilterIt )
201   Вызывает (*FilterIt)->SetEnabled(false)
```

<a id="sym-989531"></a>

## UE::TraceTools::SFilterPresetList::RemoveAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 205 · function

```
void UE::TraceTools::SFilterPresetList::RemoveAllPresets()
```

AST · строки 205–213

```
207 Если ( HasAnyPresets() )
209   Вызывает DisableAllPresets()
210   Вызывает FilterBox->ClearChildren()
211   Вызывает Presets.Empty()
```

<a id="sym-989532"></a>

## UE::TraceTools::SFilterPresetList::GenerateEnginePresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 216 · function

```
void UE::TraceTools::SFilterPresetList::GenerateEnginePresetsMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 216–236

```
218 Вызывает InMenuBuilder.BeginSection("TracePresetsEnginePresets", LOCTEXT("EnginePresetsMenuHeading", "Engine Presets"))
220 Перебор — for (const TSharedPtr<ITraceFilterPreset>& EnginePreset : EngineFilterPresets)
222   Вызывает InMenuBuilder.AddMenuEntry( EnginePreset->GetDisplayText(), EnginePreset->GetDisplayText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFilterPresetList::TogglePreset, EnginePreset), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFilterPresetList::IsPresetEnabled, EnginePreset)), NAME_None, EUserInterfaceActionType::ToggleButton )
235 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-989533"></a>

## UE::TraceTools::SFilterPresetList::GenerateLocalUserPresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 238 · function

```
void UE::TraceTools::SFilterPresetList::GenerateLocalUserPresetsMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 238–268

```
240 Вызывает InMenuBuilder.BeginSection("TracePresetsUserPresets", LOCTEXT("UserPresetsMenuHeading", "User Presets"))
242 Перебор — for (const TSharedPtr<ITraceFilterPreset>& UserPreset : UserFilterPresets)
244   Вызывает InMenuBuilder.AddSubMenu( UserPreset->GetDisplayText(), UserPreset->GetDisplayText(), FNewMenuDelegate::CreateLambda([this, UserPreset](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("UserPresetItemsHead", "User Preset(s)")); { GenerateCommonPresetEntries(InSubMenuBuilder, UserPreset); } InSubMenuBuilder.EndSection(); }), FUIAction( FExecuteAction::CreateSP(this, &SFilterPresetList::TogglePreset, UserPreset), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFilterPresetList::IsPresetEnabled, UserPreset)), NAME_None, EUserInterfaceActionType::ToggleButton, false, FSlateIcon(), false )
267 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-989534"></a>

## UE::TraceTools::SFilterPresetList::GenerateLocalUserPresetsMenu::__anonaabc0dd20102

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 248 · function

```
UE::TraceTools::SFilterPresetList::GenerateLocalUserPresetsMenu::__anonaabc0dd20102(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 248–254

```
247 Захват лямбды — [this, UserPreset]
249 Вызывает InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("UserPresetItemsHead", "User Preset(s)"))
251 Вызывает GenerateCommonPresetEntries(InSubMenuBuilder, UserPreset)
253 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-989535"></a>

## UE::TraceTools::SFilterPresetList::GenerateSharedUserPresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 270 · function

```
void UE::TraceTools::SFilterPresetList::GenerateSharedUserPresetsMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 270–314

```
272 Вызывает InMenuBuilder.BeginSection("TracePresetsSharedUserPresets", LOCTEXT("SharedUserPresetsMenuHeading", "Shared User Presets"))
274 Перебор — for (const TSharedPtr<ITraceFilterPreset>& UserPreset : SharedUserFilterPresets)
276   Вызывает InMenuBuilder.AddSubMenu( UserPreset->GetDisplayText(), UserPreset->GetDisplayText(), FNewMenuDelegate::CreateLambda([this, UserPreset](FMenuBuilder& InSubMenuBuilder) { #if WITH_EDITOR // SSettingsEditorCheckoutNotice is part of SharedWidgets module which depends on UnrealEd TSharedPtr<SSettingsEditorCheckoutNotice> CheckoutWidget; SAssignNew(CheckoutWidget, SSettingsEditorCheckoutNotice) .ConfigFilePath(GetDefault<USharedTraceFilterPresetContainer>()->GetDefaultConfigFilename()) .Visibility_Lambda([]() -> EVisibility { return FFilterPresetHelpers::CanModifySharedPreset() ? EVisibility::Collapsed : EVisibility::Visible; }); #endif // WITH_EDITOR InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("SharedUserPresetItemHead", "Shared User Preset(s)")); { #if WITH_EDITOR InSubMenuBuilder.AddWidget(CheckoutWidget.ToSharedRef(), FText::GetEmpty()); #endif // WITH_EDITOR GenerateCommonPresetEntries(InSubMenuBuilder, UserPreset); } InSubMenuBuilder.EndSection(); }), FUIAction( FExecuteAction::CreateSP(this, &SFilterPresetList::TogglePreset, UserPreset), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFilterPresetList::IsPresetEnabled, UserPreset)), NAME_None, EUserInterfaceActionType::ToggleButton, false, FSlateIcon(), false )
313 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-989536"></a>

## UE::TraceTools::SFilterPresetList::GenerateSharedUserPresetsMenu::__anonaabc0dd20202

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 280 · function

```
UE::TraceTools::SFilterPresetList::GenerateSharedUserPresetsMenu::__anonaabc0dd20202(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 280–300

```
279 Захват лямбды — [this, UserPreset]
281 Ветка препроцессора — #if WITH_EDITOR
283   Объявляет — TSharedPtr<SSettingsEditorCheckoutNotice> CheckoutWidget;
285   Вызывает SAssignNew(CheckoutWidget, SSettingsEditorCheckoutNotice) .ConfigFilePath(GetDefault<USharedTraceFilterPresetContainer>()->GetDefaultConfigFilename()) .Visibility_Lambda([]() -> EVisibility { return FFilterPresetHelpers::CanModifySharedPreset() ? EVisibility::Collapsed : EVisibility::Visible; })
292 Вызывает InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("SharedUserPresetItemHead", "Shared User Preset(s)"))
294 Ветка препроцессора — #if WITH_EDITOR
295   Вызывает InSubMenuBuilder.AddWidget(CheckoutWidget.ToSharedRef(), FText::GetEmpty())
297 Вызывает GenerateCommonPresetEntries(InSubMenuBuilder, UserPreset)
299 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-989537"></a>

## UE::TraceTools::SFilterPresetList::GenerateSharedUserPresetsMenu::__anonaabc0dd20202::__anonaabc0dd20302

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 288 · function

```
EVisibility UE::TraceTools::SFilterPresetList::GenerateSharedUserPresetsMenu::__anonaabc0dd20202::__anonaabc0dd20302()
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — []
289 Возвращает FFilterPresetHelpers::CanModifySharedPreset() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-989538"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 316 · function

```
void UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries(FMenuBuilder & InSubMenuBuilder,const TSharedPtr<ITraceFilterPreset> & UserPreset)
```

AST · строки 316–391

```
318 Вызывает InSubMenuBuilder.AddWidget( SNew(SEditableTextBox) .Text_Lambda([UserPreset]() { return UserPreset->GetDisplayText(); }) .OnTextCommitted_Lambda([UserPreset](const FText& InText, ETextCommit::Type InCommitType) { UserPreset->Rename(InText.ToString()); }) .OnVerifyTextChanged_Lambda([this, UserPreset](const FText& InNewText, FText& OutErrorMessage) -> bool { auto NameTestPredicate = [this, UserPreset, InNewText](TSharedPtr<ITraceFilterPreset> TestPreset) { return TestPreset != UserPreset && TestPreset->GetDisplayText().ToString() == InNewText.ToString(); }; if (UserFilterPresets.ContainsByPredicate(NameTestPredicate) || SharedUserFilterPresets.ContainsByPredicate(NameTestPredicate)) { OutErrorMessage = LOCTEXT("DuplicatePresetNames", "This name is already in use"); return false; } return true; }) , FText::GetEmpty() )
342 Объявляет — const FText DisplayText = UserPreset->IsLocal() ? LOCTEXT("MakeSharedPresetLabel", "Make Shared Preset") : LOCTEXT("MakeLocalPresetLabel", "Make Local Preset");
343 Объявляет — const FText TooltipText = UserPreset->IsLocal() ? LOCTEXT("MakeSharedPresetToolTip", "Makes this preset a Shared User Preset (Config INI file has to be writable)") : LOCTEXT("MakeLocalPresetToolTip", "Makes this preset a Local Preset");
345 Вызывает InSubMenuBuilder.AddMenuEntry(DisplayText, TooltipText, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([UserPreset, this]() { const bool bSuccess = UserPreset->IsLocal() ? UserPreset->MakeShared() : UserPreset->MakeLocal(); if (bSuccess) { RefreshFilterPresets(); } }), FCanExecuteAction::CreateLambda([]() { return FFilterPresetHelpers::CanModifySharedPreset(); }) ) )
364 Вызывает InSubMenuBuilder.AddMenuEntry(LOCTEXT("PresetSaveLabel", "Save Preset"), LOCTEXT("PresetSaveToolTip", "Saves the current filtering state as this User Preset"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([UserPreset, this]() { if (UserPreset.IsValid()) { OnSavePreset.ExecuteIfBound(UserPreset); } }) ) )
378 Вызывает InSubMenuBuilder.AddMenuEntry(LOCTEXT("PresetDeleteLabel", "Delete Preset"), LOCTEXT("PresetDeleteToolTip", "Deletes the User Preset"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([UserPreset, this]() { if ( UserPreset->Delete()) { RefreshFilterPresets(); } }) ) )
```

<a id="sym-989539"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20402

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 320 · function

```
UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20402()
```

Лямбда AST · строки 320–320

```
320 Захват лямбды — [UserPreset]
320 Возвращает UserPreset->GetDisplayText()
```

<a id="sym-989540"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20502

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 322 · function

```
UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20502(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [UserPreset]
323 Вызывает UserPreset->Rename(InText.ToString())
```

<a id="sym-989541"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20602

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 326 · function

```
bool UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20602(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 326–338

```
325 Захват лямбды — [this, UserPreset]
327 Объявляет — auto NameTestPredicate = [this, UserPreset, InNewText](TSharedPtr<ITraceFilterPreset> TestPreset) { return TestPreset != UserPreset && TestPreset->GetDisplayText().ToString() == InNewText.ToString(); };
332 Если (UserFilterPresets.ContainsByPredicate(NameTestPredicate) || SharedUserFilterPresets.ContainsByPredicate(NameTestPredicate))
334   Записывает в OutErrorMessage значение LOCTEXT("DuplicatePresetNames", "This name is already in use")
335   Возвращает false
337 Возвращает true
```

<a id="sym-989542"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20602::__anonaabc0dd20702

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 328 · function

```
UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20602::__anonaabc0dd20702(TSharedPtr<ITraceFilterPreset> TestPreset)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [this, UserPreset, InNewText]
329 Возвращает TestPreset != UserPreset && TestPreset->GetDisplayText().ToString() == InNewText.ToString()
```

<a id="sym-989543"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20802

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 350 · function

```
UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20802()
```

Лямбда AST · строки 350–356

```
349 Захват лямбды — [UserPreset, this]
351 Объявляет — const bool bSuccess = UserPreset->IsLocal() ? UserPreset->MakeShared() : UserPreset->MakeLocal();
352 Если (bSuccess)
354   Вызывает RefreshFilterPresets()
```

<a id="sym-989544"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20902

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 358 · function

```
UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20902()
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — []
359 Возвращает FFilterPresetHelpers::CanModifySharedPreset()
```

<a id="sym-989545"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20a02

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 369 · function

```
UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20a02()
```

Лямбда AST · строки 369–374

```
368 Захват лямбды — [UserPreset, this]
370 Если (UserPreset.IsValid())
372   Вызывает OnSavePreset.ExecuteIfBound(UserPreset)
```

<a id="sym-989546"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20b02

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 383 · function

```
UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries::__anonaabc0dd20b02()
```

Лямбда AST · строки 383–388

```
382 Захват лямбды — [UserPreset, this]
384 Если ( UserPreset->Delete())
386   Вызывает RefreshFilterPresets()
```

<a id="sym-989547"></a>

## UE::TraceTools::SFilterPresetList::TogglePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 393 · function

```
void UE::TraceTools::SFilterPresetList::TogglePreset(const TSharedPtr<ITraceFilterPreset> InPreset)
```

AST · строки 393–408

```
396 Перебор — for (TSharedRef<SFilterPreset> Filter : Presets)
398   Если (Filter->GetFilterPreset() == InPreset)
400     Вызывает RemoveFilterPresetAndUpdate(Filter)
401     Завершает вызов без значения
406 Объявляет — TSharedPtr<SFilterPreset> PresetWidget = AddFilterPreset(InPreset);
407 Вызывает PresetWidget->SetEnabled(true)
```

<a id="sym-989548"></a>

## UE::TraceTools::SFilterPresetList::IsPresetEnabled

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 410 · function

```
bool UE::TraceTools::SFilterPresetList::IsPresetEnabled(const TSharedPtr<ITraceFilterPreset> InPreset) const
```

AST · строки 410–421

```
412 Перебор — for (TSharedRef<SFilterPreset> Filter : Presets)
414   Если (Filter->GetFilterPreset() == InPreset)
416     Возвращает true
420 Возвращает false
```

<a id="sym-989549"></a>

## UE::TraceTools::SFilterPresetList::MakeFilterPresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 423 · function

```
TSharedRef<SWidget> UE::TraceTools::SFilterPresetList::MakeFilterPresetsMenu()
```

AST · строки 423–472

```
425 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/false, nullptr, nullptr, /*bCloseSelfOnly=*/true);
427 Вызывает MenuBuilder.BeginSection("TracePresetsResetPresets")
429 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterListResetPresets", "Reset Presets"), LOCTEXT("FilterListResetToolTip", "Resets current presets selection"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilterPresetList::RemoveAllPresets)) )
436 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FilterListSavePresets", "Save as User Preset"), LOCTEXT("FilterListSaveToolTip", "Saves the currently filtering state as a new User Preset"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { // Cache all user names to determine which preset is the newly created one TArray<FString> Names; Algo::Transform(UserFilterPresets, Names, [](TSharedPtr<ITraceFilterPreset> Preset) { return Preset->GetName(); }); OnSavePreset.ExecuteIfBound(nullptr); RefreshFilterPresets(); for (const TSharedPtr<ITraceFilterPreset>& Preset : UserFilterPresets) { if (!Names.Contains(Preset->GetName())) { // This is the newly created preset, enable it for UX TSharedRef<SFilterPreset> Widget = AddFilterPreset(Preset); EnableOnlyThisPreset(Widget); break; } } })) )
465 Вызывает MenuBuilder.EndSection()
467 Вызывает GenerateEnginePresetsMenu(MenuBuilder)
468 Вызывает GenerateLocalUserPresetsMenu(MenuBuilder)
469 Вызывает GenerateSharedUserPresetsMenu(MenuBuilder)
471 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-989550"></a>

## UE::TraceTools::SFilterPresetList::MakeFilterPresetsMenu::__anonaabc0dd20c02

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 441 · function

```
UE::TraceTools::SFilterPresetList::MakeFilterPresetsMenu::__anonaabc0dd20c02()
```

Лямбда AST · строки 441–462

```
440 Захват лямбды — [this]
443 Объявляет — TArray<FString> Names;
444 Вызывает Algo::Transform(UserFilterPresets, Names, [](TSharedPtr<ITraceFilterPreset> Preset) { return Preset->GetName(); })
449 Вызывает OnSavePreset.ExecuteIfBound(nullptr)
450 Вызывает RefreshFilterPresets()
452 Перебор — for (const TSharedPtr<ITraceFilterPreset>& Preset : UserFilterPresets)
454   Если (!Names.Contains(Preset->GetName()))
457     Объявляет — TSharedRef<SFilterPreset> Widget = AddFilterPreset(Preset);
458     Вызывает EnableOnlyThisPreset(Widget)
459     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-989551"></a>

## UE::TraceTools::SFilterPresetList::MakeFilterPresetsMenu::__anonaabc0dd20c02::__anonaabc0dd20d02

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 445 · function

```
UE::TraceTools::SFilterPresetList::MakeFilterPresetsMenu::__anonaabc0dd20c02::__anonaabc0dd20d02(TSharedPtr<ITraceFilterPreset> Preset)
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — []
446 Возвращает Preset->GetName()
```

<a id="sym-989552"></a>

## UE::TraceTools::SFilterPresetList::AddFilterPreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 474 · function

```
TSharedRef<SFilterPreset> UE::TraceTools::SFilterPresetList::AddFilterPreset(const TSharedPtr<ITraceFilterPreset> FilterPreset)
```

AST · строки 474–498

```
476 Объявляет — TSharedRef<SFilterPreset> NewFilter = SNew(SFilterPreset) .FilterPreset(FilterPreset) .OnPresetChanged(OnPresetChanged) .OnRequestRemove(this, &SFilterPresetList::RemoveFilterPresetAndUpdate) .OnRequestEnableAll(this, &SFilterPresetList::EnableAllPresets) .OnRequestEnableOnly(this, &SFilterPresetList::EnableOnlyThisPreset) .OnRequestDisableAll(this, &SFilterPresetList::DisableAllPresets) .OnRequestRemoveAll(this, &SFilterPresetList::RemoveAllPresets) .OnRequestDelete(this, & SFilterPresetList::DeletePreset) .OnRequestSave(this, &SFilterPresetList::SavePreset) .OnHighlightPreset(OnHighlightPreset);
488 Вызывает Presets.Add(NewFilter)
491 Операция — FilterBox->AddSlot() .Padding(3, 3) [ NewFilter ]
497 Возвращает NewFilter
```

<a id="sym-989553"></a>

## UE::TraceTools::SFilterPresetList::EnableOnlyThisPreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 500 · function

```
void UE::TraceTools::SFilterPresetList::EnableOnlyThisPreset(const TSharedRef<SFilterPreset> & PresetWidgetToEnable)
```

AST · строки 500–507

```
502 Перебор — for (TSharedRef<SFilterPreset>& PresetWidget : Presets )
504   Объявляет — const bool bEnable = (PresetWidget == PresetWidgetToEnable);
505   Вызывает PresetWidget->SetEnabled(bEnable)
```

<a id="sym-989554"></a>

## UE::TraceTools::SFilterPresetList::RemoveFilterPresetAndUpdate

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 509 · function

```
void UE::TraceTools::SFilterPresetList::RemoveFilterPresetAndUpdate(const TSharedRef<SFilterPreset> & PresetToRemove)
```

AST · строки 509–514

```
511 Вызывает FilterBox->RemoveSlot(PresetToRemove)
512 Вызывает Presets.RemoveSingleSwap(PresetToRemove)
513 Вызывает PresetToRemove->SetEnabled(false)
```

<a id="sym-989555"></a>

## UE::TraceTools::SFilterPresetList::DeletePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 516 · function

```
void UE::TraceTools::SFilterPresetList::DeletePreset(const TSharedRef<SFilterPreset> & PresetToDelete)
```

AST · строки 516–522

```
518 Если (PresetToDelete->GetFilterPreset()->Delete())
520   Вызывает RefreshFilterPresets()
```

<a id="sym-989556"></a>

## UE::TraceTools::SFilterPresetList::SavePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 524 · function

```
void UE::TraceTools::SFilterPresetList::SavePreset(const TSharedRef<SFilterPreset> & PresetToSave)
```

AST · строки 524–528

```
526 Вызывает OnSavePreset.ExecuteIfBound(PresetToSave->GetFilterPreset())
527 Вызывает EnableOnlyThisPreset(PresetToSave)
```

<a id="sym-989557"></a>

## UE::TraceTools::SFilterPresetList::GetAllEnabledPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 530 · function

```
void UE::TraceTools::SFilterPresetList::GetAllEnabledPresets(TArray<TSharedPtr<ITraceFilterPreset>> & OutPresets) const
```

AST · строки 530–539

```
532 Перебор — for (const TSharedRef<SFilterPreset>& Filter : Presets)
534   Если (Filter->IsEnabled())
536     Вызывает OutPresets.Add(Filter->GetFilterPreset())
```

<a id="sym-989558"></a>

## UE::TraceTools::SFilterPresetList::ExternalMakeFilterPresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 541 · function

```
TSharedRef<SWidget> UE::TraceTools::SFilterPresetList::ExternalMakeFilterPresetsMenu()
```

Возвращает результат MakeFilterPresetsMenu без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает MakeFilterPresetsMenu()
```

<a id="sym-989559"></a>

## UE::TraceTools::SFilterPresetList::LoadEnginePresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.cpp, строка 546 · function

```
void UE::TraceTools::SFilterPresetList::LoadEnginePresets()
```

AST · строки 546–562

```
548 Если (SessionFilterService->HasSettings())
550   Объявляет — const TArray<FTraceStatus::FChannelPreset>& RuntimePresets = SessionFilterService->GetSettings().ChannelPresets;
552   Перебор — for (const FTraceStatus::FChannelPreset& Preset : RuntimePresets)
554     Если (!Preset.bIsReadOnly)
556       Объявляет — TArray<FString> AllowListedNames;
557       Вызывает Preset.ChannelList.ParseIntoArray(AllowListedNames, TEXT(","))
558       Вызывает EngineFilterPresets.Add(MakeShared<FEngineFilterPreset>(Preset.Name, AllowListedNames))
```

<a id="sym-989560"></a>

## UE::TraceTools::SFilterPresetList::DECLARE_DELEGATE_OneParam

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 25 · prototype

```
UE::TraceTools::SFilterPresetList::DECLARE_DELEGATE_OneParam(FOnSavePreset,const TSharedPtr<ITraceFilterPreset> &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSavePreset,const TSharedPtr<ITraceFilterPreset> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-989561"></a>

## UE::TraceTools::SFilterPresetList::DECLARE_DELEGATE_OneParam

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 26 · prototype

```
UE::TraceTools::SFilterPresetList::DECLARE_DELEGATE_OneParam(FOnHighlightPreset,const TSharedPtr<ITraceFilterPreset> &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHighlightPreset,const TSharedPtr<ITraceFilterPreset> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-989562"></a>

## UE::TraceTools::SFilterPresetList::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 28 · function

```
UE::TraceTools::SFilterPresetList::SLATE_BEGIN_ARGS(SFilterPresetList)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-989563"></a>

## UE::TraceTools::SFilterPresetList::SLATE_EVENT

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 30 · prototype

```
UE::TraceTools::SFilterPresetList::SLATE_EVENT(FOnPresetChanged,OnPresetChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate for when the selected presets have changed
```

<a id="sym-989564"></a>

## UE::TraceTools::SFilterPresetList::~SFilterPresetList

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 40 · prototype

```
UE::TraceTools::SFilterPresetList::~SFilterPresetList()
```

[Разбор связанной реализации](symbols-0990.md#sym-989522)

<a id="sym-989565"></a>

## UE::TraceTools::SFilterPresetList::OnMouseButtonUp

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 43 · prototype

```
FReply UE::TraceTools::SFilterPresetList::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0990.md#sym-989525)

Комментарий исходника

```
Begin SCompoundWidget overrides
```

<a id="sym-989566"></a>

## UE::TraceTools::SFilterPresetList::GetAllEnabledPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 47 · prototype

```
void UE::TraceTools::SFilterPresetList::GetAllEnabledPresets(TArray<TSharedPtr<ITraceFilterPreset>> & OutPresets) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989557)

Комментарий исходника

```
Returns all filter presets currently set as enabled within this widget
```

<a id="sym-989567"></a>

## UE::TraceTools::SFilterPresetList::ExternalMakeFilterPresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::TraceTools::SFilterPresetList::ExternalMakeFilterPresetsMenu()
```

[Разбор связанной реализации](symbols-0990.md#sym-989558)

Комментарий исходника

```
Returns the context menu widget generated by MakeFilterPresetsMenu
```

<a id="sym-989568"></a>

## UE::TraceTools::SFilterPresetList::RefreshPresetEnabledState

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 53 · prototype

```
void UE::TraceTools::SFilterPresetList::RefreshPresetEnabledState()
```

[Разбор связанной реализации](symbols-0990.md#sym-989523)

Комментарий исходника

```
Sets channels as enabled/disabled based on the current object list
```

<a id="sym-989569"></a>

## UE::TraceTools::SFilterPresetList::RefreshFilterPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 56 · prototype

```
void UE::TraceTools::SFilterPresetList::RefreshFilterPresets()
```

[Разбор связанной реализации](symbols-0990.md#sym-989524)

Комментарий исходника

```
Refreshes the filter preset objects and child widgets
```

<a id="sym-989570"></a>

## UE::TraceTools::SFilterPresetList::HasAnyPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 60 · prototype

```
bool UE::TraceTools::SFilterPresetList::HasAnyPresets() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989528)

Комментарий исходника

```
Returns true if any Presets are applied
```

<a id="sym-989571"></a>

## UE::TraceTools::SFilterPresetList::EnableAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 63 · prototype

```
void UE::TraceTools::SFilterPresetList::EnableAllPresets()
```

[Разбор связанной реализации](symbols-0990.md#sym-989529)

Комментарий исходника

```
Enables all Presets
```

<a id="sym-989572"></a>

## UE::TraceTools::SFilterPresetList::DisableAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 66 · prototype

```
void UE::TraceTools::SFilterPresetList::DisableAllPresets()
```

[Разбор связанной реализации](symbols-0990.md#sym-989530)

Комментарий исходника

```
Disables any applied Presets
```

<a id="sym-989573"></a>

## UE::TraceTools::SFilterPresetList::RemoveAllPresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 69 · prototype

```
void UE::TraceTools::SFilterPresetList::RemoveAllPresets()
```

[Разбор связанной реализации](symbols-0990.md#sym-989531)

Комментарий исходника

```
Removes all Presets in the list
```

<a id="sym-989574"></a>

## UE::TraceTools::SFilterPresetList::AddFilterPreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 72 · prototype

```
TSharedRef<SFilterPreset> UE::TraceTools::SFilterPresetList::AddFilterPreset(const TSharedPtr<ITraceFilterPreset> FilterPreset)
```

[Разбор связанной реализации](symbols-0990.md#sym-989552)

Комментарий исходника

```
Adds a child widget for the specified filter preset object
```

<a id="sym-989575"></a>

## UE::TraceTools::SFilterPresetList::RemoveFilterPresetAndUpdate

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 75 · prototype

```
void UE::TraceTools::SFilterPresetList::RemoveFilterPresetAndUpdate(const TSharedRef<SFilterPreset> & PresetToRemove)
```

[Разбор связанной реализации](symbols-0990.md#sym-989554)

Комментарий исходника

```
Removes the child widget, and calls OnPresetsChanged to ensure the state is updated outside of this widget
```

<a id="sym-989576"></a>

## UE::TraceTools::SFilterPresetList::EnableOnlyThisPreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 78 · prototype

```
void UE::TraceTools::SFilterPresetList::EnableOnlyThisPreset(const TSharedRef<SFilterPreset> & PresetWidgetToEnable)
```

[Разбор связанной реализации](symbols-0990.md#sym-989553)

Комментарий исходника

```
Handler for when the enable only this button was clicked on a single preset
```

<a id="sym-989577"></a>

## UE::TraceTools::SFilterPresetList::TogglePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 80 · prototype

```
void UE::TraceTools::SFilterPresetList::TogglePreset(const TSharedPtr<ITraceFilterPreset> InPreset)
```

[Разбор связанной реализации](symbols-0990.md#sym-989547)

<a id="sym-989578"></a>

## UE::TraceTools::SFilterPresetList::IsPresetEnabled

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 81 · prototype

```
bool UE::TraceTools::SFilterPresetList::IsPresetEnabled(const TSharedPtr<ITraceFilterPreset> InPreset) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989548)

<a id="sym-989579"></a>

## UE::TraceTools::SFilterPresetList::SaveSettings

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 84 · prototype

```
void UE::TraceTools::SFilterPresetList::SaveSettings(const FString & IniFilename) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989526)

Комментарий исходника

```
Saves any settings to config that should be persistent between editor sessions
```

<a id="sym-989580"></a>

## UE::TraceTools::SFilterPresetList::LoadSettings

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 87 · prototype

```
void UE::TraceTools::SFilterPresetList::LoadSettings(const FString & IniFilename)
```

[Разбор связанной реализации](symbols-0990.md#sym-989527)

Комментарий исходника

```
Loads any settings to config that should be persistent between editor sessions
```

<a id="sym-989581"></a>

## UE::TraceTools::SFilterPresetList::MakeFilterPresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 89 · prototype

```
TSharedRef<SWidget> UE::TraceTools::SFilterPresetList::MakeFilterPresetsMenu()
```

[Разбор связанной реализации](symbols-0990.md#sym-989549)

<a id="sym-989582"></a>

## UE::TraceTools::SFilterPresetList::GenerateEnginePresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 90 · prototype

```
void UE::TraceTools::SFilterPresetList::GenerateEnginePresetsMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0990.md#sym-989532)

<a id="sym-989583"></a>

## UE::TraceTools::SFilterPresetList::GenerateLocalUserPresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 91 · prototype

```
void UE::TraceTools::SFilterPresetList::GenerateLocalUserPresetsMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0990.md#sym-989533)

<a id="sym-989584"></a>

## UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 92 · prototype

```
void UE::TraceTools::SFilterPresetList::GenerateCommonPresetEntries(FMenuBuilder & InSubMenuBuilder,const TSharedPtr<ITraceFilterPreset> & UserPreset)
```

[Разбор связанной реализации](symbols-0990.md#sym-989538)

<a id="sym-989585"></a>

## UE::TraceTools::SFilterPresetList::GenerateSharedUserPresetsMenu

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 93 · prototype

```
void UE::TraceTools::SFilterPresetList::GenerateSharedUserPresetsMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0990.md#sym-989535)

<a id="sym-989586"></a>

## UE::TraceTools::SFilterPresetList::DeletePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 96 · prototype

```
void UE::TraceTools::SFilterPresetList::DeletePreset(const TSharedRef<SFilterPreset> & PresetToDelete)
```

[Разбор связанной реализации](symbols-0990.md#sym-989555)

Комментарий исходника

```
Delete the preset object contained by the widget
```

<a id="sym-989587"></a>

## UE::TraceTools::SFilterPresetList::SavePreset

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 98 · prototype

```
void UE::TraceTools::SFilterPresetList::SavePreset(const TSharedRef<SFilterPreset> & PresetToSave)
```

[Разбор связанной реализации](symbols-0990.md#sym-989556)

Комментарий исходника

```
Save the preset object contained by the widget
```

<a id="sym-989588"></a>

## UE::TraceTools::SFilterPresetList::LoadEnginePresets

Source/Developer/TraceTools/Private/Widgets/SFilterPresetList.h, строка 101 · prototype

```
void UE::TraceTools::SFilterPresetList::LoadEnginePresets()
```

[Разбор связанной реализации](symbols-0990.md#sym-989559)

Комментарий исходника

```
Engine presets have a custom loading so they can be shared with the console commands from FTraceAuxiliary.
```

<a id="sym-989589"></a>

## UE::TraceTools::SLATE_IMPLEMENT_WIDGET

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 27 · function

```
UE::TraceTools::SLATE_IMPLEMENT_WIDGET(SToggleTraceButton)
```

Границы Ctags · строки 27–34

```
31 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "IsTraceRunning", IsTraceRunningAttribute, EInvalidateWidgetReason::Paint)
32 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "DynamicToolTipText", DynamicToolTipTextAttribute, EInvalidateWidgetReason::Paint)
33 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "LabelText", LabelTextAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-989590"></a>

## UE::TraceTools::SToggleTraceButton::SToggleTraceButton

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 36 · function

```
UE::TraceTools::SToggleTraceButton::SToggleTraceButton()
```

AST · строки 36–41

```
37 Инициализирует — : IsTraceRunningAttribute(*this) , DynamicToolTipTextAttribute(*this) , LabelTextAttribute(*this)
40 Пустое тело функции.
```

<a id="sym-989591"></a>

## UE::TraceTools::SToggleTraceButton::~SToggleTraceButton

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 43 · function

```
UE::TraceTools::SToggleTraceButton::~SToggleTraceButton()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-989592"></a>

## UE::TraceTools::SToggleTraceButton::Construct

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 48 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::TraceTools::SToggleTraceButton::Construct(const FArguments & InArgs)
```

AST · строки 48–108

```
50 Записывает в OnToggleTraceRequested значение InArgs._OnToggleTraceRequested
51 Вызывает IsTraceRunningAttribute.Assign(*this, InArgs._IsTraceRunning)
52 Вызывает DynamicToolTipTextAttribute.Assign(*this, InArgs._DynamicToolTipText)
53 Вызывает LabelTextAttribute.Assign(*this, InArgs._LabelText)
54 Записывает в ButtonSize значение InArgs._ButtonSize
55 Записывает в bShowStopButton значение InArgs._ShowStopButton
57 Операция — ChildSlot [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 3.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .ToolTipText(this, &SToggleTraceButton::GetRecordingButtonTooltipText) .OnClicked_Lambda([this]() { this->ToggleTrace_OnClicked(); return FReply::Handled(); }) .OnHovered_Lambda([this]() { this->bIsTraceRecordButtonHovered = true; }) .OnUnhovered_Lambda([this]() { this->bIsTraceRecordButtonHovered = false; }) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .ColorAndOpacity(this, &SToggleTraceButton::GetRecordingButtonColor) .Image(GetToggleTraceCenterBrush()) .Visibility(this, &SToggleTraceButton::GetStartTraceIconVisibility) ] + SOverlay::Slot() [ SNew(SImage) .ColorAndOpacity(this, &SToggleTraceButton::GetRecordingButtonOutlineColor) .Image(GetToggleTraceOutlineBrush()) .Visibility(this, &SToggleTraceButton::GetStartTraceIconVisibility) ] + SOverlay::Slot() [ SNew(SImage) .Image(GetToggleTraceStopBrush()) .Visibility(this, &SToggleTraceButton::GetStopTraceIconVisibility) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 2.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &SToggleTraceButton::GetRecordingButtonLabelText) ] ] ]
```

<a id="sym-989593"></a>

## UE::TraceTools::SToggleTraceButton::Construct::__anon9e94044a0102

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 65 · function

```
UE::TraceTools::SToggleTraceButton::Construct::__anon9e94044a0102()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Вызывает this->ToggleTrace_OnClicked()
65 Возвращает FReply::Handled()
```

<a id="sym-989594"></a>

## UE::TraceTools::SToggleTraceButton::Construct::__anon9e94044a0202

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 66 · function

```
UE::TraceTools::SToggleTraceButton::Construct::__anon9e94044a0202()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Записывает в this->bIsTraceRecordButtonHovered значение true
```

<a id="sym-989595"></a>

## UE::TraceTools::SToggleTraceButton::Construct::__anon9e94044a0302

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 67 · function

```
UE::TraceTools::SToggleTraceButton::Construct::__anon9e94044a0302()
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Записывает в this->bIsTraceRecordButtonHovered значение false
```

<a id="sym-989596"></a>

## UE::TraceTools::SToggleTraceButton::GetStartTraceIconVisibility

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 111 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION EVisibility UE::TraceTools::SToggleTraceButton::GetStartTraceIconVisibility() const
```

AST · строки 111–119

```
113 Если (GetStopTraceIconVisibility() == EVisibility::Hidden)
115   Возвращает EVisibility::Visible
118 Возвращает EVisibility::Hidden
```

<a id="sym-989597"></a>

## UE::TraceTools::SToggleTraceButton::GetStopTraceIconVisibility

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 121 · function

```
EVisibility UE::TraceTools::SToggleTraceButton::GetStopTraceIconVisibility() const
```

AST · строки 121–129

```
123 Если (bShowStopButton && bIsTraceRecordButtonHovered && IsTraceRunningAttribute.Get())
125   Возвращает EVisibility::Visible
128 Возвращает EVisibility::Hidden
```

<a id="sym-989598"></a>

## UE::TraceTools::SToggleTraceButton::GetRecordingButtonColor

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 131 · function

```
FSlateColor UE::TraceTools::SToggleTraceButton::GetRecordingButtonColor() const
```

AST · строки 131–139

```
133 Если (!IsTraceRunningAttribute.Get())
135   Возвращает FStyleColors::White
138 Возвращает FStyleColors::Error
```

<a id="sym-989599"></a>

## UE::TraceTools::SToggleTraceButton::GetRecordingButtonOutlineColor

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 141 · function

```
FSlateColor UE::TraceTools::SToggleTraceButton::GetRecordingButtonOutlineColor() const
```

AST · строки 141–151

```
143 Если (!IsTraceRunningAttribute.Get())
145   Записывает в ConnectionStartTime значение FSlateApplication::Get().GetCurrentTime()
146   Возвращает FLinearColor::White.CopyWithNewOpacity(0.5f)
149 Объявляет — double ElapsedTime = FSlateApplication::Get().GetCurrentTime() - ConnectionStartTime;
150 Возвращает FStyleColors::Error.GetColor(FWidgetStyle()).CopyWithNewOpacity(0.5f + 0.5f * FMath::MakePulsatingValue(ElapsedTime, 0.5f))
```

<a id="sym-989600"></a>

## UE::TraceTools::SToggleTraceButton::GetRecordingButtonTooltipText

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 153 · function

```
FText UE::TraceTools::SToggleTraceButton::GetRecordingButtonTooltipText() const
```

AST · строки 153–167

```
155 Объявляет — FText ToolTipText = DynamicToolTipTextAttribute.Get();
156 Если (ToolTipText.IsEmpty())
158   Если (!IsTraceRunningAttribute.Get())
160     Возвращает LOCTEXT("StartTracing", "Start tracing. The trace destination is set from the menu.")
163   Возвращает LOCTEXT("StopTracing", "Stop Tracing.")
166 Возвращает ToolTipText
```

<a id="sym-989601"></a>

## UE::TraceTools::SToggleTraceButton::GetRecordingButtonLabelText

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 169 · function

```
FText UE::TraceTools::SToggleTraceButton::GetRecordingButtonLabelText() const
```

Возвращает результат LabelTextAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает LabelTextAttribute.Get()
```

<a id="sym-989602"></a>

## UE::TraceTools::SToggleTraceButton::ToggleTrace_OnClicked

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 174 · function

```
void UE::TraceTools::SToggleTraceButton::ToggleTrace_OnClicked() const
```

Передаёт управление OnToggleTraceRequested.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает OnToggleTraceRequested.ExecuteIfBound()
```

<a id="sym-989603"></a>

## UE::TraceTools::SToggleTraceButton::GetToggleTraceCenterBrush

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 179 · function

```
const FSlateBrush * UE::TraceTools::SToggleTraceButton::GetToggleTraceCenterBrush() const
```

AST · строки 179–190

```
181 Выбор ветви — switch (ButtonSize)
183   Ветка EButtonSize::StatusBar
184     Возвращает FTraceToolsStyle::Get().GetBrush("ToggleTraceButton.RecordTraceCenter.StatusBar")
185   Ветка EButtonSize::SlimToolbar
186     Возвращает FTraceToolsStyle::Get().GetBrush("ToggleTraceButton.RecordTraceCenter.SlimToolbar")
189 Возвращает nullptr
```

<a id="sym-989604"></a>

## UE::TraceTools::SToggleTraceButton::GetToggleTraceOutlineBrush

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 192 · function

```
const FSlateBrush * UE::TraceTools::SToggleTraceButton::GetToggleTraceOutlineBrush() const
```

AST · строки 192–203

```
194 Выбор ветви — switch (ButtonSize)
196   Ветка EButtonSize::StatusBar
197     Возвращает FTraceToolsStyle::Get().GetBrush("ToggleTraceButton.RecordTraceOutline.StatusBar")
198   Ветка EButtonSize::SlimToolbar
199     Возвращает FTraceToolsStyle::Get().GetBrush("ToggleTraceButton.RecordTraceOutline.SlimToolbar")
202 Возвращает nullptr
```

<a id="sym-989605"></a>

## UE::TraceTools::SToggleTraceButton::GetToggleTraceStopBrush

Source/Developer/TraceTools/Private/Widgets/SToggleTraceButton.cpp, строка 205 · function

```
const FSlateBrush * UE::TraceTools::SToggleTraceButton::GetToggleTraceStopBrush() const
```

AST · строки 205–216

```
207 Выбор ветви — switch (ButtonSize)
209   Ветка EButtonSize::StatusBar
210     Возвращает FTraceToolsStyle::Get().GetBrush("ToggleTraceButton.TraceStop.StatusBar")
211   Ветка EButtonSize::SlimToolbar
212     Возвращает FTraceToolsStyle::Get().GetBrush("ToggleTraceButton.TraceStop.SlimToolbar")
215 Возвращает nullptr
```

<a id="sym-989606"></a>

## UE::TraceTools::STraceControl::STraceControl

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 23 · function

```
UE::TraceTools::STraceControl::STraceControl()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-989607"></a>

## UE::TraceTools::STraceControl::~STraceControl

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 27 · function

```
UE::TraceTools::STraceControl::~STraceControl()
```

AST · строки 27–33

```
29 Если (bAutoDetectSelectedSession && SessionManager.IsValid())
31   Вызывает SessionManager->OnInstanceSelectionChanged().RemoveAll(this)
```

<a id="sym-989608"></a>

## UE::TraceTools::STraceControl::Construct

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 35 · function

```
void UE::TraceTools::STraceControl::Construct(const FArguments & InArgs,TSharedPtr<ITraceController> InTraceController)
```

AST · строки 35–82

```
37 Записывает в TraceController значение InTraceController
38 Записывает в bAutoDetectSelectedSession значение InArgs._AutoDetectSelectedSession
40 Записывает в UICommandList значение MakeShareable(new FUICommandList)
42 Записывает в SessionFilterService значение MakeShareable(new FSessionTraceControllerFilterService(InTraceController))
44 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 4.0f, 0.0f, 0.0f) .AutoHeight() [ SAssignNew(Toolbar, STraceControlToolbar, UICommandList.ToSharedRef(), InTraceController) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) [ SAssignNew(TraceDataFilterWidget, STraceDataFilterWidget, InTraceController, SessionFilterService) ] ]
62 Если (bAutoDetectSelectedSession)
64   Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
65   Записывает в SessionManager значение SessionServicesModule.GetSessionManager()
67   Если (SessionManager.IsValid())
71     Вызывает SessionManager->OnInstanceSelectionChanged().AddRaw(this, &STraceControl::OnInstanceSelectionChanged)
74   Вызывает TraceDataFilterWidget->SetWarningBannerText(LOCTEXT("NoSessionSelectedWarning", "Please select an active instance from the Session Browser."))
76   Объявляет — const TArray<TSharedPtr<ISessionInstanceInfo>> CurrentSelectedSessions = SessionManager->GetSelectedInstances();
77   Перебор — for (TSharedPtr<ISessionInstanceInfo> Instance : CurrentSelectedSessions)
79     Вызывает OnInstanceSelectionChanged(Instance, true)
```

<a id="sym-989609"></a>

## UE::TraceTools::STraceControl::Tick

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 84 · function

```
void UE::TraceTools::STraceControl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 84–108

```
86 Обновляет AccumulatedTime операцией += с InDeltaTime
88 Объявляет — constexpr double UpdateTime = 1.0f;
90 Если (InstanceId.IsValid() && AccumulatedTime > UpdateTime)
92   Вызывает TraceController->WithInstance(InstanceId, [](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.SendStatusUpdateRequest(); Commands.SendChannelUpdateRequest(); })
98   Если (!SessionFilterService->HasSettings())
100     Вызывает TraceController->WithInstance(InstanceId, [](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.SendSettingsUpdateRequest(); })
106   Записывает в AccumulatedTime значение 0.0f
```

<a id="sym-989610"></a>

## UE::TraceTools::STraceControl::Tick::__anon0fc2f3ed0102

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 93 · function

```
UE::TraceTools::STraceControl::Tick::__anon0fc2f3ed0102(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — []
94 Вызывает Commands.SendStatusUpdateRequest()
95 Вызывает Commands.SendChannelUpdateRequest()
```

<a id="sym-989611"></a>

## UE::TraceTools::STraceControl::Tick::__anon0fc2f3ed0202

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 101 · function

```
UE::TraceTools::STraceControl::Tick::__anon0fc2f3ed0202(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — []
102 Вызывает Commands.SendSettingsUpdateRequest()
```

<a id="sym-989612"></a>

## UE::TraceTools::STraceControl::SetInstanceId

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 110 · function

```
void UE::TraceTools::STraceControl::SetInstanceId(const FGuid & Id)
```

AST · строки 110–144

```
112 Записывает в InstanceId значение Id
113 Вызывает Toolbar->SetInstanceId(Id)
114 Вызывает SessionFilterService->SetInstanceId(Id)
116 Если (InstanceId.IsValid())
118   Вызывает TraceController->SendDiscoveryRequest(FGuid(), Id)
120   Вызывает TraceController->WithInstance(InstanceId, [](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.SendStatusUpdateRequest(); Commands.SendChannelUpdateRequest(); })
127 Ветка препроцессора — #if !WITH_EDITOR
128   Если (Id == FApp::GetInstanceId())
130     Вызывает TraceDataFilterWidget->SetWarningBannerText(LOCTEXT("SessionCannotBeControlledWarning", "Unreal Session Frontend cannot be controlled by this tool. Please select another active instance from the Session Browser."))
132   Иначе
134     Если (bAutoDetectSelectedSession)
136       Вызывает TraceDataFilterWidget->SetWarningBannerText(LOCTEXT("NoSessionSelectedWarning", "Please select an active instance from the Session Browser."))
138     Иначе
140       Вызывает TraceDataFilterWidget->SetWarningBannerText(FText::GetEmpty())
```

<a id="sym-989613"></a>

## UE::TraceTools::STraceControl::SetInstanceId::__anon0fc2f3ed0302

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 121 · function

```
UE::TraceTools::STraceControl::SetInstanceId::__anon0fc2f3ed0302(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — []
122 Вызывает Commands.SendStatusUpdateRequest()
123 Вызывает Commands.SendChannelUpdateRequest()
```

<a id="sym-989614"></a>

## UE::TraceTools::STraceControl::OnInstanceSelectionChanged

Source/Developer/TraceTools/Private/Widgets/STraceControl.cpp, строка 146 · function

```
void UE::TraceTools::STraceControl::OnInstanceSelectionChanged(const TSharedPtr<ISessionInstanceInfo> & InstanceInfo,bool bSelected)
```

AST · строки 146–171

```
148 Если (!InstanceInfo.IsValid())
150   Завершает вызов без значения
153 Если (bSelected)
155   Вызывает SelectedSessionsIds.Add(InstanceInfo->GetInstanceId())
157 Иначе
159   Вызывает SelectedSessionsIds.Remove(InstanceInfo->GetInstanceId())
162 Если (SelectedSessionsIds.Num() == 1)
164   Вызывает SetInstanceId(*SelectedSessionsIds.begin())
166 Иначе
168   Вызывает InstanceId.Invalidate()
169   Вызывает SetInstanceId(InstanceId)
```

<a id="sym-989615"></a>

## UE::TraceTools::STraceControl::STraceControl

Source/Developer/TraceTools/Private/Widgets/STraceControl.h, строка 23 · prototype

```
UE::TraceTools::STraceControl::STraceControl()
```

[Разбор связанной реализации](symbols-0990.md#sym-989606)

Комментарий исходника

```
Default constructor.
```

<a id="sym-989616"></a>

## UE::TraceTools::STraceControl::~STraceControl

Source/Developer/TraceTools/Private/Widgets/STraceControl.h, строка 26 · prototype

```
UE::TraceTools::STraceControl::~STraceControl()
```

[Разбор связанной реализации](symbols-0990.md#sym-989607)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-989617"></a>

## UE::TraceTools::STraceControl::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Private/Widgets/STraceControl.h, строка 28 · function

```
UE::TraceTools::STraceControl::SLATE_BEGIN_ARGS(STraceControl)
```

AST · строки 28–30

```
29 Инициализирует — : _AutoDetectSelectedSession(false)
30 Пустое тело функции.
```

<a id="sym-989618"></a>

## UE::TraceTools::STraceControl::SLATE_ARGUMENT

Source/Developer/TraceTools/Private/Widgets/STraceControl.h, строка 33 · prototype

```
UE::TraceTools::STraceControl::SLATE_ARGUMENT(bool,AutoDetectSelectedSession)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Specifies if the widget should autodetect the selected session in Session Browser. If false, the SessionId will need to be set manually.
```

<a id="sym-989619"></a>

## UE::TraceTools::STraceControl::SetInstanceId

Source/Developer/TraceTools/Private/Widgets/STraceControl.h, строка 41 · prototype

```
void UE::TraceTools::STraceControl::SetInstanceId(const FGuid & Id)
```

[Разбор связанной реализации](symbols-0990.md#sym-989612)

Комментарий исходника

```
Sets the InstanceId to control. Supports invalid guid value for disabled state.
```

<a id="sym-989620"></a>

## UE::TraceTools::STraceControl::Tick

Source/Developer/TraceTools/Private/Widgets/STraceControl.h, строка 43 · prototype

```
void UE::TraceTools::STraceControl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0990.md#sym-989609)

<a id="sym-989621"></a>

## UE::TraceTools::STraceControl::OnInstanceSelectionChanged

Source/Developer/TraceTools/Private/Widgets/STraceControl.h, строка 46 · prototype

```
void UE::TraceTools::STraceControl::OnInstanceSelectionChanged(const TSharedPtr<class ISessionInstanceInfo> &,bool)
```

[Разбор связанной реализации](symbols-0990.md#sym-989614)

<a id="sym-989622"></a>

## UE::TraceTools::STraceControlToolbar::STraceControlToolbar

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 26 · function

```
UE::TraceTools::STraceControlToolbar::STraceControlToolbar()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-989623"></a>

## UE::TraceTools::STraceControlToolbar::~STraceControlToolbar

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 30 · function

```
UE::TraceTools::STraceControlToolbar::~STraceControlToolbar()
```

AST · строки 30–33

```
32 Вызывает TraceController->OnStatusReceived().RemoveAll(this)
```

<a id="sym-989624"></a>

## UE::TraceTools::STraceControlToolbar::Construct

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 36 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::TraceTools::STraceControlToolbar::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & CommandList,TSharedPtr<ITraceController> InTraceController)
```

AST · строки 36–125

```
38 Вызывает InitializeSettings()
40 Вызывает FTraceControlCommands::Register()
41 Записывает в TraceController значение InTraceController
43 Записывает в OnStatusReceivedDelegate значение TraceController->OnStatusReceived().AddRaw(this, &STraceControlToolbar::OnTraceStatusUpdated)
45 Вызывает BindCommands(CommandList)
48 Объявляет — FSlimHorizontalToolBarBuilder Toolbar(CommandList, FMultiBoxCustomization::None);
50 Вызывает Toolbar.SetStyle(&FTraceToolsStyle::Get(), "TraceControlToolbar")
51 Вызывает Toolbar.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceControlToolbar::BuildTraceTargetMenu, CommandList), TAttribute<FText>::CreateSP(this, &STraceControlToolbar::GetTraceTargetLabelText), TAttribute<FText>::CreateSP(this, &STraceControlToolbar::GetTraceTargetTooltipText), TAttribute<FSlateIcon>::CreateSP(this, &STraceControlToolbar::GetTraceTargetIcon), false)
59 Вызывает Toolbar.AddSeparator()
61 Вызывает Toolbar.SetLabelVisibility(EVisibility::Collapsed)
63 Объявляет — TSharedRef<SWidget> ToggleTraceWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SToggleTraceButton) .OnToggleTraceRequested(this, &STraceControlToolbar::ToggleTrace_Execute) .IsTraceRunning_Lambda([this]() {return bIsTracing; }) .IsEnabled(this, &STraceControlToolbar::ToggleTrace_CanExecute) .ButtonSize(SToggleTraceButton::EButtonSize::SlimToolbar) ];
77 Вызывает Toolbar.AddToolBarWidget(ToggleTraceWidget)
79 Вызывает Toolbar.AddToolBarButton(FTraceControlCommands::Get().TraceSnapshot)
81 Вызывает Toolbar.AddSeparator()
83 Объявляет — TSharedRef<SWidget> PauseResumeWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 3.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .ToolTipText(this, &STraceControlToolbar::TogglePauseResume_GetTooltip) .OnClicked(this, &STraceControlToolbar::TogglePauseResume_OnClicked) .IsEnabled(this, &STraceControlToolbar::TogglePauseResume_CanExecute) .Content() [ SNew(SImage) .Image(this, &STraceControlToolbar::GetPauseResumeBrush) .ColorAndOpacity(FStyleColors::Foreground) ] ];
104 Вызывает Toolbar.AddWidget(PauseResumeWidget)
106 Вызывает Toolbar.AddSeparator()
108 Вызывает Toolbar.AddToolBarButton(FTraceControlCommands::Get().TraceBookmark)
109 Вызывает Toolbar.AddToolBarButton(FTraceControlCommands::Get().TraceScreenshot)
111 Вызывает Toolbar.AddSeparator()
113 Вызывает Toolbar.AddToolBarButton(FTraceControlCommands::Get().ToggleStatNamedEvents)
116 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ Toolbar.MakeWidget() ] ]
```

<a id="sym-989625"></a>

## UE::TraceTools::STraceControlToolbar::Construct::__anonf07d15c00102

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 71 · function

```
UE::TraceTools::STraceControlToolbar::Construct::__anonf07d15c00102()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Возвращает bIsTracing
```

<a id="sym-989626"></a>

## UE::TraceTools::STraceControlToolbar::BuildTraceTargetMenu

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 128 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::TraceTools::STraceControlToolbar::BuildTraceTargetMenu(const TSharedRef<FUICommandList> CommandList)
```

AST · строки 128–138

```
130 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, CommandList);
132 Вызывает MenuBuilder.SetSearchable(false)
134 Вызывает MenuBuilder.AddMenuEntry(FTraceControlCommands::Get().SetTraceTargetServer)
135 Вызывает MenuBuilder.AddMenuEntry(FTraceControlCommands::Get().SetTraceTargetFile)
137 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-989627"></a>

## UE::TraceTools::STraceControlToolbar::BindCommands

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 140 · function

```
void UE::TraceTools::STraceControlToolbar::BindCommands(const TSharedRef<FUICommandList> & CommandList)
```

AST · строки 140–166

```
142 Вызывает CommandList->MapAction(FTraceControlCommands::Get().SetTraceTargetServer, FExecuteAction::CreateSP(this, &STraceControlToolbar::SetTraceTarget_Execute, ETraceTarget::Server), FCanExecuteAction::CreateSP(this, &STraceControlToolbar::SetTraceTarget_CanExecute))
146 Вызывает CommandList->MapAction(FTraceControlCommands::Get().SetTraceTargetFile, FExecuteAction::CreateSP(this, &STraceControlToolbar::SetTraceTarget_Execute, ETraceTarget::File), FCanExecuteAction::CreateSP(this, &STraceControlToolbar::SetTraceTarget_CanExecute))
150 Вызывает CommandList->MapAction(FTraceControlCommands::Get().TraceSnapshot, FExecuteAction::CreateSP(this, &STraceControlToolbar::TraceSnapshot_Execute), FCanExecuteAction::CreateSP(this, &STraceControlToolbar::TraceSnapshot_CanExecute))
154 Вызывает CommandList->MapAction(FTraceControlCommands::Get().TraceBookmark, FExecuteAction::CreateSP(this, &STraceControlToolbar::TraceBookmark_Execute), FCanExecuteAction::CreateSP(this, &STraceControlToolbar::TraceBookmark_CanExecute))
158 Вызывает CommandList->MapAction(FTraceControlCommands::Get().TraceScreenshot, FExecuteAction::CreateSP(this, &STraceControlToolbar::TraceScreenshot_Execute), FCanExecuteAction::CreateSP(this, &STraceControlToolbar::TraceScreenshot_CanExecute))
162 Вызывает CommandList->MapAction(FTraceControlCommands::Get().ToggleStatNamedEvents, FExecuteAction::CreateSP(this, &STraceControlToolbar::ToggleStatNamedEvents_Execute), FCanExecuteAction::CreateSP(this, &STraceControlToolbar::ToggleStatNamedEvents_CanExecute), FIsActionChecked::CreateSP(this, &STraceControlToolbar::ToggleStatNamedEvents_IsChecked))
```

<a id="sym-989628"></a>

## UE::TraceTools::STraceControlToolbar::InitializeSettings

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 168 · function

```
void UE::TraceTools::STraceControlToolbar::InitializeSettings()
```

AST · строки 168–185

```
170 Объявляет — TSharedPtr<FInternetAddr> RecorderAddr;
171 Если (ISocketSubsystem* Sockets = ISocketSubsystem::Get())
173   Объявляет — bool bCanBindAll = false;
174   Записывает в RecorderAddr значение Sockets->GetLocalHostAddr(*GLog, bCanBindAll)
177 Если (RecorderAddr.IsValid())
179   Записывает в TraceHostAddr значение RecorderAddr->ToString(false)
181 Иначе
183   Записывает в TraceHostAddr значение TEXT("127.0.0.1")
```

<a id="sym-989629"></a>

## UE::TraceTools::STraceControlToolbar::SetTraceTarget_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 187 · function

```
bool UE::TraceTools::STraceControlToolbar::SetTraceTarget_CanExecute() const
```

AST · строки 187–190

```
189 Возвращает IsInstanceAvailable() && !bIsTracing
```

<a id="sym-989630"></a>

## UE::TraceTools::STraceControlToolbar::SetTraceTarget_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 192 · function

```
void UE::TraceTools::STraceControlToolbar::SetTraceTarget_Execute(ETraceTarget InTraceTarget)
```

Выполняет присваивание TraceTarget из InTraceTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в TraceTarget значение InTraceTarget
```

<a id="sym-989631"></a>

## UE::TraceTools::STraceControlToolbar::IsInstanceAvailable

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 197 · function

```
bool UE::TraceTools::STraceControlToolbar::IsInstanceAvailable() const
```

AST · строки 197–200

```
199 Возвращает InstanceId.IsValid() && TraceController->HasAvailableInstance(InstanceId) && bIsTracingAvailable
```

<a id="sym-989632"></a>

## UE::TraceTools::STraceControlToolbar::ToggleTrace_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 202 · function

```
bool UE::TraceTools::STraceControlToolbar::ToggleTrace_CanExecute() const
```

Возвращает результат IsInstanceAvailable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает IsInstanceAvailable()
```

<a id="sym-989633"></a>

## UE::TraceTools::STraceControlToolbar::ToggleTrace_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 207 · function

```
void UE::TraceTools::STraceControlToolbar::ToggleTrace_Execute()
```

AST · строки 207–232

```
209 Если (!bIsTracing)
211   Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { if (TraceTarget == ETraceTarget::Server) { Commands.Send(TraceHostAddr, TEXT("")); } else if (TraceTarget == ETraceTarget::File) { Commands.File(TEXT(""), TEXT("")); } })
222   Записывает в bIsTracing значение true
224 Иначе
226   Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.Stop(); })
230   Записывает в bIsTracing значение false
```

<a id="sym-989634"></a>

## UE::TraceTools::STraceControlToolbar::ToggleTrace_Execute::__anonf07d15c00202

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 212 · function

```
UE::TraceTools::STraceControlToolbar::ToggleTrace_Execute::__anonf07d15c00202(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 212–221

```
211 Захват лямбды — [&]
213 Если (TraceTarget == ETraceTarget::Server)
215   Вызывает Commands.Send(TraceHostAddr, TEXT(""))
217 Иначе
217   Если (TraceTarget == ETraceTarget::File)
219     Вызывает Commands.File(TEXT(""), TEXT(""))
```

<a id="sym-989635"></a>

## UE::TraceTools::STraceControlToolbar::ToggleTrace_Execute::__anonf07d15c00302

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 227 · function

```
UE::TraceTools::STraceControlToolbar::ToggleTrace_Execute::__anonf07d15c00302(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [&]
228 Вызывает Commands.Stop()
```

<a id="sym-989636"></a>

## UE::TraceTools::STraceControlToolbar::TraceSnapshot_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 234 · function

```
bool UE::TraceTools::STraceControlToolbar::TraceSnapshot_CanExecute() const
```

Возвращает результат IsInstanceAvailable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает IsInstanceAvailable()
```

<a id="sym-989637"></a>

## UE::TraceTools::STraceControlToolbar::TraceSnapshot_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 239 · function

```
void UE::TraceTools::STraceControlToolbar::TraceSnapshot_Execute()
```

AST · строки 239–252

```
241 Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { if (TraceTarget == ETraceTarget::Server) { Commands.SnapshotSend(TraceHostAddr); } else if (TraceTarget == ETraceTarget::File) { Commands.SnapshotFile(TEXT("")); } })
```

<a id="sym-989638"></a>

## UE::TraceTools::STraceControlToolbar::TraceSnapshot_Execute::__anonf07d15c00402

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 242 · function

```
UE::TraceTools::STraceControlToolbar::TraceSnapshot_Execute::__anonf07d15c00402(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 242–251

```
241 Захват лямбды — [&]
243 Если (TraceTarget == ETraceTarget::Server)
245   Вызывает Commands.SnapshotSend(TraceHostAddr)
247 Иначе
247   Если (TraceTarget == ETraceTarget::File)
249     Вызывает Commands.SnapshotFile(TEXT(""))
```

<a id="sym-989639"></a>

## UE::TraceTools::STraceControlToolbar::TraceBookmark_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 254 · function

```
bool UE::TraceTools::STraceControlToolbar::TraceBookmark_CanExecute() const
```

AST · строки 254–257

```
256 Возвращает IsInstanceAvailable() && bIsTracing && !bIsPaused
```

<a id="sym-989640"></a>

## UE::TraceTools::STraceControlToolbar::TraceBookmark_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 259 · function

```
void UE::TraceTools::STraceControlToolbar::TraceBookmark_Execute()
```

AST · строки 259–266

```
261 Объявляет — const FString BookmarkName = FDateTime::Now().ToString(TEXT("Bookmark_%Y%m%d_%H%M%S"));
262 Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.Bookmark(BookmarkName); })
```

<a id="sym-989641"></a>

## UE::TraceTools::STraceControlToolbar::TraceBookmark_Execute::__anonf07d15c00502

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 263 · function

```
UE::TraceTools::STraceControlToolbar::TraceBookmark_Execute::__anonf07d15c00502(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [&]
264 Вызывает Commands.Bookmark(BookmarkName)
```

<a id="sym-989642"></a>

## UE::TraceTools::STraceControlToolbar::TraceScreenshot_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 268 · function

```
bool UE::TraceTools::STraceControlToolbar::TraceScreenshot_CanExecute() const
```

AST · строки 268–271

```
270 Возвращает IsInstanceAvailable() && bIsTracing && !bIsPaused
```

<a id="sym-989643"></a>

## UE::TraceTools::STraceControlToolbar::TraceScreenshot_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 273 · function

```
void UE::TraceTools::STraceControlToolbar::TraceScreenshot_Execute()
```

AST · строки 273–279

```
275 Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.Screenshot(TEXT(""), false); })
```

<a id="sym-989644"></a>

## UE::TraceTools::STraceControlToolbar::TraceScreenshot_Execute::__anonf07d15c00602

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 276 · function

```
UE::TraceTools::STraceControlToolbar::TraceScreenshot_Execute::__anonf07d15c00602(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 276–278

```
275 Захват лямбды — [&]
277 Вызывает Commands.Screenshot(TEXT(""), false)
```

<a id="sym-989645"></a>

## UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 281 · function

```
bool UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_CanExecute() const
```

Возвращает результат IsInstanceAvailable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает IsInstanceAvailable()
```

<a id="sym-989646"></a>

## UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_IsChecked

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 286 · function

```
bool UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_IsChecked() const
```

AST · строки 286–289

```
288 Возвращает bAreStatNamedEventsEnabled
```

<a id="sym-989647"></a>

## UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 291 · function

```
void UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_Execute()
```

AST · строки 291–298

```
293 Записывает в bAreStatNamedEventsEnabled значение !bAreStatNamedEventsEnabled
294 Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.SetStatNamedEventsEnabled(bAreStatNamedEventsEnabled); })
```

<a id="sym-989648"></a>

## UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_Execute::__anonf07d15c00702

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 295 · function

```
UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_Execute::__anonf07d15c00702(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [&]
296 Вызывает Commands.SetStatNamedEventsEnabled(bAreStatNamedEventsEnabled)
```

<a id="sym-989649"></a>

## UE::TraceTools::STraceControlToolbar::GetTraceTargetLabelText

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 300 · function

```
FText UE::TraceTools::STraceControlToolbar::GetTraceTargetLabelText() const
```

AST · строки 300–308

```
302 Если (TraceTarget == ETraceTarget::Server)
304   Возвращает LOCTEXT("TraceTargetServerLabel", "Server")
307 Возвращает LOCTEXT("TraceTargetFileLabel", "File")
```

<a id="sym-989650"></a>

## UE::TraceTools::STraceControlToolbar::GetTraceTargetTooltipText

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 310 · function

```
FText UE::TraceTools::STraceControlToolbar::GetTraceTargetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TraceTargetTooltip", "Set the trace target. Can only be set when trace is not running.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает LOCTEXT("TraceTargetTooltip", "Set the trace target. Can only be set when trace is not running.")
```

<a id="sym-989651"></a>

## UE::TraceTools::STraceControlToolbar::GetTraceTargetIcon

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 315 · function

```
FSlateIcon UE::TraceTools::STraceControlToolbar::GetTraceTargetIcon() const
```

AST · строки 315–323

```
317 Если (TraceTarget == ETraceTarget::Server)
319   Возвращает FSlateIcon(FTraceToolsStyle::GetStyleSetName(), "TraceControl.SetTraceTargetServer")
322 Возвращает FSlateIcon(FTraceToolsStyle::GetStyleSetName(), "TraceControl.SetTraceTargetFile")
```

<a id="sym-989652"></a>

## UE::TraceTools::STraceControlToolbar::OnTraceStatusUpdated

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 325 · function

```
void UE::TraceTools::STraceControlToolbar::OnTraceStatusUpdated(const FTraceStatus & InStatus,FTraceStatus::EUpdateType InUpdateType,ITraceControllerCommands & Commands)
```

AST · строки 325–345

```
327 Если (!InstanceId.IsValid() || InstanceId != InStatus.InstanceId)
329   Завершает вызов без значения
332 Записывает в bIsTracing значение InStatus.bIsTracing
333 Записывает в bIsPaused значение InStatus.bIsPaused
334 Записывает в bAreStatNamedEventsEnabled значение InStatus.bAreStatNamedEventsEnabled
335 Записывает в bIsTracingAvailable значение InStatus.TraceSystemStatus != FTraceStatus::ETraceSystemStatus::NotAvailable
337 Если (InStatus.TraceSystemStatus == FTraceStatus::ETraceSystemStatus::TracingToServer)
339   Записывает в TraceTarget значение ETraceTarget::Server
341 Иначе
341   Если (InStatus.TraceSystemStatus == FTraceStatus::ETraceSystemStatus::TracingToFile)
343     Записывает в TraceTarget значение ETraceTarget::File
```

<a id="sym-989653"></a>

## UE::TraceTools::STraceControlToolbar::TogglePauseResume_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 347 · function

```
bool UE::TraceTools::STraceControlToolbar::TogglePauseResume_CanExecute() const
```

AST · строки 347–350

```
349 Возвращает IsInstanceAvailable() && bIsTracing
```

<a id="sym-989654"></a>

## UE::TraceTools::STraceControlToolbar::TogglePauseResume_OnClicked

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 352 · function

```
FReply UE::TraceTools::STraceControlToolbar::TogglePauseResume_OnClicked()
```

AST · строки 352–372

```
354 Если (bIsPaused)
356   Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.Resume(); })
360   Записывает в bIsPaused значение false
362 Иначе
364   Вызывает TraceController->WithInstance(InstanceId, [&](const FTraceStatus& Status, ITraceControllerCommands& Commands) { Commands.Pause(); })
368   Записывает в bIsPaused значение true
371 Возвращает FReply::Handled()
```

<a id="sym-989655"></a>

## UE::TraceTools::STraceControlToolbar::TogglePauseResume_OnClicked::__anonf07d15c00802

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 357 · function

```
UE::TraceTools::STraceControlToolbar::TogglePauseResume_OnClicked::__anonf07d15c00802(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [&]
358 Вызывает Commands.Resume()
```

<a id="sym-989656"></a>

## UE::TraceTools::STraceControlToolbar::TogglePauseResume_OnClicked::__anonf07d15c00902

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 365 · function

```
UE::TraceTools::STraceControlToolbar::TogglePauseResume_OnClicked::__anonf07d15c00902(const FTraceStatus& Status, ITraceControllerCommands& Commands)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [&]
366 Вызывает Commands.Pause()
```

<a id="sym-989657"></a>

## UE::TraceTools::STraceControlToolbar::GetPauseResumeBrush

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 374 · function

```
const FSlateBrush * UE::TraceTools::STraceControlToolbar::GetPauseResumeBrush() const
```

AST · строки 374–382

```
376 Если (bIsPaused)
378   Возвращает FTraceToolsStyle::GetBrush("TraceControl.ResumeTrace.Small")
381 Возвращает FTraceToolsStyle::GetBrush("TraceControl.PauseTrace.Small")
```

<a id="sym-989658"></a>

## UE::TraceTools::STraceControlToolbar::TogglePauseResume_GetTooltip

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 384 · function

```
FText UE::TraceTools::STraceControlToolbar::TogglePauseResume_GetTooltip() const
```

AST · строки 384–392

```
386 Если (bIsPaused)
388   Возвращает LOCTEXT("ResumeTraceTooltip", "Enable the channels that were enabled before trace was paused.")
391 Возвращает LOCTEXT("PauseTraceTooltip", "Disable all the trace channels and save the channel list so they can be enabled again with the resume command.")
```

<a id="sym-989659"></a>

## UE::TraceTools::STraceControlToolbar::SetInstanceId

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 394 · function

```
void UE::TraceTools::STraceControlToolbar::SetInstanceId(const FGuid & Id)
```

AST · строки 394–398

```
396 Записывает в InstanceId значение Id
397 Вызывает Reset()
```

<a id="sym-989660"></a>

## UE::TraceTools::STraceControlToolbar::Reset

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.cpp, строка 400 · function

```
void UE::TraceTools::STraceControlToolbar::Reset()
```

AST · строки 400–407

```
402 Записывает в TraceTarget значение ETraceTarget::Server
403 Записывает в bIsTracing значение false
404 Записывает в bIsPaused значение false
405 Записывает в bAreStatNamedEventsEnabled значение false
406 Записывает в bIsTracingAvailable значение false
```

<a id="sym-989661"></a>

## UE::TraceTools::STraceControlToolbar::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 33 · function

```
UE::TraceTools::STraceControlToolbar::SLATE_BEGIN_ARGS(STraceControlToolbar)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-989662"></a>

## UE::TraceTools::STraceControlToolbar::STraceControlToolbar

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 38 · prototype

```
UE::TraceTools::STraceControlToolbar::STraceControlToolbar()
```

[Разбор связанной реализации](symbols-0990.md#sym-989622)

<a id="sym-989663"></a>

## UE::TraceTools::STraceControlToolbar::~STraceControlToolbar

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 39 · prototype

```
UE::TraceTools::STraceControlToolbar::~STraceControlToolbar()
```

[Разбор связанной реализации](symbols-0990.md#sym-989623)

<a id="sym-989664"></a>

## UE::TraceTools::STraceControlToolbar::Construct

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 41 · prototype

```
void UE::TraceTools::STraceControlToolbar::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & CommandList,TSharedPtr<ITraceController> InTraceController)
```

Реализация для этой записи пока не установлена.

<a id="sym-989665"></a>

## UE::TraceTools::STraceControlToolbar::SetInstanceId

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 43 · prototype

```
void UE::TraceTools::STraceControlToolbar::SetInstanceId(const FGuid & Id)
```

[Разбор связанной реализации](symbols-0990.md#sym-989659)

<a id="sym-989666"></a>

## UE::TraceTools::STraceControlToolbar::BindCommands

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 46 · prototype

```
void UE::TraceTools::STraceControlToolbar::BindCommands(const TSharedRef<FUICommandList> & CommandList)
```

[Разбор связанной реализации](symbols-0990.md#sym-989627)

<a id="sym-989667"></a>

## UE::TraceTools::STraceControlToolbar::BuildTraceTargetMenu

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::TraceTools::STraceControlToolbar::BuildTraceTargetMenu(const TSharedRef<FUICommandList> CommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-989668"></a>

## UE::TraceTools::STraceControlToolbar::GetTraceTargetLabelText

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 49 · prototype

```
FText UE::TraceTools::STraceControlToolbar::GetTraceTargetLabelText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989649)

<a id="sym-989669"></a>

## UE::TraceTools::STraceControlToolbar::GetTraceTargetTooltipText

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 50 · prototype

```
FText UE::TraceTools::STraceControlToolbar::GetTraceTargetTooltipText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989650)

<a id="sym-989670"></a>

## UE::TraceTools::STraceControlToolbar::GetTraceTargetIcon

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 51 · prototype

```
FSlateIcon UE::TraceTools::STraceControlToolbar::GetTraceTargetIcon() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989651)

<a id="sym-989671"></a>

## UE::TraceTools::STraceControlToolbar::OnTraceStatusUpdated

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 53 · prototype

```
void UE::TraceTools::STraceControlToolbar::OnTraceStatusUpdated(const FTraceStatus & InStatus,FTraceStatus::EUpdateType InUpdateType,ITraceControllerCommands & Commands)
```

[Разбор связанной реализации](symbols-0990.md#sym-989652)

<a id="sym-989672"></a>

## UE::TraceTools::STraceControlToolbar::InitializeSettings

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 54 · prototype

```
void UE::TraceTools::STraceControlToolbar::InitializeSettings()
```

[Разбор связанной реализации](symbols-0990.md#sym-989628)

<a id="sym-989673"></a>

## UE::TraceTools::STraceControlToolbar::SetTraceTarget_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 56 · prototype

```
bool UE::TraceTools::STraceControlToolbar::SetTraceTarget_CanExecute() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989629)

<a id="sym-989674"></a>

## UE::TraceTools::STraceControlToolbar::SetTraceTarget_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 57 · prototype

```
void UE::TraceTools::STraceControlToolbar::SetTraceTarget_Execute(ETraceTarget InTraceTarget)
```

[Разбор связанной реализации](symbols-0990.md#sym-989630)

<a id="sym-989675"></a>

## UE::TraceTools::STraceControlToolbar::ToggleTrace_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 59 · prototype

```
bool UE::TraceTools::STraceControlToolbar::ToggleTrace_CanExecute() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989632)

<a id="sym-989676"></a>

## UE::TraceTools::STraceControlToolbar::ToggleTrace_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 60 · prototype

```
void UE::TraceTools::STraceControlToolbar::ToggleTrace_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989633)

<a id="sym-989677"></a>

## UE::TraceTools::STraceControlToolbar::TraceSnapshot_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 62 · prototype

```
bool UE::TraceTools::STraceControlToolbar::TraceSnapshot_CanExecute() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989636)

<a id="sym-989678"></a>

## UE::TraceTools::STraceControlToolbar::TraceSnapshot_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 63 · prototype

```
void UE::TraceTools::STraceControlToolbar::TraceSnapshot_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989637)

<a id="sym-989679"></a>

## UE::TraceTools::STraceControlToolbar::TraceBookmark_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 65 · prototype

```
bool UE::TraceTools::STraceControlToolbar::TraceBookmark_CanExecute() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989639)

<a id="sym-989680"></a>

## UE::TraceTools::STraceControlToolbar::TraceBookmark_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 66 · prototype

```
void UE::TraceTools::STraceControlToolbar::TraceBookmark_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989640)

<a id="sym-989681"></a>

## UE::TraceTools::STraceControlToolbar::TraceScreenshot_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 68 · prototype

```
bool UE::TraceTools::STraceControlToolbar::TraceScreenshot_CanExecute() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989642)

<a id="sym-989682"></a>

## UE::TraceTools::STraceControlToolbar::TraceScreenshot_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 69 · prototype

```
void UE::TraceTools::STraceControlToolbar::TraceScreenshot_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989643)

<a id="sym-989683"></a>

## UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 71 · prototype

```
bool UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_CanExecute() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989645)

<a id="sym-989684"></a>

## UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_IsChecked

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 72 · prototype

```
bool UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_IsChecked() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989646)

<a id="sym-989685"></a>

## UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_Execute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 73 · prototype

```
void UE::TraceTools::STraceControlToolbar::ToggleStatNamedEvents_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989647)

<a id="sym-989686"></a>

## UE::TraceTools::STraceControlToolbar::TogglePauseResume_OnClicked

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 75 · prototype

```
FReply UE::TraceTools::STraceControlToolbar::TogglePauseResume_OnClicked()
```

[Разбор связанной реализации](symbols-0990.md#sym-989654)

<a id="sym-989687"></a>

## UE::TraceTools::STraceControlToolbar::TogglePauseResume_CanExecute

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 76 · prototype

```
bool UE::TraceTools::STraceControlToolbar::TogglePauseResume_CanExecute() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989653)

<a id="sym-989688"></a>

## UE::TraceTools::STraceControlToolbar::TogglePauseResume_GetTooltip

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 77 · prototype

```
FText UE::TraceTools::STraceControlToolbar::TogglePauseResume_GetTooltip() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989658)

<a id="sym-989689"></a>

## UE::TraceTools::STraceControlToolbar::GetPauseResumeBrush

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 79 · prototype

```
const FSlateBrush * UE::TraceTools::STraceControlToolbar::GetPauseResumeBrush() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989657)

<a id="sym-989690"></a>

## UE::TraceTools::STraceControlToolbar::IsInstanceAvailable

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 81 · prototype

```
bool UE::TraceTools::STraceControlToolbar::IsInstanceAvailable() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989631)

<a id="sym-989691"></a>

## UE::TraceTools::STraceControlToolbar::Reset

Source/Developer/TraceTools/Private/Widgets/STraceControlToolbar.h, строка 83 · prototype

```
void UE::TraceTools::STraceControlToolbar::Reset()
```

[Разбор связанной реализации](symbols-0990.md#sym-989660)

<a id="sym-989692"></a>

## UE::TraceTools::STraceDataFilterWidget::STraceDataFilterWidget

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 31 · function

```
UE::TraceTools::STraceDataFilterWidget::STraceDataFilterWidget()
```

AST · строки 31–33

```
31 Инициализирует — : bNeedsListRefresh(false), bHighlightingPreset(false)
32 Пустое тело функции.
```

<a id="sym-989693"></a>

## UE::TraceTools::STraceDataFilterWidget::~STraceDataFilterWidget

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 35 · function

```
UE::TraceTools::STraceDataFilterWidget::~STraceDataFilterWidget()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-989694"></a>

## UE::TraceTools::STraceDataFilterWidget::Construct

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 39 · function

```
void UE::TraceTools::STraceDataFilterWidget::Construct(const FArguments & InArgs,TSharedPtr<ITraceController> InTraceController,TSharedPtr<ISessionTraceFilterService> InSessionFilterService)
```

AST · строки 39–205

```
41 Записывает в TraceController значение InTraceController
42 Записывает в SessionFilterService значение InSessionFilterService
44 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
47 Вызывает ConstructSearchBoxFilter()
48 Вызывает ConstructTileView()
50 Операция — ChildSlot [ SNew(SBorder) .Padding(4) .BorderImage(FTraceToolsStyle::GetBrush("FilterPresets.BackgroundBorder")) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) [ // Filtering button and search box widgets SAssignNew(OptionsWidget, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SComboButton) .Visibility(EVisibility::Visible) .ComboButtonStyle(FTraceToolsStyle::Get(), "EventFilter.ComboButton") .ForegroundColor(FLinearColor::White) .ContentPadding(0.0f) .OnGetMenuContent(this, &STraceDataFilterWidget::MakeAddFilterMenu) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FTraceToolsStyle::Get(), "EventFilter.TextStyle") .Font(FTraceToolsStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FText::FromString(FString(TEXT("\xf0b0"))) /*fa-filter*/) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew( STextBlock ) .TextStyle(FTraceToolsStyle::Get(), "EventFilter.TextStyle") .Text( LOCTEXT("PresetsMenuLabel", "Filter Presets") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(SearchBoxWidget, SSearchBox) .SelectAllTextWhenFocused( true ) .HintText( LOCTEXT( "SearchBoxHint", "Search Trace Events...")) .OnTextChanged(this, &STraceDataFilterWidget::OnSearchboxTextChanged) ] ] + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 2.0f) .AutoHeight() [ // Presets bar widget SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(FilterPresetsListWidget, SFilterPresetList, SessionFilterService) .OnPresetChanged(this, &STraceDataFilterWidget::OnPresetChanged) .OnSavePreset(this, &STraceDataFilterWidget::OnSavePreset) .OnHighlightPreset(this, &STraceDataFilterWidget::OnHighlightPreset) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FTraceToolsStyle::GetBrush("FilterPresets.SessionWarningBorder")) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() -> EVisibility { return ShouldShowBanner() ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FTraceToolsStyle::GetBrush("FilterPresets.WarningIcon")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &STraceDataFilterWidget::GetWarningBannerText) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)) ] ] ] + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 2.0f) .FillHeight(1.0f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FTraceToolsStyle::GetBrush("FilterPresets.TableBackground")) [ TileView.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SSeparator) .Thickness(5.0f) .SeparatorImage(FTraceToolsStyle::GetBrush("FilterPresets.TableBackground")) .Orientation(EOrientation::Orient_Horizontal) ] + SVerticalBox::Slot() [ SNew(STraceStatistics, SessionFilterService) ] ] ] ] ]
199 Объявляет — TAttribute<bool> EnabledAttribute;
200 Вызывает EnabledAttribute.Bind(this, &STraceDataFilterWidget::HasValidData)
202 Вызывает TileView->SetEnabled(EnabledAttribute)
203 Вызывает OptionsWidget->SetEnabled(EnabledAttribute)
204 Вызывает FilterPresetsListWidget->SetEnabled(EnabledAttribute)
```

<a id="sym-989695"></a>

## UE::TraceTools::STraceDataFilterWidget::Construct::__anon4a37cb900102

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 132 · function

```
EVisibility UE::TraceTools::STraceDataFilterWidget::Construct::__anon4a37cb900102()
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [this]
133 Возвращает ShouldShowBanner() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-989696"></a>

## UE::TraceTools::STraceDataFilterWidget::OnSavePreset

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 207 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnSavePreset(const TSharedPtr<ITraceFilterPreset> & Preset)
```

AST · строки 207–221

```
209 Если (SessionFilterService.IsValid())
212   Если (Preset.IsValid())
214     Вызывает Preset->Save(ListItems)
216   Иначе
218     Вызывает FFilterPresetHelpers::CreateNewPreset(ListItems)
```

<a id="sym-989697"></a>

## UE::TraceTools::STraceDataFilterWidget::OnPresetChanged

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 223 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnPresetChanged(const SFilterPreset & Preset)
```

AST · строки 223–229

```
225 Если (SessionFilterService.IsValid())
227   Вызывает SessionFilterService->UpdateFilterPreset(Preset.GetFilterPreset(), Preset.IsEnabled())
```

<a id="sym-989698"></a>

## UE::TraceTools::STraceDataFilterWidget::OnHighlightPreset

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 231 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnHighlightPreset(const TSharedPtr<ITraceFilterPreset> & Preset)
```

AST · строки 231–261

```
233 Если (TileView.IsValid())
236   Вызывает TileView->ClearHighlightedItems()
237   Если (Preset.IsValid())
239     Если (!bHighlightingPreset)
242       Записывает в bHighlightingPreset значение true
245     Объявляет — TArray<FString> Names;
246     Вызывает Preset->GetAllowlistedNames(Names)
248     Вызывает EnumerateAllItems([this, Names](TSharedPtr<ITraceObject> Object) -> void { if (Names.Contains(Object->GetName())) { TileView->SetItemHighlighted(Object, true); } })
256   Иначе
258     Записывает в bHighlightingPreset значение false
```

<a id="sym-989699"></a>

## UE::TraceTools::STraceDataFilterWidget::OnHighlightPreset::__anon4a37cb900202

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 249 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnHighlightPreset::__anon4a37cb900202(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 249–254

```
248 Захват лямбды — [this, Names]
250 Если (Names.Contains(Object->GetName()))
252   Вызывает TileView->SetItemHighlighted(Object, true)
```

<a id="sym-989700"></a>

## UE::TraceTools::STraceDataFilterWidget::OnSearchboxTextChanged

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 263 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnSearchboxTextChanged(const FText & FilterText)
```

AST · строки 263–268

```
265 Записывает в bNeedsListRefresh значение true
267 Вызывает SearchBoxWidgetFilter->SetRawFilterText(FilterText)
```

<a id="sym-989701"></a>

## UE::TraceTools::STraceDataFilterWidget::ConstructTileView

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 270 · function

```
void UE::TraceTools::STraceDataFilterWidget::ConstructTileView()
```

AST · строки 270–279

```
272 Вызывает SAssignNew(TileView, STileView<TSharedPtr<ITraceObject>>) .OnGenerateTile(this, &STraceDataFilterWidget::OnGenerateRow) .OnContextMenuOpening(this, &STraceDataFilterWidget::OnContextMenuOpening) .Orientation(EOrientation::Orient_Horizontal) .ItemHeight(15.0f) .ItemWidth(150.0f) .ListItemsSource(&FilteredListItems)
```

<a id="sym-989702"></a>

## UE::TraceTools::STraceDataFilterWidget::ConstructSearchBoxFilter

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 281 · function

```
void UE::TraceTools::STraceDataFilterWidget::ConstructSearchBoxFilter()
```

AST · строки 281–287

```
283 Записывает в SearchBoxWidgetFilter значение MakeShareable(new TTextFilter<TSharedPtr<ITraceObject>>(TTextFilter<TSharedPtr<ITraceObject>>::FItemToStringArray::CreateLambda([](TSharedPtr<ITraceObject> Object, TArray<FString>& OutStrings) { Object->GetSearchString(OutStrings); })))
```

<a id="sym-989703"></a>

## UE::TraceTools::STraceDataFilterWidget::ConstructSearchBoxFilter::__anon4a37cb900302

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 284 · function

```
UE::TraceTools::STraceDataFilterWidget::ConstructSearchBoxFilter::__anon4a37cb900302(TSharedPtr<ITraceObject> Object, TArray<FString>& OutStrings)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — []
285 Вызывает Object->GetSearchString(OutStrings)
```

<a id="sym-989704"></a>

## UE::TraceTools::STraceDataFilterWidget::OnGenerateRow

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 289 · function

```
TSharedRef<ITableRow> UE::TraceTools::STraceDataFilterWidget::OnGenerateRow(TSharedPtr<ITraceObject> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 289–294

```
291 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/STraceDataFilterWidget"))
292 Возвращает SNew(STraceObjectRowWidget, OwnerTable, InItem) .HighlightText(SearchBoxWidgetFilter.Get(), &TTextFilter<TSharedPtr<ITraceObject>>::GetRawFilterText)
```

<a id="sym-989705"></a>

## UE::TraceTools::STraceDataFilterWidget::MakeAddFilterMenu

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 296 · function

```
TSharedRef<SWidget> UE::TraceTools::STraceDataFilterWidget::MakeAddFilterMenu()
```

Возвращает результат FilterPresetsListWidget->ExternalMakeFilterPresetsMenu без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает FilterPresetsListWidget->ExternalMakeFilterPresetsMenu()
```

<a id="sym-989706"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 301 · function

```
TSharedPtr<SWidget> UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening() const
```

AST · строки 301–389

```
303 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr, nullptr, /*bCloseSelfOnly=*/true);
305 Объявляет — static const FName FilteringSectionHook("FilteringState");
306 Вызывает MenuBuilder.BeginSection(FilteringSectionHook, LOCTEXT("FilteringSectionLabel", "Filtering"))
308 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("EnableAllRowsLabel", "Enable All"), LOCTEXT("EnableAllRowsTooltip", "Sets entire hierarchy to be non-filtered."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { EnumerateAllItems([this](TSharedPtr<ITraceObject> Object) -> void { Object->SetIsFiltered(false); }); }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() -> bool { return TileView->GetNumItemsSelected() == 0 && EnumerateAllItems(TFunction<bool(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> bool { return Object->IsFiltered(); })); }) ) )
328 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DisableAllRowsLabel", "Disable All"), LOCTEXT("DisableAllRowsTooltip", "Sets entire hierarchy to be filtered."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { EnumerateAllItems([this](TSharedPtr<ITraceObject> Object) -> void { Object->SetIsFiltered(true); }); }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() -> bool { return TileView->GetNumItemsSelected() == 0 && EnumerateAllItems(TFunction<bool(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> bool { return !Object->IsFiltered(); })); }) ) )
350 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("EnableRowsLabel", "Enable Selected"), LOCTEXT("EnableRowsTooltip", "Sets the selected Node(s) to be non-filtered."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &STraceDataFilterWidget::EnumerateSelectedItems, TFunction<void(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> void { Object->SetIsFiltered(false); })), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() -> bool { return EnumerateSelectedItems(TFunction<bool(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> bool { return Object->IsFiltered(); })); }) ) )
368 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DisableRowsLabel", "Disable Selected"), LOCTEXT("DisableRowsTooltip", "Sets the selected Node(s) to be filtered."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &STraceDataFilterWidget::EnumerateSelectedItems, TFunction<void(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> void { Object->SetIsFiltered(true); })), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([this]() -> bool { return EnumerateSelectedItems(TFunction<bool(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> bool { return !Object->IsFiltered(); })); }) ) )
386 Вызывает MenuBuilder.EndSection()
388 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-989707"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900402

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 310 · function

```
UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900402()
```

Лямбда AST · строки 310–315

```
309 Захват лямбды — [this]
311 Вызывает EnumerateAllItems([this](TSharedPtr<ITraceObject> Object) -> void { Object->SetIsFiltered(false); })
```

<a id="sym-989708"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900402::__anon4a37cb900502

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 312 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900402::__anon4a37cb900502(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [this]
313 Вызывает Object->SetIsFiltered(false)
```

<a id="sym-989709"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900602

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 319 · function

```
bool UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900602()
```

Лямбда AST · строки 319–324

```
318 Захват лямбды — [this]
320 Возвращает TileView->GetNumItemsSelected() == 0 && EnumerateAllItems(TFunction<bool(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> bool { return Object->IsFiltered(); }))
```

<a id="sym-989710"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900602::__anon4a37cb900702

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 321 · function

```
bool UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900602::__anon4a37cb900702(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [this]
322 Возвращает Object->IsFiltered()
```

<a id="sym-989711"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900802

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 331 · function

```
UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900802()
```

Лямбда AST · строки 331–336

```
330 Захват лямбды — [this]
332 Вызывает EnumerateAllItems([this](TSharedPtr<ITraceObject> Object) -> void { Object->SetIsFiltered(true); })
```

<a id="sym-989712"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900802::__anon4a37cb900902

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 333 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900802::__anon4a37cb900902(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 333–335

```
332 Захват лямбды — [this]
334 Вызывает Object->SetIsFiltered(true)
```

<a id="sym-989713"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900a02

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 340 · function

```
bool UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900a02()
```

Лямбда AST · строки 340–345

```
339 Захват лямбды — [this]
341 Возвращает TileView->GetNumItemsSelected() == 0 && EnumerateAllItems(TFunction<bool(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> bool { return !Object->IsFiltered(); }))
```

<a id="sym-989714"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900a02::__anon4a37cb900b02

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 342 · function

```
bool UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900a02::__anon4a37cb900b02(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [this]
343 Возвращает !Object->IsFiltered()
```

<a id="sym-989715"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900c02

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 353 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900c02(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [this]
354 Вызывает Object->SetIsFiltered(false)
```

<a id="sym-989716"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900d02

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 359 · function

```
bool UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900d02()
```

Лямбда AST · строки 359–364

```
358 Захват лямбды — [this]
360 Возвращает EnumerateSelectedItems(TFunction<bool(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> bool { return Object->IsFiltered(); }))
```

<a id="sym-989717"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900d02::__anon4a37cb900e02

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 361 · function

```
bool UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900d02::__anon4a37cb900e02(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [this]
362 Возвращает Object->IsFiltered()
```

<a id="sym-989718"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900f02

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 371 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb900f02(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [this]
372 Вызывает Object->SetIsFiltered(true)
```

<a id="sym-989719"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb901002

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 377 · function

```
bool UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb901002()
```

Лямбда AST · строки 377–382

```
376 Захват лямбды — [this]
378 Возвращает EnumerateSelectedItems(TFunction<bool(TSharedPtr<ITraceObject> InItem)>([this](TSharedPtr<ITraceObject> Object) -> bool { return !Object->IsFiltered(); }))
```

<a id="sym-989720"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb901002::__anon4a37cb901102

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 379 · function

```
bool UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening::__anon4a37cb901002::__anon4a37cb901102(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [this]
380 Возвращает !Object->IsFiltered()
```

<a id="sym-989721"></a>

## UE::TraceTools::STraceDataFilterWidget::SaveItemSelection

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 391 · function

```
void UE::TraceTools::STraceDataFilterWidget::SaveItemSelection()
```

AST · строки 391–405

```
393 Вызывает SelectedObjectNames.Empty()
395 Если (TileView.IsValid())
397   Вызывает EnumerateSelectedItems([this](TSharedPtr<ITraceObject> InObject) { if (InObject.IsValid()) { SelectedObjectNames.Add(InObject->GetName()); } })
```

<a id="sym-989722"></a>

## UE::TraceTools::STraceDataFilterWidget::SaveItemSelection::__anon4a37cb901202

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 398 · function

```
UE::TraceTools::STraceDataFilterWidget::SaveItemSelection::__anon4a37cb901202(TSharedPtr<ITraceObject> InObject)
```

Лямбда AST · строки 398–403

```
397 Захват лямбды — [this]
399 Если (InObject.IsValid())
401   Вызывает SelectedObjectNames.Add(InObject->GetName())
```

<a id="sym-989723"></a>

## UE::TraceTools::STraceDataFilterWidget::RestoreItemSelection

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 407 · function

```
void UE::TraceTools::STraceDataFilterWidget::RestoreItemSelection()
```

AST · строки 407–424

```
409 Если (TileView.IsValid())
411   Объявляет — TArray<TSharedPtr<ITraceObject>> SelectedItems;
412   Вызывает EnumerateAllItems([this, &SelectedItems](TSharedPtr<ITraceObject> Object) -> void { if (SelectedObjectNames.Contains(Object->GetName())) { SelectedItems.Add(Object); } })
420   Вызывает TileView->SetItemSelection(SelectedItems, true)
423 Вызывает SelectedObjectNames.Empty()
```

<a id="sym-989724"></a>

## UE::TraceTools::STraceDataFilterWidget::RestoreItemSelection::__anon4a37cb901302

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 413 · function

```
void UE::TraceTools::STraceDataFilterWidget::RestoreItemSelection::__anon4a37cb901302(TSharedPtr<ITraceObject> Object)
```

Лямбда AST · строки 413–418

```
412 Захват лямбды — [this, &SelectedItems]
414 Если (SelectedObjectNames.Contains(Object->GetName()))
416   Вызывает SelectedItems.Add(Object)
```

<a id="sym-989725"></a>

## UE::TraceTools::STraceDataFilterWidget::AddFilterableObject

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 426 · function

```
TSharedRef<ITraceObject> UE::TraceTools::STraceDataFilterWidget::AddFilterableObject(const FTraceObjectInfo & Event,FString ParentName)
```

AST · строки 426–433

```
428 Объявляет — TSharedRef<FTraceChannel> SharedItem = MakeShareable(new FTraceChannel(Event.Name, Event.Description, ParentName, Event.Id, Event.bEnabled, Event.bReadOnly, SessionFilterService));
430 Вызывает ListItems.Add(SharedItem)
432 Возвращает SharedItem
```

<a id="sym-989726"></a>

## UE::TraceTools::STraceDataFilterWidget::HasValidData

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 435 · function

```
bool UE::TraceTools::STraceDataFilterWidget::HasValidData() const
```

AST · строки 435–438

```
437 Возвращает bHasChannelData && SessionFilterService.IsValid() && SessionFilterService->HasAvailableInstance()
```

<a id="sym-989727"></a>

## UE::TraceTools::STraceDataFilterWidget::ShouldShowBanner

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 440 · function

```
bool UE::TraceTools::STraceDataFilterWidget::ShouldShowBanner() const
```

AST · строки 440–443

```
442 Возвращает !HasValidData()
```

<a id="sym-989728"></a>

## UE::TraceTools::STraceDataFilterWidget::EnumerateSelectedItems

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 445 · function

```
void UE::TraceTools::STraceDataFilterWidget::EnumerateSelectedItems(TFunction<void (TSharedPtr<ITraceObject> InItem)> InFunction) const
```

AST · строки 445–454

```
447 Объявляет — TArray<TSharedPtr<ITraceObject>> SelectedObjects;
448 Вызывает TileView->GetSelectedItems(SelectedObjects)
450 Перебор — for (const TSharedPtr<ITraceObject>& Object : SelectedObjects)
452   Вызывает InFunction(Object)
```

<a id="sym-989729"></a>

## UE::TraceTools::STraceDataFilterWidget::EnumerateSelectedItems

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 456 · function

```
bool UE::TraceTools::STraceDataFilterWidget::EnumerateSelectedItems(TFunction<bool (TSharedPtr<ITraceObject> InItem)> InFunction) const
```

AST · строки 456–469

```
458 Объявляет — TArray<TSharedPtr<ITraceObject>> SelectedObjects;
459 Вызывает TileView->GetSelectedItems(SelectedObjects)
462 Объявляет — bool bState = false;
463 Перебор — for (const TSharedPtr<ITraceObject>& Object : SelectedObjects)
465   Обновляет bState операцией |= с InFunction(Object)
468 Возвращает bState
```

<a id="sym-989730"></a>

## UE::TraceTools::STraceDataFilterWidget::EnumerateAllItems

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 471 · function

```
void UE::TraceTools::STraceDataFilterWidget::EnumerateAllItems(TFunction<void (TSharedPtr<ITraceObject> InItem)> InFunction) const
```

AST · строки 471–477

```
473 Перебор — for (const TSharedPtr<ITraceObject>& Object : ListItems)
475   Вызывает InFunction(Object)
```

<a id="sym-989731"></a>

## UE::TraceTools::STraceDataFilterWidget::EnumerateAllItems

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 479 · function

```
bool UE::TraceTools::STraceDataFilterWidget::EnumerateAllItems(TFunction<bool (TSharedPtr<ITraceObject> InItem)> InFunction) const
```

AST · строки 479–487

```
481 Объявляет — bool bState = false;
482 Перебор — for (const TSharedPtr<ITraceObject>& Object : ListItems)
484   Обновляет bState операцией |= с InFunction(Object)
486 Возвращает bState
```

<a id="sym-989732"></a>

## UE::TraceTools::STraceDataFilterWidget::RefreshTileViewData

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 489 · function

```
void UE::TraceTools::STraceDataFilterWidget::RefreshTileViewData()
```

AST · строки 489–514

```
491 Записывает в SyncTimeStamp значение SessionFilterService->GetChannelsUpdateTimestamp()
494 Вызывает SaveItemSelection()
496 Вызывает ListItems.Empty()
498 Если (SessionFilterService.IsValid())
500   Объявляет — TArray<FTraceObjectInfo> RootEvents;
501   Вызывает SessionFilterService->GetRootObjects(RootEvents)
503   Вызывает RootEvents.Sort()
505   Перебор — for (const FTraceObjectInfo& RootEvent : RootEvents)
507     Объявляет — TSharedRef<ITraceObject> TraceObject = AddFilterableObject(RootEvent, FString());
511 Вызывает RestoreItemSelection()
513 Вызывает FilterPresetsListWidget->RefreshPresetEnabledState()
```

<a id="sym-989733"></a>

## UE::TraceTools::STraceDataFilterWidget::Tick

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 516 · function

```
void UE::TraceTools::STraceDataFilterWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 516–550

```
518 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/STraceDataFilterWidget"))
520 Если (SessionFilterService.IsValid() )
522   Если (bHasSettings == false && SessionFilterService->HasSettings())
524     Вызывает FilterPresetsListWidget->RefreshFilterPresets()
525     Записывает в bHasSettings значение true
528   Если (SessionFilterService->GetChannelsUpdateTimestamp() != SyncTimeStamp)
530     Вызывает RefreshTileViewData()
531     Записывает в bNeedsListRefresh значение true
532     Записывает в bHasChannelData значение true
535   Если (bNeedsListRefresh)
537     Вызывает FilteredListItems.Empty()
538     Перебор — for (auto& Item : ListItems)
540       Если (SearchBoxWidgetFilter->PassesFilter(Item))
542         Вызывает FilteredListItems.Add(Item)
546     Вызывает TileView->RequestListRefresh()
547     Записывает в bNeedsListRefresh значение false
```

<a id="sym-989734"></a>

## UE::TraceTools::STraceDataFilterWidget::OnSessionSelectionChanged

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 552 · function

```
void UE::TraceTools::STraceDataFilterWidget::OnSessionSelectionChanged()
```

AST · строки 552–556

```
554 Записывает в bHasChannelData значение false
555 Записывает в bHasSettings значение false
```

<a id="sym-989735"></a>

## UE::TraceTools::STraceDataFilterWidget::GetWarningBannerText

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.cpp, строка 558 · function

```
FText UE::TraceTools::STraceDataFilterWidget::GetWarningBannerText() const
```

AST · строки 558–566

```
560 Если (!WarningBannerText.IsEmpty())
562   Возвращает WarningBannerText
565 Возвращает LOCTEXT("ConnectingToSessionWarning", "Connecting to live session.")
```

<a id="sym-989736"></a>

## UE::TraceTools::STraceDataFilterWidget::STraceDataFilterWidget

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 33 · prototype

```
UE::TraceTools::STraceDataFilterWidget::STraceDataFilterWidget()
```

[Разбор связанной реализации](symbols-0990.md#sym-989692)

Комментарий исходника

```
Default constructor.
```

<a id="sym-989737"></a>

## UE::TraceTools::STraceDataFilterWidget::~STraceDataFilterWidget

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 36 · prototype

```
UE::TraceTools::STraceDataFilterWidget::~STraceDataFilterWidget()
```

[Разбор связанной реализации](symbols-0990.md#sym-989693)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-989738"></a>

## UE::TraceTools::STraceDataFilterWidget::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 38 · function

```
UE::TraceTools::STraceDataFilterWidget::SLATE_BEGIN_ARGS(STraceDataFilterWidget)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-989739"></a>

## UE::TraceTools::STraceDataFilterWidget::SLATE_END_ARGS

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 39 · prototype

```
UE::TraceTools::STraceDataFilterWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-989740"></a>

## UE::TraceTools::STraceDataFilterWidget::Tick

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 44 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0990.md#sym-989733)

<a id="sym-989741"></a>

## UE::TraceTools::STraceDataFilterWidget::SetWarningBannerText

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 46 · function

```
void UE::TraceTools::STraceDataFilterWidget::SetWarningBannerText(const FText & InText)
```

Выполняет присваивание WarningBannerText из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в WarningBannerText значение InText
```

<a id="sym-989742"></a>

## UE::TraceTools::STraceDataFilterWidget::OnSavePreset

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 50 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::OnSavePreset(const TSharedPtr<ITraceFilterPreset> & Preset)
```

[Разбор связанной реализации](symbols-0990.md#sym-989696)

Комментарий исходника

```
Callback from SFilterPresetList, should save the current tileview filter state as the specified preset
```

<a id="sym-989743"></a>

## UE::TraceTools::STraceDataFilterWidget::OnPresetChanged

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 52 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::OnPresetChanged(const class SFilterPreset & Preset)
```

[Разбор связанной реализации](symbols-0990.md#sym-989697)

Комментарий исходника

```
Callback from SFilterPresetList, should update filtering state according to currently active Filter Presets
```

<a id="sym-989744"></a>

## UE::TraceTools::STraceDataFilterWidget::OnHighlightPreset

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 54 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::OnHighlightPreset(const TSharedPtr<ITraceFilterPreset> & Preset)
```

[Разбор связанной реализации](symbols-0990.md#sym-989698)

Комментарий исходника

```
Callback from SFilterPresetList, should highlight the tileview items encompassed by the specified preset
```

<a id="sym-989745"></a>

## UE::TraceTools::STraceDataFilterWidget::OnSearchboxTextChanged

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 56 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::OnSearchboxTextChanged(const FText & FilterText)
```

[Разбор связанной реализации](symbols-0990.md#sym-989700)

<a id="sym-989746"></a>

## UE::TraceTools::STraceDataFilterWidget::OnItemDoubleClicked

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 57 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::OnItemDoubleClicked(TSharedPtr<ITraceObject> InObject) const
```

Реализация для этой записи пока не установлена.

<a id="sym-989747"></a>

## UE::TraceTools::STraceDataFilterWidget::ConstructTileView

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 60 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::ConstructTileView()
```

[Разбор связанной реализации](symbols-0990.md#sym-989701)

Комментарий исходника

```
Constructing various widgets
```

<a id="sym-989748"></a>

## UE::TraceTools::STraceDataFilterWidget::ConstructSearchBoxFilter

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 61 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::ConstructSearchBoxFilter()
```

[Разбор связанной реализации](symbols-0990.md#sym-989702)

<a id="sym-989749"></a>

## UE::TraceTools::STraceDataFilterWidget::HasValidData

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 63 · prototype

```
bool UE::TraceTools::STraceDataFilterWidget::HasValidData() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989726)

<a id="sym-989750"></a>

## UE::TraceTools::STraceDataFilterWidget::ShouldShowBanner

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 64 · prototype

```
bool UE::TraceTools::STraceDataFilterWidget::ShouldShowBanner() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989727)

<a id="sym-989751"></a>

## UE::TraceTools::STraceDataFilterWidget::RefreshTileViewData

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 66 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::RefreshTileViewData()
```

[Разбор связанной реализации](symbols-0990.md#sym-989732)

<a id="sym-989752"></a>

## UE::TraceTools::STraceDataFilterWidget::EnumerateSelectedItems

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 69 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::EnumerateSelectedItems(TFunction<void (TSharedPtr<ITraceObject> InItem)> InFunction) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989728)

Комментарий исходника

```
Enumerates the (currently selected) tileview items and calls InFunction for each entry
```

<a id="sym-989753"></a>

## UE::TraceTools::STraceDataFilterWidget::EnumerateAllItems

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 70 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::EnumerateAllItems(TFunction<void (TSharedPtr<ITraceObject> InItem)> InFunction) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989730)

<a id="sym-989754"></a>

## UE::TraceTools::STraceDataFilterWidget::EnumerateAllItems

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 71 · prototype

```
bool UE::TraceTools::STraceDataFilterWidget::EnumerateAllItems(TFunction<bool (TSharedPtr<ITraceObject> InItem)> InFunction) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989731)

<a id="sym-989755"></a>

## UE::TraceTools::STraceDataFilterWidget::EnumerateSelectedItems

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 72 · prototype

```
bool UE::TraceTools::STraceDataFilterWidget::EnumerateSelectedItems(TFunction<bool (TSharedPtr<ITraceObject> InItem)> InFunction) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989729)

<a id="sym-989756"></a>

## UE::TraceTools::STraceDataFilterWidget::AddFilterableObject

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 75 · prototype

```
TSharedRef<ITraceObject> UE::TraceTools::STraceDataFilterWidget::AddFilterableObject(const FTraceObjectInfo & Event,FString ParentName)
```

[Разбор связанной реализации](symbols-0990.md#sym-989725)

Комментарий исходника

```
Creates and adds a new tileview object entry, given the specified data
```

<a id="sym-989757"></a>

## UE::TraceTools::STraceDataFilterWidget::OnGenerateRow

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 78 · prototype

```
TSharedRef<ITableRow> UE::TraceTools::STraceDataFilterWidget::OnGenerateRow(TSharedPtr<ITraceObject> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0990.md#sym-989704)

Комментарий исходника

```
TileView callbacks
```

<a id="sym-989758"></a>

## UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 79 · prototype

```
TSharedPtr<SWidget> UE::TraceTools::STraceDataFilterWidget::OnContextMenuOpening() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989706)

<a id="sym-989759"></a>

## UE::TraceTools::STraceDataFilterWidget::MakeAddFilterMenu

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 82 · prototype

```
TSharedRef<SWidget> UE::TraceTools::STraceDataFilterWidget::MakeAddFilterMenu()
```

[Разбор связанной реализации](symbols-0990.md#sym-989705)

Комментарий исходника

```
Presets dropdown button callback
```

<a id="sym-989760"></a>

## UE::TraceTools::STraceDataFilterWidget::SaveItemSelection

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 85 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::SaveItemSelection()
```

[Разбор связанной реализации](symbols-0990.md#sym-989721)

Комментарий исходника

```
(Re) storing item selection state
```

<a id="sym-989761"></a>

## UE::TraceTools::STraceDataFilterWidget::RestoreItemSelection

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 86 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::RestoreItemSelection()
```

[Разбор связанной реализации](symbols-0990.md#sym-989723)

<a id="sym-989762"></a>

## UE::TraceTools::STraceDataFilterWidget::OnSessionSelectionChanged

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 88 · prototype

```
void UE::TraceTools::STraceDataFilterWidget::OnSessionSelectionChanged()
```

[Разбор связанной реализации](symbols-0990.md#sym-989734)

<a id="sym-989763"></a>

## UE::TraceTools::STraceDataFilterWidget::GetWarningBannerText

Source/Developer/TraceTools/Private/Widgets/STraceDataFilterWidget.h, строка 90 · prototype

```
FText UE::TraceTools::STraceDataFilterWidget::GetWarningBannerText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989735)

<a id="sym-989764"></a>

## UE::TraceTools::FSetFilteringDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 15 · function

```
UE::TraceTools::FSetFilteringDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSetFilteringDragDropOp,FDragDropOperation)
```

Границы Ctags · строки 15–23

```
19 Перебор — for (TSharedPtr<ITraceObject> Object : Objects)
21   Вызывает Object->SetIsFiltered(bFilterOut)
```

<a id="sym-989765"></a>

## UE::TraceTools::FSetFilteringDragDropOp::GetDefaultDecorator

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 25 · function

```
TSharedPtr<SWidget> UE::TraceTools::FSetFilteringDragDropOp::GetDefaultDecorator() const
```

AST · строки 25–28

```
27 Возвращает SNullWidget::NullWidget
```

<a id="sym-989766"></a>

## UE::TraceTools::FSetFilteringDragDropOp::New

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 30 · function

```
TSharedRef<FSetFilteringDragDropOp> UE::TraceTools::FSetFilteringDragDropOp::New(TSharedPtr<ITraceObject> Object)
```

AST · строки 30–39

```
32 Объявляет — TSharedRef<FSetFilteringDragDropOp> Operation = MakeShareable(new FSetFilteringDragDropOp);
34 Вызывает Operation->AddObject(Object)
35 Записывает в Operation->bFilterOut значение !Object->IsFiltered()
37 Вызывает Operation->Construct()
38 Возвращает Operation
```

<a id="sym-989767"></a>

## UE::TraceTools::FSetFilteringDragDropOp::AddObject

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 41 · function

```
void UE::TraceTools::FSetFilteringDragDropOp::AddObject(TSharedPtr<ITraceObject> InObject)
```

AST · строки 41–45

```
43 Вызывает Objects.Add(InObject)
44 Вызывает InObject->SetPending()
```

<a id="sym-989768"></a>

## UE::TraceTools::FSetFilteringDragDropOp::WillBeFilteredOut

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 47 · function

```
bool UE::TraceTools::FSetFilteringDragDropOp::WillBeFilteredOut() const
```

AST · строки 47–47

```
47 Возвращает bFilterOut
```

<a id="sym-989769"></a>

## UE::TraceTools::SFilterCheckboxWidget::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 58 · function

```
UE::TraceTools::SFilterCheckboxWidget::SLATE_BEGIN_ARGS(SFilterCheckboxWidget)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-989770"></a>

## UE::TraceTools::SFilterCheckboxWidget::SLATE_END_ARGS

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 59 · function

```
UE::TraceTools::SFilterCheckboxWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 59–70

```
64 Записывает в Object значение InObject
65 Вызывает SImage::Construct( SImage::FArguments() .Image(this, &SFilterCheckboxWidget::GetBrush) .ColorAndOpacity(FSlateColor::UseForeground()) )
```

<a id="sym-989771"></a>

## UE::TraceTools::SFilterCheckboxWidget::OnDragDetected

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 75 · function

```
FReply UE::TraceTools::SFilterCheckboxWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 75–85

```
77 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
79   Возвращает FReply::Handled().BeginDragDrop(FSetFilteringDragDropOp::New(Object))
81 Иначе
83   Возвращает FReply::Unhandled()
```

<a id="sym-989772"></a>

## UE::TraceTools::SFilterCheckboxWidget::OnDragEnter

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 88 · function

```
void UE::TraceTools::SFilterCheckboxWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 88–98

```
90 Объявляет — auto FilteringOp = DragDropEvent.GetOperationAs<FSetFilteringDragDropOp>();
91 Если (FilteringOp.IsValid())
93   Если (Object->IsFiltered() != FilteringOp->WillBeFilteredOut() && !Object->IsPending())
95     Вызывает FilteringOp->AddObject(Object)
```

<a id="sym-989773"></a>

## UE::TraceTools::SFilterCheckboxWidget::HandleClick

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 100 · function

```
FReply UE::TraceTools::SFilterCheckboxWidget::HandleClick()
```

AST · строки 100–108

```
102 Если (!IsPending())
104   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
107 Возвращает FReply::Handled()
```

<a id="sym-989774"></a>

## UE::TraceTools::SFilterCheckboxWidget::OnMouseButtonDoubleClick

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 110 · function

```
FReply UE::TraceTools::SFilterCheckboxWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает HandleClick()
```

<a id="sym-989775"></a>

## UE::TraceTools::SFilterCheckboxWidget::OnMouseButtonDown

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 115 · function

```
FReply UE::TraceTools::SFilterCheckboxWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 115–123

```
117 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
119   Возвращает FReply::Unhandled()
122 Возвращает HandleClick()
```

<a id="sym-989776"></a>

## UE::TraceTools::SFilterCheckboxWidget::OnMouseButtonUp

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 125 · function

```
FReply UE::TraceTools::SFilterCheckboxWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 125–138

```
127 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
129   Если (!IsPending())
131     Вызывает ToggleIsFiltered()
134   Возвращает FReply::Handled()
137 Возвращает FReply::Unhandled()
```

<a id="sym-989777"></a>

## UE::TraceTools::SFilterCheckboxWidget::GetBrush

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 140 · function

```
const FSlateBrush * UE::TraceTools::SFilterCheckboxWidget::GetBrush() const
```

AST · строки 140–161

```
142 Если (IsPending())
144   Возвращает IsHovered() ? FTraceToolsStyle::GetBrush("EventFilter.State.Pending_Hovered") : FTraceToolsStyle::GetBrush("EventFilter.State.Pending")
148 Иначе
150   Если (IsFiltered())
152     Возвращает IsHovered() ? FTraceToolsStyle::GetBrush("EventFilter.State.Disabled_Hovered") : FTraceToolsStyle::GetBrush("EventFilter.State.Disabled")
155   Иначе
157     Возвращает IsHovered() ? FTraceToolsStyle::GetBrush("EventFilter.State.Enabled_Hovered") : FTraceToolsStyle::GetBrush("EventFilter.State.Enabled")
```

<a id="sym-989778"></a>

## UE::TraceTools::SFilterCheckboxWidget::IsFiltered

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 163 · function

```
bool UE::TraceTools::SFilterCheckboxWidget::IsFiltered() const
```

Возвращает результат Object->IsFiltered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает Object->IsFiltered()
```

<a id="sym-989779"></a>

## UE::TraceTools::SFilterCheckboxWidget::IsPending

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 168 · function

```
bool UE::TraceTools::SFilterCheckboxWidget::IsPending() const
```

Возвращает результат Object->IsPending без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает Object->IsPending()
```

<a id="sym-989780"></a>

## UE::TraceTools::SFilterCheckboxWidget::ToggleIsFiltered

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 173 · function

```
void UE::TraceTools::SFilterCheckboxWidget::ToggleIsFiltered()
```

AST · строки 173–176

```
175 Вызывает Object->SetIsFiltered(!Object->IsFiltered())
```

<a id="sym-989781"></a>

## UE::TraceTools::SFilterCheckboxWidget::SetIsFiltered

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 177 · function

```
void UE::TraceTools::SFilterCheckboxWidget::SetIsFiltered(bool bState)
```

Передаёт управление Object->SetIsFiltered с аргументами bState. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает Object->SetIsFiltered(bState)
```

<a id="sym-989782"></a>

## UE::TraceTools::STraceObjectRowWidget::Construct

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 185 · function

```
void UE::TraceTools::STraceObjectRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<ITraceObject> InObject)
```

AST · строки 185–236

```
187 Записывает в Object значение InObject
188 Записывает в HighlightTextAttribute значение InArgs._HighlightText.Get()
190 Вызывает STableRow<TSharedPtr<ITraceObject>>::Construct( STableRow<TSharedPtr<ITraceObject>>::FArguments() .Padding(0.0f) .Content() [ // Enabled checkbox SNew(SHorizontalBox) .IsEnabled(!InObject->IsReadOnly()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SFilterCheckboxWidget, InObject) ] // Name + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Object->GetDisplayText()) .ToolTipText(Object->GetTooltipText()) .HighlightText_Lambda([this]() -> FText { // Get attribute value, populated by search box for treeview filter-ing FText Value = HighlightTextAttribute.Get(); // In case it is empty allow for treeview highlighting to drive value if (Value.IsEmpty()) { auto OwnerTable = OwnerTablePtr.Pin().ToSharedRef(); bool bHighlight = OwnerTable->Private_IsItemHighlighted(Object); if (bHighlight) { Value = Object->GetDisplayText(); } } return Value; }) ] ], InOwnerTableView)
```

<a id="sym-989783"></a>

## UE::TraceTools::STraceObjectRowWidget::Construct::__anondb23df3f0102

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.cpp, строка 217 · function

```
FText UE::TraceTools::STraceObjectRowWidget::Construct::__anondb23df3f0102()
```

Лямбда AST · строки 217–233

```
216 Захват лямбды — [this]
219 Объявляет — FText Value = HighlightTextAttribute.Get();
222 Если (Value.IsEmpty())
224   Объявляет — auto OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
225   Объявляет — bool bHighlight = OwnerTable->Private_IsItemHighlighted(Object);
226   Если (bHighlight)
228     Записывает в Value значение Object->GetDisplayText()
232 Возвращает Value
```

<a id="sym-989784"></a>

## UE::TraceTools::STraceObjectRowWidget::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.h, строка 16 · function

```
UE::TraceTools::STraceObjectRowWidget::SLATE_BEGIN_ARGS(STraceObjectRowWidget)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-989785"></a>

## UE::TraceTools::STraceObjectRowWidget::SLATE_ATTRIBUTE

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.h, строка 18 · prototype

```
UE::TraceTools::STraceObjectRowWidget::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current text to highlight
```

<a id="sym-989786"></a>

## UE::TraceTools::STraceObjectRowWidget::~STraceObjectRowWidget

Source/Developer/TraceTools/Private/Widgets/STraceObjectRowWidget.h, строка 22 · prototype

```
UE::TraceTools::STraceObjectRowWidget::~STraceObjectRowWidget()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989787"></a>

## UE::TraceTools::STraceStatistics::STraceStatistics

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 25 · function

```
UE::TraceTools::STraceStatistics::STraceStatistics()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-989788"></a>

## UE::TraceTools::STraceStatistics::~STraceStatistics

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 29 · function

```
UE::TraceTools::STraceStatistics::~STraceStatistics()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-989789"></a>

## UE::TraceTools::STraceStatistics::Construct

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 34 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::TraceTools::STraceStatistics::Construct(const FArguments & InArgs,TSharedPtr<ISessionTraceFilterService> InSessionFilterService)
```

AST · строки 34–360

```
36 Записывает в SessionFilterService значение InSessionFilterService
38 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Top) [ SNew(SBorder) .BorderImage(FTraceToolsStyle::GetBrush("FilterPresets.BackgroundBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.0f, 3.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("TraceStatusTooltip", "The status of the tracing system.")) .Text(LOCTEXT("TraceStatus", "Trace Status:")) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text(this, &STraceStatistics::GetTraceSystemStateText) .ToolTipText(this, &STraceStatistics::GetTraceSystemStateTooltipText) ] ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.0f, 3.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("TraceEndpointTooltip", "The endpoint the current trace is sending data to.")) .Text(LOCTEXT("TraceEndpoint", "Trace Endpoint:")) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text(this, &STraceStatistics::GetTraceEndpointText) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .ToolTipText(LOCTEXT("CopyEndpointTooltip", "Copy the value of the current endpoint.")) .OnClicked(this, &STraceStatistics::CopyEndpoint_OnClicked) .Content() [ SNew(SImage) .Image(FTraceToolsStyle::GetBrush("TraceStatistics.CopyEndpoint")) .Visibility(this, &STraceStatistics::GetCopyEndpointVisibility) ] ] ] + SVerticalBox::Slot() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) // Trace Settings + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.0f, 10.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("Trace Settings", "Trace Settings")) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("ImportantEventsSettingTooltip", "The state of the Important Events cache.")) .Text(LOCTEXT("ImportantCache", "Important Events Cache:")) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetSettingsOnOffText(SessionFilterService->GetSettings().bUseImportantCache); }) ] ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("UseWorkerThreadTooltip", "If trace uses a worker thread. If not, TraceLog is pumped on end frame.")) .Text(LOCTEXT("WorkerThread", "Worker Thread:")) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetSettingsOnOffText(SessionFilterService->GetSettings().bUseWorkerThread); }) ] ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("TailSizeTooltip", "Size of the tail buffer where the last seconds of trace data are stored.")) .Text(LOCTEXT("TailSize", "Tail Size:")) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetSettingsMemoryValueText(SessionFilterService->GetSettings().TailSizeBytes); }) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(30.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) // Trace statistics + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.0f, 10.0f, 0.0f, 0.0f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("Statistics", "Statistics")) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("BytesSentTooltip", "Number of bytes sent to server or file.")) .Text(LOCTEXT("BytesSent", "Bytes Sent:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0, 0.0f, 0.0f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetStatsMemoryValueText(SessionFilterService->GetStats().StandardStats.BytesSent); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 2.0, 0.0f, 0.0f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetStatsBandwidthText(SessionFilterService->GetStats().BytesSentPerSecond); }) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("BytesTracedTooltip", "Number of (uncompressed) bytes traced from process.")) .Text(LOCTEXT("BytesTraced", "Bytes Traced:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0, 0.0f, 0.0f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetStatsMemoryValueText(SessionFilterService->GetStats().StandardStats.BytesTraced); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0, 0.0f, 0.0f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetStatsBandwidthText(SessionFilterService->GetStats().BytesTracedPerSecond); }) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("MemoryUsedTooltip", "Total memory used by TraceLog.")) .Text(LOCTEXT("MemoryUsed", "Memory Used:")) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0, 0.0f, 0.0f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetStatsMemoryValueText(SessionFilterService->GetStats().StandardStats.MemoryUsed); }) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) .ToolTipText(LOCTEXT("ImportantEventsMemoryTooltip", "Memory for important events.")) .Text(LOCTEXT("ImportantEventsCache:", "Cache:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0, 0.0f, 0.0f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::AccentGray)) .Text_Lambda([this]() { return this->GetStatsCacheText(); }) ] ] ] ] ] ] ]
```

<a id="sym-989790"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570102

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 169 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570102()
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Возвращает this->GetSettingsOnOffText(SessionFilterService->GetSettings().bUseImportantCache)
```

<a id="sym-989791"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570202

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 195 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570202()
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — [this]
195 Возвращает this->GetSettingsOnOffText(SessionFilterService->GetSettings().bUseWorkerThread)
```

<a id="sym-989792"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570302

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 221 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570302()
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this]
221 Возвращает this->GetSettingsMemoryValueText(SessionFilterService->GetSettings().TailSizeBytes)
```

<a id="sym-989793"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570402

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 263 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570402()
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Возвращает this->GetStatsMemoryValueText(SessionFilterService->GetStats().StandardStats.BytesSent)
```

<a id="sym-989794"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570502

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 272 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570502()
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — [this]
272 Возвращает this->GetStatsBandwidthText(SessionFilterService->GetStats().BytesSentPerSecond)
```

<a id="sym-989795"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570602

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 296 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570602()
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — [this]
296 Возвращает this->GetStatsMemoryValueText(SessionFilterService->GetStats().StandardStats.BytesTraced)
```

<a id="sym-989796"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570702

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 305 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570702()
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [this]
305 Возвращает this->GetStatsBandwidthText(SessionFilterService->GetStats().BytesTracedPerSecond)
```

<a id="sym-989797"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570802

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 328 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570802()
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [this]
328 Возвращает this->GetStatsMemoryValueText(SessionFilterService->GetStats().StandardStats.MemoryUsed)
```

<a id="sym-989798"></a>

## UE::TraceTools::STraceStatistics::Construct::__anon282832570902

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 352 · function

```
UE::TraceTools::STraceStatistics::Construct::__anon282832570902()
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Возвращает this->GetStatsCacheText()
```

<a id="sym-989799"></a>

## UE::TraceTools::STraceStatistics::GetSettingsOnOffText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 363 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText UE::TraceTools::STraceStatistics::GetSettingsOnOffText(bool InValue) const
```

AST · строки 363–376

```
365 Если (!SessionFilterService->HasSettings())
367   Возвращает LOCTEXT("N/A", "N/A")
370 Если (InValue)
372   Возвращает LOCTEXT("On", "On")
375 Возвращает LOCTEXT("Off", "Off")
```

<a id="sym-989800"></a>

## UE::TraceTools::STraceStatistics::GetSettingsMemoryValueText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 378 · function

```
FText UE::TraceTools::STraceStatistics::GetSettingsMemoryValueText(uint64 InValue) const
```

AST · строки 378–391

```
380 Если (!SessionFilterService->HasSettings())
382   Возвращает LOCTEXT("N/A", "N/A")
385 Объявляет — FNumberFormattingOptions FormattingOptionsMem;
386 Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
387 Записывает в FormattingOptionsMem.MinimumFractionalDigits значение 2
388 Записывает в FormattingOptionsMem.MinimumIntegralDigits значение 1
390 Возвращает FText::AsMemory(InValue, &FormattingOptionsMem)
```

<a id="sym-989801"></a>

## UE::TraceTools::STraceStatistics::GetStatsMemoryValueText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 393 · function

```
FText UE::TraceTools::STraceStatistics::GetStatsMemoryValueText(uint64 InValue) const
```

AST · строки 393–406

```
395 Если (!SessionFilterService->HasStats())
397   Возвращает LOCTEXT("N/A", "N/A")
400 Объявляет — FNumberFormattingOptions FormattingOptionsMem;
401 Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
402 Записывает в FormattingOptionsMem.MinimumFractionalDigits значение 2
403 Записывает в FormattingOptionsMem.MinimumIntegralDigits значение 1
405 Возвращает FText::AsMemory(InValue, &FormattingOptionsMem)
```

<a id="sym-989802"></a>

## UE::TraceTools::STraceStatistics::GetStatsBandwidthText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 408 · function

```
FText UE::TraceTools::STraceStatistics::GetStatsBandwidthText(uint64 InValue) const
```

AST · строки 408–423

```
410 Если (!SessionFilterService->HasStats())
412   Возвращает FText()
415 Объявляет — FNumberFormattingOptions FormattingOptionsMem;
416 Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
417 Записывает в FormattingOptionsMem.MinimumFractionalDigits значение 2
418 Записывает в FormattingOptionsMem.MinimumIntegralDigits значение 1
420 Объявляет — FText Result = FText::AsMemory(InValue, &FormattingOptionsMem);
422 Возвращает FText::Format(LOCTEXT("TraceStatBandwidthFormat", "({0}/s)"), Result)
```

<a id="sym-989803"></a>

## UE::TraceTools::STraceStatistics::GetStatsCacheText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 425 · function

```
FText UE::TraceTools::STraceStatistics::GetStatsCacheText() const
```

AST · строки 425–444

```
427 Если (!SessionFilterService->HasStats())
429   Возвращает LOCTEXT("N/A", "N/A")
432 Объявляет — FNumberFormattingOptions FormattingOptionsMem;
433 Записывает в FormattingOptionsMem.MaximumFractionalDigits значение 2
434 Записывает в FormattingOptionsMem.MinimumFractionalDigits значение 2
435 Записывает в FormattingOptionsMem.MinimumIntegralDigits значение 1
437 Объявляет — const FTraceStatus::FStats& Stats = SessionFilterService->GetStats().StandardStats;
438 Объявляет — FText CacheAllocated = FText::AsMemory(Stats.CacheAllocated, &FormattingOptionsMem);
439 Объявляет — FText CacheUsed = FText::AsMemory(Stats.CacheUsed, &FormattingOptionsMem);
440 Объявляет — FText CacheUnused = FText::AsMemory(Stats.CacheAllocated - Stats.CacheUsed, &FormattingOptionsMem);
441 Объявляет — FText CacheWasted = FText::AsMemory(Stats.CacheWaste, &FormattingOptionsMem);
443 Возвращает FText::Format(LOCTEXT("TraceCacheTextFormat", "{0} ({1} used + {2} unused | {3} waste)"), CacheAllocated, CacheUsed, CacheUnused, CacheWasted)
```

<a id="sym-989804"></a>

## UE::TraceTools::STraceStatistics::GetTraceEndpointText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 446 · function

```
FText UE::TraceTools::STraceStatistics::GetTraceEndpointText() const
```

AST · строки 446–454

```
448 Если (!SessionFilterService->HasStats() || SessionFilterService->GetTraceEndpoint().IsEmpty())
450   Возвращает LOCTEXT("N/A", "N/A")
453 Возвращает FText::FromString(SessionFilterService->GetTraceEndpoint())
```

<a id="sym-989805"></a>

## UE::TraceTools::STraceStatistics::GetTraceSystemStateText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 456 · function

```
FText UE::TraceTools::STraceStatistics::GetTraceSystemStateText() const
```

AST · строки 456–501

```
459 Операция — static_assert((uint8)FTraceStatus::ETraceSystemStatus::NotAvailable == (uint8) FTraceAuxiliary::ETraceSystemStatus::NotAvailable);
460 Операция — static_assert((uint8)FTraceStatus::ETraceSystemStatus::Available == (uint8) FTraceAuxiliary::ETraceSystemStatus::Available);
461 Операция — static_assert((uint8)FTraceStatus::ETraceSystemStatus::TracingToFile == (uint8) FTraceAuxiliary::ETraceSystemStatus::TracingToFile);
462 Операция — static_assert((uint8)FTraceStatus::ETraceSystemStatus::TracingToServer == (uint8) FTraceAuxiliary::ETraceSystemStatus::TracingToServer);
463 Операция — static_assert((uint8)FTraceStatus::ETraceSystemStatus::TracingToCustomRelay == (uint8)FTraceAuxiliary::ETraceSystemStatus::TracingToCustomRelay);
464 Операция — static_assert((uint8)FTraceStatus::ETraceSystemStatus::TracingToSecureNetwork == (uint8)FTraceAuxiliary::ETraceSystemStatus::TracingToSecureNetwork);
465 Операция — static_assert((uint8)FTraceStatus::ETraceSystemStatus::NumValues == (uint8) FTraceAuxiliary::ETraceSystemStatus::NumValues, "ETraceSystemStatus enum values are of out sync.");
467 Если (!SessionFilterService->HasStats())
469   Возвращает LOCTEXT("N/A", "N/A")
472 Выбор ветви — switch (SessionFilterService->GetTraceSystemStatus())
474   Ветка FTraceStatus::ETraceSystemStatus::NotAvailable
476     Возвращает LOCTEXT("TraceSystemNotAvailableText", "Not Available")
478   Ветка FTraceStatus::ETraceSystemStatus::Available
480     Возвращает LOCTEXT("TraceSystemAvailableText", "Available")
482   Ветка FTraceStatus::ETraceSystemStatus::TracingToServer
484     Возвращает LOCTEXT("TracingToServerText", "Tracing to Network")
486   Ветка FTraceStatus::ETraceSystemStatus::TracingToFile
488     Возвращает LOCTEXT("TracingToFileText", "Tracing to File")
490   Ветка FTraceStatus::ETraceSystemStatus::TracingToCustomRelay
492     Возвращает LOCTEXT("TracingToCustomRelayText", "Tracing to Custom Relay")
494   Ветка FTraceStatus::ETraceSystemStatus::TracingToSecureNetwork
496     Возвращает LOCTEXT("TracingToSecureNetwork", "Tracing to secure network connection")
498   Ветка default
499     Возвращает LOCTEXT("Unknown", "Unknown")
```

<a id="sym-989806"></a>

## UE::TraceTools::STraceStatistics::GetTraceSystemStateTooltipText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 503 · function

```
FText UE::TraceTools::STraceStatistics::GetTraceSystemStateTooltipText() const
```

AST · строки 503–539

```
505 Если (!SessionFilterService->HasStats())
507   Возвращает FText::GetEmpty()
510 Выбор ветви — switch (SessionFilterService->GetTraceSystemStatus())
512   Ветка FTraceStatus::ETraceSystemStatus::NotAvailable
514     Возвращает LOCTEXT("TraceSystemNotAvailableTooltipText", "Trace system is disabled at compile time. Check the UE_TRACE_ENABLED define.")
516   Ветка FTraceStatus::ETraceSystemStatus::Available
518     Возвращает LOCTEXT("TraceSystemAvailableTooltipText", "Trace system is available and can be started. Data might be stored in the Important Events and Tail buffers.")
520   Ветка FTraceStatus::ETraceSystemStatus::TracingToServer
522     Возвращает LOCTEXT("TracingToServerTooltipText", "Tracing to network (to trace server or using a direct trace connection).")
524   Ветка FTraceStatus::ETraceSystemStatus::TracingToFile
526     Возвращает LOCTEXT("TracingToFileTooltipText", "Tracing directly to a file.")
528   Ветка FTraceStatus::ETraceSystemStatus::TracingToCustomRelay
530     Возвращает LOCTEXT("TracingToCustomRelayTooltipText", "Tracing to a custom relay.")
532   Ветка FTraceStatus::ETraceSystemStatus::TracingToSecureNetwork
534     Возвращает LOCTEXT("TracingToSecureNetwork", "Tracing to secure network connection")
536   Ветка default
537     Возвращает FText::GetEmpty()
```

<a id="sym-989807"></a>

## UE::TraceTools::STraceStatistics::CopyEndpoint_OnClicked

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 541 · function

```
FReply UE::TraceTools::STraceStatistics::CopyEndpoint_OnClicked() const
```

AST · строки 541–551

```
543 Объявляет — const FString& Endpoint = SessionFilterService->GetTraceEndpoint();
545 Если (!Endpoint.IsEmpty())
547   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Endpoint)
550 Возвращает FReply::Handled()
```

<a id="sym-989808"></a>

## UE::TraceTools::STraceStatistics::GetCopyEndpointVisibility

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.cpp, строка 553 · function

```
EVisibility UE::TraceTools::STraceStatistics::GetCopyEndpointVisibility() const
```

AST · строки 553–561

```
555 Если (!SessionFilterService->HasStats() || SessionFilterService->GetTraceEndpoint().IsEmpty())
557   Возвращает EVisibility::Collapsed
560 Возвращает EVisibility::Visible
```

<a id="sym-989809"></a>

## UE::TraceTools::STraceStatistics::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 25 · function

```
UE::TraceTools::STraceStatistics::SLATE_BEGIN_ARGS(STraceStatistics)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-989810"></a>

## UE::TraceTools::STraceStatistics::STraceStatistics

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 29 · prototype

```
UE::TraceTools::STraceStatistics::STraceStatistics()
```

[Разбор связанной реализации](symbols-0990.md#sym-989787)

<a id="sym-989811"></a>

## UE::TraceTools::STraceStatistics::~STraceStatistics

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 30 · prototype

```
UE::TraceTools::STraceStatistics::~STraceStatistics()
```

[Разбор связанной реализации](symbols-0990.md#sym-989788)

<a id="sym-989812"></a>

## UE::TraceTools::STraceStatistics::Construct

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 32 · prototype

```
void UE::TraceTools::STraceStatistics::Construct(const FArguments & InArgs,TSharedPtr<ISessionTraceFilterService> SessionFilterService)
```

Реализация для этой записи пока не установлена.

<a id="sym-989813"></a>

## UE::TraceTools::STraceStatistics::GetSettingsOnOffText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 35 · prototype

```
FText UE::TraceTools::STraceStatistics::GetSettingsOnOffText(bool InValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-989814"></a>

## UE::TraceTools::STraceStatistics::GetSettingsMemoryValueText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 36 · prototype

```
FText UE::TraceTools::STraceStatistics::GetSettingsMemoryValueText(uint64 InValue) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989800)

<a id="sym-989815"></a>

## UE::TraceTools::STraceStatistics::GetStatsMemoryValueText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 37 · prototype

```
FText UE::TraceTools::STraceStatistics::GetStatsMemoryValueText(uint64 InValue) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989801)

<a id="sym-989816"></a>

## UE::TraceTools::STraceStatistics::GetStatsBandwidthText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 38 · prototype

```
FText UE::TraceTools::STraceStatistics::GetStatsBandwidthText(uint64 InValue) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989802)

<a id="sym-989817"></a>

## UE::TraceTools::STraceStatistics::GetStatsCacheText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 39 · prototype

```
FText UE::TraceTools::STraceStatistics::GetStatsCacheText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989803)

<a id="sym-989818"></a>

## UE::TraceTools::STraceStatistics::GetTraceEndpointText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 40 · prototype

```
FText UE::TraceTools::STraceStatistics::GetTraceEndpointText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989804)

<a id="sym-989819"></a>

## UE::TraceTools::STraceStatistics::GetTraceSystemStateText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 41 · prototype

```
FText UE::TraceTools::STraceStatistics::GetTraceSystemStateText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989805)

<a id="sym-989820"></a>

## UE::TraceTools::STraceStatistics::GetTraceSystemStateTooltipText

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 42 · prototype

```
FText UE::TraceTools::STraceStatistics::GetTraceSystemStateTooltipText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989806)

<a id="sym-989821"></a>

## UE::TraceTools::STraceStatistics::CopyEndpoint_OnClicked

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 44 · prototype

```
FReply UE::TraceTools::STraceStatistics::CopyEndpoint_OnClicked() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989807)

<a id="sym-989822"></a>

## UE::TraceTools::STraceStatistics::GetCopyEndpointVisibility

Source/Developer/TraceTools/Private/Widgets/STraceStatistics.h, строка 45 · prototype

```
EVisibility UE::TraceTools::STraceStatistics::GetCopyEndpointVisibility() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989808)

<a id="sym-989823"></a>

## UE::TraceTools::ITraceToolsModule::CreateTraceControlWidget

Source/Developer/TraceTools/Public/TraceTools/Interfaces/ITraceToolsModule.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::TraceTools::ITraceToolsModule::CreateTraceControlWidget(TSharedPtr<ITraceController> InTraceController)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989824"></a>

## UE::TraceTools::ITraceToolsModule::CreateTraceControlWidget

Source/Developer/TraceTools/Public/TraceTools/Interfaces/ITraceToolsModule.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::TraceTools::ITraceToolsModule::CreateTraceControlWidget(TSharedPtr<ITraceController> InTraceController,FGuid InstanceId)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989825"></a>

## UE::TraceTools::ITraceToolsModule::SetTraceControlWidgetInstanceId

Source/Developer/TraceTools/Public/TraceTools/Interfaces/ITraceToolsModule.h, строка 42 · prototype

```
void UE::TraceTools::ITraceToolsModule::SetTraceControlWidgetInstanceId(TSharedRef<SWidget> Widget,FGuid InstanceId)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-989826"></a>

## UE::TraceTools::ITraceToolsModule::~ITraceToolsModule

Source/Developer/TraceTools/Public/TraceTools/Interfaces/ITraceToolsModule.h, строка 48 · prototype

```
UE::TraceTools::ITraceToolsModule::~ITraceToolsModule()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989827"></a>

## UE::TraceTools::SToggleTraceButton::DECLARE_DELEGATE

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 29 · prototype

```
UE::TraceTools::SToggleTraceButton::DECLARE_DELEGATE(FOnToggleTraceRequested)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnToggleTraceRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-989828"></a>

## UE::TraceTools::SToggleTraceButton::SLATE_BEGIN_ARGS

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 31 · function

```
UE::TraceTools::SToggleTraceButton::SLATE_BEGIN_ARGS(SToggleTraceButton)
```

AST · строки 31–34

```
32 Инициализирует — : _ButtonSize(EButtonSize::StatusBar) , _ShowStopButton(true)
34 Пустое тело функции.
```

<a id="sym-989829"></a>

## UE::TraceTools::SToggleTraceButton::SToggleTraceButton

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 57 · prototype

```
UE::TraceTools::SToggleTraceButton::SToggleTraceButton()
```

[Разбор связанной реализации](symbols-0990.md#sym-989590)

<a id="sym-989830"></a>

## UE::TraceTools::SToggleTraceButton::~SToggleTraceButton

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 58 · prototype

```
UE::TraceTools::SToggleTraceButton::~SToggleTraceButton()
```

[Разбор связанной реализации](symbols-0990.md#sym-989591)

<a id="sym-989831"></a>

## UE::TraceTools::SToggleTraceButton::Construct

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 60 · prototype

```
void UE::TraceTools::SToggleTraceButton::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-989832"></a>

## UE::TraceTools::SToggleTraceButton::GetRecordingButtonColor

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 63 · prototype

```
FSlateColor UE::TraceTools::SToggleTraceButton::GetRecordingButtonColor() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989598)

<a id="sym-989833"></a>

## UE::TraceTools::SToggleTraceButton::GetRecordingButtonOutlineColor

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 64 · prototype

```
FSlateColor UE::TraceTools::SToggleTraceButton::GetRecordingButtonOutlineColor() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989599)

<a id="sym-989834"></a>

## UE::TraceTools::SToggleTraceButton::GetRecordingButtonTooltipText

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 65 · prototype

```
FText UE::TraceTools::SToggleTraceButton::GetRecordingButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989600)

<a id="sym-989835"></a>

## UE::TraceTools::SToggleTraceButton::GetRecordingButtonLabelText

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 66 · prototype

```
FText UE::TraceTools::SToggleTraceButton::GetRecordingButtonLabelText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989601)

<a id="sym-989836"></a>

## UE::TraceTools::SToggleTraceButton::GetStartTraceIconVisibility

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 68 · prototype

```
EVisibility UE::TraceTools::SToggleTraceButton::GetStartTraceIconVisibility() const
```

Реализация для этой записи пока не установлена.

<a id="sym-989837"></a>

## UE::TraceTools::SToggleTraceButton::GetStopTraceIconVisibility

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 69 · prototype

```
EVisibility UE::TraceTools::SToggleTraceButton::GetStopTraceIconVisibility() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989597)

<a id="sym-989838"></a>

## UE::TraceTools::SToggleTraceButton::ToggleTrace_OnClicked

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 71 · prototype

```
void UE::TraceTools::SToggleTraceButton::ToggleTrace_OnClicked() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989602)

<a id="sym-989839"></a>

## UE::TraceTools::SToggleTraceButton::GetToggleTraceCenterBrush

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 73 · prototype

```
const FSlateBrush * UE::TraceTools::SToggleTraceButton::GetToggleTraceCenterBrush() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989603)

<a id="sym-989840"></a>

## UE::TraceTools::SToggleTraceButton::GetToggleTraceOutlineBrush

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 74 · prototype

```
const FSlateBrush * UE::TraceTools::SToggleTraceButton::GetToggleTraceOutlineBrush() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989604)

<a id="sym-989841"></a>

## UE::TraceTools::SToggleTraceButton::GetToggleTraceStopBrush

Source/Developer/TraceTools/Public/TraceTools/Widgets/SToggleTraceButton.h, строка 75 · prototype

```
const FSlateBrush * UE::TraceTools::SToggleTraceButton::GetToggleTraceStopBrush() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989605)

<a id="sym-989842"></a>

## FCustomFontColumn::Supports

Source/Developer/TranslationEditor/Private/CustomFontColumn.cpp, строка 34 · function

```
bool FCustomFontColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

AST · строки 34–53

```
36 Объявляет — bool IsSupported = false;
38 Если ( Column->GetDataSource()->IsValid() )
40   Объявляет — TSharedPtr< FPropertyPath > PropertyPath = Column->GetDataSource()->AsPropertyPath();
41   Если ( PropertyPath.IsValid() && PropertyPath->GetNumProperties() > 0 )
43     Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath->GetRootProperty();
44     Объявляет — FProperty* Property = PropertyInfo.Property.Get();
45     Если (SupportedProperties.Contains(Property))
47       Записывает в IsSupported значение true
52 Возвращает IsSupported
```

<a id="sym-989843"></a>

## FCustomFontColumn::CreateColumnLabel

Source/Developer/TranslationEditor/Private/CustomFontColumn.cpp, строка 55 · function

```
TSharedPtr<SWidget> FCustomFontColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 55–99

```
57 Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Left ) .VAlign( VAlign_Center ) .FillWidth(2) [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( Style ) ) .Text( Column->GetDisplayName() ) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .FillWidth(2) [ SNew( SButton ) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .OnClicked(OnChangeFontButtonClicked) [ SNew( STextBlock ) .Text((FText::Format(LOCTEXT("ChooseFontButton", "Choose {0} Font: "), Column->GetDisplayName()))) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .FillWidth(1) .Padding( 0.0f, 4.0f, 0.0f, 4.0f ) [ SNew( SSpinBox<int32> ) .Delta(1) .MinValue(1) .MaxValue(100) .Value(Font.Size) .OnValueCommitted( OnFontSizeValueCommitted ) ]
```

<a id="sym-989844"></a>

## FCustomFontColumn::CreateCellPresenter

Source/Developer/TranslationEditor/Private/CustomFontColumn.cpp, строка 101 · function

```
TSharedPtr<IPropertyTableCellPresenter> FCustomFontColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

AST · строки 101–111

```
103 Объявляет — TSharedPtr< IPropertyHandle > PropertyHandle = Cell->GetPropertyHandle();
104 Если ( PropertyHandle.IsValid() )
106   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
107   Возвращает PropertyEditorModule.CreateTextPropertyCellPresenter(Cell->GetNode().ToSharedRef(), Utilities, &Font)
110 Возвращает NULL
```

<a id="sym-989845"></a>

## FCustomFontColumn::FCustomFontColumn

Source/Developer/TranslationEditor/Private/CustomFontColumn.h, строка 28 · function

```
FCustomFontColumn::FCustomFontColumn(FSlateFontInfo InFont=FAppStyle::GetFontStyle (PropertyTableConstants::NormalFontStyle),FOnClicked InOnChangeFontButtonClicked=NULL,FOnInt32ValueCommitted InOnFontSizeValueCommitted=NULL)
```

AST · строки 28–32

```
29 Инициализирует — : Font(InFont) , OnChangeFontButtonClicked(InOnChangeFontButtonClicked) , OnFontSizeValueCommitted(InOnFontSizeValueCommitted)
32 Пустое тело функции.
```

<a id="sym-989846"></a>

## FCustomFontColumn::Supports

Source/Developer/TranslationEditor/Private/CustomFontColumn.h, строка 35 · prototype

```
bool FCustomFontColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989842)

Комментарий исходника

```
Begin IPropertyTableCustomColumn interface
```

<a id="sym-989847"></a>

## FCustomFontColumn::CreateColumnLabel

Source/Developer/TranslationEditor/Private/CustomFontColumn.h, строка 36 · prototype

```
TSharedPtr<SWidget> FCustomFontColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989843)

<a id="sym-989848"></a>

## FCustomFontColumn::CreateCellPresenter

Source/Developer/TranslationEditor/Private/CustomFontColumn.h, строка 37 · prototype

```
TSharedPtr<IPropertyTableCellPresenter> FCustomFontColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

[Разбор связанной реализации](symbols-0990.md#sym-989844)

<a id="sym-989849"></a>

## FCustomFontColumn::SetFont

Source/Developer/TranslationEditor/Private/CustomFontColumn.h, строка 55 · function

```
void FCustomFontColumn::SetFont(FSlateFontInfo InFont)
```

Выполняет присваивание Font из InFont. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в Font значение InFont
```

<a id="sym-989850"></a>

## FCustomFontColumn::AddSupportedProperty

Source/Developer/TranslationEditor/Private/CustomFontColumn.h, строка 60 · function

```
void FCustomFontColumn::AddSupportedProperty(FProperty * Property)
```

Передаёт управление SupportedProperties.Add с аргументами Property. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает SupportedProperties.Add(Property)
```

<a id="sym-989851"></a>

## FCustomFontColumn::SetOnChangeFontButtonClicked

Source/Developer/TranslationEditor/Private/CustomFontColumn.h, строка 65 · function

```
void FCustomFontColumn::SetOnChangeFontButtonClicked(FOnClicked InOnClicked)
```

Выполняет присваивание OnChangeFontButtonClicked из InOnClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в OnChangeFontButtonClicked значение InOnClicked
```

<a id="sym-989852"></a>

## FCustomFontColumn::SetOnFontSizeValueCommitted

Source/Developer/TranslationEditor/Private/CustomFontColumn.h, строка 70 · function

```
void FCustomFontColumn::SetOnFontSizeValueCommitted(FOnInt32ValueCommitted InOnFontSizeValueCommitted)
```

Выполняет присваивание OnFontSizeValueCommitted из InOnFontSizeValueCommitted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в OnFontSizeValueCommitted значение InOnFontSizeValueCommitted
```

<a id="sym-989853"></a>

## ITranslationEditor::OpenTranslationEditor

Source/Developer/TranslationEditor/Private/ITranslationEditor.cpp, строка 13 · function

```
void ITranslationEditor::OpenTranslationEditor(const FString & InManifestFile,const FString & InNativeArchiveFile,const FString & InArchiveFileToEdit)
```

AST · строки 13–35

```
16 Если (!OpenTranslationEditors.Contains(InArchiveFileToEdit))
18   Объявляет — FTranslationEditorModule& TranslationEditorModule = FModuleManager::LoadModuleChecked<FTranslationEditorModule>("TranslationEditor");
19   Объявляет — bool bLoadedSuccessfully = false;
20   Объявляет — ITranslationEditor* NewTranslationEditor = (ITranslationEditor*)&(TranslationEditorModule.CreateTranslationEditor(InManifestFile, InNativeArchiveFile, InArchiveFileToEdit, bLoadedSuccessfully).Get());
22   Вызывает NewTranslationEditor->RegisterTranslationEditor()
24   Если (!bLoadedSuccessfully)
26     Вызывает NewTranslationEditor->CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
29 Иначе
32   Объявляет — ITranslationEditor* OpenEditor = *OpenTranslationEditors.Find(InArchiveFileToEdit);
33   Вызывает OpenEditor->FocusWindow()
```

<a id="sym-989854"></a>

## ITranslationEditor::OpenTranslationEditor

Source/Developer/TranslationEditor/Private/ITranslationEditor.cpp, строка 37 · function

```
void ITranslationEditor::OpenTranslationEditor(ULocalizationTarget * const LocalizationTarget,const FString & CultureToEdit)
```

AST · строки 37–69

```
39 Вызывает check(LocalizationTarget)
40 Объявляет — const FString ManifestFile = LocalizationConfigurationScript::GetManifestPath(LocalizationTarget);
41 Объявляет — FString NativeCultureName;
42 Если (LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
44   Записывает в NativeCultureName значение LocalizationTarget->Settings.SupportedCulturesStatistics[LocalizationTarget->Settings.NativeCultureIndex].CultureName
46 Объявляет — const FString NativeArchiveFile = NativeCultureName.IsEmpty() ? FString() : LocalizationConfigurationScript::GetArchivePath(LocalizationTarget, NativeCultureName);
47 Объявляет — const FString ArchiveFile = LocalizationConfigurationScript::GetArchivePath(LocalizationTarget, CultureToEdit);
50 Если (!OpenTranslationEditors.Contains(ArchiveFile))
52   Объявляет — FTranslationEditorModule& TranslationEditorModule = FModuleManager::LoadModuleChecked<FTranslationEditorModule>("TranslationEditor");
53   Объявляет — bool bLoadedSuccessfully = false;
54   Объявляет — ITranslationEditor* NewTranslationEditor = (ITranslationEditor*)&(TranslationEditorModule.CreateTranslationEditor(LocalizationTarget, CultureToEdit, bLoadedSuccessfully).Get());
56   Вызывает NewTranslationEditor->RegisterTranslationEditor()
58   Если (!bLoadedSuccessfully)
60     Вызывает NewTranslationEditor->CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
63 Иначе
66   Объявляет — ITranslationEditor* OpenEditor = *OpenTranslationEditors.Find(ArchiveFile);
67   Вызывает OpenEditor->FocusWindow()
```

<a id="sym-989855"></a>

## ITranslationEditor::RegisterTranslationEditor

Source/Developer/TranslationEditor/Private/ITranslationEditor.cpp, строка 71 · function

```
void ITranslationEditor::RegisterTranslationEditor()
```

Передаёт управление ITranslationEditor::OpenTranslationEditors.Add с аргументами ArchiveFilePath, this. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает ITranslationEditor::OpenTranslationEditors.Add(ArchiveFilePath, this)
```

<a id="sym-989856"></a>

## ITranslationEditor::UnregisterTranslationEditor

Source/Developer/TranslationEditor/Private/ITranslationEditor.cpp, строка 76 · function

```
void ITranslationEditor::UnregisterTranslationEditor()
```

Передаёт управление OpenTranslationEditors.Remove с аргументами ArchiveFilePath. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает OpenTranslationEditors.Remove(ArchiveFilePath)
```

<a id="sym-989857"></a>

## ITranslationEditor::OnClose

Source/Developer/TranslationEditor/Private/ITranslationEditor.cpp, строка 81 · function

```
void ITranslationEditor::OnClose()
```

Передаёт управление ITranslationEditor::UnregisterTranslationEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает ITranslationEditor::UnregisterTranslationEditor()
```

<a id="sym-989858"></a>

## ITranslationEditor::OpenTranslationPicker

Source/Developer/TranslationEditor/Private/ITranslationEditor.cpp, строка 88 · function

```
void ITranslationEditor::OpenTranslationPicker()
```

AST · строки 88–94

```
90 Если (!TranslationPickerManager::IsPickerWindowOpen())
92   Вызывает TranslationPickerManager::OpenPickerWindow()
```

<a id="sym-989859"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTranslationEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-989860"></a>

## FLocTextIdentity::FLocTextIdentity

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 42 · function

```
FLocTextIdentity::FLocTextIdentity(FLocKey InNamespace,FLocKey InKey)
```

AST · строки 42–46

```
43 Инициализирует — : Namespace(MoveTemp(InNamespace)) , Key(MoveTemp(InKey))
45 Пустое тело функции.
```

<a id="sym-989861"></a>

## FLocTextIdentity::GetNamespace

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 48 · function

```
const FLocKey & FLocTextIdentity::GetNamespace() const
```

Границы Ctags · строки 48–51

```
50 Возвращает Namespace
```

<a id="sym-989862"></a>

## FLocTextIdentity::GetKey

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 53 · function

```
const FLocKey & FLocTextIdentity::GetKey() const
```

Границы Ctags · строки 53–56

```
55 Возвращает Key
```

<a id="sym-989863"></a>

## FLocTextIdentity::operator ==

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 58 · function

```
bool FLocTextIdentity::operator ==(const FLocTextIdentity & Other) const
```

AST · строки 58–61

```
60 Возвращает Namespace == Other.Namespace && Key == Other.Key
```

<a id="sym-989864"></a>

## FLocTextIdentity::operator !=

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 63 · function

```
bool FLocTextIdentity::operator !=(const FLocTextIdentity & Other) const
```

AST · строки 63–66

```
65 Возвращает Namespace != Other.Namespace || Key != Other.Key
```

<a id="sym-989865"></a>

## GetTypeHash

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 68 · function

```
uint32 GetTypeHash(const FLocTextIdentity & Id)
```

AST · строки 68–71

```
70 Возвращает HashCombine(GetTypeHash(Id.Namespace), GetTypeHash(Id.Key))
```

<a id="sym-989866"></a>

## FTranslationDataManager::FTranslationDataManager

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 78 · function

```
FTranslationDataManager::FTranslationDataManager(const FString & InManifestFilePath,const FString & InNativeArchiveFilePath,const FString & InArchiveFilePath)
```

AST · строки 78–85

```
79 Инициализирует — : OpenedManifestFilePath(InManifestFilePath) , NativeArchiveFilePath(InNativeArchiveFilePath) , OpenedArchiveFilePath(InArchiveFilePath) , bLoadedSuccessfully(true)
84 Вызывает Initialize()
```

<a id="sym-989867"></a>

## FTranslationDataManager::FTranslationDataManager

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 87 · function

```
FTranslationDataManager::FTranslationDataManager(ULocalizationTarget * const LocalizationTarget,const FString & CultureToEdit)
```

AST · строки 87–106

```
88 Инициализирует — : bLoadedSuccessfully(true)
90 Вызывает check(LocalizationTarget)
92 Объявляет — const FString ManifestFile = LocalizationConfigurationScript::GetManifestPath(LocalizationTarget);
93 Объявляет — FString NativeCultureName;
94 Если (LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
96   Записывает в NativeCultureName значение LocalizationTarget->Settings.SupportedCulturesStatistics[LocalizationTarget->Settings.NativeCultureIndex].CultureName
98 Объявляет — const FString NativeArchiveFile = NativeCultureName.IsEmpty() ? FString() : LocalizationConfigurationScript::GetArchivePath(LocalizationTarget, NativeCultureName);
99 Объявляет — const FString ArchiveFileToEdit = LocalizationConfigurationScript::GetArchivePath(LocalizationTarget, CultureToEdit);
101 Записывает в OpenedManifestFilePath значение ManifestFile
102 Записывает в NativeArchiveFilePath значение NativeArchiveFile
103 Записывает в OpenedArchiveFilePath значение ArchiveFileToEdit
105 Вызывает Initialize()
```

<a id="sym-989868"></a>

## FTranslationDataManager::Initialize

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 108 · function

```
void FTranslationDataManager::Initialize()
```

AST · строки 108–218

```
110 Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadingTranslationData", "Loading Translation Data..."), true)
111 Объявляет — TArray<UTranslationUnit*> TranslationUnits;
113 Записывает в ManifestAtHeadRevisionPtr значение ReadManifest( OpenedManifestFilePath )
114 Если (ManifestAtHeadRevisionPtr.IsValid())
116   Объявляет — TSharedRef< FInternationalizationManifest > ManifestAtHeadRevision = ManifestAtHeadRevisionPtr.ToSharedRef();
117   Объявляет — int32 ManifestEntriesCount = ManifestAtHeadRevision->GetNumEntriesBySourceText();
119   Если (ManifestEntriesCount < 1)
121     Записывает в bLoadedSuccessfully значение false
122     Объявляет — FFormatNamedArguments Arguments;
123     Вызывает Arguments.Add( TEXT("ManifestFilePath"), FText::FromString(OpenedManifestFilePath) )
124     Вызывает Arguments.Add( TEXT("ManifestEntriesCount"), FText::AsNumber(ManifestEntriesCount) )
125     Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
126     Вызывает TranslationEditorMessageLog.Error(FText::Format(LOCTEXT("CurrentManifestEmpty", "Most current translation manifest ({ManifestFilePath}) has {ManifestEntriesCount} entries."), Arguments))
127     Вызывает TranslationEditorMessageLog.Notify(LOCTEXT("TranslationLoadError", "Error Loading Translations!"))
128     Вызывает TranslationEditorMessageLog.Open(EMessageSeverity::Error)
131   Записывает в ArchivePtr значение ReadArchive(OpenedArchiveFilePath)
132   Записывает в NativeArchivePtr значение NativeArchiveFilePath != OpenedArchiveFilePath ? ReadArchive(NativeArchiveFilePath) : ArchivePtr
134   Если (ArchivePtr.IsValid())
136     Объявляет — int32 NumManifestEntriesParsed = 0;
138     Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadingCurrentManifest", "Loading Entries from Current Translation Manifest..."), true)
141     Цикл — for (auto ManifestItr = ManifestAtHeadRevision->GetEntriesBySourceTextIterator(); ManifestItr; ++ManifestItr, ++NumManifestEntriesParsed)
143       Вызывает GWarn->StatusUpdate(NumManifestEntriesParsed, ManifestEntriesCount, FText::Format(LOCTEXT("LoadingCurrentManifestEntries", "Loading Entry {0} of {1} from Current Translation Manifest..."), FText::AsNumber(NumManifestEntriesParsed), FText::AsNumber(ManifestEntriesCount)))
144       Объявляет — const TSharedRef<FManifestEntry> ManifestEntry = ManifestItr.Value();
145       Объявляет — TMap< FLocTextIdentity, UTranslationUnit* > IdentityToTranslationUnitMap;
147       Цикл — for(auto ContextIter( ManifestEntry->Contexts.CreateConstIterator() ); ContextIter; ++ContextIter)
149         Объявляет — FTranslationContextInfo ContextInfo;
150         Объявляет — const FManifestContext& AContext = *ContextIter;
152         Записывает в ContextInfo.Context значение AContext.SourceLocation
153         Записывает в ContextInfo.Key значение AContext.Key.GetString()
154         Ветка препроцессора — #if WITH_EDITORONLY_DATA
155           Записывает в ContextInfo.DevNotes значение AContext.DevNotes
159         Объявляет — UTranslationUnit*& TranslationUnit = IdentityToTranslationUnitMap.FindOrAdd(FLocTextIdentity(ManifestEntry->Namespace, AContext.Key));
160         Если (!TranslationUnit)
162           Записывает в TranslationUnit значение NewObject<UTranslationUnit>()
163           Вызывает check(TranslationUnit != nullptr)
165           Вызывает TranslationUnit->SetFlags(RF_Transactional)
166           Записывает в TranslationUnit->HasBeenReviewed значение false
167           Записывает в TranslationUnit->Source значение ManifestEntry->Source.Text
168           Записывает в TranslationUnit->Namespace значение ManifestEntry->Namespace.GetString()
169           Записывает в TranslationUnit->Key значение AContext.Key.GetString()
170           Записывает в TranslationUnit->KeyMetaDataObject значение AContext.KeyMetadataObj
173         Если (NativeArchivePtr.IsValid() && NativeArchivePtr != ArchivePtr)
175           Объявляет — const TSharedPtr<FArchiveEntry> NativeArchiveEntry = NativeArchivePtr->FindEntryByKey(ManifestEntry->Namespace, AContext.Key, AContext.KeyMetadataObj);
177           Если (NativeArchiveEntry.IsValid() && !NativeArchiveEntry->Translation.IsExactMatch(NativeArchiveEntry->Source))
179             Записывает в TranslationUnit->Source значение NativeArchiveEntry->Translation.Text
183         Вызывает TranslationUnit->Contexts.Add(ContextInfo)
187       Объявляет — TArray<UTranslationUnit*> TranslationUnitsToAdd;
188       Вызывает IdentityToTranslationUnitMap.GenerateValueArray(TranslationUnitsToAdd)
189       Вызывает TranslationUnits.Append(TranslationUnitsToAdd)
191     Вызывает GWarn->EndSlowTask()
193     Вызывает LoadFromArchive(TranslationUnits)
195   Иначе
197     Записывает в bLoadedSuccessfully значение false
198     Объявляет — FFormatNamedArguments Arguments;
199     Вызывает Arguments.Add( TEXT("ArchiveFilePath"), FText::FromString(OpenedArchiveFilePath) )
200     Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
201     Вызывает TranslationEditorMessageLog.Error(FText::Format(LOCTEXT("FailedToLoadCurrentArchive", "Failed to load most current translation archive ({ArchiveFilePath}), unable to load translations."), Arguments))
202     Вызывает TranslationEditorMessageLog.Notify(LOCTEXT("TranslationLoadError", "Error Loading Translations!"))
203     Вызывает TranslationEditorMessageLog.Open(EMessageSeverity::Error)
206 Иначе
208   Записывает в bLoadedSuccessfully значение false
209   Объявляет — FFormatNamedArguments Arguments;
210   Вызывает Arguments.Add( TEXT("ManifestFilePath"), FText::FromString(OpenedManifestFilePath) )
211   Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
212   Вызывает TranslationEditorMessageLog.Error(FText::Format(LOCTEXT("FailedToLoadCurrentManifest", "Failed to load most current translation manifest ({ManifestFilePath}), unable to load translations."), Arguments))
213   Вызывает TranslationEditorMessageLog.Notify(LOCTEXT("TranslationLoadError", "Error Loading Translations!"))
214   Вызывает TranslationEditorMessageLog.Open(EMessageSeverity::Error)
217 Вызывает GWarn->EndSlowTask()
```

<a id="sym-989869"></a>

## FTranslationDataManager::~FTranslationDataManager

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 220 · function

```
FTranslationDataManager::~FTranslationDataManager()
```

Передаёт управление RemoveTranslationUnitArrayfromRoot с аргументами AllTranslations. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает RemoveTranslationUnitArrayfromRoot(AllTranslations)
```

<a id="sym-989870"></a>

## FTranslationDataManager::ReadManifest

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 225 · function

```
TSharedPtr<FInternationalizationManifest> FTranslationDataManager::ReadManifest(const FString & ManifestFilePathToRead)
```

AST · строки 225–236

```
227 Объявляет — TSharedPtr<FInternationalizationManifest> InternationalizationManifest = MakeShareable(new FInternationalizationManifest);
229 Если (!FJsonInternationalizationManifestSerializer::DeserializeManifestFromFile(ManifestFilePathToRead, InternationalizationManifest.ToSharedRef()))
231   Вызывает UE_LOGF(LogTranslationEditor, Error, "Could not read manifest file %ls.", *ManifestFilePathToRead)
232   Вызывает InternationalizationManifest.Reset()
235 Возвращает InternationalizationManifest
```

<a id="sym-989871"></a>

## FTranslationDataManager::ReadArchive

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 238 · function

```
TSharedPtr<FInternationalizationArchive> FTranslationDataManager::ReadArchive(const FString & ArchiveFilePath)
```

AST · строки 238–249

```
240 Объявляет — TSharedPtr<FInternationalizationArchive> InternationalizationArchive = MakeShareable(new FInternationalizationArchive);
242 Если (!FJsonInternationalizationArchiveSerializer::DeserializeArchiveFromFile(ArchiveFilePath, InternationalizationArchive.ToSharedRef(), ManifestAtHeadRevisionPtr, nullptr))
244   Вызывает UE_LOGF(LogTranslationEditor, Error, "Could not read archive file %ls.", *ArchiveFilePath)
245   Вызывает InternationalizationArchive.Reset()
248 Возвращает InternationalizationArchive
```

<a id="sym-989872"></a>

## FTranslationDataManager::WriteTranslationData

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 251 · function

```
bool FTranslationDataManager::WriteTranslationData(bool bForceWrite)
```

AST · строки 251–294

```
253 Объявляет — bool bSuccess = false;
256 Если (ArchivePtr.IsValid())
258   Объявляет — TSharedRef< FInternationalizationArchive > Archive = ArchivePtr.ToSharedRef();
260   Объявляет — bool bNeedsWrite = false;
262   Объявляет — auto WriteTranslationUnits = [&Archive , &bNeedsWrite](const TArray<UTranslationUnit*> InTranslationUnits) { for (UTranslationUnit* TranslationUnit : InTranslationUnits) { if (TranslationUnit) { TSharedPtr<FArchiveEntry> OldArchiveEntry = Archive->FindEntryByKey(TranslationUnit->Namespace, TranslationUnit->Key, TranslationUnit->KeyMetaDataObject); if (TranslationUnit->HasBeenReviewed && (!OldArchiveEntry || !OldArchiveEntry->Source.Text.Equals(TranslationUnit->Source, ESearchCase::CaseSensitive) || !OldArchiveEntry->Translation.Text.Equals(TranslationUnit->Translation, ESearchCase::CaseSensitive))) { Archive->SetTranslation(TranslationUnit->Namespace, TranslationUnit->Key, FLocItem(TranslationUnit->Source), FLocItem(TranslationUnit->Translation), TranslationUnit->KeyMetaDataObject); bNeedsWrite = true; } } } };
278   Вызывает WriteTranslationUnits(Untranslated)
279   Вызывает WriteTranslationUnits(Review)
280   Вызывает WriteTranslationUnits(Complete)
282   Записывает в bSuccess значение true
284   Если (bForceWrite || bNeedsWrite)
286     Объявляет — FString FinalArchiveJson;
287     Вызывает FJsonInternationalizationArchiveSerializer::SerializeArchiveToString(Archive, FinalArchiveJson)
289     Записывает в bSuccess значение WriteJSONToTextFile(FinalArchiveJson, OpenedArchiveFilePath)
293 Возвращает bSuccess
```

<a id="sym-989873"></a>

## FTranslationDataManager::WriteTranslationData::__anonfdfade7e0102

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 263 · function

```
FTranslationDataManager::WriteTranslationData::__anonfdfade7e0102(const TArray<UTranslationUnit*> InTranslationUnits)
```

Лямбда AST · строки 263–276

```
262 Захват лямбды — [&Archive , &bNeedsWrite]
264 Перебор — for (UTranslationUnit* TranslationUnit : InTranslationUnits)
266   Если (TranslationUnit)
268     Объявляет — TSharedPtr<FArchiveEntry> OldArchiveEntry = Archive->FindEntryByKey(TranslationUnit->Namespace, TranslationUnit->Key, TranslationUnit->KeyMetaDataObject);
269     Если (TranslationUnit->HasBeenReviewed && (!OldArchiveEntry || !OldArchiveEntry->Source.Text.Equals(TranslationUnit->Source, ESearchCase::CaseSensitive) || !OldArchiveEntry->Translation.Text.Equals(TranslationUnit->Translation, ESearchCase::CaseSensitive)))
271       Вызывает Archive->SetTranslation(TranslationUnit->Namespace, TranslationUnit->Key, FLocItem(TranslationUnit->Source), FLocItem(TranslationUnit->Translation), TranslationUnit->KeyMetaDataObject)
272       Записывает в bNeedsWrite значение true
```

<a id="sym-989874"></a>

## FTranslationDataManager::WriteJSONToTextFile

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 296 · function

```
bool FTranslationDataManager::WriteJSONToTextFile(const FString & Output,const FString & Filename)
```

AST · строки 296–402

```
298 Объявляет — bool CheckoutAndSaveWasSuccessful = true;
299 Объявляет — bool bPreviouslyCheckedOut = false;
302 Если ( !Filename.IsEmpty() )
305   Если (ISourceControlModule::Get().IsEnabled())
308     Если (CheckedOutFiles.Contains(Filename))
310       Записывает в bPreviouslyCheckedOut значение true
312     Иначе
312       Если (!USourceControlHelpers::CheckOutOrAddFile(Filename))
314         Объявляет — FFormatNamedArguments Arguments;
315         Вызывает Arguments.Add(TEXT("Filename"), FText::FromString(Filename))
317         Объявляет — FMessageLog SourceControlMessageLog("SourceControl");
318         Вызывает SourceControlMessageLog.Error(FText::Format(LOCTEXT("CheckoutFailed", "Check out of file '{Filename}' failed."), Arguments))
319         Вызывает SourceControlMessageLog.Notify(LOCTEXT("TranslationArchiveCheckoutFailed", "Failed to Check Out Translation Archive!"))
320         Вызывает SourceControlMessageLog.Open(EMessageSeverity::Error)
321         Записывает в CheckoutAndSaveWasSuccessful значение false
323       Иначе
325         Вызывает CheckedOutFiles.Add(Filename)
329   Если ( CheckoutAndSaveWasSuccessful )
332     Если (!FFileHelper::SaveStringToFile(Output, *Filename, FFileHelper::EEncodingOptions::ForceUnicode))
335       Если (bPreviouslyCheckedOut)
337         Записывает в bPreviouslyCheckedOut значение false
339         Если ( !USourceControlHelpers::CheckOutOrAddFile(Filename) )
341           Объявляет — FFormatNamedArguments Arguments;
342           Вызывает Arguments.Add( TEXT("Filename"), FText::FromString(Filename) )
344           Объявляет — FMessageLog SourceControlMessageLog("SourceControl");
345           Вызывает SourceControlMessageLog.Error(FText::Format(LOCTEXT("CheckoutFailed", "Check out of file '{Filename}' failed."), Arguments))
346           Вызывает SourceControlMessageLog.Notify(LOCTEXT("TranslationArchiveCheckoutFailed", "Failed to Check Out Translation Archive!"))
347           Вызывает SourceControlMessageLog.Open(EMessageSeverity::Error)
348           Записывает в CheckoutAndSaveWasSuccessful значение false
350           Вызывает CheckedOutFiles.Remove(Filename)
354       Объявляет — FFormatNamedArguments Arguments;
355       Вызывает Arguments.Add( TEXT("Filename"), FText::FromString(Filename) )
356       Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
357       Вызывает TranslationEditorMessageLog.Error(FText::Format(LOCTEXT("WriteFileFailed", "Failed to write localization entries to file '{Filename}'."), Arguments))
358       Вызывает TranslationEditorMessageLog.Notify(LOCTEXT("FileWriteFailed", "Failed to Write Translations to File!"))
359       Вызывает TranslationEditorMessageLog.Open(EMessageSeverity::Error)
360       Записывает в CheckoutAndSaveWasSuccessful значение false
364 Иначе
366   Записывает в CheckoutAndSaveWasSuccessful значение false
370 Если (!bPreviouslyCheckedOut && CheckoutAndSaveWasSuccessful)
372   Операция — struct Local { /** * Called by our notification's hyperlink to open the Source Control message log */ static void OpenSourceControlMessageLog( ) { FMessageLog("SourceControl").Open(); } }
383   Объявляет — FFormatNamedArguments Arguments;
384   Вызывает Arguments.Add( TEXT("Filename"), FText::FromString(Filename) )
387   Объявляет — FMessageLog TranslationEditorMessageLog("SourceControl");
388   Вызывает TranslationEditorMessageLog.Info(FText::Format(LOCTEXT("TranslationArchiveCheckedOut", "Successfully checked out and saved translation archive '{Filename}'. Please check-in this file later via your revision control application."), Arguments))
391   Объявляет — FNotificationInfo Info( LOCTEXT("ArchiveCheckedOut", "Translation Archive Successfully Checked Out and Saved.") );
392   Записывает в Info.ExpireDuration значение 5
393   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic(&Local::OpenSourceControlMessageLog)
394   Записывает в Info.HyperlinkText значение LOCTEXT("ShowMessageLogHyperlink", "Show Message Log")
395   Записывает в Info.bFireAndForget значение true
396   Записывает в Info.bUseSuccessFailIcons значение true
397   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("NotificationList.SuccessImage"))
398   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
401 Возвращает CheckoutAndSaveWasSuccessful
```

<a id="sym-989875"></a>

## FTranslationDataManager::WriteJSONToTextFile::Local::OpenSourceControlMessageLog

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 377 · function

```
void FTranslationDataManager::WriteJSONToTextFile::Local::OpenSourceControlMessageLog()
```

AST · строки 377–380

```
379 Вызывает FMessageLog("SourceControl").Open()
```

<a id="sym-989876"></a>

## FTranslationDataManager::GetHistoryForTranslationUnits

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 404 · function

```
void FTranslationDataManager::GetHistoryForTranslationUnits()
```

AST · строки 404–595

```
406 Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadingSourceControlHistory", "Loading Translation History from Revision Control..."), true)
408 Объявляет — TArray<UTranslationUnit*>& TranslationUnits = AllTranslations;
409 Объявляет — const FString& InManifestFilePath = OpenedManifestFilePath;
412 Вызывает UnloadHistoryInformation()
415 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
416 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> UpdateStatusOperation = ISourceControlOperation::Create<FUpdateStatus>();
417 Вызывает UpdateStatusOperation->SetUpdateHistory( true )
418 Объявляет — ECommandResult::Type Result = SourceControlProvider.Execute(UpdateStatusOperation, InManifestFilePath);
419 Объявляет — bool bGetHistoryFromSourceControlSucceeded = Result == ECommandResult::Succeeded;
422 Объявляет — TArray<FString> Files;
423 Объявляет — TArray< TSharedRef<ISourceControlState, ESPMode::ThreadSafe> > States;
424 Вызывает Files.Add(InManifestFilePath)
425 Записывает в Result значение SourceControlProvider.GetState( Files, States, EStateCacheUsage::ForceUpdate )
426 Записывает в bGetHistoryFromSourceControlSucceeded значение bGetHistoryFromSourceControlSucceeded && (Result == ECommandResult::Succeeded)
427 Объявляет — FSourceControlStatePtr SourceControlState;
428 Если (States.Num() == 1)
430   Записывает в SourceControlState значение States[0]
434 Если (bGetHistoryFromSourceControlSucceeded && SourceControlState.IsValid())
436   Объявляет — int32 HistorySize = SourceControlState->GetHistorySize();
438   Цикл — for (int HistoryItemIndex = HistorySize-1; HistoryItemIndex >=0; --HistoryItemIndex)
440     Вызывает GWarn->StatusUpdate(HistorySize - HistoryItemIndex, HistorySize, FText::Format(LOCTEXT("LoadingOldManifestRevisionNumber", "Loading Translation History from Manifest Revision {0} of {1} from Revision Control..."), FText::AsNumber(HistorySize - HistoryItemIndex), FText::AsNumber(HistorySize)))
442     Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(HistoryItemIndex);
443     Если (Revision.IsValid())
445       Объявляет — FString ManifestFullPath = FPaths::ConvertRelativePathToFull(InManifestFilePath);
446       Объявляет — FString EngineFullPath = FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir());
448       Объявляет — bool IsEngineManifest = false;
449       Если (ManifestFullPath.StartsWith(EngineFullPath))
451         Записывает в IsEngineManifest значение true
454       Объявляет — FString ProjectName;
455       Объявляет — FString SavedDir;
456       Если (IsEngineManifest)
458         Записывает в ProjectName значение TEXT("Engine")
459         Записывает в SavedDir значение FPaths::EngineSavedDir()
461       Иначе
463         Записывает в ProjectName значение FApp::GetProjectName()
464         Записывает в SavedDir значение FPaths::ProjectSavedDir()
467       Объявляет — FString TempFileName = SavedDir / TEXT("CachedTranslationHistory") / FString::Printf(TEXT("Manifest-%s-%s-Rev-%d"), *ProjectName, *FPaths::GetBaseFilename(InManifestFilePath), Revision->GetRevisionNumber());
469       Если (!FPaths::FileExists(TempFileName))
471         Вызывает Revision->Get(TempFileName)
474       Объявляет — TSharedPtr< FInternationalizationManifest > OldManifestPtr = ReadManifest( TempFileName );
475       Если (OldManifestPtr.IsValid())
477         Объявляет — TSharedRef< FInternationalizationManifest > OldManifest = OldManifestPtr.ToSharedRef();
479         Перебор — for (UTranslationUnit* TranslationUnit : TranslationUnits)
481           Если (TranslationUnit != nullptr && TranslationUnit->Contexts.Num() > 0)
483             Перебор — for (FTranslationContextInfo& ContextInfo : TranslationUnit->Contexts)
485               Объявляет — FString PreviousSourceText;
488               Если (ContextInfo.Changes.Num() > 0)
490                 Записывает в PreviousSourceText значение ContextInfo.Changes[0].Source
493               Объявляет — TSharedPtr< FManifestEntry > OldManifestEntryPtr = OldManifest->FindEntryByKey(TranslationUnit->Namespace, ContextInfo.Key);
494               Если (!OldManifestEntryPtr.IsValid())
497                 Переходит к следующей итерации — continue;
501               Если (ContextInfo.Changes.Num() == 0 || !OldManifestEntryPtr->Source.Text.Equals(PreviousSourceText))
503                 Объявляет — TSharedPtr< FArchiveEntry > OldArchiveEntry = ArchivePtr->FindEntryByKey(OldManifestEntryPtr->Namespace, ContextInfo.Key, nullptr);
504                 Если (OldArchiveEntry.IsValid())
506                   Объявляет — FTranslationChange Change;
507                   Записывает в Change.Source значение OldManifestEntryPtr->Source.Text
508                   Записывает в Change.Translation значение OldArchiveEntry->Translation.Text
509                   Записывает в Change.DateAndTime значение Revision->GetDate()
510                   Записывает в Change.Version значение FString::FromInt(Revision->GetRevisionNumber())
511                   Вызывает ContextInfo.Changes.Insert(Change, 0)
518       Иначе
520         Объявляет — FFormatNamedArguments Arguments;
521         Вызывает Arguments.Add(TEXT("ManifestFilePath"), FText::FromString(InManifestFilePath))
522         Вызывает Arguments.Add( TEXT("ManifestRevisionNumber"), FText::AsNumber(Revision->GetRevisionNumber()) )
523         Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
524         Вызывает TranslationEditorMessageLog.Warning(FText::Format(LOCTEXT("PreviousManifestCorrupt", "Previous revision {ManifestRevisionNumber} of {ManifestFilePath} failed to load correctly. Ignoring."), Arguments))
530 Иначе
532   Объявляет — FFormatNamedArguments Arguments;
533   Вызывает Arguments.Add(TEXT("ManifestFilePath"), FText::FromString(InManifestFilePath))
534   Объявляет — FMessageLog TranslationEditorMessageLog("SourceControl");
535   Вызывает TranslationEditorMessageLog.Warning(FText::Format(LOCTEXT("SourceControlStateQueryFailed", "Failed to query revision control state of file {ManifestFilePath}."), Arguments))
536   Вызывает TranslationEditorMessageLog.Notify(LOCTEXT("RetrieveTranslationHistoryFailed", "Unable to Retrieve Translation History from Revision Control!"))
541 Цикл — for (int32 CurrentTranslationUnitIndex = 0; CurrentTranslationUnitIndex < TranslationUnits.Num(); ++CurrentTranslationUnitIndex)
543   Объявляет — UTranslationUnit* TranslationUnit = TranslationUnits[CurrentTranslationUnitIndex];
544   Если (TranslationUnit != nullptr)
546     Если (TranslationUnit->Translation.IsEmpty())
548       Объявляет — bool bHasTranslationHistory = false;
549       Объявляет — int32 MostRecentNonNullTranslationIndex = -1;
550       Объявляет — int32 ContextForRecentTranslation = -1;
553       Цикл — for (int32 ContextIndex = 0; ContextIndex < TranslationUnit->Contexts.Num(); ++ContextIndex)
555         Цикл — for (int32 ChangeIndex = 0; ChangeIndex < TranslationUnit->Contexts[ContextIndex].Changes.Num(); ++ChangeIndex)
557           Если (!(TranslationUnit->Contexts[ContextIndex].Changes[ChangeIndex].Translation.IsEmpty()))
559             Записывает в bHasTranslationHistory значение true
560             Записывает в MostRecentNonNullTranslationIndex значение ChangeIndex
561             Записывает в ContextForRecentTranslation значение ContextIndex
562             Выходит из ближайшего цикла или switch — break;
566         Если (bHasTranslationHistory)
568           Выходит из ближайшего цикла или switch — break;
573       Если (bHasTranslationHistory)
576         Записывает в TranslationUnit->Translation значение TranslationUnit->Contexts[ContextForRecentTranslation].Changes[MostRecentNonNullTranslationIndex].Translation
577         Записывает в TranslationUnit->HasBeenReviewed значение false
580         Если (Untranslated.Contains(TranslationUnit))
582           Вызывает Untranslated.Remove(TranslationUnit)
584         Если (!Review.Contains(TranslationUnit))
586           Вызывает Review.Add(TranslationUnit)
594 Вызывает GWarn->EndSlowTask()
```

<a id="sym-989877"></a>

## FTranslationDataManager::HandlePropertyChanged

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 597 · function

```
void FTranslationDataManager::HandlePropertyChanged(FName PropertyName)
```

Передаёт управление WriteTranslationData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 597–601

```
600 Вызывает WriteTranslationData()
```

<a id="sym-989878"></a>

## FTranslationDataManager::PreviewAllTranslationsInEditor

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 603 · function

```
void FTranslationDataManager::PreviewAllTranslationsInEditor(ULocalizationTarget * LocalizationTarget)
```

AST · строки 603–627

```
605 Объявляет — FString ManifestFullPath = FPaths::ConvertRelativePathToFull(OpenedManifestFilePath);
606 Объявляет — FString EngineFullPath = FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir());
608 Объявляет — bool IsEngineManifest = false;
609 Если (ManifestFullPath.StartsWith(EngineFullPath))
611   Записывает в IsEngineManifest значение true
614 Если (LocalizationTarget != nullptr)
616   Объявляет — const FString ConfigFilePath = LocalizationConfigurationScript::GetRegenerateResourcesConfigPath(LocalizationTarget);
617   Вызывает LocalizationConfigurationScript::GenerateRegenerateResourcesConfigFile(LocalizationTarget).Write(ConfigFilePath)
618   Вызывает FTextLocalizationResourceGenerator::GenerateLocResAndUpdateLiveEntriesFromConfig(ConfigFilePath, EGenerateLocResFlags::None)
620 Иначе
622   Объявляет — FText ErrorNotify = LOCTEXT("PreviewAllTranslationsInEditorFail", "Failed to preview translations in Editor!");
623   Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
624   Вызывает TranslationEditorMessageLog.Error(ErrorNotify)
625   Вызывает TranslationEditorMessageLog.Notify(ErrorNotify)
```

<a id="sym-989879"></a>

## FTranslationDataManager::PopulateSearchResultsUsingFilter

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 629 · function

```
void FTranslationDataManager::PopulateSearchResultsUsingFilter(const FString & SearchFilter)
```

AST с фрагментами · строки 629–662

```
631 Вызывает SearchResults.Empty()
633 Перебор — for (UTranslationUnit* TranslationUnit : AllTranslations)
635   Если (TranslationUnit != nullptr)
637     Объявляет — bool bAdded = false;
638     Если (TranslationUnit->Source.Contains(SearchFilter) || TranslationUnit->Translation.Contains(SearchFilter) || TranslationUnit->Namespace.Contains(SearchFilter))
642       Вызывает SearchResults.Add(TranslationUnit)
643       Записывает в bAdded значение true
646     Перебор — for (FTranslationContextInfo CurrentContext : TranslationUnit->Contexts)
648       Если (!bAdded && (CurrentContext.Context.Contains(SearchFilter) || CurrentContext.Key.Contains(SearchFilter) #if WITH_EDITORONLY_DATA || CurrentContext.DevNotes.Contains(SearchFilter) #endif ))
656         Вызывает SearchResults.Add(TranslationUnit)
657         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-989880"></a>

## FTranslationDataManager::LoadFromArchive

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 664 · function

```
void FTranslationDataManager::LoadFromArchive(TArray<UTranslationUnit * > & InTranslationUnits,bool bTrackChanges,bool bReloadFromFile)
```

AST · строки 664–795

```
666 Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadingArchiveEntries", "Loading Entries from Translation Archive..."), true)
668 Если (bReloadFromFile)
670   Записывает в ArchivePtr значение ReadArchive(OpenedArchiveFilePath)
671   Записывает в NativeArchivePtr значение NativeArchiveFilePath != OpenedArchiveFilePath ? ReadArchive(NativeArchiveFilePath) : ArchivePtr
674 Если (ArchivePtr.IsValid())
676   Объявляет — const TSharedRef< FInternationalizationArchive > Archive = ArchivePtr.ToSharedRef();
679   Объявляет — TArray<UTranslationUnit*> TranslationUnits;
680   Вызывает TranslationUnits.Append(InTranslationUnits)
682   Вызывает AllTranslations.Empty()
683   Вызывает Untranslated.Empty()
684   Вызывает Review.Empty()
685   Вызывает Complete.Empty()
686   Вызывает ChangedOnImport.Empty()
688   Цикл — for (int32 CurrentTranslationUnitIndex = 0; CurrentTranslationUnitIndex < TranslationUnits.Num(); ++CurrentTranslationUnitIndex)
690     Объявляет — UTranslationUnit* TranslationUnit = TranslationUnits[CurrentTranslationUnitIndex];
691     Если (TranslationUnit != nullptr)
693       Если (!TranslationUnit->IsRooted())
695         Вызывает TranslationUnit->AddToRoot()
697       Вызывает AllTranslations.Add(TranslationUnit)
699       Вызывает GWarn->StatusUpdate(CurrentTranslationUnitIndex, TranslationUnits.Num(), FText::Format(LOCTEXT("LoadingCurrentArchiveEntries", "Loading Entry {0} of {1} from Translation Archive..."), FText::AsNumber(CurrentTranslationUnitIndex), FText::AsNumber(TranslationUnits.Num())))
701       Объявляет — TSharedPtr<FArchiveEntry> ArchiveEntry = Archive->FindEntryByKey(TranslationUnit->Namespace, TranslationUnit->Key, TranslationUnit->KeyMetaDataObject);
702       Если (ArchiveEntry.IsValid())
704         Объявляет — const FString PreviousTranslation = TranslationUnit->Translation;
705         Вызывает TranslationUnit->Translation.Reset()
707         Если (ArchiveEntry->Translation.Text.IsEmpty())
710           Объявляет — bool bHasTranslationHistory = false;
711           Объявляет — int32 MostRecentNonNullTranslationIndex = -1;
712           Объявляет — int32 ContextForRecentTranslation = -1;
714           Цикл — for (int32 ContextIndex = 0; ContextIndex < TranslationUnit->Contexts.Num(); ++ContextIndex)
716             Цикл — for (int32 ChangeIndex = 0; ChangeIndex < TranslationUnit->Contexts[ContextIndex].Changes.Num(); ++ChangeIndex)
718               Если (!(TranslationUnit->Contexts[ContextIndex].Changes[ChangeIndex].Translation.IsEmpty()))
720                 Записывает в bHasTranslationHistory значение true
721                 Записывает в MostRecentNonNullTranslationIndex значение ChangeIndex
722                 Записывает в ContextForRecentTranslation значение ContextIndex
723                 Выходит из ближайшего цикла или switch — break;
727             Если (bHasTranslationHistory)
729               Выходит из ближайшего цикла или switch — break;
734           Если (bHasTranslationHistory)
737             Записывает в TranslationUnit->Translation значение TranslationUnit->Contexts[ContextForRecentTranslation].Changes[MostRecentNonNullTranslationIndex].Translation
738             Вызывает Review.Add(TranslationUnit)
740           Иначе
742             Вызывает Untranslated.Add(TranslationUnit)
745         Иначе
745           Если (!ArchiveEntry->Source.Text.Equals(TranslationUnit->Source, ESearchCase::CaseSensitive))
748             Записывает в TranslationUnit->Translation значение ArchiveEntry->Translation.Text
749             Вызывает Review.Add(TranslationUnit)
751           Иначе
753             Записывает в TranslationUnit->Translation значение ArchiveEntry->Translation.Text
754             Записывает в TranslationUnit->HasBeenReviewed значение true
755             Вызывает Complete.Add(TranslationUnit)
759         Если (bTrackChanges)
761           Если (PreviousTranslation != TranslationUnit->Translation)
763             Объявляет — FString PreviousTranslationTrimmed = PreviousTranslation;
764             Вызывает PreviousTranslationTrimmed.TrimStartAndEndInline()
765             Объявляет — FString CurrentTranslationTrimmed = TranslationUnit->Translation;
766             Вызывает CurrentTranslationTrimmed.TrimStartAndEndInline()
768             Если (PreviousTranslationTrimmed.Equals(CurrentTranslationTrimmed))
770               Записывает в TranslationUnit->Translation значение PreviousTranslation
772             Иначе
774               Вызывает ChangedOnImport.Add(TranslationUnit)
775               Записывает в TranslationUnit->TranslationBeforeImport значение PreviousTranslation
784 Иначе
786   Объявляет — FFormatNamedArguments Arguments;
787   Вызывает Arguments.Add(TEXT("ArchiveFilePath"), FText::FromString(OpenedArchiveFilePath))
788   Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
789   Вызывает TranslationEditorMessageLog.Error(FText::Format(LOCTEXT("FailedToLoadCurrentArchive", "Failed to load most current translation archive ({ArchiveFilePath}), unable to load translations."), Arguments))
790   Вызывает TranslationEditorMessageLog.Notify(LOCTEXT("TranslationLoadError", "Error Loading Translations!"))
791   Вызывает TranslationEditorMessageLog.Open(EMessageSeverity::Error)
794 Вызывает GWarn->EndSlowTask()
```

<a id="sym-989881"></a>

## FTranslationDataManager::RemoveTranslationUnitArrayfromRoot

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 797 · function

```
void FTranslationDataManager::RemoveTranslationUnitArrayfromRoot(TArray<UTranslationUnit * > & TranslationUnits)
```

AST · строки 797–803

```
799 Перебор — for (UTranslationUnit* TranslationUnit : TranslationUnits)
801   Вызывает TranslationUnit->RemoveFromRoot()
```

<a id="sym-989882"></a>

## FTranslationDataManager::UnloadHistoryInformation

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 805 · function

```
void FTranslationDataManager::UnloadHistoryInformation()
```

AST · строки 805–837

```
807 Объявляет — TArray<UTranslationUnit*>& TranslationUnits = AllTranslations;
809 Цикл — for (int32 CurrentTranslationUnitIndex = 0; CurrentTranslationUnitIndex < TranslationUnits.Num(); ++CurrentTranslationUnitIndex)
811   Объявляет — UTranslationUnit* TranslationUnit = TranslationUnits[CurrentTranslationUnitIndex];
812   Если (TranslationUnit != nullptr)
815     Если (!TranslationUnit->HasBeenReviewed)
817       Если (!Untranslated.Contains(TranslationUnit))
819         Вызывает Untranslated.Add(TranslationUnit)
821       Если (Review.Contains(TranslationUnit))
823         Вызывает Review.Remove(TranslationUnit)
827       Вызывает TranslationUnit->Translation.Empty()
830       Перебор — for (FTranslationContextInfo Context : TranslationUnit->Contexts)
832         Вызывает Context.Changes.Empty()
```

<a id="sym-989883"></a>

## FTranslationDataManager::SaveSelectedTranslations

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 839 · function

```
bool FTranslationDataManager::SaveSelectedTranslations(TArray<UTranslationUnit * > TranslationUnitsToSave,bool bSaveChangesToTranslationService)
```

AST · строки 839–988

```
841 Объявляет — bool bSucceeded = true;
843 Объявляет — TMap<FString, TSharedPtr<TArray<UTranslationUnit*>>> TextsToSavePerProject;
846 Перебор — for (UTranslationUnit* TextToSave : TranslationUnitsToSave)
848   Объявляет — FString LocresFilePath = TextToSave->LocresPath;
849   Если (!LocresFilePath.IsEmpty())
851     Если (!TextsToSavePerProject.Contains(LocresFilePath))
853       Вызывает TextsToSavePerProject.Add(LocresFilePath, MakeShareable(new TArray<UTranslationUnit*>()))
856     Объявляет — TSharedPtr<TArray<UTranslationUnit*>> ProjectArray = TextsToSavePerProject.FindRef(LocresFilePath);
857     Вызывает ProjectArray->Add(TextToSave)
861 Цикл — for (auto TextIt = TextsToSavePerProject.CreateIterator(); TextIt; ++TextIt)
863   Объявляет — auto Item = *TextIt;
864   Объявляет — FString CurrentLocResPath = Item.Key;
865   Объявляет — FString ManifestAndArchiveName = FPaths::GetBaseFilename(CurrentLocResPath);
867   Объявляет — FString ArchiveFilePath = FPaths::GetPath(CurrentLocResPath);
868   Объявляет — FString CultureName = FPaths::GetBaseFilename(ArchiveFilePath);
869   Объявляет — FString ManifestPath = FPaths::GetPath(ArchiveFilePath);
870   Объявляет — FString ArchiveFullPath = ArchiveFilePath / ManifestAndArchiveName + ".archive";
871   Объявляет — FString ManifestFullPath = ManifestPath / ManifestAndArchiveName + ".manifest";
872   Объявляет — FString EngineFullPath = FPaths::ConvertRelativePathToFull(FPaths::EngineContentDir());
873   Объявляет — bool IsEngineManifest = false;
874   Если (ManifestFullPath.StartsWith(EngineFullPath))
876     Записывает в IsEngineManifest значение true
879   Объявляет — ULocalizationTarget* LocalizationTarget = ILocalizationModule::Get().GetLocalizationTargetByName(ManifestAndArchiveName, IsEngineManifest);
881   Если (LocalizationTarget && FPaths::FileExists(ManifestFullPath) && FPaths::FileExists(ArchiveFullPath))
883     Объявляет — FString NativeCultureName;
884     Если (LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
886       Записывает в NativeCultureName значение LocalizationTarget->Settings.SupportedCulturesStatistics[LocalizationTarget->Settings.NativeCultureIndex].CultureName
888     Объявляет — FString NativeArchiveFullPath = ManifestPath / NativeCultureName / ManifestAndArchiveName + ".archive";
890     Объявляет — TSharedRef<FTranslationDataManager> DataManager = MakeShareable(new FTranslationDataManager(ManifestFullPath, NativeArchiveFullPath, ArchiveFullPath));
892     Если (DataManager->GetLoadedSuccessfully())
894       Объявляет — FPortableObjectFormatDOM PortableObjectDom;
895       Вызывает PortableObjectDom.SetProjectName(ManifestAndArchiveName)
896       Вызывает PortableObjectDom.SetLanguage(CultureName)
897       Вызывает PortableObjectDom.CreateNewHeader(GetDefault<UGeneralProjectSettings>()->CopyrightNotice)
898       Вызывает PortableObjectPipeline::UpdatePOFileHeaderForSettings(PortableObjectDom, LocalizationTarget->Settings.ExportSettings.CollapseMode, LocalizationTarget->Settings.ExportSettings.POFormat)
900       Объявляет — TArray<UTranslationUnit*>& TranslationsArray = DataManager->GetAllTranslationsArray();
901       Объявляет — TSharedPtr<TArray<UTranslationUnit*>> EditedItems = Item.Value;
904       Цикл — for (auto EditedItemIt = EditedItems->CreateIterator(); EditedItemIt; ++EditedItemIt)
906         Объявляет — UTranslationUnit* EditedItem = *EditedItemIt;
909         Перебор — for (UTranslationUnit* Translation : TranslationsArray)
911           Объявляет — bool bFoundMatchingTranslation = false;
914           Если (Translation->Namespace.Equals(EditedItem->Namespace))
917             Перебор — for (const FTranslationContextInfo& ContextInfo : Translation->Contexts)
919               Если (ContextInfo.Key.Equals(EditedItem->Key))
921                 Записывает в bFoundMatchingTranslation значение true
924                 Записывает в Translation->Translation значение EditedItem->Translation
928                 Объявляет — TSharedRef<FPortableObjectEntry> PoEntry = MakeShareable(new FPortableObjectEntry());
929                 Вызывает PortableObjectPipeline::PopulateBasicPOFileEntry(*PoEntry, Translation->Namespace, ContextInfo.Key, nullptr, Translation->Source, Translation->Translation, LocalizationTarget->Settings.ExportSettings.CollapseMode, LocalizationTarget->Settings.ExportSettings.POFormat)
932                 Вызывает PoEntry->AddReference(ContextInfo.Context)
934                 Вызывает PoEntry->AddExtractedComment(PortableObjectPipeline::GetConditionedKeyForExtractedComment(ContextInfo.Key))
935                 Вызывает PoEntry->AddExtractedComment(PortableObjectPipeline::GetConditionedReferenceForExtractedComment(ContextInfo.Context))
936                 Ветка препроцессора — #if WITH_EDITORONLY_DATA
937                   Вызывает PoEntry->AddExtractedComment(PortableObjectPipeline::GetConditionedDevNotesForExtractedComment(ContextInfo.DevNotes))
939                 Вызывает PortableObjectDom.AddEntry(PoEntry)
941                 Выходит из ближайшего цикла или switch — break;
945             Если (bFoundMatchingTranslation)
947               Выходит из ближайшего цикла или switch — break;
953       Если (bSaveChangesToTranslationService)
955         Объявляет — FString UploadFilePath = FPaths::ProjectSavedDir() / "Temp" / CultureName / ManifestAndArchiveName + ".po";
956         Вызывает FFileHelper::SaveStringToFile(PortableObjectDom.ToString(), *UploadFilePath)
958         Объявляет — FGuid LocalizationTargetGuid = LocalizationTarget->Settings.Guid;
960         Объявляет — ILocalizationServiceProvider& Provider = ILocalizationServiceModule::Get().GetProvider();
961         Объявляет — TSharedRef<FUploadLocalizationTargetFile, ESPMode::ThreadSafe> UploadTargetFileOp = ILocalizationServiceOperation::Create<FUploadLocalizationTargetFile>();
962         Вызывает UploadTargetFileOp->SetInTargetGuid(LocalizationTargetGuid)
963         Вызывает UploadTargetFileOp->SetInLocale(CultureName)
964         Вызывает FPaths::MakePathRelativeTo(UploadFilePath, *FPaths::ProjectDir())
965         Вызывает UploadTargetFileOp->SetInRelativeInputFilePathAndName(UploadFilePath)
966         Вызывает UploadTargetFileOp->SetPreserveAllText(true)
968         Вызывает Provider.Execute(UploadTargetFileOp, TArray<FLocalizationServiceTranslationIdentifier>(), ELocalizationServiceOperationConcurrency::Asynchronous, FLocalizationServiceOperationComplete::CreateStatic(&FTranslationDataManager::SaveSelectedTranslationsToTranslationServiceCallback))
972     Иначе
974       Записывает в bSucceeded значение false
978     Записывает в bSucceeded значение bSucceeded && DataManager->WriteTranslationData()
979     Вызывает DataManager->PreviewAllTranslationsInEditor(LocalizationTarget)
981   Иначе
983     Записывает в bSucceeded значение false
987 Возвращает bSucceeded
```

<a id="sym-989884"></a>

## FTranslationDataManager::SaveSelectedTranslationsToTranslationServiceCallback

Source/Developer/TranslationEditor/Private/TranslationDataManager.cpp, строка 990 · function

```
void FTranslationDataManager::SaveSelectedTranslationsToTranslationServiceCallback(const FLocalizationServiceOperationRef & Operation,ELocalizationServiceOperationCommandResult::Type Result)
```

AST · строки 990–1041

```
992 Объявляет — TSharedPtr<FUploadLocalizationTargetFile, ESPMode::ThreadSafe> UploadLocalizationTargetOp = StaticCastSharedRef<FUploadLocalizationTargetFile>(Operation);
993 Объявляет — bool bError = !(Result == ELocalizationServiceOperationCommandResult::Succeeded);
994 Объявляет — FText ErrorText = FText::GetEmpty();
995 Объявляет — FGuid InTargetGuid;
996 Объявляет — FString InLocale;
997 Объявляет — FString InRelativeOutputFilePathAndName;
998 Объявляет — FString TargetName = "";
999 Объявляет — FString TargetPath = "";
1000 Объявляет — FString CultureName = "";
1001 Если (UploadLocalizationTargetOp.IsValid())
1003   Записывает в ErrorText значение UploadLocalizationTargetOp->GetOutErrorText()
1004   Записывает в InTargetGuid значение UploadLocalizationTargetOp->GetInTargetGuid()
1005   Записывает в InLocale значение UploadLocalizationTargetOp->GetInLocale()
1006   Записывает в InRelativeOutputFilePathAndName значение UploadLocalizationTargetOp->GetInRelativeInputFilePathAndName()
1007   Записывает в TargetName значение FPaths::GetBaseFilename(InRelativeOutputFilePathAndName)
1008   Записывает в TargetPath значение FPaths::GetPath(InRelativeOutputFilePathAndName)
1009   Записывает в CultureName значение FPaths::GetBaseFilename(TargetPath)
1013 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1014 Объявляет — FCulturePtr CulturePtr = I18N.GetCulture(CultureName);
1015 Объявляет — FString CultureDisplayName = CultureName;
1016 Если (CulturePtr.IsValid())
1018   Записывает в CultureName значение CulturePtr->GetDisplayName()
1021 Если (!bError && ErrorText.IsEmpty())
1023   Объявляет — FText SuccessText = FText::Format(LOCTEXT("SaveSelectedTranslationsToTranslationServiceSuccess", "{0} translations for {1} target uploaded for processing to Translation Service."), FText::FromString(CultureDisplayName), FText::FromString(TargetName));
1024   Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
1025   Вызывает TranslationEditorMessageLog.Info(SuccessText)
1026   Вызывает TranslationEditorMessageLog.Notify(SuccessText, EMessageSeverity::Info, true)
1028 Иначе
1030   Если (ErrorText.IsEmpty())
1032     Записывает в ErrorText значение LOCTEXT("SaveToLocalizationServiceUnspecifiedError", "An unspecified error occured when trying to save to the Localization Service.")
1035   Объявляет — FText ErrorNotify = FText::Format(LOCTEXT("SaveSelectedTranslationsToTranslationServiceFail", "{0} translations for {1} target failed to save to Translation Service!"), FText::FromString(CultureDisplayName), FText::FromString(TargetName));
1036   Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
1037   Вызывает TranslationEditorMessageLog.Error(ErrorNotify)
1038   Вызывает TranslationEditorMessageLog.Error(ErrorText)
1039   Вызывает TranslationEditorMessageLog.Notify(ErrorNotify)
```

<a id="sym-989885"></a>

## FTranslationDataManager::FTranslationDataManager

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 20 · prototype

```
FTranslationDataManager::FTranslationDataManager(const FString & InManifestFilePath,const FString & InNativeArchiveFilePath,const FString & InArchiveFilePath)
```

[Разбор связанной реализации](symbols-0990.md#sym-989866)

<a id="sym-989886"></a>

## FTranslationDataManager::FTranslationDataManager

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 21 · prototype

```
FTranslationDataManager::FTranslationDataManager(ULocalizationTarget * const LocalizationTarget,const FString & CulturetoEdit)
```

[Разбор связанной реализации](symbols-0990.md#sym-989867)

<a id="sym-989887"></a>

## FTranslationDataManager::~FTranslationDataManager

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 23 · prototype

```
FTranslationDataManager::~FTranslationDataManager()
```

[Разбор связанной реализации](symbols-0990.md#sym-989869)

<a id="sym-989888"></a>

## FTranslationDataManager::GetAllTranslationsArray

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 25 · function

```
TArray<UTranslationUnit * > & FTranslationDataManager::GetAllTranslationsArray()
```

Границы Ctags · строки 25–28

```
27 Возвращает AllTranslations
```

<a id="sym-989889"></a>

## FTranslationDataManager::GetUntranslatedArray

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 30 · function

```
TArray<UTranslationUnit * > & FTranslationDataManager::GetUntranslatedArray()
```

Границы Ctags · строки 30–33

```
32 Возвращает Untranslated
```

<a id="sym-989890"></a>

## FTranslationDataManager::GetReviewArray

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 35 · function

```
TArray<UTranslationUnit * > & FTranslationDataManager::GetReviewArray()
```

Границы Ctags · строки 35–38

```
37 Возвращает Review
```

<a id="sym-989891"></a>

## FTranslationDataManager::GetCompleteArray

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 40 · function

```
TArray<UTranslationUnit * > & FTranslationDataManager::GetCompleteArray()
```

Границы Ctags · строки 40–43

```
42 Возвращает Complete
```

<a id="sym-989892"></a>

## FTranslationDataManager::GetSearchResultsArray

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 45 · function

```
TArray<UTranslationUnit * > & FTranslationDataManager::GetSearchResultsArray()
```

Границы Ctags · строки 45–48

```
47 Возвращает SearchResults
```

<a id="sym-989893"></a>

## FTranslationDataManager::GetChangedOnImportArray

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 50 · function

```
TArray<UTranslationUnit * > & FTranslationDataManager::GetChangedOnImportArray()
```

Границы Ctags · строки 50–53

```
52 Возвращает ChangedOnImport
```

<a id="sym-989894"></a>

## FTranslationDataManager::WriteTranslationData

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 59 · prototype

```
bool FTranslationDataManager::WriteTranslationData(bool bForceWrite=false)
```

[Разбор связанной реализации](symbols-0990.md#sym-989872)

Комментарий исходника

```
Write the translation data in memory out to .archive file (check out the .archive file first if necessary) 
@param bForceWrite Whether or not to force a write even if the data hasn't changed
@param return Whether or not the write succeeded (true is succeeded)
```

<a id="sym-989895"></a>

## FTranslationDataManager::HandlePropertyChanged

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 62 · prototype

```
void FTranslationDataManager::HandlePropertyChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-0990.md#sym-989877)

Комментарий исходника

```
Delegate called when a TranslationDataObject property is changed
```

<a id="sym-989896"></a>

## FTranslationDataManager::PreviewAllTranslationsInEditor

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 65 · prototype

```
void FTranslationDataManager::PreviewAllTranslationsInEditor(ULocalizationTarget * LocalizationTarget)
```

[Разбор связанной реализации](symbols-0990.md#sym-989878)

Комментарий исходника

```
Regenerate and reload archives to reflect modifications in the UI
```

<a id="sym-989897"></a>

## FTranslationDataManager::PopulateSearchResultsUsingFilter

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 68 · prototype

```
void FTranslationDataManager::PopulateSearchResultsUsingFilter(const FString & SearchFilter)
```

[Разбор связанной реализации](symbols-0990.md#sym-989879)

Комментарий исходника

```
Put items in the Search Array if they match this filter
```

<a id="sym-989898"></a>

## FTranslationDataManager::LoadFromArchive

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 71 · prototype

```
void FTranslationDataManager::LoadFromArchive(TArray<UTranslationUnit * > & InTranslationUnits,bool bTrackChanges=false,bool bReloadFromFile=false)
```

[Разбор связанной реализации](symbols-0990.md#sym-989880)

Комментарий исходника

```
Load (or reload) Translations from Archive file
```

<a id="sym-989899"></a>

## FTranslationDataManager::GetHistoryForTranslationUnits

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 74 · prototype

```
void FTranslationDataManager::GetHistoryForTranslationUnits()
```

[Разбор связанной реализации](symbols-0990.md#sym-989876)

Комментарий исходника

```
Get the history data for all translation units
```

<a id="sym-989900"></a>

## FTranslationDataManager::UnloadHistoryInformation

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 77 · prototype

```
void FTranslationDataManager::UnloadHistoryInformation()
```

[Разбор связанной реализации](symbols-0990.md#sym-989882)

Комментарий исходника

```
Unload History information (in the case we reload it)
```

<a id="sym-989901"></a>

## FTranslationDataManager::SaveSelectedTranslations

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 80 · prototype

```
bool FTranslationDataManager::SaveSelectedTranslations(TArray<UTranslationUnit * > TranslationUnitsToSave,bool bSaveChangesToTranslationService=false)
```

[Разбор связанной реализации](symbols-0990.md#sym-989883)

Комментарий исходника

```
Save the specified translations
```

<a id="sym-989902"></a>

## FTranslationDataManager::SaveSelectedTranslationsToTranslationServiceCallback

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 83 · prototype

```
void FTranslationDataManager::SaveSelectedTranslationsToTranslationServiceCallback(const FLocalizationServiceOperationRef & Operation,ELocalizationServiceOperationCommandResult::Type Result)
```

[Разбор связанной реализации](symbols-0990.md#sym-989884)

Комментарий исходника

```
Save the specified translations
```

<a id="sym-989903"></a>

## FTranslationDataManager::GetLoadedSuccessfully

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 86 · function

```
bool FTranslationDataManager::GetLoadedSuccessfully()
```

AST · строки 86–89

```
88 Возвращает bLoadedSuccessfully
```

<a id="sym-989904"></a>

## FTranslationDataManager::Initialize

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 92 · prototype

```
void FTranslationDataManager::Initialize()
```

[Разбор связанной реализации](symbols-0990.md#sym-989868)

<a id="sym-989905"></a>

## FTranslationDataManager::ReadManifest

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 95 · prototype

```
TSharedPtr<FInternationalizationManifest> FTranslationDataManager::ReadManifest(const FString & ManifestFilePath)
```

[Разбор связанной реализации](symbols-0990.md#sym-989870)

Комментарий исходника

```
Take a path and a manifest name and return a manifest data structure
```

<a id="sym-989906"></a>

## FTranslationDataManager::ReadArchive

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 97 · prototype

```
TSharedPtr<FInternationalizationArchive> FTranslationDataManager::ReadArchive(const FString & ArchiveFilePath)
```

[Разбор связанной реализации](symbols-0990.md#sym-989871)

Комментарий исходника

```
Retrieve an archive data structure from ArchiveFilePath
```

<a id="sym-989907"></a>

## FTranslationDataManager::WriteJSONToTextFile

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 100 · prototype

```
bool FTranslationDataManager::WriteJSONToTextFile(const FString & Output,const FString & Filename)
```

[Разбор связанной реализации](symbols-0990.md#sym-989874)

Комментарий исходника

```
Write JSON string to text file
```

<a id="sym-989908"></a>

## FTranslationDataManager::RemoveTranslationUnitArrayfromRoot

Source/Developer/TranslationEditor/Private/TranslationDataManager.h, строка 103 · prototype

```
void FTranslationDataManager::RemoveTranslationUnitArrayfromRoot(TArray<UTranslationUnit * > & TranslationUnits)
```

[Разбор связанной реализации](symbols-0990.md#sym-989881)

Комментарий исходника

```
Removes each UTranslationUnit in the passed array from the root set, allowing it to be garbage collected
```

<a id="sym-989909"></a>

## TranslationEditorUtils::GetFontFilename

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 33 · function

```
FString TranslationEditorUtils::GetFontFilename(const FSlateFontInfo & InFontInfo)
```

AST · строки 33–39

```
35 Объявляет — const FCompositeFont* const ResolvedCompositeFont = InFontInfo.GetCompositeFont();
36 Возвращает (ResolvedCompositeFont && ResolvedCompositeFont->DefaultTypeface.Fonts.Num() > 0) ? ResolvedCompositeFont->DefaultTypeface.Fonts[0].Font.GetFontFilename() : FString()
```

<a id="sym-989910"></a>

## FTranslationEditor::Initialize

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 52 · function

```
void FTranslationEditor::Initialize()
```

AST · строки 52–59

```
55 Вызывает SourceColumn->SetOnChangeFontButtonClicked(FOnClicked::CreateSP(this, &FTranslationEditor::ChangeSourceFont_FReply))
56 Вызывает SourceColumn->SetOnFontSizeValueCommitted(FOnInt32ValueCommitted::CreateSP(this, &FTranslationEditor::OnSourceFontSizeCommitt))
57 Вызывает TranslationColumn->SetOnChangeFontButtonClicked(FOnClicked::CreateSP(this, &FTranslationEditor::ChangeTranslationTargetFont_FReply))
58 Вызывает TranslationColumn->SetOnFontSizeValueCommitted(FOnInt32ValueCommitted::CreateSP(this, &FTranslationEditor::OnTranslationTargetFontSizeCommitt))
```

<a id="sym-989911"></a>

## FTranslationEditor::RegisterTabSpawners

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 61 · function

```
void FTranslationEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 61–99

```
63 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_TranslationEditor", "Translation Editor"))
64 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
66 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
68 Вызывает InTabManager->RegisterTabSpawner( UntranslatedTabId, FOnSpawnTab::CreateSP(this, &FTranslationEditor::SpawnTab_Untranslated) ) .SetDisplayName( LOCTEXT("UntranslatedTab", "Untranslated") ) .SetGroup( WorkspaceMenuCategoryRef )
72 Вызывает InTabManager->RegisterTabSpawner( ReviewTabId, FOnSpawnTab::CreateSP(this, &FTranslationEditor::SpawnTab_Review) ) .SetDisplayName( LOCTEXT("ReviewTab", "Needs Review") ) .SetGroup( WorkspaceMenuCategoryRef )
76 Вызывает InTabManager->RegisterTabSpawner( CompletedTabId, FOnSpawnTab::CreateSP(this, &FTranslationEditor::SpawnTab_Completed) ) .SetDisplayName( LOCTEXT("CompletedTab", "Completed") ) .SetGroup( WorkspaceMenuCategoryRef )
80 Вызывает InTabManager->RegisterTabSpawner( PreviewTabId, FOnSpawnTab::CreateSP(this, &FTranslationEditor::SpawnTab_Preview) ) .SetDisplayName( LOCTEXT("PreviewTab", "Preview") ) .SetGroup( WorkspaceMenuCategoryRef )
84 Вызывает InTabManager->RegisterTabSpawner( ContextTabId, FOnSpawnTab::CreateSP(this, &FTranslationEditor::SpawnTab_Context) ) .SetDisplayName( LOCTEXT("ContextTab", "Context") ) .SetGroup( WorkspaceMenuCategoryRef )
88 Вызывает InTabManager->RegisterTabSpawner( HistoryTabId, FOnSpawnTab::CreateSP(this, &FTranslationEditor::SpawnTab_History) ) .SetDisplayName( LOCTEXT("HistoryTab", "History") ) .SetGroup( WorkspaceMenuCategoryRef )
92 Вызывает InTabManager->RegisterTabSpawner( SearchTabId, FOnSpawnTab::CreateSP(this, &FTranslationEditor::SpawnTab_Search) ) .SetDisplayName(LOCTEXT("SearchTab", "Search")) .SetGroup( WorkspaceMenuCategoryRef )
96 Вызывает InTabManager->RegisterTabSpawner( ChangedOnImportTabId, FOnSpawnTab::CreateSP(this, &FTranslationEditor::SpawnTab_ChangedOnImport) ) .SetDisplayName(LOCTEXT("ChangedOnImportTab", "Changed On Import")) .SetGroup( WorkspaceMenuCategoryRef )
```

<a id="sym-989912"></a>

## FTranslationEditor::UnregisterTabSpawners

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 101 · function

```
void FTranslationEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 101–111

```
103 Вызывает InTabManager->UnregisterTabSpawner( UntranslatedTabId )
104 Вызывает InTabManager->UnregisterTabSpawner( ReviewTabId )
105 Вызывает InTabManager->UnregisterTabSpawner( CompletedTabId )
106 Вызывает InTabManager->UnregisterTabSpawner( PreviewTabId )
107 Вызывает InTabManager->UnregisterTabSpawner( ContextTabId )
108 Вызывает InTabManager->UnregisterTabSpawner(HistoryTabId)
109 Вызывает InTabManager->UnregisterTabSpawner(SearchTabId)
110 Вызывает InTabManager->UnregisterTabSpawner(ChangedOnImportTabId)
```

<a id="sym-989913"></a>

## FTranslationEditor::InitTranslationEditor

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 113 · function

```
void FTranslationEditor::InitTranslationEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

AST · строки 113–195

```
115 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_TranslationEditor_Layout_v2" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5) ->SetHideTabWell( false ) ->AddTab( UntranslatedTabId, ETabState::OpenedTab ) ->AddTab( ReviewTabId, ETabState::OpenedTab ) ->AddTab( CompletedTabId, ETabState::OpenedTab ) ->AddTab( SearchTabId, ETabState::ClosedTab ) ->AddTab( ChangedOnImportTabId, ETabState::ClosedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5) ->SetHideTabWell(false) ->AddTab(PreviewTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->SetHideTabWell(false) ->AddTab(ContextTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(false) ->AddTab(HistoryTabId, ETabState::OpenedTab) ) ) );
157 Вызывает MapActions()
159 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
160 Объявляет — const bool bCreateDefaultToolbar = true;
162 Объявляет — UTranslationUnit* EditingObject;
163 Если (DataManager->GetAllTranslationsArray().Num() > 0 && DataManager->GetAllTranslationsArray()[0] != NULL)
165   Записывает в EditingObject значение DataManager->GetAllTranslationsArray()[0]
167 Иначе
169   Записывает в EditingObject значение NewObject<UTranslationUnit>()
171 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FTranslationEditorModule::TranslationEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, EditingObject)
173 Объявляет — FTranslationEditorModule& TranslationEditorModule = FModuleManager::LoadModuleChecked<FTranslationEditorModule>( "TranslationEditor" );
174 Вызывает AddMenuExtender(TranslationEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
175 Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShareable(new FExtender);
176 Вызывает FTranslationEditorMenu::SetupTranslationEditorMenu( MenuExtender, *this )
177 Вызывает AddMenuExtender(MenuExtender)
179 Вызывает AddToolbarExtender(TranslationEditorModule.GetToolbarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
180 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
181 Вызывает FTranslationEditorMenu::SetupTranslationEditorToolbar( ToolbarExtender, *this )
182 Вызывает AddToolbarExtender(ToolbarExtender)
184 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-989914"></a>

## FTranslationEditor::GetToolkitFName

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 197 · function

```
FName FTranslationEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "TranslationEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает FName("TranslationEditor")
```

<a id="sym-989915"></a>

## FTranslationEditor::GetBaseToolkitName

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 202 · function

```
FText FTranslationEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "Translation Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает LOCTEXT( "AppLabel", "Translation Editor" )
```

<a id="sym-989916"></a>

## FTranslationEditor::GetToolkitName

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 207 · function

```
FText FTranslationEditor::GetToolkitName() const
```

AST · строки 207–217

```
209 Объявляет — const UObject* EditingObject = GetEditingObject();
210 Вызывает check (EditingObject != NULL)
212 Объявляет — FFormatNamedArguments Args;
213 Вызывает Args.Add(TEXT("Language"), FText::FromString(FPaths::GetBaseFilename(FPaths::GetPath(ArchiveFilePath))))
214 Вызывает Args.Add(TEXT("ProjectName"), FText::FromString(FPaths::GetBaseFilename(ManifestFilePath)))
215 Вызывает Args.Add( TEXT("ToolkitName"), GetBaseToolkitName() )
216 Возвращает FText::Format( LOCTEXT("TranslationEditorAppLabel", "{Language} - {ProjectName} - {ToolkitName}"), Args )
```

<a id="sym-989917"></a>

## FTranslationEditor::GetToolkitToolTipText

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 219 · function

```
FText FTranslationEditor::GetToolkitToolTipText() const
```

AST · строки 219–230

```
221 Объявляет — const UObject* EditingObject = GetEditingObject();
223 Вызывает check (EditingObject != NULL)
225 Объявляет — FFormatNamedArguments Args;
226 Вызывает Args.Add(TEXT("Language"), FText::FromString(FPaths::GetBaseFilename(FPaths::GetPath(ArchiveFilePath))))
227 Вызывает Args.Add(TEXT("ProjectName"), FText::FromString(FPaths::GetBaseFilename(ManifestFilePath)))
228 Вызывает Args.Add( TEXT("ToolkitName"), GetBaseToolkitName() )
229 Возвращает FText::Format( LOCTEXT("TranslationEditorAppToolTip", "{Language} - {ProjectName} - {ToolkitName}"), Args )
```

<a id="sym-989918"></a>

## FTranslationEditor::GetWorldCentricTabPrefix

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 232 · function

```
FString FTranslationEditor::GetWorldCentricTabPrefix() const
```

AST · строки 232–235

```
234 Возвращает LOCTEXT("WorldCentricTabPrefix", "Translation ").ToString()
```

<a id="sym-989919"></a>

## FTranslationEditor::GetWorldCentricTabColorScale

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 237 · function

```
FLinearColor FTranslationEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-989920"></a>

## FTranslationEditor::GetTabLabel_Untranslated

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 241 · function

```
FText FTranslationEditor::GetTabLabel_Untranslated() const
```

AST · строки 241–247

```
243 Объявляет — const int32 UntranslatedNum = DataManager->GetUntranslatedArray().Num();
244 Возвращает UntranslatedNum > 0 ? FText::Format(LOCTEXT("UntranslatedTabTitleNumbered", "Untranslated ({0})"), UntranslatedNum) : LOCTEXT("UntranslatedTabTitle", "Untranslated")
```

<a id="sym-989921"></a>

## FTranslationEditor::SpawnTab_Untranslated

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 249 · function

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Untranslated(const FSpawnTabArgs & Args)
```

AST · строки 249–307

```
251 Вызывает check( Args.GetTabId().TabType == UntranslatedTabId )
253 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
255 Объявляет — FProperty* SourceProperty = FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Source");
256 Объявляет — FProperty* TranslationProperty = FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Translation");
259 Записывает в UntranslatedPropertyTable значение PropertyEditorModule.CreatePropertyTable()
260 Вызывает UntranslatedPropertyTable->SetIsUserAllowedToChangeRoot( false )
261 Вызывает UntranslatedPropertyTable->SetOrientation( EPropertyTableOrientation::AlignPropertiesInColumns )
262 Вызывает UntranslatedPropertyTable->SetShowRowHeader( true )
263 Вызывает UntranslatedPropertyTable->SetShowObjectName( false )
264 Вызывает UntranslatedPropertyTable->OnSelectionChanged()->AddSP( this, &FTranslationEditor::UpdateUntranslatedSelection )
267 Объявляет — TArray< TSharedRef<class IPropertyTableCustomColumn>> CustomColumns;
268 Вызывает SourceColumn->AddSupportedProperty(SourceProperty)
269 Вызывает TranslationColumn->AddSupportedProperty(TranslationProperty)
270 Вызывает CustomColumns.Add( SourceColumn )
271 Вызывает CustomColumns.Add(TranslationColumn)
273 Вызывает UntranslatedPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetUntranslatedArray())
276 Вызывает UntranslatedPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)SourceProperty)
277 Вызывает UntranslatedPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)TranslationProperty)
280 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = UntranslatedPropertyTable->GetColumns();
281 Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
283   Вызывает Column->SetFrozen(true)
286 Записывает в UntranslatedPropertyTableWidgetHandle значение PropertyEditorModule.CreatePropertyTableWidgetHandle( UntranslatedPropertyTable.ToSharedRef(), CustomColumns)
287 Объявляет — TSharedRef<SWidget> PropertyTableWidget = UntranslatedPropertyTableWidgetHandle->GetWidget();
291 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) //.Icon( FAppStyle::GetBrush("TranslationEditor.Tabs.Properties") ) .Label(this, &FTranslationEditor::GetTabLabel_Untranslated) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Padding(0.0f) [ PropertyTableWidget ] ];
304 Записывает в UntranslatedTab значение NewDockTab
306 Возвращает NewDockTab
```

<a id="sym-989922"></a>

## FTranslationEditor::GetTabLabel_Review

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 309 · function

```
FText FTranslationEditor::GetTabLabel_Review() const
```

AST · строки 309–315

```
311 Объявляет — const int32 ReviewNum = DataManager->GetReviewArray().Num();
312 Возвращает ReviewNum > 0 ? FText::Format(LOCTEXT("ReviewTabTitleNumbered", "Needs Review ({0})"), ReviewNum) : LOCTEXT("ReviewTabTitle", "Needs Review")
```

<a id="sym-989923"></a>

## FTranslationEditor::SpawnTab_Review

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 317 · function

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Review(const FSpawnTabArgs & Args)
```

AST · строки 317–382

```
319 Вызывает check( Args.GetTabId().TabType == ReviewTabId )
321 Объявляет — FProperty* SourceProperty = FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Source");
322 Объявляет — FProperty* TranslationProperty = FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Translation");
324 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
327 Записывает в ReviewPropertyTable значение PropertyEditorModule.CreatePropertyTable()
328 Вызывает ReviewPropertyTable->SetIsUserAllowedToChangeRoot( false )
329 Вызывает ReviewPropertyTable->SetOrientation( EPropertyTableOrientation::AlignPropertiesInColumns )
330 Вызывает ReviewPropertyTable->SetShowRowHeader( true )
331 Вызывает ReviewPropertyTable->SetShowObjectName( false )
332 Вызывает ReviewPropertyTable->OnSelectionChanged()->AddSP( this, &FTranslationEditor::UpdateNeedsReviewSelection )
335 Объявляет — TArray< TSharedRef< class IPropertyTableCustomColumn > > CustomColumns;
336 Вызывает SourceColumn->AddSupportedProperty(SourceProperty)
337 Вызывает TranslationColumn->AddSupportedProperty(TranslationProperty)
338 Вызывает CustomColumns.Add( SourceColumn )
339 Вызывает CustomColumns.Add( TranslationColumn )
341 Вызывает ReviewPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetReviewArray())
344 Вызывает ReviewPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Source"))
345 Вызывает ReviewPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Translation"))
346 Вызывает ReviewPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "HasBeenReviewed"))
348 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = ReviewPropertyTable->GetColumns();
349 Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
351   Объявляет — FString ColumnId = Column->GetId().ToString();
352   Если (ColumnId == "HasBeenReviewed")
354     Вызывает Column->SetWidth(120)
355     Вызывает Column->SetSizeMode(EPropertyTableColumnSizeMode::Fixed)
358   Вызывает Column->SetFrozen(true)
361 Записывает в ReviewPropertyTableWidgetHandle значение PropertyEditorModule.CreatePropertyTableWidgetHandle( ReviewPropertyTable.ToSharedRef(), CustomColumns)
362 Объявляет — TSharedRef<SWidget> PropertyTableWidget = ReviewPropertyTableWidgetHandle->GetWidget();
366 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) //.Icon( FAppStyle::GetBrush("TranslationEditor.Tabs.Properties") ) .Label(this, &FTranslationEditor::GetTabLabel_Review) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Padding(0.0f) [ PropertyTableWidget ] ];
379 Записывает в ReviewTab значение NewDockTab
381 Возвращает NewDockTab
```

<a id="sym-989924"></a>

## FTranslationEditor::GetTabLabel_Completed

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 384 · function

```
FText FTranslationEditor::GetTabLabel_Completed() const
```

AST · строки 384–390

```
386 Объявляет — const int32 CompletedNum = DataManager->GetCompleteArray().Num();
387 Возвращает CompletedNum > 0 ? FText::Format(LOCTEXT("CompletedTabTitleNumbered", "Completed ({0})"), CompletedNum) : LOCTEXT("CompletedTabTitle", "Completed")
```

<a id="sym-989925"></a>

## FTranslationEditor::SpawnTab_Completed

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 392 · function

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Completed(const FSpawnTabArgs & Args)
```

AST · строки 392–450

```
394 Вызывает check( Args.GetTabId().TabType == CompletedTabId )
396 Объявляет — FProperty* SourceProperty = FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Source");
397 Объявляет — FProperty* TranslationProperty = FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Translation");
399 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
402 Записывает в CompletedPropertyTable значение PropertyEditorModule.CreatePropertyTable()
403 Вызывает CompletedPropertyTable->SetIsUserAllowedToChangeRoot( false )
404 Вызывает CompletedPropertyTable->SetOrientation( EPropertyTableOrientation::AlignPropertiesInColumns )
405 Вызывает CompletedPropertyTable->SetShowRowHeader( true )
406 Вызывает CompletedPropertyTable->SetShowObjectName( false )
407 Вызывает CompletedPropertyTable->OnSelectionChanged()->AddSP( this, &FTranslationEditor::UpdateCompletedSelection )
410 Объявляет — TArray< TSharedRef< class IPropertyTableCustomColumn > > CustomColumns;
411 Вызывает SourceColumn->AddSupportedProperty(SourceProperty)
412 Вызывает TranslationColumn->AddSupportedProperty(TranslationProperty)
413 Вызывает CustomColumns.Add( SourceColumn )
414 Вызывает CustomColumns.Add( TranslationColumn )
416 Вызывает CompletedPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetCompleteArray())
419 Вызывает CompletedPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Source"))
420 Вызывает CompletedPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Translation"))
423 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = CompletedPropertyTable->GetColumns();
424 Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
426   Вызывает Column->SetFrozen(true)
429 Записывает в CompletedPropertyTableWidgetHandle значение PropertyEditorModule.CreatePropertyTableWidgetHandle( CompletedPropertyTable.ToSharedRef(), CustomColumns)
430 Объявляет — TSharedRef<SWidget> PropertyTableWidget = CompletedPropertyTableWidgetHandle->GetWidget();
434 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) //.Icon( FAppStyle::GetBrush("TranslationEditor.Tabs.Properties") ) .Label(this, &FTranslationEditor::GetTabLabel_Completed) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Padding(0.0f) [ PropertyTableWidget ] ];
447 Записывает в CompletedTab значение NewDockTab
449 Возвращает NewDockTab
```

<a id="sym-989926"></a>

## FTranslationEditor::SpawnTab_Search

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 452 · function

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Search(const FSpawnTabArgs & Args)
```

AST · строки 452–528

```
454 Вызывает check(Args.GetTabId().TabType == SearchTabId)
456 Объявляет — FProperty* SourceProperty = FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Source");
457 Объявляет — FProperty* TranslationProperty = FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Translation");
459 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
462 Записывает в SearchPropertyTable значение PropertyEditorModule.CreatePropertyTable()
463 Вызывает SearchPropertyTable->SetIsUserAllowedToChangeRoot(false)
464 Вызывает SearchPropertyTable->SetOrientation(EPropertyTableOrientation::AlignPropertiesInColumns)
465 Вызывает SearchPropertyTable->SetShowRowHeader(true)
466 Вызывает SearchPropertyTable->SetShowObjectName(false)
467 Вызывает SearchPropertyTable->OnSelectionChanged()->AddSP(this, &FTranslationEditor::UpdateSearchSelection)
470 Объявляет — TArray< TSharedRef< class IPropertyTableCustomColumn > > CustomColumns;
471 Вызывает SourceColumn->AddSupportedProperty(SourceProperty)
472 Вызывает TranslationColumn->AddSupportedProperty(TranslationProperty)
473 Вызывает CustomColumns.Add(SourceColumn)
474 Вызывает CustomColumns.Add(TranslationColumn)
476 Вызывает SearchPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetSearchResultsArray())
479 Вызывает SearchPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Source"))
480 Вызывает SearchPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Translation"))
483 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = SearchPropertyTable->GetColumns();
484 Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
486   Вызывает Column->SetFrozen(true)
489 Записывает в SearchPropertyTableWidgetHandle значение PropertyEditorModule.CreatePropertyTableWidgetHandle(SearchPropertyTable.ToSharedRef(), CustomColumns)
490 Объявляет — TSharedRef<SWidget> PropertyTableWidget = SearchPropertyTableWidgetHandle->GetWidget();
492 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) //.Icon(FAppStyle::GetBrush("TranslationEditor.Tabs.Properties")) .Label(LOCTEXT("SearchTabTitle", "Search")) .TabColorScale(GetTabColorScale()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search")) .OnTextChanged(this, &FTranslationEditor::OnFilterTextChanged) .OnTextCommitted(this, &FTranslationEditor::OnFilterTextCommitted) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .FillHeight(10.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) .VAlign(VAlign_Top) [ PropertyTableWidget ] ] ];
525 Записывает в SearchTab значение NewDockTab
527 Возвращает NewDockTab
```

<a id="sym-989927"></a>

## FTranslationEditor::SpawnTab_ChangedOnImport

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 530 · function

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_ChangedOnImport(const FSpawnTabArgs & Args)
```

AST · строки 530–588

```
532 Вызывает check(Args.GetTabId().TabType == ChangedOnImportTabId)
534 Объявляет — FProperty* SourceProperty = FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Source");
535 Объявляет — FProperty* TranslationBeforeImportProperty = FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "TranslationBeforeImport");
536 Объявляет — FProperty* TranslationProperty = FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Translation");
538 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
541 Записывает в ChangedOnImportPropertyTable значение PropertyEditorModule.CreatePropertyTable()
542 Вызывает ChangedOnImportPropertyTable->SetIsUserAllowedToChangeRoot(false)
543 Вызывает ChangedOnImportPropertyTable->SetOrientation(EPropertyTableOrientation::AlignPropertiesInColumns)
544 Вызывает ChangedOnImportPropertyTable->SetShowRowHeader(true)
545 Вызывает ChangedOnImportPropertyTable->SetShowObjectName(false)
546 Вызывает ChangedOnImportPropertyTable->OnSelectionChanged()->AddSP(this, &FTranslationEditor::UpdateSearchSelection)
549 Объявляет — TArray< TSharedRef< class IPropertyTableCustomColumn > > CustomColumns;
550 Вызывает SourceColumn->AddSupportedProperty(SourceProperty)
551 Вызывает TranslationColumn->AddSupportedProperty(TranslationProperty)
552 Вызывает CustomColumns.Add(SourceColumn)
553 Вызывает CustomColumns.Add(TranslationColumn)
555 Вызывает ChangedOnImportPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetSearchResultsArray())
558 Вызывает ChangedOnImportPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Source"))
559 Вызывает ChangedOnImportPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "TranslationBeforeImport"))
560 Вызывает ChangedOnImportPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Translation"))
563 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = ChangedOnImportPropertyTable->GetColumns();
564 Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
566   Вызывает Column->SetFrozen(true)
569 Записывает в SearchPropertyTableWidgetHandle значение PropertyEditorModule.CreatePropertyTableWidgetHandle(ChangedOnImportPropertyTable.ToSharedRef(), CustomColumns)
570 Объявляет — TSharedRef<SWidget> PropertyTableWidget = SearchPropertyTableWidgetHandle->GetWidget();
572 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) //.Icon(FAppStyle::GetBrush("TranslationEditor.Tabs.Properties")) .Label(LOCTEXT("ChangedOnImportTabTitle", "Changed on Import")) .TabColorScale(GetTabColorScale()) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ PropertyTableWidget ] ];
585 Записывает в ChangedOnImportTab значение NewDockTab
587 Возвращает NewDockTab
```

<a id="sym-989928"></a>

## FTranslationEditor::SpawnTab_Preview

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 590 · function

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

AST · строки 590–614

```
592 Вызывает check( Args.GetTabId().TabType == PreviewTabId )
594 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) //.Icon( FAppStyle::GetBrush("TranslationEditor.Tabs.Properties") ) .Label( LOCTEXT("PreviewTabTitle", "Preview") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Padding(0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ PreviewTextBlock ] ] ];
613 Возвращает NewDockTab
```

<a id="sym-989929"></a>

## FTranslationEditor::SpawnTab_Context

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 616 · function

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Context(const FSpawnTabArgs & Args)
```

AST · строки 616–692

```
618 Вызывает check( Args.GetTabId().TabType == ContextTabId )
620 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
623 Записывает в ContextPropertyTable значение PropertyEditorModule.CreatePropertyTable()
624 Вызывает ContextPropertyTable->SetIsUserAllowedToChangeRoot( false )
625 Вызывает ContextPropertyTable->SetOrientation( EPropertyTableOrientation::AlignPropertiesInColumns )
626 Вызывает ContextPropertyTable->SetShowRowHeader( true )
627 Вызывает ContextPropertyTable->SetShowObjectName( false )
628 Вызывает ContextPropertyTable->OnSelectionChanged()->AddSP( this, &FTranslationEditor::UpdateContextSelection )
630 Если (DataManager->GetAllTranslationsArray().Num() > 0)
632   Объявляет — TArray<UObject*> Objects;
633   Вызывает Objects.Add(DataManager->GetAllTranslationsArray()[0])
634   Вызывает ContextPropertyTable->SetObjects(Objects)
638 Объявляет — FProperty* ContextProp = FindFProperty<FProperty>( UTranslationUnit::StaticClass(), "Contexts" );
639 Объявляет — FPropertyInfo ContextPropInfo;
640 Записывает в ContextPropInfo.Property значение ContextProp
641 Записывает в ContextPropInfo.ArrayIndex значение INDEX_NONE
642 Объявляет — TSharedRef<FPropertyPath> Path = FPropertyPath::CreateEmpty();
643 Записывает в Path значение Path->ExtendPath(ContextPropInfo)
644 Вызывает ContextPropertyTable->SetRootPath(Path)
647 Вызывает ContextPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>( FTranslationContextInfo::StaticStruct(), "Key"))
648 Вызывает ContextPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>( FTranslationContextInfo::StaticStruct(), "Context"))
651 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = ContextPropertyTable->GetColumns();
652 Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
654   Вызывает Column->SetFrozen(true)
657 Записывает в ContextPropertyTableWidgetHandle значение PropertyEditorModule.CreatePropertyTableWidgetHandle( ContextPropertyTable.ToSharedRef() )
658 Объявляет — TSharedRef<SWidget> PropertyTableWidget = ContextPropertyTableWidgetHandle->GetWidget();
660 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) //.Icon( FAppStyle::GetBrush("TranslationEditor.Tabs.Properties") ) .Label( LOCTEXT("ContextTabTitle", "Context") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .Padding(0.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(5.0f) [ NamespaceTextBlock ] ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ PropertyTableWidget ] ] ];
691 Возвращает NewDockTab
```

<a id="sym-989930"></a>

## FTranslationEditor::SpawnTab_History

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 694 · function

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_History(const FSpawnTabArgs & Args)
```

AST · строки 694–795

```
696 Вызывает check(Args.GetTabId().TabType == HistoryTabId)
698 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
700 Объявляет — FProperty* SourceProperty = FindFProperty<FProperty>(FTranslationChange::StaticStruct(), "Source");
701 Объявляет — FProperty* TranslationProperty = FindFProperty<FProperty>(FTranslationChange::StaticStruct(), "Translation");
704 Записывает в HistoryPropertyTable значение PropertyEditorModule.CreatePropertyTable()
705 Вызывает HistoryPropertyTable->SetIsUserAllowedToChangeRoot(false)
706 Вызывает HistoryPropertyTable->SetOrientation(EPropertyTableOrientation::AlignPropertiesInColumns)
707 Вызывает HistoryPropertyTable->SetShowRowHeader(true)
708 Вызывает HistoryPropertyTable->SetShowObjectName(false)
711 Объявляет — TArray< TSharedRef<class IPropertyTableCustomColumn>> CustomColumns;
712 Вызывает SourceColumn->AddSupportedProperty(SourceProperty)
713 Вызывает TranslationColumn->AddSupportedProperty(TranslationProperty)
714 Вызывает CustomColumns.Add(SourceColumn)
715 Вызывает CustomColumns.Add(TranslationColumn)
717 Если (DataManager->GetAllTranslationsArray().Num() > 0)
719   Объявляет — TArray<UObject*> Objects;
720   Вызывает Objects.Add(DataManager->GetAllTranslationsArray()[0])
721   Вызывает HistoryPropertyTable->SetObjects(Objects)
725 Объявляет — TSharedRef<FPropertyPath> Path = FPropertyPath::CreateEmpty();
726 Объявляет — FArrayProperty* ContextsProp = FindFProperty<FArrayProperty>(UTranslationUnit::StaticClass(), "Contexts");
727 Записывает в Path значение Path->ExtendPath(FPropertyPath::Create(ContextsProp))
728 Объявляет — FPropertyInfo ContextsPropInfo;
729 Записывает в ContextsPropInfo.Property значение ContextsProp->Inner
730 Записывает в ContextsPropInfo.ArrayIndex значение 0
731 Записывает в Path значение Path->ExtendPath(ContextsPropInfo)
733 Объявляет — FProperty* ChangesProp = FindFProperty<FProperty>(FTranslationContextInfo::StaticStruct(), "Changes");
734 Объявляет — FPropertyInfo ChangesPropInfo;
735 Записывает в ChangesPropInfo.Property значение ChangesProp
736 Записывает в ChangesPropInfo.ArrayIndex значение INDEX_NONE
737 Записывает в Path значение Path->ExtendPath(ChangesPropInfo)
738 Вызывает HistoryPropertyTable->SetRootPath(Path)
741 Вызывает HistoryPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(FTranslationChange::StaticStruct(), "Version"))
742 Вызывает HistoryPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(FTranslationChange::StaticStruct(), "DateAndTime"))
743 Вызывает HistoryPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)SourceProperty)
744 Вызывает HistoryPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)TranslationProperty)
747 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = HistoryPropertyTable->GetColumns();
748 Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
750   Вызывает Column->SetFrozen(true)
753 Записывает в HistoryPropertyTableWidgetHandle значение PropertyEditorModule.CreatePropertyTableWidgetHandle(HistoryPropertyTable.ToSharedRef(), CustomColumns)
754 Объявляет — TSharedRef<SWidget> PropertyTableWidget = HistoryPropertyTableWidgetHandle->GetWidget();
756 Объявляет — TSharedRef<SDockTab> NewDockTab = SNew(SDockTab) //.Icon(FAppStyle::GetBrush("TranslationEditor.Tabs.Properties")) .Label(LOCTEXT("HistoryTabTitle", "History")) .TabColorScale(GetTabColorScale()) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(5.0f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(FOnClicked::CreateSP(this, &FTranslationEditor::OnGetHistoryButtonClicked)) [ SNew(STextBlock) .Text((LOCTEXT("GetHistoryButton", "Get History..."))) ] ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ PropertyTableWidget ] ] ];
794 Возвращает NewDockTab
```

<a id="sym-989931"></a>

## FTranslationEditor::MapActions

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 797 · function

```
void FTranslationEditor::MapActions()
```

AST · строки 797–836

```
799 Вызывает FTranslationEditorCommands::Register()
801 Вызывает ToolkitCommands->MapAction( FTranslationEditorCommands::Get().ChangeSourceFont, FExecuteAction::CreateSP(this, &FTranslationEditor::ChangeSourceFont), FCanExecuteAction())
805 Вызывает ToolkitCommands->MapAction( FTranslationEditorCommands::Get().ChangeTranslationTargetFont, FExecuteAction::CreateSP(this, &FTranslationEditor::ChangeTranslationTargetFont), FCanExecuteAction())
809 Вызывает ToolkitCommands->MapAction( FTranslationEditorCommands::Get().SaveTranslations, FExecuteAction::CreateSP(this, &FTranslationEditor::SaveAsset_Execute), FCanExecuteAction())
813 Вызывает ToolkitCommands->MapAction(FTranslationEditorCommands::Get().PreviewAllTranslationsInEditor, FExecuteAction::CreateSP(this, &FTranslationEditor::PreviewAllTranslationsInEditor_Execute), FCanExecuteAction())
817 Вызывает ToolkitCommands->MapAction(FTranslationEditorCommands::Get().ImportLatestFromLocalizationService, FExecuteAction::CreateSP(this, &FTranslationEditor::ImportLatestFromLocalizationService_Execute), FCanExecuteAction())
821 Вызывает ToolkitCommands->MapAction(FTranslationEditorCommands::Get().ExportToPortableObjectFormat, FExecuteAction::CreateSP(this, &FTranslationEditor::ExportToPortableObjectFormat_Execute), FCanExecuteAction())
825 Вызывает ToolkitCommands->MapAction(FTranslationEditorCommands::Get().ImportFromPortableObjectFormat, FExecuteAction::CreateSP(this, &FTranslationEditor::ImportFromPortableObjectFormat_Execute), FCanExecuteAction())
829 Вызывает ToolkitCommands->MapAction(FTranslationEditorCommands::Get().OpenSearchTab, FExecuteAction::CreateSP(this, &FTranslationEditor::OpenSearchTab_Execute), FCanExecuteAction())
833 Вызывает ToolkitCommands->MapAction(FTranslationEditorCommands::Get().OpenTranslationPicker, FExecuteAction::CreateStatic(&ITranslationEditor::OpenTranslationPicker), FCanExecuteAction())
```

<a id="sym-989932"></a>

## FTranslationEditor::ChangeSourceFont

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 838 · function

```
void FTranslationEditor::ChangeSourceFont()
```

AST · строки 838–853

```
841 Объявляет — FString DefaultFile = TranslationEditorUtils::GetFontFilename(SourceFont);
843 Объявляет — FString NewFontFilename;
844 Объявляет — bool bOpened = OpenFontPicker(DefaultFile, NewFontFilename);
846 Если ( bOpened && NewFontFilename != "")
848   Объявляет — TSharedRef<FCompositeFont> SourceCompositeFont = MakeShared<FStandaloneCompositeFont>();
849   Вызывает SourceCompositeFont->DefaultTypeface.AppendFont(TEXT("Regular"), NewFontFilename, EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
850   Записывает в SourceFont значение FSlateFontInfo(SourceCompositeFont, SourceFont.Size)
851   Вызывает RefreshUI()
```

<a id="sym-989933"></a>

## FTranslationEditor::ChangeTranslationTargetFont

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 855 · function

```
void FTranslationEditor::ChangeTranslationTargetFont()
```

AST · строки 855–870

```
858 Объявляет — FString DefaultFile = TranslationEditorUtils::GetFontFilename(TranslationTargetFont);
860 Объявляет — FString NewFontFilename;
861 Объявляет — bool bOpened = OpenFontPicker(DefaultFile, NewFontFilename);
863 Если ( bOpened && NewFontFilename != "")
865   Объявляет — TSharedRef<FCompositeFont> TargetCompositeFont = MakeShared<FStandaloneCompositeFont>();
866   Вызывает TargetCompositeFont->DefaultTypeface.AppendFont(TEXT("Regular"), NewFontFilename, EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
867   Записывает в TranslationTargetFont значение FSlateFontInfo(TargetCompositeFont, TranslationTargetFont.Size)
868   Вызывает RefreshUI()
```

<a id="sym-989934"></a>

## FTranslationEditor::RefreshUI

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 872 · function

```
void FTranslationEditor::RefreshUI()
```

AST · строки 872–908

```
875 Вызывает SourceColumn->SetFont(SourceFont)
876 Вызывает TranslationColumn->SetFont(TranslationTargetFont)
877 Вызывает PreviewTextBlock->SetFont(TranslationTargetFont)
880 Если (UntranslatedPropertyTableWidgetHandle.IsValid())
882   Вызывает UntranslatedPropertyTableWidgetHandle->RequestRefresh()
884 Если (ReviewPropertyTableWidgetHandle.IsValid())
886   Вызывает ReviewPropertyTableWidgetHandle->RequestRefresh()
888 Если (CompletedPropertyTableWidgetHandle.IsValid())
890   Вызывает CompletedPropertyTableWidgetHandle->RequestRefresh()
892 Если (ContextPropertyTableWidgetHandle.IsValid())
894   Вызывает ContextPropertyTableWidgetHandle->RequestRefresh()
896 Если (HistoryPropertyTableWidgetHandle.IsValid())
898   Вызывает HistoryPropertyTableWidgetHandle->RequestRefresh()
900 Если (SearchPropertyTableWidgetHandle.IsValid())
902   Вызывает SearchPropertyTableWidgetHandle->RequestRefresh()
904 Если (ChangedOnImportPropertyTableWidgetHandle.IsValid())
906   Вызывает ChangedOnImportPropertyTableWidgetHandle->RequestRefresh()
```

<a id="sym-989935"></a>

## FTranslationEditor::OpenFontPicker

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 910 · function

```
bool FTranslationEditor::OpenFontPicker(const FString DefaultFile,FString & OutFile)
```

AST · строки 910–951

```
912 Объявляет — const FString FontFileDescription = LOCTEXT( "FontFileDescription", "Font File" ).ToString();
913 Объявляет — const FString FontFileExtension = TEXT("*.ttf;*.otf");
914 Объявляет — const FString FileTypes = FString::Printf( TEXT("%s (%s)|%s"), *FontFileDescription, *FontFileExtension, *FontFileExtension );
917 Объявляет — TArray<FString> OpenFilenames;
918 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
919 Объявляет — bool bOpened = false;
920 Если ( DesktopPlatform )
922   Объявляет — void* ParentWindowWindowHandle = NULL;
924   Объявляет — const TSharedPtr<SWindow>& ParentWindow = FSlateApplication::Get().FindWidgetWindow(PreviewTextBlock);
925   Если ( ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid() )
927     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
930   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("ChooseFontWindowTitle", "Choose Font").ToString(), FPaths::GetPath(DefaultFile), TEXT(""), FileTypes, EFileDialogFlags::None, OpenFilenames )
941 Если ( bOpened && OpenFilenames.Num() > 0 )
943   Записывает в OutFile значение OpenFilenames[0]
945 Иначе
947   Записывает в OutFile значение ""
950 Возвращает bOpened
```

<a id="sym-989936"></a>

## FTranslationEditor::UpdateUntranslatedSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 953 · function

```
void FTranslationEditor::UpdateUntranslatedSelection()
```

AST · строки 953–961

```
955 Объявляет — TSharedPtr<SDockTab> UntranslatedTabSharedPtr = UntranslatedTab.Pin();
956 Если (UntranslatedTabSharedPtr.IsValid() && UntranslatedTabSharedPtr->IsForeground() && UntranslatedPropertyTable.IsValid())
958   Объявляет — TSet<TSharedRef<IPropertyTableRow>> SelectedRows = UntranslatedPropertyTable->GetSelectedRows();
959   Вызывает UpdateTranslationUnitSelection(SelectedRows)
```

<a id="sym-989937"></a>

## FTranslationEditor::UpdateNeedsReviewSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 963 · function

```
void FTranslationEditor::UpdateNeedsReviewSelection()
```

AST · строки 963–971

```
965 Объявляет — TSharedPtr<SDockTab> ReviewTabSharedPtr = ReviewTab.Pin();
966 Если (ReviewTabSharedPtr.IsValid() && ReviewTabSharedPtr->IsForeground() && ReviewPropertyTable.IsValid())
968   Объявляет — TSet<TSharedRef<IPropertyTableRow>> SelectedRows = ReviewPropertyTable->GetSelectedRows();
969   Вызывает UpdateTranslationUnitSelection(SelectedRows)
```

<a id="sym-989938"></a>

## FTranslationEditor::UpdateCompletedSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 973 · function

```
void FTranslationEditor::UpdateCompletedSelection()
```

AST · строки 973–981

```
975 Объявляет — TSharedPtr<SDockTab> CompletedTabSharedPtr = CompletedTab.Pin();
976 Если (CompletedTabSharedPtr.IsValid() && CompletedTabSharedPtr->IsForeground() && CompletedPropertyTable.IsValid())
978   Объявляет — TSet<TSharedRef<IPropertyTableRow>> SelectedRows = CompletedPropertyTable->GetSelectedRows();
979   Вызывает UpdateTranslationUnitSelection(SelectedRows)
```

<a id="sym-989939"></a>

## FTranslationEditor::UpdateSearchSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 983 · function

```
void FTranslationEditor::UpdateSearchSelection()
```

AST · строки 983–991

```
985 Объявляет — TSharedPtr<SDockTab> SearchTabSharedPtr = SearchTab.Pin();
986 Если (SearchTabSharedPtr.IsValid() && SearchTabSharedPtr->IsForeground() && SearchPropertyTable.IsValid())
988   Объявляет — TSet<TSharedRef<IPropertyTableRow>> SelectedRows = SearchPropertyTable->GetSelectedRows();
989   Вызывает UpdateTranslationUnitSelection(SelectedRows)
```

<a id="sym-989940"></a>

## FTranslationEditor::UpdateChangedOnImportSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 993 · function

```
void FTranslationEditor::UpdateChangedOnImportSelection()
```

AST · строки 993–1001

```
995 Объявляет — TSharedPtr<SDockTab> ChangedOnImportTabSharedPtr = SearchTab.Pin();
996 Если (ChangedOnImportTabSharedPtr.IsValid() && ChangedOnImportTabSharedPtr->IsForeground() && ChangedOnImportPropertyTable.IsValid())
998   Объявляет — TSet<TSharedRef<IPropertyTableRow>> SelectedRows = ChangedOnImportPropertyTable->GetSelectedRows();
999   Вызывает UpdateTranslationUnitSelection(SelectedRows)
```

<a id="sym-989941"></a>

## FTranslationEditor::UpdateTranslationUnitSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1003 · function

```
void FTranslationEditor::UpdateTranslationUnitSelection(TSet<TSharedRef<IPropertyTableRow>> & SelectedRows)
```

AST · строки 1003–1062

```
1006 Если (SelectedRows.Num() == 1)
1008   Объявляет — TSharedRef<IPropertyTableRow> SelectedRow = *(SelectedRows.CreateConstIterator());
1009   Объявляет — TSharedRef<FPropertyPath> PartialPath = SelectedRow->GetPartialPath();
1011   Объявляет — TWeakObjectPtr<UObject> UObjectWeakPtr = SelectedRow->GetDataSource()->AsUObject();
1012   Если (UObjectWeakPtr.IsValid())
1014     Объявляет — UObject* UObjectPtr = UObjectWeakPtr.Get();
1015     Если (UObjectPtr != NULL)
1017       Объявляет — UTranslationUnit* SelectedTranslationUnit = (UTranslationUnit*)UObjectPtr;
1018       Если (SelectedTranslationUnit != NULL)
1020         Вызывает PreviewTextBlock->SetText(FText::AsCultureInvariant(SelectedTranslationUnit->Translation))
1021         Вызывает NamespaceTextBlock->SetText(FText::Format(LOCTEXT("TranslationNamespace", "Namespace: {0}"), FText::FromString(SelectedTranslationUnit->Namespace)))
1024         Объявляет — FArrayProperty* ContextArrayProp = FindFProperty<FArrayProperty>(UTranslationUnit::StaticClass(), "Contexts");
1025         Объявляет — FPropertyInfo ContextArrayPropInfo;
1026         Записывает в ContextArrayPropInfo.Property значение ContextArrayProp
1027         Записывает в ContextArrayPropInfo.ArrayIndex значение INDEX_NONE
1028         Объявляет — TSharedRef<FPropertyPath> ContextPath = FPropertyPath::CreateEmpty();
1029         Записывает в ContextPath значение ContextPath->ExtendPath(PartialPath)
1030         Записывает в ContextPath значение ContextPath->ExtendPath(ContextArrayPropInfo)
1032         Если (ContextPropertyTable.IsValid())
1034           Объявляет — TArray<UObject*> ObjectArray;
1035           Вызывает ObjectArray.Add(SelectedTranslationUnit)
1036           Вызывает ContextPropertyTable->SetObjects(ObjectArray)
1037           Вызывает ContextPropertyTable->SetRootPath(ContextPath)
1040           Вызывает ContextPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(FTranslationContextInfo::StaticStruct(), "Key"))
1041           Вызывает ContextPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(FTranslationContextInfo::StaticStruct(), "Context"))
1043           Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = ContextPropertyTable->GetColumns();
1044           Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
1046             Вызывает Column->SetFrozen(true)
1049           Объявляет — TSharedPtr<IPropertyTableCell> ContextToSelectPtr = ContextPropertyTable->GetFirstCellInTable();
1051           Если (ContextToSelectPtr.IsValid())
1053             Объявляет — TSet<TSharedRef<IPropertyTableCell>> CellsToSelect;
1054             Вызывает CellsToSelect.Add(ContextToSelectPtr.ToSharedRef())
1055             Вызывает ContextPropertyTable->SetSelectedCells(CellsToSelect)
```

<a id="sym-989942"></a>

## FTranslationEditor::SaveAsset_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1064 · function

```
void FTranslationEditor::SaveAsset_Execute()
```

Передаёт управление DataManager->WriteTranslationData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1064–1068

```
1067 Вызывает DataManager->WriteTranslationData()
```

<a id="sym-989943"></a>

## FTranslationEditor::UpdateContextSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1070 · function

```
void FTranslationEditor::UpdateContextSelection()
```

AST · строки 1070–1149

```
1072 Если (ContextPropertyTable.IsValid())
1074   Объявляет — TSet<TSharedRef<IPropertyTableRow>> SelectedRows = ContextPropertyTable->GetSelectedRows();
1075   Объявляет — TSharedRef<FPropertyPath> InitialPath = ContextPropertyTable->GetRootPath();
1076   Объявляет — FProperty* PropertyToFind = InitialPath->GetRootProperty().Property.Get();
1079   Если (SelectedRows.Num() == 1)
1081     Объявляет — TSharedRef<IPropertyTableRow> SelectedRow = *(SelectedRows.CreateConstIterator());
1082     Объявляет — TSharedRef<FPropertyPath> PartialPath = SelectedRow->GetPartialPath();
1084     Объявляет — TWeakObjectPtr<UObject> UObjectWeakPtr = SelectedRow->GetDataSource()->AsUObject();
1085     Если (UObjectWeakPtr.IsValid())
1087       Объявляет — UObject* UObjectPtr = UObjectWeakPtr.Get();
1088       Если (UObjectPtr != NULL)
1090         Объявляет — UTranslationUnit* SelectedTranslationUnit = (UTranslationUnit*)UObjectPtr;
1091         Если (SelectedTranslationUnit != NULL)
1094           Объявляет — FTranslationContextInfo& SelectedContextInfo = SelectedTranslationUnit->Contexts[PartialPath->GetLeafMostProperty().ArrayIndex];
1098           Если (SelectedTranslationUnit->HasBeenReviewed == false)
1100             Цикл — for (int32 ChangeIndex = 0; ChangeIndex < SelectedContextInfo.Changes.Num(); ++ChangeIndex)
1103               Если (!SelectedContextInfo.Changes[ChangeIndex].Translation.IsEmpty() && SelectedTranslationUnit->Translation != SelectedContextInfo.Changes[ChangeIndex].Translation)
1105                 Вызывает SelectedTranslationUnit->Modify()
1106                 Записывает в SelectedTranslationUnit->Translation значение SelectedContextInfo.Changes[ChangeIndex].Translation
1107                 Вызывает SelectedTranslationUnit->PostEditChange()
1114           Объявляет — TSharedRef<FPropertyPath> HistoryPath = ContextPropertyTable->GetRootPath();
1115           Объявляет — FArrayProperty* ContextArrayProp = FindFProperty<FArrayProperty>(UTranslationUnit::StaticClass(), "Contexts");
1116           Объявляет — FPropertyInfo ContextPropInfo;
1117           Записывает в ContextPropInfo.Property значение ContextArrayProp->Inner
1118           Записывает в ContextPropInfo.ArrayIndex значение PartialPath->GetLeafMostProperty().ArrayIndex
1119           Записывает в HistoryPath значение HistoryPath->ExtendPath(ContextPropInfo)
1120           Объявляет — FArrayProperty* ChangesProp = FindFProperty<FArrayProperty>(FTranslationContextInfo::StaticStruct(), "Changes");
1121           Объявляет — FPropertyInfo ChangesPropInfo;
1122           Записывает в ChangesPropInfo.Property значение ChangesProp
1123           Записывает в ChangesPropInfo.ArrayIndex значение INDEX_NONE
1124           Записывает в HistoryPath значение HistoryPath->ExtendPath(ChangesPropInfo)
1125           Если (HistoryPropertyTable.IsValid())
1127             Объявляет — TArray<UObject*> ObjectArray;
1128             Вызывает ObjectArray.Add(SelectedTranslationUnit)
1129             Вызывает HistoryPropertyTable->SetObjects(ObjectArray)
1130             Вызывает HistoryPropertyTable->SetRootPath(HistoryPath)
1133             Вызывает HistoryPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(FTranslationChange::StaticStruct(), "Version"))
1134             Вызывает HistoryPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(FTranslationChange::StaticStruct(), "DateAndTime"))
1135             Вызывает HistoryPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(FTranslationChange::StaticStruct(), "Source"))
1136             Вызывает HistoryPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(FTranslationChange::StaticStruct(), "Translation"))
1138             Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = HistoryPropertyTable->GetColumns();
1139             Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
1141               Вызывает Column->SetFrozen(true)
```

<a id="sym-989944"></a>

## FTranslationEditor::PreviewAllTranslationsInEditor_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1151 · function

```
void FTranslationEditor::PreviewAllTranslationsInEditor_Execute()
```

AST · строки 1151–1154

```
1153 Вызывает DataManager->PreviewAllTranslationsInEditor(AssociatedLocalizationTarget.Get())
```

<a id="sym-989945"></a>

## FTranslationEditor::ImportLatestFromLocalizationService_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1156 · function

```
void FTranslationEditor::ImportLatestFromLocalizationService_Execute()
```

AST · строки 1156–1170

```
1158 Вызывает check(AssociatedLocalizationTarget.IsValid())
1159 Объявляет — ILocalizationServiceProvider& Provider = ILocalizationServiceModule::Get().GetProvider();
1160 Объявляет — TSharedRef<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> DownloadTargetFileOp = ILocalizationServiceOperation::Create<FDownloadLocalizationTargetFile>();
1161 Вызывает DownloadTargetFileOp->SetInTargetGuid(AssociatedLocalizationTarget->Settings.Guid)
1162 Вызывает DownloadTargetFileOp->SetInLocale(FPaths::GetBaseFilename(FPaths::GetPath(ArchiveFilePath)))
1163 Объявляет — FString Path = FPaths::ProjectSavedDir() / "Temp" / "LastImportFromLocService.po";
1164 Вызывает FPaths::MakePathRelativeTo(Path, *FPaths::ProjectDir())
1165 Вызывает DownloadTargetFileOp->SetInRelativeOutputFilePathAndName(Path)
1167 Вызывает GWarn->BeginSlowTask(LOCTEXT("ImportingFromLocalizationService", "Importing Latest from Localization Service..."), true)
1169 Вызывает Provider.Execute(DownloadTargetFileOp, TArray<FLocalizationServiceTranslationIdentifier>(), ELocalizationServiceOperationConcurrency::Asynchronous, FLocalizationServiceOperationComplete::CreateSP(this, &FTranslationEditor::DownloadLatestFromLocalizationServiceComplete))
```

<a id="sym-989946"></a>

## FTranslationEditor::DownloadLatestFromLocalizationServiceComplete

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1172 · function

```
void FTranslationEditor::DownloadLatestFromLocalizationServiceComplete(const FLocalizationServiceOperationRef & Operation,ELocalizationServiceOperationCommandResult::Type Result)
```

AST · строки 1172–1249

```
1174 Вызывает check(AssociatedLocalizationTarget.IsValid())
1175 Объявляет — TSharedPtr<FDownloadLocalizationTargetFile, ESPMode::ThreadSafe> DownloadLocalizationTargetOp = StaticCastSharedRef<FDownloadLocalizationTargetFile>(Operation);
1176 Объявляет — bool bError = !(Result == ELocalizationServiceOperationCommandResult::Succeeded);
1177 Объявляет — FText ErrorText = FText::GetEmpty();
1178 Если (DownloadLocalizationTargetOp.IsValid())
1180   Записывает в ErrorText значение DownloadLocalizationTargetOp->GetOutErrorText()
1182 Если (!bError && ErrorText.IsEmpty())
1184   Объявляет — FGuid InTargetGuid;
1185   Объявляет — FString InLocale;
1186   Объявляет — FString InRelativeOutputFilePathAndName;
1188   Если (DownloadLocalizationTargetOp.IsValid())
1190     Записывает в InTargetGuid значение DownloadLocalizationTargetOp->GetInTargetGuid()
1191     Записывает в InLocale значение DownloadLocalizationTargetOp->GetInLocale()
1192     Записывает в InRelativeOutputFilePathAndName значение DownloadLocalizationTargetOp->GetInRelativeOutputFilePathAndName()
1195   Иначе
1197     Записывает в bError значение true
1200   Если (InTargetGuid == AssociatedLocalizationTarget->Settings.Guid && InLocale == FPaths::GetBaseFilename(FPaths::GetPath(ArchiveFilePath)) && !InRelativeOutputFilePathAndName.IsEmpty())
1202     Объявляет — FString AbsoluteFilePathAndName = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / InRelativeOutputFilePathAndName);
1203     Если (FPaths::FileExists(AbsoluteFilePathAndName))
1205       Вызывает GWarn->StatusUpdate(50, 100, LOCTEXT("DownloadFromLocalizationServiceFinishedNowImporting", "Download from Localization Service Finished, Importing..."))
1206       Вызывает ImportFromPoFile(AbsoluteFilePathAndName)
1208     Иначе
1210       Записывает в bError значение true
1213   Иначе
1215     Записывает в bError значение true
1218   Если (bError)
1220     Если (ErrorText.IsEmpty())
1222       Записывает в ErrorText значение LOCTEXT("DownloadLatestFromLocalizationServiceFileProcessError", "An error occured when processing the file downloaded from the Localization Service.")
1226 Иначе
1228   Записывает в bError значение true
1229   Если (ErrorText.IsEmpty())
1231     Записывает в ErrorText значение LOCTEXT("DownloadLatestFromLocalizationServiceDownloadError", "An error occured while downloading the file from the Localization Service.")
1235 Вызывает GWarn->StatusUpdate(100, 100, LOCTEXT("ImportFromLocalizationServiceFinished", "Import from Localization Service Complete!"))
1236 Вызывает GWarn->EndSlowTask()
1238 Если (bError || !ErrorText.IsEmpty())
1240   Если (ErrorText.IsEmpty())
1242     Записывает в ErrorText значение LOCTEXT("DownloadLatestFromLocalizationServiceUnspecifiedError", "An unspecified error occured when trying download and import from the Localization Service.")
1245   Объявляет — FMessageLog TranslationEditorMessageLog("TranslationEditor");
1246   Вызывает TranslationEditorMessageLog.Error(ErrorText)
1247   Вызывает TranslationEditorMessageLog.Notify(ErrorText)
```

<a id="sym-989947"></a>

## FTranslationEditor::ExportToPortableObjectFormat_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1251 · function

```
void FTranslationEditor::ExportToPortableObjectFormat_Execute()
```

AST · строки 1251–1309

```
1253 Объявляет — const FString PortableObjectFileDescription = LOCTEXT("PortableObjectFileDescription", "Portable Object File").ToString();
1254 Объявляет — const FString PortableObjectFileExtension = TEXT("*.po");
1255 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *PortableObjectFileDescription, *PortableObjectFileExtension, *PortableObjectFileExtension);
1256 Объявляет — const FString CultureToEdit = FPaths::GetBaseFilename(FPaths::GetPath(ArchiveFilePath));
1257 Объявляет — FString DefaultPath = FPaths::GetPath(LocalizationConfigurationScript::GetDefaultPOPath(AssociatedLocalizationTarget.Get(), CultureToEdit));
1258 Если (!LastExportFilePath.IsEmpty())
1260   Записывает в DefaultPath значение LastExportFilePath
1262 Объявляет — TArray<FString> SaveFilenames;
1263 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1264 Объявляет — bool bSelected = false;
1265 Объявляет — const TSharedPtr<SWindow>& ParentWindow = FSlateApplication::Get().FindWidgetWindow(PreviewTextBlock);
1268 Если (DesktopPlatform)
1270   Объявляет — void* ParentWindowWindowHandle = NULL;
1272   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
1274     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
1277   Записывает в bSelected значение DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, LOCTEXT("ChooseExportLocationWindowTitle", "Choose Export Location").ToString(), DefaultPath, LocalizationConfigurationScript::GetDefaultPOFileName(AssociatedLocalizationTarget.Get()), FileTypes, EFileDialogFlags::None, SaveFilenames )
1288 Если (bSelected)
1290   Записывает в LastExportFilePath значение FPaths::GetPath(SaveFilenames[0])
1293   Если (DataManager->WriteTranslationData() && ParentWindow.IsValid() && SaveFilenames.Num() > 0)
1295     Вызывает LocalizationCommandletTasks::ExportTextForCulture(ParentWindow.ToSharedRef(), AssociatedLocalizationTarget.Get(), CultureToEdit, TOptional<FString>(SaveFilenames.Top()))
1297   Иначе
1299     Объявляет — FNotificationInfo Info( LOCTEXT("ExportFailedError", "Translation export failed!") );
1300     Записывает в Info.ExpireDuration значение 4.f
1302     Объявляет — const TSharedPtr<SNotificationItem> NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
1303     Если (NotificationItem.IsValid())
1305       Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-989948"></a>

## FTranslationEditor::ImportFromPortableObjectFormat_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1311 · function

```
void FTranslationEditor::ImportFromPortableObjectFormat_Execute()
```

AST · строки 1311–1353

```
1313 Объявляет — const FString PortableObjectFileDescription = LOCTEXT("PortableObjectFileDescription", "Portable Object File").ToString();
1314 Объявляет — const FString PortableObjectFileExtension = TEXT("*.po");
1315 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *PortableObjectFileDescription, *PortableObjectFileExtension, *PortableObjectFileExtension);
1316 Объявляет — const FString CultureToEdit = FPaths::GetBaseFilename(FPaths::GetPath(ArchiveFilePath));
1317 Объявляет — FString DefaultPath = FPaths::GetPath(LocalizationConfigurationScript::GetDefaultPOPath(AssociatedLocalizationTarget.Get(), CultureToEdit));
1318 Если (!LastImportFilePath.IsEmpty())
1320   Записывает в DefaultPath значение LastImportFilePath
1322 Объявляет — TArray<FString> OpenFilenames;
1323 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1325 Объявляет — bool bOpened = false;
1326 Если (DesktopPlatform)
1328   Объявляет — void* ParentWindowWindowHandle = NULL;
1330   Объявляет — const TSharedPtr<SWindow>& ParentWindow = FSlateApplication::Get().FindWidgetWindow(PreviewTextBlock);
1331   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
1333     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
1336   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("ChooseImportLocationWindowTitle", "Choose File to Import").ToString(), DefaultPath, LocalizationConfigurationScript::GetDefaultPOFileName(AssociatedLocalizationTarget.Get()), FileTypes, EFileDialogFlags::None, OpenFilenames )
1347 Если (bOpened && OpenFilenames.Num() > 0)
1349   Объявляет — FString FileToImport = OpenFilenames[0];
1351   Вызывает ImportFromPoFile(FileToImport)
```

<a id="sym-989949"></a>

## FTranslationEditor::ImportFromPoFile

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1355 · function

```
void FTranslationEditor::ImportFromPoFile(FString FileToImport)
```

AST · строки 1355–1388

```
1357 Записывает в LastImportFilePath значение FPaths::GetPath(FileToImport)
1360 Объявляет — const FString CultureToEdit = FPaths::GetBaseFilename(FPaths::GetPath(ArchiveFilePath));
1361 Объявляет — const TSharedPtr<SWindow>& ParentWindow = FSlateApplication::Get().FindWidgetWindow(PreviewTextBlock);
1363 Если (DataManager->WriteTranslationData(true) && ParentWindow.IsValid())
1365   Если (LocalizationCommandletTasks::ImportTextForCulture(ParentWindow.ToSharedRef(), AssociatedLocalizationTarget.Get(), CultureToEdit, TOptional<FString>(FileToImport)))
1367     Вызывает DataManager->LoadFromArchive(DataManager->GetAllTranslationsArray(), true, true)
1369     Вызывает TabManager->TryInvokeTab(ChangedOnImportTabId)
1370     Вызывает ChangedOnImportPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetChangedOnImportArray())
1372     Вызывает ChangedOnImportPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Source"))
1373     Вызывает ChangedOnImportPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "TranslationBeforeImport"))
1374     Вызывает ChangedOnImportPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Translation"))
1377 Иначе
1379   Объявляет — FNotificationInfo Info( LOCTEXT("ImportFailedError", "Translation import failed!") );
1380   Записывает в Info.ExpireDuration значение 4.f
1382   Объявляет — const TSharedPtr<SNotificationItem> NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
1383   Если (NotificationItem.IsValid())
1385     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-989950"></a>

## FTranslationEditor::OnFilterTextChanged

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1390 · function

```
void FTranslationEditor::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1390–1393

```
1391 Пустое тело функции.
```

<a id="sym-989951"></a>

## FTranslationEditor::OnFilterTextCommitted

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1395 · function

```
void FTranslationEditor::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitInfo)
```

AST · строки 1395–1423

```
1397 Объявляет — const FString InFilterString = InFilterText.ToString();
1399 Если (CommitInfo == ETextCommit::OnEnter)
1401   Если (InFilterString != CurrentSearchFilter)
1403     Записывает в CurrentSearchFilter значение InFilterString
1405     Вызывает DataManager->PopulateSearchResultsUsingFilter(InFilterString)
1407     Если (SearchPropertyTable.IsValid())
1409       Вызывает SearchPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetSearchResultsArray())
1412       Вызывает SearchPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Source"))
1413       Вызывает SearchPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Translation"))
1415       Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = SearchPropertyTable->GetColumns();
1416       Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
1418         Вызывает Column->SetFrozen(true)
```

<a id="sym-989952"></a>

## FTranslationEditor::OpenSearchTab_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1425 · function

```
void FTranslationEditor::OpenSearchTab_Execute()
```

Передаёт управление TabManager->TryInvokeTab с аргументами SearchTabId. Сам вызов записан как отдельная инструкция.

AST · строки 1425–1428

```
1427 Вызывает TabManager->TryInvokeTab(SearchTabId)
```

<a id="sym-989953"></a>

## FTranslationEditor::OnGetHistoryButtonClicked

Source/Developer/TranslationEditor/Private/TranslationEditor.cpp, строка 1430 · function

```
FReply FTranslationEditor::OnGetHistoryButtonClicked()
```

AST · строки 1430–1484

```
1433 Вызывает DataManager->GetHistoryForTranslationUnits()
1436 Если (UntranslatedPropertyTable.IsValid())
1438   Вызывает UntranslatedPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetUntranslatedArray())
1441   Вызывает UntranslatedPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Source"))
1442   Вызывает UntranslatedPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Translation"))
1444   Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = UntranslatedPropertyTable->GetColumns();
1445   Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
1447     Вызывает Column->SetFrozen(true)
1451 Если (ReviewPropertyTable.IsValid())
1453   Вызывает ReviewPropertyTable->SetObjects((TArray<UObject*>&)DataManager->GetReviewArray())
1456   Вызывает ReviewPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Source"))
1457   Вызывает ReviewPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "Translation"))
1458   Вызывает ReviewPropertyTable->AddColumn((TWeakFieldPtr<FProperty>)FindFProperty<FProperty>(UTranslationUnit::StaticClass(), "HasBeenReviewed"))
1460   Объявляет — TArray<TSharedRef<IPropertyTableColumn>> Columns = ReviewPropertyTable->GetColumns();
1461   Перебор — for (TSharedRef<IPropertyTableColumn> Column : Columns)
1463     Объявляет — FString ColumnId = Column->GetId().ToString();
1464     Если (ColumnId == "HasBeenReviewed")
1466       Вызывает Column->SetWidth(120)
1467       Вызывает Column->SetSizeMode(EPropertyTableColumnSizeMode::Fixed)
1470     Вызывает Column->SetFrozen(true)
1475 Вызывает RefreshUI()
1478 Вызывает UpdateUntranslatedSelection()
1479 Вызывает UpdateNeedsReviewSelection()
1480 Вызывает UpdateCompletedSelection()
1481 Вызывает UpdateSearchSelection()
1483 Возвращает FReply::Handled()
```

<a id="sym-989954"></a>

## FTranslationEditor::Create

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 28 · function

```
TSharedRef<FTranslationEditor> FTranslationEditor::Create(TSharedRef<FTranslationDataManager> DataManager,const FString & InManifestFile,const FString & InArchiveFile)
```

AST · строки 28–42

```
30 Объявляет — TSharedRef< FTranslationEditor > TranslationEditor = MakeShareable(new FTranslationEditor(DataManager, InManifestFile, InArchiveFile, nullptr));
33 Вызывает TranslationEditor->Initialize()
35 Перебор — for (UTranslationUnit* TranslationUnit : DataManager->GetAllTranslationsArray())
38   Вызывает TranslationUnit->OnPropertyChanged().AddSP(DataManager, &FTranslationDataManager::HandlePropertyChanged)
41 Возвращает TranslationEditor
```

<a id="sym-989955"></a>

## FTranslationEditor::Create

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 44 · function

```
TSharedRef<FTranslationEditor> FTranslationEditor::Create(TSharedRef<FTranslationDataManager> DataManager,ULocalizationTarget * const LocalizationTarget,const FString & CultureToEdit)
```

AST · строки 44–60

```
46 Вызывает check(LocalizationTarget)
48 Объявляет — TSharedRef< FTranslationEditor > TranslationEditor = MakeShareable(new FTranslationEditor(DataManager, LocalizationConfigurationScript::GetManifestPath(LocalizationTarget), LocalizationConfigurationScript::GetArchivePath(LocalizationTarget, CultureToEdit), LocalizationTarget));
51 Вызывает TranslationEditor->Initialize()
53 Перебор — for (UTranslationUnit* TranslationUnit : DataManager->GetAllTranslationsArray())
56   Вызывает TranslationUnit->OnPropertyChanged().AddSP(DataManager, &FTranslationDataManager::HandlePropertyChanged)
59 Возвращает TranslationEditor
```

<a id="sym-989956"></a>

## FTranslationEditor::~FTranslationEditor

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 62 · prototype

```
FTranslationEditor::~FTranslationEditor()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-989957"></a>

## FTranslationEditor::RegisterTabSpawners

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 64 · prototype

```
void FTranslationEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0990.md#sym-989911)

<a id="sym-989958"></a>

## FTranslationEditor::UnregisterTabSpawners

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 65 · prototype

```
void FTranslationEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0990.md#sym-989912)

<a id="sym-989959"></a>

## FTranslationEditor::InitTranslationEditor

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 74 · prototype

```
void FTranslationEditor::InitTranslationEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-0990.md#sym-989913)

Комментарий исходника

```
Edits the specified table

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectToEdit			The object to edit
```

<a id="sym-989960"></a>

## FTranslationEditor::GetToolkitFName

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 77 · prototype

```
FName FTranslationEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989914)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-989961"></a>

## FTranslationEditor::GetBaseToolkitName

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 78 · prototype

```
FText FTranslationEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989915)

<a id="sym-989962"></a>

## FTranslationEditor::GetToolkitName

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 79 · prototype

```
FText FTranslationEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989916)

<a id="sym-989963"></a>

## FTranslationEditor::GetToolkitToolTipText

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 80 · prototype

```
FText FTranslationEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989917)

<a id="sym-989964"></a>

## FTranslationEditor::GetWorldCentricTabPrefix

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 81 · prototype

```
FString FTranslationEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989918)

<a id="sym-989965"></a>

## FTranslationEditor::GetWorldCentricTabColorScale

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 82 · prototype

```
FLinearColor FTranslationEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989919)

<a id="sym-989966"></a>

## FTranslationEditor::SaveAsset_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 86 · prototype

```
void FTranslationEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989942)

Комментарий исходника

```
Called when "Save" is clicked for this asset
```

<a id="sym-989967"></a>

## FTranslationEditor::FTranslationEditor

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 90 · function

```
FTranslationEditor::FTranslationEditor(TSharedRef<FTranslationDataManager> InDataManager,const FString & InManifestFile,const FString & InArchiveFile,ULocalizationTarget * const LocalizationTarget)
```

AST · строки 90–102

```
91 Инициализирует — : ITranslationEditor(InManifestFile, InArchiveFile, LocalizationTarget) , DataManager(InDataManager) , SourceFont(FAppStyle::GetFontStyle( PropertyTableConstants::NormalFontStyle )) , TranslationTargetFont(FAppStyle::GetFontStyle( PropertyTableConstants::NormalFontStyle )) , SourceColumn(MakeShareable(new FCustomFontColumn(SourceFont))) , TranslationColumn(MakeShareable(new FCustomFontColumn(TranslationTargetFont))) , PreviewTextBlock(SNew(STextBlock) .Text(FText::FromString("")) .Font(TranslationTargetFont)) , NamespaceTextBlock(SNew(STextBlock) .Text(FText::FromString("")))
102 Пустое тело функции.
```

<a id="sym-989968"></a>

## FTranslationEditor::Initialize

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 105 · prototype

```
void FTranslationEditor::Initialize()
```

[Разбор связанной реализации](symbols-0990.md#sym-989910)

Комментарий исходника

```
Does some things we can't do in the constructor because we can't get a SharedRef to "this" there
```

<a id="sym-989969"></a>

## FTranslationEditor::SpawnTab_Untranslated

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 108 · prototype

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Untranslated(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0990.md#sym-989921)

Комментарий исходника

```
Spawns the untranslated tab
```

<a id="sym-989970"></a>

## FTranslationEditor::GetTabLabel_Untranslated

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 110 · prototype

```
FText FTranslationEditor::GetTabLabel_Untranslated() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989920)

Комментарий исходника

```
Getter function bound to the label attribute for the untranslated tab.
```

<a id="sym-989971"></a>

## FTranslationEditor::SpawnTab_Review

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 112 · prototype

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Review(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0990.md#sym-989923)

Комментарий исходника

```
Spawns the review tab
```

<a id="sym-989972"></a>

## FTranslationEditor::GetTabLabel_Review

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 114 · prototype

```
FText FTranslationEditor::GetTabLabel_Review() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989922)

Комментарий исходника

```
Getter function bound to the label attribute for the review tab.
```

<a id="sym-989973"></a>

## FTranslationEditor::SpawnTab_Completed

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 116 · prototype

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Completed(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0990.md#sym-989925)

Комментарий исходника

```
Spawns the completed tab
```

<a id="sym-989974"></a>

## FTranslationEditor::GetTabLabel_Completed

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 118 · prototype

```
FText FTranslationEditor::GetTabLabel_Completed() const
```

[Разбор связанной реализации](symbols-0990.md#sym-989924)

Комментарий исходника

```
Getter function bound to the label attribute for the completed tab.
```

<a id="sym-989975"></a>

## FTranslationEditor::SpawnTab_Preview

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 120 · prototype

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0990.md#sym-989928)

Комментарий исходника

```
Spawns the preview tab
```

<a id="sym-989976"></a>

## FTranslationEditor::SpawnTab_Context

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 122 · prototype

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Context(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0990.md#sym-989929)

Комментарий исходника

```
Spawns the context tab
```

<a id="sym-989977"></a>

## FTranslationEditor::SpawnTab_History

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 124 · prototype

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_History(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0990.md#sym-989930)

Комментарий исходника

```
Spawns the history tab
```

<a id="sym-989978"></a>

## FTranslationEditor::SpawnTab_Search

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 126 · prototype

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_Search(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0990.md#sym-989926)

Комментарий исходника

```
Spawns the search tab
```

<a id="sym-989979"></a>

## FTranslationEditor::SpawnTab_ChangedOnImport

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 128 · prototype

```
TSharedRef<SDockTab> FTranslationEditor::SpawnTab_ChangedOnImport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0990.md#sym-989927)

Комментарий исходника

```
Spawns the Changed on Import tab
```

<a id="sym-989980"></a>

## FTranslationEditor::MapActions

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 131 · prototype

```
void FTranslationEditor::MapActions()
```

[Разбор связанной реализации](symbols-0990.md#sym-989931)

Комментарий исходника

```
Map actions for the UI_COMMANDS
```

<a id="sym-989981"></a>

## FTranslationEditor::ChangeSourceFont

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 134 · prototype

```
void FTranslationEditor::ChangeSourceFont()
```

[Разбор связанной реализации](symbols-0990.md#sym-989932)

Комментарий исходника

```
Change the font for the source language
```

<a id="sym-989982"></a>

## FTranslationEditor::ChangeSourceFont_FReply

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 137 · function

```
FReply FTranslationEditor::ChangeSourceFont_FReply()
```

AST · строки 137–142

```
139 Вызывает ChangeSourceFont()
141 Возвращает FReply::Handled()
```

<a id="sym-989983"></a>

## FTranslationEditor::ChangeTranslationTargetFont

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 145 · prototype

```
void FTranslationEditor::ChangeTranslationTargetFont()
```

[Разбор связанной реализации](symbols-0990.md#sym-989933)

Комментарий исходника

```
Change the font for the target translation language
```

<a id="sym-989984"></a>

## FTranslationEditor::ChangeTranslationTargetFont_FReply

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 148 · function

```
FReply FTranslationEditor::ChangeTranslationTargetFont_FReply()
```

AST · строки 148–153

```
150 Вызывает ChangeTranslationTargetFont()
152 Возвращает FReply::Handled()
```

<a id="sym-989985"></a>

## FTranslationEditor::OnSourceFontSizeCommitt

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 156 · function

```
void FTranslationEditor::OnSourceFontSizeCommitt(int32 NewFontSize,ETextCommit::Type)
```

AST · строки 156–160

```
158 Записывает в SourceFont.Size значение NewFontSize
159 Вызывает RefreshUI()
```

<a id="sym-989986"></a>

## FTranslationEditor::OnTranslationTargetFontSizeCommitt

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 162 · function

```
void FTranslationEditor::OnTranslationTargetFontSizeCommitt(int32 NewFontSize,ETextCommit::Type)
```

AST · строки 162–166

```
164 Записывает в TranslationTargetFont.Size значение NewFontSize
165 Вызывает RefreshUI()
```

<a id="sym-989987"></a>

## FTranslationEditor::OpenFontPicker

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 169 · prototype

```
bool FTranslationEditor::OpenFontPicker(const FString DefaultFile,FString & OutFile)
```

[Разбор связанной реализации](symbols-0990.md#sym-989935)

Комментарий исходника

```
Open the file dialog prompt (at the DefaultFile location) to allow the user to pick a font, then return the user's selection, and a boolean of whether something was selected
```

<a id="sym-989988"></a>

## FTranslationEditor::RefreshUI

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 172 · prototype

```
void FTranslationEditor::RefreshUI()
```

[Разбор связанной реализации](symbols-0990.md#sym-989934)

Комментарий исходника

```
Reset all of the UI after a new font is chosen
```

<a id="sym-989989"></a>

## FTranslationEditor::UpdateTranslationUnitSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 175 · prototype

```
void FTranslationEditor::UpdateTranslationUnitSelection(TSet<TSharedRef<IPropertyTableRow>> & SelectedRows)
```

[Разбор связанной реализации](symbols-0990.md#sym-989941)

Комментарий исходника

```
Update content when a new translation unit selection is made
```

<a id="sym-989990"></a>

## FTranslationEditor::UpdateUntranslatedSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 178 · prototype

```
void FTranslationEditor::UpdateUntranslatedSelection()
```

[Разбор связанной реализации](symbols-0990.md#sym-989936)

Комментарий исходника

```
Update content when a new translation unit selection is made in the Untranslated PropertyTable
```

<a id="sym-989991"></a>

## FTranslationEditor::UpdateNeedsReviewSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 181 · prototype

```
void FTranslationEditor::UpdateNeedsReviewSelection()
```

[Разбор связанной реализации](symbols-0990.md#sym-989937)

Комментарий исходника

```
Update content when a new translation unit selection is made in the Needs Review PropertyTable
```

<a id="sym-989992"></a>

## FTranslationEditor::UpdateCompletedSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 184 · prototype

```
void FTranslationEditor::UpdateCompletedSelection()
```

[Разбор связанной реализации](symbols-0990.md#sym-989938)

Комментарий исходника

```
Update content when a new translation unit selection is made in the Completed PropertyTable
```

<a id="sym-989993"></a>

## FTranslationEditor::UpdateSearchSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 187 · prototype

```
void FTranslationEditor::UpdateSearchSelection()
```

[Разбор связанной реализации](symbols-0990.md#sym-989939)

Комментарий исходника

```
Update content when a new translation unit selection is made in the Search PropertyTable
```

<a id="sym-989994"></a>

## FTranslationEditor::UpdateChangedOnImportSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 190 · prototype

```
void FTranslationEditor::UpdateChangedOnImportSelection()
```

[Разбор связанной реализации](symbols-0990.md#sym-989940)

Комментарий исходника

```
Update content when a new translation unit selection is made in the ChangedOnImport PropertyTable
```

<a id="sym-989995"></a>

## FTranslationEditor::UpdateContextSelection

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 193 · prototype

```
void FTranslationEditor::UpdateContextSelection()
```

[Разбор связанной реализации](symbols-0990.md#sym-989943)

Комментарий исходника

```
Update content when a new context selection is made
```

<a id="sym-989996"></a>

## FTranslationEditor::PreviewAllTranslationsInEditor_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 196 · prototype

```
void FTranslationEditor::PreviewAllTranslationsInEditor_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989944)

Комментарий исходника

```
Called when "Preview in Editor" is clicked for this Localization Target
```

<a id="sym-989997"></a>

## FTranslationEditor::ImportLatestFromLocalizationService_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 199 · prototype

```
void FTranslationEditor::ImportLatestFromLocalizationService_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989945)

Комментарий исходника

```
Called when "Import from Localization Service" is clicked for this Localization Target
```

<a id="sym-989998"></a>

## FTranslationEditor::DownloadLatestFromLocalizationServiceComplete

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 202 · prototype

```
void FTranslationEditor::DownloadLatestFromLocalizationServiceComplete(const FLocalizationServiceOperationRef & Operation,ELocalizationServiceOperationCommandResult::Type Result)
```

[Разбор связанной реализации](symbols-0990.md#sym-989946)

Комментарий исходника

```
Callback for when the Localization Service operation started when "Import from Localization Service" was clicked finishes
```

<a id="sym-989999"></a>

## FTranslationEditor::ExportToPortableObjectFormat_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 205 · prototype

```
void FTranslationEditor::ExportToPortableObjectFormat_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989947)

Комментарий исходника

```
Called when "Export to .PO" is clicked for this Localization Target
```

<a id="sym-990000"></a>

## FTranslationEditor::ImportFromPortableObjectFormat_Execute

Source/Developer/TranslationEditor/Private/TranslationEditor.h, строка 208 · prototype

```
void FTranslationEditor::ImportFromPortableObjectFormat_Execute()
```

[Разбор связанной реализации](symbols-0990.md#sym-989948)

Комментарий исходника

```
Called when "Import from .PO" is clicked for this Localization Target
```

