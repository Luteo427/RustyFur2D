# Записи 1494001–1495000

[По модулям](README.md) · [Предыдущий том](symbols-1494.md) · [Следующий том](symbols-1496.md)

<a id="sym-1494001"></a>

## ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::SetLocationStateOffset

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 38 · function

```
void ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::SetLocationStateOffset(uint16 Offset)
```

AST · строки 38–38

```
38 Записывает в Data[0] значение Offset
```

<a id="sym-1494002"></a>

## ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::GetLocationStateOffset

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 39 · function

```
uint16 ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::GetLocationStateOffset() const
```

Возвращает результат индексирования Data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

AST · строки 39–39

```
39 Возвращает Data[0]
```

<a id="sym-1494003"></a>

## ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::SetLocationStateIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 41 · function

```
void ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::SetLocationStateIndex(uint16 Index)
```

AST · строки 41–41

```
41 Записывает в Data[1] значение Index
```

<a id="sym-1494004"></a>

## ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::GetLocationStateIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 42 · function

```
uint16 ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::GetLocationStateIndex() const
```

Возвращает результат индексирования Data значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

AST · строки 42–42

```
42 Возвращает Data[1]
```

<a id="sym-1494005"></a>

## ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::SetLocationIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 44 · function

```
void ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::SetLocationIndex(uint32 Index)
```

AST · строки 44–44

```
44 Записывает в Data[2] значение Index & 65535U
44 Записывает в Data[3] значение Index >> 16U
```

<a id="sym-1494006"></a>

## ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::GetLocationIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 45 · function

```
uint32 ULocationBasedNetObjectPrioritizer::FObjectLocationInfo::GetLocationIndex() const
```

AST · строки 45–45

```
45 Возвращает (uint32(Data[3]) << 16U) | uint32(Data[2])
```

<a id="sym-1494007"></a>

## ULocationBasedNetObjectPrioritizer::GetLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 48 · prototype

```
VectorRegister ULocationBasedNetObjectPrioritizer::GetLocation(const FObjectLocationInfo & Info) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490894)

<a id="sym-1494008"></a>

## ULocationBasedNetObjectPrioritizer::SetLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 49 · prototype

```
void ULocationBasedNetObjectPrioritizer::SetLocation(const FObjectLocationInfo & Info,VectorRegister Location)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490895)

<a id="sym-1494009"></a>

## ULocationBasedNetObjectPrioritizer::UpdateLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 50 · prototype

```
void ULocationBasedNetObjectPrioritizer::UpdateLocation(const UE::Net::FInternalNetRefIndex ObjectIndex,const FObjectLocationInfo & Info,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490896)

<a id="sym-1494010"></a>

## ULocationBasedNetObjectPrioritizer::AllocLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 60 · prototype

```
uint32 ULocationBasedNetObjectPrioritizer::AllocLocation()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490892)

<a id="sym-1494011"></a>

## ULocationBasedNetObjectPrioritizer::FreeLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.h, строка 61 · prototype

```
void ULocationBasedNetObjectPrioritizer::FreeLocation(uint32 Index)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490893)

<a id="sym-1494012"></a>

## UNetObjectCountLimiter::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 74 · prototype

```
void UNetObjectCountLimiter::Init(FNetObjectPrioritizerInitParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490909)

Комментарий исходника

```
UNetObjectPrioritizer interface
```

<a id="sym-1494013"></a>

## UNetObjectCountLimiter::Deinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 75 · prototype

```
void UNetObjectCountLimiter::Deinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490910)

<a id="sym-1494014"></a>

## UNetObjectCountLimiter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 76 · function

```
void UNetObjectCountLimiter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1494015"></a>

## UNetObjectCountLimiter::AddConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 77 · prototype

```
void UNetObjectCountLimiter::AddConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490911)

<a id="sym-1494016"></a>

## UNetObjectCountLimiter::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 78 · prototype

```
void UNetObjectCountLimiter::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490912)

<a id="sym-1494017"></a>

## UNetObjectCountLimiter::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 79 · prototype

```
bool UNetObjectCountLimiter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectPrioritizerAddObjectParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490913)

<a id="sym-1494018"></a>

## UNetObjectCountLimiter::RemoveObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 80 · prototype

```
void UNetObjectCountLimiter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectPrioritizationInfo &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490914)

<a id="sym-1494019"></a>

## UNetObjectCountLimiter::UpdateObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 81 · prototype

```
void UNetObjectCountLimiter::UpdateObjects(FNetObjectPrioritizerUpdateParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490915)

<a id="sym-1494020"></a>

## UNetObjectCountLimiter::PrePrioritize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 82 · prototype

```
void UNetObjectCountLimiter::PrePrioritize(FNetObjectPrePrioritizationParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490916)

<a id="sym-1494021"></a>

## UNetObjectCountLimiter::Prioritize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 83 · prototype

```
void UNetObjectCountLimiter::Prioritize(FNetObjectPrioritizationParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490917)

<a id="sym-1494022"></a>

## UNetObjectCountLimiter::FObjectInfo::SetPrioritizerInternalIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 88 · function

```
void UNetObjectCountLimiter::FObjectInfo::SetPrioritizerInternalIndex(uint16 Index)
```

AST · строки 88–88

```
88 Записывает в Data[0] значение Index
```

<a id="sym-1494023"></a>

## UNetObjectCountLimiter::FObjectInfo::GetPrioritizerInternalIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 89 · function

```
uint16 UNetObjectCountLimiter::FObjectInfo::GetPrioritizerInternalIndex() const
```

Возвращает результат индексирования Data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

AST · строки 89–89

```
89 Возвращает Data[0]
```

<a id="sym-1494024"></a>

## UNetObjectCountLimiter::FObjectInfo::SetOwningConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 91 · function

```
void UNetObjectCountLimiter::FObjectInfo::SetOwningConnection(uint32 ConnectionId)
```

AST · строки 91–91

```
91 Записывает в Data[1] значение static_cast<uint16>(ConnectionId)
```

<a id="sym-1494025"></a>

## UNetObjectCountLimiter::FObjectInfo::GetOwningConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 92 · function

```
uint32 UNetObjectCountLimiter::FObjectInfo::GetOwningConnection() const
```

AST · строки 92–92

```
92 Возвращает static_cast<uint32>(Data[1])
```

<a id="sym-1494026"></a>

## UNetObjectCountLimiter::UNetObjectCountLimiter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 109 · prototype

```
UNetObjectCountLimiter::UNetObjectCountLimiter()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490908)

<a id="sym-1494027"></a>

## UNetObjectCountLimiter::GetLastConsiderFrame

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 111 · prototype

```
uint32 UNetObjectCountLimiter::GetLastConsiderFrame(uint32 ConnectionId,uint32 ObjectIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1494028"></a>

## UNetObjectCountLimiter::SetLastConsiderFrame

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 112 · prototype

```
void UNetObjectCountLimiter::SetLastConsiderFrame(uint32 ConnectionId,uint32 ObjectIndex,uint32 FrameNumber)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494029"></a>

## UNetObjectCountLimiter::AllocInternalIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 133 · prototype

```
uint16 UNetObjectCountLimiter::AllocInternalIndex()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490918)

<a id="sym-1494030"></a>

## UNetObjectCountLimiter::FreeInternalIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 134 · prototype

```
void UNetObjectCountLimiter::FreeInternalIndex(uint16 Index)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490919)

<a id="sym-1494031"></a>

## UNetObjectCountLimiter::PrePrioritizeForRoundRobin

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 135 · prototype

```
void UNetObjectCountLimiter::PrePrioritizeForRoundRobin()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490920)

<a id="sym-1494032"></a>

## UNetObjectCountLimiter::PrioritizeForRoundRobin

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 136 · prototype

```
void UNetObjectCountLimiter::PrioritizeForRoundRobin(FNetObjectPrioritizationParams &) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490921)

<a id="sym-1494033"></a>

## UNetObjectCountLimiter::PrioritizeForFill

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.h, строка 137 · prototype

```
void UNetObjectCountLimiter::PrioritizeForFill(FNetObjectPrioritizationParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490922)

<a id="sym-1494034"></a>

## UNetObjectPrioritizer::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.h, строка 169 · prototype

```
void UNetObjectPrioritizer::Init(FNetObjectPrioritizerInitParams & Params)
```

Явное объявление · строки 169–169

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1494035"></a>

## UNetObjectPrioritizer::AddConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.h, строка 178 · prototype

```
void UNetObjectPrioritizer::AddConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490926)

Комментарий исходника

```
A new connection has been added. An opportunity for the prioritizer to allocate per connection info.
```

<a id="sym-1494036"></a>

## UNetObjectPrioritizer::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.h, строка 181 · prototype

```
void UNetObjectPrioritizer::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490927)

Комментарий исходника

```
A new connection has been added. An opportunity for the prioritizer to deallocate per connection info.
```

<a id="sym-1494037"></a>

## UNetObjectPrioritizer::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.h, строка 184 · prototype

```
bool UNetObjectPrioritizer::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectPrioritizerAddObjectParams & Params)
```

Явное объявление · строки 184–184

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1494038"></a>

## UNetObjectPrioritizer::Prioritize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.h, строка 203 · prototype

```
void UNetObjectPrioritizer::Prioritize(FNetObjectPrioritizationParams &)
```

Явное объявление · строки 203–203

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1494039"></a>

## UNetObjectPrioritizer::PostPrioritize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.h, строка 206 · prototype

```
void UNetObjectPrioritizer::PostPrioritize(FNetObjectPostPrioritizationParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490929)

Комментарий исходника

```
If PrePrioritize() was called then PostPrioritize() will be called exactly once after all Prioritize() calls.
```

<a id="sym-1494040"></a>

## UNetObjectPrioritizer::UNetObjectPrioritizer

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.h, строка 209 · prototype

```
UNetObjectPrioritizer::UNetObjectPrioritizer()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490925)

<a id="sym-1494041"></a>

## USphereNetObjectPrioritizer::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 45 · prototype

```
void USphereNetObjectPrioritizer::Init(FNetObjectPrioritizerInitParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490996)

Комментарий исходника

```
UNetObjectPrioritizer interface
```

<a id="sym-1494042"></a>

## USphereNetObjectPrioritizer::Deinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 46 · prototype

```
void USphereNetObjectPrioritizer::Deinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490997)

<a id="sym-1494043"></a>

## USphereNetObjectPrioritizer::Prioritize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 47 · prototype

```
void USphereNetObjectPrioritizer::Prioritize(FNetObjectPrioritizationParams &)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490998)

<a id="sym-1494044"></a>

## USphereNetObjectPrioritizer::PrepareBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 77 · prototype

```
void USphereNetObjectPrioritizer::PrepareBatch(FBatchParams & BatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490999)

<a id="sym-1494045"></a>

## USphereNetObjectPrioritizer::PrioritizeBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 78 · prototype

```
void USphereNetObjectPrioritizer::PrioritizeBatch(FBatchParams & BatchParams)
```

[Разбор связанной реализации](symbols-1491.md#sym-1491000)

<a id="sym-1494046"></a>

## USphereNetObjectPrioritizer::PrioritizeBatchForSingleView

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 79 · prototype

```
void USphereNetObjectPrioritizer::PrioritizeBatchForSingleView(FBatchParams & BatchParams)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491001)

<a id="sym-1494047"></a>

## USphereNetObjectPrioritizer::PrioritizeBatchForDualView

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 80 · prototype

```
void USphereNetObjectPrioritizer::PrioritizeBatchForDualView(FBatchParams & BatchParams)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491002)

<a id="sym-1494048"></a>

## USphereNetObjectPrioritizer::PrioritizeBatchForMultiView

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 81 · prototype

```
void USphereNetObjectPrioritizer::PrioritizeBatchForMultiView(FBatchParams & BatchParams)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491003)

<a id="sym-1494049"></a>

## USphereNetObjectPrioritizer::FinishBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 82 · prototype

```
void USphereNetObjectPrioritizer::FinishBatch(const FBatchParams & BatchParams,FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491004)

<a id="sym-1494050"></a>

## USphereNetObjectPrioritizer::SetupBatchParams

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 83 · prototype

```
void USphereNetObjectPrioritizer::SetupBatchParams(FBatchParams & OutBatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 MaxBatchObjectCount,FMemStackBase & Mem)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491005)

<a id="sym-1494051"></a>

## USphereNetObjectPrioritizer::SetupCalculationConstants

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.h, строка 84 · prototype

```
void USphereNetObjectPrioritizer::SetupCalculationConstants(FPriorityCalculationConstants & OutConstants)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491006)

<a id="sym-1494052"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 27 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::Init(FNetObjectPrioritizerInitParams & Params)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491007)

Комментарий исходника

```
UNetObjectPrioritizer interface
```

<a id="sym-1494053"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::Deinit

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 28 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::Deinit()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491008)

<a id="sym-1494054"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::AddObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 29 · prototype

```
bool USphereWithOwnerBoostNetObjectPrioritizer::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectPrioritizerAddObjectParams & Params)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491009)

<a id="sym-1494055"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::RemoveObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 30 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectPrioritizationInfo & Info)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491010)

<a id="sym-1494056"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::UpdateObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 31 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::UpdateObjects(FNetObjectPrioritizerUpdateParams &)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491011)

<a id="sym-1494057"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::Prioritize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 32 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::Prioritize(FNetObjectPrioritizationParams &)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491012)

<a id="sym-1494058"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::PrepareBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 53 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::PrepareBatch(FOwnerBoostBatchParams & BatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491013)

<a id="sym-1494059"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::PrioritizeBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 54 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::PrioritizeBatch(FOwnerBoostBatchParams & BatchParams)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491014)

<a id="sym-1494060"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::FinishBatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 55 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::FinishBatch(const FOwnerBoostBatchParams & BatchParams,FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491015)

<a id="sym-1494061"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::BoostOwningConnectionPriorities

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 56 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::BoostOwningConnectionPriorities(FOwnerBoostBatchParams & BatchParams) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491016)

<a id="sym-1494062"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::SetupBatchParams

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 57 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::SetupBatchParams(FOwnerBoostBatchParams & OutBatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 MaxBatchObjectCount,FMemStackBase & Mem)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491017)

<a id="sym-1494063"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::AllocOwningConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 59 · prototype

```
uint32 USphereWithOwnerBoostNetObjectPrioritizer::AllocOwningConnection()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491018)

<a id="sym-1494064"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::FreeOwningConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 60 · prototype

```
void USphereWithOwnerBoostNetObjectPrioritizer::FreeOwningConnection(uint32 Index)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491019)

<a id="sym-1494065"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::GetOwningConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 62 · prototype

```
uint32 USphereWithOwnerBoostNetObjectPrioritizer::GetOwningConnection(const FObjectLocationInfo & Info) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494066)

<a id="sym-1494066"></a>

## USphereWithOwnerBoostNetObjectPrioritizer::GetOwningConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Prioritization/SphereWithOwnerBoostNetObjectPrioritizer.h, строка 73 · function

```
uint32 USphereWithOwnerBoostNetObjectPrioritizer::GetOwningConnection(const FObjectLocationInfo & Info) const
```

AST · строки 73–76

```
75 Возвращает OwningConnections[Info.GetLocationIndex()]
```

<a id="sym-1494067"></a>

## UE::Net::FastArrayPollingPolicies::FNeedPollingPolicy::GetPollingState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 40 · function

```
FPollingState * UE::Net::FastArrayPollingPolicies::FNeedPollingPolicy::GetPollingState()
```

Применяет унарный оператор & к PollingState и возвращает результат.

AST · строки 40–40

```
40 Возвращает &PollingState
```

<a id="sym-1494068"></a>

## UE::Net::FastArrayPollingPolicies::FNoPollingPolicy::GetPollingState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 51 · function

```
FPollingState * UE::Net::FastArrayPollingPolicies::FNoPollingPolicy::GetPollingState()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–51

```
51 Возвращает nullptr
```

<a id="sym-1494069"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::ConditionalRebuildItemMap

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 64 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentHelper::ConditionalRebuildItemMap(FastArrayType & ArraySerializer,const ItemArrayType & Items,bool bForceRebuild)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494095)

Комментарий исходника

```
Rebuild IndexMap for FastArrraySerializer
```

<a id="sym-1494070"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 68 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentHelper::ApplyReplicatedState(FastArrayType * DstFastArray,ItemArrayType * DstWrappedArray,FastArrayType * SrcFastArray,const ItemArrayType * SrcWrappedArray,const FReplicationStateDescriptor * ArrayElementDescriptor,FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494096)

Комментарий исходника

```
Apply received state and try to behave like current FastArrays
```

<a id="sym-1494071"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalApplyArrayElement

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 71 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalApplyArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489327)

Комментарий исходника

```
Apply array element, only replicated items will be applied, using the serializers' Apply function if present
```

<a id="sym-1494072"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalCopyArrayElement

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 74 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalCopyArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489328)

Комментарий исходника

```
Copy array element, only replicated items will be copied
```

<a id="sym-1494073"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalCompareArrayElement

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 77 · prototype

```
bool UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalCompareArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489329)

Комментарий исходника

```
Compare array element, only replicated items will be compared
```

<a id="sym-1494074"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 80 · prototype

```
uint32 UE::Net::Private::FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(const FReplicationStateDescriptor * StructDescriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489320)

Комментарий исходника

```
Find the member index of the FastArrayIteArray, used to support FastArrayNetSerializers with extra properties
```

<a id="sym-1494075"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::CallPostReplicatedReceiveOrNot

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 87 · function

```
TEnableIf<TModels_V<FFastArraySerializer::CPostReplicatedReceiveFuncable,FastArrayType,const FFastArraySerializer::FPostReplicatedReceiveParameters &>,void>::Type UE::Net::Private::FFastArrayReplicationFragmentHelper::CallPostReplicatedReceiveOrNot(FastArrayType & ArraySerializer,int32 OldArraySize,bool bHasUnresolvedReferences)
```

AST с фрагментами · строки 87–94

```
89 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FFastArraySerializer::FPostReplicatedReceiveParameters PostReceivedParameters = { OldArraySize, bHasUnresolvedReferences };
91 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ArraySerializer.PostReplicatedReceive(PostReceivedParameters);
```

<a id="sym-1494076"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::CallPostReplicatedReceiveOrNot

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 97 · function

```
TEnableIf<!TModels_V<FFastArraySerializer::CPostReplicatedReceiveFuncable,FastArrayType,const FFastArraySerializer::FPostReplicatedReceiveParameters &>,void>::Type UE::Net::Private::FFastArrayReplicationFragmentHelper::CallPostReplicatedReceiveOrNot(FastArrayType & ArraySerializer,int32 OldArraySize,bool bHasUnresolvedReferences)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1494077"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::Register

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 103 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::Register(FFragmentRegistrationContext & Context,EReplicationFragmentTraits InTraits)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489314)

<a id="sym-1494078"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::FFastArrayReplicationFragmentBase

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 106 · prototype

```
UE::Net::Private::FFastArrayReplicationFragmentBase::FFastArrayReplicationFragmentBase(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor,bool bValidateDescriptor=true)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489309)

<a id="sym-1494079"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::~FFastArrayReplicationFragmentBase

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 107 · prototype

```
UE::Net::Private::FFastArrayReplicationFragmentBase::~FFastArrayReplicationFragmentBase()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489310)

<a id="sym-1494080"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::CollectOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 110 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489318)

Комментарий исходника

```
FReplicationFragment Implementation
```

<a id="sym-1494081"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::GetFastArrayPropertyStructDescriptor

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 114 · prototype

```
const FReplicationStateDescriptor * UE::Net::Private::FFastArrayReplicationFragmentBase::GetFastArrayPropertyStructDescriptor() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489308)

Комментарий исходника

```
Get the ReplicationStateDescriptor for the FastArraySerializer Struct
```

<a id="sym-1494082"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::GetArrayElementDescriptor

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 117 · prototype

```
const FReplicationStateDescriptor * UE::Net::Private::FFastArrayReplicationFragmentBase::GetArrayElementDescriptor() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489311)

Комментарий исходника

```
Get the ReplicationStateDescriptor for the Array Element
```

<a id="sym-1494083"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalCopyArrayElement

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 120 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::InternalCopyArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489312)

Комментарий исходника

```
Copy array element using the descriptor to esure that we only copy replicated data
```

<a id="sym-1494084"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalCompareArrayElement

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 123 · prototype

```
bool UE::Net::Private::FFastArrayReplicationFragmentBase::InternalCompareArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489313)

Комментарий исходника

```
Compare an array element using the descriptor to ensure that we only compare replicated data
```

<a id="sym-1494085"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalDequantizeFastArray

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 126 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::InternalDequantizeFastArray(FNetSerializationContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * FastArrayPropertyDescriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489315)

Комментарий исходника

```
Dequantize state into DstExternalBuffer, Note: it is expected to be initialized
```

<a id="sym-1494086"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalPartialDequantizeFastArray

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 129 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::InternalPartialDequantizeFastArray(FReplicationStateApplyContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * FastArrayPropertyDescriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489316)

Комментарий исходника

```
Partial dequantize state based on changemask into DstExternalBuffer, Note: it is expected to be initialized
```

<a id="sym-1494087"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalDequantizeExtraProperties

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 132 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::InternalDequantizeExtraProperties(FNetSerializationContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489317)

Комментарий исходника

```
Dequantize additional properties to  DstExternalBuffer, Note: it is expected to be initialized
```

<a id="sym-1494088"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::ToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 135 · prototype

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::ToString(FStringBuilderBase & StringBuilder,const uint8 * ExternalStateBuffer,const FReplicationStateDescriptor * FastArrayPropertyDescriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489319)

Комментарий исходника

```
Dequantize and output state to string
```

<a id="sym-1494089"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::FNativeFastArrayReplicationFragmentBase

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 155 · prototype

```
UE::Net::Private::FNativeFastArrayReplicationFragmentBase::FNativeFastArrayReplicationFragmentBase(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489322)

<a id="sym-1494090"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::GetFastArrayPropertyStructDescriptor

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 156 · prototype

```
const FReplicationStateDescriptor * UE::Net::Private::FNativeFastArrayReplicationFragmentBase::GetFastArrayPropertyStructDescriptor() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489321)

<a id="sym-1494091"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::GetArrayElementDescriptor

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 157 · prototype

```
const FReplicationStateDescriptor * UE::Net::Private::FNativeFastArrayReplicationFragmentBase::GetArrayElementDescriptor() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489323)

<a id="sym-1494092"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::CollectOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 158 · prototype

```
void UE::Net::Private::FNativeFastArrayReplicationFragmentBase::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489326)

<a id="sym-1494093"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::InternalDequantizeFastArray

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 161 · prototype

```
void UE::Net::Private::FNativeFastArrayReplicationFragmentBase::InternalDequantizeFastArray(FNetSerializationContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * FastArrayPropertyDescriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489324)

Комментарий исходника

```
Dequantize state into DstExternalBuffer, note it is expected to be initialized
```

<a id="sym-1494094"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::ToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 163 · prototype

```
void UE::Net::Private::FNativeFastArrayReplicationFragmentBase::ToString(FStringBuilderBase & StringBuilder,const uint8 * ExternalStateBuffer,const FReplicationStateDescriptor * FastArrayPropertyDescriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489325)

<a id="sym-1494095"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::ConditionalRebuildItemMap

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 177 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentHelper::ConditionalRebuildItemMap(FastArrayType & ArraySerializer,const ItemArrayType & Items,bool bForceRebuild)
```

AST · строки 177–199

```
179 Операция — typedef typename ItemArrayType::ElementType ItemType;
181 Если (bForceRebuild || ArraySerializer.ItemMap.Num() != Items.Num())
183   Вызывает UE_LOGF(LogNetFastTArray, Verbose, "FastArrayDeltaSerialize: Recreating Items map. Items.Num: %d Map.Num: %d", Items.Num(), ArraySerializer.ItemMap.Num())
185   Вызывает ArraySerializer.ItemMap.Reset()
187   Объявляет — const ItemType* SrcItems = Items.GetData();
188   Цикл — for (int32 It = 0, EndIt = Items.Num(); It != EndIt; ++It)
190     Объявляет — const ItemType& Item = SrcItems[It];
191     Если (Item.ReplicationID == INDEX_NONE)
193       Переходит к следующей итерации — continue;
196     Вызывает ArraySerializer.ItemMap.Add(Item.ReplicationID, It)
```

<a id="sym-1494096"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/Private/FastArrayReplicationFragmentInternal.h, строка 202 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentHelper::ApplyReplicatedState(FastArrayType * DstArraySerializer,ItemArrayType * DstWrappedArray,FastArrayType * SrcArraySerializer,const ItemArrayType * SrcWrappedArray,const FReplicationStateDescriptor * ArrayElementDescriptor,FReplicationStateApplyContext & Context)
```

AST · строки 202–368

```
204 Операция — typedef typename ItemArrayType::ElementType ItemType;
206 Вызывает CSV_SCOPED_TIMING_STAT(Networking, FastArray_Apply)
208 Вызывает UE_LOGF(LogNetFastTArray, Log, "FFastArrayReplicationFragmentHelper::ApplyReplicatedState for %ls", Context.Descriptor->DebugName->Name)
210 Объявляет — const uint32* ChangeMaskData = Context.StateBufferData.ChangeMaskData;
211 Объявляет — FNetBitArrayView MemberChangeMask = MakeNetBitArrayView(ChangeMaskData, Context.Descriptor->ChangeMaskBitCount);
216 Объявляет — const FReplicationStateMemberChangeMaskDescriptor& MemberChangeMaskDescriptor = Context.Descriptor->MemberChangeMaskDescriptors[0];
217 Объявляет — const uint32 ChangeMaskBitOffset = MemberChangeMaskDescriptor.BitOffset + FIrisFastArraySerializer::IrisFastArrayChangeMaskBitOffset;
218 Объявляет — const uint32 ChangeMaskBitCount = MemberChangeMaskDescriptor.BitCount - FIrisFastArraySerializer::IrisFastArrayChangeMaskBitOffset;
221 Объявляет — const bool bForceRebuildItemMap = MemberChangeMask.GetBit(0);
225 Вызывает ConditionalRebuildItemMap(*DstArraySerializer, *DstWrappedArray, false)
226 Вызывает ConditionalRebuildItemMap(*SrcArraySerializer, *SrcWrappedArray, bForceRebuildItemMap)
229 Объявляет — const int32 OriginalSize = DstWrappedArray->Num();
232 Объявляет — TArray<int32> RemovedIndices;
234 Вызывает RemovedIndices.Reserve(DstWrappedArray->Num())
235 Объявляет — ItemType* DstItems = DstWrappedArray->GetData();
236 Цикл — for (int32 It=0, EndIt=DstWrappedArray->Num(); It != EndIt; ++It)
238   Объявляет — const int32 ReplicationID = DstItems[It].ReplicationID;
239   Если (ReplicationID != -1 && !SrcArraySerializer->ItemMap.Contains(ReplicationID))
241     Вызывает UE_LOGF(LogNetFastTArray, Log, "   Removed ID: %d local Idx: %d", ReplicationID, It)
242     Вызывает RemovedIndices.Add(It)
248 Объявляет — TArray<int32> AddedIndices;
249 Объявляет — TArray<int32> ModifiedIndices;
251 Вызывает AddedIndices.Reserve(SrcWrappedArray->Num())
252 Вызывает ModifiedIndices.Reserve(SrcWrappedArray->Num())
253 Объявляет — const ItemType* SrcItems = SrcWrappedArray->GetData();
254 Цикл — for (int32 It=0, EndIt=SrcWrappedArray->Num(); It != EndIt; ++It)
256   Объявляет — const bool bIsDirty = ChangeMaskBitCount == 0U || MemberChangeMask.GetBit((It % ChangeMaskBitCount) + ChangeMaskBitOffset);
257   Если (!bIsDirty)
259     Переходит к следующей итерации — continue;
262   Объявляет — ItemType* DstItem = nullptr;
263   Если (int32* ExistingIndex = DstArraySerializer->ItemMap.Find(SrcItems[It].ReplicationID))
266     Если (!InternalCompareArrayElement(ArrayElementDescriptor, &(*DstWrappedArray)[*ExistingIndex], &SrcItems[It]))
268       Вызывает UE_LOGF(LogNetFastTArray, Log, "   Changed. ID: %d -> Idx: %d", SrcItems[It].ReplicationID, *ExistingIndex)
270       Вызывает ModifiedIndices.Add(*ExistingIndex)
273       Записывает в DstItem значение &(*DstWrappedArray)[*ExistingIndex]
274       Вызывает InternalApplyArrayElement(ArrayElementDescriptor, DstItem, &SrcItems[It])
277   Иначе
280     Если (!(SrcItems[It].ReplicationID == INDEX_NONE || SrcItems[It].ReplicationID == 0))
282       Объявляет — int32 AddedIndex = DstWrappedArray->Add(SrcItems[It]);
284       Вызывает UE_LOGF(LogNetFastTArray, Log, "   New. ID: %d. New Element! local Idx: %d", SrcItems[It].ReplicationID, AddedIndex)
287       Записывает в DstItem значение &(*DstWrappedArray)[AddedIndex]
288       Записывает в DstItem->ReplicationID значение SrcItems[It].ReplicationID
291       Вызывает AddedIndices.Add(AddedIndex)
295   Если (DstItem != nullptr)
298     Записывает в DstItem->MostRecentArrayReplicationKey значение DstArraySerializer->ArrayReplicationKey
301     Операция — DstItem->ReplicationKey++
307 Вызывает DstArraySerializer->IncrementArrayReplicationKey()
310 Объявляет — const int32 PreRemoveSize = DstWrappedArray->Num();
311 Объявляет — const int32 FinalSize = PreRemoveSize - RemovedIndices.Num();
314 Перебор — for (int32 RemovedIndex : RemovedIndices)
316   Вызывает (*DstWrappedArray)[RemovedIndex].PreReplicatedRemove(*DstArraySerializer)
320 Вызывает DstArraySerializer->PreReplicatedRemove(MakeArrayView(RemovedIndices), FinalSize)
322 Если (PreRemoveSize != DstWrappedArray->Num())
324   Вызывает UE_LOGF(LogNetFastTArray, Error, "Item size changed after PreReplicatedRemove! PremoveSize: %d  Item.Num: %d", PreRemoveSize, DstWrappedArray->Num())
329 Перебор — for (int32 AddedIndex : AddedIndices)
331   Вызывает (*DstWrappedArray)[AddedIndex].PostReplicatedAdd(*DstArraySerializer)
333 Вызывает DstArraySerializer->PostReplicatedAdd(MakeArrayView(AddedIndices), FinalSize)
336 Перебор — for (int32 ExistingIndex : ModifiedIndices)
338   Вызывает (*DstWrappedArray)[ExistingIndex].PostReplicatedChange(*DstArraySerializer)
340 Вызывает DstArraySerializer->PostReplicatedChange(MakeArrayView(ModifiedIndices), FinalSize)
342 Если (PreRemoveSize != DstWrappedArray->Num())
344   Вызывает UE_LOGF(LogNetFastTArray, Error, "Item size changed after PostReplicatedAdd/PostReplicatedChange! PreRemoveSize: %d  Item.Num: %d", PreRemoveSize, DstWrappedArray->Num())
349 Если (RemovedIndices.Num() > 0)
351   Вызывает RemovedIndices.Sort()
352   Цикл — for (int32 i = RemovedIndices.Num() - 1; i >= 0; --i)
354     Объявляет — int32 DeleteIndex = RemovedIndices[i];
355     Если (DstWrappedArray->IsValidIndex(DeleteIndex))
357       Вызывает DstWrappedArray->RemoveAtSwap(DeleteIndex, EAllowShrinking::No)
363   Вызывает DstArraySerializer->ItemMap.Empty()
367 Вызывает CallPostReplicatedReceiveOrNot(*DstArraySerializer, OriginalSize, Context.bHasUnresolvableReferences)
```

<a id="sym-1494097"></a>

## UE::Net::FPropertyReplicationFragment::FPropertyReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 22 · prototype

```
UE::Net::FPropertyReplicationFragment::FPropertyReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491020)

<a id="sym-1494098"></a>

## UE::Net::FPropertyReplicationFragment::~FPropertyReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 24 · prototype

```
UE::Net::FPropertyReplicationFragment::~FPropertyReplicationFragment()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491021)

<a id="sym-1494099"></a>

## UE::Net::FPropertyReplicationFragment::GetPropertyReplicationState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 27 · function

```
const FPropertyReplicationState * UE::Net::FPropertyReplicationFragment::GetPropertyReplicationState() const
```

Возвращает результат SrcReplicationState.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает SrcReplicationState.Get()
```

<a id="sym-1494100"></a>

## UE::Net::FPropertyReplicationFragment::Register

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 32 · prototype

```
void UE::Net::FPropertyReplicationFragment::Register(FFragmentRegistrationContext & Fragments)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491022)

Комментарий исходника

```
Register an already existing PropertyReplicationFragment, for example one that is carried around by a base class
```

<a id="sym-1494101"></a>

## UE::Net::FPropertyReplicationFragment::CreateAndRegisterFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 39 · prototype

```
FPropertyReplicationFragment * UE::Net::FPropertyReplicationFragment::CreateAndRegisterFragment(UObject * InOwner,const FReplicationStateDescriptor * InDescriptor,FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491028)

Комментарий исходника

```
Create and register a PropertyReplicationFragment using the provided descriptor, the lifetime of the fragment will be managed by the ReplicationSystem
Lifetime of the created fragment will be managed by the ReplicationSystem
returns a pointer to the created fragment
```

<a id="sym-1494102"></a>

## UE::Net::FPropertyReplicationFragment::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 44 · prototype

```
void UE::Net::FPropertyReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491025)

Комментарий исходника

```
FReplicationFragment Implementation
```

<a id="sym-1494103"></a>

## UE::Net::FPropertyReplicationFragment::CollectOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 46 · prototype

```
void UE::Net::FPropertyReplicationFragment::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491023)

<a id="sym-1494104"></a>

## UE::Net::FPropertyReplicationFragment::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 48 · prototype

```
void UE::Net::FPropertyReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491024)

<a id="sym-1494105"></a>

## UE::Net::FPropertyReplicationFragment::PollReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 50 · prototype

```
bool UE::Net::FPropertyReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491026)

<a id="sym-1494106"></a>

## UE::Net::FPropertyReplicationFragment::ReplicatedStateToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/PropertyReplicationFragment.h, строка 52 · prototype

```
void UE::Net::FPropertyReplicationFragment::ReplicatedStateToString(FStringBuilderBase & StringBuilder,FReplicationStateApplyContext & Context,EReplicationStateToStringFlags Flags) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491027)

<a id="sym-1494107"></a>

## UE::Net::GetInvalidRepTag

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/RepTag.h, строка 55 · function

```
FRepTag UE::Net::GetInvalidRepTag()
```

Возвращает результат FRepTag с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает FRepTag(0)
```

<a id="sym-1494108"></a>

## UE::Net::MakeRepTag

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/RepTag.h, строка 57 · prototype

```
FRepTag UE::Net::MakeRepTag(const char * TagName)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491029)

<a id="sym-1494109"></a>

## UE::Net::HasRepTag

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/RepTag.h, строка 72 · prototype

```
bool UE::Net::HasRepTag(const FReplicationProtocol * Protocol,FRepTag RepTag)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491030)

Комментарий исходника

```
Returns true if the RepTag exists
```

<a id="sym-1494110"></a>

## UE::Net::FindRepTag

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/RepTag.h, строка 79 · prototype

```
bool UE::Net::FindRepTag(const FReplicationProtocol * Protocol,FRepTag RepTag,FRepTagFindInfo & OutRepTagFindInfo)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491032)

Комментарий исходника

```
Finds the first RepTag in the protocol that matches the supplied RepTag.
The offsets written to OutRepTagStateInfo is from the start of a full object state buffer.
Returns true if the tag was found, false if not. OutRepTagStateInfo is only valid if the tag is found.
```

<a id="sym-1494111"></a>

## UE::Net::FindRepTag

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/RepTag.h, строка 86 · prototype

```
bool UE::Net::FindRepTag(const FReplicationStateDescriptor * Descriptor,FRepTag RepTag,FRepTagFindInfo & OutRepTagFindInfo)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491031)

Комментарий исходника

```
Finds the first RepTag in the replication state that matches the supplied RepTag.
The offsets written to OutRepTagStateInfo is from the start of a replication state buffer.
Returns true if the tag was found, false if not. OutRepTagStateInfo is only valid if the tag is found.
```

<a id="sym-1494112"></a>

## FReplicationBridgeSerializationContext::FReplicationBridgeSerializationContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 75 · prototype

```
FReplicationBridgeSerializationContext::FReplicationBridgeSerializationContext(UE::Net::FNetSerializationContext & InSerialiazationContext,uint32 InConnectionId,bool bInIsDestructionInfo=false)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494183)

<a id="sym-1494113"></a>

## UReplicationBridge::UReplicationBridge

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 136 · prototype

```
UReplicationBridge::UReplicationBridge()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491033)

<a id="sym-1494114"></a>

## UReplicationBridge::~UReplicationBridge

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 137 · prototype

```
UReplicationBridge::~UReplicationBridge()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491044)

<a id="sym-1494115"></a>

## UReplicationBridge::StopReplicatingNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 147 · prototype

```
void UReplicationBridge::StopReplicatingNetRefHandle(FNetRefHandle Handle,EEndReplicationFlags EndReplicationFlags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491061)

Комментарий исходника

```
Stop replicating the NetObject associated with the handle and mark the handle to be destroyed.
If EEndReplication::TearOff is set the remote instance will be Torn-off rather than being destroyed on the receiving end, after the call, any state changes will not be replicated
If EEndReplication::Flush is set all pending states will be delivered before the remote instance is destroyed, final state will be immediately copied so it is safe to remove the object after this call
If EEndReplication::Destroy is set the remote instance will be destroyed, if this is set for a static instance and the EndReplicationParameters are set a permanent destruction info will be added
Dynamic instances are always destroyed unless the TearOff flag is set.
```

<a id="sym-1494116"></a>

## UReplicationBridge::IsReplicatedHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 150 · prototype

```
bool UReplicationBridge::IsReplicatedHandle(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491075)

Комментарий исходника

```
Returns true if the handle is replicated.
```

<a id="sym-1494117"></a>

## UReplicationBridge::GetContainerGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 153 · prototype

```
UE::Net::FNetObjectGroupHandle UReplicationBridge::GetContainerGroup(const UObject * Container) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491081)

Комментарий исходника

```
Get the group associated with the container in order to control connection filtering for it.
```

<a id="sym-1494118"></a>

## UReplicationBridge::GetAllContainerGroups

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 156 · prototype

```
const TMap<FObjectKey,UE::Net::FNetObjectGroupHandle> & UReplicationBridge::GetAllContainerGroups() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491082)

Комментарий исходника

```
Get all container groups. The object key is to a UObject. The TMap must be processed immediately or copied- DO NOT CACHE.
```

<a id="sym-1494119"></a>

## UReplicationBridge::IsInReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 159 · function

```
bool UReplicationBridge::IsInReceiveUpdate() const
```

AST · строки 159–159

```
159 Возвращает bInReceiveUpdate
```

<a id="sym-1494120"></a>

## UReplicationBridge::PrintObjectFromNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 162 · prototype

```
FString UReplicationBridge::PrintObjectFromNetRefHandle(FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491085)

Комментарий исходника

```
Print common information about this handle and the object it is mapped to
```

<a id="sym-1494121"></a>

## UReplicationBridge::IsPendingStopReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 165 · prototype

```
bool UReplicationBridge::IsPendingStopReplication(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491066)

Комментарий исходника

```
Returns true if object is PendingStopReplication or PendingAsyncStopReplication.
```

<a id="sym-1494122"></a>

## UReplicationBridge::Initialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 169 · prototype

```
void UReplicationBridge::Initialize(UReplicationSystem * InReplicationSystem)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491046)

Комментарий исходника

```
Initializes the bridge. Is called during ReplicationSystem initialization.
```

<a id="sym-1494123"></a>

## UReplicationBridge::Deinitialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 172 · prototype

```
void UReplicationBridge::Deinitialize()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491047)

Комментарий исходника

```
Deinitializes the bridge. Is called during ReplicationSystem deinitialization.
```

<a id="sym-1494124"></a>

## UReplicationBridge::PreSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 175 · function

```
void UReplicationBridge::PreSendUpdate()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1494125"></a>

## UReplicationBridge::OnStartPreSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 178 · function

```
void UReplicationBridge::OnStartPreSendUpdate()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-1494126"></a>

## UReplicationBridge::OnPostSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 181 · function

```
void UReplicationBridge::OnPostSendUpdate()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1494127"></a>

## UReplicationBridge::OnPostReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 184 · function

```
void UReplicationBridge::OnPostReceiveUpdate()
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-1494128"></a>

## UReplicationBridge::PreSendUpdateSingleHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 187 · function

```
void UReplicationBridge::PreSendUpdateSingleHandle(FNetRefHandle Handle)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1494129"></a>

## UReplicationBridge::UpdateInstancesWorldLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 190 · function

```
void UReplicationBridge::UpdateInstancesWorldLocation()
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1494130"></a>

## UReplicationBridge::CacheNetRefHandleCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 199 · prototype

```
bool UReplicationBridge::CacheNetRefHandleCreationInfo(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491036)

Комментарий исходника

```
Cache info required to allow deferred writing of NetRefHandleCreationInfo
@param Handle The handle of the object to store creation data for.
return whether cached data is stored or not.
```

<a id="sym-1494131"></a>

## UReplicationBridge::PruneStaleObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 202 · prototype

```
void UReplicationBridge::PruneStaleObjects()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491037)

Комментарий исходника

```
Invoked post garbage collect to allow us to detect stale objects
```

<a id="sym-1494132"></a>

## UReplicationBridge::GetInitialDependencies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 205 · prototype

```
void UReplicationBridge::GetInitialDependencies(FNetRefHandle Handle,FNetDependencyInfoArray & OutDependencies) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491038)

Комментарий исходника

```
Invoked when we start to replicate an object for a specific connection to fill in any initial dependencies
```

<a id="sym-1494133"></a>

## UReplicationBridge::CanCreateDestructionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 208 · function

```
bool UReplicationBridge::CanCreateDestructionInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–208

```
208 Возвращает true
```

<a id="sym-1494134"></a>

## UReplicationBridge::PreSeamlessTravelGarbageCollect

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 211 · prototype

```
void UReplicationBridge::PreSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491086)

Комментарий исходника

```
Called just prior to garbage collecting/destroying the previous world tied to a NetDriver during seamless travel. Subclasses can implement virtual method OnPreSeamlessTravelGarbageCollect.
```

<a id="sym-1494135"></a>

## UReplicationBridge::PostSeamlessTravelGarbageCollect

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 214 · prototype

```
void UReplicationBridge::PostSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491088)

Комментарий исходника

```
Called just after garbage collecting/destroying the previous world tied to a NetDriver during seamless travel. Subclasses can implement virtual method OnPostSeamlessTravelGarbageCollect.
```

<a id="sym-1494136"></a>

## UReplicationBridge::InternalCreateNetObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 221 · prototype

```
FNetRefHandle UReplicationBridge::InternalCreateNetObject(FNetRefHandle AllocatedHandle,FNetHandle GlobalHandle,const UE::Net::Private::FCreateNetObjectParams & Params)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491049)

Комментарий исходника

```
Create a local NetRefHandle / NetObject using the ReplicationProtocol.
```

<a id="sym-1494137"></a>

## UReplicationBridge::InternalCreateNetObjectFromRemote

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 224 · prototype

```
FNetRefHandle UReplicationBridge::InternalCreateNetObjectFromRemote(FNetRefHandle WantedNetHandle,const UE::Net::Private::FCreateNetObjectParams & Params)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491050)

Комментарий исходника

```
Create a NetRefHandle / NetObject on request from the authoritative end.
```

<a id="sym-1494138"></a>

## UReplicationBridge::InternalAttachInstanceToNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 227 · prototype

```
void UReplicationBridge::InternalAttachInstanceToNetRefHandle(FNetRefHandle RefHandle,bool bBindInstanceProtocol,UE::Net::FReplicationInstanceProtocol * InstanceProtocol,UObject * Instance,FNetHandle NetHandle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491051)

Комментарий исходника

```
Attach instance to NetRefHandle.
```

<a id="sym-1494139"></a>

## UReplicationBridge::InternalDetachInstanceFromNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 230 · prototype

```
void UReplicationBridge::InternalDetachInstanceFromNetRefHandle(UE::Net::FInternalNetRefIndex InternalObjectIndex,bool bUnBindInstanceProtocol=true)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491052)

Комментарий исходника

```
Detach instance from NetRefHandle and destroy the instance protocol.
```

<a id="sym-1494140"></a>

## UReplicationBridge::InternalDestroyNetObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 233 · prototype

```
void UReplicationBridge::InternalDestroyNetObject(UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491053)

Комментарий исходника

```
Destroy the handle and all internal book keeping associated with it.
```

<a id="sym-1494141"></a>

## UReplicationBridge::InternalAddSubObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 240 · prototype

```
void UReplicationBridge::InternalAddSubObject(FNetRefHandle ParentHandle,FNetRefHandle SubObjectHandle,FNetRefHandle InsertRelativeToSubObjectHandle,UE::Net::ESubObjectInsertionOrder InsertionOrder,UE::Net::EChildSubObjectsReplicationOrder ChildSubObjectsReplicationOrder)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491057)

Комментарий исходника

```
Add SubObjectHandle as SubObject to ParentHandle. If the ParentHandle is a SubObject itself the SubObject will be share the same RootObject but will be subjects to the Parents conditionals.
InsertRelativeToSubObjectHandle and InsertionOrder applies to the order of child subobjects of the parent.
ChildSubObjectsReplicationOrder specified so if a parents childsubobjects replicate before or after the parent itself.
```

<a id="sym-1494142"></a>

## UReplicationBridge::RestartOrStopObjectPendingAsyncStopReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 248 · prototype

```
bool UReplicationBridge::RestartOrStopObjectPendingAsyncStopReplication(FNetRefHandle Handle,bool bForceStop)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491068)

Комментарий исходника

```
Restart/cancel pending async stop replication.
Returns true if the handle was pending async stop replication and was restored to fully replicated status.
NOTE: Always returns true for Handles not marked for stop replication.
Passing in bForceStop as true will issue the pending async stop replication immediately and return false.
```

<a id="sym-1494143"></a>

## UReplicationBridge::GetReplicationProtocolManager

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 250 · function

```
UE::Net::Private::FReplicationProtocolManager * UReplicationBridge::GetReplicationProtocolManager() const
```

AST · строки 250–250

```
250 Возвращает ReplicationProtocolManager
```

<a id="sym-1494144"></a>

## UReplicationBridge::GetReplicationSystem

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 251 · function

```
UReplicationSystem * UReplicationBridge::GetReplicationSystem() const
```

AST · строки 251–251

```
251 Возвращает ReplicationSystem
```

<a id="sym-1494145"></a>

## UReplicationBridge::GetReplicationStateDescriptorRegistry

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 252 · function

```
UE::Net::Private::FReplicationStateDescriptorRegistry * UReplicationBridge::GetReplicationStateDescriptorRegistry() const
```

AST · строки 252–252

```
252 Возвращает ReplicationStateDescriptorRegistry
```

<a id="sym-1494146"></a>

## UReplicationBridge::GetObjectReferenceCache

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 253 · function

```
UE::Net::Private::FObjectReferenceCache * UReplicationBridge::GetObjectReferenceCache() const
```

AST · строки 253–253

```
253 Возвращает ObjectReferenceCache
```

<a id="sym-1494147"></a>

## UReplicationBridge::GetNetObjectFactoryId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 256 · prototype

```
UE::Net::FNetObjectFactoryId UReplicationBridge::GetNetObjectFactoryId(FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491080)

Комментарий исходника

```
Return the NetFactoryId assigned to a replicated object.
```

<a id="sym-1494148"></a>

## UReplicationBridge::CreateContainerGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 259 · prototype

```
UE::Net::FNetObjectGroupHandle UReplicationBridge::CreateContainerGroup(const UObject * Container,FName PackageName)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491079)

Комментарий исходника

```
Creates a group for a container for object filtering purposes.
```

<a id="sym-1494149"></a>

## UReplicationBridge::DestroyContainerGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 262 · prototype

```
void UReplicationBridge::DestroyContainerGroup(const UObject * Container)
```

Комментарий исходника

```
Destroys the group associated with the container.
```

<a id="sym-1494150"></a>

## UReplicationBridge::OnProtocolMismatchReported

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 265 · function

```
void UReplicationBridge::OnProtocolMismatchReported(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<uint8> & ClientCDOStateBytes=TArray<uint8> ())
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1494151"></a>

## UReplicationBridge::OnErrorWithNetRefHandleReported

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 268 · function

```
void UReplicationBridge::OnErrorWithNetRefHandleReported(UE::Net::ENetRefHandleError ErrorType,FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<FNetRefHandle> & ExtraNetRefHandle,const FString & DiagnosticMessage)
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1494152"></a>

## UReplicationBridge::OnPreSeamlessTravelGarbageCollect

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 271 · prototype

```
void UReplicationBridge::OnPreSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491087)

Комментарий исходника

```
Called from PreSeamlessTravelGarbageCollect.
```

<a id="sym-1494153"></a>

## UReplicationBridge::OnPostSeamlessTravelGarbageCollect

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 274 · prototype

```
void UReplicationBridge::OnPostSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491089)

Комментарий исходника

```
Called from PostSeamlessTravelGarbageCollect.
```

<a id="sym-1494154"></a>

## UReplicationBridge::RemoveDestructionInfosForGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 280 · function

```
void UReplicationBridge::RemoveDestructionInfosForGroup(UE::Net::FNetObjectGroupHandle GroupHandle)
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1494155"></a>

## UReplicationBridge::RemoveDestructionInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 283 · function

```
void UReplicationBridge::RemoveDestructionInfo(UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

Границы Ctags · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1494156"></a>

## UReplicationBridge::AddPendingEndReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 297 · prototype

```
void UReplicationBridge::AddPendingEndReplication(FNetRefHandle Handle,UE::Net::FInternalNetRefIndex InternalObjectIndex,EEndReplicationFlags DestroyFlags,EPendingEndReplicationImmediate Immediate=EPendingEndReplicationImmediate::No)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491064)

Комментарий исходника

```
Adds the Handle to the list of handles pending deferred EndReplication, if bIsImmediate is true the object will be destroyed after the next update, otherwise
it will be kept around until the handle is no longer ref-counted by any connection. It will however be removed from the set of scopeable objects after the first update so new connections will not add it to their scope.
```

<a id="sym-1494157"></a>

## UReplicationBridge::CallPreSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 299 · prototype

```
void UReplicationBridge::CallPreSendUpdate(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491039)

<a id="sym-1494158"></a>

## UReplicationBridge::CallPreSendUpdateSingleHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 300 · prototype

```
void UReplicationBridge::CallPreSendUpdateSingleHandle(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491040)

<a id="sym-1494159"></a>

## UReplicationBridge::CallUpdateInstancesWorldLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 301 · prototype

```
void UReplicationBridge::CallUpdateInstancesWorldLocation()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491041)

<a id="sym-1494160"></a>

## UReplicationBridge::CallCacheNetRefHandleCreationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 302 · prototype

```
bool UReplicationBridge::CallCacheNetRefHandleCreationInfo(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491043)

<a id="sym-1494161"></a>

## UReplicationBridge::CallPruneStaleObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 303 · prototype

```
void UReplicationBridge::CallPruneStaleObjects()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491042)

<a id="sym-1494162"></a>

## UReplicationBridge::PreReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 305 · prototype

```
void UReplicationBridge::PreReceiveUpdate()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491034)

<a id="sym-1494163"></a>

## UReplicationBridge::PostReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 306 · prototype

```
void UReplicationBridge::PostReceiveUpdate()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491035)

<a id="sym-1494164"></a>

## UReplicationBridge::InternalFlushStateData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 310 · prototype

```
void UReplicationBridge::InternalFlushStateData(UE::Net::FNetSerializationContext & SerializationContext,UE::Net::Private::FChangeMaskCache & ChangeMaskCache,UE::Net::FNetBitStreamWriter & ChangeMaskWriter,UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491070)

<a id="sym-1494165"></a>

## UReplicationBridge::InternalFlushStateData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 312 · prototype

```
void UReplicationBridge::InternalFlushStateData(UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491071)

Комментарий исходника

```
Internal method to copy state data for Handle
```

<a id="sym-1494166"></a>

## UReplicationBridge::InternalTearOff

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 315 · prototype

```
void UReplicationBridge::InternalTearOff(FNetRefHandle OwnerHandle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491073)

Комментарий исходника

```
Internal method to copy state data for Handle and any SubObjects and mark them as being torn-off
```

<a id="sym-1494167"></a>

## UReplicationBridge::InternalRequestAsyncStopReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 318 · prototype

```
void UReplicationBridge::InternalRequestAsyncStopReplication(UE::Net::FInternalNetRefIndex InternalObjectIndex,EEndReplicationFlags Flags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491060)

Комментарий исходника

```
Internal method to stop replication by filtering out the replicated object. Once it is no longer replicating to any client it will be destroyed.
```

<a id="sym-1494168"></a>

## UReplicationBridge::NotifyStreamingContainerUnload

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 324 · prototype

```
void UReplicationBridge::NotifyStreamingContainerUnload(const UObject * Container)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491078)

Комментарий исходника

```
Called from ReplicationSystem when a streaming container is about to unload.
Will remove the group associated with the container and remove destruction infos.
```

<a id="sym-1494169"></a>

## UReplicationBridge::RemoveFromAllGroups

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 326 · prototype

```
void UReplicationBridge::RemoveFromAllGroups(UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494170"></a>

## UReplicationBridge::UnregisterInstance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 329 · prototype

```
void UReplicationBridge::UnregisterInstance(UE::Net::FInternalNetRefIndex InternalNetRefIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491045)

Комментарий исходника

```
Remove mapping between handle and object instance.
```

<a id="sym-1494171"></a>

## UReplicationBridge::InternalStartDestroyLocalSubObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 332 · prototype

```
void UReplicationBridge::InternalStartDestroyLocalSubObjects(UE::Net::FInternalNetRefIndex InternalIndex,EEndReplicationFlags Flags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491058)

Комментарий исходника

```
Destroy is split into two phases in order to support replicating data for objects where the external representation might have been destroyed.
```

<a id="sym-1494172"></a>

## UReplicationBridge::InternalFinishDestroyLocalSubObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 333 · prototype

```
void UReplicationBridge::InternalFinishDestroyLocalSubObjects(UE::Net::FInternalNetRefIndex InternalIndex,EEndReplicationFlags Flags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491059)

<a id="sym-1494173"></a>

## UReplicationBridge::InternalStartDestroyLocalObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 334 · prototype

```
void UReplicationBridge::InternalStartDestroyLocalObject(UE::Net::FInternalNetRefIndex InternalIndex,EEndReplicationFlags Flags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491054)

<a id="sym-1494174"></a>

## UReplicationBridge::InternalFinishDestroyLocalObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 335 · prototype

```
void UReplicationBridge::InternalFinishDestroyLocalObject(UE::Net::FInternalNetRefIndex InternalIndex,EEndReplicationFlags Flags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491055)

<a id="sym-1494175"></a>

## UReplicationBridge::DestroyLocalNetHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 338 · prototype

```
void UReplicationBridge::DestroyLocalNetHandle(FNetRefHandle Handle,EEndReplicationFlags Flags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491056)

Комментарий исходника

```
Destroy local NetObject associated with handle
```

<a id="sym-1494176"></a>

## UReplicationBridge::PreUpdateHandlesPendingEndReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 342 · prototype

```
void UReplicationBridge::PreUpdateHandlesPendingEndReplication()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491062)

Комментарий исходника

```
Update handles pending end replication before we try to anything with them
Detach invalid objects, tear-off handle pending tear off that has not yet been torn-off
```

<a id="sym-1494177"></a>

## UReplicationBridge::UpdateHandlesPendingEndReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 345 · prototype

```
void UReplicationBridge::UpdateHandlesPendingEndReplication()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491063)

Комментарий исходника

```
Update all the handles pending EndReplication
```

<a id="sym-1494178"></a>

## UReplicationBridge::SetNetPushIdOnFragments

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 347 · prototype

```
void UReplicationBridge::SetNetPushIdOnFragments(const TArrayView<const UE::Net::FReplicationFragment * const> & Fragments,const UE::Net::Private::FNetPushObjectHandle & PushHandle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491076)

<a id="sym-1494179"></a>

## UReplicationBridge::ClearNetPushIdOnFragments

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 348 · prototype

```
void UReplicationBridge::ClearNetPushIdOnFragments(const TArrayView<const UE::Net::FReplicationFragment * const> & Fragments)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491077)

<a id="sym-1494180"></a>

## UReplicationBridge::DestroyGlobalNetHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 350 · prototype

```
void UReplicationBridge::DestroyGlobalNetHandle(UE::Net::FInternalNetRefIndex InternalReplicationIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491083)

<a id="sym-1494181"></a>

## UReplicationBridge::ClearNetPushIds

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 351 · prototype

```
void UReplicationBridge::ClearNetPushIds(UE::Net::FInternalNetRefIndex InternalReplicationIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491084)

<a id="sym-1494182"></a>

## UReplicationBridge::FPendingEndReplicationInfo::FPendingEndReplicationInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 378 · function

```
UReplicationBridge::FPendingEndReplicationInfo::FPendingEndReplicationInfo(FNetRefHandle InHandle,UE::Net::FInternalNetRefIndex InObjectIndex,EEndReplicationFlags InEndReplicationFlags,EPendingEndReplicationImmediate InImmediate)
```

AST · строки 378–384

```
379 Инициализирует — : Handle(InHandle) , ObjectIndex(InObjectIndex) , EndReplicationFlags(InEndReplicationFlags) , Immediate(InImmediate)
383 Пустое тело функции.
```

<a id="sym-1494183"></a>

## FReplicationBridgeSerializationContext::FReplicationBridgeSerializationContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridge.h, строка 396 · function

```
FReplicationBridgeSerializationContext::FReplicationBridgeSerializationContext(UE::Net::FNetSerializationContext & InSerialiazationContext,uint32 InConnectionId,bool bInIsDestructionInfo)
```

AST · строки 396–401

```
397 Инициализирует — : SerializationContext(InSerialiazationContext) , ConnectionId(InConnectionId) , bIsDestructionInfo(bInIsDestructionInfo)
400 Пустое тело функции.
```

<a id="sym-1494184"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridgeTypes.h, строка 32 · prototype

```
ENUM_CLASS_FLAGS(EEndReplicationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494185"></a>

## LexToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridgeTypes.h, строка 34 · prototype

```
FString LexToString(EEndReplicationFlags EndReplicationFlags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491090)

<a id="sym-1494186"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridgeTypes.h, строка 48 · prototype

```
ENUM_CLASS_FLAGS(EReplicationBridgeCreateNetRefHandleResultFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494187"></a>

## LexToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridgeTypes.h, строка 70 · function

```
const TCHAR * LexToString(EReplicationBridgeDestroyInstanceReason Reason)
```

Возвращает результат TEXT с аргументами "Deprecated". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TEXT("Deprecated")
```

<a id="sym-1494188"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridgeTypes.h, строка 83 · prototype

```
ENUM_CLASS_FLAGS(EReplicationBridgeDestroyInstanceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494189"></a>

## LexToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationBridgeTypes.h, строка 86 · function

```
const TCHAR * LexToString(EReplicationBridgeDestroyInstanceFlags DestroyFlags)
```

Возвращает результат TEXT с аргументами "Deprecated". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает TEXT("Deprecated")
```

<a id="sym-1494190"></a>

## UE::Net::FReplicationStateOwnerCollector::FReplicationStateOwnerCollector

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 34 · function

```
UE::Net::FReplicationStateOwnerCollector::FReplicationStateOwnerCollector(UObject ** InOwners,uint32 InMaxOwnerCount)
```

AST · строки 34–39

```
35 Инициализирует — : Owners(InOwners) , OwnerCount(0) , MaxOwnerCount(InMaxOwnerCount)
38 Пустое тело функции.
```

<a id="sym-1494191"></a>

## UE::Net::FReplicationStateOwnerCollector::AddOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 41 · function

```
void UE::Net::FReplicationStateOwnerCollector::AddOwner(UObject * Object)
```

AST · строки 41–52

```
43 Если (OwnerCount < MaxOwnerCount)
45   Если (OwnerCount && Owners[OwnerCount - 1] == Object)
47     Завершает вызов без значения
49   Записывает в Owners[OwnerCount] значение Object
50   Операция — ++OwnerCount
```

<a id="sym-1494192"></a>

## UE::Net::FReplicationStateOwnerCollector::GetOwners

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 54 · function

```
UObject ** UE::Net::FReplicationStateOwnerCollector::GetOwners() const
```

AST · строки 54–54

```
54 Возвращает Owners
```

<a id="sym-1494193"></a>

## UE::Net::FReplicationStateOwnerCollector::GetOwnerCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 55 · function

```
uint32 UE::Net::FReplicationStateOwnerCollector::GetOwnerCount() const
```

AST · строки 55–55

```
55 Возвращает OwnerCount
```

<a id="sym-1494194"></a>

## UE::Net::FReplicationStateOwnerCollector::Reset

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 57 · function

```
void UE::Net::FReplicationStateOwnerCollector::Reset()
```

Выполняет присваивание OwnerCount из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в OwnerCount значение 0
```

<a id="sym-1494195"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 98 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(EReplicationStateToStringFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494196"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 150 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(EReplicationFragmentTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494197"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 168 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(EReplicationFragmentPollFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494198"></a>

## UE::Net::FReplicationFragment::FReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 178 · prototype

```
UE::Net::FReplicationFragment::FReplicationFragment(const FReplicationFragment &)
```

Явное объявление · строки 178–178

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1494199"></a>

## UE::Net::FReplicationFragment::operator =

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 179 · prototype

```
FReplicationFragment & UE::Net::FReplicationFragment::operator =(const FReplicationFragment &)
```

Явное объявление · строки 179–179

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1494200"></a>

## UE::Net::FReplicationFragment::FReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 181 · function

```
UE::Net::FReplicationFragment::FReplicationFragment(EReplicationFragmentTraits InTraits)
```

AST · строки 181–181

```
181 Инициализирует — : Traits(InTraits)
181 Пустое тело функции.
```

<a id="sym-1494201"></a>

## UE::Net::FReplicationFragment::~FReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 182 · prototype

```
UE::Net::FReplicationFragment::~FReplicationFragment()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1494202"></a>

## UE::Net::FReplicationFragment::GetTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 185 · function

```
EReplicationFragmentTraits UE::Net::FReplicationFragment::GetTraits() const
```

AST · строки 185–185

```
185 Возвращает Traits
```

<a id="sym-1494203"></a>

## UE::Net::FReplicationFragment::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 192 · prototype

```
void UE::Net::FReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1494204"></a>

## UE::Net::FReplicationFragment::CollectOwner

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 197 · function

```
void UE::Net::FReplicationFragment::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

Границы Ctags · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1494205"></a>

## UE::Net::FReplicationFragment::CallRepNotifies

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 202 · function

```
void UE::Net::FReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

Границы Ctags · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1494206"></a>

## UE::Net::FReplicationFragment::PollReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 208 · function

```
bool UE::Net::FReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption=EReplicationFragmentPollFlags::PollAllState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–208

```
208 Возвращает false
```

<a id="sym-1494207"></a>

## UE::Net::FReplicationFragment::ReplicatedStateToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 213 · function

```
void UE::Net::FReplicationFragment::ReplicatedStateToString(FStringBuilderBase & StringBuilder,FReplicationStateApplyContext & Context,EReplicationStateToStringFlags Flags=EReplicationStateToStringFlags::None) const
```

Границы Ctags · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1494208"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 230 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(EFragmentRegistrationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494209"></a>

## UE::Net::FFragmentRegistrationContext::FFragmentRegistrationContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 246 · function

```
UE::Net::FFragmentRegistrationContext::FFragmentRegistrationContext(Private::FReplicationStateDescriptorRegistry * InReplicationStateRegistry,UReplicationSystem * InReplicationSystem,const EReplicationFragmentTraits InFragmentTraits,UObject * MainObject)
```

AST · строки 246–252

```
247 Инициализирует — : ReplicationStateRegistry(InReplicationStateRegistry) , ReplicationSystem(InReplicationSystem) , MainObjectInstance(MainObject) , FragmentTraits(InFragmentTraits)
251 Пустое тело функции.
```

<a id="sym-1494210"></a>

## UE::Net::FFragmentRegistrationContext::GetFragmentTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 255 · function

```
const EReplicationFragmentTraits UE::Net::FFragmentRegistrationContext::GetFragmentTraits() const
```

AST · строки 255–255

```
255 Возвращает FragmentTraits
```

<a id="sym-1494211"></a>

## UE::Net::FFragmentRegistrationContext::RegisterReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 258 · function

```
void UE::Net::FFragmentRegistrationContext::RegisterReplicationFragment(FReplicationFragment * Fragment,const FReplicationStateDescriptor * Descriptor,void * SrcReplicationStateBuffer)
```

Передаёт управление Fragments.Add с аргументами { Descriptor, SrcReplicationStateBuffer, Fragment }. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает Fragments.Add({ Descriptor, SrcReplicationStateBuffer, Fragment })
```

<a id="sym-1494212"></a>

## UE::Net::FFragmentRegistrationContext::SetIsFragmentlessNetObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 264 · function

```
void UE::Net::FFragmentRegistrationContext::SetIsFragmentlessNetObject(bool bIsFragmentless)
```

Выполняет присваивание bIsAFragmentlessNetObject из bIsFragmentless. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 264–264

```
264 Записывает в bIsAFragmentlessNetObject значение bIsFragmentless
```

<a id="sym-1494213"></a>

## UE::Net::FFragmentRegistrationContext::IsFragmentlessNetObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 267 · function

```
bool UE::Net::FFragmentRegistrationContext::IsFragmentlessNetObject() const
```

AST · строки 267–267

```
267 Возвращает bIsAFragmentlessNetObject
```

<a id="sym-1494214"></a>

## UE::Net::FFragmentRegistrationContext::WasRegistered

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 270 · function

```
bool UE::Net::FFragmentRegistrationContext::WasRegistered() const
```

AST · строки 270–273

```
272 Возвращает Fragments.Num() > 0 || bIsAFragmentlessNetObject
```

<a id="sym-1494215"></a>

## UE::Net::FFragmentRegistrationContext::NumFragments

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragment.h, строка 276 · function

```
int32 UE::Net::FFragmentRegistrationContext::NumFragments() const
```

Возвращает результат Fragments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает Fragments.Num()
```

<a id="sym-1494216"></a>

## UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragmentUtil.h, строка 20 · prototype

```
uint32 UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(UObject * Object,FFragmentRegistrationContext & Context,EFragmentRegistrationFlags RegistrationFlags,TArray<FReplicationFragment * > * OutCreatedFragments=nullptr)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491153)

Комментарий исходника

```
Simple version of CreateAndRegisterFragmentsForObject
```

<a id="sym-1494217"></a>

## UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationFragmentUtil.h, строка 37 · prototype

```
uint32 UE::Net::FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(const FCreateFragmentParams & Params,FFragmentRegistrationContext & Context,TArray<FReplicationFragment * > * OutCreatedFragments=nullptr)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491154)

Комментарий исходника

```
Create and register all property replication Fragments for the provided object, Descriptors will be created based on the Class of the object
Lifetime of created fragments will be managed by the ReplicationSystem
If the OutCreatedFragments are provided pointers to the created fragments will be added to the provided array
Returns the number of created fragments
```

<a id="sym-1494218"></a>

## UE::Net::Private::operator <<

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 32 · function

```
FArchive & UE::Net::Private::operator <<(FArchive & Ar,FDebugCDOMemberState & S)
```

Границы Ctags · строки 32–35

```
34 Возвращает Ar << S.Name << S.SerializerName << S.Hash << S.SubMembers
```

<a id="sym-1494219"></a>

## UE::Net::Private::operator <<

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 44 · function

```
FArchive & UE::Net::Private::operator <<(FArchive & Ar,FDebugCDOFunctionState & S)
```

Границы Ctags · строки 44–47

```
46 Возвращает Ar << S.Name << S.DescriptorId
```

<a id="sym-1494220"></a>

## UE::Net::Private::operator <<

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 59 · function

```
FArchive & UE::Net::Private::operator <<(FArchive & Ar,FDebugCDOFragmentState & S)
```

Границы Ctags · строки 59–62

```
61 Возвращает Ar << S.Name << S.DescriptorId << S.DefaultStateHash << S.Members << S.Functions
```

<a id="sym-1494221"></a>

## UE::Net::Private::operator <<

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 70 · function

```
FArchive & UE::Net::Private::operator <<(FArchive & Ar,FDebugCDOState & S)
```

Границы Ctags · строки 70–73

```
72 Возвращает Ar << S.Fragments
```

<a id="sym-1494222"></a>

## UE::Net::FReplicationStateOperations::Quantize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 85 · prototype

```
void UE::Net::FReplicationStateOperations::Quantize(FNetSerializationContext & Context,uint8 * RESTRICT DstInternalBuffer,const uint8 * RESTRICT SrcExternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491158)

Комментарий исходника

```
Quantize a Replication state from ExternalBuffer to internal buffer, DstInternalBuffer does not need to be initialized
```

<a id="sym-1494223"></a>

## UE::Net::FReplicationStateOperations::Dequantize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 88 · prototype

```
void UE::Net::FReplicationStateOperations::Dequantize(FNetSerializationContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491161)

Комментарий исходника

```
Dequantize a Replication state from internal buffer to already constructed ExternalBuffer
```

<a id="sym-1494224"></a>

## UE::Net::FReplicationStateOperations::DequantizeWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 91 · prototype

```
void UE::Net::FReplicationStateOperations::DequantizeWithMask(FNetSerializationContext & Context,const FNetBitArrayView & ChangeMask,const uint32 ChangeMaskOffset,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491160)

Комментарий исходника

```
Dequantize a Replication state from internal buffer to already constructed ExternalBuffer
```

<a id="sym-1494225"></a>

## UE::Net::FReplicationStateOperations::QuantizeWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 94 · prototype

```
void UE::Net::FReplicationStateOperations::QuantizeWithMask(FNetSerializationContext & Context,const FNetBitArrayView & ChangeMask,const uint32 ChangeMaskOffset,uint8 * RESTRICT DstInternalBuffer,const uint8 * RESTRICT SrcExternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491159)

Комментарий исходника

```
Quantize a Replication state from ExternalBuffer to internal buffer, DstInternalBuffer does not need to be initialized
```

<a id="sym-1494226"></a>

## UE::Net::FReplicationStateOperations::Validate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 97 · prototype

```
bool UE::Net::FReplicationStateOperations::Validate(FNetSerializationContext & Context,const uint8 * RESTRICT SrcExternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491164)

Комментарий исходника

```
Validate a ReplicationState in external format
```

<a id="sym-1494227"></a>

## UE::Net::FReplicationStateOperations::FreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 100 · prototype

```
void UE::Net::FReplicationStateOperations::FreeDynamicState(FNetSerializationContext & Context,uint8 * RESTRICT StateInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491162)

Комментарий исходника

```
FreeDynamicState free all dynamic memory allocated for quantized state data
```

<a id="sym-1494228"></a>

## UE::Net::FReplicationStateOperations::IsEqualQuantizedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 103 · prototype

```
bool UE::Net::FReplicationStateOperations::IsEqualQuantizedState(FNetSerializationContext & Context,const uint8 * RESTRICT Source0,const uint8 * RESTRICT Source1,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491163)

Комментарий исходника

```
Compare two quantized states return false if they are different
```

<a id="sym-1494229"></a>

## UE::Net::FReplicationStateOperations::OutputDefaultStateMembersHashToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 106 · prototype

```
void UE::Net::FReplicationStateOperations::OutputDefaultStateMembersHashToString(UReplicationSystem * ReplicationSystem,FStringBuilderBase & StringBuilder,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491167)

Комментарий исходника

```
Debug method to output the per member defaultstate hash
```

<a id="sym-1494230"></a>

## UE::Net::FReplicationStateOperations::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 109 · prototype

```
void UE::Net::FReplicationStateOperations::Serialize(FNetSerializationContext & Context,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491168)

Комментарий исходника

```
Serialize a Replication state from internal buffer to BitStream
```

<a id="sym-1494231"></a>

## UE::Net::FReplicationStateOperations::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 112 · prototype

```
void UE::Net::FReplicationStateOperations::Deserialize(FNetSerializationContext & Context,uint8 * RESTRICT DstInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491169)

Комментарий исходника

```
Deserialize Replication state from BitStream to internal buffer
```

<a id="sym-1494232"></a>

## UE::Net::FReplicationStateOperations::SerializeDelta

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 115 · prototype

```
void UE::Net::FReplicationStateOperations::SerializeDelta(FNetSerializationContext & Context,const uint8 * RESTRICT SrcInternalBuffer,const uint8 * RESTRICT PrevInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491170)

Комментарий исходника

```
Serialize a Replication state from internal buffer to BitStream
```

<a id="sym-1494233"></a>

## UE::Net::FReplicationStateOperations::DeserializeDelta

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 118 · prototype

```
void UE::Net::FReplicationStateOperations::DeserializeDelta(FNetSerializationContext & Context,uint8 * RESTRICT DstInternalBuffer,const uint8 * RESTRICT PrevInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491171)

Комментарий исходника

```
Deserialize Replication state from BitStream to internal buffer
```

<a id="sym-1494234"></a>

## UE::Net::FReplicationStateOperations::SerializeWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 121 · prototype

```
void UE::Net::FReplicationStateOperations::SerializeWithMask(FNetSerializationContext & Context,const FNetBitArrayView & ChangeMask,const uint32 ChangeMaskOffset,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491172)

Комментарий исходника

```
Serialize a Replication state from internal buffer to BitStream
```

<a id="sym-1494235"></a>

## UE::Net::FReplicationStateOperations::DeserializeWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 124 · prototype

```
void UE::Net::FReplicationStateOperations::DeserializeWithMask(FNetSerializationContext & Context,const FNetBitArrayView & ChangeMask,const uint32 ChangeMaskOffset,uint8 * RESTRICT DstInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491173)

Комментарий исходника

```
Deserialize Replication state from BitStream to internal buffer
```

<a id="sym-1494236"></a>

## UE::Net::FReplicationStateOperations::SerializeDeltaWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 127 · prototype

```
void UE::Net::FReplicationStateOperations::SerializeDeltaWithMask(FNetSerializationContext & Context,const FNetBitArrayView & ChangeMask,const uint32 ChangeMaskOffset,const uint8 * RESTRICT SrcInternalBuffer,const uint8 * RESTRICT PrevInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491174)

Комментарий исходника

```
Serialize a Replication state from internal buffer to BitStream
```

<a id="sym-1494237"></a>

## UE::Net::FReplicationStateOperations::DeserializeDeltaWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 130 · prototype

```
void UE::Net::FReplicationStateOperations::DeserializeDeltaWithMask(FNetSerializationContext & Context,const FNetBitArrayView & ChangeMask,const uint32 ChangeMaskOffset,uint8 * RESTRICT DstInternalBuffer,const uint8 * RESTRICT PrevInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491175)

Комментарий исходника

```
Deserialize Replication state from BitStream to internal buffer
```

<a id="sym-1494238"></a>

## UE::Net::FReplicationStateOperations::ApplyStruct

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 133 · prototype

```
void UE::Net::FReplicationStateOperations::ApplyStruct(FNetSerializationContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcExternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491176)

Комментарий исходника

```
Apply/copy state for a descriptor created for a struct.
```

<a id="sym-1494239"></a>

## UE::Net::FReplicationInstanceOperations::PollAndCopyPropertyData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 139 · prototype

```
bool UE::Net::FReplicationInstanceOperations::PollAndCopyPropertyData(const FReplicationInstanceProtocol * InstanceProtocol,EReplicationFragmentTraits ExcludeTraits,EReplicationFragmentPollFlags PollOptions=EReplicationFragmentPollFlags::PollAllState)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491177)

Комментарий исходника

```
Update all registered Fragments that updates dirtiness by polling, except for those with any of the ExcludeTraits. Returns true if a polled state is dirty.
```

<a id="sym-1494240"></a>

## UE::Net::FReplicationInstanceOperations::PollAndCopyPropertyData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 142 · prototype

```
bool UE::Net::FReplicationInstanceOperations::PollAndCopyPropertyData(const FReplicationInstanceProtocol * InstanceProtocol,EReplicationFragmentPollFlags PollOptions=EReplicationFragmentPollFlags::PollAllState)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491178)

Комментарий исходника

```
Update all registered Fragments that updates dirtiness by polling.  Returns true if a polled state is dirty.
```

<a id="sym-1494241"></a>

## UE::Net::FReplicationInstanceOperations::PollAndCopyObjectReferences

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 145 · prototype

```
bool UE::Net::FReplicationInstanceOperations::PollAndCopyObjectReferences(const FReplicationInstanceProtocol * InstanceProtocol,EReplicationFragmentTraits RequiredTraits,EReplicationFragmentPollFlags PollOptions=EReplicationFragmentPollFlags::None)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491179)

Комментарий исходника

```
Update object references in fragments that has object references and additional required traits. Returns true if a polled state is dirty.
```

<a id="sym-1494242"></a>

## UE::Net::FReplicationInstanceOperations::Quantize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 153 · prototype

```
void UE::Net::FReplicationInstanceOperations::Quantize(FNetSerializationContext & Context,uint8 * DstObjectStateBuffer,FNetBitStreamWriter * ChangeMaskWriter,const FReplicationInstanceProtocol * InstanceProtocol,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491180)

Комментарий исходника

```
Quantize the state for a replicated object with a given InstanceProtocol using the ReplicationProtocol. 
DstObjectStateBuffer needs to be in a valid state before calling this function.
Changemasks will be written to the ChangeMaskWriter. Dirtiness will not be reset.
@see ResetDirtiness
```

<a id="sym-1494243"></a>

## UE::Net::FReplicationInstanceOperations::QuantizeIfDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 162 · prototype

```
void UE::Net::FReplicationInstanceOperations::QuantizeIfDirty(FNetSerializationContext & Context,uint8 * DstObjectStateBuffer,FNetBitStreamWriter * ChangeMaskWriter,const FReplicationInstanceProtocol * InstanceProtocol,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491181)

Комментарий исходника

```
Quantize the state for a replicated object with a given InstanceProtocol using the ReplicationProtocol.
DstObjectStateBuffer needs to be in a valid state before calling this function.
Changemasks will be written to the ChangeMaskWriter. Dirtiness will not be reset.
This variant will only Quantize States marked as dirty
@see ResetDirtiness
```

<a id="sym-1494244"></a>

## UE::Net::FReplicationInstanceOperations::ResetDirtiness

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 165 · prototype

```
void UE::Net::FReplicationInstanceOperations::ResetDirtiness(const FReplicationInstanceProtocol * InstanceProtocol,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491182)

Комментарий исходника

```
Resets dirty tracking stored with the protocol, such as changemasks and init state dirtiness.
```

<a id="sym-1494245"></a>

## UE::Net::FReplicationInstanceOperations::DequantizeAndApply

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 168 · prototype

```
void UE::Net::FReplicationInstanceOperations::DequantizeAndApply(FNetSerializationContext & Context,const FDequantizeAndApplyParameters & Parameters)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491183)

Комментарий исходника

```
Dequantize the state for a replicated object with a given protocol. Data will be pushed out by using the ReplicationFragments.
```

<a id="sym-1494246"></a>

## UE::Net::FReplicationInstanceOperations::DequantizeAndApply

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 171 · prototype

```
void UE::Net::FReplicationInstanceOperations::DequantizeAndApply(FNetSerializationContext & Context,FMemStackBase & InAllocator,const uint32 * ChangeMaskData,const FReplicationInstanceProtocol * InstanceProtocol,const uint8 * SrcObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491184)

Комментарий исходника

```
Dequantize the state for a replicated object with a given protocol. Data will be pushed out by using the ReplicationFragments.
```

<a id="sym-1494247"></a>

## UE::Net::FReplicationInstanceOperations::OutputInternalStateToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 174 · prototype

```
void UE::Net::FReplicationInstanceOperations::OutputInternalStateToString(FNetSerializationContext & Context,FStringBuilderBase & StringBuilder,const uint32 * ChangeMaskData,const uint8 * SrcInternalObjectStateBuffer,const FReplicationInstanceProtocol * InstanceProtocol,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491186)

Комментарий исходника

```
Dequantize the state for a replicated object with a given protocol and output the state to string.
```

<a id="sym-1494248"></a>

## UE::Net::FReplicationInstanceOperations::OutputInternalDefaultStateToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 177 · prototype

```
void UE::Net::FReplicationInstanceOperations::OutputInternalDefaultStateToString(FNetSerializationContext & NetSerializationContext,FStringBuilderBase & StringBuilder,const FReplicationFragments & Fragments)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491188)

Комментарий исходника

```
Dequantize the default state for a replicated object with a given protocol and output the state to string.
```

<a id="sym-1494249"></a>

## UE::Net::FReplicationInstanceOperations::OutputInternalDefaultStateMemberHashesToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 180 · prototype

```
void UE::Net::FReplicationInstanceOperations::OutputInternalDefaultStateMemberHashesToString(UReplicationSystem * ReplicationSystem,FStringBuilderBase & StringBuilder,const FReplicationFragments & Fragments)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491187)

Комментарий исходника

```
Serialize and output per member default state hashes to string.
```

<a id="sym-1494250"></a>

## UE::Net::FReplicationInstanceOperations::BuildInternalDefaultState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 183 · prototype

```
void UE::Net::FReplicationInstanceOperations::BuildInternalDefaultState(UReplicationSystem * ReplicationSystem,const FReplicationFragments & Fragments,Private::FDebugCDOState & OutState)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491190)

Комментарий исходника

```
Build structured per-member default state hashes for all fragments.
```

<a id="sym-1494251"></a>

## UE::Net::FReplicationInstanceOperations::SerializeInternalDefaultState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 186 · prototype

```
TArray<uint8> UE::Net::FReplicationInstanceOperations::SerializeInternalDefaultState(Private::FDebugCDOState & State)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491191)

Комментарий исходника

```
Serialize a structured CDO state to a byte array.
```

<a id="sym-1494252"></a>

## UE::Net::FReplicationInstanceOperations::DeserializeInternalDefaultState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 189 · prototype

```
bool UE::Net::FReplicationInstanceOperations::DeserializeInternalDefaultState(const TArray<uint8> & Bytes,Private::FDebugCDOState & OutState)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491192)

Комментарий исходника

```
Deserialize a structured CDO state from a byte array. Returns false on error.
```

<a id="sym-1494253"></a>

## UE::Net::FReplicationInstanceOperations::DiffAndLogInternalDefaultState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 192 · prototype

```
void UE::Net::FReplicationInstanceOperations::DiffAndLogInternalDefaultState(const Private::FDebugCDOState & ClientState,const Private::FDebugCDOState & ServerState)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491195)

Комментарий исходника

```
Diff two structured CDO states and log differences.
```

<a id="sym-1494254"></a>

## UE::Net::FReplicationProtocolOperations::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 198 · prototype

```
void UE::Net::FReplicationProtocolOperations::Serialize(FNetSerializationContext & Context,const uint8 * RESTRICT SrcObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491185)

Комментарий исходника

```
Serialize the state for a full NetObject to BitStream
```

<a id="sym-1494255"></a>

## UE::Net::FReplicationProtocolOperations::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 201 · prototype

```
void UE::Net::FReplicationProtocolOperations::Deserialize(FNetSerializationContext & Context,uint8 * RESTRICT DstObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491196)

Комментарий исходника

```
Deserialize the state of a NetObject from a BitStream to a ObjectStateBuffer large enough to fit all data
```

<a id="sym-1494256"></a>

## UE::Net::FReplicationProtocolOperations::SerializeWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 204 · prototype

```
void UE::Net::FReplicationProtocolOperations::SerializeWithMask(FNetSerializationContext & Context,const uint32 * ChangeMaskData,const uint8 * RESTRICT SrcObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491197)

Комментарий исходника

```
Serialize the state of all dirty members a NetObject and changemask to Bitstream
```

<a id="sym-1494257"></a>

## UE::Net::FReplicationProtocolOperations::DeserializeWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 207 · prototype

```
void UE::Net::FReplicationProtocolOperations::DeserializeWithMask(FNetSerializationContext & Context,uint32 * DstChangeMaskData,uint8 * RESTRICT DstObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491198)

Комментарий исходника

```
Deserialize changemask and the state of an object from a BitStream to a ObjectStateBuffer large enough to fit all data
```

<a id="sym-1494258"></a>

## UE::Net::FReplicationProtocolOperations::IsEqualQuantizedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 210 · prototype

```
bool UE::Net::FReplicationProtocolOperations::IsEqualQuantizedState(FNetSerializationContext & Context,const uint8 * RESTRICT Source0,const uint8 * RESTRICT Source1,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491205)

Комментарий исходника

```
Compare two quantized states and return whether they're equal or not.
```

<a id="sym-1494259"></a>

## UE::Net::FReplicationProtocolOperations::FreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 213 · prototype

```
void UE::Net::FReplicationProtocolOperations::FreeDynamicState(FNetSerializationContext & Context,uint8 * RESTRICT SrcObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491199)

Комментарий исходника

```
Free dynamic state for the entire protocol.
```

<a id="sym-1494260"></a>

## UE::Net::FReplicationProtocolOperations::InitializeFromDefaultState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 216 · prototype

```
void UE::Net::FReplicationProtocolOperations::InitializeFromDefaultState(FNetSerializationContext & Context,uint8 * RESTRICT StateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491204)

Комментарий исходника

```
Initialize from default state
```

<a id="sym-1494261"></a>

## UE::Net::FReplicationProtocolOperations::SerializeInitialStateWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 219 · prototype

```
void UE::Net::FReplicationProtocolOperations::SerializeInitialStateWithMask(FNetSerializationContext & Context,const uint32 * ChangeMaskData,const uint8 * RESTRICT SrcObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491200)

Комментарий исходника

```
Serialize the initial state of all dirty members a NetObject and changemask to a Bitstream, delta compressed against the default state.
```

<a id="sym-1494262"></a>

## UE::Net::FReplicationProtocolOperations::DeserializeInitialStateWithMask

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 222 · prototype

```
void UE::Net::FReplicationProtocolOperations::DeserializeInitialStateWithMask(FNetSerializationContext & Context,uint32 * DstChangeMaskData,uint8 * RESTRICT DstObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491201)

Комментарий исходника

```
Deserialize changemask and the state of an object from a BitStream to an ObjectStateBuffer large enough to fit all data delta compressed against default state.
```

<a id="sym-1494263"></a>

## UE::Net::FReplicationProtocolOperations::SerializeWithMaskDelta

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 225 · prototype

```
void UE::Net::FReplicationProtocolOperations::SerializeWithMaskDelta(FNetSerializationContext & Context,const uint32 * ChangeMaskData,const uint8 * RESTRICT SrcObjectStateBuffer,const uint8 * RESTRICT PrevObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491202)

Комментарий исходника

```
Serialize the state of all dirty members of an object and changemask to a Bitstream, delta compressed against the PrevObjectStateBuffer.
```

<a id="sym-1494264"></a>

## UE::Net::FReplicationProtocolOperations::DeserializeWithMaskDelta

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationOperations.h, строка 228 · prototype

```
void UE::Net::FReplicationProtocolOperations::DeserializeWithMaskDelta(FNetSerializationContext & Context,uint32 * DstChangeMaskData,uint8 * RESTRICT DstObjectStateBuffer,const uint8 * RESTRICT PrevObjectStateBuffer,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491203)

Комментарий исходника

```
Deserialize changemask and the state of an object from a BitStream to an ObjectStateBuffer large enough to fit all data, delta compressed against the PrevObjectStateBuffer.
```

<a id="sym-1494265"></a>

## UReplicationSystem::GetId

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 214 · function

```
uint32 UReplicationSystem::GetId() const
```

AST · строки 214–214

```
214 Возвращает Id
```

<a id="sym-1494266"></a>

## UReplicationSystem::GetMaxConnectionCount

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 217 · prototype

```
uint32 UReplicationSystem::GetMaxConnectionCount() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491571)

Комментарий исходника

```
@return The Max number of connections that is supported.
```

<a id="sym-1494267"></a>

## UReplicationSystem::IsServer

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 220 · function

```
bool UReplicationSystem::IsServer() const
```

AST · строки 220–220

```
220 Возвращает bIsServer
```

<a id="sym-1494268"></a>

## UReplicationSystem::AllowExecuteRPC

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 222 · function

```
bool UReplicationSystem::AllowExecuteRPC() const
```

AST · строки 222–222

```
222 Возвращает bAllowExecuteRPC
```

<a id="sym-1494269"></a>

## UReplicationSystem::AllowExecuteRepNotify

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 223 · function

```
bool UReplicationSystem::AllowExecuteRepNotify() const
```

AST · строки 223–223

```
223 Возвращает bAllowExecuteRepNotify
```

<a id="sym-1494270"></a>

## UReplicationSystem::AlwaysSwapRolesOnReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 224 · function

```
bool UReplicationSystem::AlwaysSwapRolesOnReplication() const
```

AST · строки 224–224

```
224 Возвращает bAlwaysSwapRolesOnReplication
```

<a id="sym-1494271"></a>

## UReplicationSystem::GetProxyType

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 226 · function

```
UE::Net::EProxyType UReplicationSystem::GetProxyType() const
```

AST · строки 226–226

```
226 Возвращает ProxyType
```

<a id="sym-1494272"></a>

## UReplicationSystem::AllowObjectReplication

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 229 · function

```
bool UReplicationSystem::AllowObjectReplication()
```

AST · строки 229–229

```
229 Возвращает bAllowObjectReplication
```

<a id="sym-1494273"></a>

## UReplicationSystem::IsUsingRemoteObjectReferences

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 232 · prototype

```
bool UReplicationSystem::IsUsingRemoteObjectReferences() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491582)

Комментарий исходника

```
When using remote objects with UE_WITH_REMOTE_OBJECT_HANDLE, whether or not TObjectPtr or TWeakObjectPtr properties should be serialized as FRemoteObjectReferences
```

<a id="sym-1494274"></a>

## UReplicationSystem::NetUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 238 · prototype

```
void UReplicationSystem::NetUpdate(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491485)

Комментарий исходника

```
Update all internal systems, such as filtering, dirty tracking, prioritization, etc.
Also copies all replicated data into the internal Iris protocols so they are ready to be sent to clients
```

<a id="sym-1494275"></a>

## UReplicationSystem::TickPostReceive

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 244 · prototype

```
void UReplicationSystem::TickPostReceive()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491486)

Комментарий исходника

```
Tick replication system after parsing all received data.
Used to check if immediate RPCs need to be sent before the rest of the engine is ticked
```

<a id="sym-1494276"></a>

## UReplicationSystem::PreReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 247 · prototype

```
void UReplicationSystem::PreReceiveUpdate()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491490)

Комментарий исходника

```
Callback triggered before connections start processing their received data
```

<a id="sym-1494277"></a>

## UReplicationSystem::PostReceiveUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 250 · prototype

```
void UReplicationSystem::PostReceiveUpdate()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491491)

Комментарий исходника

```
Callback triggered after the connections processed all received data
```

<a id="sym-1494278"></a>

## UReplicationSystem::SendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 258 · prototype

```
void UReplicationSystem::SendUpdate(TFunctionRef<void (TArrayView<uint32>)> SendFunction)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491487)

Комментарий исходника

```
SendUpdate is currently more of a placeholder for a future where the ReplicationSystem itself is responsible for
the low level protocol and sending, rather than having the DataStreamChannel write data when ticked
@see UDataStreamChannel.
@param SendFunction, Function taking an array of ConnectionId`s that has data to send
```

<a id="sym-1494279"></a>

## UReplicationSystem::PostSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 263 · prototype

```
void UReplicationSystem::PostSendUpdate()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491489)

Комментарий исходника

```
Cleanup temporaries and prepare for the next send update.
```

<a id="sym-1494280"></a>

## UReplicationSystem::AddConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 270 · prototype

```
void UReplicationSystem::AddConnection(uint32 ConnectionId,UE::Net::ENetConnectionTraits NetConnectionTraits={})
```

[Разбор связанной реализации](symbols-1492.md#sym-1491498)

Комментарий исходника

```
Notify that a connection was added.
@param ConnectionId The ID of the added connection. Must not collide with an existing ID. Must be <= the maximum number of connections.
@param NetConnectionTraits Traits of the connection being added.
```

<a id="sym-1494281"></a>

## UReplicationSystem::RemoveConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 276 · prototype

```
void UReplicationSystem::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491499)

Комментарий исходника

```
Notify that a connection was removed.
@param ConnectionId The ID of the removed connection. Must have previously been added.
```

<a id="sym-1494282"></a>

## UReplicationSystem::HasConnectionWithAnyTraits

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 283 · prototype

```
bool UReplicationSystem::HasConnectionWithAnyTraits(UE::Net::ENetConnectionTraits NetConnectionTraits) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491500)

Комментарий исходника

```
Query whether there's a connection with any of the supplied traits. 
@param NetConnectionTraits The sought after traits of a connection. If UE::Net::ENetConnectionTraits::None is specified it will match all connections.
@return true if a connection exists with the sought after traits.
```

<a id="sym-1494283"></a>

## UReplicationSystem::IsValidConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 290 · prototype

```
bool UReplicationSystem::IsValidConnection(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491501)

Комментарий исходника

```
Verify if a connection is valid, that is has been added to the system.
@param ConnectionId The ID of the connection to check for validness.
@return Whether the connection is valid.
```

<a id="sym-1494284"></a>

## UReplicationSystem::SetConnectionGracefullyClosing

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 297 · prototype

```
void UReplicationSystem::SetConnectionGracefullyClosing(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491502)

Комментарий исходника

```
Sets a connection as gracefully closing, where it will flush all pending reliable data
before completely shutting down.
@param ConnectionId The ID of the connection that's closing.
```

<a id="sym-1494285"></a>

## UReplicationSystem::SetReplicationEnabledForConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 304 · prototype

```
void UReplicationSystem::SetReplicationEnabledForConnection(uint32 ConnectionId,bool bReplicationEnabled)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491503)

Комментарий исходника

```
Enable or disable the ReplicationDataStream to transmit data for a particular connection.
@param ConnectionId The ID of the connection to enable or disable object replication for.
@param bReplicationEnabled Whether to enable or disable object replication.
```

<a id="sym-1494286"></a>

## UReplicationSystem::IsReplicationEnabledForConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 311 · prototype

```
bool UReplicationSystem::IsReplicationEnabledForConnection(uint32 ConnectionId) const
```

Комментарий исходника

```
Check whether object replication is enabled for a particular connection.
@param ConnectionId The ID of the connection to check if object replication is enabled for.
@return Whether object replication is enabled for the connection.
```

<a id="sym-1494287"></a>

## UReplicationSystem::SetReplicationView

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 324 · prototype

```
void UReplicationSystem::SetReplicationView(uint32 ConnectionId,const UE::Net::FReplicationView & View)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491504)

Комментарий исходника

```
Set view information for a connection. The views are used by some prioritizers, typically to make
objects closer to any of the view positions higher priority and thus more likely to replicate
on a given frame. The information will persist until the next call. This is normally handled by
a NetDriver.
@param ConnectionId The ID of the connection to set the view information for.
@param View The view information for the connection and its subconnections.
@see UNetDriver::UpdateReplicationViews
```

<a id="sym-1494288"></a>

## UReplicationSystem::SetStaticPriority

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 333 · prototype

```
void UReplicationSystem::SetStaticPriority(FNetRefHandle Handle,float Priority)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491505)

Комментарий исходника

```
Sets a fixed priority for a replicated object which will be used until the next call to SetStaticPriority or SetPrioritizer.
An object which never gets a call to either SetPrioritizer or SetStaticPriority will have a priority of 1.0.
@param Handle Which object to set the priority for.
@param Priority A value >= 0. 1.0 means the object will be considered for replication every frame, if it has updated replicated properties.
@see SetPrioritizer
```

<a id="sym-1494289"></a>

## UReplicationSystem::SetPrioritizer

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 346 · prototype

```
bool UReplicationSystem::SetPrioritizer(FNetRefHandle Handle,UE::Net::FNetObjectPrioritizerHandle PrioritizerHandle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491506)

Комментарий исходника

```
Sets a prioritizer for a replicated object which will be used until the next call to SetPrioritizer or SetStaticPriority.
An object which never gets a call to either SetPrioritizer or SetStaticPriority will have a priority of 1.0.
@param Handle A valid handle to an object.
@param PrioritizerHandle A valid handle to a prioritizer, retrieved via a call to GetPrioritizer, or DefaultSpatialNetObjectPrioritizerHandle.
@return true if the prioritizer was successfully set and false if it was not. It can fail for various reasons,
such as the prioritizer not supporting the object in question for implementation defined reasons. If the function fails 
the prioritization of the object is unspecified, it could be using a previous prioritizer or get a default static priority.
@see GetPrioritizerHandle
@see SetStaticPriority
```

<a id="sym-1494290"></a>

## UReplicationSystem::GetPrioritizerHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 357 · prototype

```
UE::Net::FNetObjectPrioritizerHandle UReplicationSystem::GetPrioritizerHandle(const FName PrioritizerName) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491507)

Комментарий исходника

```
Gets the handle for a prioritizer with a given name. The handle can be used in subsequent calls to SetPrioritizer.
@param PrioritizerName The name of the prioritizer. Names of valid prioritizers are configured in UNetObjectPrioritizerDefinitions.
@return A valid handle if a prioritizer with the given name has been successfully created in this system or InvalidNetObjectPrioritizerHandle
if not.
@see SetPrioritizer
@see UNetObjectPrioritizerDefinitions
```

<a id="sym-1494291"></a>

## UReplicationSystem::GetPrioritizer

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 366 · prototype

```
UNetObjectPrioritizer * UReplicationSystem::GetPrioritizer(const FName PrioritizerName) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491508)

Комментарий исходника

```
Gets the prioritizer with a given name. Can be useful for special initialization for a custom prioritizer.
@param PrioritizerName The name of the prioritizer. Names of valid filters are configured in UNetObjectPrioritizerDefinitions.
@return A pointer to the filter if it exists, nullptr if not.
@see UNetObjectPrioritizerDefinitions
```

<a id="sym-1494292"></a>

## UReplicationSystem::GetDataStream

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 374 · prototype

```
UDataStream * UReplicationSystem::GetDataStream(uint32 ConnectionId,FName Name)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491515)

Комментарий исходника

```
Get DataStream with the provided Name
@param Name The name of the DataStream. Names of valid DataStream are configured in UDataStreamDefinitions.
@return A pointer to the DataStream if it exists
@see UDataStreamDefinitions
```

<a id="sym-1494293"></a>

## UReplicationSystem::GetDataStream

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 377 · prototype

```
const UDataStream * UReplicationSystem::GetDataStream(uint32 ConnectionId,FName Name) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491516)

Комментарий исходника

```
Const version of GetDataStream
```

<a id="sym-1494294"></a>

## UReplicationSystem::IsKnownDataStreamDefinition

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 380 · prototype

```
bool UReplicationSystem::IsKnownDataStreamDefinition(FName Name) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491513)

Комментарий исходника

```
Returns true if there exists a DataStreamDefinition for the provided Name
```

<a id="sym-1494295"></a>

## UReplicationSystem::OpenDataStream

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 388 · prototype

```
UDataStream * UReplicationSystem::OpenDataStream(uint32 ConnectionId,FName Name)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491514)

Комментарий исходника

```
Request DataStream to be created/opened for the given ConnectionId. NOTE: This only applies to DataStreams that are flagged with bDynamicCreate in the DataStreamDefinition
@param Name The name of the DataStream. Names of valid DataStream are configured in UDataStreamDefinitions.
@return A pointer to the DataStream if successfully opened or already existed.
@see UDataStreamDefinitions
```

<a id="sym-1494296"></a>

## UReplicationSystem::CloseDataStream

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 395 · prototype

```
void UReplicationSystem::CloseDataStream(uint32 ConnectionId,FName Name)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491518)

Комментарий исходника

```
Initiate close of DataStream for the given ConnectionId. NOTE: This only applies to DataStreams that are flagged with bDynamicCreate in the DataStreamDefinition
@param Name The name of the DataStream. Names of valid DataStream are configured in UDataStreamDefinitions.
@see UDataStreamDefinitions
```

<a id="sym-1494297"></a>

## UReplicationSystem::RegisterNetBlobHandler

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 406 · prototype

```
bool UReplicationSystem::RegisterNetBlobHandler(UNetBlobHandler * Handler)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491512)

Комментарий исходника

```
Registers a NetBlobHandler so that its NetBlob type can be sent and received. The user must be sure to keep the handler valid
for the lifetime of the ReplicationSystem. The handler class must have been configured in UNetBlobHandlerDefinitions in order
for the call to succeed. Only one instance per class is allowed to be registered.
@param Handler The UNetBlobHandler to register.
@return Whether the handler was successfully registered or not.
```

<a id="sym-1494298"></a>

## UReplicationSystem::QueueNetObjectAttachment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 415 · prototype

```
bool UReplicationSystem::QueueNetObjectAttachment(uint32 ConnectionId,const UE::Net::FNetObjectReference & TargetRef,const TRefCountPtr<UE::Net::FNetObjectAttachment> & Attachment)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491519)

Комментарий исходника

```
Queue an attachment for replication with an object. The attachment will be sent when the target is scheduled for replication.
@param ConnectionId A valid connection ID. Only this connection will receive the attachment.
@param TargetRef A valid FNetObjectReference representing object to replicate the attachment with.
@param Attachment The attachment to replicate. Note that the attachment's NetObjectReference will be modified based on TargetRef.
@return Whether the attachment was properly queued or not.
```

<a id="sym-1494299"></a>

## UReplicationSystem::SendRPC

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 426 · prototype

```
bool UReplicationSystem::SendRPC(const UObject * RootObject,const UObject * SubObject,const UFunction * Function,const void * Parameters)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491520)

Комментарий исходника

```
Multicast an RPC targeting a object/subobject. 
@param RootObject A valid Owner/Actor. If no subobject is specified the function is called on the root object on the remote side.
@param SubObject Optional subobject on whom the function is called on the remote side.
@param Function The function to call.
@param Parameters The function parameters.

@return Whether the RPC was successfully queued for replication or not.
```

<a id="sym-1494300"></a>

## UReplicationSystem::SendRPC

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 438 · prototype

```
bool UReplicationSystem::SendRPC(uint32 ConnectionId,const UObject * RootObject,const UObject * SubObject,const UFunction * Function,const void * Parameters)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491521)

Комментарий исходника

```
Unicast an RPC targeting a object/subobject.
@param ConnectionId A valid connection ID. Only this connection will receive the RPC.
@param RootObject A valid Owner/Actor. If no subobject is specified the function is called on the root object on the remote side.
@param SubObject Optional subobject on whom the function is called on the remote side.
@param Function The function to call.
@param Parameters The function parameters.

@return Whether the RPC was successfully queued for replication or not.
```

<a id="sym-1494301"></a>

## UReplicationSystem::SetRPCSendPolicyFlags

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 446 · prototype

```
bool UReplicationSystem::SetRPCSendPolicyFlags(const UFunction * Function,UE::Net::ENetObjectAttachmentSendPolicyFlags SendFlags)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491522)

Комментарий исходника

```
Set the policy flags for an RPC identified by its function
@param Function a pointer to a valid function identifying the RPC
@param SendFlags the ENetObjectAttachmentSendPolicyFlags to set for the RPC
@return Whether the specified SendFlags is valid for the specific RPC
```

<a id="sym-1494302"></a>

## UReplicationSystem::ResetRPCSendPolicyFlags

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 449 · prototype

```
void UReplicationSystem::ResetRPCSendPolicyFlags()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491523)

Комментарий исходника

```
Resets all set RPCSendPolicy flags
```

<a id="sym-1494303"></a>

## UReplicationSystem::GetReplicationBridge

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 452 · prototype

```
UObjectReplicationBridge * UReplicationSystem::GetReplicationBridge() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491528)

Комментарий исходника

```
@return The UObjectReplicationBridge that was passed with the system creation parameters.
```

<a id="sym-1494304"></a>

## UReplicationSystem::GetReplicationBridgeAs

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 456 · function

```
T * UReplicationSystem::GetReplicationBridgeAs() const
```

AST · строки 456–456

```
456 Возвращает Cast<T>(GetReplicationBridge())
```

<a id="sym-1494305"></a>

## UReplicationSystem::GetNetTokenStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 462 · prototype

```
UE::Net::FNetTokenStore * UReplicationSystem::GetNetTokenStore()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491510)

Комментарий исходника

```
@return The Net token store.
@see UE::Net::FNetTokenStore
```

<a id="sym-1494306"></a>

## UReplicationSystem::GetNetTokenStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 468 · prototype

```
const UE::Net::FNetTokenStore * UReplicationSystem::GetNetTokenStore() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491509)

Комментарий исходника

```
@return A const version of the NetTokenStore.
@see UE::Net::FNetTokenStore
```

<a id="sym-1494307"></a>

## UReplicationSystem::GetNetTokenResolveContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 474 · prototype

```
UE::Net::FNetTokenResolveContext UReplicationSystem::GetNetTokenResolveContext(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491511)

Комментарий исходника

```
Get NetTokenResolveContext resolve NetTokens
@see UE::Net::FNetTokenStore
```

<a id="sym-1494308"></a>

## UReplicationSystem::IsNetRefHandleAssigned

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 482 · prototype

```
bool UReplicationSystem::IsNetRefHandleAssigned(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491529)

Комментарий исходника

```
Check whether a FNetRefHandle is still associated with a replicated object.
An handle can be valid but reference an object that doesn't exist locally.
@param Handle The handle check.
@return true if the handle is assigned, false if not.
```

<a id="sym-1494309"></a>

## UReplicationSystem::GetReplicationProtocol

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 489 · prototype

```
const UE::Net::FReplicationProtocol * UReplicationSystem::GetReplicationProtocol(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491530)

Комментарий исходника

```
Get the ReplicationProtocol for a handle.
@param Handle The handle to retrieve the protocol for.
@return A valid pointer to the protocol if the handle is valid, nullptr if not.
```

<a id="sym-1494310"></a>

## UReplicationSystem::GetDebugName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 496 · prototype

```
const UE::Net::FNetDebugName * UReplicationSystem::GetDebugName(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491531)

Комментарий исходника

```
Get the DebugName associated with a handle.
@param Handle The handle to retrieve the DebugName for
@return DebugName if the handle is valid, otherwise nullptr.
```

<a id="sym-1494311"></a>

## UReplicationSystem::CreateGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 508 · prototype

```
FNetObjectGroupHandle UReplicationSystem::CreateGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491544)

Комментарий исходника

```
Create a group which can be used to logically group objects together. The group must be
destroyed when it's not needed anymore.
Groups can be used to setup filtering rules on it's members.
@param GroupName An unique name to identify the group. Passing NAME_None will assign it an autogenerated name
@return A handle to the group, or InvalidNetObjectGroupHandle if no more groups could be created.
@see DestroyGroup
```

<a id="sym-1494312"></a>

## UReplicationSystem::DestroyGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 514 · prototype

```
void UReplicationSystem::DestroyGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491550)

Комментарий исходника

```
Destroy a group.
@see CreateGroup
```

<a id="sym-1494313"></a>

## UReplicationSystem::FindGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 520 · prototype

```
FNetObjectGroupHandle UReplicationSystem::FindGroup(FName GroupName) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491551)

Комментарий исходника

```
Return the handle to a group identified by the given name
@return A valid handle if the name is used by an existing group or InvalidNetObjectGroupHandle if no groups is found
```

<a id="sym-1494314"></a>

## UReplicationSystem::AddToGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 527 · prototype

```
void UReplicationSystem::AddToGroup(FNetObjectGroupHandle GroupHandle,FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491545)

Комментарий исходника

```
Add an object to a group.
@param GroupHandle A valid group handle.
@param Handle A valid handle to an object.
```

<a id="sym-1494315"></a>

## UReplicationSystem::RemoveFromGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 534 · prototype

```
void UReplicationSystem::RemoveFromGroup(FNetObjectGroupHandle GroupHandle,FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491546)

Комментарий исходника

```
Removes an object from a group.
@param GroupHandle A valid group handle.
@param Handle A valid handle to an object.
```

<a id="sym-1494316"></a>

## UReplicationSystem::RemoveFromAllGroups

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 540 · prototype

```
void UReplicationSystem::RemoveFromAllGroups(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491547)

Комментарий исходника

```
Removes an object from all groups it's part of.
@param Handle A valid handle to an object.
```

<a id="sym-1494317"></a>

## UReplicationSystem::IsInGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 548 · prototype

```
bool UReplicationSystem::IsInGroup(FNetObjectGroupHandle GroupHandle,FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491548)

Комментарий исходника

```
Check whether an objects belongs to a particular group or not.
@param GroupHandle A valid group handle.
@param Handle A valid handle to an object.
@return true if both handles are valid and the object belongs to the group, false otherwise.
```

<a id="sym-1494318"></a>

## UReplicationSystem::IsValidGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 555 · prototype

```
bool UReplicationSystem::IsValidGroup(FNetObjectGroupHandle GroupHandle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491549)

Комментарий исходника

```
Check if a group handle is valid.
@param GroupHandle A group handle.
@return true if the group is valid, false if not.
```

<a id="sym-1494319"></a>

## UReplicationSystem::GetNotReplicatedNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 558 · prototype

```
FNetObjectGroupHandle UReplicationSystem::GetNotReplicatedNetObjectGroup() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491552)

Комментарий исходника

```
Special group, root objects assigned to this group will be filtered out for all connections
```

<a id="sym-1494320"></a>

## UReplicationSystem::GetAsyncStopReplicationNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 561 · prototype

```
FNetObjectGroupHandle UReplicationSystem::GetAsyncStopReplicationNetObjectGroup() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491553)

Комментарий исходника

```
Special group, used for async stop replication
```

<a id="sym-1494321"></a>

## UReplicationSystem::GetNetGroupOwnerNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 564 · prototype

```
FNetObjectGroupHandle UReplicationSystem::GetNetGroupOwnerNetObjectGroup() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491554)

Комментарий исходника

```
Special group, SubObjects assigned to this group will replicate to owner of RootParent
```

<a id="sym-1494322"></a>

## UReplicationSystem::GetNetGroupReplayNetObjectGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 567 · prototype

```
FNetObjectGroupHandle UReplicationSystem::GetNetGroupReplayNetObjectGroup() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491555)

Комментарий исходника

```
Special group, SubObjects assigned to this group will replicate if replay netconditions is met
```

<a id="sym-1494323"></a>

## UReplicationSystem::CreateFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 590 · prototype

```
TWeakObjectPtr<UNetObjectFilter> UReplicationSystem::CreateFilter(const FNetObjectFilterDefinition & Definition)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491532)

Комментарий исходника

```
Create a filter at runtime.

Definition.FilterName must be unique.

Rather than explicitly creating filters at runtime, they can be specified in config files and instantiated automatically by the network
system. See https://dev.epicgames.com/documentation/en-us/unreal-engine/iris-filtering-in-unreal-engine#dynamic-filter-configuration .

If .ini configuration applies to the filter or its use, call UObjectReplicationBridge::ReloadConfig() after creating the filter to apply that
config.

The filter is owned by the replication system, but can be accessed via the returned weak pointer.

The filter can be destroyed later via DestroyFilter().

@param Definition Filter definition (class, config).

@return Weak pointer to filter instance, or nullptr.
```

<a id="sym-1494324"></a>

## UReplicationSystem::DestroyFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 599 · prototype

```
void UReplicationSystem::DestroyFilter(const FName Name)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491533)

Комментарий исходника

```
Destroy a filter.

Should only be used on filters created at runtime by calls to CreateFilter().

Any objects still assigned to the filter are unassigned.
```

<a id="sym-1494325"></a>

## UReplicationSystem::SetOwningNetConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 607 · prototype

```
void UReplicationSystem::SetOwningNetConnection(FNetRefHandle Handle,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491534)

Комментарий исходника

```
Sets the owning connection of an object. This can determine which properties are replicated 
to which connections or affect filtering such that the object is only replicated to the owning connection.
@param Handle A valid handle to an object.
@param ConnectionId A valid connection ID to be set as the owner.
```

<a id="sym-1494326"></a>

## UReplicationSystem::GetOwningNetConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 613 · prototype

```
uint32 UReplicationSystem::GetOwningNetConnection(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491535)

Комментарий исходника

```
Get the owning net connection for an object.
@see SetOwningNetConnection
```

<a id="sym-1494327"></a>

## UReplicationSystem::SetFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 631 · prototype

```
bool UReplicationSystem::SetFilter(FNetRefHandle Handle,UE::Net::FNetObjectFilterHandle FilterHandle,FName FilterConfigProfile=NAME_None)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491536)

Комментарий исходника

```
Sets a filter for a replicated object which will be used until the next call to SetFilter.
Filters are used prevent objects from being replicated to certain connections. An object that is filtered
out will cause the object to be destroyed on the remote side.

@param Handle A valid handle to an object.
@param FilterHandle A valid handle to a filter, retrieved via a call to GetFilter or one of the two special handles
	  InvalidNetObjectFilterHandle to clear filtering or ToOwnerFilterHandle for owner filtering.
@param FilterConfigProfile Optional name of a specialized profile to use as the object's configuration. When none filters are expected to use default settings.

@return true if the filter was successfully set and false if it was not. It can fail for various reasons,
such as the filter not supporting the object in question for implementation defined reasons. If the function fails
the filter of the object is unspecified, it could be using a previous filter or use no filtering.

@see GetFilterHandle
```

<a id="sym-1494328"></a>

## UReplicationSystem::GetFilterHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 641 · prototype

```
UE::Net::FNetObjectFilterHandle UReplicationSystem::GetFilterHandle(const FName FilterName) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491537)

Комментарий исходника

```
Gets the handle for a filter with a given name. The handle can be used in subsequent calls to SetFilter.
@param Handle A valid handle to an object.
@param FilterName The name of the filter. Names of valid filters are configured in UNetObjectFilterDefinitions.
@return A valid handle if a filter with the given name has been successfully created in this system or InvalidNetObjectFilterHandle if not.
@see SetFilter
@see UNetObjectFilterDefinitions
```

<a id="sym-1494329"></a>

## UReplicationSystem::GetFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 649 · prototype

```
UNetObjectFilter * UReplicationSystem::GetFilter(const FName FilterName) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491538)

Комментарий исходника

```
Gets the filter with a given name.
@param FilterName The name of the filter. Names of valid filters are configured in UNetObjectFilterDefinitions.
@return A pointer to the filter if it exists, nullptr if not.
@see UNetObjectFilterDefinitions
```

<a id="sym-1494330"></a>

## UReplicationSystem::GetFilterName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 654 · prototype

```
FName UReplicationSystem::GetFilterName(UE::Net::FNetObjectFilterHandle Filter) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491539)

Комментарий исходника

```
Returns the name of the filter associated to this handle.
```

<a id="sym-1494331"></a>

## UReplicationSystem::AddExclusionFilterGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 668 · prototype

```
bool UReplicationSystem::AddExclusionFilterGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491556)

Комментарий исходника

```
Add a group to the filtering system. This group is used only for filtering out objects. Exclusion groups are processed before dynamic filters, those implemented by UNetObjectFilter. 
By default an exclusion group disallows replication for all objects in it. Use SetGroupFilterStatus to change the behavior.
@note A group can only be either an exclusion group or an inclusion group, not both at the same time.
@param GroupHandle A valid handle to a group.
@see CreateGroup
@see AddInclusionFilterGroup
@see SetGroupFilterStatus
@return true if the group was successfully added as an exclusion group, false in all other cases such as being an invalid group, reserved group or used as an inclusion filter.
```

<a id="sym-1494332"></a>

## UReplicationSystem::AddInclusionFilterGroup

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 682 · prototype

```
bool UReplicationSystem::AddInclusionFilterGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491557)

Комментарий исходника

```
Add a group to the filtering system. This group is used only for allowing replication of objects. Inclusion groups are processed after dynamic filters, those implemented by UNetObjectFilter. 
Inclusion groups are used to allow overriding the effect of dynamic filtering which can be useful to always allow replication of team specific objects for example.
By default the group will not override the effects of dynamic filtering. Use SetGroupFilterStatus to set which connection the objects should be allowed to replicate to, overriding the dynamic filtering.
@note A group can only be either an exclusion group or an inclusion group, not both at the same time.
@note Subobjects added to inclusion groups will be ignored during processing. A subobject's filter status is determined by the root object. For subobject filtering one can use SubObjectFilters.
@param GroupHandle A valid handle to a group.
@see CreateGroup
@see AddExclusionFilterGroup
@see SetGroupFilterStatus
@return true if the group was successfully added as an inclusion group, false in all other cases such as being an invalid group, reserved group or used as an exclusion filter.
```

<a id="sym-1494333"></a>

## UReplicationSystem::RemoveGroupFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 685 · prototype

```
void UReplicationSystem::RemoveGroupFilter(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491558)

Комментарий исходника

```
Remove group from filtering system, canceling all effects of the group.
```

<a id="sym-1494334"></a>

## UReplicationSystem::SetGroupFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 688 · prototype

```
void UReplicationSystem::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,UE::Net::ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491559)

Комментарий исходника

```
Set status of GroupFilter for specific connection.
```

<a id="sym-1494335"></a>

## UReplicationSystem::SetProxyConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 691 · prototype

```
void UReplicationSystem::SetProxyConnection(uint32 ConnectionId,bool bEnabled)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491560)

Комментарий исходника

```
Set to true if a connection's remote endpoint is a proxy.
```

<a id="sym-1494336"></a>

## UReplicationSystem::SetGroupFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 697 · prototype

```
void UReplicationSystem::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,const UE::Net::FNetBitArray & Connections,UE::Net::ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491561)

Комментарий исходника

```
Set status of GroupFilter for connection marked in the Connections BitArray to the passed ReplicationStatus,
Connections not marked in the BitArray will be set to the opposite status.
```

<a id="sym-1494337"></a>

## UReplicationSystem::SetGroupFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 700 · prototype

```
void UReplicationSystem::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,UE::Net::ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491562)

Комментарий исходника

```
Set status of GroupFilter for all connections.
```

<a id="sym-1494338"></a>

## UReplicationSystem::GetOrCreateSubObjectFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 709 · prototype

```
FNetObjectGroupHandle UReplicationSystem::GetOrCreateSubObjectFilter(FName GroupName)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491540)

Комментарий исходника

```
Add a group to the filtering system. By default the filter disallows replication for all objects in the group.
@param GroupHandle A valid handle to a group.
@see CreateGroup
```

<a id="sym-1494339"></a>

## UReplicationSystem::GetSubObjectFilterGroupHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 712 · prototype

```
FNetObjectGroupHandle UReplicationSystem::GetSubObjectFilterGroupHandle(FName GroupName) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491541)

Комментарий исходника

```
Returns the FNetObjectGroupHandle used by a named SubObjectFilter
```

<a id="sym-1494340"></a>

## UReplicationSystem::SetSubObjectFilterStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 715 · prototype

```
void UReplicationSystem::SetSubObjectFilterStatus(FName GroupName,UE::Net::FConnectionHandle ConnectionHandle,UE::Net::ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491542)

Комментарий исходника

```
Set status of GroupFilter for specific connection.
```

<a id="sym-1494341"></a>

## UReplicationSystem::RemoveSubObjectFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 718 · prototype

```
void UReplicationSystem::RemoveSubObjectFilter(FName GroupName)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491543)

Комментарий исходника

```
Remove group from filtering system, will cancel effects of the group.
```

<a id="sym-1494342"></a>

## UReplicationSystem::SetReplicationConditionConnectionFilter

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 734 · prototype

```
bool UReplicationSystem::SetReplicationConditionConnectionFilter(FNetRefHandle Handle,UE::Net::EReplicationCondition Condition,uint32 ConnectionId,bool bEnable)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491563)

Комментарий исходника

```
Enable or disable a replication condition for a single connection and do the inverse for all other connections. This will affect
the replication of properties with conditions that are dependent on this condition.
Calling this function will cancel the effect of previous calls to this function with this condition, i.e. only a single
connection can have RoleAutonomous set.

@param Handle A valid handle to a replicated object.
@param Condition The ReplicationCondition to modify. Only EReplicationCondition::RoleAutonomous is supported.
@param ConnectionId The ID of the connection to enable or disable the condition for or 0 to disable the condition.
@param bEnable Whether the the condition should be enabled or disabled for the specified connection.
If ConnectionId is zero this parameter is ignored.
@return true if the condition was successfully set, false if not.
@see SetReplicationCondition
```

<a id="sym-1494343"></a>

## UReplicationSystem::SetReplicationCondition

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 745 · prototype

```
bool UReplicationSystem::SetReplicationCondition(FNetRefHandle Handle,UE::Net::EReplicationCondition Condition,bool bEnable)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491564)

Комментарий исходника

```
Enable or disable a replication condition for all connections. This will affect the replication of properties with conditions.

@param Handle A valid handle to a replicated object.
@param Condition The ReplicationCondition to modify. Only EReplicationCondition::ReplicatePhysics is supported.
@param bEnable Whether the the condition should be enabled or disabled.
@return true if the condition was successfully set, false if not.
@see SetReplicationCondition, SetReplicationConditionConnectionFilter
```

<a id="sym-1494344"></a>

## UReplicationSystem::SetDeltaCompressionStatus

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 754 · prototype

```
void UReplicationSystem::SetDeltaCompressionStatus(FNetRefHandle Handle,UE::Net::ENetObjectDeltaCompressionStatus Status)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491565)

Комментарий исходника

```
Set whether the object allows delta compression when serializing. This does not guarantee that the object
will use delta compression depending on other factors, such as the maximum number of delta compressed objects,
whether the delta compression feature is enabled or not and other reasons.
@param Handle A valid handle to a replicated object.
```

<a id="sym-1494345"></a>

## UReplicationSystem::SetIsNetTemporary

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 760 · prototype

```
void UReplicationSystem::SetIsNetTemporary(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491567)

Комментарий исходника

```
Mark an object as a net temporary. Such objects only replicate its
initial state and ignores future state changes.
```

<a id="sym-1494346"></a>

## UReplicationSystem::TearOffNextUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 766 · prototype

```
void UReplicationSystem::TearOffNextUpdate(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491568)

Комментарий исходника

```
Mark an object to be torn off next update.
@param Handle A valid handle to an object.
```

<a id="sym-1494347"></a>

## UReplicationSystem::SetIsDebugObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 772 · prototype

```
void UReplicationSystem::SetIsDebugObject(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491566)

Комментарий исходника

```
Mark an object as a being a debugobject. 
NOTE: Only allowed in non-shipping builds
```

<a id="sym-1494348"></a>

## UReplicationSystem::ForceNetUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 781 · prototype

```
void UReplicationSystem::ForceNetUpdate(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491569)

Комментарий исходника

```
Force the passed object to be considered for replication this frame.
This will also force it's sub objects, root object and any of it's dependents to also be considered for replication.
Normally an object is checked for replication only when it's poll frequency is hit.
@param Handle A valid handle to an object.
@see FObjectReplicationBridgePollConfig
```

<a id="sym-1494349"></a>

## UReplicationSystem::MarkDirty

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 788 · prototype

```
void UReplicationSystem::MarkDirty(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491570)

Комментарий исходника

```
Explicitly mark object as having dirty properties.
@param Handle A valid handle to an object.
@see FObjectReplicationBridgePollConfig
```

<a id="sym-1494350"></a>

## UReplicationSystem::GetWorldLocations

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 795 · prototype

```
const UE::Net::FWorldLocations & UReplicationSystem::GetWorldLocations() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491573)

Комментарий исходника

```
Retrieve the WorldLocations instance which holds world locations for all objects that support it. 
@return The WorldLocations instance.
@see UE::Net::FWorldLocations
```

<a id="sym-1494351"></a>

## UReplicationSystem::InitDataStreamManager

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 798 · prototype

```
void UReplicationSystem::InitDataStreamManager(uint32 ConnectionId,UDataStreamManager * DataStreamManager)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491524)

Комментарий исходника

```
Init data streams for a connection. For internal use by UDataStreamChannel.
```

<a id="sym-1494352"></a>

## UReplicationSystem::SetConnectionUserData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 807 · prototype

```
void UReplicationSystem::SetConnectionUserData(uint32 ConnectionId,UObject * UserData)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491525)

Комментарий исходника

```
Associate data with a connection. Only a single piece of user data is supported per connection.
The last call determines which data is associated with the connection.
@param ConnectionId A valid connection ID.
@param UserData What data to associate with the connection.
@see GetConnectionUserData
```

<a id="sym-1494353"></a>

## UReplicationSystem::GetConnectionUserData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 815 · prototype

```
UObject * UReplicationSystem::GetConnectionUserData(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491526)

Комментарий исходника

```
Retrieve the user data associated with a connection.
@param ConnectionId A valid connection ID.
@return The user data associated with the connection.
@see SetConnectionUserData
```

<a id="sym-1494354"></a>

## UReplicationSystem::SetConnectionRPCDoS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 817 · prototype

```
void UReplicationSystem::SetConnectionRPCDoS(uint32 ConnectionId,FRPCDoSDetection * InRPCDoS)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491527)

<a id="sym-1494355"></a>

## UReplicationSystem::IsReplicatingTransactionally

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 819 · function

```
bool UReplicationSystem::IsReplicatingTransactionally() const
```

AST · строки 819–819

```
819 Возвращает bReplicateTransactionally
```

<a id="sym-1494356"></a>

## UReplicationSystem::GetPIEInstanceID

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 821 · function

```
int32 UReplicationSystem::GetPIEInstanceID() const
```

AST · строки 821–821

```
821 Возвращает PIEInstanceID
```

<a id="sym-1494357"></a>

## UReplicationSystem::SetCullDistanceOverride

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 824 · prototype

```
void UReplicationSystem::SetCullDistanceOverride(FNetRefHandle Handle,float Dist)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491574)

Комментарий исходника

```
Set the cull distance for an object temporarily instead of the default cull distance value associated with the object (ex: @see AActor::NetCullDistanceSquared)
```

<a id="sym-1494358"></a>

## UReplicationSystem::ClearCullDistanceOverride

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 827 · prototype

```
void UReplicationSystem::ClearCullDistanceOverride(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491575)

Комментарий исходника

```
Clears any previously set cull distance override for an object. This will cause the objects to revert to their internal cull distance property.
```

<a id="sym-1494359"></a>

## UReplicationSystem::GetCullDistance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 830 · prototype

```
float UReplicationSystem::GetCullDistance(FNetRefHandle Handle,float DefaultValue=-1.0f) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491576)

Комментарий исходника

```
Returns the current cull distance for an object or DefaultValue if it doesn't have a cull distance or is not a replicated object.
```

<a id="sym-1494360"></a>

## UReplicationSystem::GetElapsedTime

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 833 · function

```
double UReplicationSystem::GetElapsedTime() const
```

AST · строки 833–833

```
833 Возвращает ElapsedTime
```

<a id="sym-1494361"></a>

## UReplicationSystem::ReportProtocolMismatch

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 836 · prototype

```
void UReplicationSystem::ReportProtocolMismatch(uint64 NetRefHandleId,uint32 ConnectionId,const TArray<uint8> & ClientCDOStateBytes=TArray<uint8> ())
```

[Разбор связанной реализации](symbols-1492.md#sym-1491577)

Комментарий исходника

```
Called when a connection finds a protocol divergence when instantiating a replicated object.
```

<a id="sym-1494362"></a>

## UReplicationSystem::ReportErrorWithNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 839 · prototype

```
void UReplicationSystem::ReportErrorWithNetRefHandle(UE::Net::ENetRefHandleError ErrorType,uint64 NetRefHandleId,uint32 ConnectionId,const TArray<uint64> & ExtraNetRefHandles,const FString & DiagnosticMessage=FString ())
```

[Разбор связанной реализации](symbols-1492.md#sym-1491578)

Комментарий исходника

```
Called when a connection reports a critical error with a netrefhandle object
```

<a id="sym-1494363"></a>

## UReplicationSystem::CollectNetMetrics

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 842 · prototype

```
void UReplicationSystem::CollectNetMetrics(UE::Net::FNetMetrics & OutNetMetrics) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491579)

Комментарий исходника

```
Collect relevant metrics that could be sent to analytics
```

<a id="sym-1494364"></a>

## UReplicationSystem::ResetNetMetrics

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 845 · prototype

```
void UReplicationSystem::ResetNetMetrics()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491580)

Комментарий исходника

```
Reset cached accumulated metrics
```

<a id="sym-1494365"></a>

## UReplicationSystem::GetDelegates

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 847 · prototype

```
UE::Net::FReplicationSystemDelegates & UReplicationSystem::GetDelegates()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491581)

<a id="sym-1494366"></a>

## UReplicationSystem::StartParallelPhase

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 849 · prototype

```
void UReplicationSystem::StartParallelPhase()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491480)

<a id="sym-1494367"></a>

## UReplicationSystem::StopParallelPhase

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 850 · prototype

```
void UReplicationSystem::StopParallelPhase()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491481)

<a id="sym-1494368"></a>

## UReplicationSystem::IsInParallelPhase

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 851 · prototype

```
bool UReplicationSystem::IsInParallelPhase() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491482)

<a id="sym-1494369"></a>

## UReplicationSystem::AcquireStatsForSerializationContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 854 · prototype

```
UE::Net::Private::FNetStatsContext * UReplicationSystem::AcquireStatsForSerializationContext()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491483)

Комментарий исходника

```
Used to provide a NetStatsContext for the FNetSerializationContext - thread safe
```

<a id="sym-1494370"></a>

## UReplicationSystem::ReleaseStatsForSerializationContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 856 · prototype

```
void UReplicationSystem::ReleaseStatsForSerializationContext(UE::Net::Private::FNetStatsContext * NetStatsContext)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491484)

Комментарий исходника

```
Used to free any aquired NetStatsContext used by this SerializationContext  thread safe
```

<a id="sym-1494371"></a>

## UReplicationSystem::IsRelevantForConnection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 860 · prototype

```
UE_EXPERIMENTAL (5.7,"IsRelevantForConnection() is experimental and should not be used.")bool UReplicationSystem::IsRelevantForConnection(FNetRefHandle NetRefHandle,uint32 ConnectionId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1494372"></a>

## UReplicationSystem::GetReplicationSystemInternal

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 864 · prototype

```
UE::Net::Private::FReplicationSystemInternal * UReplicationSystem::GetReplicationSystemInternal()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491478)

Комментарий исходника

```
For internal use and not exported.
```

<a id="sym-1494373"></a>

## UReplicationSystem::GetReplicationSystemInternal

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 865 · prototype

```
const UE::Net::Private::FReplicationSystemInternal * UReplicationSystem::GetReplicationSystemInternal() const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491479)

<a id="sym-1494374"></a>

## UReplicationSystem::UReplicationSystem

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 870 · prototype

```
UReplicationSystem::UReplicationSystem()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491474)

<a id="sym-1494375"></a>

## UReplicationSystem::~UReplicationSystem

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 871 · prototype

```
UReplicationSystem::~UReplicationSystem()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491477)

<a id="sym-1494376"></a>

## UReplicationSystem::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 873 · prototype

```
void UReplicationSystem::Init(uint32 InId,const FReplicationSystemParams & Params)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491475)

<a id="sym-1494377"></a>

## UReplicationSystem::Shutdown

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 874 · prototype

```
void UReplicationSystem::Shutdown()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491476)

<a id="sym-1494378"></a>

## UReplicationSystem::AddReferencedObjects

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 877 · prototype

```
void UReplicationSystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491572)

Комментарий исходника

```
UObject interface
```

<a id="sym-1494379"></a>

## UReplicationSystem::NotifyStreamingLevelUnload

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 882 · prototype

```
void UReplicationSystem::NotifyStreamingLevelUnload(const UObject * Level)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491494)

<a id="sym-1494380"></a>

## UReplicationSystem::PreSeamlessTravelGarbageCollect

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 885 · prototype

```
void UReplicationSystem::PreSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491495)

Комментарий исходника

```
Called just prior to garbage collecting/destroying the previous world tied to a NetDriver during seamless travel, but after ResetGameWorldState.
```

<a id="sym-1494381"></a>

## UReplicationSystem::PostSeamlessTravelGarbageCollect

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 888 · prototype

```
void UReplicationSystem::PostSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491496)

Комментарий исходника

```
Called just after garbage collecting/destroying the previous world tied to a NetDriver during seamless travel.
```

<a id="sym-1494382"></a>

## UReplicationSystem::SetPIEInstanceID

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 890 · function

```
void UReplicationSystem::SetPIEInstanceID(int32 InPIEInstanceID)
```

Выполняет присваивание PIEInstanceID из InPIEInstanceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 890–890

```
890 Записывает в PIEInstanceID значение InPIEInstanceID
```

<a id="sym-1494383"></a>

## UReplicationSystem::InitializeNetRefHandleGenerator

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 892 · prototype

```
void UReplicationSystem::InitializeNetRefHandleGenerator(UReplicationSystem::FReplicationSystemParams & Params)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491497)

<a id="sym-1494384"></a>

## UReplicationSystem::PostGarbageCollection

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 896 · prototype

```
void UReplicationSystem::PostGarbageCollection()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491492)

<a id="sym-1494385"></a>

## UReplicationSystem::CollectGarbage

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 897 · prototype

```
void UReplicationSystem::CollectGarbage()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491493)

<a id="sym-1494386"></a>

## UE::Net::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 926 · prototype

```
UE::Net::DECLARE_MULTICAST_DELEGATE_OneParam(FReplicationSystemLifeTime,UReplicationSystem *)
```

Явное объявление · строки 926–926

```
Объявляет многоадресный делегат. Аргументы объявления — (FReplicationSystemLifeTime,UReplicationSystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1494387"></a>

## UE::Net::FReplicationSystemFactory::CreateReplicationSystem

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 939 · prototype

```
UReplicationSystem * UE::Net::FReplicationSystemFactory::CreateReplicationSystem(const UReplicationSystem::FReplicationSystemParams & Params)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491586)

Комментарий исходника

```
Creates a new ReplicationSystem.
@param Params The settings for the ReplicationSystem.
@return A pointer to the newly created ReplicationSystem if it was allowed to created, nullptr if not.
```

<a id="sym-1494388"></a>

## UE::Net::FReplicationSystemFactory::DestroyReplicationSystem

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 945 · prototype

```
void UE::Net::FReplicationSystemFactory::DestroyReplicationSystem(UReplicationSystem * System)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491587)

Комментарий исходника

```
Destroys a ReplicationSystem.
@param System A pointer to the system to destroy. Must have been created with CreateReplicationSystem.
@see CreateReplicationSystem
```

<a id="sym-1494389"></a>

## UE::Net::FReplicationSystemFactory::GetAllReplicationSystems

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 948 · prototype

```
TArrayView<UReplicationSystem * > UE::Net::FReplicationSystemFactory::GetAllReplicationSystems()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491589)

Комментарий исходника

```
Returns all replication systems. Entries may be null.
```

<a id="sym-1494390"></a>

## UE::Net::FReplicationSystemFactory::GetReplicationSystemCreatedDelegate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 951 · prototype

```
FReplicationSystemCreatedDelegate & UE::Net::FReplicationSystemFactory::GetReplicationSystemCreatedDelegate()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491583)

Комментарий исходника

```
Static delegate that is triggered just after creating and initializing a new replication system.
```

<a id="sym-1494391"></a>

## UE::Net::FReplicationSystemFactory::GetReplicationSystemDestroyedDelegate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 954 · prototype

```
FReplicationSystemDestroyedDelegate & UE::Net::FReplicationSystemFactory::GetReplicationSystemDestroyedDelegate()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491584)

Комментарий исходника

```
Static delegate that is triggered before we destroy a replication system.
```

<a id="sym-1494392"></a>

## UE::Net::FReplicationSystemFactory::GetSharedObjectReferenceCache

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 956 · prototype

```
TSharedPtr<UE::Net::Private::FObjectReferenceCache> UE::Net::FReplicationSystemFactory::GetSharedObjectReferenceCache()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491585)

<a id="sym-1494393"></a>

## UE::Net::GetReplicationSystem

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 968 · function

```
UReplicationSystem * UE::Net::GetReplicationSystem(uint32 Id)
```

AST · строки 968–971

```
970 Возвращает Id >= static_cast<uint32>(FReplicationSystemFactory::ReplicationSystems.Num()) ? nullptr : FReplicationSystemFactory::ReplicationSystems[Id]
```

<a id="sym-1494394"></a>

## UE::Net::FScopedNetStatsContext::FScopedNetStatsContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 983 · prototype

```
UE::Net::FScopedNetStatsContext::FScopedNetStatsContext(UReplicationSystem * const InReplicationSystem)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491590)

<a id="sym-1494395"></a>

## UE::Net::FScopedNetStatsContext::~FScopedNetStatsContext

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 985 · prototype

```
UE::Net::FScopedNetStatsContext::~FScopedNetStatsContext()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491591)

<a id="sym-1494396"></a>

## UE::Net::FScopedNetStatsContext::GetRawPtr

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystem.h, строка 987 · prototype

```
Private::FNetStatsContext * UE::Net::FScopedNetStatsContext::GetRawPtr()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491592)

<a id="sym-1494397"></a>

## UE::Net::FReplicationSystemDelegates::OnConnectionAdded

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemDelegates.h, строка 39 · prototype

```
FConnectionAddedDelegate::RegistrationType & UE::Net::FReplicationSystemDelegates::OnConnectionAdded()
```

[Разбор связанной реализации](symbols-1495.md#sym-1494400)

Комментарий исходника

```
Returns a delegate registration instance allowing the caller to register their FConnectionAddedDelegate. 
The delegate will be called when a valid and not previously added connection is registered via a FReplicationSystem::AddConnection call.
Currently only parent connections will call the delegates.
```

<a id="sym-1494398"></a>

## UE::Net::FReplicationSystemDelegates::OnConnectionRemoved

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemDelegates.h, строка 46 · prototype

```
FConnectionAddedDelegate::RegistrationType & UE::Net::FReplicationSystemDelegates::OnConnectionRemoved()
```

Комментарий исходника

```
Returns a delegate registration instance allowing the caller to register their FConnectionRemovedDelegate.
The delegate will be called when a previously successfully added connection is removed via a FReplicationSystem::RemoveConnection call.
Currently only parent connections will call the delegates.
```

<a id="sym-1494399"></a>

## UE::Net::FReplicationSystemDelegates::OnConnectionObjectScopeChanged

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemDelegates.h, строка 53 · prototype

```
FConnectionObjectScopeChangedDelegate::RegistrationType & UE::Net::FReplicationSystemDelegates::OnConnectionObjectScopeChanged()
```

[Разбор связанной реализации](symbols-1495.md#sym-1494402)

Комментарий исходника

```
Returns a delegate registration instance allowing the caller to register their FConnectionObjectScopeChangedDelegate.
The delegate will be called once per connection per frame after filtering is complete, with bitarrays
of objects that entered or left scope for that connection since the previous frame.
```

<a id="sym-1494400"></a>

## UE::Net::FReplicationSystemDelegates::OnConnectionAdded

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemDelegates.h, строка 64 · function

```
FReplicationSystemDelegates::FConnectionAddedDelegate::RegistrationType & UE::Net::FReplicationSystemDelegates::OnConnectionAdded()
```

Границы Ctags · строки 64–67

```
66 Возвращает ConnectionAddedDelegate
```

<a id="sym-1494401"></a>

## UE::Net::FReplicationSystemDelegates::OnConnectionRemoved

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemDelegates.h, строка 69 · function

```
FReplicationSystemDelegates::FConnectionRemovedDelegate::RegistrationType & UE::Net::FReplicationSystemDelegates::OnConnectionRemoved()
```

Границы Ctags · строки 69–72

```
71 Возвращает ConnectionRemovedDelegate
```

<a id="sym-1494402"></a>

## UE::Net::FReplicationSystemDelegates::OnConnectionObjectScopeChanged

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemDelegates.h, строка 74 · function

```
FReplicationSystemDelegates::FConnectionObjectScopeChangedDelegate::RegistrationType & UE::Net::FReplicationSystemDelegates::OnConnectionObjectScopeChanged()
```

Границы Ctags · строки 74–77

```
76 Возвращает ConnectionObjectScopeChangedDelegate
```

<a id="sym-1494403"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemTypes.h, строка 23 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(EGetRefHandleFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494404"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemTypes.h, строка 69 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(ENetObjectAttachmentSendPolicyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494405"></a>

## UE::Net::LexToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemTypes.h, строка 71 · function

```
const TCHAR * UE::Net::LexToString(ENetObjectAttachmentSendPolicyFlags SendFlags)
```

AST · строки 71–81

```
73 Выбор ветви — switch (SendFlags)
75   Ветка ENetObjectAttachmentSendPolicyFlags::None
75     Возвращает TEXT("None")
76   Ветка ENetObjectAttachmentSendPolicyFlags::ScheduleAsOOB
76     Возвращает TEXT("ScheduleAsOOB")
77   Ветка ENetObjectAttachmentSendPolicyFlags::SendInPostTickDispatch
77     Возвращает TEXT("SendInPostTickDispatch")
78   Ветка ENetObjectAttachmentSendPolicyFlags::SendImmediate
78     Возвращает TEXT("SendImmediate")
79   Ветка default
79     Вызывает ensure(false)
79     Возвращает TEXT("Missing")
```

<a id="sym-1494406"></a>

## UE::Net::LexToString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/ReplicationSystemTypes.h, строка 83 · function

```
const TCHAR * UE::Net::LexToString(EDependentObjectSchedulingHint SchedulingHint)
```

AST · строки 83–92

```
85 Выбор ветви — switch (SchedulingHint)
87   Ветка EDependentObjectSchedulingHint::Default
87     Возвращает TEXT("Default")
88   Ветка EDependentObjectSchedulingHint::ScheduleBeforeParent
88     Возвращает TEXT("BeforeParent")
89   Ветка EDependentObjectSchedulingHint::ScheduleBeforeParentIfInitialState
89     Возвращает TEXT("BeforeParentIfInitialState")
90   Ветка default
90     Вызывает ensure(false)
90     Возвращает TEXT("Missing")
```

<a id="sym-1494407"></a>

## UE::Net::FStringTokenStore::UE_NONCOPYABLE

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 17 · prototype

```
UE::Net::FStringTokenStore::UE_NONCOPYABLE(FStringTokenStore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1494408"></a>

## UE::Net::FStringTokenStore::FStringTokenStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 19 · prototype

```
UE::Net::FStringTokenStore::FStringTokenStore(FNetTokenStore & TokenStore)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491891)

<a id="sym-1494409"></a>

## UE::Net::FStringTokenStore::GetOrCreateToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 22 · prototype

```
FNetToken UE::Net::FStringTokenStore::GetOrCreateToken(const FString & String)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491889)

Комментарий исходника

```
Create a string token for the provided string
```

<a id="sym-1494410"></a>

## UE::Net::FStringTokenStore::GetOrCreateToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 23 · prototype

```
FNetToken UE::Net::FStringTokenStore::GetOrCreateToken(const TCHAR * Name,uint32 Length)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491888)

<a id="sym-1494411"></a>

## UE::Net::FStringTokenStore::ResolveToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 26 · prototype

```
const TCHAR * UE::Net::FStringTokenStore::ResolveToken(FNetToken Token,const FNetTokenStoreState * RemoteTokenStoreState=nullptr) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491892)

Комментарий исходника

```
Resolve NetToken, to resolve remote tokens RemoteTokenStoreState must be valid
```

<a id="sym-1494412"></a>

## UE::Net::FStringTokenStore::ResolveRemoteToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 29 · function

```
const TCHAR * UE::Net::FStringTokenStore::ResolveRemoteToken(FNetToken Token,const FNetTokenStoreState & NetTokenStoreState) const
```

Возвращает результат ResolveToken с аргументами Token, &NetTokenStoreState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает ResolveToken(Token, &NetTokenStoreState)
```

<a id="sym-1494413"></a>

## UE::Net::FStringTokenStore::GetTokenStoreName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 34 · function

```
FName UE::Net::FStringTokenStore::GetTokenStoreName()
```

AST · строки 34–37

```
36 Возвращает StringTokenStoreName
```

<a id="sym-1494414"></a>

## UE::Net::FStringTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 41 · prototype

```
void UE::Net::FStringTokenStore::WriteTokenData(FNetSerializationContext & Context,FNetTokenStoreKey TokenStoreKey) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491893)

Комментарий исходника

```
Serialize data for a token, note there is not validation in this function
```

<a id="sym-1494415"></a>

## UE::Net::FStringTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 42 · prototype

```
void UE::Net::FStringTokenStore::WriteTokenData(FArchive & Archive,FNetTokenStoreKey TokenStoreKey,UPackageMap * Map=nullptr) const
```

[Разбор связанной реализации](symbols-1492.md#sym-1491894)

<a id="sym-1494416"></a>

## UE::Net::FStringTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 45 · prototype

```
FNetTokenStoreKey UE::Net::FStringTokenStore::ReadTokenData(FNetSerializationContext & Context,const FNetToken & NetToken)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491895)

Комментарий исходника

```
Read data for a token, returns a valid StoreKey if successful read
```

<a id="sym-1494417"></a>

## UE::Net::FStringTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 46 · prototype

```
FNetTokenStoreKey UE::Net::FStringTokenStore::ReadTokenData(FArchive & Archive,const FNetToken & NetToken,UPackageMap * Map=nullptr)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491896)

<a id="sym-1494418"></a>

## UE::Net::FStringTokenStore::GetOrCreatePersistentString

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StringTokenStore.h, строка 49 · prototype

```
FNetTokenStoreKey UE::Net::FStringTokenStore::GetOrCreatePersistentString(const TCHAR * Name,uint32 Length)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491890)

Комментарий исходника

```
Create a persistent string
```

<a id="sym-1494419"></a>

## UE::Net::TStructNetTokenDataStore::UE_NONCOPYABLE

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 156 · prototype

```
UE::Net::TStructNetTokenDataStore::UE_NONCOPYABLE(TStructNetTokenDataStore<T>)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1494420"></a>

## UE::Net::TStructNetTokenDataStore::TStructNetTokenDataStore

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 160 · function

```
UE::Net::TStructNetTokenDataStore::TStructNetTokenDataStore(FNetTokenStore & InTokenStore)
```

AST · строки 160–163

```
161 Инициализирует — : FNetTokenDataStore(InTokenStore)
162 Пустое тело функции.
```

<a id="sym-1494421"></a>

## UE::Net::TStructNetTokenDataStore::GetOrCreateToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 166 · function

```
FNetToken UE::Net::TStructNetTokenDataStore::GetOrCreateToken(const T & InData)
```

AST · строки 166–181

```
168 Объявляет — FNetToken Result;
169 Объявляет — const FNetTokenStoreKey Key = GetOrCreatePersistentState(InData);
170 Если (Key.IsValid())
172   Записывает в Result значение GetNetTokenFromKey(Key)
173   Если (!Result.IsValid())
175     Записывает в Result значение CreateAndStoreTokenForKey(Key)
176     Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::GetOrCreateToken %ls CreatedToken %ls.", *GetTokenStoreName().ToString(), *Result.ToString())
179 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::GetOrCreateToken %ls GetOrCreateToken %ls.", *GetTokenStoreName().ToString(), *Result.ToString())
180 Возвращает Result
```

<a id="sym-1494422"></a>

## UE::Net::TStructNetTokenDataStore::ResolveToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 184 · function

```
const T & UE::Net::TStructNetTokenDataStore::ResolveToken(FNetToken Token,const FNetTokenStoreState * RemoteTokenStoreState=nullptr) const
```

Границы Ctags · строки 184–203

```
186 Объявляет — const FNetTokenStoreState* TokenStoreState = TokenStore.IsLocalToken(Token) ? TokenStore.GetLocalNetTokenStoreState() : RemoteTokenStoreState;
187 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::ResolveToken Starting up %ls - %ls. Local: %d, TokenStoreState: %p", *GetTokenStoreName().ToString(), *Token.ToString(), TokenStore.IsLocalToken(Token), TokenStoreState)
188 Если (Token.IsValid() && ensureMsgf(TokenStoreState, TEXT("TStructNetTokenDataStore::ResolveToken Needs valid TokenStoreState to resolve %s"), *Token.ToString()))
190   Объявляет — const FNetTokenStoreKey StoreKey = GetTokenKey(Token, *TokenStoreState);
191   Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::ResolveToken Got Token Key %ls - %ls. StoreKeyIsValid: %d, StoreKeyID: %d, NumStoredStates: %d", *GetTokenStoreName().ToString(), *Token.ToString(), StoreKey.IsValid(), StoreKey.GetKeyIndex(), StoredStates.Num())
192   Если (StoreKey.IsValid() && StoredStates.Contains(StoreKey.GetKeyIndex()))
194     Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::ResolveToken %ls Succeeded %ls.", *GetTokenStoreName().ToString(), *Token.ToString())
195     Возвращает StoredStates[StoreKey.GetKeyIndex()]
197   Иначе
199     Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::ResolveToken %ls failed to resolve %ls.", *GetTokenStoreName().ToString(), *Token.ToString())
202 Возвращает InvalidState
```

<a id="sym-1494423"></a>

## UE::Net::TStructNetTokenDataStore::ResolveRemoteToken

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 206 · function

```
const T & UE::Net::TStructNetTokenDataStore::ResolveRemoteToken(FNetToken Token,const FNetTokenStoreState & NetTokenStoreState) const
```

Возвращает результат ResolveToken с аргументами Token, &NetTokenStoreState. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–209

```
208 Возвращает ResolveToken(Token, &NetTokenStoreState)
```

<a id="sym-1494424"></a>

## UE::Net::TStructNetTokenDataStore::GetTokenStoreName

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 211 · function

```
FName UE::Net::TStructNetTokenDataStore::GetTokenStoreName()
```

Возвращает результат T::GetTokenStoreName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает T::GetTokenStoreName()
```

<a id="sym-1494425"></a>

## UE::Net::TStructNetTokenDataStore::GetInvalidState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 216 · function

```
const T & UE::Net::TStructNetTokenDataStore::GetInvalidState()
```

Границы Ctags · строки 216–219

```
218 Возвращает InvalidState
```

<a id="sym-1494426"></a>

## UE::Net::TStructNetTokenDataStore::DECLARE_DELEGATE_ThreeParams

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 223 · prototype

```
UE::Net::TStructNetTokenDataStore::DECLARE_DELEGATE_ThreeParams(TNetSerializeTokenType,T &,FArchive &,UPackageMap *)
```

Явное объявление · строки 223–223

```
Объявляет одноадресный делегат. Аргументы объявления — (TNetSerializeTokenType,T &,FArchive &,UPackageMap *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1494427"></a>

## UE::Net::TStructNetTokenDataStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 229 · function

```
void UE::Net::TStructNetTokenDataStore::WriteTokenData(FNetSerializationContext & Context,FNetTokenStoreKey TokenStoreKey) const
```

AST · строки 229–254

```
231 Если (!TokenStoreKey.IsValid() || !StoredStates.Contains(TokenStoreKey.GetKeyIndex()))
233   Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::WriteTokenData %ls KeyIndex: %d FAILED",*GetTokenStoreName().ToString(),TokenStoreKey.GetKeyIndex())
234   Вызывает Context.SetError(GNetError_InvalidValue)
235   Завершает вызов без значения
238 Если (!Descriptor.IsValid())
240   Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::WriteTokenData %ls Failed. Serialization Descriptor Invalid.",*GetTokenStoreName().ToString())
241   Вызывает Context.SetError(GNetError_InternalError)
242   Завершает вызов без значения
245 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::WriteTokenData %ls KeyIndex: %d Serializing",*GetTokenStoreName().ToString(),TokenStoreKey.GetKeyIndex())
246 Объявляет — T TempValue = StoredStates.FindRef(TokenStoreKey.GetKeyIndex());
248 Вызывает WriteStruct(Context, NetSerializerValuePointer(&TempValue), Descriptor)
250 Если (Context.HasError())
252   Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::WriteTokenData, %ls, FAILED", *GetTokenStoreName().ToString())
```

<a id="sym-1494428"></a>

## UE::Net::TStructNetTokenDataStore::WriteTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 256 · function

```
void UE::Net::TStructNetTokenDataStore::WriteTokenData(FArchive & Ar,FNetTokenStoreKey TokenStoreKey,UPackageMap * Map=nullptr) const
```

AST · строки 256–271

```
258 Если (!TokenStoreKey.IsValid() || !StoredStates.Contains(TokenStoreKey.GetKeyIndex()))
261   Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::WriteTokenData %ls KeyIndex: %d FAILED",*GetTokenStoreName().ToString(),TokenStoreKey.GetKeyIndex())
262   Завершает вызов без значения
264 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::WriteTokenData %ls KeyIndex: %d Serializing",*GetTokenStoreName().ToString(),TokenStoreKey.GetKeyIndex())
265 Объявляет — T TempValue = StoredStates.FindRef(TokenStoreKey.GetKeyIndex());
266 Вызывает NetSerializeScriptDelegate.ExecuteIfBound(TempValue, Ar, Map)
267 Если (Ar.IsError())
269   Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::WriteTokenData, %ls, FAILED", *GetTokenStoreName().ToString())
```

<a id="sym-1494429"></a>

## UE::Net::TStructNetTokenDataStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 274 · function

```
FNetTokenStoreKey UE::Net::TStructNetTokenDataStore::ReadTokenData(FNetSerializationContext & Context,const FNetToken & NetToken)
```

AST · строки 274–292

```
276 Если (!Descriptor.IsValid())
278   Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::ReadTokenData %ls Failed. Serialization Descriptor Invalid.",*GetTokenStoreName().ToString())
279   Возвращает FNetTokenStoreKey()
282 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::ReadTokenData %ls", *GetTokenStoreName().ToString())
283 Объявляет — T Value;
284 Вызывает ReadStruct( Context, NetSerializerValuePointer(&Value), Descriptor)
285 Если (!Context.HasErrorOrOverflow())
287   Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::ReadTokenData %ls, Succeeded",*GetTokenStoreName().ToString())
288   Возвращает GetOrCreatePersistentState(Value)
290 Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::ReadTokenData, %ls, FAILED", *GetTokenStoreName().ToString())
291 Возвращает FNetTokenStoreKey()
```

<a id="sym-1494430"></a>

## UE::Net::TStructNetTokenDataStore::ReadTokenData

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 294 · function

```
FNetTokenStoreKey UE::Net::TStructNetTokenDataStore::ReadTokenData(FArchive & Ar,const FNetToken & NetToken,UPackageMap * Map=nullptr)
```

AST · строки 294–306

```
296 Объявляет — T Value;
297 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::ReadTokenData %ls", *GetTokenStoreName().ToString())
298 Вызывает NetSerializeScriptDelegate.ExecuteIfBound(Value, Ar, Map)
299 Если (!Ar.IsError())
301   Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::ReadTokenData %ls, Succeeded",*GetTokenStoreName().ToString())
302   Возвращает GetOrCreatePersistentState(Value)
304 Вызывает UE_LOGF(LogNetToken, Error, "TStructNetTokenDataStore::ReadTokenData, %ls, FAILED", *GetTokenStoreName().ToString())
305 Возвращает FNetTokenStoreKey()
```

<a id="sym-1494431"></a>

## UE::Net::TStructNetTokenDataStore::GetOrCreatePersistentState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 309 · function

```
FNetTokenStoreKey UE::Net::TStructNetTokenDataStore::GetOrCreatePersistentState(const T & InNetTokenData)
```

AST с фрагментами · строки 309–331

```
311 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(&TokenStore))
311 Операция — ;
313 Вызывает LLM_SCOPE_BYTAG(NetTokenStructState)
314 Объявляет — const uint64 HashKey = InNetTokenData.GetUniqueKey();
315 Если (HashToKey.Contains(HashKey))
317   Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::GetOrCreatePersistentState %ls FoundToken, Hash: %llu KeyIndex: %d", *GetTokenStoreName().ToString(), HashKey, HashToKey[HashKey].GetKeyIndex())
318   Возвращает HashToKey[HashKey]
321 Объявляет — const FNetTokenStoreKey NewKey = GetNextNetTokenStoreKey();
322 Если (NewKey.IsValid())
324   Вызывает HashToKey.Add(HashKey, NewKey)
325   Вызывает StoredStates.Add(NewKey.GetKeyIndex(), InNetTokenData)
326   Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::GetOrCreatePersistentState %ls Adding New, Hash: %llu KeyIndex: %d", *GetTokenStoreName().ToString(), HashKey, HashToKey[HashKey].GetKeyIndex())
327   Возвращает NewKey
329 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::GetOrCreatePersistentState %ls ERROR, Hash: %llu", *GetTokenStoreName().ToString(), HashKey)
330 Возвращает FNetTokenStoreKey()
```

<a id="sym-1494432"></a>

## UE::Net::TStructNetTokenDataStore::FNetSerializerRegistryDelegates::HasPostFreezeBeenCalled

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 344 · function

```
bool UE::Net::TStructNetTokenDataStore::FNetSerializerRegistryDelegates::HasPostFreezeBeenCalled() const
```

AST · строки 344–344

```
344 Возвращает bPostFreezeHasBeenCalled
```

<a id="sym-1494433"></a>

## UE::Net::TStructNetTokenDataStore::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 348 · function

```
void UE::Net::TStructNetTokenDataStore::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

AST · строки 348–368

```
350 Записывает в bPostFreezeHasBeenCalled значение true
351 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::OnPostFreezeNetSerializerRegistry %ls", *GetTokenStoreName().ToString())
352 Если (!Struct)
354   Записывает в Struct значение StaticStruct<T>()
356 Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::OnPostFreezeNetSerializerRegistry %ls Struct: %ls", *GetTokenStoreName().ToString(), *GetNameSafe(Struct))
358 Если (!Descriptor.IsValid())
360   Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
363   Записывает в Params.SkipCheckForCustomNetSerializerForStruct значение 1U
365   Записывает в Descriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(Struct, Params)
366   Вызывает UE_LOGF(LogNetToken, VeryVerbose, "TStructNetTokenDataStore::OnPostFreezeNetSerializerRegistry %ls Descriptor: %ls", *GetTokenStoreName().ToString(), Descriptor ? TEXT("Exists") : TEXT("NULL"))
```

<a id="sym-1494434"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 391 · prototype

```
void UE::Net::TStructAsNetTokenNetSerializerImpl::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494439)

Комментарий исходника

```
Iris
```

<a id="sym-1494435"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 392 · prototype

```
void UE::Net::TStructAsNetTokenNetSerializerImpl::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494440)

<a id="sym-1494436"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::Quantize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 393 · prototype

```
void UE::Net::TStructAsNetTokenNetSerializerImpl::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494441)

<a id="sym-1494437"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::Dequantize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 394 · prototype

```
void UE::Net::TStructAsNetTokenNetSerializerImpl::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494442)

<a id="sym-1494438"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::IsEqual

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 395 · prototype

```
bool UE::Net::TStructAsNetTokenNetSerializerImpl::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494443)

<a id="sym-1494439"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::Serialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 399 · function

```
void UE::Net::TStructAsNetTokenNetSerializerImpl::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 399–414

```
401 Объявляет — const FNetToken& NetToken = *reinterpret_cast<FNetToken*>(Args.Source);
404 Если (Context.IsInitializingDefaultState())
406   Завершает вызов без значения
410 Вызывает Context.GetNetTokenStore()->WriteNetTokenWithKnownType<NetTokenDataStoreT>(Context, NetToken)
413 Вызывает FNetTokenStore::AppendExport(Context, NetToken)
```

<a id="sym-1494440"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::Deserialize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 417 · function

```
void UE::Net::TStructAsNetTokenNetSerializerImpl::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 417–421

```
419 Объявляет — FNetToken& NetToken = *reinterpret_cast<FNetToken*>(Args.Target);
420 Записывает в NetToken значение Context.GetNetTokenStore()->ReadNetTokenWithKnownType<NetTokenDataStoreT>(Context)
```

<a id="sym-1494441"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::Quantize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 424 · function

```
void UE::Net::TStructAsNetTokenNetSerializerImpl::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 424–440

```
426 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
427 Объявляет — FNetToken& TargetValue = *reinterpret_cast<FNetToken*>(Args.Target);
429 Записывает в TargetValue значение FNetToken()
431 Если (NetTokenDataStoreT* NetTokenDataStore = Context.GetNetTokenStore()->GetDataStore<NetTokenDataStoreT>())
433   Записывает в TargetValue значение NetTokenDataStore->GetOrCreateToken(SourceValue)
435 Иначе
437   Вызывает UE_LOGF(LogIris, Error, "TStructAsNetTokenNetSerializerImpl<T>::Quantize Could not find required FNetTokenDataStore %ls", *NetTokenDataStoreT::GetTokenStoreName().ToString())
438   Вызывает ensure(false)
```

<a id="sym-1494442"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::Dequantize

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 443 · function

```
void UE::Net::TStructAsNetTokenNetSerializerImpl::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 443–459

```
445 Объявляет — const FNetToken& Source = *reinterpret_cast<const FNetToken*>(Args.Source);
446 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
448 Если (NetTokenDataStoreT* NetTokenDataStore = Context.GetNetTokenStore()->GetDataStore<NetTokenDataStoreT>())
450   Записывает в Target значение NetTokenDataStore->ResolveToken(Source, Context.GetRemoteNetTokenStoreState())
452 Иначе
454   Вызывает UE_LOGF(LogIris, Error, "TStructAsNetTokenNetSerializerImpl<T>::Deqquantize Could not find required FNetTokenDataStore %ls", *NetTokenDataStoreT::GetTokenStoreName().ToString())
455   Вызывает ensure(false)
457   Записывает в Target значение SourceType()
```

<a id="sym-1494443"></a>

## UE::Net::TStructAsNetTokenNetSerializerImpl::IsEqual

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/StructNetTokenDataStore.h, строка 461 · function

```
bool UE::Net::TStructAsNetTokenNetSerializerImpl::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 461–495

```
463 Если (Args.bStateIsQuantized)
465   Объявляет — const FNetToken& Value0 = *reinterpret_cast<const FNetToken*>(Args.Source0);
466   Объявляет — const FNetToken& Value1 = *reinterpret_cast<const FNetToken*>(Args.Source1);
469   Если (Value0.IsAssignedByAuthority() != Value1.IsAssignedByAuthority())
471     Объявляет — NetTokenDataStoreT* NetTokenDataStore = Context.GetNetTokenStore()->GetDataStore<NetTokenDataStoreT>();
472     Объявляет — const UE::Net::FNetTokenStoreState* RemoteNetTokenStoreState = Context.GetRemoteNetTokenStoreState();
474     Объявляет — const SourceType Source0 = NetTokenDataStore->ResolveToken(Value0, RemoteNetTokenStoreState);
475     Объявляет — const SourceType Source1 = NetTokenDataStore->ResolveToken(Value1, RemoteNetTokenStoreState);
477     Если (Source0 != Source1)
479       Возвращает false
482   Иначе
482     Если (Value0 != Value1)
484       Возвращает false
486   Возвращает true
488 Иначе
490   Объявляет — const SourceType& Value0 = *reinterpret_cast<SourceType*>(Args.Source0);
491   Объявляет — const SourceType& Value1 = *reinterpret_cast<SourceType*>(Args.Source1);
493   Возвращает Value0 == Value1
```

<a id="sym-1494444"></a>

## UE::Net::TReplicationFragment::TReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/TypedReplicationFragment.h, строка 20 · function

```
UE::Net::TReplicationFragment::TReplicationFragment(T & OwnerIn)
```

AST · строки 20–20

```
20 Инициализирует — : FReplicationFragment(EReplicationFragmentTraits::CanReceive), Owner(OwnerIn), SrcState(nullptr)
20 Пустое тело функции.
```

<a id="sym-1494445"></a>

## UE::Net::TReplicationFragment::TReplicationFragment

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/TypedReplicationFragment.h, строка 23 · function

```
UE::Net::TReplicationFragment::TReplicationFragment(T & OwnerIn,ReplicationStateT & SrcReplicationState)
```

AST · строки 23–23

```
23 Инициализирует — : FReplicationFragment(EReplicationFragmentTraits::CanReplicate), Owner(OwnerIn), SrcState(&SrcReplicationState)
23 Пустое тело функции.
```

<a id="sym-1494446"></a>

## UE::Net::TReplicationFragment::Register

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/TypedReplicationFragment.h, строка 25 · prototype

```
void UE::Net::TReplicationFragment::Register(FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494449)

<a id="sym-1494447"></a>

## UE::Net::TReplicationFragment::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/TypedReplicationFragment.h, строка 29 · prototype

```
void UE::Net::TReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494448)

Комментарий исходника

```
FReplicationFragment
```

<a id="sym-1494448"></a>

## UE::Net::TReplicationFragment::ApplyReplicatedState

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/TypedReplicationFragment.h, строка 38 · function

```
void UE::Net::TReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

AST · строки 38–46

```
41 Объявляет — const ReplicationStateT* ReplicationState = reinterpret_cast<const ReplicationStateT*>(Context.StateBufferData.ExternalStateBuffer);
45 Вызывает Owner.ApplyReplicationState(*ReplicationState, Context)
```

<a id="sym-1494449"></a>

## UE::Net::TReplicationFragment::Register

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/TypedReplicationFragment.h, строка 49 · function

```
void UE::Net::TReplicationFragment::Register(FFragmentRegistrationContext & Context)
```

AST · строки 49–52

```
51 Вызывает Context.RegisterReplicationFragment(this, ReplicationStateT::GetReplicationStateDescriptor(), SrcState)
```

<a id="sym-1494450"></a>

## UE::Net::FWorldLocations::Init

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 76 · prototype

```
void UE::Net::FWorldLocations::Init(const FWorldLocationsInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491897)

<a id="sym-1494451"></a>

## UE::Net::FWorldLocations::PostSendUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 77 · prototype

```
void UE::Net::FWorldLocations::PostSendUpdate()
```

[Разбор связанной реализации](symbols-1492.md#sym-1491898)

<a id="sym-1494452"></a>

## UE::Net::FWorldLocations::HasInfoForObject

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 80 · function

```
bool UE::Net::FWorldLocations::HasInfoForObject(FInternalNetRefIndex ObjectIndex) const
```

Возвращает результат ValidInfoIndexes.IsBitSet с аргументами ObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает ValidInfoIndexes.IsBitSet(ObjectIndex)
```

<a id="sym-1494453"></a>

## UE::Net::FWorldLocations::GetWorldLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 86 · prototype

```
FVector UE::Net::FWorldLocations::GetWorldLocation(FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494477)

Комментарий исходника

```
Returns the object's world location if it's valid or a zero vector if it's not.
```

<a id="sym-1494454"></a>

## UE::Net::FWorldLocations::GetCullDistance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 89 · prototype

```
float UE::Net::FWorldLocations::GetCullDistance(FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494478)

Комментарий исходника

```
Get the object's current cull distance.
```

<a id="sym-1494455"></a>

## UE::Net::FWorldLocations::GetWorldInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 92 · prototype

```
TOptional<FWorldLocations::FWorldInfo> UE::Net::FWorldLocations::GetWorldInfo(FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494479)

Комментарий исходника

```
Return the current stored world information of the given object, or NullOpt if the object did not register in the world location cache.
```

<a id="sym-1494456"></a>

## UE::Net::FWorldLocations::SetObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 95 · prototype

```
void UE::Net::FWorldLocations::SetObjectInfo(FInternalNetRefIndex ObjectIndex,const FVector & Location,float NetCullDistance)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491902)

Комментарий исходника

```
Set the mandatory info of a replicated root object
```

<a id="sym-1494457"></a>

## UE::Net::FWorldLocations::InitObjectInfoCache

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 98 · prototype

```
void UE::Net::FWorldLocations::InitObjectInfoCache(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491900)

Комментарий исходника

```
Assign a world information cache to the replicated object
```

<a id="sym-1494458"></a>

## UE::Net::FWorldLocations::RemoveObjectInfoCache

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 101 · prototype

```
void UE::Net::FWorldLocations::RemoveObjectInfoCache(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491901)

Комментарий исходника

```
Remove the world information cache of the replicated object
```

<a id="sym-1494459"></a>

## UE::Net::FWorldLocations::SetObjectRequiresFrequentWorldLocationUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 108 · function

```
void UE::Net::FWorldLocations::SetObjectRequiresFrequentWorldLocationUpdate(FInternalNetRefIndex ObjectIndex,bool bRequiresFrequentUpdate)
```

AST · строки 108–111

```
110 Вызывает ObjectsRequiringFrequentWorldLocationUpdate.SetBitValue(ObjectIndex, ValidInfoIndexes.GetBit(ObjectIndex) && bRequiresFrequentUpdate)
```

<a id="sym-1494460"></a>

## UE::Net::FWorldLocations::GetObjectRequiresFrequentWorldLocationUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 114 · function

```
bool UE::Net::FWorldLocations::GetObjectRequiresFrequentWorldLocationUpdate(FInternalNetRefIndex ObjectIndex) const
```

Возвращает результат ObjectsRequiringFrequentWorldLocationUpdate.GetBit с аргументами ObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает ObjectsRequiringFrequentWorldLocationUpdate.GetBit(ObjectIndex)
```

<a id="sym-1494461"></a>

## UE::Net::FWorldLocations::SetCullDistanceOverride

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 123 · prototype

```
bool UE::Net::FWorldLocations::SetCullDistanceOverride(FInternalNetRefIndex ObjectIndex,float CullDistance)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491903)

Комментарий исходника

```
Add a temporary net cull distance that will have priority over the regular net cull distance.
Returns true if the object had registered to use the world location cache and can store the override.
```

<a id="sym-1494462"></a>

## UE::Net::FWorldLocations::ClearCullDistanceOverride

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 129 · prototype

```
bool UE::Net::FWorldLocations::ClearCullDistanceOverride(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491904)

Комментарий исходника

```
Remove the temporary net cull distance override and instead use the regular net cull distance 
Returns true if the object had registered to use the world location cache and had an override value previously set
```

<a id="sym-1494463"></a>

## UE::Net::FWorldLocations::HasCullDistanceOverride

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 132 · function

```
bool UE::Net::FWorldLocations::HasCullDistanceOverride(FInternalNetRefIndex ObjectIndex) const
```

AST · строки 132–135

```
134 Возвращает ValidInfoIndexes.IsBitSet(ObjectIndex) ? GetObjectInfo(ObjectIndex).CullDistanceOverride != FLT_MAX : false
```

<a id="sym-1494464"></a>

## UE::Net::FWorldLocations::GetObjectsRequiringFrequentWorldLocationUpdate

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 138 · function

```
const FNetBitArrayView UE::Net::FWorldLocations::GetObjectsRequiringFrequentWorldLocationUpdate() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsRequiringFrequentWorldLocationUpdate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает MakeNetBitArrayView(ObjectsRequiringFrequentWorldLocationUpdate)
```

<a id="sym-1494465"></a>

## UE::Net::FWorldLocations::GetObjectsWithDirtyInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 141 · function

```
const FNetBitArrayView UE::Net::FWorldLocations::GetObjectsWithDirtyInfo() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsWithDirtyInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает MakeNetBitArrayView(ObjectsWithDirtyInfo)
```

<a id="sym-1494466"></a>

## UE::Net::FWorldLocations::GetObjectsWithWorldInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 144 · function

```
const FNetBitArrayView UE::Net::FWorldLocations::GetObjectsWithWorldInfo() const
```

Возвращает результат MakeNetBitArrayView с аргументами ValidInfoIndexes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает MakeNetBitArrayView(ValidInfoIndexes)
```

<a id="sym-1494467"></a>

## UE::Net::FWorldLocations::ResetObjectsWithDirtyInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 147 · prototype

```
void UE::Net::FWorldLocations::ResetObjectsWithDirtyInfo()
```

Комментарий исходника

```
Reset the list of objects that changed location or cull distance
```

<a id="sym-1494468"></a>

## UE::Net::FWorldLocations::LockDirtyInfoList

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 150 · prototype

```
void UE::Net::FWorldLocations::LockDirtyInfoList(bool bLock)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491905)

Комментарий исходника

```
Debug tool to track when its legal to modify the DirtyInfo list.
```

<a id="sym-1494469"></a>

## UE::Net::FWorldLocations::GetWorldMinPos

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 153 · function

```
const FVector & UE::Net::FWorldLocations::GetWorldMinPos() const
```

Границы Ctags · строки 153–153

```
153 Возвращает MinWorldPos
```

<a id="sym-1494470"></a>

## UE::Net::FWorldLocations::GetWorldMaxPos

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 154 · function

```
const FVector & UE::Net::FWorldLocations::GetWorldMaxPos() const
```

Границы Ctags · строки 154–154

```
154 Возвращает MaxWorldPos
```

<a id="sym-1494471"></a>

## UE::Net::FWorldLocations::ClampPositionToBoundary

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 157 · function

```
FVector UE::Net::FWorldLocations::ClampPositionToBoundary(const FVector & Position) const
```

AST · строки 157–160

```
159 Возвращает Position.BoundToBox(GetWorldMinPos(), GetWorldMaxPos())
```

<a id="sym-1494472"></a>

## UE::Net::FWorldLocations::IsValidLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 163 · function

```
bool UE::Net::FWorldLocations::IsValidLocation(const FVector & Location) const
```

AST · строки 163–167

```
165 Возвращает (Location.X >= MinWorldPos.X && Location.Y >= MinWorldPos.Y && Location.Z >= MinWorldPos.Z && Location.X <= MaxWorldPos.X && Location.Y <= MaxWorldPos.Y && Location.Z <= MaxWorldPos.Z)
```

<a id="sym-1494473"></a>

## UE::Net::FWorldLocations::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 169 · prototype

```
void UE::Net::FWorldLocations::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491899)

<a id="sym-1494474"></a>

## UE::Net::FWorldLocations::GetStorageIndex

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 193 · function

```
const int32 UE::Net::FWorldLocations::GetStorageIndex(FInternalNetRefIndex ObjectIndex) const
```

Возвращает результат индексирования StorageIndexes значением ObjectIndex. Проверка допустимости индекса внутри оператора [] зависит от типа StorageIndexes.

AST · строки 193–196

```
195 Возвращает StorageIndexes[ObjectIndex]
```

<a id="sym-1494475"></a>

## UE::Net::FWorldLocations::GetObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 198 · function

```
const FObjectInfo & UE::Net::FWorldLocations::GetObjectInfo(FInternalNetRefIndex ObjectIndex) const
```

Границы Ctags · строки 198–201

```
200 Возвращает StoredObjectInfo[GetStorageIndex(ObjectIndex)]
```

<a id="sym-1494476"></a>

## UE::Net::FWorldLocations::GetObjectInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 203 · function

```
FObjectInfo & UE::Net::FWorldLocations::GetObjectInfo(FInternalNetRefIndex ObjectIndex)
```

Границы Ctags · строки 203–206

```
205 Возвращает StoredObjectInfo[GetStorageIndex(ObjectIndex)]
```

<a id="sym-1494477"></a>

## UE::Net::FWorldLocations::GetWorldLocation

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 238 · function

```
FVector UE::Net::FWorldLocations::GetWorldLocation(FInternalNetRefIndex ObjectIndex) const
```

AST · строки 238–241

```
240 Возвращает ValidInfoIndexes.IsBitSet(ObjectIndex) ? GetObjectInfo(ObjectIndex).WorldLocation : FVector::Zero()
```

<a id="sym-1494478"></a>

## UE::Net::FWorldLocations::GetCullDistance

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 243 · function

```
float UE::Net::FWorldLocations::GetCullDistance(FInternalNetRefIndex ObjectIndex) const
```

AST · строки 243–252

```
245 Если (ValidInfoIndexes.IsBitSet(ObjectIndex))
247   Объявляет — const FObjectInfo& Info = GetObjectInfo(ObjectIndex);
248   Возвращает Info.CullDistanceOverride == FLT_MAX ? Info.CullDistance : Info.CullDistanceOverride
251 Возвращает 0.0f
```

<a id="sym-1494479"></a>

## UE::Net::FWorldLocations::GetWorldInfo

Source/Runtime/Net/Iris/Public/Iris/ReplicationSystem/WorldLocations.h, строка 254 · function

```
TOptional<FWorldLocations::FWorldInfo> UE::Net::FWorldLocations::GetWorldInfo(FInternalNetRefIndex ObjectIndex) const
```

AST · строки 254–267

```
256 Если (ValidInfoIndexes.IsBitSet(ObjectIndex))
258   Объявляет — const FObjectInfo& Info = GetObjectInfo(ObjectIndex);
259   Возвращает FWorldInfo { .WorldLocation = Info.WorldLocation, .CullDistance = Info.CullDistanceOverride == FLT_MAX ? Info.CullDistance : Info.CullDistanceOverride, }
266 Возвращает NullOpt
```

<a id="sym-1494480"></a>

## UE::Net::SerializeIntDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 23 · prototype

```
void UE::Net::SerializeIntDelta(FNetBitStreamWriter & Writer,const int32 Value,const int32 PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491942)

Комментарий исходника

```
All the SerializeIntDelta functions assume that the Value and PrevValue are representable using LargeBitCount. Negative values are expected to be properly represented
with set bits from LargeBitCount and up. The SmallBitCountTable should be kept relatively small as the index into it must be replicated. The SmallBitCountTableEntryCount
needs to be a power of two minus one, i.e. of the form (2^N) - 1. The LargeBitCount is treated as the last entry in the table and is used when the delta between the 
Value and PrevValue cannot be represented with any of the bit counts in the table. 0 is a valid bit count in the first entry but is only used when the Value and PrevValue
are equal.
```

<a id="sym-1494481"></a>

## UE::Net::DeserializeIntDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 29 · prototype

```
void UE::Net::DeserializeIntDelta(FNetBitStreamReader & Reader,int32 & OutValue,const int32 PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491943)

Комментарий исходника

```
All the DeserializeIntDelta functions assume that the PrevValue is representable using LargeBitCount. Negative values are expected to be properly represented with set bits from LargeBitCount and up.
The OutValue is guaranteed to also be representable using LargeBitCount. An incorrectly replicated delta will never be able to cause on overflow on the receiving side. 
This is ensured via masking and sign-bit propagation.
```

<a id="sym-1494482"></a>

## UE::Net::SerializeUintDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 35 · prototype

```
void UE::Net::SerializeUintDelta(FNetBitStreamWriter & Writer,const uint32 Value,const uint32 PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491944)

Комментарий исходника

```
All the SerializeUintDelta functions assume that the Value and PrevValue are representable using LargeBitCount. For SmallBitCountTable information see SerializeIntDelta.
@see SerializeIntDelta
```

<a id="sym-1494483"></a>

## UE::Net::DeserializeUintDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 40 · prototype

```
void UE::Net::DeserializeUintDelta(FNetBitStreamReader & Reader,uint32 & OutValue,const uint32 PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491945)

Комментарий исходника

```
All the DeserializeIntDelta functions assume that the PrevValue is representable using LargeBitCount. The OutValue is guaranteed to also be representable using LargeBitCount. 
An incorrectly replicated delta will never be able to cause on overflow on the receiving side. This is ensured via masking.
```

<a id="sym-1494484"></a>

## UE::Net::SerializeIntDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 42 · prototype

```
void UE::Net::SerializeIntDelta(FNetBitStreamWriter & Writer,const int64 Value,const int64 PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491946)

<a id="sym-1494485"></a>

## UE::Net::DeserializeIntDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 43 · prototype

```
void UE::Net::DeserializeIntDelta(FNetBitStreamReader & Reader,int64 & OutValue,const int64 PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491947)

<a id="sym-1494486"></a>

## UE::Net::SerializeUintDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 45 · prototype

```
void UE::Net::SerializeUintDelta(FNetBitStreamWriter & Writer,const uint64 Value,const uint64 PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491948)

<a id="sym-1494487"></a>

## UE::Net::DeserializeUintDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 46 · prototype

```
void UE::Net::DeserializeUintDelta(FNetBitStreamReader & Reader,uint64 & OutValue,const uint64 PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491949)

<a id="sym-1494488"></a>

## UE::Net::QuantizeSignedUnitFloat

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 55 · prototype

```
uint32 UE::Net::QuantizeSignedUnitFloat(float Value,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491950)

Комментарий исходника

```
Converts a unit float to a quantized representation using a specified bit count.
@param Value A float in range [-1.0f, 1.0f]. No clamping is performed.
@param BitCount The desired bit count of the quantized value.
@return The quantized representation. Unused top bits will be zero.
@note For bit counts > 23 the return value will use 25 bits, otherwise exactly as many bits as requested.
```

<a id="sym-1494489"></a>

## UE::Net::DequantizeSignedUnitFloat

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 63 · prototype

```
float UE::Net::DequantizeSignedUnitFloat(uint32 Value,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491951)

Комментарий исходника

```
Dequantizes the value returned from QuantizeSignedUnitFloat or DeserializeSignedUnitFloat called with the same BitCount.
@param Value The quantized value, as returned by QuantizeSignedUnitFloat.
@return The float in range [-1.0f, 1.0f] corresponding to the quantized value.
@see QuantizeSignedUnitFloat
```

<a id="sym-1494490"></a>

## UE::Net::SerializeSignedUnitFloat

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 69 · prototype

```
void UE::Net::SerializeSignedUnitFloat(FNetBitStreamWriter & Writer,uint32 Value,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494498)

Комментарий исходника

```
Serializes a signed unit float quantized with QuantizeSignedUnitFloat with the same BitCount.
@see QuantizeSignedUnitFloat
```

<a id="sym-1494491"></a>

## UE::Net::DeserializeSignedUnitFloat

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 76 · prototype

```
uint32 UE::Net::DeserializeSignedUnitFloat(FNetBitStreamReader & Reader,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494499)

Комментарий исходника

```
Deserializes a signed unit float that was serialized using SerializeSignedUnitFloat with the same BitCount.
@see SerializeSignedUnitFloat.
@see DequantizeSignedUnitFloat
```

<a id="sym-1494492"></a>

## UE::Net::SerializeSameValue

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 86 · function

```
bool UE::Net::SerializeSameValue(FNetBitStreamWriter & Writer,const T Value,const T OtherValue)
```

AST · строки 86–91

```
88 Объявляет — const uint32 IsSameValue = (Value == OtherValue ? 1U : 0U);
89 Вызывает Writer.WriteBits(IsSameValue, 1U)
90 Возвращает IsSameValue & 1
```

<a id="sym-1494493"></a>

## UE::Net::DeserializeSameValue

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 102 · function

```
bool UE::Net::DeserializeSameValue(FNetBitStreamReader & Reader,T & OutValue,const T OtherValue)
```

AST · строки 102–112

```
104 Объявляет — const uint32 IsSameValue = Reader.ReadBits(1U);
105 Если (IsSameValue)
107   Записывает в OutValue значение OtherValue
108   Возвращает true
111 Возвращает false
```

<a id="sym-1494494"></a>

## UE::Net::SerializeIntDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 115 · function

```
void UE::Net::SerializeIntDelta(FNetBitStreamWriter & Writer,const T Value,const T PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

AST · строки 115–120

```
118 Операция — using SignedType = std::conditional_t<sizeof(T) == 8, int64, int32>;
119 Возвращает SerializeIntDelta(Writer, SignedType(Value), SignedType(PrevValue), SmallBitCountTable, SmallBitCountTableEntryCount, LargeBitCount)
```

<a id="sym-1494495"></a>

## UE::Net::DeserializeIntDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 123 · function

```
void UE::Net::DeserializeIntDelta(FNetBitStreamReader & Reader,T & OutValue,const T PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

AST · строки 123–130

```
125 Операция — using SignedType = std::conditional_t<sizeof(T) == 8, int64, int32>;
127 Объявляет — SignedType Value;
128 Вызывает DeserializeIntDelta(Reader, Value, SignedType(PrevValue), SmallBitCountTable, SmallBitCountTableEntryCount, LargeBitCount)
129 Записывает в OutValue значение T(Value)
```

<a id="sym-1494496"></a>

## UE::Net::SerializeUintDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 133 · function

```
void UE::Net::SerializeUintDelta(FNetBitStreamWriter & Writer,const T Value,const T PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

AST · строки 133–138

```
136 Операция — using UnsignedType = std::conditional_t<sizeof(T) == 8, uint64, uint32>;
137 Возвращает SerializeUintDelta(Writer, UnsignedType(Value), UnsignedType(PrevValue), SmallBitCountTable, SmallBitCountTableEntryCount, LargeBitCount)
```

<a id="sym-1494497"></a>

## UE::Net::DeserializeUintDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 141 · function

```
void UE::Net::DeserializeUintDelta(FNetBitStreamReader & Reader,T & OutValue,const T PrevValue,const uint8 * SmallBitCountTable,const uint32 SmallBitCountTableEntryCount,uint8 LargeBitCount)
```

AST · строки 141–148

```
143 Операция — using UnsignedType = std::conditional_t<sizeof(T) == 8, uint64, uint32>;
145 Объявляет — UnsignedType Value;
146 Вызывает DeserializeUintDelta(Reader, Value, UnsignedType(PrevValue), SmallBitCountTable, SmallBitCountTableEntryCount, LargeBitCount)
147 Записывает в OutValue значение T(Value)
```

<a id="sym-1494498"></a>

## UE::Net::SerializeSignedUnitFloat

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 150 · function

```
void UE::Net::SerializeSignedUnitFloat(FNetBitStreamWriter & Writer,uint32 Value,uint32 BitCount)
```

AST · строки 150–165

```
152 Если (BitCount < 24U)
154   Вызывает Writer.WriteBits(Value, BitCount)
156 Иначе
158   Объявляет — const uint32 SignAndIsNotZero = Value >> 23U;
159   Вызывает Writer.WriteBits(SignAndIsNotZero, 2U)
160   Если (SignAndIsNotZero & 1U)
162     Вызывает Writer.WriteBits(Value, 23U)
```

<a id="sym-1494499"></a>

## UE::Net::DeserializeSignedUnitFloat

Source/Runtime/Net/Iris/Public/Iris/Serialization/BitPacking.h, строка 167 · function

```
uint32 UE::Net::DeserializeSignedUnitFloat(FNetBitStreamReader & Reader,uint32 BitCount)
```

AST · строки 167–187

```
169 Если (BitCount < 24U)
171   Объявляет — uint32 Value = Reader.ReadBits(BitCount);
173   Объявляет — const uint32 Mask = 1U << (BitCount - 1U);
174   Записывает в Value значение (Value ^ Mask) - Mask
175   Возвращает Value
177 Иначе
179   Объявляет — const uint32 SignAndIsNotZero = Reader.ReadBits(2U);
180   Объявляет — uint32 Value = SignAndIsNotZero << 23U;
181   Если (SignAndIsNotZero & 1U)
183     Обновляет Value операцией |= с Reader.ReadBits(23U)
185   Возвращает Value
```

<a id="sym-1494500"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FInstancedStructDescriptorCache

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 21 · prototype

```
UE::Net::Private::FInstancedStructDescriptorCache::FInstancedStructDescriptorCache()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492093)

<a id="sym-1494501"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::~FInstancedStructDescriptorCache

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 22 · prototype

```
UE::Net::Private::FInstancedStructDescriptorCache::~FInstancedStructDescriptorCache()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492094)

<a id="sym-1494502"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::SetDebugName

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 25 · prototype

```
void UE::Net::Private::FInstancedStructDescriptorCache::SetDebugName(const FString & DebugName)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492095)

Комментарий исходника

```
Name for debugging purposes
```

<a id="sym-1494503"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::SetMaxCachedDescriptorCount

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 28 · prototype

```
void UE::Net::Private::FInstancedStructDescriptorCache::SetMaxCachedDescriptorCount(int32 MaxCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492096)

Комментарий исходника

```
Set max cached descriptor count. The most recently used descriptors will be kept. MaxCount <= 0 means no limit which is the default.
```

<a id="sym-1494504"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::AddSupportedTypes

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 31 · prototype

```
void UE::Net::Private::FInstancedStructDescriptorCache::AddSupportedTypes(const TConstArrayView<TSoftObjectPtr<UScriptStruct>> & SupportedTypes)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492097)

<a id="sym-1494505"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::IsSupportedType

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 33 · prototype

```
bool UE::Net::Private::FInstancedStructDescriptorCache::IsSupportedType(const UScriptStruct * Struct) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492098)

<a id="sym-1494506"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FindDescriptor

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 36 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::FindDescriptor(FName StructPath)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492099)

Комментарий исходника

```
Find descriptor for struct with fully qualified name.
```

<a id="sym-1494507"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FindDescriptor

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 39 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::FindDescriptor(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492100)

Комментарий исходника

```
Find descriptor for struct.
```

<a id="sym-1494508"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FindOrAddDescriptor

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 42 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::FindOrAddDescriptor(FName StructPath)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492101)

Комментарий исходника

```
Find or create descriptor for struct with fully qualified name.
```

<a id="sym-1494509"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FindOrAddDescriptor

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 45 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::FindOrAddDescriptor(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492102)

Комментарий исходника

```
Find or create descriptor for struct.
```

<a id="sym-1494510"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::CreateAndCacheDescriptor

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 48 · prototype

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::CreateAndCacheDescriptor(const UScriptStruct * Struct,FName StructPath)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492103)

<a id="sym-1494511"></a>

## FInstancedStructNetSerializerConfig::FInstancedStructNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 68 · prototype

```
FInstancedStructNetSerializerConfig::FInstancedStructNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492050)

<a id="sym-1494512"></a>

## FInstancedStructNetSerializerConfig::~FInstancedStructNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 69 · prototype

```
FInstancedStructNetSerializerConfig::~FInstancedStructNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492051)

<a id="sym-1494513"></a>

## FInstancedStructNetSerializerConfig::FInstancedStructNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 71 · prototype

```
FInstancedStructNetSerializerConfig::FInstancedStructNetSerializerConfig(const FInstancedStructNetSerializerConfig &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1494514"></a>

## FInstancedStructNetSerializerConfig::operator =

Source/Runtime/Net/Iris/Public/Iris/Serialization/InstancedStructNetSerializer.h, строка 72 · prototype

```
FInstancedStructNetSerializerConfig & FInstancedStructNetSerializerConfig::operator =(const FInstancedStructNetSerializerConfig &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1494515"></a>

## FIntNetSerializerConfig::FIntNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/IntNetSerializers.h, строка 16 · function

```
FIntNetSerializerConfig::FIntNetSerializerConfig(uint8 InBitCount)
```

AST · строки 16–16

```
16 Инициализирует — : BitCount(InBitCount)
16 Пустое тело функции.
```

<a id="sym-1494516"></a>

## FIntNetSerializerConfig::FIntNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/IntNetSerializers.h, строка 17 · function

```
FIntNetSerializerConfig::FIntNetSerializerConfig()
```

AST · строки 17–17

```
17 Инициализирует — : BitCount(0)
17 Пустое тело функции.
```

<a id="sym-1494517"></a>

## UE::Net::FIrisPackageMapExports::IsEmpty

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 25 · function

```
bool UE::Net::FIrisPackageMapExports::IsEmpty() const
```

AST · строки 25–28

```
27 Возвращает References.IsEmpty() && Names.IsEmpty()
```

<a id="sym-1494518"></a>

## UE::Net::FIrisPackageMapExports::Reset

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 30 · function

```
void UE::Net::FIrisPackageMapExports::Reset()
```

AST · строки 30–34

```
32 Вызывает References.Reset()
33 Вызывает Names.Reset()
```

<a id="sym-1494519"></a>

## UE::Net::FIrisObjectReferencePackageMapReadScope::FIrisObjectReferencePackageMapReadScope

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 44 · prototype

```
UE::Net::FIrisObjectReferencePackageMapReadScope::FIrisObjectReferencePackageMapReadScope(UIrisObjectReferencePackageMap * PackageMap,const UE::Net::FIrisPackageMapExports * PackageMapExports,const UE::Net::FNetTokenResolveContext * NetTokenResolveContext)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492208)

<a id="sym-1494520"></a>

## UE::Net::FIrisObjectReferencePackageMapReadScope::~FIrisObjectReferencePackageMapReadScope

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 45 · prototype

```
UE::Net::FIrisObjectReferencePackageMapReadScope::~FIrisObjectReferencePackageMapReadScope()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492209)

<a id="sym-1494521"></a>

## UE::Net::FIrisObjectReferencePackageMapReadScope::GetPackageMap

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 46 · function

```
UIrisObjectReferencePackageMap * UE::Net::FIrisObjectReferencePackageMapReadScope::GetPackageMap()
```

AST · строки 46–46

```
46 Возвращает PackageMap
```

<a id="sym-1494522"></a>

## UE::Net::FIrisObjectReferencePackageMapWriteScope::FIrisObjectReferencePackageMapWriteScope

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 56 · prototype

```
UE::Net::FIrisObjectReferencePackageMapWriteScope::FIrisObjectReferencePackageMapWriteScope(UIrisObjectReferencePackageMap * PackageMap,UE::Net::FIrisPackageMapExports * PackageMapExports)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492210)

<a id="sym-1494523"></a>

## UE::Net::FIrisObjectReferencePackageMapWriteScope::~FIrisObjectReferencePackageMapWriteScope

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 57 · prototype

```
UE::Net::FIrisObjectReferencePackageMapWriteScope::~FIrisObjectReferencePackageMapWriteScope()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492211)

<a id="sym-1494524"></a>

## UE::Net::FIrisObjectReferencePackageMapWriteScope::GetPackageMap

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 58 · function

```
UIrisObjectReferencePackageMap * UE::Net::FIrisObjectReferencePackageMapWriteScope::GetPackageMap()
```

AST · строки 58–58

```
58 Возвращает PackageMap
```

<a id="sym-1494525"></a>

## UIrisObjectReferencePackageMap::SerializeObject

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 77 · prototype

```
bool UIrisObjectReferencePackageMap::SerializeObject(FArchive & Ar,UClass * InClass,UObject * & Obj,FNetworkGUID * OutNetGUID)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492204)

Комментарий исходника

```
We override SerializeObject in order to be able to capture object references
```

<a id="sym-1494526"></a>

## UIrisObjectReferencePackageMap::SerializeName

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 80 · prototype

```
bool UIrisObjectReferencePackageMap::SerializeName(FArchive & Ar,FName & InName)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492205)

Комментарий исходника

```
Override SerializeName in order to be able to capture name and serialize them with iris instead.
```

<a id="sym-1494527"></a>

## UIrisObjectReferencePackageMap::GetNetTokenResolveContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 82 · function

```
const UE::Net::FNetTokenResolveContext * UIrisObjectReferencePackageMap::GetNetTokenResolveContext() const
```

Применяет унарный оператор & к NetTokenResolveContext и возвращает результат.

AST · строки 82–82

```
82 Возвращает &NetTokenResolveContext
```

<a id="sym-1494528"></a>

## UIrisObjectReferencePackageMap::InitForRead

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 85 · prototype

```
void UIrisObjectReferencePackageMap::InitForRead(const UE::Net::FIrisPackageMapExports * PackageMapExports,const UE::Net::FNetTokenResolveContext & InNetTokenResolveContext)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492206)

Комментарий исходника

```
Init for read, we need to set the exports from which we are going to read our data.
```

<a id="sym-1494529"></a>

## UIrisObjectReferencePackageMap::InitForWrite

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisObjectReferencePackageMap.h, строка 88 · prototype

```
void UIrisObjectReferencePackageMap::InitForWrite(UE::Net::FIrisPackageMapExports * PackageMapExports)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492207)

Комментарий исходника

```
Init for write, all captured exports will be serialized as in index and added to the PackageMapExports for later export using iris.
```

<a id="sym-1494530"></a>

## UE::Net::FIrisPackageMapExportsUtil::Serialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 56 · prototype

```
void UE::Net::FIrisPackageMapExportsUtil::Serialize(FNetSerializationContext & Context,const QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492212)

Комментарий исходника

```
Matches NetSerializer functions
```

<a id="sym-1494531"></a>

## UE::Net::FIrisPackageMapExportsUtil::Deserialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 57 · prototype

```
void UE::Net::FIrisPackageMapExportsUtil::Deserialize(FNetSerializationContext & Context,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492213)

<a id="sym-1494532"></a>

## UE::Net::FIrisPackageMapExportsUtil::Quantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 58 · prototype

```
void UE::Net::FIrisPackageMapExportsUtil::Quantize(FNetSerializationContext & Context,const UE::Net::FIrisPackageMapExports & PackageMapExports,TArrayView<const UE::Net::FNetToken> NetTokensPendingExport,QuantizedType & Target)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492214)

<a id="sym-1494533"></a>

## UE::Net::FIrisPackageMapExportsUtil::Dequantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 59 · prototype

```
void UE::Net::FIrisPackageMapExportsUtil::Dequantize(FNetSerializationContext & Context,const QuantizedType & Source,UE::Net::FIrisPackageMapExports & PackageMapExports)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492216)

<a id="sym-1494534"></a>

## UE::Net::FIrisPackageMapExportsUtil::IsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 60 · prototype

```
bool UE::Net::FIrisPackageMapExportsUtil::IsEqual(FNetSerializationContext & Context,const QuantizedType & Value0,const QuantizedType & Value1)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492217)

<a id="sym-1494535"></a>

## UE::Net::FIrisPackageMapExportsUtil::CloneDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 61 · prototype

```
void UE::Net::FIrisPackageMapExportsUtil::CloneDynamicState(FNetSerializationContext & Context,QuantizedType & Target,const QuantizedType & Source)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492218)

<a id="sym-1494536"></a>

## UE::Net::FIrisPackageMapExportsUtil::FreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 62 · prototype

```
void UE::Net::FIrisPackageMapExportsUtil::FreeDynamicState(FNetSerializationContext & Context,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492219)

<a id="sym-1494537"></a>

## UE::Net::FIrisPackageMapExportsUtil::FreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 63 · prototype

```
void UE::Net::FIrisPackageMapExportsUtil::FreeDynamicState(QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492215)

<a id="sym-1494538"></a>

## UE::Net::FIrisPackageMapExportsUtil::CollectNetReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 64 · prototype

```
void UE::Net::FIrisPackageMapExportsUtil::CollectNetReferences(FNetSerializationContext & Context,const QuantizedType & Value,const FNetSerializerChangeMaskParam & ChangeMaskInfo,FNetReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492220)

<a id="sym-1494539"></a>

## UE::Net::FIrisPackageMapExportsUtil::Validate

Source/Runtime/Net/Iris/Public/Iris/Serialization/IrisPackageMapExportUtil.h, строка 65 · prototype

```
bool UE::Net::FIrisPackageMapExportsUtil::Validate(FNetSerializationContext &,const QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492221)

<a id="sym-1494540"></a>

## UE::Net::FNetBitStreamReader::FNetBitStreamReader

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 13 · prototype

```
UE::Net::FNetBitStreamReader::FNetBitStreamReader()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492247)

<a id="sym-1494541"></a>

## UE::Net::FNetBitStreamReader::~FNetBitStreamReader

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 14 · prototype

```
UE::Net::FNetBitStreamReader::~FNetBitStreamReader()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492248)

<a id="sym-1494542"></a>

## UE::Net::FNetBitStreamReader::InitBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 21 · prototype

```
void UE::Net::FNetBitStreamReader::InitBits(const void * Buffer,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492249)

Комментарий исходника

```
InitBits must be called before reading from the stream.
@param Buffer The buffer must be at least 4-byte aligned.
@param BitCount The number of bits that is allowed to be read from the buffer.
```

<a id="sym-1494543"></a>

## UE::Net::FNetBitStreamReader::ReadBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 28 · prototype

```
uint32 UE::Net::FNetBitStreamReader::ReadBits(uint32 BitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492250)

Комментарий исходника

```
Reads BitCount bits that are stored in the least significant bits in the return value. Other bits
will be set to zero. If the BitCount exceeds the remaining space the function will return zero 
and the stream will be marked as overflown.
```

<a id="sym-1494544"></a>

## UE::Net::FNetBitStreamReader::ReadBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 34 · function

```
bool UE::Net::FNetBitStreamReader::ReadBool()
```

AST · строки 34–34

```
34 Возвращает ReadBits(1) & 1U
```

<a id="sym-1494545"></a>

## UE::Net::FNetBitStreamReader::ReadBitStream

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 43 · prototype

```
void UE::Net::FNetBitStreamReader::ReadBitStream(uint32 * Dst,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492251)

Комментарий исходника

```
Reads BitCount bits and stores them in Dst, starting from bit offset 0. The bits will be stored
as they are stored internally in this class, i.e. bits will be written from lower to higher
memory addresses.
If the BitCount exceeds the remaining space no bits will be written to Dst and the stream will be
marked as overflown. It's up to the user to check for overflow.
```

<a id="sym-1494546"></a>

## UE::Net::FNetBitStreamReader::Seek

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 49 · prototype

```
void UE::Net::FNetBitStreamReader::Seek(uint32 BitPosition)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492252)

Комментарий исходника

```
Seek to a specific position from the start of the stream or substream. If the stream is overflown and you seek back to a position
where you can still read bits the stream will no longer be considered overflown.
```

<a id="sym-1494547"></a>

## UE::Net::FNetBitStreamReader::GetPosBytes

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 52 · function

```
uint32 UE::Net::FNetBitStreamReader::GetPosBytes() const
```

AST · строки 52–52

```
52 Возвращает (BufferBitPosition - BufferBitStartOffset + 7) >> 3U
```

<a id="sym-1494548"></a>

## UE::Net::FNetBitStreamReader::GetPosBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 55 · function

```
uint32 UE::Net::FNetBitStreamReader::GetPosBits() const
```

AST · строки 55–55

```
55 Возвращает BufferBitPosition - BufferBitStartOffset
```

<a id="sym-1494549"></a>

## UE::Net::FNetBitStreamReader::GetAbsolutePosBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 58 · function

```
uint32 UE::Net::FNetBitStreamReader::GetAbsolutePosBits() const
```

AST · строки 58–58

```
58 Возвращает BufferBitPosition
```

<a id="sym-1494550"></a>

## UE::Net::FNetBitStreamReader::GetBitsLeft

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 61 · function

```
uint32 UE::Net::FNetBitStreamReader::GetBitsLeft() const
```

AST · строки 61–61

```
61 Возвращает (OverflowBitCount ? 0U : (BufferBitCapacity - BufferBitPosition))
```

<a id="sym-1494551"></a>

## UE::Net::FNetBitStreamReader::DoOverflow

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 64 · prototype

```
void UE::Net::FNetBitStreamReader::DoOverflow()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492253)

Комментарий исходника

```
Force an overflow.
```

<a id="sym-1494552"></a>

## UE::Net::FNetBitStreamReader::IsOverflown

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 67 · function

```
bool UE::Net::FNetBitStreamReader::IsOverflown() const
```

Результат определяет оператор != для левого операнда OverflowBitCount и правого операнда 0.

AST · строки 67–67

```
67 Возвращает OverflowBitCount != 0
```

<a id="sym-1494553"></a>

## UE::Net::FNetBitStreamReader::CreateSubstream

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 79 · prototype

```
FNetBitStreamReader UE::Net::FNetBitStreamReader::CreateSubstream(uint32 MaxBitCount=~0U)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492254)

Комментарий исходника

```
Creates a substream at the current bit position. The substream must be committed or discarded. Only one active substream at a time is allowed,
but a substream can have an active substream as well. Once the substream has been commited or discarded a new substream may be created. No
reads may be performed on this stream until the substream has been committed or discarded.  

The returned FNetBitStreamReader will have similar behavior to a newly constructed regular FNetBitStreamWriter. 

@param MaxBitCount The maximum allowed bits that may be read. The value will be clamped to the number of bits left in this stream/substream. If it's a requirement a specific size is supported you can verify it with GetBitsLeft().
@return A FNetBitStreamReader.
```

<a id="sym-1494554"></a>

## UE::Net::FNetBitStreamReader::CommitSubstream

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 85 · prototype

```
void UE::Net::FNetBitStreamReader::CommitSubstream(FNetBitStreamReader & Substream)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492255)

Комментарий исходника

```
Commits a substream to this stream. Substreams that are overflown or do not belong to this stream will be ignored. 
If the substream is valid then this stream's bit position will be updated.
```

<a id="sym-1494555"></a>

## UE::Net::FNetBitStreamReader::DiscardSubstream

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 88 · prototype

```
void UE::Net::FNetBitStreamReader::DiscardSubstream(FNetBitStreamReader & Substream)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492256)

Комментарий исходника

```
Discards a substream of this stream. This stream's bit position will remain intact.
```

<a id="sym-1494556"></a>

## GetBitStreamPositionForNetTrace

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamReader.h, строка 108 · function

```
uint32 GetBitStreamPositionForNetTrace(const UE::Net::FNetBitStreamReader & Stream)
```

Возвращает результат Stream.GetAbsolutePosBits без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает Stream.GetAbsolutePosBits()
```

<a id="sym-1494557"></a>

## UE::Net::FNetBitStreamWriteScope::FNetBitStreamWriteScope

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 19 · function

```
UE::Net::FNetBitStreamWriteScope::FNetBitStreamWriteScope(FNetBitStreamWriter & InWriter,uint32 WritePos)
```

AST · строки 19–28

```
20 Инициализирует — : Writer(InWriter) , OriginalPos(InWriter.GetPosBits())
23 Ветка препроцессора — #if UE_NETBITSTREAMWRITER_VALIDATE
24   Вызывает check(!Writer.IsOverflown())
27 Вызывает Writer.Seek(WritePos)
```

<a id="sym-1494558"></a>

## UE::Net::FNetBitStreamWriteScope::~FNetBitStreamWriteScope

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 30 · function

```
UE::Net::FNetBitStreamWriteScope::~FNetBitStreamWriteScope()
```

AST · строки 30–36

```
32 Ветка препроцессора — #if UE_NETBITSTREAMWRITER_VALIDATE
33   Вызывает check(Writer.GetPosBits() <= OriginalPos)
35 Вызывает Writer.Seek(OriginalPos)
```

<a id="sym-1494559"></a>

## UE::Net::FNetBitStreamRollbackScope::FNetBitStreamRollbackScope

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 50 · function

```
UE::Net::FNetBitStreamRollbackScope::FNetBitStreamRollbackScope(FNetBitStreamWriter & InWriter)
```

AST · строки 50–54

```
51 Инициализирует — : Writer(InWriter) , StartPos(InWriter.GetPosBits())
53 Пустое тело функции.
```

<a id="sym-1494560"></a>

## UE::Net::FNetBitStreamRollbackScope::~FNetBitStreamRollbackScope

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 56 · function

```
UE::Net::FNetBitStreamRollbackScope::~FNetBitStreamRollbackScope()
```

AST · строки 56–62

```
58 Если (Writer.IsOverflown())
60   Вызывает Writer.Seek(StartPos)
```

<a id="sym-1494561"></a>

## UE::Net::FNetBitStreamRollbackScope::Rollback

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 64 · function

```
void UE::Net::FNetBitStreamRollbackScope::Rollback()
```

Передаёт управление Writer.Seek с аргументами StartPos. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Writer.Seek(StartPos)
```

<a id="sym-1494562"></a>

## UE::Net::FNetBitStreamRollbackScope::GetStartPos

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 69 · function

```
uint32 UE::Net::FNetBitStreamRollbackScope::GetStartPos() const
```

AST · строки 69–69

```
69 Возвращает StartPos
```

<a id="sym-1494563"></a>

## UE::Net::WriteUint64

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 79 · function

```
void UE::Net::WriteUint64(FNetBitStreamWriter * Writer,uint64 Value)
```

AST · строки 79–83

```
81 Вызывает Writer->WriteBits((uint32)Value, 32)
82 Вызывает Writer->WriteBits((uint32)(Value >> 32), 32)
```

<a id="sym-1494564"></a>

## UE::Net::ReadUint64

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 88 · function

```
uint64 UE::Net::ReadUint64(FNetBitStreamReader * Reader)
```

AST · строки 88–95

```
90 Объявляет — uint64 Value = Reader->ReadBits(32);
91 Объявляет — uint64 HighValue = Reader->ReadBits(32);
92 Обновляет Value операцией |= с HighValue << 32
94 Возвращает Value
```

<a id="sym-1494565"></a>

## UE::Net::WriteInt64

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 100 · function

```
void UE::Net::WriteInt64(FNetBitStreamWriter * Writer,int64 Value)
```

AST · строки 100–103

```
102 Вызывает WriteUint64(Writer, static_cast<uint64>(Value))
```

<a id="sym-1494566"></a>

## UE::Net::ReadInt64

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 108 · function

```
int64 UE::Net::ReadInt64(FNetBitStreamReader * Reader)
```

AST · строки 108–112

```
110 Объявляет — uint64 Value = ReadUint64(Reader);
111 Возвращает static_cast<int64>(Value)
```

<a id="sym-1494567"></a>

## UE::Net::WritePackedUint64

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 115 · prototype

```
void UE::Net::WritePackedUint64(FNetBitStreamWriter * Writer,uint64 Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492259)

Комментарий исходника

```
Write a uint64 using as few bytes as possible
```

<a id="sym-1494568"></a>

## UE::Net::ReadPackedUint64

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 118 · prototype

```
uint64 UE::Net::ReadPackedUint64(FNetBitStreamReader * Reader)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492260)

Комментарий исходника

```
Read a uint64 that was written using WritePackedUint64
```

<a id="sym-1494569"></a>

## UE::Net::WritePackedInt64

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 121 · prototype

```
void UE::Net::WritePackedInt64(FNetBitStreamWriter * Writer,int64 Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492261)

Комментарий исходника

```
Write an int64 using as few bytes as possible
```

<a id="sym-1494570"></a>

## UE::Net::ReadPackedInt64

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 124 · prototype

```
int64 UE::Net::ReadPackedInt64(FNetBitStreamReader * Reader)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492262)

Комментарий исходника

```
Read an int64 that was written using WritePackedInt64
```

<a id="sym-1494571"></a>

## UE::Net::WritePackedUint32

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 127 · prototype

```
void UE::Net::WritePackedUint32(FNetBitStreamWriter * Writer,uint32 Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492263)

Комментарий исходника

```
Write a uint32 using as few bytes as possible
```

<a id="sym-1494572"></a>

## UE::Net::ReadPackedUint32

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 130 · prototype

```
uint32 UE::Net::ReadPackedUint32(FNetBitStreamReader * Reader)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492264)

Комментарий исходника

```
Read a uint32 that was written using WritePackedUint32
```

<a id="sym-1494573"></a>

## UE::Net::WritePackedInt32

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 133 · prototype

```
void UE::Net::WritePackedInt32(FNetBitStreamWriter * Writer,int32 Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492265)

Комментарий исходника

```
Write an int32 using as few bytes as possible
```

<a id="sym-1494574"></a>

## UE::Net::ReadPackedInt32

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 136 · prototype

```
int32 UE::Net::ReadPackedInt32(FNetBitStreamReader * Reader)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492266)

Комментарий исходника

```
Read an int32 that was written using WritePackedInt32
```

<a id="sym-1494575"></a>

## UE::Net::WritePackedUint16

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 139 · prototype

```
void UE::Net::WritePackedUint16(FNetBitStreamWriter * Writer,uint16 Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492267)

Комментарий исходника

```
Write a uint16 using as few bits as possible
```

<a id="sym-1494576"></a>

## UE::Net::ReadPackedUint16

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 142 · prototype

```
uint16 UE::Net::ReadPackedUint16(FNetBitStreamReader * Reader)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492268)

Комментарий исходника

```
Read a uint16 that was written using WritePackedUint16
```

<a id="sym-1494577"></a>

## UE::Net::ReadString

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 145 · prototype

```
void UE::Net::ReadString(FNetBitStreamReader * Reader,FString & OutString)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492271)

Комментарий исходника

```
Read an UTF8-like encoded string into a FString. It must've been written by WriteString().
```

<a id="sym-1494578"></a>

## UE::Net::WriteString

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 148 · prototype

```
void UE::Net::WriteString(FNetBitStreamWriter * Writer,const FString & String)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492270)

Комментарий исходника

```
Write an FString as a UTF8-like encoded stream.
```

<a id="sym-1494579"></a>

## UE::Net::WriteString

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 151 · prototype

```
void UE::Net::WriteString(FNetBitStreamWriter * Writer,FStringView String)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492269)

Комментарий исходника

```
Write an FStringView as a UTF8-like encoded stream. It can be read by ReadString.
```

<a id="sym-1494580"></a>

## UE::Net::WriteVector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 154 · prototype

```
void UE::Net::WriteVector(FNetBitStreamWriter * Writer,const FVector & Vector)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492272)

Комментарий исходника

```
Write full Vector
```

<a id="sym-1494581"></a>

## UE::Net::ReadVector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 157 · prototype

```
void UE::Net::ReadVector(FNetBitStreamReader * Reader,FVector & Vector)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492273)

Комментарий исходника

```
Read full Vector
```

<a id="sym-1494582"></a>

## UE::Net::WriteVector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 160 · prototype

```
void UE::Net::WriteVector(FNetBitStreamWriter * Writer,const FVector & Vector,const FVector & DefaultValue,float Epsilon)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492274)

Комментарий исходника

```
Write vector using default value compression
```

<a id="sym-1494583"></a>

## UE::Net::ReadVector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 163 · prototype

```
void UE::Net::ReadVector(FNetBitStreamReader * Reader,FVector & OutVector,const FVector & DefaultValue)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492275)

Комментарий исходника

```
Read default value compressed vector
```

<a id="sym-1494584"></a>

## UE::Net::WriteRotator

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 166 · prototype

```
void UE::Net::WriteRotator(FNetBitStreamWriter * Writer,const FRotator & Vector)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492276)

Комментарий исходника

```
Write full Rotator
```

<a id="sym-1494585"></a>

## UE::Net::ReadRotator

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 169 · prototype

```
void UE::Net::ReadRotator(FNetBitStreamReader * Reader,FRotator & Vector)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492277)

Комментарий исходника

```
Read full Rotator
```

<a id="sym-1494586"></a>

## UE::Net::WriteRotator

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 176 · prototype

```
void UE::Net::WriteRotator(FNetBitStreamWriter * Writer,const FRotator & Rotator,const FRotator & DefaultValue,float Epsilon)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492278)

Комментарий исходника

```
Write rotator using default value compression
i.e. Only write the Vector if it differs from the provided DefaultValue, if the the diff is within the provided epsilon a single bit will be written
Note: The provided DefaultValue must match be the same on Server and Client;
```

<a id="sym-1494587"></a>

## UE::Net::ReadRotator

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 179 · prototype

```
void UE::Net::ReadRotator(FNetBitStreamReader * Reader,FRotator & OutRotator,const FRotator & DefaultValue)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492279)

Комментарий исходника

```
Read default value compressed rotator, See WriteRotator.
```

<a id="sym-1494588"></a>

## UE::Net::WriteSparseBitArray

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 190 · prototype

```
void UE::Net::WriteSparseBitArray(FNetBitStreamWriter * Writer,const uint32 * Data,uint32 BitCount,ESparseBitArraySerializationHint Hint=ESparseBitArraySerializationHint::None)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492288)

Комментарий исходника

```
Write sparse BitArray which is expected to contain mostly 0`s, if the array contains mostly 1`s passing the hint ESparseBitArraySerializationHint::ContainsMostlyOnes can be provided to flip the data before writing 
Note: BitCount and hint is not Written so the write must be matched by a corresponding Read
```

<a id="sym-1494589"></a>

## UE::Net::ReadSparseBitArray

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 195 · prototype

```
void UE::Net::ReadSparseBitArray(FNetBitStreamReader * Reader,uint32 * OutData,uint32 BitCount,ESparseBitArraySerializationHint Hint=ESparseBitArraySerializationHint::None)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492291)

Комментарий исходника

```
Read sparse BitArray which is expected to contain mostly 0`s, if the array contains mostly 1`s passing the hint ESparseBitArraySerializationHint::ContainsMostlyOnes can be provided to flip the read data
```

<a id="sym-1494590"></a>

## UE::Net::WriteSparseBitArrayDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 201 · prototype

```
void UE::Net::WriteSparseBitArrayDelta(FNetBitStreamWriter * Writer,const uint32 * Data,const uint32 * OldData,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492294)

Комментарий исходника

```
Write sparse BitArray which is expected to contain mostly 0`s, if the array contains mostly 1`s passing the hint ESparseBitArraySerializationHint::ContainsMostlyOnes can be provided to flip the data before writing 
Note: BitCount and hint is not Written so the write must be matched by a corresponding Read
```

<a id="sym-1494591"></a>

## UE::Net::ReadSparseBitArrayDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 206 · prototype

```
void UE::Net::ReadSparseBitArrayDelta(FNetBitStreamReader * Reader,uint32 * OutData,const uint32 * OldData,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492295)

Комментарий исходника

```
Read sparse BitArray which is expected to contain mostly 0`s, if the array contains mostly 1`s passing the hint ESparseBitArraySerializationHint::ContainsMostlyOnes can be provided to flip the read data
```

<a id="sym-1494592"></a>

## UE::Net::WriteSentinelBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 211 · prototype

```
void UE::Net::WriteSentinelBits(FNetBitStreamWriter * Writer,uint32 BitCount=32U)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492296)

Комментарий исходника

```
Write sentinelBits from predefined sentinel value
```

<a id="sym-1494593"></a>

## UE::Net::ReadAndVerifySentinelBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 217 · prototype

```
bool UE::Net::ReadAndVerifySentinelBits(FNetBitStreamReader * Reader,const TCHAR * ErrorString=TEXT ("Sentinel"),uint32 BitCount=32U)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492297)

<a id="sym-1494594"></a>

## UE::Net::WriteBytes

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 224 · prototype

```
void UE::Net::WriteBytes(FNetBitStreamWriter * Writer,const uint8 * Src,uint32 BytesToWrite)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492299)

Комментарий исходника

```
Write bytes
Note: The purpose of this method is for cases when we cannot guarantee that the buffer is word aligned. If buffer is known to be word aligned, it is faster to use NetBitStreamReader::WriteBitStream directly.
      Does not write the size.
```

<a id="sym-1494595"></a>

## UE::Net::ReadBytes

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 230 · prototype

```
void UE::Net::ReadBytes(FNetBitStreamReader * Reader,uint8 * Destination,uint32 BytesToRead)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492298)

Комментарий исходника

```
Read bytes into preallocated buffer
Note: The purpose of this method is for cases when we cannot guarantee that the buffer is word aligned. If buffer is known to be word aligned, it is faster to use NetBitStreamReader::ReadBitStream directly.
```

<a id="sym-1494596"></a>

## UE::Net::WriteConditionallyQuantizedVector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 233 · prototype

```
void UE::Net::WriteConditionallyQuantizedVector(FNetBitStreamWriter * Writer,const FVector & Vector,const FVector & DefaultValue,bool bQuantize)
```

Комментарий исходника

```
Send 1 bit if the vector equals the DefaultValue, otherwise write a compressed vector using Quantize10
```

<a id="sym-1494597"></a>

## UE::Net::ReadConditionallyQuantizedVector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamUtil.h, строка 236 · prototype

```
void UE::Net::ReadConditionallyQuantizedVector(FNetBitStreamReader * Reader,FVector & OutVector,const FVector & DefaultValue)
```

Комментарий исходника

```
Read a vector serialized using WriteConditionallyQuantizedVector. DefaultValue must be identical in both Read and Write calls.
```

<a id="sym-1494598"></a>

## UE::Net::FNetBitStreamWriter::FNetBitStreamWriter

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 13 · prototype

```
UE::Net::FNetBitStreamWriter::FNetBitStreamWriter()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492303)

<a id="sym-1494599"></a>

## UE::Net::FNetBitStreamWriter::~FNetBitStreamWriter

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 14 · prototype

```
UE::Net::FNetBitStreamWriter::~FNetBitStreamWriter()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492304)

<a id="sym-1494600"></a>

## UE::Net::FNetBitStreamWriter::InitBytes

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 21 · prototype

```
void UE::Net::FNetBitStreamWriter::InitBytes(void * Buffer,uint32 ByteCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492305)

Комментарий исходника

```
InitBytes must be called before writing to the stream. 
@param Buffer The buffer must be at least 4-byte aligned.
@param ByteCount The number of bytes that is allowed to be written. Must be a multiple of 4.
```

<a id="sym-1494601"></a>

## UE::Net::FNetBitStreamWriter::WriteBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 29 · prototype

```
void UE::Net::FNetBitStreamWriter::WriteBits(uint32 Value,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492306)

Комментарий исходника

```
Writes the BitCount least significant bits from Value. There's no validation of the Value, meaning
it is allowed to contain garbage in the bits that are not going to be written to the buffer.
If the BitCount exceeds the remaining space no bits will be written and the stream will be 
marked as overflown.
```

<a id="sym-1494602"></a>

## UE::Net::FNetBitStreamWriter::WriteBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 34 · prototype

```
bool UE::Net::FNetBitStreamWriter::WriteBool(bool Value)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494615)

Комментарий исходника

```
Writes a bool to the stream and returns the value of the bool
```

<a id="sym-1494603"></a>

## UE::Net::FNetBitStreamWriter::WriteBitStream

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 42 · prototype

```
void UE::Net::FNetBitStreamWriter::WriteBitStream(const uint32 * Src,uint32 SrcBitOffset,uint32 BitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492307)

Комментарий исходника

```
Writes BitCount bits from Src starting at SrcBitOffset. Assumes that Src was written to via 
this class or that bits were written in order from lowest to highest memory address. 
If the BitCount exceeds the remaining space no bits will be written and the stream will be
marked as overflown.
```

<a id="sym-1494604"></a>

## UE::Net::FNetBitStreamWriter::CommitWrites

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 48 · prototype

```
void UE::Net::FNetBitStreamWriter::CommitWrites()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492308)

Комментарий исходника

```
Commits pending writes to the buffer. Before this call, or the destruction of this instance, the buffer 
may not be up to date. Typically called after all WriteBits() calls have been made.
```

<a id="sym-1494605"></a>

## UE::Net::FNetBitStreamWriter::Seek

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 54 · prototype

```
void UE::Net::FNetBitStreamWriter::Seek(uint32 BitPosition)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492309)

Комментарий исходника

```
Seek to a specific BitPosition. If the stream is overflown and you seek back to a position
where you can still write bits the stream will no longer be considered overflown.
```

<a id="sym-1494606"></a>

## UE::Net::FNetBitStreamWriter::GetPosBytes

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 57 · function

```
uint32 UE::Net::FNetBitStreamWriter::GetPosBytes() const
```

AST · строки 57–57

```
57 Возвращает (BufferBitPosition - BufferBitStartOffset + 7) >> 3U
```

<a id="sym-1494607"></a>

## UE::Net::FNetBitStreamWriter::GetPosBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 60 · function

```
uint32 UE::Net::FNetBitStreamWriter::GetPosBits() const
```

AST · строки 60–60

```
60 Возвращает BufferBitPosition - BufferBitStartOffset
```

<a id="sym-1494608"></a>

## UE::Net::FNetBitStreamWriter::GetAbsolutePosBits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 63 · function

```
uint32 UE::Net::FNetBitStreamWriter::GetAbsolutePosBits() const
```

AST · строки 63–63

```
63 Возвращает BufferBitPosition
```

<a id="sym-1494609"></a>

## UE::Net::FNetBitStreamWriter::GetBitsLeft

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 66 · function

```
uint32 UE::Net::FNetBitStreamWriter::GetBitsLeft() const
```

AST · строки 66–66

```
66 Возвращает (OverflowBitCount ? 0U : (BufferBitCapacity - BufferBitPosition))
```

<a id="sym-1494610"></a>

## UE::Net::FNetBitStreamWriter::DoOverflow

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 69 · prototype

```
void UE::Net::FNetBitStreamWriter::DoOverflow()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492310)

Комментарий исходника

```
Force an overflow.
```

<a id="sym-1494611"></a>

## UE::Net::FNetBitStreamWriter::IsOverflown

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 72 · function

```
bool UE::Net::FNetBitStreamWriter::IsOverflown() const
```

Результат определяет оператор != для левого операнда OverflowBitCount и правого операнда 0.

AST · строки 72–72

```
72 Возвращает OverflowBitCount != 0
```

<a id="sym-1494612"></a>

## UE::Net::FNetBitStreamWriter::CreateSubstream

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 85 · prototype

```
FNetBitStreamWriter UE::Net::FNetBitStreamWriter::CreateSubstream(uint32 MaxBitCount=~0U)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492311)

Комментарий исходника

```
Creates a substream at the current bit position. The substream must be committed or discarded. Only one active substream at a time is allowed,
but a substream can have an active substream as well. Once the substream has been commited or discarded a new substream may be created. No
writes may be performed to this stream until the substream has been committed or discarded. Any write to a substream that occurs before overflow
can modify the stream buffer contents regardless of whether the stream is committed or discarded. 

The returned BitStreamWriter will have similar behavior to a newly constructed regular FNetBitStreamWriter. 

@param MaxBitCount The maximum allowed bits that may be written. The value will be clamped to the number of bits left in this stream/substream.
@return A BitStreamWriter that can be written to just like a regular BitStreamWriter.
```

<a id="sym-1494613"></a>

## UE::Net::FNetBitStreamWriter::CommitSubstream

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 91 · prototype

```
void UE::Net::FNetBitStreamWriter::CommitSubstream(FNetBitStreamWriter & Substream)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492312)

Комментарий исходника

```
Commits a substream to this stream. Substreams that are overflown or do not belong to this stream will be ignored. 
If the substream is valid then this stream's bit position will be updated. CommitWrites() is not called by this method.
```

<a id="sym-1494614"></a>

## UE::Net::FNetBitStreamWriter::DiscardSubstream

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 94 · prototype

```
void UE::Net::FNetBitStreamWriter::DiscardSubstream(FNetBitStreamWriter & Substream)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492313)

Комментарий исходника

```
Discards a substream of this stream. This stream's bit position will remain intact. The buffer may be modified anyway as mentioned in CreateSubStream().
```

<a id="sym-1494615"></a>

## UE::Net::FNetBitStreamWriter::WriteBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 110 · function

```
bool UE::Net::FNetBitStreamWriter::WriteBool(bool Value)
```

AST · строки 110–116

```
113 Объявляет — volatile int8 ValueAsInt8 = Value;
114 Вызывает WriteBits(ValueAsInt8 ? 1U : 0U, 1U)
115 Возвращает ValueAsInt8 ? true : false
```

<a id="sym-1494616"></a>

## GetBitStreamPositionForNetTrace

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetBitStreamWriter.h, строка 120 · function

```
uint32 GetBitStreamPositionForNetTrace(const UE::Net::FNetBitStreamWriter & Stream)
```

AST · строки 120–123

```
122 Возвращает (uint32(Stream.IsOverflown()) - 1U) & Stream.GetAbsolutePosBits()
```

<a id="sym-1494617"></a>

## UE::Net::FNetErrorContext::HasError

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 27 · prototype

```
bool UE::Net::FNetErrorContext::HasError() const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494626)

<a id="sym-1494618"></a>

## UE::Net::FNetErrorContext::SetError

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 30 · prototype

```
void UE::Net::FNetErrorContext::SetError(const FName Error)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492314)

Комментарий исходника

```
If an error has already been set calling this function again will be a no-op.
```

<a id="sym-1494619"></a>

## UE::Net::FNetErrorContext::GetError

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 32 · function

```
FName UE::Net::FNetErrorContext::GetError() const
```

AST · строки 32–32

```
32 Возвращает Error
```

<a id="sym-1494620"></a>

## UE::Net::FNetErrorContext::SetErrorDiagnostic

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 34 · function

```
void UE::Net::FNetErrorContext::SetErrorDiagnostic(FString InDiagnostic)
```

AST · строки 34–34

```
34 Записывает в ErrorDiagnostic значение MoveTemp(InDiagnostic)
```

<a id="sym-1494621"></a>

## UE::Net::FNetErrorContext::GetErrorDiagnostic

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 36 · function

```
const FString & UE::Net::FNetErrorContext::GetErrorDiagnostic() const
```

Границы Ctags · строки 36–36

```
36 Возвращает ErrorDiagnostic
```

<a id="sym-1494622"></a>

## UE::Net::FNetErrorContext::SetObjectHandle

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 38 · function

```
void UE::Net::FNetErrorContext::SetObjectHandle(const FNetRefHandle & InObjectHandle)
```

Выполняет присваивание ObjectHandle из InObjectHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в ObjectHandle значение InObjectHandle
```

<a id="sym-1494623"></a>

## UE::Net::FNetErrorContext::GetObjectHandle

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 40 · function

```
const FNetRefHandle & UE::Net::FNetErrorContext::GetObjectHandle() const
```

Границы Ctags · строки 40–40

```
40 Возвращает ObjectHandle
```

<a id="sym-1494624"></a>

## UE::Net::FNetErrorContext::SetErrorProtocolId

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 42 · function

```
void UE::Net::FNetErrorContext::SetErrorProtocolId(FReplicationProtocolIdentifier InProtocolId)
```

Выполняет присваивание ErrorProtocolId из InProtocolId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в ErrorProtocolId значение InProtocolId
```

<a id="sym-1494625"></a>

## UE::Net::FNetErrorContext::GetErrorProtocolId

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 44 · function

```
FReplicationProtocolIdentifier UE::Net::FNetErrorContext::GetErrorProtocolId() const
```

AST · строки 44–44

```
44 Возвращает ErrorProtocolId
```

<a id="sym-1494626"></a>

## UE::Net::FNetErrorContext::HasError

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetErrorContext.h, строка 54 · function

```
bool UE::Net::FNetErrorContext::HasError() const
```

AST · строки 54–57

```
56 Возвращает !Error.IsNone()
```

<a id="sym-1494627"></a>

## UE::Net::FNetJournal::Reset

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetJournal.h, строка 37 · function

```
void UE::Net::FNetJournal::Reset()
```

Выполняет присваивание NumEntries из 0U. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в NumEntries значение 0U
```

<a id="sym-1494628"></a>

## UE::Net::FNetJournal::AddEntry

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetJournal.h, строка 39 · prototype

```
void UE::Net::FNetJournal::AddEntry(const TCHAR * Name,uint32 BitOffset,FNetRefHandle NetRefHandle)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494630)

Комментарий исходника

```
Add entry to the journal. Only the last 32 entries are stored. The Name must be a static/permanently allocated string as the raw pointer will be stored.
```

<a id="sym-1494629"></a>

## UE::Net::FNetJournal::Print

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetJournal.h, строка 40 · prototype

```
FString UE::Net::FNetJournal::Print(const UReplicationSystem * ReplicationSystem) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492343)

<a id="sym-1494630"></a>

## UE::Net::FNetJournal::AddEntry

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetJournal.h, строка 53 · function

```
void UE::Net::FNetJournal::AddEntry(const TCHAR * Name,uint32 BitOffset,FNetRefHandle NetRefHandle)
```

AST · строки 53–57

```
55 Записывает в Entries[NumEntries & JournalMask] значение FJournalEntry({Name, NetRefHandle, BitOffset})
56 Операция — ++NumEntries
```

<a id="sym-1494631"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetReferenceCollector.h, строка 22 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(ENetReferenceCollectorTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494632"></a>

## UE::Net::FNetReferenceCollector::FNetReferenceCollector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetReferenceCollector.h, строка 37 · function

```
UE::Net::FNetReferenceCollector::FNetReferenceCollector()
```

AST · строки 37–37

```
37 Инициализирует — : Traits(ENetReferenceCollectorTraits::None)
37 Пустое тело функции.
```

<a id="sym-1494633"></a>

## UE::Net::FNetReferenceCollector::FNetReferenceCollector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetReferenceCollector.h, строка 38 · function

```
UE::Net::FNetReferenceCollector::FNetReferenceCollector(ENetReferenceCollectorTraits InTraits)
```

AST · строки 38–38

```
38 Инициализирует — : Traits(InTraits)
38 Пустое тело функции.
```

<a id="sym-1494634"></a>

## UE::Net::FNetReferenceCollector::Add

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetReferenceCollector.h, строка 40 · prototype

```
void UE::Net::FNetReferenceCollector::Add(const FNetReferenceInfo & ReferenceInfo,const FQuantizedObjectReference & Reference,const FNetSerializerChangeMaskParam & ChangeMaskInfo)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492344)

<a id="sym-1494635"></a>

## UE::Net::FNetReferenceCollector::GetCollectedReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetReferenceCollector.h, строка 42 · function

```
const FReferenceInfoArray & UE::Net::FNetReferenceCollector::GetCollectedReferences() const
```

Границы Ctags · строки 42–42

```
42 Возвращает ReferenceInfos
```

<a id="sym-1494636"></a>

## UE::Net::FNetReferenceCollector::Reset

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetReferenceCollector.h, строка 44 · function

```
void UE::Net::FNetReferenceCollector::Reset()
```

Передаёт управление ReferenceInfos.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает ReferenceInfos.Reset()
```

<a id="sym-1494637"></a>

## UE::Net::FNetSerializationContext::FNetSerializationContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 33 · prototype

```
UE::Net::FNetSerializationContext::FNetSerializationContext()
```

[Разбор связанной реализации](symbols-1495.md#sym-1494688)

<a id="sym-1494638"></a>

## UE::Net::FNetSerializationContext::FNetSerializationContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 34 · prototype

```
UE::Net::FNetSerializationContext::FNetSerializationContext(FNetBitStreamReader *,FNetBitStreamWriter *)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494687)

<a id="sym-1494639"></a>

## UE::Net::FNetSerializationContext::FNetSerializationContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 35 · prototype

```
UE::Net::FNetSerializationContext::FNetSerializationContext(FNetBitStreamReader *)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494689)

<a id="sym-1494640"></a>

## UE::Net::FNetSerializationContext::FNetSerializationContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 36 · prototype

```
UE::Net::FNetSerializationContext::FNetSerializationContext(FNetBitStreamWriter *)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494690)

<a id="sym-1494641"></a>

## UE::Net::FNetSerializationContext::GetBitStreamReader

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 38 · function

```
FNetBitStreamReader * UE::Net::FNetSerializationContext::GetBitStreamReader()
```

AST · строки 38–38

```
38 Возвращает BitStreamReader
```

<a id="sym-1494642"></a>

## UE::Net::FNetSerializationContext::GetBitStreamWriter

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 39 · function

```
FNetBitStreamWriter * UE::Net::FNetSerializationContext::GetBitStreamWriter()
```

AST · строки 39–39

```
39 Возвращает BitStreamWriter
```

<a id="sym-1494643"></a>

## UE::Net::FNetSerializationContext::MakeSubContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 41 · prototype

```
FNetSerializationContext UE::Net::FNetSerializationContext::MakeSubContext(FNetBitStreamWriter *) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494691)

<a id="sym-1494644"></a>

## UE::Net::FNetSerializationContext::MakeSubContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 42 · prototype

```
FNetSerializationContext UE::Net::FNetSerializationContext::MakeSubContext(FNetBitStreamReader *) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494692)

<a id="sym-1494645"></a>

## UE::Net::FNetSerializationContext::SetTraceCollector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 44 · function

```
void UE::Net::FNetSerializationContext::SetTraceCollector(FNetTraceCollector * InTraceCollector)
```

Выполняет присваивание TraceCollector из InTraceCollector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в TraceCollector значение InTraceCollector
```

<a id="sym-1494646"></a>

## UE::Net::FNetSerializationContext::GetTraceCollector

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 45 · function

```
FNetTraceCollector * UE::Net::FNetSerializationContext::GetTraceCollector()
```

AST · строки 45–45

```
45 Возвращает TraceCollector
```

<a id="sym-1494647"></a>

## UE::Net::FNetSerializationContext::HasError

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 47 · function

```
bool UE::Net::FNetSerializationContext::HasError() const
```

Возвращает результат ErrorContext.HasError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает ErrorContext.HasError()
```

<a id="sym-1494648"></a>

## UE::Net::FNetSerializationContext::HasErrorOrOverflow

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 48 · prototype

```
bool UE::Net::FNetSerializationContext::HasErrorOrOverflow() const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494695)

<a id="sym-1494649"></a>

## UE::Net::FNetSerializationContext::SetError

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 51 · prototype

```
void UE::Net::FNetSerializationContext::SetError(const FName Error,bool bDoOverFlow=true)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494693)

Комментарий исходника

```
If an error has already been set calling this function again will be a no-op, if bDoOverFlow is true, the function will also mark the current bitstream as overflown
```

<a id="sym-1494650"></a>

## UE::Net::FNetSerializationContext::GetError

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 52 · function

```
FName UE::Net::FNetSerializationContext::GetError() const
```

Возвращает результат ErrorContext.GetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает ErrorContext.GetError()
```

<a id="sym-1494651"></a>

## UE::Net::FNetSerializationContext::SetErrorDiagnostic

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 54 · function

```
void UE::Net::FNetSerializationContext::SetErrorDiagnostic(FString InDiagnostic)
```

AST · строки 54–54

```
54 Вызывает ErrorContext.SetErrorDiagnostic(MoveTemp(InDiagnostic))
```

<a id="sym-1494652"></a>

## UE::Net::FNetSerializationContext::GetErrorDiagnostic

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 55 · function

```
const FString & UE::Net::FNetSerializationContext::GetErrorDiagnostic() const
```

Возвращает результат ErrorContext.GetErrorDiagnostic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–55

```
55 Возвращает ErrorContext.GetErrorDiagnostic()
```

<a id="sym-1494653"></a>

## UE::Net::FNetSerializationContext::SetErrorHandleContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 58 · prototype

```
void UE::Net::FNetSerializationContext::SetErrorHandleContext(const FNetRefHandle & HandleContext)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494694)

Комментарий исходника

```
Store extra information regarding the object that triggered an error.
```

<a id="sym-1494654"></a>

## UE::Net::FNetSerializationContext::GetErrorHandleContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 59 · function

```
const FNetRefHandle & UE::Net::FNetSerializationContext::GetErrorHandleContext() const
```

Возвращает результат ErrorContext.GetObjectHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–59

```
59 Возвращает ErrorContext.GetObjectHandle()
```

<a id="sym-1494655"></a>

## UE::Net::FNetSerializationContext::SetErrorProtocolId

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 62 · function

```
void UE::Net::FNetSerializationContext::SetErrorProtocolId(FReplicationProtocolIdentifier InProtocolId)
```

Передаёт управление ErrorContext.SetErrorProtocolId с аргументами InProtocolId. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает ErrorContext.SetErrorProtocolId(InProtocolId)
```

<a id="sym-1494656"></a>

## UE::Net::FNetSerializationContext::GetErrorProtocolId

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 63 · function

```
FReplicationProtocolIdentifier UE::Net::FNetSerializationContext::GetErrorProtocolId() const
```

Возвращает результат ErrorContext.GetErrorProtocolId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает ErrorContext.GetErrorProtocolId()
```

<a id="sym-1494657"></a>

## UE::Net::FNetSerializationContext::GetErrorContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 66 · function

```
const FNetErrorContext & UE::Net::FNetSerializationContext::GetErrorContext() const
```

Границы Ctags · строки 66–66

```
66 Возвращает ErrorContext
```

<a id="sym-1494658"></a>

## UE::Net::FNetSerializationContext::ResetErrorContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 69 · function

```
void UE::Net::FNetSerializationContext::ResetErrorContext()
```

AST · строки 69–69

```
69 Записывает в ErrorContext значение FNetErrorContext()
```

<a id="sym-1494659"></a>

## UE::Net::FNetSerializationContext::AddReadJournalEntry

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 72 · prototype

```
void UE::Net::FNetSerializationContext::AddReadJournalEntry(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492360)

Комментарий исходника

```
Add entry into read journal, Name must be a static string as the pointer will be stored
```

<a id="sym-1494660"></a>

## UE::Net::FNetSerializationContext::AddReadJournalEntry

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 75 · prototype

```
void UE::Net::FNetSerializationContext::AddReadJournalEntry(const FNetDebugName * DebugName)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492361)

Комментарий исходника

```
Add entry in to error context, Name must be a static string as the pointer will be stored
```

<a id="sym-1494661"></a>

## UE::Net::FNetSerializationContext::PrintReadJournal

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 78 · prototype

```
FString UE::Net::FNetSerializationContext::PrintReadJournal()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492362)

Комментарий исходника

```
Print the ReadJournal
```

<a id="sym-1494662"></a>

## UE::Net::FNetSerializationContext::ResetReadJournal

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 80 · function

```
void UE::Net::FNetSerializationContext::ResetReadJournal()
```

Передаёт управление ReadJournal.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает ReadJournal.Reset()
```

<a id="sym-1494663"></a>

## UE::Net::FNetSerializationContext::SetIsInitState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 82 · function

```
void UE::Net::FNetSerializationContext::SetIsInitState(bool bInIsInitState)
```

Выполняет присваивание bIsInitState из bInIsInitState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bIsInitState значение bInIsInitState
```

<a id="sym-1494664"></a>

## UE::Net::FNetSerializationContext::IsInitState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 83 · function

```
bool UE::Net::FNetSerializationContext::IsInitState() const
```

AST · строки 83–83

```
83 Возвращает bIsInitState
```

<a id="sym-1494665"></a>

## UE::Net::FNetSerializationContext::SetChangeMask

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 86 · function

```
void UE::Net::FNetSerializationContext::SetChangeMask(const FNetBitArrayView * InChangeMask)
```

Выполняет присваивание ChangeMask из InChangeMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в ChangeMask значение InChangeMask
```

<a id="sym-1494666"></a>

## UE::Net::FNetSerializationContext::GetChangeMask

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 87 · function

```
const FNetBitArrayView * UE::Net::FNetSerializationContext::GetChangeMask() const
```

AST · строки 87–87

```
87 Возвращает ChangeMask
```

<a id="sym-1494667"></a>

## UE::Net::FNetSerializationContext::GetNetBlobReceiver

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 89 · function

```
INetBlobReceiver * UE::Net::FNetSerializationContext::GetNetBlobReceiver()
```

AST · строки 89–89

```
89 Возвращает NetBlobReceiver
```

<a id="sym-1494668"></a>

## UE::Net::FNetSerializationContext::SetNetBlobReceiver

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 90 · function

```
void UE::Net::FNetSerializationContext::SetNetBlobReceiver(INetBlobReceiver * InNetBlobReceiver)
```

Выполняет присваивание NetBlobReceiver из InNetBlobReceiver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в NetBlobReceiver значение InNetBlobReceiver
```

<a id="sym-1494669"></a>

## UE::Net::FNetSerializationContext::SetLocalConnectionId

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 92 · function

```
void UE::Net::FNetSerializationContext::SetLocalConnectionId(uint32 InLocalConnectionId)
```

Выполняет присваивание LocalConnectionId из InLocalConnectionId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в LocalConnectionId значение InLocalConnectionId
```

<a id="sym-1494670"></a>

## UE::Net::FNetSerializationContext::GetLocalConnectionId

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 93 · function

```
uint32 UE::Net::FNetSerializationContext::GetLocalConnectionId() const
```

AST · строки 93–93

```
93 Возвращает LocalConnectionId
```

<a id="sym-1494671"></a>

## UE::Net::FNetSerializationContext::GetLocalConnectionUserData

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 101 · prototype

```
UObject * UE::Net::FNetSerializationContext::GetLocalConnectionUserData(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492364)

Комментарий исходника

```
Retrieves the user data object associated with the local connection.

@param ConnectionId Local connection ID.
@return The user data object associated with the connection.
```

<a id="sym-1494672"></a>

## UE::Net::FNetSerializationContext::GetNetTokenStore

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 103 · prototype

```
const UE::Net::FNetTokenStore * UE::Net::FNetSerializationContext::GetNetTokenStore() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1494673"></a>

## UE::Net::FNetSerializationContext::GetNetTokenStore

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 104 · prototype

```
UE::Net::FNetTokenStore * UE::Net::FNetSerializationContext::GetNetTokenStore()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492366)

<a id="sym-1494674"></a>

## UE::Net::FNetSerializationContext::GetRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 105 · prototype

```
const UE::Net::FNetTokenStoreState * UE::Net::FNetSerializationContext::GetRemoteNetTokenStoreState() const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492367)

<a id="sym-1494675"></a>

## UE::Net::FNetSerializationContext::SetInternalContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 107 · function

```
void UE::Net::FNetSerializationContext::SetInternalContext(Private::FInternalNetSerializationContext * InInternalContext)
```

Выполняет присваивание InternalContext из InInternalContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в InternalContext значение InInternalContext
```

<a id="sym-1494676"></a>

## UE::Net::FNetSerializationContext::GetInternalContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 108 · function

```
Private::FInternalNetSerializationContext * UE::Net::FNetSerializationContext::GetInternalContext()
```

AST · строки 108–108

```
108 Возвращает InternalContext
```

<a id="sym-1494677"></a>

## UE::Net::FNetSerializationContext::SetExportContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 110 · function

```
void UE::Net::FNetSerializationContext::SetExportContext(Private::FNetExportContext * InExportContext)
```

Выполняет присваивание ExportContext из InExportContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в ExportContext значение InExportContext
```

<a id="sym-1494678"></a>

## UE::Net::FNetSerializationContext::GetExportContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 111 · function

```
Private::FNetExportContext * UE::Net::FNetSerializationContext::GetExportContext()
```

AST · строки 111–111

```
111 Возвращает ExportContext
```

<a id="sym-1494679"></a>

## UE::Net::FNetSerializationContext::SetNetStatsContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 113 · function

```
void UE::Net::FNetSerializationContext::SetNetStatsContext(Private::FNetStatsContext * InNetStatsContext)
```

Выполняет присваивание NetStatsContext из InNetStatsContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в NetStatsContext значение InNetStatsContext
```

<a id="sym-1494680"></a>

## UE::Net::FNetSerializationContext::GetNetStatsContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 114 · function

```
Private::FNetStatsContext * UE::Net::FNetSerializationContext::GetNetStatsContext()
```

AST · строки 114–114

```
114 Возвращает NetStatsContext
```

<a id="sym-1494681"></a>

## UE::Net::FNetSerializationContext::SetIsInitializingDefaultState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 116 · function

```
void UE::Net::FNetSerializationContext::SetIsInitializingDefaultState(bool bInIsInitializingDefaultState)
```

Выполняет присваивание bIsInitializingDefaultState из bInIsInitializingDefaultState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в bIsInitializingDefaultState значение bInIsInitializingDefaultState
```

<a id="sym-1494682"></a>

## UE::Net::FNetSerializationContext::IsInitializingDefaultState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 117 · function

```
bool UE::Net::FNetSerializationContext::IsInitializingDefaultState() const
```

AST · строки 117–117

```
117 Возвращает bIsInitializingDefaultState
```

<a id="sym-1494683"></a>

## UE::Net::FNetSerializationContext::SetPacketId

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 119 · function

```
void UE::Net::FNetSerializationContext::SetPacketId(int32 InPacketId)
```

Выполняет присваивание PacketId из InPacketId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в PacketId значение InPacketId
```

<a id="sym-1494684"></a>

## UE::Net::FNetSerializationContext::GetPacketId

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 120 · function

```
int32 UE::Net::FNetSerializationContext::GetPacketId() const
```

AST · строки 120–120

```
120 Возвращает PacketId
```

<a id="sym-1494685"></a>

## UE::Net::FNetSerializationContext::IsBitStreamOverflown

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 123 · prototype

```
bool UE::Net::FNetSerializationContext::IsBitStreamOverflown() const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492359)

<a id="sym-1494686"></a>

## UE::Net::FNetSerializationContext::SetBitStreamOverflow

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 124 · prototype

```
void UE::Net::FNetSerializationContext::SetBitStreamOverflow()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492363)

<a id="sym-1494687"></a>

## UE::Net::FNetSerializationContext::FNetSerializationContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 150 · function

```
UE::Net::FNetSerializationContext::FNetSerializationContext(FNetBitStreamReader * InBitStreamReader,FNetBitStreamWriter * InBitStreamWriter)
```

AST · строки 150–156

```
151 Инициализирует — : BitStreamReader(InBitStreamReader) , BitStreamWriter(InBitStreamWriter) , bIsInitState(0) , bIsInitializingDefaultState(0)
155 Пустое тело функции.
```

<a id="sym-1494688"></a>

## UE::Net::FNetSerializationContext::FNetSerializationContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 158 · function

```
UE::Net::FNetSerializationContext::FNetSerializationContext()
```

AST · строки 158–161

```
159 Инициализирует — : FNetSerializationContext(static_cast<FNetBitStreamReader*>(nullptr), static_cast<FNetBitStreamWriter*>(nullptr))
160 Пустое тело функции.
```

<a id="sym-1494689"></a>

## UE::Net::FNetSerializationContext::FNetSerializationContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 163 · function

```
UE::Net::FNetSerializationContext::FNetSerializationContext(FNetBitStreamReader * InBitStreamReader)
```

AST · строки 163–166

```
164 Инициализирует — : FNetSerializationContext(InBitStreamReader, static_cast<FNetBitStreamWriter*>(nullptr))
165 Пустое тело функции.
```

<a id="sym-1494690"></a>

## UE::Net::FNetSerializationContext::FNetSerializationContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 168 · function

```
UE::Net::FNetSerializationContext::FNetSerializationContext(FNetBitStreamWriter * InBitStreamWriter)
```

AST · строки 168–171

```
169 Инициализирует — : FNetSerializationContext(static_cast<FNetBitStreamReader*>(nullptr), InBitStreamWriter)
170 Пустое тело функции.
```

<a id="sym-1494691"></a>

## UE::Net::FNetSerializationContext::MakeSubContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 173 · function

```
FNetSerializationContext UE::Net::FNetSerializationContext::MakeSubContext(FNetBitStreamWriter * InBitStreamWriter) const
```

AST · строки 173–181

```
175 Объявляет — FNetSerializationContext SubContext(*this);
177 Записывает в SubContext.BitStreamReader значение nullptr
178 Записывает в SubContext.BitStreamWriter значение InBitStreamWriter
180 Возвращает SubContext
```

<a id="sym-1494692"></a>

## UE::Net::FNetSerializationContext::MakeSubContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 183 · function

```
FNetSerializationContext UE::Net::FNetSerializationContext::MakeSubContext(FNetBitStreamReader * InBitStreamReader) const
```

AST · строки 183–191

```
185 Объявляет — FNetSerializationContext SubContext(*this);
187 Записывает в SubContext.BitStreamReader значение InBitStreamReader
188 Записывает в SubContext.BitStreamWriter значение nullptr
190 Возвращает SubContext
```

<a id="sym-1494693"></a>

## UE::Net::FNetSerializationContext::SetError

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 193 · function

```
void UE::Net::FNetSerializationContext::SetError(const FName Error,bool bDoOverFlow)
```

AST · строки 193–200

```
195 Если (bDoOverFlow)
197   Вызывает SetBitStreamOverflow()
199 Вызывает ErrorContext.SetError(Error)
```

<a id="sym-1494694"></a>

## UE::Net::FNetSerializationContext::SetErrorHandleContext

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 202 · function

```
void UE::Net::FNetSerializationContext::SetErrorHandleContext(const FNetRefHandle & HandleContext)
```

Передаёт управление ErrorContext.SetObjectHandle с аргументами HandleContext. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает ErrorContext.SetObjectHandle(HandleContext)
```

<a id="sym-1494695"></a>

## UE::Net::FNetSerializationContext::HasErrorOrOverflow

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializationContext.h, строка 207 · function

```
bool UE::Net::FNetSerializationContext::HasErrorOrOverflow() const
```

AST · строки 207–210

```
209 Возвращает ErrorContext.HasError() || IsBitStreamOverflown()
```

<a id="sym-1494696"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializer.h, строка 369 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(ENetSerializerTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494697"></a>

## UE::Net::TNetSerializer::ConstructNetSerializer

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializer.h, строка 413 · function

```
FNetSerializer UE::Net::TNetSerializer::ConstructNetSerializer(const TCHAR * Name)
```

AST · строки 413–449

```
415 Объявляет — TNetSerializerBuilder<NetSerializerImpl> Builder;
416 Вызывает Builder.Validate()
418 Объявляет — FNetSerializer Serializer = {};
419 Записывает в Serializer.Version значение Builder.GetVersion()
420 Записывает в Serializer.Traits значение Builder.GetTraits()
422 Записывает в Serializer.Serialize значение Builder.GetSerializeFunction()
423 Записывает в Serializer.Deserialize значение Builder.GetDeserializeFunction()
424 Записывает в Serializer.SerializeDelta значение Builder.GetSerializeDeltaFunction()
425 Записывает в Serializer.DeserializeDelta значение Builder.GetDeserializeDeltaFunction()
426 Записывает в Serializer.Quantize значение Builder.GetQuantizeFunction()
427 Записывает в Serializer.Dequantize значение Builder.GetDequantizeFunction()
428 Записывает в Serializer.IsEqual значение Builder.GetIsEqualFunction()
429 Записывает в Serializer.Validate значение Builder.GetValidateFunction()
430 Записывает в Serializer.CloneDynamicState значение Builder.GetCloneDynamicStateFunction()
431 Записывает в Serializer.FreeDynamicState значение Builder.GetFreeDynamicStateFunction()
432 Записывает в Serializer.CollectNetReferences значение Builder.GetCollectNetReferencesFunction()
433 Записывает в Serializer.Apply значение Builder.GetApplyFunction()
435 Записывает в Serializer.DefaultConfig значение Builder.GetDefaultConfig()
437 Операция — static_assert(Builder.GetQuantizedTypeSize() <= std::numeric_limits<uint16>::max(), "");
438 Записывает в Serializer.QuantizedTypeSize значение static_cast<uint16>(Builder.GetQuantizedTypeSize())
439 Операция — static_assert(Builder.GetQuantizedTypeAlignment() <= std::numeric_limits<uint16>::max(), "");
440 Записывает в Serializer.QuantizedTypeAlignment значение static_cast<uint16>(Builder.GetQuantizedTypeAlignment())
442 Операция — static_assert(Builder.GetConfigTypeSize() <= std::numeric_limits<uint16>::max(), "");
443 Записывает в Serializer.ConfigTypeSize значение static_cast<uint16>(Builder.GetConfigTypeSize())
444 Операция — static_assert(Builder.GetConfigTypeAlignment() <= std::numeric_limits<uint16>::max(), "");
445 Записывает в Serializer.ConfigTypeAlignment значение static_cast<uint16>(Builder.GetConfigTypeAlignment())
447 Записывает в Serializer.Name значение Name
448 Возвращает Serializer
```

<a id="sym-1494698"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::ForElementType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 29 · function

```
UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::ForElementType()
```

AST · строки 29–29

```
29 Инициализирует — : Data(nullptr)
29 Пустое тело функции.
```

<a id="sym-1494699"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::~ForElementType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 31 · function

```
UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::~ForElementType()
```

AST · строки 31–31

```
31 Вызывает checkf(Data == nullptr, TEXT("Data allocated for dynamic states must be explictly freed"))
```

<a id="sym-1494700"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::GetAllocation

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 33 · function

```
ElementType * UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::GetAllocation() const
```

AST · строки 33–33

```
33 Возвращает Data
```

<a id="sym-1494701"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::Initialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 35 · function

```
void UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::Initialize()
```

Выполняет присваивание Data из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в Data значение nullptr
```

<a id="sym-1494702"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::ResizeAllocation

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 37 · prototype

```
void UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::ResizeAllocation(FNetSerializationContext & Context,SizeType PreviousNumElements,SizeType NumElements)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494742)

<a id="sym-1494703"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::CalculateNewCapacity

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 39 · function

```
SizeType UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::CalculateNewCapacity(SizeType NumElements) const
```

AST · строки 39–39

```
39 Возвращает NumElements
```

<a id="sym-1494704"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::HasAllocation

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 41 · function

```
bool UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::HasAllocation() const
```

AST · строки 41–41

```
41 Возвращает !!Data
```

<a id="sym-1494705"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::GetInitialCapacity

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 43 · function

```
SizeType UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::GetInitialCapacity() const
```

AST · строки 43–43

```
43 Возвращает 0
```

<a id="sym-1494706"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::ForElementType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 47 · prototype

```
UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::ForElementType(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494707"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::operator =

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 48 · prototype

```
ForElementType & UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::operator =(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494708"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::Free

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 55 · prototype

```
void UE::Net::AllocationPolicies::FElementAllocationPolicy::Free(FNetSerializationContext & Context,void * Ptr)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492370)

<a id="sym-1494709"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::Realloc

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 56 · prototype

```
void * UE::Net::AllocationPolicies::FElementAllocationPolicy::Realloc(FNetSerializationContext & Context,void * Original,SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492369)

<a id="sym-1494710"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::ForElementType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 74 · function

```
UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::ForElementType()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1494711"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::GetAllocation

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 76 · function

```
ElementType * UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::GetAllocation() const
```

AST · строки 76–83

```
78 Если (ElementType* Result = SecondaryData.GetAllocation())
80   Возвращает Result
82 Возвращает GetInlineElements()
```

<a id="sym-1494712"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::Initialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 85 · function

```
void UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::Initialize()
```

Передаёт управление SecondaryData.Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает SecondaryData.Initialize()
```

<a id="sym-1494713"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::ResizeAllocation

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 87 · prototype

```
void UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::ResizeAllocation(FNetSerializationContext & Context,SizeType PreviousNumElements,SizeType NumElements)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494743)

<a id="sym-1494714"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::CalculateNewCapacity

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 89 · prototype

```
SizeType UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::CalculateNewCapacity(SizeType NumElements) const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494744)

<a id="sym-1494715"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::HasAllocation

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 91 · function

```
bool UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::HasAllocation() const
```

Возвращает результат SecondaryData.HasAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает SecondaryData.HasAllocation()
```

<a id="sym-1494716"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::GetInitialCapacity

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 93 · function

```
SizeType UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::GetInitialCapacity() const
```

AST · строки 93–93

```
93 Возвращает NumInlineElements
```

<a id="sym-1494717"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::ForElementType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 96 · prototype

```
UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::ForElementType(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494718"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::operator =

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 97 · prototype

```
ForElementType & UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::operator =(const ForElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494719"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::GetInlineElements

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 106 · function

```
ElementType * UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::GetInlineElements() const
```

AST · строки 106–106

```
106 Возвращает (ElementType*)InlineData
```

<a id="sym-1494720"></a>

## UE::Net::FNetSerializerArrayStorage::FNetSerializerArrayStorage

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 137 · prototype

```
UE::Net::FNetSerializerArrayStorage::FNetSerializerArrayStorage()
```

[Разбор связанной реализации](symbols-1495.md#sym-1494734)

Комментарий исходника

```
Constructor - Typically not invoked as states containing FNetSerializerArrayStorage typically are zero initialized
```

<a id="sym-1494721"></a>

## UE::Net::FNetSerializerArrayStorage::AdjustSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 143 · prototype

```
void UE::Net::FNetSerializerArrayStorage::AdjustSize(FNetSerializationContext & Context,SizeType InNum)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494735)

Комментарий исходника

```
AdjustSize - Adjust the size of FNetSerializerArrayStorage as needed
The state storage in which the storage is located is expected to be in a valid state which can either be zero initialized or a previous valid state
```

<a id="sym-1494722"></a>

## UE::Net::FNetSerializerArrayStorage::Free

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 150 · prototype

```
void UE::Net::FNetSerializerArrayStorage::Free(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494736)

Комментарий исходника

```
Free - Free allocated memory and reset state. it is valid to pass in a zero-initialized state 
The state storage in which the storage is located is expected to be in a valid state which can either be zero initialized or a previous valid state.	
Should typically only be called from within a the implemntation of NetSerializer::FreeDynamicState()
```

<a id="sym-1494723"></a>

## UE::Net::FNetSerializerArrayStorage::Clone

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 158 · prototype

```
void UE::Net::FNetSerializerArrayStorage::Clone(FNetSerializationContext & Context,const ArrayType & Source)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494737)

Комментарий исходника

```
Clone - Clone dynamic storage from Source
No assumptions of the validity of the target is made, as this is typically called AFTER a memcopy is made to the target state
which invalidates all dynamic data
Should typically only be called from within a the implemntation of NetSerializer::CloneDynamicState()
```

<a id="sym-1494724"></a>

## UE::Net::FNetSerializerArrayStorage::GetData

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 160 · function

```
const ElementType * UE::Net::FNetSerializerArrayStorage::GetData() const
```

Возвращает результат AllocatorInstance.GetAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает AllocatorInstance.GetAllocation()
```

<a id="sym-1494725"></a>

## UE::Net::FNetSerializerArrayStorage::GetData

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 161 · function

```
ElementType * UE::Net::FNetSerializerArrayStorage::GetData()
```

Возвращает результат AllocatorInstance.GetAllocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает AllocatorInstance.GetAllocation()
```

<a id="sym-1494726"></a>

## UE::Net::FNetSerializerArrayStorage::Num

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 162 · function

```
SizeType UE::Net::FNetSerializerArrayStorage::Num() const
```

AST · строки 162–162

```
162 Возвращает ArrayNum
```

<a id="sym-1494727"></a>

## UE::Net::FNetSerializerAlignedStorage::AdjustSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 188 · prototype

```
void UE::Net::FNetSerializerAlignedStorage::AdjustSize(FNetSerializationContext & Context,SizeType InNum,SizeType InAlignment)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492371)

Комментарий исходника

```
AdjustSize - Adjust the size of FNetSerializerArrayStorage as needed
The state storage in which the storage is located is expected to be in a valid state which can either be zero initialized or a previous valid state
```

<a id="sym-1494728"></a>

## UE::Net::FNetSerializerAlignedStorage::Free

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 195 · prototype

```
void UE::Net::FNetSerializerAlignedStorage::Free(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492372)

Комментарий исходника

```
Free - Free allocated memory and reset state. it is valid to pass in a zero-initialized state
The state storage in which the storage is located is expected to be in a valid state which can either be zero initialized or a previous valid state.
Should typically only be called from within a the implemntation of NetSerializer::FreeDynamicState()
```

<a id="sym-1494729"></a>

## UE::Net::FNetSerializerAlignedStorage::Clone

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 203 · prototype

```
void UE::Net::FNetSerializerAlignedStorage::Clone(FNetSerializationContext & Context,const FNetSerializerAlignedStorage & Source)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492373)

Комментарий исходника

```
Clone - Clone dynamic storage from Source
No assumptions of the validity of the target is made, as this is typically called AFTER a memcopy is made to the target state
which invalidates all dynamic data
Should typically only be called from within a the implemntation of NetSerializer::CloneDynamicState()
```

<a id="sym-1494730"></a>

## UE::Net::FNetSerializerAlignedStorage::GetData

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 205 · prototype

```
const uint8 * UE::Net::FNetSerializerAlignedStorage::GetData() const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494738)

<a id="sym-1494731"></a>

## UE::Net::FNetSerializerAlignedStorage::GetData

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 206 · prototype

```
uint8 * UE::Net::FNetSerializerAlignedStorage::GetData()
```

[Разбор связанной реализации](symbols-1495.md#sym-1494739)

<a id="sym-1494732"></a>

## UE::Net::FNetSerializerAlignedStorage::Num

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 207 · prototype

```
SizeType UE::Net::FNetSerializerAlignedStorage::Num() const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494740)

<a id="sym-1494733"></a>

## UE::Net::FNetSerializerAlignedStorage::GetAlignment

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 208 · prototype

```
SizeType UE::Net::FNetSerializerAlignedStorage::GetAlignment() const
```

[Разбор связанной реализации](symbols-1495.md#sym-1494741)

<a id="sym-1494734"></a>

## UE::Net::FNetSerializerArrayStorage::FNetSerializerArrayStorage

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 220 · function

```
UE::Net::FNetSerializerArrayStorage::FNetSerializerArrayStorage()
```

AST · строки 220–224

```
221 Инициализирует — : ArrayNum(0) , ArrayMaxCapacity(AllocatorInstance.GetInitialCapacity())
223 Пустое тело функции.
```

<a id="sym-1494735"></a>

## UE::Net::FNetSerializerArrayStorage::AdjustSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 227 · function

```
void UE::Net::FNetSerializerArrayStorage::AdjustSize(FNetSerializationContext & Context,SizeType InNum)
```

AST · строки 227–240

```
229 Объявляет — const SizeType NewCapacity = AllocatorInstance.CalculateNewCapacity(InNum);
230 Вызывает AllocatorInstance.ResizeAllocation(Context, ArrayNum, NewCapacity)
231 Записывает в ArrayMaxCapacity значение NewCapacity
233 Если (NewCapacity > ArrayNum)
236   Вызывает FMemory::Memzero(GetData() + ArrayNum, (NewCapacity - ArrayNum) * sizeof(ElementType))
239 Записывает в ArrayNum значение FMath::Min(InNum, NewCapacity)
```

<a id="sym-1494736"></a>

## UE::Net::FNetSerializerArrayStorage::Free

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 243 · function

```
void UE::Net::FNetSerializerArrayStorage::Free(FNetSerializationContext & Context)
```

AST · строки 243–248

```
245 Вызывает AllocatorInstance.ResizeAllocation(Context, ArrayNum, 0)
246 Записывает в ArrayMaxCapacity значение AllocatorInstance.GetInitialCapacity()
247 Записывает в ArrayNum значение 0
```

<a id="sym-1494737"></a>

## UE::Net::FNetSerializerArrayStorage::Clone

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 251 · function

```
void UE::Net::FNetSerializerArrayStorage::Clone(FNetSerializationContext & Context,const ArrayType & Source)
```

AST · строки 251–269

```
253 Вызывает AllocatorInstance.Initialize()
255 Объявляет — const SizeType SourceNum = Source.Num();
256 Объявляет — const SizeType NewCapacity = AllocatorInstance.CalculateNewCapacity(SourceNum);
258 Вызывает AllocatorInstance.ResizeAllocation(Context, 0, NewCapacity)
259 Вызывает CopyAssignItems(GetData(), Source.GetData(), SourceNum)
261 Если (NewCapacity > SourceNum)
264   Вызывает FMemory::Memzero(GetData() + SourceNum, (NewCapacity - SourceNum) * sizeof(ElementType))
267 Записывает в ArrayMaxCapacity значение NewCapacity
268 Записывает в ArrayNum значение SourceNum
```

<a id="sym-1494738"></a>

## UE::Net::FNetSerializerAlignedStorage::GetData

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 273 · function

```
const uint8 * UE::Net::FNetSerializerAlignedStorage::GetData() const
```

AST · строки 273–276

```
275 Возвращает Data
```

<a id="sym-1494739"></a>

## UE::Net::FNetSerializerAlignedStorage::GetData

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 278 · function

```
uint8 * UE::Net::FNetSerializerAlignedStorage::GetData()
```

AST · строки 278–281

```
280 Возвращает Data
```

<a id="sym-1494740"></a>

## UE::Net::FNetSerializerAlignedStorage::Num

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 283 · function

```
FNetSerializerAlignedStorage::SizeType UE::Net::FNetSerializerAlignedStorage::Num() const
```

AST · строки 283–286

```
285 Возвращает StorageNum
```

<a id="sym-1494741"></a>

## UE::Net::FNetSerializerAlignedStorage::GetAlignment

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 288 · function

```
FNetSerializerAlignedStorage::SizeType UE::Net::FNetSerializerAlignedStorage::GetAlignment() const
```

AST · строки 288–291

```
290 Возвращает StorageAlignment
```

<a id="sym-1494742"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::ResizeAllocation

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 299 · function

```
void UE::Net::AllocationPolicies::FElementAllocationPolicy::ForElementType::ResizeAllocation(FNetSerializationContext & Context,SizeType PreviousNumElements,SizeType NumElements)
```

Границы Ctags · строки 299–316

```
301 Если (NumElements == 0)
303   Если (Data)
305     Вызывает Free(Context, Data)
306     Записывает в Data значение nullptr
309 Иначе
311   Объявляет — constexpr SIZE_T ElementSize = sizeof(ElementType);
312   Объявляет — constexpr SIZE_T ElementAlignment = alignof(ElementType);
314   Записывает в Data значение (ElementType*)Realloc(Context, Data, NumElements*ElementSize, ElementAlignment)
```

<a id="sym-1494743"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::ResizeAllocation

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 322 · function

```
void UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::ResizeAllocation(FNetSerializationContext & Context,SizeType PreviousNumElements,SizeType NumElements)
```

Границы Ctags · строки 322–352

```
325 Если (NumElements <= NumInlineElements)
328   Если (SecondaryData.GetAllocation())
330     Вызывает RelocateConstructItems<ElementType>((void*)InlineData, (ElementType*)SecondaryData.GetAllocation(), FMath::Min(PreviousNumElements, NumInlineElements))
333     Вызывает SecondaryData.ResizeAllocation(Context, 0, 0)
336 Иначе
338   Если (!SecondaryData.GetAllocation())
341     Вызывает SecondaryData.ResizeAllocation(Context, 0, NumElements)
344     Вызывает RelocateConstructItems<ElementType>((void*)SecondaryData.GetAllocation(), GetInlineElements(), PreviousNumElements)
346   Иначе
349     Вызывает SecondaryData.ResizeAllocation(Context, PreviousNumElements, NumElements)
```

<a id="sym-1494744"></a>

## UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::CalculateNewCapacity

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerArrayStorage.h, строка 356 · function

```
TInlinedElementAllocationPolicy<NumInlineElements,SecondaryAllocator>::SizeType UE::Net::AllocationPolicies::TInlinedElementAllocationPolicy::ForElementType::CalculateNewCapacity(SizeType NumElements) const
```

Границы Ctags · строки 356–360

```
359 Возвращает NumElements <= NumInlineElements ? NumInlineElements : SecondaryData.CalculateNewCapacity(NumElements)
```

<a id="sym-1494745"></a>

## UE::Net::NetSerializeDeltaDefault

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 15 · function

```
void UE::Net::NetSerializeDeltaDefault(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

Передаёт управление Serialize с аргументами Context, Args. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Serialize(Context, Args)
```

<a id="sym-1494746"></a>

## UE::Net::NetDeserializeDeltaDefault

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 22 · function

```
void UE::Net::NetDeserializeDeltaDefault(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

Передаёт управление Deserialize с аргументами Context, Args. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Deserialize(Context, Args)
```

<a id="sym-1494747"></a>

## UE::Net::NetSerializeDeltaDefault

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 29 · function

```
void UE::Net::NetSerializeDeltaDefault(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 29–44

```
31 Объявляет — FNetIsEqualArgs EqualArgs;
32 Записывает в EqualArgs.Version значение 0
33 Записывает в EqualArgs.NetSerializerConfig значение Args.NetSerializerConfig
34 Записывает в EqualArgs.Source0 значение Args.Source
35 Записывает в EqualArgs.Source1 значение Args.Prev
36 Записывает в EqualArgs.bStateIsQuantized значение true
38 Если (Context.GetBitStreamWriter()->WriteBool(IsEqual(Context, EqualArgs)))
40   Завершает вызов без значения
43 Вызывает Serialize(Context, Args)
```

<a id="sym-1494748"></a>

## UE::Net::NetDeserializeDeltaDefault

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 48 · function

```
void UE::Net::NetDeserializeDeltaDefault(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 48–80

```
50 Если (Context.GetBitStreamReader()->ReadBool())
53   Если (FreeDynamicState != NetFreeDynamicStateFunction(nullptr))
55     Объявляет — FNetFreeDynamicStateArgs FreeArgs;
56     Записывает в FreeArgs.Version значение 0
57     Записывает в FreeArgs.NetSerializerConfig значение Args.NetSerializerConfig
58     Записывает в FreeArgs.Source значение Args.Target
60     Вызывает FreeDynamicState(Context, FreeArgs)
63   Вызывает FMemory::Memcpy(reinterpret_cast<uint8*>(Args.Target), reinterpret_cast<uint8*>(Args.Prev), QuantizedTypeSize)
65   Если (CloneDynamicState != NetCloneDynamicStateFunction(nullptr))
67     Объявляет — FNetCloneDynamicStateArgs CloneArgs;
68     Записывает в CloneArgs.Version значение 0
69     Записывает в CloneArgs.NetSerializerConfig значение Args.NetSerializerConfig
70     Записывает в CloneArgs.Source значение Args.Prev
71     Записывает в CloneArgs.Target значение Args.Target
73     Вызывает CloneDynamicState(Context, CloneArgs)
76   Завершает вызов без значения
79 Вызывает Deserialize(Context, Args)
```

<a id="sym-1494749"></a>

## UE::Net::NetQuantizeDefault

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 84 · function

```
void UE::Net::NetQuantizeDefault(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 84–87

```
86 Записывает в *reinterpret_cast<T*>(Args.Target) значение *reinterpret_cast<const T*>(Args.Source)
```

<a id="sym-1494750"></a>

## UE::Net::NetDequantizeDefault

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 91 · function

```
void UE::Net::NetDequantizeDefault(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 91–94

```
93 Записывает в *reinterpret_cast<T*>(Args.Target) значение *reinterpret_cast<const T*>(Args.Source)
```

<a id="sym-1494751"></a>

## UE::Net::NetIsEqualDefault

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 98 · function

```
bool UE::Net::NetIsEqualDefault(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 98–101

```
100 Возвращает *reinterpret_cast<const T*>(Args.Source0) == *reinterpret_cast<const T*>(Args.Source1)
```

<a id="sym-1494752"></a>

## UE::Net::NetValidateDefault

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 105 · function

```
bool UE::Net::NetValidateDefault(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–108

```
107 Возвращает true
```

<a id="sym-1494753"></a>

## UE::Net::TNetSerializerBuilder::TestHasVersion

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 143 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasVersion(typename TEnableIf<std::is_same_v<decltype(& FVersion::Version) ,decltype(& U::Version) >>::Type *)
```

Комментарий исходника

```
Version check
```

<a id="sym-1494754"></a>

## UE::Net::TNetSerializerBuilder::TestHasVersion

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 144 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasVersion(...)
```

Комментарий исходника

```
Version check
```

<a id="sym-1494755"></a>

## UE::Net::TNetSerializerBuilder::TestHasCustomNetReferenceIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 147 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasCustomNetReferenceIsPresent(FTypeCheck<decltype(& U::bHasCustomNetReference) > *)
```

Комментарий исходника

```
Traits
```

<a id="sym-1494756"></a>

## UE::Net::TNetSerializerBuilder::TestHasCustomNetReferenceIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 148 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasCustomNetReferenceIsPresent(...)
```

Комментарий исходника

```
Traits
```

<a id="sym-1494757"></a>

## UE::Net::TNetSerializerBuilder::TestHasCustomNetReferenceIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 150 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasCustomNetReferenceIsBool(typename TEnableIf<std::is_same_v<decltype(& FTraits::bHasCustomNetReference) ,decltype(& U::bHasCustomNetReference) >>::Type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494758"></a>

## UE::Net::TNetSerializerBuilder::TestHasCustomNetReferenceIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 151 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasCustomNetReferenceIsBool(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494759"></a>

## UE::Net::TNetSerializerBuilder::TestUseSerializerIsEqualIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 153 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestUseSerializerIsEqualIsPresent(FTypeCheck<decltype(& U::bUseSerializerIsEqual) > *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494760"></a>

## UE::Net::TNetSerializerBuilder::TestUseSerializerIsEqualIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 154 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestUseSerializerIsEqualIsPresent(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494761"></a>

## UE::Net::TNetSerializerBuilder::TestUseSerializerIsEqualIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 156 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestUseSerializerIsEqualIsBool(typename TEnableIf<std::is_same_v<decltype(& FTraits::bUseSerializerIsEqual) ,decltype(& U::bUseSerializerIsEqual) >>::Type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494762"></a>

## UE::Net::TNetSerializerBuilder::TestUseSerializerIsEqualIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 157 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestUseSerializerIsEqualIsBool(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494763"></a>

## UE::Net::TNetSerializerBuilder::TestIsForwardingSerializerIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 159 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestIsForwardingSerializerIsPresent(FTypeCheck<decltype(& U::bIsForwardingSerializer) > *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494764"></a>

## UE::Net::TNetSerializerBuilder::TestIsForwardingSerializerIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 160 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestIsForwardingSerializerIsPresent(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494765"></a>

## UE::Net::TNetSerializerBuilder::TestIsForwardingSerializerIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 162 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestIsForwardingSerializerIsBool(typename TEnableIf<std::is_same_v<decltype(& FTraits::bIsForwardingSerializer) ,decltype(& U::bIsForwardingSerializer) >>::Type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494766"></a>

## UE::Net::TNetSerializerBuilder::TestIsForwardingSerializerIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 163 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestIsForwardingSerializerIsBool(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494767"></a>

## UE::Net::TNetSerializerBuilder::TestHasConnectionSpecificSerializationIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 165 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasConnectionSpecificSerializationIsPresent(FTypeCheck<decltype(& U::bHasConnectionSpecificSerialization) > *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494768"></a>

## UE::Net::TNetSerializerBuilder::TestHasConnectionSpecificSerializationIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 166 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasConnectionSpecificSerializationIsPresent(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494769"></a>

## UE::Net::TNetSerializerBuilder::TestHasConnectionSpecificSerializationIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 168 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasConnectionSpecificSerializationIsBool(typename TEnableIf<std::is_same_v<decltype(& FTraits::bHasConnectionSpecificSerialization) ,decltype(& U::bHasConnectionSpecificSerialization) >>::Type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494770"></a>

## UE::Net::TNetSerializerBuilder::TestHasConnectionSpecificSerializationIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 169 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasConnectionSpecificSerializationIsBool(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494771"></a>

## UE::Net::TNetSerializerBuilder::TestHasDynamicStateIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 171 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasDynamicStateIsPresent(FTypeCheck<decltype(& U::bHasDynamicState) > *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494772"></a>

## UE::Net::TNetSerializerBuilder::TestHasDynamicStateIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 172 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasDynamicStateIsPresent(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494773"></a>

## UE::Net::TNetSerializerBuilder::TestHasDynamicStateIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 174 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasDynamicStateIsBool(typename TEnableIf<std::is_same_v<decltype(& FTraits::bHasDynamicState) ,decltype(& U::bHasDynamicState) >>::Type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494774"></a>

## UE::Net::TNetSerializerBuilder::TestHasDynamicStateIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 175 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasDynamicStateIsBool(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494775"></a>

## UE::Net::TNetSerializerBuilder::TestUseDefaultDeltaIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 177 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestUseDefaultDeltaIsPresent(FTypeCheck<decltype(& U::bUseDefaultDelta) > *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494776"></a>

## UE::Net::TNetSerializerBuilder::TestUseDefaultDeltaIsPresent

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 178 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestUseDefaultDeltaIsPresent(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494777"></a>

## UE::Net::TNetSerializerBuilder::TestUseDefaultDeltaIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 180 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestUseDefaultDeltaIsBool(typename TEnableIf<std::is_same_v<decltype(& FTraits::bUseDefaultDelta) ,decltype(& U::bUseDefaultDelta) >>::Type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494778"></a>

## UE::Net::TNetSerializerBuilder::TestUseDefaultDeltaIsBool

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 181 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestUseDefaultDeltaIsBool(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494779"></a>

## UE::Net::TNetSerializerBuilder::TestHasConfigType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 184 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasConfigType(FTypeCheck<typename U::ConfigType> *)
```

Комментарий исходника

```
Type checks
```

<a id="sym-1494780"></a>

## UE::Net::TNetSerializerBuilder::TestHasConfigType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 185 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasConfigType(...)
```

Комментарий исходника

```
Type checks
```

<a id="sym-1494781"></a>

## UE::Net::TNetSerializerBuilder::TestHasSourceType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 187 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasSourceType(FTypeCheck<typename U::SourceType> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494782"></a>

## UE::Net::TNetSerializerBuilder::TestHasSourceType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 188 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasSourceType(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494783"></a>

## UE::Net::TNetSerializerBuilder::TestHasQuantizedType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 190 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasQuantizedType(FTypeCheck<typename U::QuantizedType> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494784"></a>

## UE::Net::TNetSerializerBuilder::TestHasQuantizedType

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 191 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasQuantizedType(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494785"></a>

## UE::Net::TNetSerializerBuilder::IsSourceTypePod

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 193 · function

```
bool UE::Net::TNetSerializerBuilder::IsSourceTypePod(FTypeCheck<typename U::SourceType> *)
```

AST · строки 193–193

```
193 Возвращает TIsPODType<typename U::SourceType>::Value
```

<a id="sym-1494786"></a>

## UE::Net::TNetSerializerBuilder::IsSourceTypePod

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 194 · function

```
bool UE::Net::TNetSerializerBuilder::IsSourceTypePod(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–194

```
194 Возвращает false
```

<a id="sym-1494787"></a>

## UE::Net::TNetSerializerBuilder::IsQuantizedTypePod

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 196 · function

```
bool UE::Net::TNetSerializerBuilder::IsQuantizedTypePod(FTypeCheck<typename U::QuantizedType> *)
```

AST · строки 196–196

```
196 Возвращает TIsPODType<typename U::QuantizedType>::Value
```

<a id="sym-1494788"></a>

## UE::Net::TNetSerializerBuilder::IsQuantizedTypePod

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 197 · function

```
bool UE::Net::TNetSerializerBuilder::IsQuantizedTypePod(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–197

```
197 Возвращает false
```

<a id="sym-1494789"></a>

## UE::Net::TNetSerializerBuilder::TestHasDefaultConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 200 · function

```
bool UE::Net::TNetSerializerBuilder::TestHasDefaultConfig(FTypeCheck<decltype(& U::DefaultConfig) > *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-1494790"></a>

## UE::Net::TNetSerializerBuilder::TestHasDefaultConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 201 · function

```
bool UE::Net::TNetSerializerBuilder::TestHasDefaultConfig(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 201–201

```
201 Возвращает false
```

<a id="sym-1494791"></a>

## UE::Net::TNetSerializerBuilder::TestHasSerialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 204 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasSerialize(FSignatureCheck<NetSerializeFunction,& U::Serialize> *)
```

Комментарий исходника

```
Function checks
```

<a id="sym-1494792"></a>

## UE::Net::TNetSerializerBuilder::TestHasSerialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 205 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasSerialize(...)
```

Комментарий исходника

```
Function checks
```

<a id="sym-1494793"></a>

## UE::Net::TNetSerializerBuilder::TestHasDeserialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 207 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasDeserialize(FSignatureCheck<NetDeserializeFunction,& U::Deserialize> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494794"></a>

## UE::Net::TNetSerializerBuilder::TestHasDeserialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 208 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasDeserialize(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494795"></a>

## UE::Net::TNetSerializerBuilder::TestHasSerializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 210 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasSerializeDelta(FSignatureCheck<NetSerializeDeltaFunction,& U::SerializeDelta> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494796"></a>

## UE::Net::TNetSerializerBuilder::TestHasSerializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 211 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasSerializeDelta(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494797"></a>

## UE::Net::TNetSerializerBuilder::TestHasDeserializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 213 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasDeserializeDelta(FSignatureCheck<NetDeserializeDeltaFunction,& U::DeserializeDelta> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494798"></a>

## UE::Net::TNetSerializerBuilder::TestHasDeserializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 214 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasDeserializeDelta(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494799"></a>

## UE::Net::TNetSerializerBuilder::TestHasQuantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 216 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasQuantize(FSignatureCheck<NetQuantizeFunction,& U::Quantize> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494800"></a>

## UE::Net::TNetSerializerBuilder::TestHasQuantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 217 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasQuantize(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494801"></a>

## UE::Net::TNetSerializerBuilder::TestHasDequantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 219 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasDequantize(FSignatureCheck<NetDequantizeFunction,& U::Dequantize> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494802"></a>

## UE::Net::TNetSerializerBuilder::TestHasDequantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 220 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasDequantize(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494803"></a>

## UE::Net::TNetSerializerBuilder::TestHasIsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 222 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasIsEqual(FSignatureCheck<NetIsEqualFunction,& U::IsEqual> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494804"></a>

## UE::Net::TNetSerializerBuilder::TestHasIsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 223 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasIsEqual(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494805"></a>

## UE::Net::TNetSerializerBuilder::TestHasValidate

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 225 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasValidate(FSignatureCheck<NetValidateFunction,& U::Validate> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494806"></a>

## UE::Net::TNetSerializerBuilder::TestHasValidate

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 226 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasValidate(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494807"></a>

## UE::Net::TNetSerializerBuilder::TestHasFreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 228 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasFreeDynamicState(FSignatureCheck<NetFreeDynamicStateFunction,& U::FreeDynamicState> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494808"></a>

## UE::Net::TNetSerializerBuilder::TestHasFreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 229 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasFreeDynamicState(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494809"></a>

## UE::Net::TNetSerializerBuilder::TestHasCloneDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 231 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasCloneDynamicState(FSignatureCheck<NetCloneDynamicStateFunction,& U::CloneDynamicState> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494810"></a>

## UE::Net::TNetSerializerBuilder::TestHasCloneDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 232 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasCloneDynamicState(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494811"></a>

## UE::Net::TNetSerializerBuilder::TestHasCollectNetReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 234 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasCollectNetReferences(FSignatureCheck<NetCollectNetReferencesFunction,& U::CollectNetReferences> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494812"></a>

## UE::Net::TNetSerializerBuilder::TestHasCollectNetReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 235 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasCollectNetReferences(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494813"></a>

## UE::Net::TNetSerializerBuilder::TestHasApply

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 237 · prototype

```
ETrueType UE::Net::TNetSerializerBuilder::TestHasApply(FSignatureCheck<NetApplyFunction,& U::Apply> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494814"></a>

## UE::Net::TNetSerializerBuilder::TestHasApply

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 238 · prototype

```
EFalseType UE::Net::TNetSerializerBuilder::TestHasApply(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494815"></a>

## UE::Net::TNetSerializerBuilder::GetVersion

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 285 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetVersion()
```

AST · строки 285–285

```
285 Возвращает NetSerializerImpl::Version
```

<a id="sym-1494816"></a>

## UE::Net::TNetSerializerBuilder::GetVersion

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 288 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetVersion()
```

AST · строки 288–288

```
288 Возвращает ~0U
```

<a id="sym-1494817"></a>

## UE::Net::TNetSerializerBuilder::HasCustomNetReference

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 291 · function

```
bool UE::Net::TNetSerializerBuilder::HasCustomNetReference()
```

AST · строки 291–291

```
291 Возвращает NetSerializerImpl::bHasCustomNetReference
```

<a id="sym-1494818"></a>

## UE::Net::TNetSerializerBuilder::HasCustomNetReference

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 294 · function

```
bool UE::Net::TNetSerializerBuilder::HasCustomNetReference()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 294–294

```
294 Возвращает false
```

<a id="sym-1494819"></a>

## UE::Net::TNetSerializerBuilder::UseSerializerIsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 297 · function

```
bool UE::Net::TNetSerializerBuilder::UseSerializerIsEqual()
```

AST · строки 297–297

```
297 Возвращает NetSerializerImpl::bUseSerializerIsEqual
```

<a id="sym-1494820"></a>

## UE::Net::TNetSerializerBuilder::UseSerializerIsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 300 · function

```
bool UE::Net::TNetSerializerBuilder::UseSerializerIsEqual()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 300–300

```
300 Возвращает false
```

<a id="sym-1494821"></a>

## UE::Net::TNetSerializerBuilder::IsForwardingSerializer

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 303 · function

```
bool UE::Net::TNetSerializerBuilder::IsForwardingSerializer()
```

AST · строки 303–303

```
303 Возвращает NetSerializerImpl::bIsForwardingSerializer
```

<a id="sym-1494822"></a>

## UE::Net::TNetSerializerBuilder::IsForwardingSerializer

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 306 · function

```
bool UE::Net::TNetSerializerBuilder::IsForwardingSerializer()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 306–306

```
306 Возвращает false
```

<a id="sym-1494823"></a>

## UE::Net::TNetSerializerBuilder::HasConnectionSpecificSerialization

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 309 · function

```
bool UE::Net::TNetSerializerBuilder::HasConnectionSpecificSerialization()
```

AST · строки 309–309

```
309 Возвращает NetSerializerImpl::bHasConnectionSpecificSerialization
```

<a id="sym-1494824"></a>

## UE::Net::TNetSerializerBuilder::HasConnectionSpecificSerialization

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 312 · function

```
bool UE::Net::TNetSerializerBuilder::HasConnectionSpecificSerialization()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–312

```
312 Возвращает false
```

<a id="sym-1494825"></a>

## UE::Net::TNetSerializerBuilder::HasDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 315 · function

```
bool UE::Net::TNetSerializerBuilder::HasDynamicState()
```

AST · строки 315–315

```
315 Возвращает NetSerializerImpl::bHasDynamicState
```

<a id="sym-1494826"></a>

## UE::Net::TNetSerializerBuilder::HasDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 318 · function

```
bool UE::Net::TNetSerializerBuilder::HasDynamicState()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 318–318

```
318 Возвращает false
```

<a id="sym-1494827"></a>

## UE::Net::TNetSerializerBuilder::ShouldUseDefaultDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 321 · function

```
bool UE::Net::TNetSerializerBuilder::ShouldUseDefaultDelta()
```

AST · строки 321–321

```
321 Возвращает NetSerializerImpl::bUseDefaultDelta
```

<a id="sym-1494828"></a>

## UE::Net::TNetSerializerBuilder::ShouldUseDefaultDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 324 · function

```
bool UE::Net::TNetSerializerBuilder::ShouldUseDefaultDelta()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 324–324

```
324 Возвращает true
```

<a id="sym-1494829"></a>

## UE::Net::TNetSerializerBuilder::GetSerializeFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 327 · function

```
NetSerializeFunction UE::Net::TNetSerializerBuilder::GetSerializeFunction()
```

AST · строки 327–327

```
327 Возвращает NetSerializerImpl::Serialize
```

<a id="sym-1494830"></a>

## UE::Net::TNetSerializerBuilder::GetSerializeFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 330 · function

```
NetSerializeFunction UE::Net::TNetSerializerBuilder::GetSerializeFunction()
```

Возвращает результат NetSerializeFunction с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает NetSerializeFunction(0)
```

<a id="sym-1494831"></a>

## UE::Net::TNetSerializerBuilder::GetDeserializeFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 333 · function

```
NetDeserializeFunction UE::Net::TNetSerializerBuilder::GetDeserializeFunction()
```

AST · строки 333–333

```
333 Возвращает NetSerializerImpl::Deserialize
```

<a id="sym-1494832"></a>

## UE::Net::TNetSerializerBuilder::GetDeserializeFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 336 · function

```
NetDeserializeFunction UE::Net::TNetSerializerBuilder::GetDeserializeFunction()
```

Возвращает результат NetDeserializeFunction с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает NetDeserializeFunction(0)
```

<a id="sym-1494833"></a>

## UE::Net::TNetSerializerBuilder::GetSerializeDeltaFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 341 · function

```
NetSerializeDeltaFunction UE::Net::TNetSerializerBuilder::GetSerializeDeltaFunction()
```

AST · строки 341–341

```
341 Возвращает NetSerializerImpl::SerializeDelta
```

<a id="sym-1494834"></a>

## UE::Net::TNetSerializerBuilder::GetSerializeDeltaFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 344 · function

```
NetSerializeDeltaFunction UE::Net::TNetSerializerBuilder::GetSerializeDeltaFunction()
```

AST · строки 344–344

```
344 Возвращает NetSerializeDeltaDefault<NetSerializerImpl::Serialize>
```

<a id="sym-1494835"></a>

## UE::Net::TNetSerializerBuilder::GetSerializeDeltaFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 347 · function

```
NetSerializeDeltaFunction UE::Net::TNetSerializerBuilder::GetSerializeDeltaFunction()
```

AST · строки 347–347

```
347 Возвращает NetSerializeDeltaDefault<NetSerializerImpl::Serialize, NetSerializerImpl::IsEqual>
```

<a id="sym-1494836"></a>

## UE::Net::TNetSerializerBuilder::GetSerializeDeltaFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 350 · function

```
NetSerializeDeltaFunction UE::Net::TNetSerializerBuilder::GetSerializeDeltaFunction()
```

AST · строки 350–350

```
350 Возвращает NetSerializeDeltaDefault<NetSerializerImpl::Serialize, NetIsEqualDefault<typename NetSerializerImpl::SourceType> >
```

<a id="sym-1494837"></a>

## UE::Net::TNetSerializerBuilder::GetDeserializeDeltaFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 354 · function

```
NetDeserializeDeltaFunction UE::Net::TNetSerializerBuilder::GetDeserializeDeltaFunction(const T * =nullptr)
```

AST · строки 354–354

```
354 Возвращает NetSerializerImpl::DeserializeDelta
```

<a id="sym-1494838"></a>

## UE::Net::TNetSerializerBuilder::GetDeserializeDeltaFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 357 · function

```
NetDeserializeDeltaFunction UE::Net::TNetSerializerBuilder::GetDeserializeDeltaFunction(const void * =nullptr)
```

AST · строки 357–357

```
357 Возвращает NetDeserializeDeltaDefault<NetSerializerImpl::Deserialize>
```

<a id="sym-1494839"></a>

## UE::Net::TNetSerializerBuilder::GetDeserializeDeltaFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 360 · function

```
NetDeserializeDeltaFunction UE::Net::TNetSerializerBuilder::GetDeserializeDeltaFunction(const void * =nullptr)
```

AST · строки 360–360

```
360 Возвращает NetDeserializeDeltaDefault<GetQuantizedTypeSize(), NetSerializerImpl::Deserialize, NetSerializerImpl::FreeDynamicState, NetSerializerImpl::CloneDynamicState>
```

<a id="sym-1494840"></a>

## UE::Net::TNetSerializerBuilder::GetDeserializeDeltaFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 363 · function

```
NetDeserializeDeltaFunction UE::Net::TNetSerializerBuilder::GetDeserializeDeltaFunction(const void * =nullptr)
```

AST · строки 363–363

```
363 Возвращает NetDeserializeDeltaDefault<GetQuantizedTypeSize(), NetSerializerImpl::Deserialize, NetFreeDynamicStateFunction(nullptr), NetCloneDynamicStateFunction(nullptr)>
```

<a id="sym-1494841"></a>

## UE::Net::TNetSerializerBuilder::GetQuantizeFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 367 · function

```
NetQuantizeFunction UE::Net::TNetSerializerBuilder::GetQuantizeFunction()
```

AST · строки 367–367

```
367 Возвращает NetSerializerImpl::Quantize
```

<a id="sym-1494842"></a>

## UE::Net::TNetSerializerBuilder::GetQuantizeFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 370 · function

```
NetQuantizeFunction UE::Net::TNetSerializerBuilder::GetQuantizeFunction()
```

AST · строки 370–370

```
370 Возвращает NetQuantizeDefault<typename NetSerializerImpl::SourceType>
```

<a id="sym-1494843"></a>

## UE::Net::TNetSerializerBuilder::GetDequantizeFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 374 · function

```
NetDequantizeFunction UE::Net::TNetSerializerBuilder::GetDequantizeFunction()
```

AST · строки 374–374

```
374 Возвращает NetSerializerImpl::Dequantize
```

<a id="sym-1494844"></a>

## UE::Net::TNetSerializerBuilder::GetDequantizeFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 377 · function

```
NetDequantizeFunction UE::Net::TNetSerializerBuilder::GetDequantizeFunction()
```

AST · строки 377–377

```
377 Возвращает NetDequantizeDefault<typename NetSerializerImpl::SourceType>
```

<a id="sym-1494845"></a>

## UE::Net::TNetSerializerBuilder::GetIsEqualFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 381 · function

```
NetIsEqualFunction UE::Net::TNetSerializerBuilder::GetIsEqualFunction()
```

AST · строки 381–381

```
381 Возвращает NetSerializerImpl::IsEqual
```

<a id="sym-1494846"></a>

## UE::Net::TNetSerializerBuilder::GetIsEqualFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 384 · function

```
NetIsEqualFunction UE::Net::TNetSerializerBuilder::GetIsEqualFunction()
```

AST · строки 384–384

```
384 Возвращает NetIsEqualDefault<typename NetSerializerImpl::SourceType>
```

<a id="sym-1494847"></a>

## UE::Net::TNetSerializerBuilder::GetValidateFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 388 · function

```
NetValidateFunction UE::Net::TNetSerializerBuilder::GetValidateFunction()
```

AST · строки 388–388

```
388 Возвращает NetSerializerImpl::Validate
```

<a id="sym-1494848"></a>

## UE::Net::TNetSerializerBuilder::GetValidateFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 391 · function

```
NetValidateFunction UE::Net::TNetSerializerBuilder::GetValidateFunction()
```

AST · строки 391–391

```
391 Возвращает NetValidateDefault<>
```

<a id="sym-1494849"></a>

## UE::Net::TNetSerializerBuilder::GetCollectNetReferencesFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 394 · function

```
NetCollectNetReferencesFunction UE::Net::TNetSerializerBuilder::GetCollectNetReferencesFunction()
```

AST · строки 394–394

```
394 Возвращает NetSerializerImpl::CollectNetReferences
```

<a id="sym-1494850"></a>

## UE::Net::TNetSerializerBuilder::GetCollectNetReferencesFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 397 · function

```
NetCollectNetReferencesFunction UE::Net::TNetSerializerBuilder::GetCollectNetReferencesFunction()
```

Возвращает результат NetCollectNetReferencesFunction с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает NetCollectNetReferencesFunction(nullptr)
```

<a id="sym-1494851"></a>

## UE::Net::TNetSerializerBuilder::GetApplyFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 400 · function

```
NetApplyFunction UE::Net::TNetSerializerBuilder::GetApplyFunction()
```

AST · строки 400–400

```
400 Возвращает NetSerializerImpl::Apply
```

<a id="sym-1494852"></a>

## UE::Net::TNetSerializerBuilder::GetApplyFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 403 · function

```
NetApplyFunction UE::Net::TNetSerializerBuilder::GetApplyFunction()
```

Возвращает результат NetApplyFunction с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает NetApplyFunction(nullptr)
```

<a id="sym-1494853"></a>

## UE::Net::TNetSerializerBuilder::GetCloneDynamicStateFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 407 · function

```
NetCloneDynamicStateFunction UE::Net::TNetSerializerBuilder::GetCloneDynamicStateFunction()
```

AST · строки 407–407

```
407 Возвращает NetSerializerImpl::CloneDynamicState
```

<a id="sym-1494854"></a>

## UE::Net::TNetSerializerBuilder::GetCloneDynamicStateFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 410 · function

```
NetCloneDynamicStateFunction UE::Net::TNetSerializerBuilder::GetCloneDynamicStateFunction()
```

Возвращает результат NetCloneDynamicStateFunction с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает NetCloneDynamicStateFunction(nullptr)
```

<a id="sym-1494855"></a>

## UE::Net::TNetSerializerBuilder::GetFreeDynamicStateFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 414 · function

```
NetFreeDynamicStateFunction UE::Net::TNetSerializerBuilder::GetFreeDynamicStateFunction()
```

AST · строки 414–414

```
414 Возвращает NetSerializerImpl::FreeDynamicState
```

<a id="sym-1494856"></a>

## UE::Net::TNetSerializerBuilder::GetFreeDynamicStateFunction

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 417 · function

```
NetFreeDynamicStateFunction UE::Net::TNetSerializerBuilder::GetFreeDynamicStateFunction()
```

Возвращает результат NetFreeDynamicStateFunction с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–417

```
417 Возвращает NetFreeDynamicStateFunction(nullptr)
```

<a id="sym-1494857"></a>

## UE::Net::TNetSerializerBuilder::GetDefaultConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 421 · function

```
const FNetSerializerConfig * UE::Net::TNetSerializerBuilder::GetDefaultConfig()
```

Применяет унарный оператор & к NetSerializerImpl::DefaultConfig и возвращает результат.

AST · строки 421–421

```
421 Возвращает &NetSerializerImpl::DefaultConfig
```

<a id="sym-1494858"></a>

## UE::Net::TNetSerializerBuilder::GetDefaultConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 424 · function

```
FNetSerializerConfig * UE::Net::TNetSerializerBuilder::GetDefaultConfig()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 424–424

```
424 Возвращает nullptr
```

<a id="sym-1494859"></a>

## UE::Net::TNetSerializerBuilder::GetConfigTypeSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 428 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetConfigTypeSize()
```

Возвращает результат sizeof с аргументами typename NetSerializerImpl::ConfigType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает sizeof(typename NetSerializerImpl::ConfigType)
```

<a id="sym-1494860"></a>

## UE::Net::TNetSerializerBuilder::GetConfigTypeSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 431 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetConfigTypeSize()
```

AST · строки 431–431

```
431 Возвращает 0
```

<a id="sym-1494861"></a>

## UE::Net::TNetSerializerBuilder::GetConfigTypeAlignment

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 434 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetConfigTypeAlignment()
```

Возвращает результат alignof с аргументами typename NetSerializerImpl::ConfigType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает alignof(typename NetSerializerImpl::ConfigType)
```

<a id="sym-1494862"></a>

## UE::Net::TNetSerializerBuilder::GetConfigTypeAlignment

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 437 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetConfigTypeAlignment()
```

AST · строки 437–437

```
437 Возвращает 1
```

<a id="sym-1494863"></a>

## UE::Net::TNetSerializerBuilder::GetQuantizedTypeSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 440 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetQuantizedTypeSize()
```

Возвращает результат sizeof с аргументами typename NetSerializerImpl::QuantizedType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–440

```
440 Возвращает sizeof(typename NetSerializerImpl::QuantizedType)
```

<a id="sym-1494864"></a>

## UE::Net::TNetSerializerBuilder::GetQuantizedTypeSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 443 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetQuantizedTypeSize()
```

AST · строки 443–443

```
443 Возвращает std::is_same_v<void, typename NetSerializerImpl::SourceType> ? uint32(0) : sizeof(std::conditional_t<std::is_same_v<void, typename NetSerializerImpl::SourceType>, uint8, typename NetSerializerImpl::SourceType>)
```

<a id="sym-1494865"></a>

## UE::Net::TNetSerializerBuilder::GetQuantizedTypeSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 446 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetQuantizedTypeSize()
```

AST · строки 446–446

```
446 Возвращает 0
```

<a id="sym-1494866"></a>

## UE::Net::TNetSerializerBuilder::GetQuantizedTypeAlignment

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 449 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetQuantizedTypeAlignment()
```

Возвращает результат alignof с аргументами typename NetSerializerImpl::QuantizedType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–449

```
449 Возвращает alignof(typename NetSerializerImpl::QuantizedType)
```

<a id="sym-1494867"></a>

## UE::Net::TNetSerializerBuilder::GetQuantizedTypeAlignment

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 452 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetQuantizedTypeAlignment()
```

Возвращает результат alignof с аргументами std::conditional_t<std::is_same_v<void, typename NetSerializerImpl::SourceType>, uint8, typename NetSerializerImpl::SourceType>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–452

```
452 Возвращает alignof(std::conditional_t<std::is_same_v<void, typename NetSerializerImpl::SourceType>, uint8, typename NetSerializerImpl::SourceType>)
```

<a id="sym-1494868"></a>

## UE::Net::TNetSerializerBuilder::GetQuantizedTypeAlignment

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 455 · function

```
uint32 UE::Net::TNetSerializerBuilder::GetQuantizedTypeAlignment()
```

AST · строки 455–455

```
455 Возвращает 1
```

<a id="sym-1494869"></a>

## UE::Net::TNetSerializerBuilder::GetTraits

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 457 · function

```
ENetSerializerTraits UE::Net::TNetSerializerBuilder::GetTraits()
```

AST · строки 457–468

```
459 Объявляет — ENetSerializerTraits Traits = ENetSerializerTraits::None;
460 Обновляет Traits операцией |= с (IsForwardingSerializer() ? ENetSerializerTraits::IsForwardingSerializer : ENetSerializerTraits::None)
461 Обновляет Traits операцией |= с (HasConnectionSpecificSerialization() ? ENetSerializerTraits::HasConnectionSpecificSerialization : ENetSerializerTraits::None)
462 Обновляет Traits операцией |= с (HasCustomNetReference() ? ENetSerializerTraits::HasCustomNetReference : ENetSerializerTraits::None)
463 Обновляет Traits операцией |= с (HasDynamicState() ? ENetSerializerTraits::HasDynamicState : ENetSerializerTraits::None)
464 Обновляет Traits операцией |= с (UseSerializerIsEqual() ? ENetSerializerTraits::UseSerializerIsEqual : ENetSerializerTraits::None)
465 Обновляет Traits операцией |= с (HasApply ? ENetSerializerTraits::HasApply : ENetSerializerTraits::None)
467 Возвращает Traits
```

<a id="sym-1494870"></a>

## UE::Net::TNetSerializerBuilder::Validate

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 470 · function

```
void UE::Net::TNetSerializerBuilder::Validate()
```

AST · строки 470–505

```
472 Операция — static_assert(HasVersion, "FNetSerializer must have a 'static constexpr uint32 Version' member.");
474 Операция — static_assert(!IsForwardingSerializerIsPresent || IsForwardingSerializerIsBool, "FNetSerializer bIsForwardingSerializer member should be declared as 'static constexpr bool bIsForwardingSerializer'.");
475 Операция — static_assert(!HasConnectionSpecificSerializationIsPresent || HasConnectionSpecificSerializationIsBool, "FNetSerializer bHasConnectionSpecificSerialization member should be declared as 'static constexpr bool bHasConnectionSpecificSerialization'.");
476 Операция — static_assert(!HasCustomNetReferenceIsPresent || HasCustomNetReferenceIsBool, "FNetSerializer bHasCustomNetReference member should be declared as 'static constexpr bool bHasCustomNetReference'.");
477 Операция — static_assert(!HasDynamicStateIsPresent || HasDynamicStateIsBool, "FNetSerializer bHasDynamicState member should be declared as 'static constexpr bool bHasDynamicState'.");
479 Операция — static_assert(HasConfigType, "FNetSerializer must have a ConfigType.");
480 Операция — static_assert(GetConfigTypeSize() <= TNumericLimits<decltype(FNetSerializer::ConfigTypeSize)>::Max() , "FNetSerializer NetSerializerConfig type is too large.");
481 Операция — static_assert(GetConfigTypeAlignment() <= TNumericLimits<decltype(FNetSerializer::ConfigTypeAlignment)>::Max() , "FNetSerializer NetSerializerConfig type has too large alignment requirements.");
483 Операция — static_assert(HasSourceType, "FNetSerializer must have a SourceType.");
484 Операция — static_assert(!HasQuantizedType || QuantizedTypeIsPod, "QuantizedType in FNetSerializer must be POD.");
485 Операция — static_assert(GetQuantizedTypeSize() <= TNumericLimits<decltype(FNetSerializer::QuantizedTypeSize)>::Max() , "FNetSerializer quantized type is too large.");
486 Операция — static_assert(GetQuantizedTypeAlignment() <= TNumericLimits<decltype(FNetSerializer::QuantizedTypeAlignment)>::Max() , "FNetSerializer quantized type has too large alignment requirements.");
488 Операция — static_assert(HasSerialize, "FNetSerializer must implement Serialize.");
489 Операция — static_assert(HasDeserialize, "FNetSerializer must implement Deserialize.");
491 Операция — static_assert(HasSerializeDelta == HasDeserializeDelta, "FNetSerializer should implement both SerializeDelta and DeserializeDelta or none of them.");
493 Операция — static_assert(HasQuantize || SourceTypeIsPod, "FNetSerializer must implement Quantize and Dequantize when SourceType isn't POD.");
494 Операция — static_assert(!HasQuantizedType || (HasQuantize && HasDequantize), "FNetSerializer must implement Quantize and Dequantize when it has a QuantizedType.");
495 Операция — static_assert(HasQuantize == HasDequantize, "FNetSerializer must implement both Quantize and Dequantize or none of them.");
496 Операция — static_assert(!HasQuantize || HasIsEqual, "FNetSerializer must implement IsEqual when it has Quantize.");
498 Операция — static_assert(!HasCustomNetReference() || (HasCustomNetReference() && HasCollectNetReferences), "FNetSerializer with bHasCustomNetReference = true must implement CollectNetReferences method.");
500 Операция — static_assert(!HasDynamicStateIsBool || (HasFreeDynamicState && HasCloneDynamicState), "FNetSerializer must implement CloneDynamicState and FreeDynamicState when it has dynamic state.");
502 Операция — static_assert(!UseDefaultDeltaIsPresent || UseDefaultDeltaIsBool, "FNetSerializer bUseDefaultDelta member should be declared as 'static constexpr bool bUseDefaultDelta'.");
504 Вызывает ValidateForwardingSerializer()
```

<a id="sym-1494871"></a>

## UE::Net::TNetSerializerBuilder::ValidateForwardingSerializer

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 509 · function

```
void UE::Net::TNetSerializerBuilder::ValidateForwardingSerializer()
```

AST · строки 509–522

```
511 Операция — static_assert(HasSerialize, "Forwarding FNetSerializer must implement Serialize.");
512 Операция — static_assert(HasDeserialize, "Forwarding FNetSerializer must implement Deserialize.");
513 Операция — static_assert(HasSerializeDelta, "Forwarding FNetSerializer must implement SerializeDelta.");
514 Операция — static_assert(HasDeserializeDelta, "Forwarding FNetSerializer must implement DeserializeDelta.");
515 Операция — static_assert(HasQuantize, "Forwarding FNetSerializer must implement Quantize.");
516 Операция — static_assert(HasDequantize, "Forwarding FNetSerializer must implement Dequantize.");
517 Операция — static_assert(HasIsEqual, "Forwarding FNetSerializer must implement IsEqual.");
518 Операция — static_assert(HasValidate, "Forwarding FNetSerializer must implement Validate.");
519 Операция — static_assert(HasCloneDynamicState, "Forwarding FNetSerializer must implement CloneDynamicState.");
520 Операция — static_assert(HasFreeDynamicState, "Forwarding FNetSerializer must implement FreeDynamicState.");
521 Операция — static_assert(HasCollectNetReferences, "Forwarding FNetSerializer must implement CollectNetReferences.");
```

<a id="sym-1494872"></a>

## UE::Net::TNetSerializerBuilder::ValidateForwardingSerializer

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerBuilder.inl, строка 525 · function

```
void UE::Net::TNetSerializerBuilder::ValidateForwardingSerializer()
```

AST · строки 525–527

```
526 Пустое тело функции.
```

<a id="sym-1494873"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerConfig.h, строка 13 · prototype

```
ENUM_CLASS_FLAGS(ENetSerializerConfigTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1494874"></a>

## FNetSerializerConfig::FNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerConfig.h, строка 20 · function

```
FNetSerializerConfig::FNetSerializerConfig()
```

AST · строки 20–22

```
21 Инициализирует — : ConfigTraits(ENetSerializerConfigTraits::None)
22 Пустое тело функции.
```

<a id="sym-1494875"></a>

## FNetSerializerConfig::~FNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerConfig.h, строка 24 · prototype

```
FNetSerializerConfig::~FNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492368)

<a id="sym-1494876"></a>

## UE::Net::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 28 · prototype

```
UE::Net::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492375)

<a id="sym-1494877"></a>

## UE::Net::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 30 · prototype

```
UE::Net::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates(EFlags Flags)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492374)

<a id="sym-1494878"></a>

## UE::Net::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 33 · prototype

```
UE::Net::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492376)

Комментарий исходника

```
Implement a destructor to unregister your NetSerializers.
```

<a id="sym-1494879"></a>

## UE::Net::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 42 · prototype

```
void UE::Net::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492377)

Комментарий исходника

```
Pre freeze can be called before there are any serializers registered.
At this point it's fine to register custom serializers for structs, but if you
need a descriptor for a struct as a helper for your serializer you need to wait
until post freeze.
```

<a id="sym-1494880"></a>

## UE::Net::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 49 · prototype

```
void UE::Net::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492378)

Комментарий исходника

```
Post freeze is called after all loaded modules, including this one, has
registered their serializers. At this point you should be able to get
a descriptor for a struct that contains types that your module depends on.
```

<a id="sym-1494881"></a>

## UE::Net::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 56 · prototype

```
void UE::Net::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492379)

Комментарий исходника

```
OnLoadedModulesUpdated delegate will be called every time a module has been loaded or unloaded
It gives the serializer an opportunity to update cached data that could be affected by loading or unloading modules.
NOTE: It will only be called if the EFlags::ShouldBindLoadedModulesUpdatedDelegate is set
```

<a id="sym-1494882"></a>

## UE::Net::FNetSerializerRegistryDelegates::PreFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 61 · prototype

```
void UE::Net::FNetSerializerRegistryDelegates::PreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492380)

<a id="sym-1494883"></a>

## UE::Net::FNetSerializerRegistryDelegates::PostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 62 · prototype

```
void UE::Net::FNetSerializerRegistryDelegates::PostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492381)

<a id="sym-1494884"></a>

## UE::Net::FNetSerializerRegistryDelegates::LoadedModulesUpdated

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializerDelegates.h, строка 63 · prototype

```
void UE::Net::FNetSerializerRegistryDelegates::LoadedModulesUpdated()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492382)

<a id="sym-1494885"></a>

## FStructNetSerializerConfig::FStructNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializers.h, строка 41 · prototype

```
FStructNetSerializerConfig::FStructNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492383)

<a id="sym-1494886"></a>

## FStructNetSerializerConfig::~FStructNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializers.h, строка 42 · prototype

```
FStructNetSerializerConfig::~FStructNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492384)

<a id="sym-1494887"></a>

## FStructNetSerializerConfig::FStructNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializers.h, строка 44 · prototype

```
FStructNetSerializerConfig::FStructNetSerializerConfig(const FStructNetSerializerConfig &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1494888"></a>

## FStructNetSerializerConfig::FStructNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializers.h, строка 45 · prototype

```
FStructNetSerializerConfig::FStructNetSerializerConfig(FStructNetSerializerConfig &&)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1494889"></a>

## FStructNetSerializerConfig::operator =

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializers.h, строка 47 · prototype

```
FStructNetSerializerConfig & FStructNetSerializerConfig::operator =(const FStructNetSerializerConfig &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1494890"></a>

## FStructNetSerializerConfig::operator =

Source/Runtime/Net/Iris/Public/Iris/Serialization/NetSerializers.h, строка 48 · prototype

```
FStructNetSerializerConfig & FStructNetSerializerConfig::operator =(FStructNetSerializerConfig &&)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1494891"></a>

## UE::Net::ReadNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/Serialization/ObjectNetSerializer.h, строка 46 · prototype

```
FNetRefHandle UE::Net::ReadNetRefHandle(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492395)

<a id="sym-1494892"></a>

## UE::Net::WriteNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/Serialization/ObjectNetSerializer.h, строка 47 · prototype

```
void UE::Net::WriteNetRefHandle(FNetSerializationContext & Context,const FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492394)

<a id="sym-1494893"></a>

## UE::Net::ReadFullNetObjectReference

Source/Runtime/Net/Iris/Public/Iris/Serialization/ObjectNetSerializer.h, строка 49 · prototype

```
void UE::Net::ReadFullNetObjectReference(FNetSerializationContext & Context,FNetObjectReference & Reference)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492396)

<a id="sym-1494894"></a>

## UE::Net::WriteFullNetObjectReference

Source/Runtime/Net/Iris/Public/Iris/Serialization/ObjectNetSerializer.h, строка 50 · prototype

```
void UE::Net::WriteFullNetObjectReference(FNetSerializationContext & Context,const FNetObjectReference & Reference)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492397)

<a id="sym-1494895"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::InitForType

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializer.h, строка 36 · prototype

```
void UE::Net::FPolymorphicNetSerializerScriptStructCache::InitForType(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492556)

<a id="sym-1494896"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::GetTypeInfo

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializer.h, строка 38 · prototype

```
const FTypeInfo * UE::Net::FPolymorphicNetSerializerScriptStructCache::GetTypeInfo(const UScriptStruct * ScriptStruct) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1494897"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::GetTypeInfo

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializer.h, строка 39 · prototype

```
const FTypeInfo * UE::Net::FPolymorphicNetSerializerScriptStructCache::GetTypeInfo(FName StructName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1494898"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::CanHaveNetReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializer.h, строка 40 · function

```
bool UE::Net::FPolymorphicNetSerializerScriptStructCache::CanHaveNetReferences() const
```

Возвращает результат EnumHasAnyFlags с аргументами CommonTraits, EReplicationStateTraits::HasObjectReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает EnumHasAnyFlags(CommonTraits, EReplicationStateTraits::HasObjectReference)
```

<a id="sym-1494899"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::MakeStructName

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializer.h, строка 43 · prototype

```
FName UE::Net::FPolymorphicNetSerializerScriptStructCache::MakeStructName(const UScriptStruct * ScriptStruct)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492555)

Комментарий исходника

```
Identity name used on the wire for the given ScriptStruct. Uses GetPathName() so it stays unique across modules.
```

<a id="sym-1494900"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::GetTypeInfo

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializer.h, строка 72 · function

```
const FPolymorphicNetSerializerScriptStructCache::FTypeInfo * UE::Net::FPolymorphicNetSerializerScriptStructCache::GetTypeInfo(FName StructName) const
```

AST · строки 72–79

```
74 Если (StructName.IsNone())
76   Возвращает nullptr
78 Возвращает RegisteredTypes.Find(StructName)
```

<a id="sym-1494901"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::GetTypeInfo

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializer.h, строка 81 · function

```
const FPolymorphicNetSerializerScriptStructCache::FTypeInfo * UE::Net::FPolymorphicNetSerializerScriptStructCache::GetTypeInfo(const UScriptStruct * ScriptStruct) const
```

AST · строки 81–84

```
83 Возвращает GetTypeInfo(MakeStructName(ScriptStruct))
```

<a id="sym-1494902"></a>

## UE::Net::Private::FPolymorphicStructNetSerializerInternal::Alloc

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 36 · prototype

```
void * UE::Net::Private::FPolymorphicStructNetSerializerInternal::Alloc(FNetSerializationContext & Context,SIZE_T Size,SIZE_T Alignment)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492557)

<a id="sym-1494903"></a>

## UE::Net::Private::FPolymorphicStructNetSerializerInternal::Free

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 37 · prototype

```
void UE::Net::Private::FPolymorphicStructNetSerializerInternal::Free(FNetSerializationContext & Context,void * Ptr)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492558)

<a id="sym-1494904"></a>

## UE::Net::Private::FPolymorphicStructNetSerializerInternal::CollectReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 38 · prototype

```
void UE::Net::Private::FPolymorphicStructNetSerializerInternal::CollectReferences(FNetSerializationContext & Context,UE::Net::FNetReferenceCollector & Collector,const FNetSerializerChangeMaskParam & OuterChangeMaskInfo,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1494905"></a>

## UE::Net::Private::FPolymorphicStructNetSerializerInternal::CloneQuantizedState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 39 · prototype

```
void UE::Net::Private::FPolymorphicStructNetSerializerInternal::CloneQuantizedState(FNetSerializationContext & Context,uint8 * RESTRICT DstInternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492560)

<a id="sym-1494906"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Serialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 97 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494935)

<a id="sym-1494907"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Deserialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 98 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494936)

<a id="sym-1494908"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::SerializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 100 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494937)

<a id="sym-1494909"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::DeserializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 101 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494938)

<a id="sym-1494910"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Quantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 103 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494939)

<a id="sym-1494911"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Dequantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 104 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494940)

<a id="sym-1494912"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::IsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 106 · prototype

```
bool UE::Net::TPolymorphicStructNetSerializerImpl::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494941)

<a id="sym-1494913"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Validate

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 107 · prototype

```
bool UE::Net::TPolymorphicStructNetSerializerImpl::Validate(FNetSerializationContext &,const FNetValidateArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494942)

<a id="sym-1494914"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::CloneDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 109 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494943)

<a id="sym-1494915"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::FreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 110 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494944)

<a id="sym-1494916"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::CollectNetReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 112 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494945)

<a id="sym-1494917"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::FSourceItemTypeDeleter::operator ()

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 122 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::FSourceItemTypeDeleter::operator ()(SourceItemType * Object) const
```

AST · строки 122–129

```
124 Вызывает check(Object)
125 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
126 Вызывает check(ScriptStruct)
127 Вызывает ScriptStruct->DestroyStruct(Object)
128 Вызывает FMemory::Free(Object)
```

<a id="sym-1494918"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::InitTypeCache

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 133 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::InitTypeCache()
```

AST · строки 133–137

```
135 Объявляет — FPolymorphicNetSerializerScriptStructCache* Cache = const_cast<FPolymorphicNetSerializerScriptStructCache*>(&SerializerType::DefaultConfig.RegisteredTypes);
136 Вызывает Cache->InitForType(SerializerType::SourceItemType::StaticStruct())
```

<a id="sym-1494919"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::InternalFreeItem

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 140 · prototype

```
void UE::Net::TPolymorphicStructNetSerializerImpl::InternalFreeItem(FNetSerializationContext & Context,const ConfigType & Config,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494946)

<a id="sym-1494920"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Serialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 178 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494947)

<a id="sym-1494921"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Deserialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 179 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494948)

<a id="sym-1494922"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::SerializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 181 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494949)

<a id="sym-1494923"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::DeserializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 182 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494950)

<a id="sym-1494924"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Quantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 184 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494951)

<a id="sym-1494925"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Dequantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 185 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494952)

<a id="sym-1494926"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::IsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 187 · prototype

```
bool UE::Net::TPolymorphicArrayStructNetSerializerImpl::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494953)

<a id="sym-1494927"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Validate

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 188 · prototype

```
bool UE::Net::TPolymorphicArrayStructNetSerializerImpl::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494954)

<a id="sym-1494928"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::CloneDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 190 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494956)

<a id="sym-1494929"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::FreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 191 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494957)

<a id="sym-1494930"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::CollectNetReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 193 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494955)

<a id="sym-1494931"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::FSourceArrayItemTypeDeleter::operator ()

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 197 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::FSourceArrayItemTypeDeleter::operator ()(SourceArrayItemType * Object) const
```

AST · строки 197–204

```
199 Вызывает check(Object)
200 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
201 Вызывает check(ScriptStruct)
202 Вызывает ScriptStruct->DestroyStruct(Object)
203 Вызывает FMemory::Free(Object)
```

<a id="sym-1494932"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::InitTypeCache

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 208 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::InitTypeCache()
```

AST · строки 208–212

```
210 Объявляет — FPolymorphicNetSerializerScriptStructCache* Cache = const_cast<FPolymorphicNetSerializerScriptStructCache*>(&SerializerType::DefaultConfig.RegisteredTypes);
211 Вызывает Cache->InitForType(SerializerType::SourceArrayItemType::StaticStruct())
```

<a id="sym-1494933"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::InternalAllocateItemArray

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 218 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::InternalAllocateItemArray(FNetSerializationContext & Context,QuantizedType & Value,uint32 NumItems)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494958)

Комментарий исходника

```
Allocate storage for the item array
```

<a id="sym-1494934"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::InternalFreeItemArray

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 221 · prototype

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::InternalFreeItemArray(FNetSerializationContext & Context,QuantizedType & Value,const FPolymorphicArrayStructNetSerializerConfig & Config)
```

[Разбор связанной реализации](symbols-1495.md#sym-1494959)

Комментарий исходника

```
Free allocated storage for the item array, including allocated struct data
```

<a id="sym-1494935"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Serialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 226 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 226–243

```
228 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
229 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
230 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
232 Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Value.StructName);
233 Если (Writer.WriteBool(TypeInfo != nullptr))
235   Вызывает CA_ASSUME(TypeInfo != nullptr)
236   Объявляет — FNetTokenStore* TokenStore = Context.GetNetTokenStore();
237   Объявляет — FNameTokenStore* NameStore = TokenStore->GetDataStore<FNameTokenStore>();
238   Объявляет — const FNetToken NameToken = NameStore->GetOrCreateToken(Value.StructName);
239   Вызывает TokenStore->WriteNetTokenWithKnownType<FNameTokenStore>(Context, NameToken)
240   Вызывает FNetTokenStore::AppendExport(Context, NameToken)
241   Вызывает UE::Net::FReplicationStateOperations::Serialize(Context, static_cast<const uint8*>(Value.StructData), TypeInfo->Descriptor)
```

<a id="sym-1494936"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Deserialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 246 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 246–280

```
248 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
249 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
250 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
252 Вызывает InternalFreeItem(Context, Config, Target)
254 Объявляет — QuantizedType TempValue = {};
255 Если (const bool bIsValidType = Reader.ReadBool())
257   Объявляет — FNetTokenStore* TokenStore = Context.GetNetTokenStore();
258   Объявляет — const FNetToken NameToken = TokenStore->ReadNetTokenWithKnownType<FNameTokenStore>(Context);
259   Объявляет — FNameTokenStore* NameStore = TokenStore->GetDataStore<FNameTokenStore>();
260   Объявляет — const FName StructName = NameStore->ResolveToken(NameToken, Context.GetRemoteNetTokenStoreState());
261   Если (const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(StructName))
263     Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
266     Записывает в TempValue.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
267     Записывает в TempValue.StructName значение StructName
269     Вызывает FMemory::Memzero(TempValue.StructData, Descriptor->InternalSize)
270     Вызывает FReplicationStateOperations::Deserialize(Context, static_cast<uint8*>(TempValue.StructData), Descriptor)
272   Иначе
274     Вызывает Context.SetError(NetError_PolymorphicStructNetSerializer_InvalidStructType)
279 Записывает в Target значение TempValue
```

<a id="sym-1494937"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::SerializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 283 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 283–313

```
285 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
286 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
287 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<const QuantizedType*>(Args.Prev);
288 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
291 Если (Writer.WriteBool(Value.StructName == PrevValue.StructName))
293   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Value.StructName);
294   Если (TypeInfo != nullptr)
296     Вызывает UE::Net::FReplicationStateOperations::SerializeDelta(Context, static_cast<const uint8*>(Value.StructData), static_cast<const uint8*>(PrevValue.StructData), TypeInfo->Descriptor)
299 Иначе
301   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Value.StructName);
302   Если (Writer.WriteBool(TypeInfo != nullptr))
304     Вызывает CA_ASSUME(TypeInfo != nullptr)
305     Объявляет — FNetTokenStore* TokenStore = Context.GetNetTokenStore();
306     Объявляет — FNameTokenStore* NameStore = TokenStore->GetDataStore<FNameTokenStore>();
307     Объявляет — const FNetToken NameToken = NameStore->GetOrCreateToken(Value.StructName);
308     Вызывает TokenStore->WriteNetTokenWithKnownType<FNameTokenStore>(Context, NameToken)
309     Вызывает FNetTokenStore::AppendExport(Context, NameToken)
310     Вызывает UE::Net::FReplicationStateOperations::Serialize(Context, static_cast<const uint8*>(Value.StructData), TypeInfo->Descriptor)
```

<a id="sym-1494938"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::DeserializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 316 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 316–371

```
318 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
319 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
320 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<const QuantizedType*>(Args.Prev);
321 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
323 Вызывает InternalFreeItem(Context, Config, Target)
325 Объявляет — QuantizedType TempValue = {};
328 Если (const bool bIsSameType = Reader.ReadBool())
330   Объявляет — const FName StructName = PrevValue.StructName;
331   Если (const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(StructName))
333     Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
336     Записывает в TempValue.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
337     Записывает в TempValue.StructName значение StructName
339     Вызывает FMemory::Memzero(TempValue.StructData, Descriptor->InternalSize)
340     Вызывает FReplicationStateOperations::DeserializeDelta(Context, static_cast<uint8*>(TempValue.StructData), static_cast<uint8*>(PrevValue.StructData), Descriptor)
343 Иначе
345   Если (const bool bIsValidType = Reader.ReadBool())
347     Объявляет — FNetTokenStore* TokenStore = Context.GetNetTokenStore();
348     Объявляет — const FNetToken NameToken = TokenStore->ReadNetTokenWithKnownType<FNameTokenStore>(Context);
349     Объявляет — FNameTokenStore* NameStore = TokenStore->GetDataStore<FNameTokenStore>();
350     Объявляет — const FName StructName = NameStore->ResolveToken(NameToken, Context.GetRemoteNetTokenStoreState());
351     Если (const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(StructName))
353       Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
356       Записывает в TempValue.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
357       Записывает в TempValue.StructName значение StructName
359       Вызывает FMemory::Memzero(TempValue.StructData, Descriptor->InternalSize)
360       Вызывает FReplicationStateOperations::Deserialize(Context, static_cast<uint8*>(TempValue.StructData), Descriptor)
362     Иначе
364       Вызывает Context.SetError(NetError_PolymorphicStructNetSerializer_InvalidStructType)
370 Записывает в Target значение TempValue
```

<a id="sym-1494939"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Quantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 374 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 374–408

```
376 Объявляет — SourceType& SourceValue = *reinterpret_cast<SourceType*>(Args.Source);
377 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
378 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
380 Вызывает InternalFreeItem(Context, Config, TargetValue)
382 Объявляет — const TSharedPtr<SourceItemType>& Item = GetItem(SourceValue);
383 Объявляет — const UScriptStruct* ScriptStruct = Item.IsValid() ? Item->GetScriptStruct() : nullptr;
384 Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(ScriptStruct);
387 Объявляет — QuantizedType TempValue = {};
388 Если (TypeInfo != nullptr)
390   Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
392   Записывает в TempValue.StructName значение TypeInfo->StructName
393   Записывает в TempValue.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
394   Вызывает FMemory::Memzero(TempValue.StructData, Descriptor->InternalSize)
396   Вызывает FReplicationStateOperations::Quantize(Context, static_cast<uint8*>(TempValue.StructData), reinterpret_cast<const uint8*>(Item.Get()), Descriptor)
398 Иначе
400   Если (ScriptStruct)
402     Вызывает Context.SetError(NetError_PolymorphicStructNetSerializer_InvalidStructType)
403     Вызывает UE_LOGF(LogIris, Warning, "TPolymorphicStructNetSerializerImpl::Quantize Trying to quantize unregistered ScriptStruct type %ls.", ToCStr(ScriptStruct->GetName()))
407 Записывает в TargetValue значение TempValue
```

<a id="sym-1494940"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Dequantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 411 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 411–438

```
413 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
414 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
415 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
418 Если (const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(SourceValue.StructName))
420   Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
421   Объявляет — const UScriptStruct* ScriptStruct = TypeInfo->ScriptStruct;
427   Объявляет — SourceItemType* NewData = static_cast<SourceItemType*>(FMemory::Malloc(ScriptStruct->GetStructureSize(), ScriptStruct->GetMinAlignment()));
428   Вызывает ScriptStruct->InitializeStruct(NewData)
430   Вызывает FReplicationStateOperations::Dequantize(Context, reinterpret_cast<uint8*>(NewData), static_cast<const uint8*>(SourceValue.StructData), Descriptor)
432   Записывает в GetItem(TargetValue) значение MakeShareable(NewData, FSourceItemTypeDeleter())
434 Иначе
436   Вызывает GetItem(TargetValue).Reset()
```

<a id="sym-1494941"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::IsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 441 · function

```
bool UE::Net::TPolymorphicStructNetSerializerImpl::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 441–470

```
443 Если (Args.bStateIsQuantized)
445   Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
446   Объявляет — const QuantizedType& ValueA = *reinterpret_cast<const QuantizedType*>(Args.Source0);
447   Объявляет — const QuantizedType& ValueB = *reinterpret_cast<const QuantizedType*>(Args.Source1);
449   Если (ValueA.StructName != ValueB.StructName)
451     Возвращает false
454   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(ValueA.StructName);
455   Если (TypeInfo != nullptr && !UE::Net::FReplicationStateOperations::IsEqualQuantizedState(Context, static_cast<const uint8*>(ValueA.StructData), static_cast<const uint8*>(ValueB.StructData), TypeInfo->Descriptor))
457     Возвращает false
460 Иначе
462   Объявляет — const SourceType& ValueA = *reinterpret_cast<const SourceType*>(Args.Source0);
463   Объявляет — const SourceType& ValueB = *reinterpret_cast<const SourceType*>(Args.Source1);
466   Возвращает ValueA == ValueB
469 Возвращает true
```

<a id="sym-1494942"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::Validate

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 473 · function

```
bool UE::Net::TPolymorphicStructNetSerializerImpl::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 473–493

```
475 Объявляет — SourceType& SourceValue = *reinterpret_cast<SourceType*>(Args.Source);
476 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
478 Объявляет — const TSharedPtr<SourceItemType>& Item = GetItem(SourceValue);
479 Объявляет — const UScriptStruct* ScriptStruct = Item.IsValid() ? Item->GetScriptStruct() : nullptr;
480 Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(ScriptStruct);
482 Если (ScriptStruct != nullptr && TypeInfo == nullptr)
484   Возвращает false
487 Если (TypeInfo != nullptr && !UE::Net::FReplicationStateOperations::Validate(Context, reinterpret_cast<const uint8*>(Item.Get()), TypeInfo->Descriptor))
489   Возвращает false
492 Возвращает true
```

<a id="sym-1494943"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::CloneDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 496 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 496–518

```
498 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
499 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
500 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
503 Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(SourceValue.StructName);
504 Записывает в TargetValue.StructName значение SourceValue.StructName
506 Если (TypeInfo)
508   Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
511   Записывает в TargetValue.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
512   Вызывает FPolymorphicStructNetSerializerInternal::CloneQuantizedState(Context, static_cast<uint8*>(TargetValue.StructData), static_cast<const uint8*>(SourceValue.StructData), Descriptor)
514 Иначе
516   Записывает в TargetValue.StructData значение nullptr
```

<a id="sym-1494944"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::FreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 521 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 521–527

```
523 Объявляет — QuantizedType& SourceValue = *reinterpret_cast<QuantizedType*>(Args.Source);
524 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
526 Вызывает InternalFreeItem(Context, Config, SourceValue)
```

<a id="sym-1494945"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::CollectNetReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 530 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 530–548

```
532 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
533 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
534 Объявляет — FNetReferenceCollector& Collector = *reinterpret_cast<UE::Net::FNetReferenceCollector*>(Args.Collector);
537 Если (Value.StructName.IsNone() || !Config.RegisteredTypes.CanHaveNetReferences())
539   Завершает вызов без значения
542 Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Value.StructName);
543 Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo ? TypeInfo->Descriptor.GetReference() : nullptr;
544 Если (Descriptor != nullptr && EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference))
546   Вызывает FPolymorphicStructNetSerializerInternal::CollectReferences(Context, Collector, Args.ChangeMaskInfo, static_cast<const uint8*>(Value.StructData), Descriptor)
```

<a id="sym-1494946"></a>

## UE::Net::TPolymorphicStructNetSerializerImpl::InternalFreeItem

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 551 · function

```
void UE::Net::TPolymorphicStructNetSerializerImpl::InternalFreeItem(FNetSerializationContext & Context,const ConfigType & Config,QuantizedType & Value)
```

AST · строки 551–566

```
553 Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Value.StructName);
554 Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo ? TypeInfo->Descriptor.GetReference() : nullptr;
556 Если (Value.StructData != nullptr)
558   Если (Descriptor && EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState))
560     Вызывает FReplicationStateOperations::FreeDynamicState(Context, static_cast<uint8*>(Value.StructData), Descriptor)
562   Вызывает FPolymorphicStructNetSerializerInternal::Free(Context, Value.StructData)
563   Записывает в Value.StructData значение nullptr
564   Записывает в Value.StructName значение FName()
```

<a id="sym-1494947"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Serialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 570 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 570–595

```
572 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
573 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
574 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
577 Вызывает Writer.WriteBits(SourceValue.NumItems, ArrayItemBits)
578 Цикл — for (uint32 It = 0, EndIt = SourceValue.NumItems; It != EndIt; ++It)
580   Вызывает UE_NET_TRACE_SCOPE(Element, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
582   Объявляет — const FQuantizedItem& Item = SourceValue.Items[It];
583   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Item.StructName);
584   Если (Writer.WriteBool(TypeInfo != nullptr))
586     Вызывает CA_ASSUME(TypeInfo != nullptr)
587     Объявляет — FNetTokenStore* TokenStore = Context.GetNetTokenStore();
588     Объявляет — FNameTokenStore* NameStore = TokenStore->GetDataStore<FNameTokenStore>();
589     Объявляет — const FNetToken NameToken = NameStore->GetOrCreateToken(Item.StructName);
590     Вызывает TokenStore->WriteNetTokenWithKnownType<FNameTokenStore>(Context, NameToken)
591     Вызывает FNetTokenStore::AppendExport(Context, NameToken)
592     Вызывает FReplicationStateOperations::Serialize(Context, static_cast<const uint8*>(Item.StructData), TypeInfo->Descriptor)
```

<a id="sym-1494948"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Deserialize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 598 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 598–650

```
600 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
601 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
602 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
605 Объявляет — const uint32 NumItems = Reader.ReadBits(ArrayItemBits);
607 Если (Reader.IsOverflown())
609   Вызывает Context.SetError(GNetError_BitStreamOverflow)
610   Завершает вызов без значения
614 Вызывает InternalFreeItemArray(Context, TargetValue, Config)
617 Вызывает InternalAllocateItemArray(Context, TargetValue, NumItems)
620 Цикл — for (uint32 It = 0, EndIt = TargetValue.NumItems; It != EndIt; ++It)
622   Вызывает UE_NET_TRACE_SCOPE(Element, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
624   Объявляет — FQuantizedItem& Item = TargetValue.Items[It];
625   Если (Reader.ReadBool())
627     Объявляет — FNetTokenStore* TokenStore = Context.GetNetTokenStore();
628     Объявляет — const FNetToken NameToken = TokenStore->ReadNetTokenWithKnownType<FNameTokenStore>(Context);
629     Объявляет — FNameTokenStore* NameStore = TokenStore->GetDataStore<FNameTokenStore>();
630     Объявляет — const FName StructName = NameStore->ResolveToken(NameToken, Context.GetRemoteNetTokenStoreState());
631     Если (const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(StructName))
633       Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
636       Записывает в Item.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
637       Записывает в Item.StructName значение StructName
639       Вызывает FMemory::Memzero(Item.StructData, Descriptor->InternalSize)
640       Вызывает UE::Net::FReplicationStateOperations::Deserialize(Context, static_cast<uint8*>(Item.StructData), Descriptor)
642     Иначе
644       Вызывает InternalFreeItemArray(Context, TargetValue, Config)
645       Вызывает Context.SetError(NetError_PolymorphicStructNetSerializer_InvalidStructType)
646       Завершает вызов без значения
```

<a id="sym-1494949"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::SerializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 653 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 653–705

```
655 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
656 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
657 Объявляет — const QuantizedType& Array = *reinterpret_cast<const QuantizedType*>(Args.Source);
658 Объявляет — const QuantizedType& PrevArray = *reinterpret_cast<const QuantizedType*>(Args.Prev);
660 Объявляет — const uint32 NumItems = Array.NumItems;
661 Объявляет — const uint32 PrevNumItems = PrevArray.NumItems;
662 Объявляет — const bool bSameSizeArray = (NumItems == PrevNumItems);
663 Вызывает Writer.WriteBits(bSameSizeArray, 1U)
664 Если (!bSameSizeArray)
666   Вызывает Writer.WriteBits(NumItems, ArrayItemBits)
670 Если (PrevNumItems)
672   Объявляет — FNetSerializeDeltaArgs ElementArgs = Args;
674   Цикл — for (uint32 ElementIt = 0, ElementEndIt = FPlatformMath::Min(NumItems, PrevNumItems); ElementIt != ElementEndIt; ++ElementIt)
676     Вызывает UE_NET_TRACE_SCOPE(Element, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
678     Записывает в ElementArgs.Source значение NetSerializerValuePointer(&Array.Items[ElementIt])
679     Записывает в ElementArgs.Prev значение NetSerializerValuePointer(&PrevArray.Items[ElementIt])
681     Вызывает FItemNetSerializer::SerializeDelta(Context, ElementArgs)
686 Если (NumItems > PrevNumItems)
688   Цикл — for (uint32 ElementIt = PrevNumItems, ElementEndIt = NumItems; ElementIt < ElementEndIt; ++ElementIt)
690     Вызывает UE_NET_TRACE_SCOPE(Element, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
691     Объявляет — const FQuantizedItem& Item = Array.Items[ElementIt];
692     Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Item.StructName);
693     Если (Writer.WriteBool(TypeInfo != nullptr))
695       Вызывает CA_ASSUME(TypeInfo != nullptr)
696       Объявляет — FNetTokenStore* TokenStore = Context.GetNetTokenStore();
697       Объявляет — FNameTokenStore* NameStore = TokenStore->GetDataStore<FNameTokenStore>();
698       Объявляет — const FNetToken NameToken = NameStore->GetOrCreateToken(Item.StructName);
699       Вызывает TokenStore->WriteNetTokenWithKnownType<FNameTokenStore>(Context, NameToken)
700       Вызывает FNetTokenStore::AppendExport(Context, NameToken)
701       Вызывает FReplicationStateOperations::Serialize(Context, static_cast<const uint8*>(Item.StructData), TypeInfo->Descriptor)
```

<a id="sym-1494950"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::DeserializeDelta

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 708 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 708–800

```
710 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
711 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
712 Объявляет — QuantizedType& Array = *reinterpret_cast<QuantizedType*>(Args.Target);
713 Объявляет — const QuantizedType& PrevArray = *reinterpret_cast<const QuantizedType*>(Args.Prev);
715 Объявляет — const uint32 PrevNumItems = PrevArray.NumItems;
716 Объявляет — const bool bSameSizeArray = !!Reader.ReadBits(1U);
717 Объявляет — const uint32 NumItems = (bSameSizeArray ? PrevNumItems : Reader.ReadBits(ArrayItemBits));
719 Если (Reader.IsOverflown())
721   Вызывает Context.SetError(GNetError_BitStreamOverflow)
722   Завершает вызов без значения
726 Вызывает InternalFreeItemArray(Context, Array, Config)
729 Вызывает InternalAllocateItemArray(Context, Array, NumItems)
732 Если (PrevNumItems)
734   Объявляет — FNetDeserializeDeltaArgs ElementArgs = Args;
736   Цикл — for (uint32 ElementIt = 0, ElementEndIt = FPlatformMath::Min(NumItems, PrevNumItems); ElementIt != ElementEndIt; ++ElementIt)
738     Вызывает UE_NET_TRACE_SCOPE(Element, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
740     Записывает в ElementArgs.Target значение NetSerializerValuePointer(&Array.Items[ElementIt])
741     Записывает в ElementArgs.Prev значение NetSerializerValuePointer(&PrevArray.Items[ElementIt])
743     Вызывает FItemNetSerializer::DeserializeDelta(Context, ElementArgs)
747 Если (Context.HasError())
749   Вызывает InternalFreeItemArray(Context, Array, Config)
750   Завершает вызов без значения
753 Если (Reader.IsOverflown())
755   Вызывает Context.SetError(GNetError_BitStreamOverflow)
756   Вызывает InternalFreeItemArray(Context, Array, Config)
757   Завершает вызов без значения
761 Если (NumItems > PrevNumItems)
763   Цикл — for (uint32 ElementIt = PrevNumItems, ElementEndIt = NumItems; ElementIt < ElementEndIt; ++ElementIt)
765     Вызывает UE_NET_TRACE_SCOPE(Element, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
766     Объявляет — FQuantizedItem& Item = Array.Items[ElementIt];
767     Если (Reader.ReadBool())
769       Объявляет — FNetTokenStore* TokenStore = Context.GetNetTokenStore();
770       Объявляет — const FNetToken NameToken = TokenStore->ReadNetTokenWithKnownType<FNameTokenStore>(Context);
771       Объявляет — FNameTokenStore* NameStore = TokenStore->GetDataStore<FNameTokenStore>();
772       Объявляет — const FName StructName = NameStore->ResolveToken(NameToken, Context.GetRemoteNetTokenStoreState());
773       Если (const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(StructName))
775         Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
778         Записывает в Item.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
779         Записывает в Item.StructName значение StructName
781         Вызывает FMemory::Memzero(Item.StructData, Descriptor->InternalSize)
782         Вызывает UE::Net::FReplicationStateOperations::Deserialize(Context, static_cast<uint8*>(Item.StructData), Descriptor)
784       Иначе
786         Вызывает InternalFreeItemArray(Context, Array, Config)
787         Вызывает Context.SetError(NetError_PolymorphicStructNetSerializer_InvalidStructType)
788         Завершает вызов без значения
794 Если (Reader.IsOverflown())
796   Вызывает Context.SetError(GNetError_BitStreamOverflow)
797   Вызывает InternalFreeItemArray(Context, Array, Config)
798   Завершает вызов без значения
```

<a id="sym-1494951"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Quantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 803 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 803–853

```
805 Объявляет — SourceType& SourceValue = *reinterpret_cast<SourceType*>(Args.Source);
806 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
807 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
810 Объявляет — TArrayView<const TSharedPtr<SourceArrayItemType>> ItemArray = GetArray(SourceValue);
811 Объявляет — const uint32 NumItems = static_cast<uint32>(ItemArray.Num());
812 Если (NumItems > MaxArrayItems)
814   Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
815   Завершает вызов без значения
819 Вызывает InternalFreeItemArray(Context, TargetValue, Config)
822 Вызывает InternalAllocateItemArray(Context, TargetValue, NumItems)
825 Объявляет — const TSharedPtr<SourceArrayItemType>* ItemArrayData = ItemArray.GetData();
826 Перебор — for (const TSharedPtr<SourceArrayItemType>& SourceItem : ItemArray)
828   Объявляет — const SIZE_T ArrayIndex = &SourceItem - ItemArrayData;
829   Объявляет — const UScriptStruct* ScriptStruct = SourceItem.IsValid() ? SourceItem->GetScriptStruct() : nullptr;
830   Объявляет — FQuantizedItem& TargetItem = TargetValue.Items[ArrayIndex];
831   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(ScriptStruct);
833   Если (TypeInfo != nullptr)
835     Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
837     Записывает в TargetItem.StructName значение TypeInfo->StructName
838     Записывает в TargetItem.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
839     Вызывает FMemory::Memzero(TargetItem.StructData, Descriptor->InternalSize)
842     Вызывает FReplicationStateOperations::Quantize(Context, static_cast<uint8*>(TargetItem.StructData), reinterpret_cast<const uint8*>(SourceItem.Get()), Descriptor)
844   Иначе
846     Если (ScriptStruct)
848       Вызывает Context.SetError(NetError_PolymorphicStructNetSerializer_InvalidStructType)
849       Вызывает UE_LOGF(LogIris, Warning, "TPolymorphicArrayStructNetSerializerImpl::Quantize Trying to quantize unregistered ScriptStruct type %ls.", ToCStr(ScriptStruct->GetName()))
```

<a id="sym-1494952"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Dequantize

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 856 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 856–891

```
858 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
859 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
860 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
862 Вызывает SetArrayNum(TargetValue, SourceValue.NumItems)
863 Объявляет — TArrayView<TSharedPtr<SourceArrayItemType>> TargetArray = GetArray(TargetValue);
865 Цикл — for (uint32 It = 0, EndIt = SourceValue.NumItems; It != EndIt; ++It)
867   Объявляет — const FQuantizedItem& Item = SourceValue.Items[It];
869   Если (const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Item.StructName))
871     Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
872     Объявляет — const UScriptStruct* ScriptStruct = TypeInfo->ScriptStruct;
878     Объявляет — SourceArrayItemType* NewData = static_cast<SourceArrayItemType*>(FMemory::Malloc(ScriptStruct->GetStructureSize(), ScriptStruct->GetMinAlignment()));
879     Вызывает ScriptStruct->InitializeStruct(NewData)
882     Вызывает FReplicationStateOperations::Dequantize(Context, reinterpret_cast<uint8*>(NewData), static_cast<const uint8*>(Item.StructData), Descriptor)
884     Записывает в TargetArray[It] значение MakeShareable(NewData, FSourceArrayItemTypeDeleter())
886   Иначе
888     Вызывает TargetArray[It].Reset()
```

<a id="sym-1494953"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::IsEqual

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 894 · function

```
bool UE::Net::TPolymorphicArrayStructNetSerializerImpl::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 894–933

```
896 Если (Args.bStateIsQuantized)
898   Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
899   Объявляет — const QuantizedType& ValueA = *reinterpret_cast<const QuantizedType*>(Args.Source0);
900   Объявляет — const QuantizedType& ValueB = *reinterpret_cast<const QuantizedType*>(Args.Source1);
902   Если (ValueA.NumItems != ValueB.NumItems)
904     Возвращает false
907   Цикл — for (uint32 It = 0, EndIt = ValueA.NumItems; It != EndIt; ++It)
909     Объявляет — const FQuantizedItem& ItemA = ValueA.Items[It];
910     Объявляет — const FQuantizedItem& ItemB = ValueB.Items[It];
912     Если (ItemA.StructName != ItemB.StructName)
914       Возвращает false
917     Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(ItemA.StructName);
918     Если (TypeInfo && !UE::Net::FReplicationStateOperations::IsEqualQuantizedState(Context, static_cast<const uint8*>(ItemA.StructData), static_cast<const uint8*>(ItemB.StructData), TypeInfo->Descriptor))
920       Возвращает false
924 Иначе
926   Объявляет — const SourceType& ValueA = *reinterpret_cast<const SourceType*>(Args.Source0);
927   Объявляет — const SourceType& ValueB = *reinterpret_cast<const SourceType*>(Args.Source1);
929   Возвращает ValueA == ValueB
932 Возвращает true
```

<a id="sym-1494954"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::Validate

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 936 · function

```
bool UE::Net::TPolymorphicArrayStructNetSerializerImpl::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 936–965

```
938 Объявляет — SourceType& SourceValue = *reinterpret_cast<SourceType*>(Args.Source);
939 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
941 Объявляет — TArrayView<const TSharedPtr<SourceArrayItemType>> ItemArray = GetArray(SourceValue);
942 Объявляет — const uint32 NumItems = (uint32)ItemArray.Num();
943 Если (NumItems > MaxArrayItems)
945   Возвращает false
948 Перебор — for (const TSharedPtr<SourceArrayItemType>& Item : ItemArray)
950   Объявляет — const UScriptStruct* ScriptStruct = Item.IsValid() ? Item->GetScriptStruct() : nullptr;
951   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(ScriptStruct);
953   Если (ScriptStruct && TypeInfo == nullptr)
955     Возвращает false
958   Если (TypeInfo && !FReplicationStateOperations::Validate(Context, reinterpret_cast<const uint8*>(Item.Get()), TypeInfo->Descriptor))
960     Возвращает false
964 Возвращает true
```

<a id="sym-1494955"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::CollectNetReferences

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 968 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 968–991

```
970 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
971 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
972 Объявляет — FNetReferenceCollector& Collector = *reinterpret_cast<FNetReferenceCollector*>(Args.Collector);
975 Если (SourceValue.NumItems == 0U || !Config.RegisteredTypes.CanHaveNetReferences())
977   Завершает вызов без значения
980 Цикл — for (uint32 It = 0, EndIt = SourceValue.NumItems; It != EndIt; ++It)
982   Объявляет — const FQuantizedItem& Item = SourceValue.Items[It];
983   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Item.StructName);
984   Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo ? TypeInfo->Descriptor.GetReference() : nullptr;
986   Если (Descriptor && EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference))
988     Вызывает FPolymorphicStructNetSerializerInternal::CollectReferences(Context, Collector, Args.ChangeMaskInfo, static_cast<const uint8*>(Item.StructData), Descriptor)
```

<a id="sym-1494956"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::CloneDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 994 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 994–1024

```
996 Объявляет — const QuantizedType& SourceValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
997 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
998 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
1000 Вызывает InternalAllocateItemArray(Context, TargetValue, SourceValue.NumItems)
1003 Цикл — for (uint32 It = 0, EndIt = SourceValue.NumItems; It != EndIt; ++It)
1005   Объявляет — const FQuantizedItem& SourceItem = SourceValue.Items[It];
1006   Объявляет — FQuantizedItem& TargetItem = TargetValue.Items[It];
1008   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(SourceItem.StructName);
1009   Записывает в TargetItem.StructName значение SourceItem.StructName
1011   Если (TypeInfo)
1013     Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo->Descriptor;
1016     Записывает в TargetItem.StructData значение FPolymorphicStructNetSerializerInternal::Alloc(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
1017     Вызывает FPolymorphicStructNetSerializerInternal::CloneQuantizedState(Context, static_cast<uint8*>(TargetItem.StructData), static_cast<const uint8*>(SourceItem.StructData), Descriptor)
1019   Иначе
1021     Записывает в TargetItem.StructData значение nullptr
```

<a id="sym-1494957"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::FreeDynamicState

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 1027 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 1027–1033

```
1029 Объявляет — QuantizedType& SourceValue = *reinterpret_cast<QuantizedType*>(Args.Source);
1030 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
1032 Вызывает InternalFreeItemArray(Context, SourceValue, Config)
```

<a id="sym-1494958"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::InternalAllocateItemArray

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 1036 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::InternalAllocateItemArray(FNetSerializationContext & Context,QuantizedType & Value,uint32 NumItems)
```

AST · строки 1036–1052

```
1038 Объявляет — const SIZE_T ElementSize = sizeof(FQuantizedItem);
1039 Объявляет — const SIZE_T Alignment = alignof(FQuantizedItem);
1041 Если (NumItems > 0)
1043   Записывает в Value.Items значение static_cast<FQuantizedItem*>(FPolymorphicStructNetSerializerInternal::Alloc(Context, ElementSize*NumItems, Alignment))
1044   Записывает в Value.NumItems значение NumItems
1045   Вызывает FMemory::Memzero(Value.Items, ElementSize*NumItems)
1047 Иначе
1049   Записывает в Value.Items значение nullptr
1050   Записывает в Value.NumItems значение 0
```

<a id="sym-1494959"></a>

## UE::Net::TPolymorphicArrayStructNetSerializerImpl::InternalFreeItemArray

Source/Runtime/Net/Iris/Public/Iris/Serialization/PolymorphicNetSerializerImpl.h, строка 1055 · function

```
void UE::Net::TPolymorphicArrayStructNetSerializerImpl::InternalFreeItemArray(FNetSerializationContext & Context,QuantizedType & Value,const FPolymorphicArrayStructNetSerializerConfig & Config)
```

AST · строки 1055–1079

```
1057 Цикл — for (uint32 It = 0, EndIt = Value.NumItems; It != EndIt; ++It)
1059   Объявляет — FQuantizedItem& Item = Value.Items[It];
1061   Объявляет — const FTypeInfo* TypeInfo = Config.RegisteredTypes.GetTypeInfo(Item.StructName);
1062   Объявляет — const FReplicationStateDescriptor* Descriptor = TypeInfo ? TypeInfo->Descriptor.GetReference() : nullptr;
1064   Если (Item.StructData)
1066     Если (Descriptor && EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState))
1068       Вызывает FReplicationStateOperations::FreeDynamicState(Context, static_cast<uint8*>(Item.StructData), Descriptor)
1070     Вызывает FPolymorphicStructNetSerializerInternal::Free(Context, Value.Items[It].StructData)
1072   Записывает в Item.StructName значение FName()
1074 Вызывает FPolymorphicStructNetSerializerInternal::Free(Context, Value.Items)
1077 Записывает в Value.Items значение nullptr
1078 Записывает в Value.NumItems значение 0U
```

<a id="sym-1494960"></a>

## UE::Net::GetNameNetSerializerSafeQuantizedSize

Source/Runtime/Net/Iris/Public/Iris/Serialization/StringNetSerializers.h, строка 34 · function

```
UE::Net::GetNameNetSerializerSafeQuantizedSize()
```

AST · строки 34–34

```
34 Возвращает 24
```

<a id="sym-1494961"></a>

## UE::Net::WriteStruct

Source/Runtime/Net/Iris/Public/Iris/Serialization/StructNetSerializerUtil.h, строка 11 · prototype

```
void UE::Net::WriteStruct(FNetSerializationContext & Context,NetSerializerValuePointer InValue,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492830)

Комментарий исходника

```
Write a Struct value to the provided context using the provided Descriptor.
```

<a id="sym-1494962"></a>

## UE::Net::ReadStruct

Source/Runtime/Net/Iris/Public/Iris/Serialization/StructNetSerializerUtil.h, строка 13 · prototype

```
void UE::Net::ReadStruct(FNetSerializationContext & Context,NetSerializerValuePointer OutValue,const FReplicationStateDescriptor * Descriptor)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492831)

Комментарий исходника

```
Read a Struct value to OutValue from the provided context using the provided Descriptor.
```

<a id="sym-1494963"></a>

## FUintNetSerializerConfig::FUintNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/UintNetSerializers.h, строка 16 · function

```
FUintNetSerializerConfig::FUintNetSerializerConfig(uint8 InBitCount)
```

AST · строки 16–16

```
16 Инициализирует — : BitCount(InBitCount)
16 Пустое тело функции.
```

<a id="sym-1494964"></a>

## FUintNetSerializerConfig::FUintNetSerializerConfig

Source/Runtime/Net/Iris/Public/Iris/Serialization/UintNetSerializers.h, строка 17 · function

```
FUintNetSerializerConfig::FUintNetSerializerConfig()
```

AST · строки 17–17

```
17 Инициализирует — : BitCount(0)
17 Пустое тело функции.
```

<a id="sym-1494965"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogNetworkPlatformFile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1494966"></a>

## UnsafeEnginePlatformExtensionDir

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 37 · function

```
FString UnsafeEnginePlatformExtensionDir()
```

AST · строки 37–40

```
39 Возвращает FPaths::EnginePlatformExtensionDir(TEXT("")).TrimChar('/')
```

<a id="sym-1494967"></a>

## UnsafeProjectPlatformExtensionDir

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 42 · function

```
FString UnsafeProjectPlatformExtensionDir()
```

AST · строки 42–45

```
44 Возвращает FPaths::ProjectPlatformExtensionDir(TEXT("")).TrimChar('/')
```

<a id="sym-1494968"></a>

## FNetworkPlatformFile::FNetworkPlatformFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 47 · function

```
FNetworkPlatformFile::FNetworkPlatformFile()
```

AST · строки 47–65

```
48 Инициализирует — : InnerPlatformFile(NULL) , bIsUsable(false) , FileServerPort(0) , ConnectionFlags(EConnectionFlags::None) , HeartbeatFrequency(5.0f) , FinishedAsyncNetworkReadUnsolicitedFiles(NULL) , FinishedAsyncWriteUnsolicitedFiles(NULL)
56 Записывает в TotalWriteTime значение 0.0
57 Записывает в TotalNetworkSyncTime значение 0.0
58 Записывает в TotalTimeSpentInUnsolicitedPackages значение 0.0
59 Записывает в TotalWaitForAsyncUnsolicitedPackages значение 0.0
60 Записывает в TotalFilesSynced значение 0
61 Записывает в TotalFilesFoundLocally значение 0
62 Записывает в TotalUnsolicitedPackages значение 0
63 Записывает в UnsolicitedPackagesHits значение 0
64 Записывает в UnsolicitedPackageWaits значение 0
```

<a id="sym-1494969"></a>

## FNetworkPlatformFile::ShouldBeUsed

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 67 · function

```
bool FNetworkPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

AST · строки 67–77

```
69 Объявляет — FString HostIp;
70 Если (!FParse::Value(CmdLine, TEXT("-FileHostIP="), HostIp))
72   Возвращает false
74 Объявляет — UE::Cook::ICookOnTheFlyModule& CookOnTheFlyModule = FModuleManager::LoadModuleChecked<UE::Cook::ICookOnTheFlyModule>(TEXT("CookOnTheFly"));
75 Объявляет — TSharedPtr<UE::Cook::ICookOnTheFlyServerConnection> DefaultConnection = CookOnTheFlyModule.GetDefaultServerConnection();
76 Возвращает !DefaultConnection.IsValid() || DefaultConnection->GetZenProjectName().IsEmpty()
```

<a id="sym-1494970"></a>

## FNetworkPlatformFile::Initialize

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 79 · function

```
bool FNetworkPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 79–95

```
81 Объявляет — UE::Cook::ICookOnTheFlyModule& CookOnTheFlyModule = FModuleManager::LoadModuleChecked<UE::Cook::ICookOnTheFlyModule>(TEXT("CookOnTheFly"));
82 Записывает в Connection значение CookOnTheFlyModule.GetDefaultServerConnection()
83 Если (!Connection.IsValid())
85   Вызывает UE_LOGF(LogNetworkPlatformFile, Warning, "No COTF server connection.")
86   Возвращает false
88 Если (!InitializeInternal(Inner, *Connection->GetHost()))
90   Вызывает UE_LOGF(LogNetworkPlatformFile, Warning, "Failed to initialize %ls.", *Connection->GetHost())
91   Возвращает false
93 Вызывает Connection->OnMessage().AddRaw(this, &FNetworkPlatformFile::OnCookOnTheFlyMessage)
94 Возвращает true
```

<a id="sym-1494971"></a>

## FNetworkPlatformFile::InitializeInternal

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 97 · function

```
bool FNetworkPlatformFile::InitializeInternal(IPlatformFile * Inner,const TCHAR * HostIP)
```

AST · строки 97–142

```
100 Вызывает check(Inner != NULL)
101 Записывает в InnerPlatformFile значение Inner
102 Если (HostIP == NULL)
104   Вызывает UE_LOGF(LogNetworkPlatformFile, Error, "No Host IP specified in the commandline.")
105   Записывает в bIsUsable значение false
106   Возвращает false
110 Вызывает LocalDirectories.Add(FPaths::EngineDir() / TEXT("Binaries"))
111 Вызывает LocalDirectories.Add(FPaths::EngineIntermediateDir())
112 Вызывает LocalDirectories.Add(FPaths::ProjectDir() / TEXT("Binaries"))
113 Вызывает LocalDirectories.Add(FPaths::ProjectIntermediateDir())
114 Вызывает LocalDirectories.Add(FPaths::ProjectSavedDir() / TEXT("Backup"))
115 Вызывает LocalDirectories.Add(FPaths::ProjectSavedDir() / TEXT("Config"))
116 Вызывает LocalDirectories.Add(FPaths::ProjectSavedDir() / TEXT("Logs"))
117 Вызывает LocalDirectories.Add(FPaths::ProjectSavedDir() / TEXT("Sandboxes"))
119 Если (InnerPlatformFile->GetLowerLevel())
121   Вызывает InnerPlatformFile->GetLowerLevel()->AddLocalDirectories(LocalDirectories)
123 Иначе
125   Вызывает InnerPlatformFile->AddLocalDirectories(LocalDirectories)
129 Объявляет — FNetworkFileArchive Payload(NFS_Messages::Heartbeat);
130 Объявляет — FArrayReader Out;
131 Если (!SendPayloadAndReceiveResponse(Payload,Out))
132   Записывает в bIsUsable значение true
136 Если (Out.Num())
138   Вызывает FCommandLine::AddToSubprocessCommandLine( *FString::Printf( TEXT("-FileHostIP=%s"), HostIP ), ECommandLineArgumentFlags::AllContexts )
139   Записывает в bIsUsable значение true
141 Возвращает bIsUsable
```

<a id="sym-1494972"></a>

## FNetworkPlatformFile::SendPayloadAndReceiveResponse

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 144 · function

```
bool FNetworkPlatformFile::SendPayloadAndReceiveResponse(TArray<uint8> & In,TArray<uint8> & Out)
```

AST · строки 144–180

```
146 Объявляет — using namespace UE::Cook;
147 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
150 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
151 Если ( FinishedAsyncNetworkReadUnsolicitedFiles )
153   Операция — delete FinishedAsyncNetworkReadUnsolicitedFiles
154   Записывает в FinishedAsyncNetworkReadUnsolicitedFiles значение NULL
158 Объявляет — FCookOnTheFlyRequest Request(ECookOnTheFlyMessage::NetworkPlatformFile);
159 Объявляет — TUniquePtr<FArchive> RequestPayload = Request.WriteBody();
160 Вызывает RequestPayload->Serialize(In.GetData(), In.Num())
161 Объявляет — FCookOnTheFlyResponse Response = Connection->SendRequest(Request).Get();
163 Если (!Response.IsOk())
165   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to send 'NetworkPlatformFile' request")
166   Возвращает false
169 Объявляет — TUniquePtr<FArchive> ResponsePayload = Response.ReadBody();
171 Если (!IntFitsIn<int32, int64>(ResponsePayload->TotalSize()))
173   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to parse 'CookOnTheFlyResponse' because the payload was too large")
174   Возвращает false
177 Вызывает Out.SetNum(static_cast<int32>(ResponsePayload->TotalSize()))
178 Вызывает ResponsePayload->Serialize(Out.GetData(), Out.Num())
179 Возвращает true
```

<a id="sym-1494973"></a>

## FNetworkPlatformFile::OnCookOnTheFlyMessage

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 182 · function

```
void FNetworkPlatformFile::OnCookOnTheFlyMessage(const UE::Cook::FCookOnTheFlyMessage & Message)
```

AST · строки 182–203

```
184 Объявляет — using namespace UE::Cook;
185 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
187 Если (Message.GetHeader().MessageType == ECookOnTheFlyMessage::NetworkPlatformFile)
189   Объявляет — TUniquePtr<FArchive> PayloadReader = Message.ReadBody();
190   Объявляет — TArray<uint8> Payload;
192   Если (!IntFitsIn<int32, int64>(PayloadReader->TotalSize()))
194     Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to parse 'CookOnTheFlyMessage' because the payload was too large")
195     Завершает вызов без значения
198   Вызывает Payload.SetNum(static_cast<int32>(PayloadReader->TotalSize()))
199   Вызывает PayloadReader->Serialize(Payload.GetData(), Payload.Num())
200   Вызывает PendingPayloads.Enqueue(MoveTemp(Payload))
201   Вызывает NewPayloadEvent->Trigger()
```

<a id="sym-1494974"></a>

## FNetworkPlatformFile::ReceiveResponse

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 205 · function

```
bool FNetworkPlatformFile::ReceiveResponse(TArray<uint8> & Out)
```

AST · строки 205–218

```
207 Цикл — for (;;)
209   Вызывает NewPayloadEvent->Wait()
210   Объявляет — TOptional<TArray<uint8>> Payload = PendingPayloads.Dequeue();
211   Если (Payload.IsSet())
213     Записывает в Out значение MoveTemp(Payload.GetValue())
214     Выходит из ближайшего цикла или switch — break;
217 Возвращает true
```

<a id="sym-1494975"></a>

## FNetworkPlatformFile::InitializeAfterSetActive

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 221 · function

```
void FNetworkPlatformFile::InitializeAfterSetActive()
```

AST · строки 221–267

```
223 Объявляет — double NetworkFileStartupTime = 0.0;
225 Вызывает SCOPE_SECONDS_COUNTER(NetworkFileStartupTime)
228 Объявляет — FNetworkFileArchive Payload(NFS_Messages::GetFileList);
229 Вызывает FillGetFileList(Payload)
232 Объявляет — FArrayReader Response;
233 Если (!SendPayloadAndReceiveResponse(Payload, Response))
235   Вызывает Connection.Reset()
236   Завершает вызов без значения
238 Иначе
241   Объявляет — FPackageFileVersion ServerPackageVersion;
242   Объявляет — int32 ServerPackageLicenseeVersion = 0;
243   Вызывает ProcessServerInitialResponse(Response, ServerPackageVersion, ServerPackageLicenseeVersion)
244   Вызывает ProcessServerCachedFilesResponse(Response, ServerPackageVersion, ServerPackageLicenseeVersion)
247   Объявляет — FString TestSyncFile = FPaths::Combine(*(FPaths::EngineDir()), TEXT("Config/BaseEngine.ini"));
249   Вызывает InnerPlatformFile->SetReadOnly(*TestSyncFile, false)
250   Вызывает InnerPlatformFile->DeleteFile(*TestSyncFile)
251   Если (InnerPlatformFile->FileExists(*TestSyncFile))
253     Вызывает UE_LOGF(LogNetworkPlatformFile, Error, "Could not delete file sync test file %ls.", *TestSyncFile)
256   Вызывает EnsureFileIsLocal(TestSyncFile)
258   Если (!InnerPlatformFile->FileExists(*TestSyncFile) || InnerPlatformFile->FileSize(*TestSyncFile) < 1)
260     Вызывает UE_LOGF(LogNetworkPlatformFile, Fatal, "Could not sync test file %ls.", *TestSyncFile)
265 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Network file startup time: %5.3f seconds\n"), NetworkFileStartupTime)
```

<a id="sym-1494976"></a>

## FNetworkPlatformFile::ProcessServerCachedFilesResponse

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 269 · function

```
void FNetworkPlatformFile::ProcessServerCachedFilesResponse(FArrayReader & Response,const FPackageFileVersion & ServerPackageVersion,const int32 ServerPackageLicenseeVersion)
```

AST · строки 269–417

```
272 Объявляет — TArray<FString> ServerRootContentDirectories;
273 Операция — Response << ServerRootContentDirectories
276 Объявляет — TMap<FString, FDateTime> ServerCachedFiles;
278 Объявляет — TMap<FString, FDateTime> ServerCachedFileResponse;
279 Операция — Response << ServerCachedFileResponse
281 Вызывает ServerCachedFiles.Reserve(ServerCachedFileResponse.Num())
282 Перебор — for (const auto& ServerFileTimePair : ServerCachedFileResponse)
284   Объявляет — FString Filename = ServerFileTimePair.Key;
285   Вызывает ConvertServerFilenameToClientFilename(Filename)
286   Вызывает Filename.ToLowerInline()
287   Вызывает ServerCachedFiles.Emplace(MoveTemp(Filename), ServerFileTimePair.Value)
291 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Received '%d' cached file(s) from server", ServerCachedFiles.Num())
293 Объявляет — bool bDeleteAllFiles = true;
295 Объявляет — FString CookedVersionFile = FPaths::GeneratedConfigDir() / TEXT("CookedVersion.txt");
297 Если (InnerPlatformFile->FileExists(*CookedVersionFile) == true)
299   Объявляет — TUniquePtr<IFileHandle> FileHandle(InnerPlatformFile->OpenRead(*CookedVersionFile));
300   Если (FileHandle.IsValid())
302     Объявляет — FPackageFileVersion StoredPackageCookedVersion;
303     Объявляет — int32 StoredPackageCookedLicenseeVersion;
304     Если (FileHandle->Read((uint8*)&StoredPackageCookedVersion, sizeof(FPackageFileVersion)) == true)
306       Если (FileHandle->Read((uint8*)&StoredPackageCookedLicenseeVersion, sizeof(int32)) == true)
308         Если ((ServerPackageVersion == StoredPackageCookedVersion) && (ServerPackageLicenseeVersion == StoredPackageCookedLicenseeVersion))
311           Записывает в bDeleteAllFiles значение false
313         Иначе
315           Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Engine version mismatch: Server %d.%d, Stored %d.%d\n", ServerPackageVersion.ToValue(), ServerPackageLicenseeVersion, StoredPackageCookedVersion.ToValue(), StoredPackageCookedLicenseeVersion)
324 Иначе
326   Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Cooked version file missing: %ls\n", *CookedVersionFile)
329 Объявляет — TMap<FString, FDateTime> ClientLocalFiles;
331 Объявляет — TArray<FString> DirectoriesToSkip;
332 Объявляет — TArray<FString> DirectoriesToNotRecurse;
333 Объявляет — FLocalTimestampDirectoryVisitor Visitor(*InnerPlatformFile, DirectoriesToSkip, DirectoriesToNotRecurse, false, /* bMakeLowerCased */ true);
335 Цикл — for (TArray<FString>::TConstIterator RootPathIt(ServerRootContentDirectories); RootPathIt; ++RootPathIt)
337   Объявляет — const FString& ContentFolder = *RootPathIt;
338   Вызывает InnerPlatformFile->IterateDirectory(*ContentFolder, Visitor)
341 Записывает в ClientLocalFiles значение MoveTemp(Visitor.FileTimes)
344 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Found '%d' locally cached file(s)", ClientLocalFiles.Num())
346 Если (FParse::Param(FCommandLine::Get(), TEXT("DeleteLocalCache")))
348   Записывает в bDeleteAllFiles значение true
351 Если (bDeleteAllFiles)
353   Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Deleting all '%d' cached file(s) due to missing cooked version file...", ClientLocalFiles.Num())
356   Вызывает InnerPlatformFile->CreateDirectoryTree(*(FPaths::GeneratedConfigDir()))
358   Объявляет — TUniquePtr<IFileHandle> FileHandle(InnerPlatformFile->OpenWrite(*CookedVersionFile));
359   Если (FileHandle.IsValid())
361     Вызывает FileHandle->Write((const uint8*)&ServerPackageVersion, sizeof(FPackageFileVersion))
362     Вызывает FileHandle->Write((const uint8*)&ServerPackageLicenseeVersion, sizeof(int32))
364   Иначе
366     Вызывает UE_LOGF(LogNetworkPlatformFile, Warning, "Failed to write cooked version file '%ls'", *CookedVersionFile)
370 Объявляет — int32 NumDeleted = 0;
371 Перебор — for (const auto& ClientFileTimePair : ClientLocalFiles)
373   Объявляет — const FString& Filename = ClientFileTimePair.Key;
374   Объявляет — bool bDeleteFile = bDeleteAllFiles;
376   Если (bDeleteFile)
378     Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Deleting cached file '%ls'", *Filename)
380   Иначе
382     Если (const FDateTime* ServerTime = ServerCachedFiles.Find(Filename))
384       Объявляет — FDateTime ClientTime = ClientFileTimePair.Value;
385       Объявляет — FTimespan TimeDiff = *ServerTime - ClientTime;
386       Объявляет — double TimeDiffInSeconds = TimeDiff.GetTotalSeconds();
387       Записывает в bDeleteFile значение (TimeDiffInSeconds > 1.0) || (TimeDiffInSeconds < -1.0)
389       Если (bDeleteFile)
391         Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Deleting outdated cached file '%ls' with time difference '%.3f's", *Filename, TimeDiffInSeconds)
393       Иначе
395         Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Keeping cached file '%ls' with time difference '%.3f's", *Filename, TimeDiffInSeconds)
398     Иначе
400       Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Deleting cached file '%ls' missing on server", *Filename)
401       Записывает в bDeleteFile значение true
405   Если (bDeleteFile)
408     Если (FCString::Stricmp(*FPaths::GetExtension(Filename), TEXT("pak")) != 0)
410       Вызывает InnerPlatformFile->DeleteFile(*Filename)
411       Операция — ++NumDeleted
416 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "Deleted '%d' of '%d' cached file(s)", NumDeleted, ClientLocalFiles.Num())
```

<a id="sym-1494977"></a>

## FNetworkPlatformFile::~FNetworkPlatformFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 419 · function

```
FNetworkPlatformFile::~FNetworkPlatformFile()
```

AST · строки 419–437

```
421 Если (!IsEngineExitRequested())
423   Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
424   Если ( FinishedAsyncNetworkReadUnsolicitedFiles )
426     Операция — delete FinishedAsyncNetworkReadUnsolicitedFiles
427     Записывает в FinishedAsyncNetworkReadUnsolicitedFiles значение NULL
429   Если ( FinishedAsyncWriteUnsolicitedFiles )
431     Операция — delete FinishedAsyncWriteUnsolicitedFiles
432     Записывает в FinishedAsyncWriteUnsolicitedFiles значение NULL
435   Вызывает Connection.Reset()
```

<a id="sym-1494978"></a>

## FNetworkPlatformFile::DeleteFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 439 · function

```
bool FNetworkPlatformFile::DeleteFile(const TCHAR * Filename)
```

Возвращает результат InnerPlatformFile->DeleteFile с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–450

```
449 Возвращает InnerPlatformFile->DeleteFile(Filename)
```

<a id="sym-1494979"></a>

## FNetworkPlatformFile::MoveFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 452 · function

```
bool FNetworkPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 452–473

```
461 Объявляет — FString RelativeFrom = From;
462 Вызывает MakeStandardNetworkFilename(RelativeFrom)
465 Если (!IsInLocalDirectory(RelativeFrom))
468   Вызывает EnsureFileIsLocal(RelativeFrom)
472 Возвращает InnerPlatformFile->MoveFile(To, From)
```

<a id="sym-1494980"></a>

## FNetworkPlatformFile::SetReadOnly

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 475 · function

```
bool FNetworkPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

Возвращает результат InnerPlatformFile->SetReadOnly с аргументами Filename, bNewReadOnlyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–481

```
480 Возвращает InnerPlatformFile->SetReadOnly(Filename, bNewReadOnlyValue)
```

<a id="sym-1494981"></a>

## FNetworkPlatformFile::SetTimeStamp

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 483 · function

```
void FNetworkPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

Передаёт управление InnerPlatformFile->SetTimeStamp с аргументами Filename, DateTime. Сам вызов записан как отдельная инструкция.

AST · строки 483–487

```
486 Вызывает InnerPlatformFile->SetTimeStamp(Filename, DateTime)
```

<a id="sym-1494982"></a>

## FNetworkPlatformFile::OpenRead

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 489 · function

```
IFileHandle * FNetworkPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 489–510

```
493 Объявляет — FString RelativeFilename = Filename;
494 Вызывает MakeStandardNetworkFilename(RelativeFilename)
496 Если (!IsInLocalDirectory(RelativeFilename))
498   Вызывает EnsureFileIsLocal(RelativeFilename)
501 Объявляет — double StartTime;
502 Объявляет — float ThisTime;
504 Записывает в StartTime значение FPlatformTime::Seconds()
505 Объявляет — IFileHandle* Result = InnerPlatformFile->OpenRead(Filename, bAllowWrite);
507 Записывает в ThisTime значение 1000.0f * float(FPlatformTime::Seconds() - StartTime)
509 Возвращает Result
```

<a id="sym-1494983"></a>

## FNetworkPlatformFile::OpenWrite

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 512 · function

```
IFileHandle * FNetworkPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

Возвращает результат InnerPlatformFile->OpenWrite с аргументами Filename, bAppend, bAllowRead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–518

```
517 Возвращает InnerPlatformFile->OpenWrite(Filename, bAppend, bAllowRead)
```

<a id="sym-1494984"></a>

## FNetworkPlatformFile::CreateDirectoryTree

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 520 · function

```
bool FNetworkPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

Возвращает результат InnerPlatformFile->CreateDirectoryTree с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–526

```
525 Возвращает InnerPlatformFile->CreateDirectoryTree(Directory)
```

<a id="sym-1494985"></a>

## FNetworkPlatformFile::CreateDirectory

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 528 · function

```
bool FNetworkPlatformFile::CreateDirectory(const TCHAR * Directory)
```

Возвращает результат InnerPlatformFile->CreateDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–534

```
533 Возвращает InnerPlatformFile->CreateDirectory(Directory)
```

<a id="sym-1494986"></a>

## FNetworkPlatformFile::DeleteDirectory

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 536 · function

```
bool FNetworkPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

Возвращает результат InnerPlatformFile->DeleteDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–542

```
541 Возвращает InnerPlatformFile->DeleteDirectory(Directory)
```

<a id="sym-1494987"></a>

## FNetworkPlatformFile::GetStatData

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 544 · function

```
FFileStatData FNetworkPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

Возвращает результат InnerPlatformFile->GetStatData с аргументами FilenameOrDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–550

```
549 Возвращает InnerPlatformFile->GetStatData(FilenameOrDirectory)
```

<a id="sym-1494988"></a>

## FNetworkPlatformFile::IterateDirectory

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 552 · function

```
bool FNetworkPlatformFile::IterateDirectory(const TCHAR * InDirectory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 552–589

```
558 Объявляет — bool bHadNoPath = InDirectory[0] == 0;
561 Объявляет — FString RelativeDirectory = InDirectory;
562 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
563 Если (IsInLocalDirectory(RelativeDirectory))
565   Возвращает InnerPlatformFile->IterateDirectory(InDirectory, Visitor)
569 Объявляет — bool RetVal = true;
571 Объявляет — FServerTOC::FDirectory* ServerDirectory = ServerFiles.FindDirectory(RelativeDirectory);
572 Если (ServerDirectory != NULL)
575   Цикл — for (FServerTOC::FDirectory::TIterator It(*ServerDirectory); It && RetVal == true; ++It)
577     Если (FPaths::GetPath(It.Key()) == RelativeDirectory)
580       Объявляет — bool bIsDirectory = It.Value() == 0;
583       Записывает в RetVal значение Visitor.CallShouldVisitAndVisit(bHadNoPath ? *FPaths::GetCleanFilename(It.Key()) : *It.Key(), bIsDirectory)
588 Возвращает RetVal
```

<a id="sym-1494989"></a>

## FNetworkPlatformFile::IterateDirectoryRecursively

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 591 · function

```
bool FNetworkPlatformFile::IterateDirectoryRecursively(const TCHAR * InDirectory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 591–626

```
596 Объявляет — FString RelativeDirectory = InDirectory;
597 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
599 Если (IsInLocalDirectory(RelativeDirectory))
601   Возвращает InnerPlatformFile->IterateDirectoryRecursively(InDirectory, Visitor)
605 Объявляет — bool RetVal = true;
607 Цикл — for (TMap<FString, FServerTOC::FDirectory*>::TIterator DirIt(ServerFiles.Directories); DirIt && RetVal == true; ++DirIt)
609   Если (DirIt.Key().StartsWith(RelativeDirectory))
611     Объявляет — FServerTOC::FDirectory& ServerDirectory = *DirIt.Value();
614     Цикл — for (FServerTOC::FDirectory::TIterator It(ServerDirectory); It && RetVal == true; ++It)
617       Объявляет — bool bIsDirectory = It.Value() == 0;
620       Записывает в RetVal значение Visitor.CallShouldVisitAndVisit(*It.Key(), bIsDirectory)
625 Возвращает RetVal
```

<a id="sym-1494990"></a>

## FNetworkPlatformFile::IterateDirectoryStat

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 628 · function

```
bool FNetworkPlatformFile::IterateDirectoryStat(const TCHAR * InDirectory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

AST · строки 628–675

```
634 Объявляет — bool bHadNoPath = InDirectory[0] == 0;
637 Объявляет — FString RelativeDirectory = InDirectory;
638 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
639 Если (IsInLocalDirectory(RelativeDirectory))
641   Возвращает InnerPlatformFile->IterateDirectoryStat(InDirectory, Visitor)
645 Объявляет — bool RetVal = true;
647 Объявляет — FServerTOC::FDirectory* ServerDirectory = ServerFiles.FindDirectory(RelativeDirectory);
648 Если (ServerDirectory != NULL)
651   Цикл — for (FServerTOC::FDirectory::TIterator It(*ServerDirectory); It && RetVal == true; ++It)
653     Если (FPaths::GetPath(It.Key()) == RelativeDirectory)
656       Объявляет — bool bIsDirectory = It.Value() == 0;
659       Объявляет — const FFileStatData StatData( FDateTime::MinValue(), FDateTime::MinValue(), (bIsDirectory) ? FDateTime::MinValue() : It.Value(), -1, // FileSize bIsDirectory, true // IsReadOnly );
669       Записывает в RetVal значение Visitor.CallShouldVisitAndVisit(bHadNoPath ? *FPaths::GetCleanFilename(It.Key()) : *It.Key(), StatData)
674 Возвращает RetVal
```

<a id="sym-1494991"></a>

## FNetworkPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 677 · function

```
bool FNetworkPlatformFile::IterateDirectoryStatRecursively(const TCHAR * InDirectory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

AST · строки 677–722

```
682 Объявляет — FString RelativeDirectory = InDirectory;
683 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
685 Если (IsInLocalDirectory(RelativeDirectory))
687   Возвращает InnerPlatformFile->IterateDirectoryStatRecursively(InDirectory, Visitor)
691 Объявляет — bool RetVal = true;
693 Цикл — for (TMap<FString, FServerTOC::FDirectory*>::TIterator DirIt(ServerFiles.Directories); DirIt && RetVal == true; ++DirIt)
695   Если (DirIt.Key().StartsWith(RelativeDirectory))
697     Объявляет — FServerTOC::FDirectory& ServerDirectory = *DirIt.Value();
700     Цикл — for (FServerTOC::FDirectory::TIterator It(ServerDirectory); It && RetVal == true; ++It)
703       Объявляет — bool bIsDirectory = It.Value() == 0;
706       Объявляет — const FFileStatData StatData( FDateTime::MinValue(), FDateTime::MinValue(), (bIsDirectory) ? FDateTime::MinValue() : It.Value(), 0, // FileSize bIsDirectory, true // IsReadOnly );
716       Записывает в RetVal значение Visitor.CallShouldVisitAndVisit(*It.Key(), StatData)
721 Возвращает RetVal
```

<a id="sym-1494992"></a>

## FNetworkPlatformFile::DeleteDirectoryRecursively

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 724 · function

```
bool FNetworkPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

Возвращает результат InnerPlatformFile->DeleteDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–730

```
729 Возвращает InnerPlatformFile->DeleteDirectory(Directory)
```

<a id="sym-1494993"></a>

## FNetworkPlatformFile::CopyFile

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 732 · function

```
bool FNetworkPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags,EPlatformFileWrite WriteFlags)
```

AST · строки 732–748

```
736 Объявляет — FString RelativeFrom = From;
737 Вызывает MakeStandardNetworkFilename(RelativeFrom)
740 Если (!IsInLocalDirectory(RelativeFrom))
743   Вызывает EnsureFileIsLocal(RelativeFrom)
747 Возвращает InnerPlatformFile->CopyFile(To, From, ReadFlags, WriteFlags)
```

<a id="sym-1494994"></a>

## FNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 750 · function

```
FString FNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

AST · строки 750–760

```
752 Объявляет — FString RelativeFrom = Filename;
753 Вызывает MakeStandardNetworkFilename(RelativeFrom)
755 Если (!IsInLocalDirectory(RelativeFrom))
757   Вызывает EnsureFileIsLocal(RelativeFrom)
759 Возвращает InnerPlatformFile->ConvertToAbsolutePathForExternalAppForRead(Filename)
```

<a id="sym-1494995"></a>

## FNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 762 · function

```
FString FNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

AST · строки 762–772

```
764 Объявляет — FString RelativeFrom = Filename;
765 Вызывает MakeStandardNetworkFilename(RelativeFrom)
767 Если (!IsInLocalDirectory(RelativeFrom))
769   Вызывает EnsureFileIsLocal(RelativeFrom)
771 Возвращает InnerPlatformFile->ConvertToAbsolutePathForExternalAppForWrite(Filename)
```

<a id="sym-1494996"></a>

## FNetworkPlatformFile::DirectoryExists

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 774 · function

```
bool FNetworkPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 774–786

```
776 Если (InnerPlatformFile->DirectoryExists(Directory))
778   Возвращает true
781 Объявляет — FString RelativeDirectory = Directory;
782 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
784 Объявляет — FServerTOC::FDirectory* ServerDirectory = ServerFiles.FindDirectory(RelativeDirectory);
785 Возвращает ServerDirectory != NULL
```

<a id="sym-1494997"></a>

## FNetworkPlatformFile::GetFileInfo

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 788 · function

```
void FNetworkPlatformFile::GetFileInfo(const TCHAR * Filename,FFileInfo & Info)
```

AST · строки 788–805

```
790 Объявляет — FString RelativeFilename = Filename;
791 Вызывает MakeStandardNetworkFilename(RelativeFilename)
794 Если (!IsInLocalDirectory(RelativeFilename))
796   Вызывает EnsureFileIsLocal(RelativeFilename)
799 Объявляет — const FFileStatData StatData = InnerPlatformFile->GetStatData(Filename);
800 Записывает в Info.FileExists значение StatData.bIsValid && !StatData.bIsDirectory
801 Записывает в Info.ReadOnly значение StatData.bIsReadOnly
802 Записывает в Info.Size значение StatData.FileSize
803 Записывает в Info.TimeStamp значение StatData.ModificationTime
804 Записывает в Info.AccessTimeStamp значение StatData.AccessTime
```

<a id="sym-1494998"></a>

## FNetworkPlatformFile::ConvertServerFilenameToClientFilename

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 807 · function

```
void FNetworkPlatformFile::ConvertServerFilenameToClientFilename(FString & FilenameToConvert)
```

Передаёт управление FNetworkPlatformFile::ConvertServerFilenameToClientFilename с аргументами FilenameToConvert, ServerEngineDir, ServerProjectDir, ServerEnginePlatformExtensionsDir, ServerProjectPlatformExtensionsDir. Сам вызов записан как отдельная инструкция.

AST · строки 807–810

```
809 Вызывает FNetworkPlatformFile::ConvertServerFilenameToClientFilename(FilenameToConvert, ServerEngineDir, ServerProjectDir, ServerEnginePlatformExtensionsDir, ServerProjectPlatformExtensionsDir)
```

<a id="sym-1494999"></a>

## FNetworkPlatformFile::FillGetFileList

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 812 · function

```
void FNetworkPlatformFile::FillGetFileList(FNetworkFileArchive & Payload)
```

AST · строки 812–855

```
814 Объявляет — TArray<FString> TargetPlatformNames;
815 Вызывает FPlatformMisc::GetValidTargetPlatforms(TargetPlatformNames)
816 Объявляет — FString GameName = FApp::GetProjectName();
817 Если (FPaths::IsProjectFilePathSet())
819   Записывает в GameName значение FPaths::GetProjectFilePath()
822 Объявляет — FString EngineRelPath = FPaths::EngineDir();
823 Объявляет — FString EngineRelPluginPath = FPaths::EnginePluginsDir();
824 Объявляет — FString GameRelPath = FPaths::ProjectDir();
825 Объявляет — FString GameRelPluginPath = FPaths::ProjectPluginsDir();
826 Объявляет — FString EnginePlatformExtensionsDir = UnsafeEnginePlatformExtensionDir();
827 Объявляет — FString ProjectPlatformExtensionsDir = UnsafeProjectPlatformExtensionDir();
829 Объявляет — TArray<FString> Directories;
830 Вызывает Directories.Add(EngineRelPath)
831 Вызывает Directories.Add(GameRelPath)
833 Операция — Payload << TargetPlatformNames
834 Операция — Payload << GameName
835 Операция — Payload << EngineRelPath
836 Операция — Payload << GameRelPath
837 Операция — Payload << EnginePlatformExtensionsDir
838 Операция — Payload << ProjectPlatformExtensionsDir
839 Операция — Payload << EngineRelPluginPath
840 Операция — Payload << GameRelPluginPath
841 Операция — Payload << Directories
842 Операция — Payload << ConnectionFlags
844 Объявляет — FString VersionInfo = GetVersionInfo();
845 Операция — Payload << VersionInfo
847 Объявляет — bool bBindAllDummy;
848 Объявляет — TSharedRef<FInternetAddr> HostAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, bBindAllDummy);
849 Объявляет — FString HostAddress = HostAddr->ToString(false);
850 Операция — Payload << HostAddress
852 Объявляет — TMap<FString,FString> CustomPlatformData;
853 Вызывает FPlatformMisc::GetNetworkFileCustomData(CustomPlatformData)
854 Операция — Payload << CustomPlatformData
```

<a id="sym-1495000"></a>

## FNetworkPlatformFile::ProcessServerInitialResponse

Source/Runtime/NetworkFile/Private/NetworkPlatformFile.cpp, строка 857 · function

```
void FNetworkPlatformFile::ProcessServerInitialResponse(FArrayReader & InResponse,FPackageFileVersion & OutServerPackageVersion,int32 & OutServerPackageLicenseeVersion)
```

AST · строки 857–887

```
860 Операция — InResponse << OutServerPackageVersion
861 Операция — InResponse << OutServerPackageLicenseeVersion
864 Операция — InResponse << ServerEngineDir
865 Операция — InResponse << ServerProjectDir
866 Операция — InResponse << ServerEnginePlatformExtensionsDir
867 Операция — InResponse << ServerProjectPlatformExtensionsDir
869 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "    Server EngineDir      = %ls", *ServerEngineDir)
870 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "     Local EngineDir      = %ls", *FPaths::EngineDir())
871 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "    Server ProjectDir     = %ls", *ServerProjectDir)
872 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "     Local ProjectDir     = %ls", *FPaths::ProjectDir())
873 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "    Server EnginePlatformExtDir = %ls", *ServerEnginePlatformExtensionsDir)
874 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "     Local EnginePlatformExtDir = %ls", *UnsafeEnginePlatformExtensionDir())
875 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "    Server ProjectPlatformExtDir = %ls", *ServerProjectPlatformExtensionsDir)
876 Вызывает UE_LOGF(LogNetworkPlatformFile, Display, "     Local ProjectPlatformExtDir = %ls", *UnsafeProjectPlatformExtensionDir())
879 Объявляет — TMap<FString, FDateTime> ServerFileMap;
880 Операция — InResponse << ServerFileMap
881 Цикл — for (TMap<FString, FDateTime>::TIterator It(ServerFileMap); It; ++It)
883   Объявляет — FString ServerFile = It.Key();
884   Вызывает ConvertServerFilenameToClientFilename(ServerFile)
885   Вызывает ServerFiles.AddFileOrDirectory(ServerFile, It.Value())
```

