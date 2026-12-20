# Записи 1489001–1490000

[По модулям](README.md) · [Предыдущий том](symbols-1489.md) · [Следующий том](symbols-1491.md)

<a id="sym-1489001"></a>

## UE::Net::Private::FChunkedDataWriter::ClearIndexIsAcked

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 111 · function

```
void UE::Net::Private::FChunkedDataWriter::ClearIndexIsAcked(uint32 Index)
```

AST · строки 111–114

```
113 Обновляет Acked[Index >> 5U] операцией &= с ~(1U << (Index & 31U))
```

<a id="sym-1489002"></a>

## UE::Net::Private::FChunkedDataWriter::IsIndexSent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 116 · function

```
bool UE::Net::Private::FChunkedDataWriter::IsIndexSent(uint32 Index) const
```

AST · строки 116–119

```
118 Возвращает (Sent[Index >> 5U] & (1U << (Index & 31U))) != 0U
```

<a id="sym-1489003"></a>

## UE::Net::Private::FChunkedDataWriter::IsSequenceSent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 121 · function

```
bool UE::Net::Private::FChunkedDataWriter::IsSequenceSent(uint32 Seq) const
```

AST · строки 121–124

```
123 Возвращает IsIndexSent(SequenceToIndex(Seq))
```

<a id="sym-1489004"></a>

## UE::Net::Private::FChunkedDataWriter::SetIndexIsSent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 126 · function

```
void UE::Net::Private::FChunkedDataWriter::SetIndexIsSent(uint32 Index)
```

AST · строки 126–129

```
128 Обновляет Sent[Index >> 5U] операцией |= с (1U << (Index & 31U))
```

<a id="sym-1489005"></a>

## UE::Net::Private::FChunkedDataWriter::SetSequenceIsSent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 131 · function

```
void UE::Net::Private::FChunkedDataWriter::SetSequenceIsSent(uint32 Seq)
```

AST · строки 131–134

```
133 Возвращает SetIndexIsSent(SequenceToIndex(Seq))
```

<a id="sym-1489006"></a>

## UE::Net::Private::FChunkedDataWriter::ClearIndexIsSent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 136 · function

```
void UE::Net::Private::FChunkedDataWriter::ClearIndexIsSent(uint32 Index)
```

AST · строки 136–139

```
138 Обновляет Sent[Index >> 5U] операцией &= с ~(1U << (Index & 31U))
```

<a id="sym-1489007"></a>

## UE::Net::Private::FChunkedDataWriter::ClearSequenceIsSent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 141 · function

```
void UE::Net::Private::FChunkedDataWriter::ClearSequenceIsSent(uint32 Seq)
```

AST · строки 141–144

```
143 Возвращает ClearIndexIsSent(SequenceToIndex(Seq))
```

<a id="sym-1489008"></a>

## UE::Net::Private::FChunkedDataWriter::SplitPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 146 · prototype

```
bool UE::Net::Private::FChunkedDataWriter::SplitPayload(FSendQueueEntry & SrcEntry,TConstArrayView<uint8> Payload,bool bIsExportPayload=false)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488975)

<a id="sym-1489009"></a>

## UE::Net::Private::FChunkedDataWriter::CreateExportPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 147 · prototype

```
FReferencesForExport * UE::Net::Private::FChunkedDataWriter::CreateExportPayload()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488976)

<a id="sym-1489010"></a>

## UE::Net::Private::FChunkedDataWriter::ResetExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 148 · prototype

```
void UE::Net::Private::FChunkedDataWriter::ResetExports()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488977)

<a id="sym-1489011"></a>

## UE::Net::Private::FChunkedDataWriter::EnqueuePayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 149 · prototype

```
bool UE::Net::Private::FChunkedDataWriter::EnqueuePayload(const TSharedPtr<TArray64<uint8>> & Payload)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488978)

<a id="sym-1489012"></a>

## UE::Net::Private::FChunkedDataWriter::CanSend

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 150 · prototype

```
bool UE::Net::Private::FChunkedDataWriter::CanSend() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488979)

<a id="sym-1489013"></a>

## UE::Net::Private::FChunkedDataWriter::UpdateSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 151 · prototype

```
bool UE::Net::Private::FChunkedDataWriter::UpdateSendQueue()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488982)

<a id="sym-1489014"></a>

## UE::Net::Private::FChunkedDataWriter::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 152 · prototype

```
EWriteResult UE::Net::Private::FChunkedDataWriter::BeginWrite(const FBeginWriteParameters & Params)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488980)

<a id="sym-1489015"></a>

## UE::Net::Private::FChunkedDataWriter::WriteData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 153 · prototype

```
EWriteResult UE::Net::Private::FChunkedDataWriter::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488983)

<a id="sym-1489016"></a>

## UE::Net::Private::FChunkedDataWriter::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 154 · prototype

```
bool UE::Net::Private::FChunkedDataWriter::HasAcknowledgedAllReliableData() const
```

[Разбор связанной реализации](symbols-1489.md#sym-1488981)

<a id="sym-1489017"></a>

## UE::Net::Private::FChunkedDataWriter::PopDeliveredChunks

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 155 · prototype

```
void UE::Net::Private::FChunkedDataWriter::PopDeliveredChunks()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488986)

<a id="sym-1489018"></a>

## UE::Net::Private::FChunkedDataWriter::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 156 · prototype

```
void UE::Net::Private::FChunkedDataWriter::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488987)

<a id="sym-1489019"></a>

## UE::Net::Private::FChunkedDataWriter::RemoveSendQueueEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 157 · prototype

```
void UE::Net::Private::FChunkedDataWriter::RemoveSendQueueEntry(FSendQueueEntry * SendQueueEntry)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488984)

<a id="sym-1489020"></a>

## UE::Net::Private::FChunkedDataWriter::GetQueuedBytes

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ChunkedDataStream/ChunkedDataWriter.h, строка 160 · function

```
uint32 UE::Net::Private::FChunkedDataWriter::GetQueuedBytes() const
```

AST · строки 160–163

```
162 Возвращает CurrentBytesInSendQueue
```

<a id="sym-1489021"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIrisConditionals,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1489022"></a>

## UE::Net::Private::FReplicationConditionals::FReplicationConditionals

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 37 · function

```
UE::Net::Private::FReplicationConditionals::FReplicationConditionals()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1489023"></a>

## UE::Net::Private::FReplicationConditionals::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 41 · function

```
void UE::Net::Private::FReplicationConditionals::Init(FReplicationConditionalsInitParams & Params)
```

AST · строки 41–62

```
43 Ветка препроцессора — #if DO_CHECK
46   Объявляет — const FPerObjectInfo ObjectInfo{static_cast<decltype(FPerObjectInfo::AutonomousConnectionId)>(Params.MaxConnectionCount)};
47   Вызывает check(ObjectInfo.AutonomousConnectionId == Params.MaxConnectionCount)
51 Записывает в NetRefHandleManager значение Params.NetRefHandleManager
52 Записывает в ReplicationFiltering значение Params.ReplicationFiltering
53 Записывает в ReplicationConnections значение Params.ReplicationConnections
54 Записывает в BaselineInvalidationTracker значение Params.BaselineInvalidationTracker
55 Записывает в NetObjectGroups значение Params.NetObjectGroups
56 Записывает в MaxInternalNetRefIndex значение Params.MaxInternalNetRefIndex
57 Записывает в MaxConnectionCount значение Params.MaxConnectionCount
59 Вызывает PerObjectInfos.SetNumZeroed(MaxInternalNetRefIndex)
60 Вызывает ConnectionInfos.SetNum(MaxConnectionCount + 1U)
61 Вызывает ObjectsWithDirtyLifetimeConditionals.Init(Params.MaxInternalNetRefIndex)
```

<a id="sym-1489024"></a>

## UE::Net::Private::FReplicationConditionals::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 64 · function

```
void UE::Net::Private::FReplicationConditionals::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 64–80

```
66 Записывает в MaxInternalNetRefIndex значение NewMaxInternalIndex
68 Вызывает PerObjectInfos.SetNumZeroed(NewMaxInternalIndex)
70 Вызывает ObjectsWithDirtyLifetimeConditionals.SetNumBits(NewMaxInternalIndex)
72 Перебор — for (FPerConnectionInfo& ConnectionInfo : ConnectionInfos)
75   Если (!ConnectionInfo.ObjectConditionals.IsEmpty())
77     Вызывает ConnectionInfo.ObjectConditionals.SetNumZeroed(NewMaxInternalIndex)
```

<a id="sym-1489025"></a>

## UE::Net::Private::FReplicationConditionals::OnInternalNetRefIndicesFreed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 82 · function

```
void UE::Net::Private::FReplicationConditionals::OnInternalNetRefIndicesFreed(const TConstArrayView<FInternalNetRefIndex> & FreedIndices)
```

AST · строки 82–98

```
84 Вызывает IRIS_PROFILER_SCOPE(FReplicationConditionals_OnInternalNetRefIndicesFreed)
85 Перебор — for (const FInternalNetRefIndex ObjectIndex : FreedIndices)
87   Вызывает ClearPerObjectInfo(ObjectIndex)
90 Объявляет — const FNetBitArray& ValidConnections = ReplicationConnections->GetValidConnections();
91 Если (ValidConnections.FindLastOne() != FNetBitArrayBase::InvalidIndex)
93   Перебор — for (const FInternalNetRefIndex ObjectIndex : FreedIndices)
95     Вызывает ClearConnectionInfosForObject(ValidConnections, ObjectIndex)
```

<a id="sym-1489026"></a>

## UE::Net::Private::FReplicationConditionals::MarkLifeTimeConditionalsDirtyForObjectsInGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 100 · function

```
void UE::Net::Private::FReplicationConditionals::MarkLifeTimeConditionalsDirtyForObjectsInGroup(FNetObjectGroupHandle GroupHandle)
```

AST с фрагментами · строки 100–118

```
102 Фрагмент с неоднозначным синтаксисом — IRIS_PROFILER_SCOPE(MarkLifeTimeConditionalsDirtyForObjectsInGroup) const
104 Объявляет — FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
105 Если (GroupHandle.IsReservedNetObjectGroup())
107   Вызывает UE_LOGF(LogIris, Warning, "FReplicationConditionals::MarkLifeTimeConditionalsDirtyForObjectsInGroup - Marking reserved group dirty is not allowed. GroupIndex: %u which is not allowed.", GroupIndex)
108   Завершает вызов без значения
111 Если (const FNetObjectGroup* Group = NetObjectGroups->GetGroup(GroupHandle))
113   Перебор — for (FInternalNetRefIndex InternalObjectIndex : Group->Members)
115     Вызывает ObjectsWithDirtyLifetimeConditionals.SetBit(InternalObjectIndex)
```

<a id="sym-1489027"></a>

## UE::Net::Private::FReplicationConditionals::SetConditionConnectionFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 120 · function

```
bool UE::Net::Private::FReplicationConditionals::SetConditionConnectionFilter(FInternalNetRefIndex ObjectIndex,EReplicationCondition Condition,uint32 ConnectionId,bool bEnable)
```

AST · строки 120–150

```
122 Если (ConnectionId >= MaxConnectionCount)
124   Возвращает false
127 Если (!ensure(Condition == EReplicationCondition::RoleAutonomous))
129   Вызывает UE_LOGF(LogIris, Error, "Only EReplicationCondition::RoleAutonomous supports connection filtering, got '%u'.", uint32(Condition))
130   Возвращает false
133 Объявляет — const uint32 AutonomousConnectionId = (ConnectionId == 0U || !bEnable) ? 0U : ConnectionId;
134 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectIndex);
135 Если (ObjectInfo->AutonomousConnectionId != AutonomousConnectionId)
137   Вызывает UE_LOGF(LogIrisConditionals, Verbose, "SetConditionConnectionFilter %ls. AutonomousConnectionId: %u", *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), AutonomousConnectionId)
139   Объявляет — const uint32 ConnIdForBaselineInvalidation = (bEnable ? ConnectionId : ObjectInfo->AutonomousConnectionId);
140   Записывает в ObjectInfo->AutonomousConnectionId значение uint16(AutonomousConnectionId)
142   Вызывает MarkRemoteRoleDirty(ObjectIndex)
144   Вызывает ObjectsWithDirtyLifetimeConditionals.SetBit(ObjectIndex)
146   Вызывает InvalidateBaselinesForObjectHierarchy(ObjectIndex, TConstArrayView<uint32>(&ConnIdForBaselineInvalidation, 1))
149 Возвращает true
```

<a id="sym-1489028"></a>

## UE::Net::Private::FReplicationConditionals::SetOwningConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 152 · function

```
void UE::Net::Private::FReplicationConditionals::SetOwningConnection(FInternalNetRefIndex ObjectIndex,uint32 OwningConnectionId)
```

AST · строки 152–177

```
154 Объявляет — const uint32 OldOwningConnectionId = ReplicationFiltering->GetOwningConnection(ObjectIndex);
155 Если (OldOwningConnectionId != OwningConnectionId && (OwningConnectionId == InvalidConnectionId || ReplicationConnections->IsValidConnection(OwningConnectionId)))
157   Вызывает UE_LOGF(LogIrisConditionals, Verbose, "SetOwningConnection on object %u. Connection: %u", ObjectIndex, OwningConnectionId)
160   Вызывает ObjectsWithDirtyLifetimeConditionals.SetBit(ObjectIndex)
164   Объявляет — const uint32 ConnectionIdToInvalidateCandidates[] = {OldOwningConnectionId, OwningConnectionId};
165   Объявляет — uint32 ConnectionIdsToInvalidate[UE_ARRAY_COUNT(ConnectionIdToInvalidateCandidates)];
166   Объявляет — uint32 ConnectionIdCount = 0;
167   Перебор — for (uint32 ConnectionId : ConnectionIdToInvalidateCandidates)
169     Если (ConnectionId != InvalidConnectionId)
171       Записывает в ConnectionIdsToInvalidate[ConnectionIdCount++] значение ConnectionId
174   Вызывает InvalidateBaselinesForObjectHierarchy(ObjectIndex, TConstArrayView<uint32>(ConnectionIdsToInvalidate, ConnectionIdCount))
```

<a id="sym-1489029"></a>

## UE::Net::Private::FReplicationConditionals::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 179 · function

```
void UE::Net::Private::FReplicationConditionals::AddConnection(uint32 ConnectionId,ENetConnectionTraits NetConnectionTraits)
```

AST · строки 179–185

```
182 Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
183 Вызывает ConnectionInfo.ObjectConditionals.SetNumZeroed(MaxInternalNetRefIndex)
184 Записывает в ConnectionInfo.NetConnectionTraits значение NetConnectionTraits
```

<a id="sym-1489030"></a>

## UE::Net::Private::FReplicationConditionals::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 187 · function

```
void UE::Net::Private::FReplicationConditionals::RemoveConnection(uint32 ConnectionId)
```

AST · строки 187–193

```
190 Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
191 Вызывает ConnectionInfo.ObjectConditionals.Empty()
192 Записывает в ConnectionInfo.NetConnectionTraits значение ENetConnectionTraits::None
```

<a id="sym-1489031"></a>

## UE::Net::Private::FReplicationConditionals::SetAutonomousAsSimulated

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 195 · function

```
void UE::Net::Private::FReplicationConditionals::SetAutonomousAsSimulated(uint32 ConnectionId,bool bEnabled)
```

AST · строки 195–206

```
197 Если (ConnectionInfos.IsValidIndex(ConnectionId))
199   Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
200   Записывает в ConnectionInfo.bAutonomousAsSimulated значение bEnabled
202 Иначе
204   Вызывает UE_LOGF(LogIris, Warning, "Attempting to set AutonomousAsSimulated on an invalid connection id %d", ConnectionId)
```

<a id="sym-1489032"></a>

## UE::Net::Private::FReplicationConditionals::SetCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 208 · function

```
bool UE::Net::Private::FReplicationConditionals::SetCondition(FInternalNetRefIndex ObjectIndex,EReplicationCondition Condition,bool bEnable)
```

AST · строки 208–236

```
210 Если (!ensure(Condition != EReplicationCondition::RoleAutonomous))
212   Вызывает UE_LOGF(LogIris, Error, "%ls", TEXT("EReplicationCondition::RoleAutonomous requires a connection."))
213   Возвращает false
216 Если (Condition == EReplicationCondition::ReplicatePhysics)
218   Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectIndex);
219   Если (bEnable && !ObjectInfo->bRepPhysics)
221     Вызывает UE_LOGF(LogIrisConditionals, Verbose, "SetCondition object %ls. EReplicationCondition::ReplicatePhysics: %u", *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), bEnable ? 1U : 0U)
224     Объявляет — const uint32 ConnIdForBaselineInvalidation = BaselineInvalidationTracker->InvalidateBaselineForAllConnections;
225     Вызывает InvalidateBaselinesForObjectHierarchy(ObjectIndex, TConstArrayView<uint32>(&ConnIdForBaselineInvalidation, 1))
228     Вызывает ObjectsWithDirtyLifetimeConditionals.SetBit(ObjectIndex)
230   Записывает в ObjectInfo->bRepPhysics значение bEnable ? 1U : 0U
231   Возвращает true
234 Вызывает ensureMsgf(false, TEXT("Unhandled EReplicationCondition '%u'"), uint32(Condition))
235 Возвращает false
```

<a id="sym-1489033"></a>

## UE::Net::Private::FReplicationConditionals::InitPropertyCustomConditions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 238 · function

```
void UE::Net::Private::FReplicationConditionals::InitPropertyCustomConditions(FInternalNetRefIndex ObjectIndex)
```

AST · строки 238–310

```
240 Вызывает IRIS_PROFILER_SCOPE(FReplicationConditionals_InitPropertyCustomConditions)
242 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
243 Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
245 Если (NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex) == nullptr || !EnumHasAnyFlags(Protocol->ProtocolTraits, EReplicationProtocolTraits::HasLifetimeConditionals))
247   Завершает вызов без значения
251 Объявляет — constexpr uint32 MaxFragmentOwnerCount = 1U;
252 Объявляет — UObject* FragmentOwners[MaxFragmentOwnerCount] = {};
253 Объявляет — FReplicationStateOwnerCollector FragmentOwnerCollector(FragmentOwners, MaxFragmentOwnerCount);
255 Объявляет — FReplicationFragment* const * Fragments = ReplicatedObjectData.InstanceProtocol->Fragments;
256 Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ReplicatedObjectData.InstanceProtocol;
257 Объявляет — const uint32 FragmentCount = InstanceProtocol->FragmentCount;
258 Объявляет — const uint32 FirstRelevantStateIndex = Protocol->FirstLifetimeConditionalsStateIndex;
260 Объявляет — const UObject* LastOwner = nullptr;
261 Перебор — for (const FReplicationStateDescriptor*& StateDescriptor : MakeArrayView(Protocol->ReplicationStateDescriptors + FirstRelevantStateIndex, static_cast<int32>(Protocol->ReplicationStateCount - FirstRelevantStateIndex)))
263   Если (EnumHasAnyFlags(StateDescriptor->Traits, EReplicationStateTraits::HasLifetimeConditionals))
265     Объявляет — const SIZE_T StateIndex = &StateDescriptor - Protocol->ReplicationStateDescriptors;
268     Объявляет — const FReplicationFragment* ReplicationFragment = InstanceProtocol->Fragments[StateIndex];
269     Вызывает FragmentOwnerCollector.Reset()
270     Вызывает ReplicationFragment->CollectOwner(&FragmentOwnerCollector)
271     Если (FragmentOwnerCollector.GetOwnerCount() == 0U)
274       Переходит к следующей итерации — continue;
277     Объявляет — const UObject* CurrentOwner = FragmentOwnerCollector.GetOwners()[0];
278     Объявляет — TSharedPtr<FRepChangedPropertyTracker> ChangedPropertyTracker;
279     Если (CurrentOwner != LastOwner)
281       Записывает в ChangedPropertyTracker значение FNetPropertyConditionManager::Get().FindOrCreatePropertyTracker(CurrentOwner)
284     Объявляет — const FReplicationInstanceProtocol::FFragmentData& Fragment = InstanceProtocol->FragmentData[StateIndex];
285     Объявляет — FNetBitArrayView ConditionalChangeMask = GetMemberConditionalChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
288     Объявляет — const FRepChangedPropertyTracker* Tracker = ChangedPropertyTracker.Get();
289     Перебор — for (const FReplicationStateMemberLifetimeConditionDescriptor& MemberLifeTimeConditionDescriptor : MakeArrayView(StateDescriptor->MemberLifetimeConditionDescriptors, StateDescriptor->MemberCount))
291       Объявляет — const SIZE_T MemberIndex = &MemberLifeTimeConditionDescriptor - StateDescriptor->MemberLifetimeConditionDescriptors;
292       Объявляет — const uint16 RepIndex = StateDescriptor->MemberProperties[MemberIndex]->RepIndex;
293       Если (!Tracker->IsParentActive(RepIndex))
295         Объявляет — const FReplicationStateMemberChangeMaskDescriptor& MemberChangeMaskDescriptor = StateDescriptor->MemberChangeMaskDescriptors[MemberIndex];
296         Вызывает ConditionalChangeMask.ClearBits(MemberChangeMaskDescriptor.BitOffset, MemberChangeMaskDescriptor.BitCount)
299       Если (MemberLifeTimeConditionDescriptor.Condition == COND_Dynamic)
301         Объявляет — ELifetimeCondition Condition = Tracker->GetDynamicCondition(RepIndex);
302         Если (Condition != COND_Dynamic)
304           Вызывает SetDynamicCondition(ObjectIndex, RepIndex, Condition)
```

<a id="sym-1489034"></a>

## UE::Net::Private::FReplicationConditionals::SetPropertyCustomCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 313 · function

```
bool UE::Net::Private::FReplicationConditionals::SetPropertyCustomCondition(FInternalNetRefIndex ObjectIndex,const void * Owner,uint16 RepIndex,bool bIsActive)
```

AST · строки 313–441

```
315 Вызывает IRIS_PROFILER_SCOPE(FReplicationConditionals_SetPropertyCustomCondition)
317 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
318 Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
320 Если (NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex) == nullptr || !EnumHasAnyFlags(Protocol->ProtocolTraits, EReplicationProtocolTraits::HasLifetimeConditionals))
322   Возвращает false
325 Если (Protocol->LifetimeConditionalsStateCount == 1U)
327   Объявляет — const SIZE_T StateIndex = Protocol->FirstLifetimeConditionalsStateIndex;
328   Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ReplicatedObjectData.InstanceProtocol;
329   Объявляет — const FReplicationInstanceProtocol::FFragmentData& Fragment = InstanceProtocol->FragmentData[StateIndex];
330   Объявляет — const FReplicationStateDescriptor* StateDescriptor = Protocol->ReplicationStateDescriptors[StateIndex];
333   Если (RepIndex >= StateDescriptor->RepIndexCount)
335     Вызывает UE_LOGF(LogIris, Warning, "Trying to change non-existing custom conditional for RepIndex %u in protocol %ls", RepIndex, ToCStr(Protocol->DebugName))
336     Возвращает false
340   Объявляет — const FReplicationStateMemberRepIndexToMemberIndexDescriptor& RepIndexToMemberIndexDescriptor = StateDescriptor->MemberRepIndexToMemberIndexDescriptors[RepIndex];
341   Если (RepIndexToMemberIndexDescriptor.MemberIndex == FReplicationStateMemberRepIndexToMemberIndexDescriptor::InvalidEntry)
343     Вызывает UE_LOGF(LogIris, Warning, "Trying to change non-existing custom conditional for RepIndex %u in protocol %ls", RepIndex, ToCStr(Protocol->DebugName))
344     Возвращает false
347   Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = StateDescriptor->MemberChangeMaskDescriptors[RepIndexToMemberIndexDescriptor.MemberIndex];
348   Объявляет — FNetBitArrayView ConditionalChangeMask = UE::Net::Private::GetMemberConditionalChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
350   Если (bIsActive)
352     Вызывает ConditionalChangeMask.SetBits(ChangeMaskDescriptor.BitOffset, ChangeMaskDescriptor.BitCount)
355     Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::GetMemberChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
356     Объявляет — FReplicationStateHeader& ReplicationStateHeader = UE::Net::Private::GetReplicationStateHeader(Fragment.ExternalSrcBuffer, StateDescriptor);
357     Вызывает MarkDirty(ReplicationStateHeader, MemberChangeMask, ChangeMaskDescriptor)
360     Вызывает BaselineInvalidationTracker->InvalidateBaselines(ObjectIndex, BaselineInvalidationTracker->InvalidateBaselineForAllConnections)
362   Иначе
364     Вызывает ConditionalChangeMask.ClearBits(ChangeMaskDescriptor.BitOffset, ChangeMaskDescriptor.BitCount)
367 Иначе
370   Объявляет — constexpr uint32 MaxFragmentOwnerCount = 1U;
371   Объявляет — UObject* FragmentOwners[MaxFragmentOwnerCount] = {};
372   Объявляет — FReplicationStateOwnerCollector FragmentOwnerCollector(FragmentOwners, MaxFragmentOwnerCount);
374   Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ReplicatedObjectData.InstanceProtocol;
376   Объявляет — const uint32 FirstRelevantStateIndex = Protocol->FirstLifetimeConditionalsStateIndex;
377   Перебор — for (const FReplicationStateDescriptor*& StateDescriptor : MakeArrayView(Protocol->ReplicationStateDescriptors + FirstRelevantStateIndex, static_cast<int32>(Protocol->ReplicationStateCount - FirstRelevantStateIndex)))
379     Если (EnumHasAnyFlags(StateDescriptor->Traits, EReplicationStateTraits::HasLifetimeConditionals))
381       Объявляет — const SIZE_T StateIndex = &StateDescriptor - Protocol->ReplicationStateDescriptors;
385       Объявляет — const FReplicationFragment* ReplicationFragment = InstanceProtocol->Fragments[StateIndex];
387       Вызывает FragmentOwnerCollector.Reset()
388       Вызывает ReplicationFragment->CollectOwner(&FragmentOwnerCollector)
389       Если (FragmentOwnerCollector.GetOwnerCount() == 0U || FragmentOwnerCollector.GetOwners()[0] != Owner)
392         Переходит к следующей итерации — continue;
397       Если (RepIndex >= StateDescriptor->RepIndexCount)
399         Переходит к следующей итерации — continue;
403       Объявляет — const FReplicationStateMemberRepIndexToMemberIndexDescriptor& RepIndexToMemberIndexDescriptor = StateDescriptor->MemberRepIndexToMemberIndexDescriptors[RepIndex];
404       Если (RepIndexToMemberIndexDescriptor.MemberIndex == FReplicationStateMemberRepIndexToMemberIndexDescriptor::InvalidEntry)
406         Переходит к следующей итерации — continue;
410       Объявляет — const FReplicationInstanceProtocol::FFragmentData& Fragment = InstanceProtocol->FragmentData[StateIndex];
412       Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = StateDescriptor->MemberChangeMaskDescriptors[RepIndexToMemberIndexDescriptor.MemberIndex];
413       Объявляет — FNetBitArrayView ConditionalChangeMask = GetMemberConditionalChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
415       Если (bIsActive)
417         Вызывает ConditionalChangeMask.SetBits(ChangeMaskDescriptor.BitOffset, ChangeMaskDescriptor.BitCount)
420         Объявляет — FNetBitArrayView MemberChangeMask = GetMemberChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
421         Объявляет — FReplicationStateHeader& Header = GetReplicationStateHeader(Fragment.ExternalSrcBuffer, StateDescriptor);
423         Вызывает MarkDirty(Header, MemberChangeMask, ChangeMaskDescriptor)
426         Вызывает BaselineInvalidationTracker->InvalidateBaselines(ObjectIndex, BaselineInvalidationTracker->InvalidateBaselineForAllConnections)
428       Иначе
430         Вызывает ConditionalChangeMask.ClearBits(ChangeMaskDescriptor.BitOffset, ChangeMaskDescriptor.BitCount)
433       Возвращает true
437   Вызывает UE_LOGF(LogIris, Warning, "Trying to change non-existing custom conditional for RepIndex %u in protocol %ls", RepIndex, ToCStr(Protocol->DebugName))
440 Возвращает false
```

<a id="sym-1489035"></a>

## UE::Net::Private::FReplicationConditionals::SetPropertyDynamicCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 443 · function

```
bool UE::Net::Private::FReplicationConditionals::SetPropertyDynamicCondition(FInternalNetRefIndex ObjectIndex,const void * Owner,uint16 RepIndex,ELifetimeCondition Condition)
```

AST · строки 443–571

```
445 Вызывает IRIS_PROFILER_SCOPE(FReplicationConditionals_SetPropertyDynamicCondition)
447 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
448 Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
450 Если (NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex) == nullptr || !EnumHasAnyFlags(Protocol->ProtocolTraits, EReplicationProtocolTraits::HasLifetimeConditionals))
452   Возвращает false
455 Если (Protocol->LifetimeConditionalsStateCount == 1U)
457   Объявляет — const SIZE_T StateIndex = Protocol->FirstLifetimeConditionalsStateIndex;
458   Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ReplicatedObjectData.InstanceProtocol;
459   Объявляет — const FReplicationInstanceProtocol::FFragmentData& Fragment = InstanceProtocol->FragmentData[StateIndex];
460   Объявляет — const FReplicationStateDescriptor* StateDescriptor = Protocol->ReplicationStateDescriptors[StateIndex];
462   Если (RepIndex >= StateDescriptor->RepIndexCount)
464     Вызывает UE_LOGF(LogIris, Warning, "Trying to change non-existing dynamic conditional for RepIndex %u in protocol %ls", RepIndex, ToCStr(Protocol->DebugName))
465     Возвращает false
468   Объявляет — const FReplicationStateMemberRepIndexToMemberIndexDescriptor& RepIndexToMemberIndexDescriptor = StateDescriptor->MemberRepIndexToMemberIndexDescriptors[RepIndex];
469   Объявляет — const uint16 MemberIndex = RepIndexToMemberIndexDescriptor.MemberIndex;
470   Если ((MemberIndex == FReplicationStateMemberRepIndexToMemberIndexDescriptor::InvalidEntry))
472     Вызывает UE_LOGF(LogIris, Warning, "Trying to change non-existing dynamic conditional for RepIndex %u in protocol %ls", RepIndex, ToCStr(Protocol->DebugName))
473     Возвращает false
476   Если (StateDescriptor->MemberLifetimeConditionDescriptors[MemberIndex].Condition != COND_Dynamic)
478     Вызывает UE_LOGF(LogIris, Warning, "Trying to change condition for member %ls with wrong condition in protocol %ls", ToCStr(StateDescriptor->MemberDebugDescriptors[MemberIndex].DebugName), ToCStr(Protocol->DebugName))
479     Возвращает false
482   Объявляет — const ELifetimeCondition OldCondition = GetDynamicCondition(ObjectIndex, RepIndex);
483   Вызывает SetDynamicCondition(ObjectIndex, RepIndex, Condition)
486   Если (DynamicConditionChangeRequiresBaselineInvalidation(OldCondition, Condition))
488     Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = StateDescriptor->MemberChangeMaskDescriptors[MemberIndex];
490     Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::GetMemberChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
491     Объявляет — FReplicationStateHeader& ReplicationStateHeader = UE::Net::Private::GetReplicationStateHeader(Fragment.ExternalSrcBuffer, StateDescriptor);
492     Вызывает MarkDirty(ReplicationStateHeader, MemberChangeMask, ChangeMaskDescriptor)
495     Вызывает BaselineInvalidationTracker->InvalidateBaselines(ObjectIndex, BaselineInvalidationTracker->InvalidateBaselineForAllConnections)
498   Возвращает true
500 Иначе
502   Объявляет — constexpr uint32 MaxFragmentOwnerCount = 1U;
503   Объявляет — UObject* FragmentOwners[MaxFragmentOwnerCount] = {};
504   Объявляет — FReplicationStateOwnerCollector FragmentOwnerCollector(FragmentOwners, MaxFragmentOwnerCount);
506   Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ReplicatedObjectData.InstanceProtocol;
508   Объявляет — const uint32 FirstRelevantStateIndex = Protocol->FirstLifetimeConditionalsStateIndex;
509   Перебор — for (const FReplicationStateDescriptor*& StateDescriptor : MakeArrayView(Protocol->ReplicationStateDescriptors + FirstRelevantStateIndex, static_cast<int32>(Protocol->ReplicationStateCount - FirstRelevantStateIndex)))
511     Если (EnumHasAnyFlags(StateDescriptor->Traits, EReplicationStateTraits::HasLifetimeConditionals))
513       Объявляет — const SIZE_T StateIndex = &StateDescriptor - Protocol->ReplicationStateDescriptors;
517       Объявляет — const FReplicationFragment* ReplicationFragment = InstanceProtocol->Fragments[StateIndex];
519       Вызывает FragmentOwnerCollector.Reset()
520       Вызывает ReplicationFragment->CollectOwner(&FragmentOwnerCollector)
521       Если (FragmentOwnerCollector.GetOwnerCount() == 0U || FragmentOwnerCollector.GetOwners()[0] != Owner)
524         Переходит к следующей итерации — continue;
529       Если (RepIndex >= StateDescriptor->RepIndexCount)
531         Переходит к следующей итерации — continue;
535       Объявляет — const FReplicationStateMemberRepIndexToMemberIndexDescriptor& RepIndexToMemberIndexDescriptor = StateDescriptor->MemberRepIndexToMemberIndexDescriptors[RepIndex];
536       Объявляет — const uint16 MemberIndex = RepIndexToMemberIndexDescriptor.MemberIndex;
537       Если (MemberIndex == FReplicationStateMemberRepIndexToMemberIndexDescriptor::InvalidEntry)
539         Переходит к следующей итерации — continue;
543       Если (StateDescriptor->MemberLifetimeConditionDescriptors[MemberIndex].Condition != COND_Dynamic)
545         Вызывает UE_LOGF(LogIris, Warning, "Trying to change condition for member %ls with wrong condition in protocol %ls", ToCStr(StateDescriptor->MemberDebugDescriptors[MemberIndex].DebugName), ToCStr(Protocol->DebugName))
546         Возвращает false
549       Объявляет — const ELifetimeCondition OldCondition = GetDynamicCondition(ObjectIndex, RepIndex);
550       Вызывает SetDynamicCondition(ObjectIndex, RepIndex, Condition)
553       Если (DynamicConditionChangeRequiresBaselineInvalidation(OldCondition, Condition))
555         Объявляет — const FReplicationInstanceProtocol::FFragmentData& Fragment = InstanceProtocol->FragmentData[StateIndex];
556         Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = StateDescriptor->MemberChangeMaskDescriptors[MemberIndex];
558         Объявляет — FNetBitArrayView MemberChangeMask = UE::Net::Private::GetMemberChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
559         Объявляет — FReplicationStateHeader& ReplicationStateHeader = UE::Net::Private::GetReplicationStateHeader(Fragment.ExternalSrcBuffer, StateDescriptor);
560         Вызывает MarkDirty(ReplicationStateHeader, MemberChangeMask, ChangeMaskDescriptor)
562         Вызывает BaselineInvalidationTracker->InvalidateBaselines(ObjectIndex, BaselineInvalidationTracker->InvalidateBaselineForAllConnections)
565       Возвращает true
570 Возвращает false
```

<a id="sym-1489036"></a>

## UE::Net::Private::FReplicationConditionals::Update

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 573 · function

```
void UE::Net::Private::FReplicationConditionals::Update()
```

AST · строки 573–579

```
575 Если (bEnableUpdateObjectsWithDirtyConditionals)
577   Вызывает UpdateAndResetObjectsWithDirtyConditionals()
```

<a id="sym-1489037"></a>

## UE::Net::Private::FReplicationConditionals::GetChildSubObjectsToReplicate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 581 · function

```
void UE::Net::Private::FReplicationConditionals::GetChildSubObjectsToReplicate(uint32 ReplicatingConnectionId,const FConditionalsMask & LifetimeConditionals,const FInternalNetRefIndex ParentObjectIndex,const FChildSubObjectsInfo & SubObjectsInfo,FSubObjectsToReplicateArray & OutSubObjectsToReplicate) const
```

AST · строки 581–695

```
583 Если (SubObjectsInfo.SubObjectLifeTimeConditions == nullptr)
585   Цикл — for (uint32 ArrayIndex = 0; ArrayIndex < SubObjectsInfo.NumSubObjects; ++ArrayIndex)
587     Объявляет — FInternalNetRefIndex SubObjectIndex = SubObjectsInfo.ChildSubObjects[ArrayIndex];
589     Объявляет — FChildSubObjectsInfo ChildSubObjectsInfo;
590     Если (NetRefHandleManager->GetChildSubObjects(SubObjectIndex, ChildSubObjectsInfo))
593       Если (ChildSubObjectsInfo.bReplicateChildSubObjectsAfterParent)
595         Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
596         Вызывает GetChildSubObjectsToReplicate(ReplicatingConnectionId, LifetimeConditionals, SubObjectIndex, ChildSubObjectsInfo, OutSubObjectsToReplicate)
598       Иначе
600         Вызывает GetChildSubObjectsToReplicate(ReplicatingConnectionId, LifetimeConditionals, SubObjectIndex, ChildSubObjectsInfo, OutSubObjectsToReplicate)
601         Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
604     Иначе
606       Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
610 Иначе
613   Цикл — for (uint32 ArrayIndex = 0; ArrayIndex < SubObjectsInfo.NumSubObjects; ++ArrayIndex)
615     Объявляет — const FInternalNetRefIndex SubObjectIndex = SubObjectsInfo.ChildSubObjects[ArrayIndex];
616     Объявляет — const ELifetimeCondition LifeTimeCondition = (ELifetimeCondition)SubObjectsInfo.SubObjectLifeTimeConditions[ArrayIndex];
617     Если (LifeTimeCondition == COND_NetGroup)
619       Объявляет — bool bShouldReplicateSubObject = false;
620       Объявляет — const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> GroupIndexes = NetObjectGroups->GetGroupIndexesOfNetObject(SubObjectIndex);
621       Перебор — for (const FNetObjectGroupHandle::FGroupIndexType GroupIndex : GroupIndexes)
623         Объявляет — const FNetObjectGroupHandle NetGroup = NetObjectGroups->GetHandleFromIndex(GroupIndex);
625         Если (NetGroup.IsNetGroupOwnerNetObjectGroup())
627           Записывает в bShouldReplicateSubObject значение LifetimeConditionals.IsConditionEnabled(COND_OwnerOnly)
629         Иначе
629           Если (NetGroup.IsNetGroupReplayNetObjectGroup())
631             Записывает в bShouldReplicateSubObject значение LifetimeConditionals.IsConditionEnabled(COND_ReplayOnly)
633           Иначе
635             Объявляет — ENetFilterStatus ReplicationStatus = ENetFilterStatus::Disallow;
636             Вызывает ensureMsgf(ReplicationFiltering->GetSubObjectFilterStatus(NetGroup, ReplicatingConnectionId, ReplicationStatus), TEXT("FReplicationConditionals::GetChildSubObjectsToReplicat Trying to filter with group %u that is not a SubObjectFilterGroup"), NetGroup.GetGroupIndex())
637             Записывает в bShouldReplicateSubObject значение ReplicationStatus != ENetFilterStatus::Disallow
640         Если (bShouldReplicateSubObject)
642           Объявляет — FChildSubObjectsInfo ChildSubObjectsInfo;
643           Если (NetRefHandleManager->GetChildSubObjects(SubObjectIndex, ChildSubObjectsInfo))
646             Если (ChildSubObjectsInfo.bReplicateChildSubObjectsAfterParent)
648               Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
649               Вызывает GetChildSubObjectsToReplicate(ReplicatingConnectionId, LifetimeConditionals, SubObjectIndex, ChildSubObjectsInfo, OutSubObjectsToReplicate)
651             Иначе
653               Вызывает GetChildSubObjectsToReplicate(ReplicatingConnectionId, LifetimeConditionals, SubObjectIndex, ChildSubObjectsInfo, OutSubObjectsToReplicate)
654               Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
657           Иначе
659             Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
661           Выходит из ближайшего цикла или switch — break;
665       Вызывает UE_CLOGF(!bShouldReplicateSubObject, LogIrisConditionals, VeryVerbose, "%ls Filtered out by COND_NetGroup", *NetRefHandleManager->PrintObjectFromIndex(SubObjectIndex))
667     Иначе
667       Если (LifetimeConditionals.IsConditionEnabled(LifeTimeCondition))
669         Объявляет — FChildSubObjectsInfo ChildSubObjectsInfo;
670         Если (NetRefHandleManager->GetChildSubObjects(SubObjectIndex, ChildSubObjectsInfo))
673           Если (ChildSubObjectsInfo.bReplicateChildSubObjectsAfterParent)
675             Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
676             Вызывает GetChildSubObjectsToReplicate(ReplicatingConnectionId, LifetimeConditionals, SubObjectIndex, ChildSubObjectsInfo, OutSubObjectsToReplicate)
678           Иначе
680             Вызывает GetChildSubObjectsToReplicate(ReplicatingConnectionId, LifetimeConditionals, SubObjectIndex, ChildSubObjectsInfo, OutSubObjectsToReplicate)
681             Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
684         Иначе
686           Вызывает OutSubObjectsToReplicate.Add(SubObjectIndex)
689       Иначе
691         Вызывает UE_LOGF(LogIrisConditionals, VeryVerbose, "%ls Filtered out by %ls", *NetRefHandleManager->PrintObjectFromIndex(SubObjectIndex), *UEnum::GetValueAsString(LifeTimeCondition))
```

<a id="sym-1489038"></a>

## UE::Net::Private::FReplicationConditionals::GetSubObjectsToReplicate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 697 · function

```
void UE::Net::Private::FReplicationConditionals::GetSubObjectsToReplicate(uint32 ReplicationConnectionId,FInternalNetRefIndex RootObjectIndex,FSubObjectsToReplicateArray & OutSubObjectsToReplicate)
```

AST · строки 697–710

```
701 Объявляет — constexpr bool bInitialState = false;
702 Объявляет — const FConditionalsMask LifetimeConditionals = GetLifetimeConditionals(ReplicationConnectionId, RootObjectIndex, bInitialState);
704 Объявляет — FChildSubObjectsInfo SubObjectsInfo;
706 Если (NetRefHandleManager->GetChildSubObjects(RootObjectIndex, SubObjectsInfo))
708   Вызывает GetChildSubObjectsToReplicate(ReplicationConnectionId, LifetimeConditionals, RootObjectIndex, SubObjectsInfo, OutSubObjectsToReplicate)
```

<a id="sym-1489039"></a>

## UE::Net::Private::FReplicationConditionals::ApplyConditionalsToChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 712 · function

```
bool UE::Net::Private::FReplicationConditionals::ApplyConditionalsToChangeMask(uint32 ReplicatingConnectionId,bool bIsInitialState,FInternalNetRefIndex ParentObjectIndex,FInternalNetRefIndex ObjectIndex,uint32 * ChangeMaskData,const uint32 * ConditionalChangeMaskData,const FReplicationProtocol * Protocol)
```

AST · строки 712–864

```
716 Объявляет — bool bMaskWasModified = false;
719 Объявляет — FNetBitArrayView ChangeMask = MakeNetBitArrayView(ChangeMaskData, Protocol->ChangeMaskBitCount);
722 Если (EnumHasAnyFlags(Protocol->ProtocolTraits, EReplicationProtocolTraits::HasLifetimeConditionals))
724   Объявляет — const FConditionalsMask LifetimeConditionals = GetLifetimeConditionals(ReplicatingConnectionId, ParentObjectIndex, bIsInitialState);
726   Объявляет — FConditionalsMask PrevLifeTimeConditions = ConnectionInfos[ReplicatingConnectionId].ObjectConditionals[ObjectIndex];
727   Если (PrevLifeTimeConditions.IsUninitialized())
729     Записывает в PrevLifeTimeConditions значение LifetimeConditionals
731   Записывает в ConnectionInfos[ReplicatingConnectionId].ObjectConditionals[ObjectIndex] значение LifetimeConditionals
734   Если (Protocol->LifetimeConditionalsStateCount == 1U)
736     Объявляет — const FReplicationStateDescriptor* StateDescriptor = Protocol->ReplicationStateDescriptors[Protocol->FirstLifetimeConditionalsStateIndex];
737     Объявляет — const uint32 ChangeMaskBitOffset = Protocol->FirstLifetimeConditionalsChangeMaskOffset;
739     Объявляет — const FReplicationStateMemberChangeMaskDescriptor* ChangeMaskDescriptors = StateDescriptor->MemberChangeMaskDescriptors;
740     Объявляет — const FReplicationStateMemberLifetimeConditionDescriptor* LifetimeConditionDescriptors = StateDescriptor->MemberLifetimeConditionDescriptors;
741     Цикл — for (uint32 MemberIt = 0U, MemberEndIt = StateDescriptor->MemberCount; MemberIt != MemberEndIt; ++MemberIt)
743       Объявляет — const FReplicationStateMemberLifetimeConditionDescriptor& LifetimeConditionDescriptor = LifetimeConditionDescriptors[MemberIt];
744       Объявляет — ELifetimeCondition Condition = static_cast<ELifetimeCondition>(LifetimeConditionDescriptor.Condition);
745       Если (Condition == COND_Dynamic)
747         Объявляет — const FProperty* Property = StateDescriptor->MemberProperties[MemberIt];
748         Если (ensure(Property != nullptr))
750           Записывает в Condition значение GetDynamicCondition(ObjectIndex, Property->RepIndex)
755       Если (LifetimeConditionals.IsConditionEnabled(Condition))
757         Если (!PrevLifeTimeConditions.IsConditionEnabled(Condition))
759           Вызывает UE_LOGF(LogIrisConditionals, Verbose, "Dirtying member %ls %ls:%ls due to condition %ls", *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), ToCStr(StateDescriptor->DebugName), ToCStr(StateDescriptor->MemberDebugDescriptors[MemberIt].DebugName), *UEnum::GetValueAsString(Condition))
761           Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = ChangeMaskDescriptors[MemberIt];
762           Цикл — for (uint32 BitIt = ChangeMaskBitOffset + ChangeMaskDescriptor.BitOffset, BitEndIt = BitIt + ChangeMaskDescriptor.BitCount; BitIt != BitEndIt; ++BitIt)
764             Обновляет bMaskWasModified операцией |= с !ChangeMask.GetBit(BitIt)
765             Вызывает ChangeMask.SetBit(BitIt)
769       Иначе
771         Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = ChangeMaskDescriptors[MemberIt];
772         Если (ChangeMask.IsAnyBitSet(ChangeMaskBitOffset + ChangeMaskDescriptor.BitOffset, ChangeMaskDescriptor.BitCount))
774           Вызывает UE_LOGF(LogIrisConditionals, VeryVerbose, "Filtering out member %ls %ls:%ls due to condition %ls", *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), ToCStr(StateDescriptor->DebugName), ToCStr(StateDescriptor->MemberDebugDescriptors[MemberIt].DebugName), *UEnum::GetValueAsString(Condition))
775           Вызывает ChangeMask.ClearBits(ChangeMaskBitOffset + ChangeMaskDescriptor.BitOffset, ChangeMaskDescriptor.BitCount)
776           Записывает в bMaskWasModified значение true
781   Иначе
783     Объявляет — uint32 CurrentChangeMaskBitOffset = 0U;
784     Объявляет — uint32 LifetimeConditionalsStateIt = 0U;
785     Объявляет — const uint32 LifetimeConditionalsStateEndIt = Protocol->LifetimeConditionalsStateCount;
786     Перебор — for (const FReplicationStateDescriptor* StateDescriptor : MakeArrayView(Protocol->ReplicationStateDescriptors, Protocol->ReplicationStateCount))
788       Если (EnumHasAnyFlags(StateDescriptor->Traits, EReplicationStateTraits::HasLifetimeConditionals))
790         Объявляет — const FReplicationStateMemberChangeMaskDescriptor* ChangeMaskDescriptors = StateDescriptor->MemberChangeMaskDescriptors;
791         Объявляет — const FReplicationStateMemberLifetimeConditionDescriptor* LifetimeConditionDescriptors = StateDescriptor->MemberLifetimeConditionDescriptors;
792         Цикл — for (uint32 MemberIt = 0U, MemberEndIt = StateDescriptor->MemberCount; MemberIt != MemberEndIt; ++MemberIt)
794           Объявляет — const FReplicationStateMemberLifetimeConditionDescriptor& LifetimeConditionDescriptor = LifetimeConditionDescriptors[MemberIt];
795           Объявляет — ELifetimeCondition Condition = static_cast<ELifetimeCondition>(LifetimeConditionDescriptor.Condition);
796           Если (Condition == COND_Dynamic)
798             Объявляет — const FProperty* Property = StateDescriptor->MemberProperties[MemberIt];
799             Если (ensure(Property != nullptr))
801               Записывает в Condition значение GetDynamicCondition(ObjectIndex, Property->RepIndex)
806           Если (LifetimeConditionals.IsConditionEnabled(Condition))
808             Если (!PrevLifeTimeConditions.IsConditionEnabled(Condition))
810               Вызывает UE_LOGF(LogIrisConditionals, Verbose, "Dirtying member %ls %ls:%ls due to condition %ls", *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), ToCStr(StateDescriptor->DebugName), ToCStr(StateDescriptor->MemberDebugDescriptors[MemberIt].DebugName), *UEnum::GetValueAsString(Condition))
811               Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = ChangeMaskDescriptors[MemberIt];
812               Цикл — for (uint32 BitIt = CurrentChangeMaskBitOffset + ChangeMaskDescriptor.BitOffset, BitEndIt = BitIt + ChangeMaskDescriptor.BitCount; BitIt != BitEndIt; ++BitIt)
814                 Обновляет bMaskWasModified операцией |= с !ChangeMask.GetBit(BitIt)
815                 Вызывает ChangeMask.SetBit(BitIt)
819           Иначе
821             Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = ChangeMaskDescriptors[MemberIt];
822             Если (ChangeMask.IsAnyBitSet(CurrentChangeMaskBitOffset + ChangeMaskDescriptor.BitOffset, ChangeMaskDescriptor.BitCount))
824               Вызывает UE_LOGF(LogIrisConditionals, VeryVerbose, "Filtering out member %ls %ls:%ls due to condition %ls", *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), ToCStr(StateDescriptor->DebugName), ToCStr(StateDescriptor->MemberDebugDescriptors[MemberIt].DebugName), *UEnum::GetValueAsString(Condition))
826               Вызывает ChangeMask.ClearBits(CurrentChangeMaskBitOffset + ChangeMaskDescriptor.BitOffset, ChangeMaskDescriptor.BitCount)
827               Записывает в bMaskWasModified значение true
833         Операция — ++LifetimeConditionalsStateIt
834         Если (LifetimeConditionalsStateIt == LifetimeConditionalsStateEndIt)
836           Выходит из ближайшего цикла или switch — break;
840       Обновляет CurrentChangeMaskBitOffset операцией += с StateDescriptor->ChangeMaskBitCount
846 Если (ConditionalChangeMaskData != nullptr)
848   Объявляет — const uint32 WordCount = ChangeMask.GetNumWords();
849   Объявляет — uint32 ChangedBits = 0;
850   Цикл — for (uint32 WordIt = 0; WordIt != WordCount; ++WordIt)
852     Объявляет — const uint32 OldMask = ChangeMaskData[WordIt];
853     Объявляет — const uint32 ConditionalMask = ConditionalChangeMaskData[WordIt];
854     Объявляет — const uint32 NewMask = OldMask & ConditionalMask;
855     Записывает в ChangeMaskData[WordIt] значение NewMask
857     Обновляет ChangedBits операцией |= с OldMask & ~ConditionalMask
860   Записывает в bMaskWasModified значение bMaskWasModified | (ChangedBits != 0U)
863 Возвращает bMaskWasModified
```

<a id="sym-1489040"></a>

## UE::Net::Private::FReplicationConditionals::UpdateAndResetObjectsWithDirtyConditionals

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 866 · function

```
void UE::Net::Private::FReplicationConditionals::UpdateAndResetObjectsWithDirtyConditionals()
```

AST · строки 866–893

```
868 Вызывает IRIS_PROFILER_SCOPE(FReplicationConditionals_UpdateAndResetObjectsWithDirtyConditionals)
870 Объявляет — const FNetBitArray& ValidConnections = ReplicationConnections->GetValidConnections();
873 Объявляет — const uint32 MaxBatchObjectCount = 128U;
874 Объявляет — FInternalNetRefIndex ObjectIndices[MaxBatchObjectCount];
876 Объявляет — const uint32 BitCount = ~0U;
877 Цикл — for (uint32 ObjectCount, StartIndex = 0; (ObjectCount = ObjectsWithDirtyLifetimeConditionals.GetSetBitIndices(StartIndex, BitCount, ObjectIndices, MaxBatchObjectCount)) > 0; )
879   Перебор — for (uint32 ConnectionId : ValidConnections)
881     Объявляет — UE::Net::Private::FReplicationConnection* Connection = ReplicationConnections->GetConnection(ConnectionId);
882     Вызывает Connection->ReplicationWriter->UpdateDirtyGlobalLifetimeConditionals(MakeArrayView(ObjectIndices, ObjectCount))
885   Записывает в StartIndex значение ObjectIndices[ObjectCount - 1] + 1U
886   Если ((StartIndex == ObjectsWithDirtyLifetimeConditionals.GetNumBits()) | (ObjectCount < MaxBatchObjectCount))
888     Выходит из ближайшего цикла или switch — break;
892 Вызывает ObjectsWithDirtyLifetimeConditionals.ClearAllBits()
```

<a id="sym-1489041"></a>

## UE::Net::Private::FReplicationConditionals::GetLifetimeConditionals

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 895 · function

```
FReplicationConditionals::FConditionalsMask UE::Net::Private::FReplicationConditionals::GetLifetimeConditionals(uint32 ReplicatingConnectionId,FInternalNetRefIndex ParentObjectIndex,bool bIsInitialState) const
```

AST · строки 895–935

```
897 Объявляет — FConditionalsMask ConditionalsMask{0};
899 Объявляет — const uint32 ObjectOwnerConnectionId = ReplicationFiltering->GetOwningConnection(ParentObjectIndex);
900 Объявляет — const bool bIsReplicatingToOwner = (ReplicatingConnectionId == ObjectOwnerConnectionId);
902 Объявляет — const FReplicationConditionals::FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ParentObjectIndex);
903 Объявляет — bool bRoleSimulated = ReplicatingConnectionId != ObjectInfo->AutonomousConnectionId;
904 Объявляет — const bool bRoleAutonomous = ReplicatingConnectionId == ObjectInfo->AutonomousConnectionId;
905 Объявляет — const bool bRepPhysics = ObjectInfo->bRepPhysics;
906 Объявляет — const bool bIsReplay = EnumHasAnyFlags(ConnectionInfos[ReplicatingConnectionId].NetConnectionTraits, ENetConnectionTraits::ReplayPlayback | ENetConnectionTraits::ReplayRecording);
907 Если (ConnectionInfos.IsValidIndex(ObjectOwnerConnectionId))
909   Объявляет — const FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ObjectOwnerConnectionId];
910   Если (bRoleAutonomous && ConnectionInfo.bAutonomousAsSimulated)
912     Записывает в bRoleSimulated значение true
916 Вызывает ConditionalsMask.SetConditionEnabled(COND_None, true)
917 Вызывает ConditionalsMask.SetConditionEnabled(COND_InitialOnly, bIsInitialState)
918 Вызывает ConditionalsMask.SetConditionEnabled(COND_OwnerOnly, bIsReplicatingToOwner)
919 Вызывает ConditionalsMask.SetConditionEnabled(COND_SkipOwner, !bIsReplicatingToOwner)
920 Вызывает ConditionalsMask.SetConditionEnabled(COND_SimulatedOnly, bRoleSimulated)
921 Вызывает ConditionalsMask.SetConditionEnabled(COND_AutonomousOnly, bRoleAutonomous)
922 Вызывает ConditionalsMask.SetConditionEnabled(COND_SimulatedOrPhysics, bRoleSimulated | bRepPhysics)
923 Вызывает ConditionalsMask.SetConditionEnabled(COND_InitialOrOwner, bIsReplicatingToOwner | bIsInitialState)
924 Вызывает ConditionalsMask.SetConditionEnabled(COND_Custom, true)
925 Вызывает ConditionalsMask.SetConditionEnabled(COND_ReplayOrOwner, bIsReplicatingToOwner | bIsReplay)
926 Вызывает ConditionalsMask.SetConditionEnabled(COND_ReplayOnly, bIsReplay)
927 Вызывает ConditionalsMask.SetConditionEnabled(COND_SimulatedOnlyNoReplay, bRoleSimulated & !bIsReplay)
928 Вызывает ConditionalsMask.SetConditionEnabled(COND_SimulatedOrPhysicsNoReplay, (bRoleSimulated | bRepPhysics) & !bIsReplay)
929 Вызывает ConditionalsMask.SetConditionEnabled(COND_SkipReplay, !bIsReplay)
930 Вызывает ConditionalsMask.SetConditionEnabled(COND_Dynamic, true)
934 Возвращает ConditionalsMask
```

<a id="sym-1489042"></a>

## UE::Net::Private::FReplicationConditionals::ClearPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 937 · function

```
void UE::Net::Private::FReplicationConditionals::ClearPerObjectInfo(FInternalNetRefIndex ObjectIndex)
```

AST · строки 937–944

```
939 Объявляет — FPerObjectInfo& PerObjectInfo = PerObjectInfos.GetData()[ObjectIndex];
940 Записывает в PerObjectInfo значение {}
943 Вызывает DynamicConditions.Remove(ObjectIndex)
```

<a id="sym-1489043"></a>

## UE::Net::Private::FReplicationConditionals::ClearConnectionInfosForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 946 · function

```
void UE::Net::Private::FReplicationConditionals::ClearConnectionInfosForObject(const FNetBitArray & ValidConnections,FInternalNetRefIndex ObjectIndex)
```

AST · строки 946–955

```
948 Вызывает IRIS_PROFILER_SCOPE(FReplicationConditionals_ClearConnectionInfosForObject)
950 Перебор — for (uint32 ConnectionId : ValidConnections)
952   Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
953   Записывает в ConnectionInfo.ObjectConditionals[ObjectIndex] значение FConditionalsMask{}
```

<a id="sym-1489044"></a>

## UE::Net::Private::FReplicationConditionals::GetDynamicCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 957 · function

```
ELifetimeCondition UE::Net::Private::FReplicationConditionals::GetDynamicCondition(FInternalNetRefIndex ObjectIndex,uint16 RepIndex) const
```

AST · строки 957–972

```
959 Объявляет — const FObjectDynamicConditions* ObjectConditions = DynamicConditions.Find(ObjectIndex);
960 Если (ObjectConditions == nullptr)
962   Возвращает COND_Dynamic
965 Объявляет — const int16* Condition = ObjectConditions->DynamicConditions.Find(RepIndex);
966 Если (Condition == nullptr)
968   Возвращает COND_Dynamic
971 Возвращает static_cast<const ELifetimeCondition>(*Condition)
```

<a id="sym-1489045"></a>

## UE::Net::Private::FReplicationConditionals::SetDynamicCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 974 · function

```
void UE::Net::Private::FReplicationConditionals::SetDynamicCondition(FInternalNetRefIndex ObjectIndex,uint16 RepIndex,ELifetimeCondition Condition)
```

AST · строки 974–978

```
976 Объявляет — FObjectDynamicConditions& ObjectConditions = DynamicConditions.FindOrAdd(ObjectIndex);
977 Вызывает ObjectConditions.DynamicConditions.Emplace(RepIndex, static_cast<int16>(Condition))
```

<a id="sym-1489046"></a>

## UE::Net::Private::FReplicationConditionals::DynamicConditionChangeRequiresBaselineInvalidation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 980 · function

```
bool UE::Net::Private::FReplicationConditionals::DynamicConditionChangeRequiresBaselineInvalidation(ELifetimeCondition OldCondition,ELifetimeCondition NewCondition) const
```

AST · строки 980–989

```
983 Объявляет — const bool OldConditionMayHaveBeenDisabled = !(OldCondition == COND_None || OldCondition == COND_Dynamic);
986 Объявляет — const bool NewConditionMayBeEnabled = (NewCondition != COND_Never);
988 Возвращает OldConditionMayHaveBeenDisabled && NewConditionMayBeEnabled
```

<a id="sym-1489047"></a>

## UE::Net::Private::FReplicationConditionals::MarkRemoteRoleDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 991 · function

```
void UE::Net::Private::FReplicationConditionals::MarkRemoteRoleDirty(FInternalNetRefIndex ObjectIndex)
```

AST · строки 991–1013

```
993 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
994 Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
996 Если (NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex) == nullptr)
998   Завершает вызов без значения
1001 Если (!ReplicatedObjectData.NetHandle.IsValid())
1003   Завершает вызов без значения
1006 Объявляет — const uint16 RepIndex = GetRemoteRoleRepIndex(Protocol);
1007 Если (RepIndex == InvalidRepIndex)
1009   Завершает вызов без значения
1012 Вызывает MarkPropertyDirty(ObjectIndex, RepIndex)
```

<a id="sym-1489048"></a>

## UE::Net::Private::FReplicationConditionals::GetRemoteRoleRepIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 1015 · function

```
uint16 UE::Net::Private::FReplicationConditionals::GetRemoteRoleRepIndex(const FReplicationProtocol * Protocol)
```

AST · строки 1015–1045

```
1017 Если (CachedRemoteRoleRepIndex != InvalidRepIndex)
1019   Возвращает CachedRemoteRoleRepIndex
1022 Объявляет — const FNetSerializer* NetRoleNetSerializer = &UE_NET_GET_SERIALIZER(FNetRoleNetSerializer);
1025 Перебор — for (const FReplicationStateDescriptor* StateDescriptor : MakeArrayView(Protocol->ReplicationStateDescriptors, static_cast<int32>(Protocol->ReplicationStateCount)))
1027   Перебор — for (const FReplicationStateMemberSerializerDescriptor& SerializerDescriptor : MakeArrayView(StateDescriptor->MemberSerializerDescriptors, StateDescriptor->MemberCount))
1029     Если (SerializerDescriptor.Serializer != NetRoleNetSerializer)
1031       Переходит к следующей итерации — continue;
1034     Объявляет — const SIZE_T MemberIndex = &SerializerDescriptor - StateDescriptor->MemberSerializerDescriptors;
1035     Объявляет — const FProperty* Property = StateDescriptor->MemberProperties[MemberIndex];
1036     Если (Property && Property->GetFName() == NAME_RemoteRole)
1038       Записывает в CachedRemoteRoleRepIndex значение Property->RepIndex
1039       Возвращает Property->RepIndex
1044 Возвращает InvalidRepIndex
```

<a id="sym-1489049"></a>

## UE::Net::Private::FReplicationConditionals::MarkPropertyDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 1047 · function

```
void UE::Net::Private::FReplicationConditionals::MarkPropertyDirty(FInternalNetRefIndex ObjectIndex,uint16 RepIndex)
```

AST · строки 1047–1110

```
1049 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
1051 Объявляет — const FNetHandle OwnerHandle = ReplicatedObjectData.NetHandle;
1052 Если (!OwnerHandle.IsValid())
1054   Завершает вызов без значения
1057 Если (NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex) == nullptr)
1059   Завершает вызов без значения
1062 Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
1063 Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ReplicatedObjectData.InstanceProtocol;
1065 Объявляет — constexpr uint32 MaxFragmentOwnerCount = 1U;
1066 Объявляет — UObject* FragmentOwners[MaxFragmentOwnerCount] = {};
1067 Объявляет — FReplicationStateOwnerCollector FragmentOwnerCollector(FragmentOwners, MaxFragmentOwnerCount);
1069 Перебор — for (const FReplicationStateDescriptor*& StateDescriptor : MakeArrayView(Protocol->ReplicationStateDescriptors, static_cast<int32>(Protocol->ReplicationStateCount)))
1071   Объявляет — const SIZE_T StateIndex = &StateDescriptor - Protocol->ReplicationStateDescriptors;
1075   Объявляет — const FReplicationFragment* ReplicationFragment = InstanceProtocol->Fragments[StateIndex];
1077   Вызывает FragmentOwnerCollector.Reset()
1078   Вызывает ReplicationFragment->CollectOwner(&FragmentOwnerCollector)
1079   Если (FragmentOwnerCollector.GetOwnerCount() == 0U || FNetHandleManager::GetNetHandle(FragmentOwnerCollector.GetOwners()[0]) != OwnerHandle)
1082     Переходит к следующей итерации — continue;
1087   Если (RepIndex >= StateDescriptor->RepIndexCount)
1089     Переходит к следующей итерации — continue;
1093   Объявляет — const FReplicationStateMemberRepIndexToMemberIndexDescriptor& RepIndexToMemberIndexDescriptor = StateDescriptor->MemberRepIndexToMemberIndexDescriptors[RepIndex];
1094   Если (RepIndexToMemberIndexDescriptor.MemberIndex == FReplicationStateMemberRepIndexToMemberIndexDescriptor::InvalidEntry)
1096     Переходит к следующей итерации — continue;
1100   Объявляет — const FReplicationInstanceProtocol::FFragmentData& Fragment = InstanceProtocol->FragmentData[StateIndex];
1101   Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskDescriptor = StateDescriptor->MemberChangeMaskDescriptors[RepIndexToMemberIndexDescriptor.MemberIndex];
1102   Объявляет — FNetBitArrayView MemberChangeMask = GetMemberChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
1103   Объявляет — FReplicationStateHeader& Header = GetReplicationStateHeader(Fragment.ExternalSrcBuffer, StateDescriptor);
1104   Вызывает MarkDirty(Header, MemberChangeMask, ChangeMaskDescriptor)
1106   Завершает вызов без значения
1109 Вызывает UE_LOGF(LogIris, Warning, "Trying to mark non-existing property with RepIndex %u in protocol %ls as dirty", RepIndex, ToCStr(Protocol->DebugName))
```

<a id="sym-1489050"></a>

## UE::Net::Private::FReplicationConditionals::InvalidateBaselinesForObjectHierarchy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.cpp, строка 1112 · function

```
void UE::Net::Private::FReplicationConditionals::InvalidateBaselinesForObjectHierarchy(uint32 ObjectIndex,const TConstArrayView<uint32> & ConnectionsToInvalidate)
```

AST · строки 1112–1138

```
1116 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
1117 Если (EnumHasAnyFlags(ObjectData.Protocol->ProtocolTraits, EReplicationProtocolTraits::HasLifetimeConditionals))
1119   Перебор — for (const uint32 ConnId : ConnectionsToInvalidate)
1121     Вызывает BaselineInvalidationTracker->InvalidateBaselines(ObjectIndex, ConnId)
1127 Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1129   Объявляет — const FNetRefHandleManager::FReplicatedObjectData& SubObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(SubObjectIndex);
1130   Если (EnumHasAnyFlags(SubObjectData.Protocol->ProtocolTraits, EReplicationProtocolTraits::HasLifetimeConditionals))
1132     Перебор — for (const uint32 ConnId : ConnectionsToInvalidate)
1134       Вызывает BaselineInvalidationTracker->InvalidateBaselines(SubObjectIndex, ConnId)
```

<a id="sym-1489051"></a>

## UE::Net::Private::FReplicationConditionals::FReplicationConditionals

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 58 · prototype

```
UE::Net::Private::FReplicationConditionals::FReplicationConditionals()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489022)

<a id="sym-1489052"></a>

## UE::Net::Private::FReplicationConditionals::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 60 · prototype

```
void UE::Net::Private::FReplicationConditionals::Init(FReplicationConditionalsInitParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489023)

<a id="sym-1489053"></a>

## UE::Net::Private::FReplicationConditionals::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 63 · prototype

```
void UE::Net::Private::FReplicationConditionals::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489024)

Комментарий исходника

```
Called when the maximum InternalNetRefIndex increased and we need to realloc our lists
```

<a id="sym-1489054"></a>

## UE::Net::Private::FReplicationConditionals::OnInternalNetRefIndicesFreed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 66 · prototype

```
void UE::Net::Private::FReplicationConditionals::OnInternalNetRefIndicesFreed(const TConstArrayView<FInternalNetRefIndex> & FreedIndices)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489025)

Комментарий исходника

```
Called when when one or more NetRefInternalIndices have been freed and can be re-assigned to new objects.
```

<a id="sym-1489055"></a>

## UE::Net::Private::FReplicationConditionals::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 68 · prototype

```
void UE::Net::Private::FReplicationConditionals::AddConnection(uint32 ConnectionId,ENetConnectionTraits NetConnectionTraits)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489029)

<a id="sym-1489056"></a>

## UE::Net::Private::FReplicationConditionals::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 69 · prototype

```
void UE::Net::Private::FReplicationConditionals::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489030)

<a id="sym-1489057"></a>

## UE::Net::Private::FReplicationConditionals::SetAutonomousAsSimulated

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 80 · prototype

```
void UE::Net::Private::FReplicationConditionals::SetAutonomousAsSimulated(uint32 ConnectionId,bool bEnabled)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489031)

Комментарий исходника

```
When considering replication conditions that require an owning object's role to be ROLE_SimulatedProxy, and the
owning object's role is ROLE_AutonomousProxy, treat its role as ROLE_SimulatedProxy if this option is set to true.

Example:
If an object has the role ROLE_AutonomousProxy but it has a property with the condition COND_SimulatedOnly, the
property would still be replicated to clients. Other properties that would have COND_AutonomousOnly will still
be replicated.
```

<a id="sym-1489058"></a>

## UE::Net::Private::FReplicationConditionals::SetConditionConnectionFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 82 · prototype

```
bool UE::Net::Private::FReplicationConditionals::SetConditionConnectionFilter(FInternalNetRefIndex ObjectIndex,EReplicationCondition Condition,uint32 ConnectionId,bool bEnable)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489027)

<a id="sym-1489059"></a>

## UE::Net::Private::FReplicationConditionals::SetCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 83 · prototype

```
bool UE::Net::Private::FReplicationConditionals::SetCondition(FInternalNetRefIndex ObjectIndex,EReplicationCondition Condition,bool bEnable)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489032)

<a id="sym-1489060"></a>

## UE::Net::Private::FReplicationConditionals::SetOwningConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 84 · prototype

```
void UE::Net::Private::FReplicationConditionals::SetOwningConnection(FInternalNetRefIndex ObjectIndex,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489028)

<a id="sym-1489061"></a>

## UE::Net::Private::FReplicationConditionals::InitPropertyCustomConditions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 87 · prototype

```
void UE::Net::Private::FReplicationConditionals::InitPropertyCustomConditions(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489033)

Комментарий исходника

```
For property custom conditions only
```

<a id="sym-1489062"></a>

## UE::Net::Private::FReplicationConditionals::SetPropertyCustomCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 88 · prototype

```
bool UE::Net::Private::FReplicationConditionals::SetPropertyCustomCondition(FInternalNetRefIndex ObjectIndex,const void * Owner,uint16 RepIndex,bool bIsActive)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489034)

<a id="sym-1489063"></a>

## UE::Net::Private::FReplicationConditionals::SetPropertyDynamicCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 89 · prototype

```
bool UE::Net::Private::FReplicationConditionals::SetPropertyDynamicCondition(FInternalNetRefIndex ObjectIndex,const void * Owner,uint16 RepIndex,ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489035)

<a id="sym-1489064"></a>

## UE::Net::Private::FReplicationConditionals::MarkLifeTimeConditionalsDirtyForObjectsInGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 91 · prototype

```
void UE::Net::Private::FReplicationConditionals::MarkLifeTimeConditionalsDirtyForObjectsInGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489026)

<a id="sym-1489065"></a>

## UE::Net::Private::FReplicationConditionals::MarkPropertyDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 94 · prototype

```
void UE::Net::Private::FReplicationConditionals::MarkPropertyDirty(FInternalNetRefIndex ObjectIndex,uint16 RepIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489049)

Комментарий исходника

```
Unconditionally marks a property as dirty, causing it to replicate with the object at the earliest convenience.
```

<a id="sym-1489066"></a>

## UE::Net::Private::FReplicationConditionals::Update

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 96 · prototype

```
void UE::Net::Private::FReplicationConditionals::Update()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489036)

<a id="sym-1489067"></a>

## UE::Net::Private::FReplicationConditionals::FConditionalsMask::IsUninitialized

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 100 · function

```
bool UE::Net::Private::FReplicationConditionals::FConditionalsMask::IsUninitialized() const
```

Результат определяет оператор == для левого операнда ConditionalsMask и правого операнда 0.

AST · строки 100–100

```
100 Возвращает ConditionalsMask == 0
```

<a id="sym-1489068"></a>

## UE::Net::Private::FReplicationConditionals::FConditionalsMask::IsConditionEnabled

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 101 · function

```
bool UE::Net::Private::FReplicationConditionals::FConditionalsMask::IsConditionEnabled(int Condition) const
```

AST · строки 101–101

```
101 Вызывает checkSlow(Condition < 16)
101 Возвращает ConditionalsMask & (uint16(1) << unsigned(Condition))
```

<a id="sym-1489069"></a>

## UE::Net::Private::FReplicationConditionals::FConditionalsMask::SetConditionEnabled

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 102 · function

```
bool UE::Net::Private::FReplicationConditionals::FConditionalsMask::SetConditionEnabled(int Condition,bool bEnabled)
```

AST · строки 102–102

```
102 Вызывает checkSlow(Condition < 16)
102 Возвращает ConditionalsMask |= (uint16(bEnabled ? 1 : 0) << unsigned(Condition))
```

<a id="sym-1489070"></a>

## UE::Net::Private::FReplicationConditionals::ApplyConditionalsToChangeMask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 108 · prototype

```
bool UE::Net::Private::FReplicationConditionals::ApplyConditionalsToChangeMask(uint32 ReplicatingConnectionId,bool bIsInitialState,FInternalNetRefIndex ParentObjectIndex,FInternalNetRefIndex ObjectIndex,uint32 * ChangeMaskData,const uint32 * ConditionalChangeMaskData,const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489039)

<a id="sym-1489071"></a>

## UE::Net::Private::FReplicationConditionals::GetSubObjectsToReplicate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 111 · prototype

```
void UE::Net::Private::FReplicationConditionals::GetSubObjectsToReplicate(uint32 ReplicationConnectionId,FInternalNetRefIndex ParentObjectIndex,FSubObjectsToReplicateArray & OutSubObjectsToReplicate)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489038)

<a id="sym-1489072"></a>

## UE::Net::Private::FReplicationConditionals::UpdateAndResetObjectsWithDirtyConditionals

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 141 · prototype

```
void UE::Net::Private::FReplicationConditionals::UpdateAndResetObjectsWithDirtyConditionals()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489040)

<a id="sym-1489073"></a>

## UE::Net::Private::FReplicationConditionals::GetLifetimeConditionals

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 143 · prototype

```
FConditionalsMask UE::Net::Private::FReplicationConditionals::GetLifetimeConditionals(uint32 ReplicatingConnectionId,FInternalNetRefIndex ParentObjectIndex,bool bInitialState) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489041)

<a id="sym-1489074"></a>

## UE::Net::Private::FReplicationConditionals::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 145 · prototype

```
FPerObjectInfo * UE::Net::Private::FReplicationConditionals::GetPerObjectInfo(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489085)

<a id="sym-1489075"></a>

## UE::Net::Private::FReplicationConditionals::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 146 · prototype

```
const FPerObjectInfo * UE::Net::Private::FReplicationConditionals::GetPerObjectInfo(FInternalNetRefIndex ObjectIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1489076"></a>

## UE::Net::Private::FReplicationConditionals::ClearPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 147 · prototype

```
void UE::Net::Private::FReplicationConditionals::ClearPerObjectInfo(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489042)

<a id="sym-1489077"></a>

## UE::Net::Private::FReplicationConditionals::ClearConnectionInfosForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 148 · prototype

```
void UE::Net::Private::FReplicationConditionals::ClearConnectionInfosForObject(const FNetBitArray & ValidConnections,FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489043)

<a id="sym-1489078"></a>

## UE::Net::Private::FReplicationConditionals::GetChildSubObjectsToReplicate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 150 · prototype

```
void UE::Net::Private::FReplicationConditionals::GetChildSubObjectsToReplicate(uint32 ReplicatingConnectionId,const FConditionalsMask & LifetimeConditionals,const FInternalNetRefIndex ParentObjectIndex,const FChildSubObjectsInfo & SubObjectsInfo,FSubObjectsToReplicateArray & OutSubObjectsToReplicate) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489037)

<a id="sym-1489079"></a>

## UE::Net::Private::FReplicationConditionals::GetDynamicCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 152 · prototype

```
ELifetimeCondition UE::Net::Private::FReplicationConditionals::GetDynamicCondition(FInternalNetRefIndex ObjectIndex,uint16 RepIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489044)

<a id="sym-1489080"></a>

## UE::Net::Private::FReplicationConditionals::SetDynamicCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 153 · prototype

```
void UE::Net::Private::FReplicationConditionals::SetDynamicCondition(FInternalNetRefIndex ObjectIndex,uint16 RepIndex,ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489045)

<a id="sym-1489081"></a>

## UE::Net::Private::FReplicationConditionals::DynamicConditionChangeRequiresBaselineInvalidation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 154 · prototype

```
bool UE::Net::Private::FReplicationConditionals::DynamicConditionChangeRequiresBaselineInvalidation(ELifetimeCondition OldCondition,ELifetimeCondition NewCondition) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489046)

<a id="sym-1489082"></a>

## UE::Net::Private::FReplicationConditionals::MarkRemoteRoleDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 156 · prototype

```
void UE::Net::Private::FReplicationConditionals::MarkRemoteRoleDirty(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489047)

<a id="sym-1489083"></a>

## UE::Net::Private::FReplicationConditionals::GetRemoteRoleRepIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 157 · prototype

```
uint16 UE::Net::Private::FReplicationConditionals::GetRemoteRoleRepIndex(const FReplicationProtocol * Protocol)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489048)

<a id="sym-1489084"></a>

## UE::Net::Private::FReplicationConditionals::InvalidateBaselinesForObjectHierarchy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 160 · prototype

```
void UE::Net::Private::FReplicationConditionals::InvalidateBaselinesForObjectHierarchy(uint32 ObjectIndex,const TConstArrayView<uint32> & ConnectionsToInvalidate)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489050)

Комментарий исходника

```
Invalidates baselines for root object and subobjects with lifetime conditionals.
```

<a id="sym-1489085"></a>

## UE::Net::Private::FReplicationConditionals::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 181 · function

```
FReplicationConditionals::FPerObjectInfo * UE::Net::Private::FReplicationConditionals::GetPerObjectInfo(FInternalNetRefIndex ObjectIndex)
```

AST · строки 181–184

```
183 Возвращает PerObjectInfos.GetData() + ObjectIndex
```

<a id="sym-1489086"></a>

## UE::Net::Private::FReplicationConditionals::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Conditionals/ReplicationConditionals.h, строка 186 · function

```
const FReplicationConditionals::FPerObjectInfo * UE::Net::Private::FReplicationConditionals::GetPerObjectInfo(FInternalNetRefIndex ObjectIndex) const
```

AST · строки 186–189

```
188 Возвращает PerObjectInfos.GetData() + ObjectIndex
```

<a id="sym-1489087"></a>

## UE::Net::Private::FDeltaCompressionBaseline::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaseline.h, строка 13 · function

```
bool UE::Net::Private::FDeltaCompressionBaseline::IsValid() const
```

Результат определяет оператор != для левого операнда StateBuffer и правого операнда nullptr.

AST · строки 13–13

```
13 Возвращает StateBuffer != nullptr
```

<a id="sym-1489088"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::FDeltaCompressionBaselineInvalidationTracker

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.cpp, строка 10 · function

```
UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::FDeltaCompressionBaselineInvalidationTracker()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1489089"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::~FDeltaCompressionBaselineInvalidationTracker

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.cpp, строка 14 · function

```
UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::~FDeltaCompressionBaselineInvalidationTracker()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1489090"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.cpp, строка 18 · function

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::Init(FDeltaCompressionBaselineInvalidationTrackerInitParams & InitParams)
```

AST · строки 18–22

```
20 Записывает в BaselineManager значение InitParams.BaselineManager
21 Вызывает InvalidatedObjects.Init(InitParams.MaxInternalNetRefIndex)
```

<a id="sym-1489091"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.cpp, строка 24 · function

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

Передаёт управление InvalidatedObjects.SetNumBits с аргументами NewMaxInternalIndex. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает InvalidatedObjects.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-1489092"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::InvalidateBaselines

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.cpp, строка 29 · function

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::InvalidateBaselines(FInternalNetRefIndex ObjectIndex,uint32 ConnId)
```

AST · строки 29–52

```
31 Если (InvalidatedObjects.GetBit(ObjectIndex))
33   Завершает вызов без значения
36 Если (BaselineManager->GetDeltaCompressionStatus(ObjectIndex) != ENetObjectDeltaCompressionStatus::Allow)
38   Завершает вызов без значения
41 Если (ConnId == InvalidateBaselineForAllConnections)
43   Вызывает InvalidatedObjects.SetBit(ObjectIndex)
46 Если (InvalidationInfos.GetSlack() == 0)
48   Вызывает InvalidationInfos.Reserve(InvalidationInfos.Num() + InvalidationInfoGrowCount)
51 Вызывает InvalidationInfos.Emplace(FInvalidationInfo{ConnId, ObjectIndex})
```

<a id="sym-1489093"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::PreSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.cpp, строка 54 · function

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::PreSendUpdate()
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-1489094"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::PostSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.cpp, строка 59 · function

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::PostSendUpdate()
```

AST · строки 59–66

```
61 Если (InvalidationInfos.Num() > 0)
63   Вызывает InvalidationInfos.Empty()
64   Вызывает InvalidatedObjects.ClearAllBits()
```

<a id="sym-1489095"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::FDeltaCompressionBaselineInvalidationTracker

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 46 · prototype

```
UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::FDeltaCompressionBaselineInvalidationTracker()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489088)

<a id="sym-1489096"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::~FDeltaCompressionBaselineInvalidationTracker

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 47 · prototype

```
UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::~FDeltaCompressionBaselineInvalidationTracker()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489089)

<a id="sym-1489097"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 49 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::Init(FDeltaCompressionBaselineInvalidationTrackerInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489090)

<a id="sym-1489098"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::InvalidateBaselines

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 52 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::InvalidateBaselines(FInternalNetRefIndex ObjectIndex,uint32 ConnId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489092)

Комментарий исходника

```
It is up to calling code to also do this for eventual subobjects.
```

<a id="sym-1489099"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::GetBaselineInvalidationInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 55 · prototype

```
TArrayView<const FInvalidationInfo> UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::GetBaselineInvalidationInfos() const
```

Комментарий исходника

```
Returns an array of objects with enabled conditions such that DC baselines need to be invalidated.
```

<a id="sym-1489100"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::PreSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 57 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::PreSendUpdate()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489093)

<a id="sym-1489101"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::PostSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 58 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::PostSendUpdate()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489094)

<a id="sym-1489102"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 61 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489091)

Комментарий исходника

```
Called when the maximum InternalNetRefIndex increased and we need to realloc our lists
```

<a id="sym-1489103"></a>

## UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::GetBaselineInvalidationInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineInvalidationTracker.h, строка 75 · function

```
TArrayView<const FDeltaCompressionBaselineInvalidationTracker::FInvalidationInfo> UE::Net::Private::FDeltaCompressionBaselineInvalidationTracker::GetBaselineInvalidationInfos() const
```

Возвращает результат MakeArrayView с аргументами InvalidationInfos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает MakeArrayView(InvalidationInfos)
```

<a id="sym-1489104"></a>

## UE::Net::Private::IsDeltaCompressionEnabled

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 44 · function

```
bool UE::Net::Private::IsDeltaCompressionEnabled()
```

AST · строки 44–47

```
46 Возвращает bIsDeltaCompressionEnabled
```

<a id="sym-1489105"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FDeltaCompressionBaselineManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 54 · function

```
UE::Net::Private::FDeltaCompressionBaselineManager::FDeltaCompressionBaselineManager()
```

AST · строки 54–58

```
57 Операция — static_assert(InvalidObjectInfoIndex == 0, "InvalidObjectInfoIndex needs to be zero in order for current code to function properly.");
```

<a id="sym-1489106"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::~FDeltaCompressionBaselineManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 60 · function

```
UE::Net::Private::FDeltaCompressionBaselineManager::~FDeltaCompressionBaselineManager()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1489107"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 64 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::Init(FDeltaCompressionBaselineManagerInitParams & InitParams)
```

AST · строки 64–97

```
66 Записывает в Connections значение InitParams.Connections
67 Записывает в NetRefHandleManager значение InitParams.NetRefHandleManager
68 Записывает в BaselineInvalidationTracker значение InitParams.BaselineInvalidationTracker
69 Записывает в ReplicationSystem значение InitParams.ReplicationSystem
70 Записывает в MaxConnectionCount значение InitParams.Connections->GetMaxConnectionCount()
71 Записывает в MaxDeltaCompressedObjectCount значение FPlatformMath::Min(InitParams.MaxNetObjectCount, InitParams.MaxDeltaCompressedObjectCount)
73 Вызывает DeltaCompressionEnabledObjects.Init(InitParams.MaxInternalNetRefIndex)
77 Вызывает check(MaxDeltaCompressedObjectCount < std::numeric_limits<ObjectInfoIndexType>::max())
78 Вызывает UsedPerObjectInfos.Init(MaxDeltaCompressedObjectCount + 1U)
79 Вызывает UsedPerObjectInfos.SetBit(InvalidObjectInfoIndex)
80 Вызывает ObjectIndexToObjectInfoIndex.SetNumZeroed(InitParams.MaxInternalNetRefIndex)
82 Объявляет — const uint32 BytesPerConnection = sizeof(FObjectBaselineInfo);
85 Записывает в BytesPerObjectInfo значение static_cast<uint32>(Align(sizeof(FPerObjectInfo) + BytesPerConnection*(FPlatformMath::Max(MaxConnectionCount, 1U) - 1U), alignof(FPerObjectInfo)))
88 Вызывает BaselineCounts.SetNumZeroed(MaxDeltaCompressedObjectCount + 1U)
92 Объявляет — FDeltaCompressionBaselineStorageInitParams BaselineStorageInitParams;
93 Записывает в BaselineStorageInitParams.ReplicationStateStorage значение InitParams.ReplicationStateStorage
94 Записывает в BaselineStorageInitParams.MaxBaselineCount значение InitParams.MaxDeltaCompressedObjectCount*MaxConnectionCount*2U
95 Вызывает BaselineStorage.Init(BaselineStorageInitParams)
```

<a id="sym-1489108"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 99 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::Deinit()
```

AST · строки 99–104

```
102 Вызывает FreeAllPerObjectInfos()
103 Вызывает BaselineStorage.Deinit()
```

<a id="sym-1489109"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 106 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 106–110

```
108 Вызывает DeltaCompressionEnabledObjects.SetNumBits(NewMaxInternalIndex)
109 Вызывает ObjectIndexToObjectInfoIndex.SetNumZeroed(NewMaxInternalIndex)
```

<a id="sym-1489110"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::PreSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 112 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::PreSendUpdate(FDeltaCompressionBaselineManagerPreSendUpdateParams & UpdateParams)
```

AST · строки 112–125

```
114 Вызывает IRIS_PROFILER_SCOPE(DeltaCompressionBaselineManager_PreSendUpdate)
116 Операция — ++FrameCounter
118 Вызывает UpdateScope()
120 Вызывает UpdateDirtyStateMasks(UpdateParams.ChangeMaskCache)
122 Вызывает InvalidateBaselinesDueToModifiedConditionals()
124 Вызывает ConstructBaselineSharingContext(BaselineSharingContext)
```

<a id="sym-1489111"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::PostSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 127 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::PostSendUpdate(FDeltaCompressionBaselineManagerPostSendUpdateParams & UpdateParams)
```

AST · строки 127–132

```
129 Вызывает IRIS_PROFILER_SCOPE(DeltaCompressionBaselineManager_PostSendUpdate)
131 Вызывает DestructBaselineSharingContext(BaselineSharingContext)
```

<a id="sym-1489112"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 134 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::AddConnection(uint32 ConnectionId,ENetConnectionTraits NetConnectionTraits)
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-1489113"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 138 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::RemoveConnection(uint32 ConnectionId)
```

Передаёт управление ReleaseBaselinesForConnection с аргументами ConnectionId. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает ReleaseBaselinesForConnection(ConnectionId)
```

<a id="sym-1489114"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetDeltaCompressionStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 143 · function

```
ENetObjectDeltaCompressionStatus UE::Net::Private::FDeltaCompressionBaselineManager::GetDeltaCompressionStatus(FInternalNetRefIndex Index) const
```

AST · строки 143–146

```
145 Возвращает DeltaCompressionEnabledObjects.GetBit(Index) ? ENetObjectDeltaCompressionStatus::Allow : ENetObjectDeltaCompressionStatus::Disallow
```

<a id="sym-1489115"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::SetDeltaCompressionStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 148 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::SetDeltaCompressionStatus(FInternalNetRefIndex ObjectIndex,ENetObjectDeltaCompressionStatus Status)
```

AST · строки 148–156

```
151 Объявляет — bool bEnableDCForObject = (Status == ENetObjectDeltaCompressionStatus::Allow ? true : false);
152 Записывает в bEnableDCForObject значение bEnableDCForObject && bIsDeltaCompressionEnabled
153 Записывает в bEnableDCForObject значение bEnableDCForObject && DoesObjectSupportDeltaCompression(ObjectIndex)
155 Вызывает DeltaCompressionEnabledObjects.SetBitValue(ObjectIndex, bEnableDCForObject)
```

<a id="sym-1489116"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::UpdateScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 158 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::UpdateScope()
```

AST · строки 158–224

```
160 Вызывает IRIS_PROFILER_SCOPE(DeltaCompressionBaselineManager_UpdateScope)
162 Операция — using WordType = FNetBitArray::StorageWordType;
163 Операция — using SignedWordType = TSignedIntType<sizeof(WordType)>::Type;
164 Объявляет — constexpr SIZE_T BitsPerWord = sizeof(WordType)*8U;
166 Объявляет — const FNetBitArrayView ObjectsInScope = NetRefHandleManager->GetCurrentFrameScopableInternalIndices();
167 Объявляет — const FNetBitArrayView PrevObjectsInScope = NetRefHandleManager->GetPrevFrameScopableInternalIndices();
169 Объявляет — const WordType* ObjectsInScopeStorage = ObjectsInScope.GetData();
170 Объявляет — const WordType* PrevObjectsInScopeStorage = PrevObjectsInScope.GetData();
171 Объявляет — WordType* DeltaCompressionEnabledObjectsStorage = DeltaCompressionEnabledObjects.GetData();
172 Цикл — for (uint32 WordEndIt = ObjectsInScope.GetNumWords(), WordIt = 0; WordIt != WordEndIt; ++WordIt)
174   Объявляет — const WordType ObjectsInScopeWord = ObjectsInScopeStorage[WordIt];
175   Объявляет — const WordType PrevObjectsInScopeWord = PrevObjectsInScopeStorage[WordIt];
176   Объявляет — const WordType DeltaCompressionEnabledObjectsWord = DeltaCompressionEnabledObjectsStorage[WordIt];
179   Объявляет — const WordType ModifiedObjectsWord = (ObjectsInScopeWord ^ PrevObjectsInScopeWord) & DeltaCompressionEnabledObjectsWord;
183   Если ((DeltaCompressionEnabledObjectsWord | ModifiedObjectsWord) == 0)
185     Переходит к следующей итерации — continue;
189   Записывает в DeltaCompressionEnabledObjectsStorage[WordIt] значение DeltaCompressionEnabledObjectsWord & ObjectsInScopeWord
191   Объявляет — const WordType BitOffset = WordIt*BitsPerWord;
194   Цикл — for (WordType RemovedObjects = PrevObjectsInScopeWord & ModifiedObjectsWord; RemovedObjects; )
196     Объявляет — const WordType LeastSignificantBit = GetLeastSignificantBit(RemovedObjects);
197     Обновляет RemovedObjects операцией ^= с LeastSignificantBit
199     Объявляет — const WordType ObjectIndex = BitOffset + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
203     Объявляет — ObjectInfoIndexType& ObjectInfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
204     Если (ObjectInfoIndex != InvalidObjectInfoIndex && BaselineCounts[ObjectInfoIndex] == 0)
206       Вызывает FreePerObjectInfo(ObjectInfoIndex)
207       Записывает в ObjectInfoIndex значение InvalidObjectInfoIndex
213   Цикл — for (WordType AddedObjects = ObjectsInScopeWord & ModifiedObjectsWord; AddedObjects; )
215     Объявляет — const WordType LeastSignificantBit = GetLeastSignificantBit(AddedObjects);
216     Обновляет AddedObjects операцией ^= с LeastSignificantBit
218     Объявляет — const WordType ObjectIndex = BitOffset + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
219     Вызывает AllocPerObjectInfoForObject(ObjectIndex)
223 Вызывает UE_NET_TRACE_FRAME_STATSCOUNTER(ReplicationSystem->GetId(), ReplicationSystem.ObjectWithDC, DeltaCompressionEnabledObjects.CountSetBits(), ENetTraceVerbosity::Verbose)
```

<a id="sym-1489117"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::UpdateDirtyStateMasks

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 226 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::UpdateDirtyStateMasks(const FChangeMaskCache * ChangeMaskCache)
```

AST · строки 226–276

```
228 Вызывает IRIS_PROFILER_SCOPE(DeltaCompressionBaselineManager_UpdateDirtyStateMasks)
231 Если (ChangeMaskCache->Indices.Num() <= 0)
233   Завершает вызов без значения
236 Объявляет — const FNetBitArray& ValidConnections = Connections->GetValidConnections();
237 Объявляет — const uint32 MaxConnectionId = ValidConnections.FindLastOne();
239 Если (MaxConnectionId == ~0U)
241   Завершает вызов без значения
244 Объявляет — const ChangeMaskStorageType* DirtyChangeMaskStoragePtr = ChangeMaskCache->Storage.GetData();
245 Перебор — for (const auto& Entry : ChangeMaskCache->Indices)
247   Если (!Entry.bHasDirtyChangeMask)
249     Переходит к следующей итерации — continue;
252   Если (!DeltaCompressionEnabledObjects.GetBit(Entry.InternalIndex))
254     Переходит к следующей итерации — continue;
257   Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfoForObject(Entry.InternalIndex);
258   Если (ObjectInfo == nullptr)
260     Переходит к следующей итерации — continue;
263   Объявляет — ChangeMaskStorageType*const ConnectionChangeMaskStoragePtr = ObjectInfo->ChangeMasksForConnections;
264   Объявляет — ChangeMaskStorageType const*const UpdatedChanges = DirtyChangeMaskStoragePtr + Entry.StorageOffset;
265   Объявляет — const uint32 ChangeMaskStridePerConnection = ObjectInfo->ChangeMaskStride;
266   Перебор — for (uint32 ConnectionId : ValidConnections)
268     Объявляет — const SIZE_T ChangeMaskOffset = ChangeMaskStridePerConnection*ConnectionId;
269     Объявляет — ChangeMaskStorageType* ConnectionChangeMask = ConnectionChangeMaskStoragePtr + ChangeMaskOffset;
270     Цикл — for (uint32 WordIt = 0, WordEndIt = ChangeMaskStridePerConnection; WordIt != WordEndIt; ++WordIt)
272       Обновляет ConnectionChangeMask[WordIt] операцией |= с UpdatedChanges[WordIt]
```

<a id="sym-1489118"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AllocPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 278 · function

```
FDeltaCompressionBaselineManager::FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::AllocPerObjectInfoForObject(uint32 ObjectIndex)
```

AST · строки 278–309

```
280 Объявляет — const ObjectInfoIndexType ObjectInfoIndex = AllocPerObjectInfo();
281 Записывает в ObjectIndexToObjectInfoIndex.GetData()[ObjectIndex] значение ObjectInfoIndex
283 Если (ObjectInfoIndex != InvalidObjectInfoIndex)
285   Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex);
286   Записывает в ObjectInfo->ObjectIndex значение ObjectIndex
289   Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
290   Объявляет — const FReplicationProtocol* Protocol = ObjectData.Protocol;
291   Объявляет — const uint32 ChangeMaskStride = Align(Protocol->ChangeMaskBitCount, sizeof(ChangeMaskStorageType)*8U)/(sizeof(ChangeMaskStorageType)*8U);
292   Вызывает check(ChangeMaskStride < 65536U)
293   Если (ChangeMaskStride > 0)
295     Объявляет — const uint32 AllocSize = ChangeMaskStride*3*MaxConnectionCount*sizeof(ChangeMaskStorageType);
296     Объявляет — ChangeMaskStorageType* ChangeMasksForConnections = static_cast<ChangeMaskStorageType*>(ChangeMaskAllocator.Alloc(AllocSize, alignof(ChangeMaskStorageType)));
297     Вызывает FPlatformMemory::Memzero(ChangeMasksForConnections, AllocSize)
299     Записывает в ObjectInfo->ChangeMaskStride значение static_cast<uint16>(ChangeMaskStride)
300     Записывает в ObjectInfo->ChangeMasksForConnections значение ChangeMasksForConnections
303   Возвращает ObjectInfo
305 Иначе
307   Возвращает nullptr
```

<a id="sym-1489119"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FreePerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 311 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::FreePerObjectInfoForObject(uint32 ObjectIndex)
```

AST · строки 311–319

```
313 Объявляет — ObjectInfoIndexType& ObjectInfoIndex = ObjectIndexToObjectInfoIndex.GetData()[ObjectIndex];
314 Если (ObjectInfoIndex != InvalidObjectInfoIndex)
316   Вызывает FreePerObjectInfo(ObjectInfoIndex)
317   Записывает в ObjectInfoIndex значение InvalidObjectInfoIndex
```

<a id="sym-1489120"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ConstructPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 321 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ConstructPerObjectInfo(FPerObjectInfo * ObjectInfo) const
```

AST · строки 321–331

```
323 Записывает в ObjectInfo->ChangeMasksForConnections значение nullptr
324 Записывает в ObjectInfo->ObjectIndex значение 0
325 Записывает в ObjectInfo->PrevBaselineCreationFrame значение 0
326 Записывает в ObjectInfo->ChangeMaskStride значение 0
327 Цикл — for (SIZE_T ConnIt = 0, ConnEndIt = MaxConnectionCount; ConnIt != ConnEndIt; ++ConnIt)
329   Операция — new (&ObjectInfo->BaselinesForConnections[ConnIt]) FObjectBaselineInfo()
```

<a id="sym-1489121"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestructPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 333 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::DestructPerObjectInfo(FPerObjectInfo * ObjectInfo)
```

AST · строки 333–344

```
335 Если (ObjectInfo->ChangeMasksForConnections != nullptr)
337   Вызывает ChangeMaskAllocator.Free(ObjectInfo->ChangeMasksForConnections)
340 Цикл — for (SIZE_T ConnIt = 0, ConnEndIt = MaxConnectionCount; ConnIt != ConnEndIt; ++ConnIt)
342   Вызывает ObjectInfo->BaselinesForConnections[ConnIt].~FObjectBaselineInfo()
```

<a id="sym-1489122"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AllocPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 346 · function

```
FDeltaCompressionBaselineManager::ObjectInfoIndexType UE::Net::Private::FDeltaCompressionBaselineManager::AllocPerObjectInfo()
```

AST · строки 346–367

```
348 Объявляет — const uint32 ObjectInfoIndex = UsedPerObjectInfos.FindFirstZero();
349 Если (ObjectInfoIndex != FNetBitArray::InvalidIndex)
351   Вызывает UsedPerObjectInfos.SetBit(ObjectInfoIndex)
353   Объявляет — const SIZE_T ObjectInfoStorageIndex = ObjectInfoIndex*BytesPerObjectInfo;
354   Если (ObjectInfoStorageIndex >= ObjectInfoStorage.Num())
356     Вызывает LLM_SCOPE_BYTAG(Iris)
357     Вызывает ObjectInfoStorage.AddUninitialized(ObjectInfoGrowCount*BytesPerObjectInfo)
360   Объявляет — FPerObjectInfo* ObjectInfo = reinterpret_cast<FPerObjectInfo*>(ObjectInfoStorage.GetData() + ObjectInfoStorageIndex);
361   Вызывает ConstructPerObjectInfo(ObjectInfo)
363   Возвращает static_cast<ObjectInfoIndexType>(ObjectInfoIndex)
366 Возвращает InvalidObjectInfoIndex
```

<a id="sym-1489123"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FreePerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 369 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::FreePerObjectInfo(ObjectInfoIndexType Index)
```

AST · строки 369–375

```
371 Вызывает UsedPerObjectInfos.ClearBit(Index)
373 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(Index);
374 Вызывает DestructPerObjectInfo(ObjectInfo)
```

<a id="sym-1489124"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FreeAllPerObjectInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 377 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::FreeAllPerObjectInfos()
```

AST · строки 377–387

```
379 Объявляет — auto DestructObjectInfo = [this](uint32 ObjectInfoIndex) { FPerObjectInfo* ObjectInfo = GetPerObjectInfo(static_cast<ObjectInfoIndexType>(ObjectInfoIndex)); DestructPerObjectInfo(ObjectInfo); };
385 Вызывает UsedPerObjectInfos.ClearBit(InvalidObjectInfoIndex)
386 Вызывает UsedPerObjectInfos.ForAllSetBits(DestructObjectInfo)
```

<a id="sym-1489125"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FreeAllPerObjectInfos::__anon6acab1280102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 380 · function

```
UE::Net::Private::FDeltaCompressionBaselineManager::FreeAllPerObjectInfos::__anon6acab1280102(uint32 ObjectInfoIndex)
```

Лямбда AST · строки 380–383

```
379 Захват лямбды — [this]
381 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(static_cast<ObjectInfoIndexType>(ObjectInfoIndex));
382 Вызывает DestructPerObjectInfo(ObjectInfo)
```

<a id="sym-1489126"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::CreateBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 389 · function

```
FDeltaCompressionBaseline UE::Net::Private::FDeltaCompressionBaselineManager::CreateBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex)
```

AST · строки 389–467

```
391 Вызывает IRIS_PROFILER_SCOPE(FDeltaCompressionBaselineManager_CreateBaseline)
392 Вызывает UE_NET_DC_BASELINE_CHECK(BaselineSharingContext.ObjectInfoIndicesWithNewBaseline.GetNumBits() > 0)
394 Объявляет — FDeltaCompressionBaseline Baseline;
395 Если (!DeltaCompressionEnabledObjects.GetBit(ObjectIndex))
397   Возвращает Baseline
400 Объявляет — const ObjectInfoIndexType ObjectInfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
401 Если (ObjectInfoIndex == InvalidObjectInfoIndex)
403   Возвращает Baseline
406 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex);
407 Объявляет — FObjectBaselineInfo& BaselineInfo = ObjectInfo->BaselinesForConnections[ConnId];
408 Объявляет — FInternalBaseline& InternalBaseline = BaselineInfo.Baselines[BaselineIndex];
409 Объявляет — int16 BaselineCountAdjustment = 0;
410 Если (InternalBaseline.IsValid())
412   Операция — --BaselineCountAdjustment
413   Вызывает ReleaseInternalBaseline(InternalBaseline)
416 Объявляет — FDeltaCompressionBaselineStateInfo BaselineStateInfo;
417 Если (BaselineSharingContext.ObjectInfoIndicesWithNewBaseline.GetBit(ObjectInfoIndex))
419   Объявляет — const DeltaCompressionBaselineStateInfoIndexType BaselineStateInfoIndex = BaselineSharingContext.ObjectInfoIndexToBaselineInfoIndex[ObjectInfoIndex];
420   Записывает в BaselineStateInfo значение BaselineStorage.GetBaselineReservationForCurrentState(BaselineStateInfoIndex)
422 Иначе
422   Если (IsAllowedToCreateBaselineForObject(ConnId, ObjectIndex, ObjectInfo, ObjectInfoIndex))
424     Записывает в BaselineStateInfo значение BaselineStorage.ReserveBaselineForCurrentState(ObjectIndex)
425     Если (BaselineStateInfo.IsValid())
427       Операция — ++BaselineSharingContext.CreatedBaselineCount
428       Вызывает BaselineSharingContext.ObjectInfoIndicesWithNewBaseline.SetBit(ObjectInfoIndex)
429       Записывает в BaselineSharingContext.ObjectInfoIndexToBaselineInfoIndex[ObjectInfoIndex] значение BaselineStateInfo.StateInfoIndex
433 Если (BaselineStateInfo.IsValid())
435   Записывает в ObjectInfo->PrevBaselineCreationFrame значение FrameCounter
437   Вызывает BaselineStorage.AddRefBaseline(BaselineStateInfo.StateInfoIndex)
439   Операция — ++BaselineCountAdjustment
442   Записывает в InternalBaseline.BaselineStateInfoIndex значение BaselineStateInfo.StateInfoIndex
443   Записывает в InternalBaseline.ChangeMask значение GetChangeMaskPointerForBaseline(ObjectInfo, ConnId, BaselineIndex)
447   Объявляет — const uint32 ChangeMaskStride = ObjectInfo->ChangeMaskStride;
448   Объявляет — const SIZE_T ChangeMaskOffset = ChangeMaskStride*ConnId;
449   Объявляет — ChangeMaskStorageType* ConnectionChangeMask = ObjectInfo->ChangeMasksForConnections + ChangeMaskOffset;
450   Цикл — for (uint32 WordIt = 0, WordEndIt = ChangeMaskStride; WordIt != WordEndIt; ++WordIt)
452     Записывает в InternalBaseline.ChangeMask[WordIt] значение ConnectionChangeMask[WordIt]
453     Записывает в ConnectionChangeMask[WordIt] значение 0
458   Записывает в Baseline.ChangeMask значение InternalBaseline.ChangeMask
459   Записывает в Baseline.StateBuffer значение BaselineStateInfo.StateBuffer
463 Вызывает UE_NET_DC_BASELINE_CHECK(BaselineCountAdjustment <= 0 || (uint16(BaselineCounts[ObjectInfoIndex] + BaselineCountAdjustment) > 0))
465 Обновляет BaselineCounts[ObjectInfoIndex] операцией += с BaselineCountAdjustment
466 Возвращает Baseline
```

<a id="sym-1489127"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestroyBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 469 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::DestroyBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex)
```

Передаёт управление DestroyBaseline с аргументами ConnId, ObjectIndex, BaselineIndex, EChangeMaskBehavior::Discard. Сам вызов записан как отдельная инструкция.

AST · строки 469–472

```
471 Вызывает DestroyBaseline(ConnId, ObjectIndex, BaselineIndex, EChangeMaskBehavior::Discard)
```

<a id="sym-1489128"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::LostBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 474 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::LostBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex)
```

Передаёт управление DestroyBaseline с аргументами ConnId, ObjectIndex, BaselineIndex, EChangeMaskBehavior::Merge. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает DestroyBaseline(ConnId, ObjectIndex, BaselineIndex, EChangeMaskBehavior::Merge)
```

<a id="sym-1489129"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 479 · function

```
FDeltaCompressionBaseline UE::Net::Private::FDeltaCompressionBaselineManager::GetBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex) const
```

AST · строки 479–507

```
481 Объявляет — FDeltaCompressionBaseline Baseline;
483 Если (BaselineIndex == InvalidBaselineIndex)
485   Возвращает Baseline
488 Объявляет — const FPerObjectInfo* ObjectInfo = GetPerObjectInfoForObject(ObjectIndex);
489 Если (ObjectInfo == nullptr)
491   Возвращает Baseline
494 Вызывает UE_NET_DC_BASELINE_CHECK(BaselineIndex < MaxBaselineCount)
496 Объявляет — const FObjectBaselineInfo& BaselineInfo = ObjectInfo->BaselinesForConnections[ConnId];
497 Объявляет — const FInternalBaseline& InternalBaseline = BaselineInfo.Baselines[BaselineIndex];
499 Если (InternalBaseline.IsValid())
501   Объявляет — const FDeltaCompressionBaselineStateInfo& BaselineStateInfo = BaselineStorage.GetBaseline(InternalBaseline.BaselineStateInfoIndex);
502   Записывает в Baseline.ChangeMask значение InternalBaseline.ChangeMask
503   Записывает в Baseline.StateBuffer значение BaselineStateInfo.StateBuffer
506 Возвращает Baseline
```

<a id="sym-1489130"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseInternalBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 509 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseInternalBaseline(FInternalBaseline & InternalBaseline)
```

AST · строки 509–513

```
511 Вызывает BaselineStorage.ReleaseBaseline(InternalBaseline.BaselineStateInfoIndex)
512 Записывает в InternalBaseline.BaselineStateInfoIndex значение InvalidBaselineStateInfoIndex
```

<a id="sym-1489131"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AdjustBaselineCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 515 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::AdjustBaselineCount(const FPerObjectInfo * ObjectInfo,ObjectInfoIndexType ObjectInfoIndex,int16 Adjustment)
```

AST · строки 515–536

```
517 Если (!Adjustment)
519   Завершает вызов без значения
522 Объявляет — const uint16 NewBaselineCount = static_cast<uint16>(BaselineCounts[ObjectInfoIndex] + Adjustment);
523 Вызывает UE_NET_DC_BASELINE_CHECK(NewBaselineCount <= BaselineCounts[ObjectInfoIndex])
524 Записывает в BaselineCounts[ObjectInfoIndex] значение NewBaselineCount
526 Если (NewBaselineCount == 0)
529   Объявляет — const uint32 ObjectIndex = ObjectInfo->ObjectIndex;
530   Если (!DeltaCompressionEnabledObjects.GetBit(ObjectIndex))
532     Вызывает FreePerObjectInfo(ObjectInfoIndex)
533     Записывает в ObjectIndexToObjectInfoIndex[ObjectIndex] значение InvalidObjectInfoIndex
```

<a id="sym-1489132"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselinesForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 538 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselinesForConnection(uint32 ConnId)
```

AST · строки 538–565

```
540 Объявляет — auto ReleaseObjectBaselines = [this, ConnId](uint32 InObjectInfoIndex) { const uint16 ObjectInfoIndex = static_cast<uint16>(InObjectInfoIndex); FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex); FObjectBaselineInfo& BaselineInfo = ObjectInfo->BaselinesForConnections[ConnId]; int16 BaselineCountAdjustment = 0; for (const uint32 BaselineIndex : {0, 1}) { FInternalBaseline& InternalBaseline = BaselineInfo.Baselines[BaselineIndex]; if (InternalBaseline.IsValid()) { ReleaseInternalBaseline(InternalBaseline); --BaselineCountAdjustment; } } AdjustBaselineCount(ObjectInfo, ObjectInfoIndex, BaselineCountAdjustment); };
561 Объявляет — FNetBitArray ConnUsedObjectInfos(UsedPerObjectInfos);
562 Вызывает ConnUsedObjectInfos.ClearBit(InvalidObjectInfoIndex)
563 Вызывает ConnUsedObjectInfos.ForAllSetBits(ReleaseObjectBaselines)
```

<a id="sym-1489133"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselinesForConnection::__anon6acab1280202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 541 · function

```
UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselinesForConnection::__anon6acab1280202(uint32 InObjectInfoIndex)
```

Лямбда AST · строки 541–558

```
540 Захват лямбды — [this, ConnId]
542 Объявляет — const uint16 ObjectInfoIndex = static_cast<uint16>(InObjectInfoIndex);
543 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex);
544 Объявляет — FObjectBaselineInfo& BaselineInfo = ObjectInfo->BaselinesForConnections[ConnId];
546 Объявляет — int16 BaselineCountAdjustment = 0;
547 Перебор — for (const uint32 BaselineIndex : {0, 1})
549   Объявляет — FInternalBaseline& InternalBaseline = BaselineInfo.Baselines[BaselineIndex];
550   Если (InternalBaseline.IsValid())
552     Вызывает ReleaseInternalBaseline(InternalBaseline)
553     Операция — --BaselineCountAdjustment
557 Вызывает AdjustBaselineCount(ObjectInfo, ObjectInfoIndex, BaselineCountAdjustment)
```

<a id="sym-1489134"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ConstructBaselineSharingContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 567 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ConstructBaselineSharingContext(FBaselineSharingContext & SharingContext)
```

AST · строки 567–581

```
569 Вызывает IRIS_PROFILER_SCOPE(FDeltaCompressionBaselineManager_ConstructBaselineSharingContext)
571 Ветка препроцессора — #if UE_SUPPORT_PARALLEL_IRIS
572   Если (ReplicationSystem)
574     Вызывает ensureMsgf(!ReplicationSystem->IsInParallelPhase(), TEXT("ConstructBaselineSharingContext should never be called from ParallelPhase"))
578 Записывает в SharingContext.CreatedBaselineCount значение 0
579 Вызывает SharingContext.ObjectInfoIndicesWithNewBaseline.Init(UsedPerObjectInfos.GetNumBits())
580 Вызывает SharingContext.ObjectInfoIndexToBaselineInfoIndex.SetNumZeroed(UsedPerObjectInfos.GetNumBits())
```

<a id="sym-1489135"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestructBaselineSharingContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 583 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::DestructBaselineSharingContext(FBaselineSharingContext & SharingContext)
```

AST · строки 583–607

```
585 Вызывает IRIS_PROFILER_SCOPE(FDeltaCompressionBaselineManager_DestructBaselineSharingContext)
587 Ветка препроцессора — #if UE_SUPPORT_PARALLEL_IRIS
588   Если (ReplicationSystem)
590     Вызывает ensureMsgf(!ReplicationSystem->IsInParallelPhase(), TEXT("DestructBaselineSharingContext should never be called from ParallelPhase"))
594 Объявляет — auto ReleaseBaseline = [this, SharingContext](uint32 ObjectInfoIndex) { const DeltaCompressionBaselineStateInfoIndexType BaselineStateInfoIndex = SharingContext.ObjectInfoIndexToBaselineInfoIndex[ObjectInfoIndex]; BaselineStorage.OptionallyCommitAndDoReleaseBaseline(BaselineStateInfoIndex); };
600 Если (SharingContext.CreatedBaselineCount > 0)
602   Вызывает SharingContext.ObjectInfoIndicesWithNewBaseline.ForAllSetBits(ReleaseBaseline)
606 Записывает в SharingContext значение FBaselineSharingContext()
```

<a id="sym-1489136"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestructBaselineSharingContext::__anon6acab1280302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 595 · function

```
UE::Net::Private::FDeltaCompressionBaselineManager::DestructBaselineSharingContext::__anon6acab1280302(uint32 ObjectInfoIndex)
```

Лямбда AST · строки 595–598

```
594 Захват лямбды — [this, SharingContext]
596 Объявляет — const DeltaCompressionBaselineStateInfoIndexType BaselineStateInfoIndex = SharingContext.ObjectInfoIndexToBaselineInfoIndex[ObjectInfoIndex];
597 Вызывает BaselineStorage.OptionallyCommitAndDoReleaseBaseline(BaselineStateInfoIndex)
```

<a id="sym-1489137"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DoesObjectSupportDeltaCompression

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 609 · function

```
bool UE::Net::Private::FDeltaCompressionBaselineManager::DoesObjectSupportDeltaCompression(uint32 ObjectIndex) const
```

AST · строки 609–614

```
611 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
612 Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
613 Возвращает EnumHasAnyFlags(Protocol->ProtocolTraits, EReplicationProtocolTraits::SupportsDeltaCompression)
```

<a id="sym-1489138"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::IsAllowedToCreateBaselineForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 616 · function

```
bool UE::Net::Private::FDeltaCompressionBaselineManager::IsAllowedToCreateBaselineForObject(uint32 ConnId,uint32 ObjectIndex,const FPerObjectInfo * ObjectInfo,ObjectInfoIndexType InfoIndex) const
```

AST · строки 616–631

```
619 Если (BaselineCounts[InfoIndex] == 0)
621   Возвращает true
624 Объявляет — const uint32 FramesSincePrevBaselineCreation = FrameCounter - ObjectInfo->PrevBaselineCreationFrame;
625 Если ((MinimumNumberOfFramesBetweenBaselines >= 0) && (FramesSincePrevBaselineCreation >= static_cast<uint32>(MinimumNumberOfFramesBetweenBaselines)))
627   Возвращает true
630 Возвращает false
```

<a id="sym-1489139"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::InvalidateBaselinesDueToModifiedConditionals

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 633 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::InvalidateBaselinesDueToModifiedConditionals()
```

AST · строки 633–698

```
635 Вызывает IRIS_PROFILER_SCOPE(DeltaCompressionBaselineManager_InvalidateBaselinesDueToModifiedConditionals)
637 Объявляет — const FNetBitArray& ValidConnections = Connections->GetValidConnections();
638 Объявляет — const uint32 MaxConnectionId = ValidConnections.FindLastOne();
640 Если (MaxConnectionId == ~0U)
642   Завершает вызов без значения
645 Перебор — for (const FDeltaCompressionBaselineInvalidationTracker::FInvalidationInfo& InvalidationInfo : BaselineInvalidationTracker->GetBaselineInvalidationInfos())
647   Объявляет — ObjectInfoIndexType ObjectInfoIndex = ObjectIndexToObjectInfoIndex[InvalidationInfo.ObjectIndex];
648   Если (ObjectInfoIndex == InvalidObjectInfoIndex)
650     Переходит к следующей итерации — continue;
653   Объявляет — uint16 BaselineCount = BaselineCounts[ObjectInfoIndex];
654   Если (BaselineCount == 0)
656     Переходит к следующей итерации — continue;
659   Объявляет — int16 BaselineCountAdjustment = 0;
660   Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex);
661   Если (InvalidationInfo.ConnId == BaselineInvalidationTracker->InvalidateBaselineForAllConnections)
663     Перебор — for (uint32 ConnectionId : ValidConnections)
665       Объявляет — FObjectBaselineInfo& BaselineInfo = ObjectInfo->BaselinesForConnections[ConnectionId];
666       Перебор — for (const uint32 BaselineIndex : {0, 1})
668         Объявляет — FInternalBaseline& InternalBaseline = BaselineInfo.Baselines[BaselineIndex];
669         Если (InternalBaseline.IsValid())
671           Операция — --BaselineCountAdjustment
672           Вызывает ReleaseInternalBaseline(InternalBaseline)
677   Иначе
679     Если (!ValidConnections.GetBit(InvalidationInfo.ConnId))
681       Переходит к следующей итерации — continue;
684     Объявляет — FObjectBaselineInfo& BaselineInfo = ObjectInfo->BaselinesForConnections[InvalidationInfo.ConnId];
685     Перебор — for (const uint32 BaselineIndex : {0, 1})
687       Объявляет — FInternalBaseline& InternalBaseline = BaselineInfo.Baselines[BaselineIndex];
688       Если (InternalBaseline.IsValid())
690         Операция — --BaselineCountAdjustment
691         Вызывает ReleaseInternalBaseline(InternalBaseline)
696   Вызывает AdjustBaselineCount(ObjectInfo, ObjectInfoIndex, BaselineCountAdjustment)
```

<a id="sym-1489140"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestroyBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 702 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::DestroyBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex,EChangeMaskBehavior ChangeMaskBehavior)
```

AST · строки 702–746

```
704 Если (BaselineIndex == InvalidBaselineIndex)
706   Завершает вызов без значения
709 Объявляет — const ObjectInfoIndexType ObjectInfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
710 Если (ObjectInfoIndex == InvalidObjectInfoIndex)
712   Завершает вызов без значения
715 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex);
716 Если (ObjectInfo == nullptr)
718   Завершает вызов без значения
721 Вызывает UE_NET_DC_BASELINE_CHECK(BaselineIndex < MaxBaselineCount)
723 Объявляет — FObjectBaselineInfo& BaselineInfo = ObjectInfo->BaselinesForConnections[ConnId];
724 Объявляет — FInternalBaseline& InternalBaseline = BaselineInfo.Baselines[BaselineIndex];
725 Если (!InternalBaseline.IsValid())
727   Завершает вызов без значения
731 Если (ChangeMaskBehavior == EChangeMaskBehavior::Merge)
733   Объявляет — ChangeMaskStorageType* ConnectionChangeMask = GetChangeMaskPointerForConnection(ObjectInfo, ConnId);
734   Объявляет — const ChangeMaskStorageType* BaselineChangeMask = InternalBaseline.ChangeMask;
735   Цикл — for (uint32 WordIt = 0, WordEndIt = ObjectInfo->ChangeMaskStride; WordIt != WordEndIt; ++WordIt)
737     Обновляет ConnectionChangeMask[WordIt] операцией |= с BaselineChangeMask[WordIt]
742 Вызывает ReleaseInternalBaseline(InternalBaseline)
744 Объявляет — constexpr int16 BaselineCountAdjustment = -1;
745 Вызывает AdjustBaselineCount(ObjectInfo, ObjectInfoIndex, BaselineCountAdjustment)
```

<a id="sym-1489141"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::PrintDeltaCompressionStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 748 · function

```
FString UE::Net::Private::FDeltaCompressionBaselineManager::PrintDeltaCompressionStatus(uint32 ConnectionId,FInternalNetRefIndex ObjectIndex) const
```

AST · строки 748–760

```
750 Если (const FPerObjectInfo* PerObjectInfo = GetPerObjectInfoForObject(ObjectIndex))
754   Возвращает FString::Printf(TEXT("PrevBaselineCreationFrame: %u | ChangeMaskStride: %u"), PerObjectInfo->PrevBaselineCreationFrame, PerObjectInfo->ChangeMaskStride)
756 Иначе
758   Возвращает FString::Printf(TEXT("No delta compression info for %u"), ObjectIndex)
```

<a id="sym-1489142"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AcquireBaselineManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 763 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::AcquireBaselineManager(const bool bWriteLock)
```

AST · строки 763–774

```
765 Вызывает IRIS_PROFILER_SCOPE(FDeltaCompressionBaselineManager_AcquireBaselineManager)
766 Если (bWriteLock)
768   Вызывает DeltaCompressionBaselineManagerMutex.WriteLock()
770 Иначе
772   Вызывает DeltaCompressionBaselineManagerMutex.ReadLock()
```

<a id="sym-1489143"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselineManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 776 · function

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselineManager(const bool bWriteLock)
```

AST · строки 776–787

```
778 Вызывает IRIS_PROFILER_SCOPE(FDeltaCompressionBaselineManager_ReleaseBaselineManager)
779 Если (bWriteLock)
781   Вызывает DeltaCompressionBaselineManagerMutex.WriteUnlock()
783 Иначе
785   Вызывает DeltaCompressionBaselineManagerMutex.ReadUnlock()
```

<a id="sym-1489144"></a>

## UE::Net::Private::FScopedBaselineAccess::FScopedBaselineAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 790 · function

```
UE::Net::Private::FScopedBaselineAccess::FScopedBaselineAccess(FDeltaCompressionBaselineManager * InBaselineManager,const bool bWriteLock)
```

AST · строки 790–798

```
792 Ветка препроцессора — #if UE_SUPPORT_PARALLEL_IRIS
793   Вызывает check(InBaselineManager)
794   Вызывает InBaselineManager->AcquireBaselineManager(bWriteLock)
795   Записывает в StoredBaselineManager значение InBaselineManager
796   Записывает в bStoredWriteLockType значение bWriteLock
```

<a id="sym-1489145"></a>

## UE::Net::Private::FScopedBaselineAccess::~FScopedBaselineAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.cpp, строка 800 · function

```
UE::Net::Private::FScopedBaselineAccess::~FScopedBaselineAccess()
```

AST · строки 800–805

```
802 Ветка препроцессора — #if UE_SUPPORT_PARALLEL_IRIS
803   Вызывает StoredBaselineManager->ReleaseBaselineManager(bStoredWriteLockType)
```

<a id="sym-1489146"></a>

## UE::Net::Private::IsDeltaCompressionEnabled

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 34 · prototype

```
bool UE::Net::Private::IsDeltaCompressionEnabled()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489104)

Комментарий исходника

```
Is the delta compression feature enabled? Togglable via net.Iris.EnableDeltaCompression.
```

<a id="sym-1489147"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FDeltaCompressionBaselineManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 64 · prototype

```
UE::Net::Private::FDeltaCompressionBaselineManager::FDeltaCompressionBaselineManager()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489105)

<a id="sym-1489148"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::~FDeltaCompressionBaselineManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 65 · prototype

```
UE::Net::Private::FDeltaCompressionBaselineManager::~FDeltaCompressionBaselineManager()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489106)

<a id="sym-1489149"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 67 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::Init(FDeltaCompressionBaselineManagerInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489107)

<a id="sym-1489150"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 68 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::Deinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489108)

<a id="sym-1489151"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 71 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489109)

Комментарий исходника

```
Called when the maximum InternalNetRefIndex increased and we need to realloc our lists
```

<a id="sym-1489152"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::PreSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 73 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::PreSendUpdate(FDeltaCompressionBaselineManagerPreSendUpdateParams & UpdateParams)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489110)

<a id="sym-1489153"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::PostSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 74 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::PostSendUpdate(FDeltaCompressionBaselineManagerPostSendUpdateParams & UpdateParams)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489111)

<a id="sym-1489154"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 76 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::AddConnection(uint32 ConnectionId,ENetConnectionTraits NetConnectionTraits)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489112)

<a id="sym-1489155"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 77 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489113)

<a id="sym-1489156"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::SetDeltaCompressionStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 79 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::SetDeltaCompressionStatus(FInternalNetRefIndex Index,ENetObjectDeltaCompressionStatus Status)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489115)

<a id="sym-1489157"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetDeltaCompressionStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 80 · prototype

```
ENetObjectDeltaCompressionStatus UE::Net::Private::FDeltaCompressionBaselineManager::GetDeltaCompressionStatus(FInternalNetRefIndex Index) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489114)

<a id="sym-1489158"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetMaxDeltaCompressedObjectCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 82 · prototype

```
uint32 UE::Net::Private::FDeltaCompressionBaselineManager::GetMaxDeltaCompressedObjectCount() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489197)

<a id="sym-1489159"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::CreateBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 91 · prototype

```
FDeltaCompressionBaseline UE::Net::Private::FDeltaCompressionBaselineManager::CreateBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489126)

Комментарий исходника

```
Creates a baseline if the policy allows it. May return an invalid baseline. The only guarantee is it will be
valid for the current SendUpdate(). Both events outside of this manager's control and baseline policies, such
as how many may exist in total and per object and how frequent state changes occur, may invalidate the baseline
in the future. If unlucky a state changing conditional is enabled which forces the baseline to be invalidated
as early as the next frame.
```

<a id="sym-1489160"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestroyBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 94 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::DestroyBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489127)

Комментарий исходника

```
Destroys a baseline if it's valid.
```

<a id="sym-1489161"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::LostBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 99 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::LostBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489128)

Комментарий исходника

```
Destroys a baseline if it's valid but merges the changemask into the connection specific one for this object
so that a future call to GetBaseline() will include at least that changemask.
```

<a id="sym-1489162"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 105 · prototype

```
FDeltaCompressionBaseline UE::Net::Private::FDeltaCompressionBaselineManager::GetBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489129)

Комментарий исходника

```
Returns a valid baseline if it exists, an invalid one if it no longer exists. The manager is free to invalidate
baselines at its own discretion.
```

<a id="sym-1489163"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::PrintDeltaCompressionStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 107 · prototype

```
FString UE::Net::Private::FDeltaCompressionBaselineManager::PrintDeltaCompressionStatus(uint32 ConnectionId,FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489141)

<a id="sym-1489164"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FInternalBaseline::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 129 · function

```
bool UE::Net::Private::FDeltaCompressionBaselineManager::FInternalBaseline::IsValid() const
```

Результат определяет оператор != для левого операнда BaselineStateInfoIndex и правого операнда InvalidBaselineStateInfoIndex.

AST · строки 129–129

```
129 Возвращает BaselineStateInfoIndex != InvalidBaselineStateInfoIndex
```

<a id="sym-1489165"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FPerObjectInfo::FPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 145 · prototype

```
UE::Net::Private::FDeltaCompressionBaselineManager::FPerObjectInfo::FPerObjectInfo()
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1489166"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FPerObjectInfo::~FPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 147 · prototype

```
UE::Net::Private::FDeltaCompressionBaselineManager::FPerObjectInfo::~FPerObjectInfo()
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1489167"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AcquireBaselineManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 179 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::AcquireBaselineManager(const bool bWriteLock)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489142)

Комментарий исходника

```
For internal use by the FScopedBaselineAccess to lock DeltaCompressionBaselineManagerMutex
```

<a id="sym-1489168"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselineManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 181 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselineManager(const bool bWriteLock)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489143)

Комментарий исходника

```
For internal use by the FScopedBaselineAccess to unlock DeltaCompressionBaselineManagerMutex
```

<a id="sym-1489169"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::UpdateScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 188 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::UpdateScope()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489116)

<a id="sym-1489170"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::UpdateDirtyStateMasks

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 189 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::UpdateDirtyStateMasks(const FChangeMaskCache * ChangeMaskCache)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489117)

<a id="sym-1489171"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AddObjectToScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 191 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::AddObjectToScope(uint32 ObjectIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1489172"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::RemoveObjectFromScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 192 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::RemoveObjectFromScope(uint32 ObjectIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1489173"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AllocPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 194 · prototype

```
FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::AllocPerObjectInfoForObject(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489118)

<a id="sym-1489174"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FreePerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 195 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::FreePerObjectInfoForObject(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489119)

<a id="sym-1489175"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ConstructPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 197 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ConstructPerObjectInfo(FPerObjectInfo *) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489120)

<a id="sym-1489176"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestructPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 198 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::DestructPerObjectInfo(FPerObjectInfo *)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489121)

<a id="sym-1489177"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AllocPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 200 · prototype

```
ObjectInfoIndexType UE::Net::Private::FDeltaCompressionBaselineManager::AllocPerObjectInfo()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489122)

<a id="sym-1489178"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FreePerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 201 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::FreePerObjectInfo(ObjectInfoIndexType Index)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489123)

<a id="sym-1489179"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 203 · prototype

```
FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfo(ObjectInfoIndexType Index)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489198)

<a id="sym-1489180"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 204 · prototype

```
const FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfo(ObjectInfoIndexType Index) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 312](symbols-1490.md#sym-1489200) · [строка 326](symbols-1490.md#sym-1489201)

<a id="sym-1489181"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 206 · prototype

```
FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfoForObject(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489200)

<a id="sym-1489182"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 207 · prototype

```
const FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfoForObject(uint32 ObjectIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1489183"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::FreeAllPerObjectInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 209 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::FreeAllPerObjectInfos()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489124)

<a id="sym-1489184"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestroyBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 211 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::DestroyBaseline(uint32 ConnId,uint32 ObjectIndex,uint32 BaselineIndex,EChangeMaskBehavior ChangeMaskBehavior)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489140)

<a id="sym-1489185"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseInternalBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 213 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseInternalBaseline(FInternalBaseline & InternalBaseline)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489130)

<a id="sym-1489186"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::AdjustBaselineCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 215 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::AdjustBaselineCount(const FPerObjectInfo * ObjectInfo,ObjectInfoIndexType ObjectInfoIndex,int16 Adjustment)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489131)

<a id="sym-1489187"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselinesForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 217 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ReleaseBaselinesForConnection(uint32 ConnId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489132)

<a id="sym-1489188"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::ConstructBaselineSharingContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 219 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::ConstructBaselineSharingContext(FBaselineSharingContext &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489134)

<a id="sym-1489189"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DestructBaselineSharingContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 220 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::DestructBaselineSharingContext(FBaselineSharingContext &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489135)

<a id="sym-1489190"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::DoesObjectSupportDeltaCompression

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 222 · prototype

```
bool UE::Net::Private::FDeltaCompressionBaselineManager::DoesObjectSupportDeltaCompression(uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489137)

<a id="sym-1489191"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetChangeMaskPointerForBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 224 · prototype

```
ChangeMaskStorageType * UE::Net::Private::FDeltaCompressionBaselineManager::GetChangeMaskPointerForBaseline(const FPerObjectInfo *,uint32 ConnId,uint32 BaselineIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489202)

<a id="sym-1489192"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetChangeMaskPointerForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 225 · prototype

```
ChangeMaskStorageType * UE::Net::Private::FDeltaCompressionBaselineManager::GetChangeMaskPointerForConnection(const FPerObjectInfo *,uint32 ConnId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489203)

<a id="sym-1489193"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::IsAllowedToCreateBaselineForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 231 · prototype

```
bool UE::Net::Private::FDeltaCompressionBaselineManager::IsAllowedToCreateBaselineForObject(uint32 ConnId,uint32 ObjectIndex,const FPerObjectInfo *,ObjectInfoIndexType InfoIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489138)

Комментарий исходника

```
Whether a new baseline may be created for this object this frame based on baseline creation throttling policies.
It's assumed that the object supports delta compression.
```

<a id="sym-1489194"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::InvalidateBaselinesDueToModifiedConditionals

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 233 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineManager::InvalidateBaselinesDueToModifiedConditionals()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489139)

<a id="sym-1489195"></a>

## UE::Net::Private::FScopedBaselineAccess::FScopedBaselineAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 270 · prototype

```
UE::Net::Private::FScopedBaselineAccess::FScopedBaselineAccess(FDeltaCompressionBaselineManager * InBaselineManager,const bool bWriteLock)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489144)

<a id="sym-1489196"></a>

## UE::Net::Private::FScopedBaselineAccess::~FScopedBaselineAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 272 · prototype

```
UE::Net::Private::FScopedBaselineAccess::~FScopedBaselineAccess()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489145)

<a id="sym-1489197"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetMaxDeltaCompressedObjectCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 279 · function

```
uint32 UE::Net::Private::FDeltaCompressionBaselineManager::GetMaxDeltaCompressedObjectCount() const
```

AST · строки 279–282

```
281 Возвращает MaxDeltaCompressedObjectCount
```

<a id="sym-1489198"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 284 · function

```
FDeltaCompressionBaselineManager::FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfo(ObjectInfoIndexType Index)
```

AST · строки 284–292

```
286 Объявляет — const SIZE_T ObjectInfoStorageIndex = Index*BytesPerObjectInfo;
288 Вызывает checkSlow(ObjectInfoStorageIndex < (uint32)ObjectInfoStorage.Num())
290 Объявляет — uint8* StoragePointer = ObjectInfoStorage.GetData() + ObjectInfoStorageIndex;
291 Возвращает reinterpret_cast<FPerObjectInfo*>(StoragePointer)
```

<a id="sym-1489199"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 294 · function

```
const FDeltaCompressionBaselineManager::FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfo(ObjectInfoIndexType Index) const
```

AST · строки 294–302

```
296 Объявляет — const SIZE_T ObjectInfoStorageIndex = Index*BytesPerObjectInfo;
298 Вызывает checkSlow(ObjectInfoStorageIndex < (uint32)ObjectInfoStorage.Num())
300 Объявляет — const uint8* StoragePointer = ObjectInfoStorage.GetData() + ObjectInfoStorageIndex;
301 Возвращает reinterpret_cast<const FPerObjectInfo*>(StoragePointer)
```

<a id="sym-1489200"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 304 · function

```
FDeltaCompressionBaselineManager::FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfoForObject(uint32 ObjectIndex)
```

AST · строки 304–316

```
306 Вызывает checkSlow(ObjectIndex != InvalidInternalNetRefIndex)
307 Вызывает checkSlow(ObjectIndex < (uint32)ObjectIndexToObjectInfoIndex.Num())
309 Объявляет — const ObjectInfoIndexType InfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
310 Если (InfoIndex != InvalidObjectInfoIndex)
312   Возвращает GetPerObjectInfo(InfoIndex)
315 Возвращает nullptr
```

<a id="sym-1489201"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 318 · function

```
const FDeltaCompressionBaselineManager::FPerObjectInfo * UE::Net::Private::FDeltaCompressionBaselineManager::GetPerObjectInfoForObject(uint32 ObjectIndex) const
```

AST · строки 318–330

```
320 Вызывает checkSlow(ObjectIndex != InvalidInternalNetRefIndex)
321 Вызывает checkSlow(ObjectIndex < (uint32)ObjectIndexToObjectInfoIndex.Num())
323 Объявляет — const ObjectInfoIndexType InfoIndex = ObjectIndexToObjectInfoIndex[ObjectIndex];
324 Если (InfoIndex != InvalidObjectInfoIndex)
326   Возвращает GetPerObjectInfo(InfoIndex)
329 Возвращает nullptr
```

<a id="sym-1489202"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetChangeMaskPointerForBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 332 · function

```
ChangeMaskStorageType * UE::Net::Private::FDeltaCompressionBaselineManager::GetChangeMaskPointerForBaseline(const FPerObjectInfo * ObjectInfo,uint32 ConnId,uint32 BaselineIndex) const
```

AST · строки 332–341

```
337 Объявляет — const uint32 ChangeMaskStride = ObjectInfo->ChangeMaskStride;
338 Объявляет — const SIZE_T BaselineChangeMaskOffset = (MaxConnectionCount + 2U*ConnId + BaselineIndex)*ChangeMaskStride;
339 Объявляет — ChangeMaskStorageType* ChangeMaskPointer = ObjectInfo->ChangeMasksForConnections + BaselineChangeMaskOffset;
340 Возвращает ChangeMaskPointer
```

<a id="sym-1489203"></a>

## UE::Net::Private::FDeltaCompressionBaselineManager::GetChangeMaskPointerForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineManager.h, строка 343 · function

```
ChangeMaskStorageType * UE::Net::Private::FDeltaCompressionBaselineManager::GetChangeMaskPointerForConnection(const FPerObjectInfo * ObjectInfo,uint32 ConnId) const
```

AST · строки 343–349

```
345 Объявляет — const uint32 ChangeMaskStride = ObjectInfo->ChangeMaskStride;
346 Объявляет — const SIZE_T ConnectionChangeMaskOffset = ConnId*ChangeMaskStride;
347 Объявляет — ChangeMaskStorageType* ChangeMaskPointer = ObjectInfo->ChangeMasksForConnections + ConnectionChangeMaskOffset;
348 Возвращает ChangeMaskPointer
```

<a id="sym-1489204"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::FDeltaCompressionBaselineStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 18 · function

```
UE::Net::Private::FDeltaCompressionBaselineStorage::FDeltaCompressionBaselineStorage()
```

AST · строки 18–21

```
20 Операция — static_assert(InvalidDeltaCompressionBaselineStateInfoIndex == 0, "This class assumes InvalidDeltaCompressionBaselineStateInfoIndex == 0");
```

<a id="sym-1489205"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::~FDeltaCompressionBaselineStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 23 · function

```
UE::Net::Private::FDeltaCompressionBaselineStorage::~FDeltaCompressionBaselineStorage()
```

AST · строки 23–26

```
25 Вызывает checkf(UsedBaselineStateInfos.IsAnyBitSet() == false, TEXT("Leak in FDeltaCompressionBaselineStorage"))
```

<a id="sym-1489206"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 28 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::Init(FDeltaCompressionBaselineStorageInitParams & InitParams)
```

AST · строки 28–33

```
30 Вызывает UsedBaselineStateInfos.Init(InitParams.MaxBaselineCount + 1U)
31 Вызывает UsedBaselineStateInfos.SetBit(InvalidDeltaCompressionBaselineStateInfoIndex)
32 Записывает в ReplicationStateStorage значение InitParams.ReplicationStateStorage
```

<a id="sym-1489207"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 35 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::Deinit()
```

Передаёт управление FreeAllBaselineStateInfos без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FreeAllBaselineStateInfos()
```

<a id="sym-1489208"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::CreateBaselineFromCurrentState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 40 · function

```
FDeltaCompressionBaselineStateInfo UE::Net::Private::FDeltaCompressionBaselineStorage::CreateBaselineFromCurrentState(uint32 ObjectIndex)
```

AST · строки 40–69

```
42 Объявляет — FDeltaCompressionBaselineStateInfo BaselineStateInfo;
44 Объявляет — const uint32 StateInfoIndex = AllocBaselineStateInfo();
45 Если (StateInfoIndex == InvalidDeltaCompressionBaselineStateInfoIndex)
47   Возвращает BaselineStateInfo
50 Объявляет — uint8* StateBuffer = ReplicationStateStorage->AllocBaseline(ObjectIndex, EReplicationStateType::CurrentSendState);
51 Если (StateBuffer == nullptr)
53   Вызывает FreeBaselineStateInfo(StateInfoIndex)
54   Возвращает BaselineStateInfo
59 Объявляет — FInternalBaselineStateInfo* InternalBaselineStateInfo = GetBaselineStateInfo(StateInfoIndex);
60 Записывает в InternalBaselineStateInfo->StateBuffer значение StateBuffer
61 Записывает в InternalBaselineStateInfo->ObjectIndex значение ObjectIndex
65 Записывает в BaselineStateInfo.StateBuffer значение StateBuffer
66 Записывает в BaselineStateInfo.StateInfoIndex значение StateInfoIndex
68 Возвращает BaselineStateInfo
```

<a id="sym-1489209"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::AddRefBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 71 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::AddRefBaseline(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

AST · строки 71–77

```
73 Вызывает UE_NET_DC_BASELINE_CHECK(UsedBaselineStateInfos.GetBit(StateInfoIndex))
75 Объявляет — FInternalBaselineStateInfo* InternalBaselineInfo = GetBaselineStateInfo(StateInfoIndex);
76 Операция — ++InternalBaselineInfo->RefCount
```

<a id="sym-1489210"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::ReleaseBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 79 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::ReleaseBaseline(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

AST · строки 79–89

```
81 Вызывает UE_NET_DC_BASELINE_CHECK(UsedBaselineStateInfos.GetBit(StateInfoIndex))
83 Объявляет — FInternalBaselineStateInfo* InternalBaselineInfo = GetBaselineStateInfo(StateInfoIndex);
84 Вызывает UE_NET_DC_BASELINE_CHECK(InternalBaselineInfo->RefCount > 0)
85 Если (--InternalBaselineInfo->RefCount == 0)
87   Вызывает FreeBaselineStateInfo(StateInfoIndex)
```

<a id="sym-1489211"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 91 · function

```
FDeltaCompressionBaselineStateInfo UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaseline(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex) const
```

AST · строки 91–102

```
93 Вызывает UE_NET_DC_BASELINE_CHECK(UsedBaselineStateInfos.GetBit(StateInfoIndex))
95 Объявляет — const FInternalBaselineStateInfo* InternalBaselineInfo = GetBaselineStateInfo(StateInfoIndex);
97 Объявляет — FDeltaCompressionBaselineStateInfo BaselineStateInfo;
98 Записывает в BaselineStateInfo.StateBuffer значение InternalBaselineInfo->StateBuffer
99 Записывает в BaselineStateInfo.StateInfoIndex значение StateInfoIndex
101 Возвращает BaselineStateInfo
```

<a id="sym-1489212"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::ReserveBaselineForCurrentState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 104 · function

```
FDeltaCompressionBaselineStateInfo UE::Net::Private::FDeltaCompressionBaselineStorage::ReserveBaselineForCurrentState(uint32 ObjectIndex)
```

AST · строки 104–133

```
106 Объявляет — FDeltaCompressionBaselineStateInfo BaselineStateInfo;
108 Объявляет — const uint32 StateInfoIndex = AllocBaselineStateInfo();
109 Если (StateInfoIndex == InvalidDeltaCompressionBaselineStateInfoIndex)
111   Возвращает BaselineStateInfo
114 Объявляет — FReplicationStateStorage::FBaselineReservation Reservation = ReplicationStateStorage->ReserveBaseline(ObjectIndex, EReplicationStateType::CurrentSendState);
115 Если (!Reservation.IsValid())
117   Вызывает FreeBaselineStateInfo(StateInfoIndex)
118   Возвращает BaselineStateInfo
123 Объявляет — FInternalBaselineStateInfo* InternalBaselineStateInfo = GetBaselineStateInfo(StateInfoIndex);
124 Записывает в InternalBaselineStateInfo->StateBuffer значение Reservation.ReservedStorage
125 Записывает в InternalBaselineStateInfo->ObjectIndex значение ObjectIndex
129 Записывает в BaselineStateInfo.StateBuffer значение const_cast<uint8*>(Reservation.BaselineBaseStorage)
130 Записывает в BaselineStateInfo.StateInfoIndex значение StateInfoIndex
132 Возвращает BaselineStateInfo
```

<a id="sym-1489213"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::OptionallyCommitAndDoReleaseBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 135 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::OptionallyCommitAndDoReleaseBaseline(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

AST · строки 135–152

```
137 Вызывает UE_NET_DC_BASELINE_CHECK(UsedBaselineStateInfos.GetBit(StateInfoIndex))
139 Объявляет — FInternalBaselineStateInfo* InternalBaselineInfo = GetBaselineStateInfo(StateInfoIndex);
140 Вызывает UE_NET_DC_BASELINE_CHECK(InternalBaselineInfo->RefCount > 0)
141 Если (--InternalBaselineInfo->RefCount == 0)
143   Вызывает ReplicationStateStorage->CancelBaselineReservation(InternalBaselineInfo->ObjectIndex, InternalBaselineInfo->StateBuffer)
144   Записывает в InternalBaselineInfo->StateBuffer значение nullptr
146   Вызывает FreeBaselineStateInfo(StateInfoIndex)
148 Иначе
150   Вызывает ReplicationStateStorage->CommitBaselineReservation(InternalBaselineInfo->ObjectIndex, InternalBaselineInfo->StateBuffer, EReplicationStateType::CurrentSendState)
```

<a id="sym-1489214"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineReservationForCurrentState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 154 · function

```
FDeltaCompressionBaselineStateInfo UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineReservationForCurrentState(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

AST · строки 154–166

```
156 Вызывает UE_NET_DC_BASELINE_CHECK(UsedBaselineStateInfos.GetBit(StateInfoIndex))
158 Объявляет — FInternalBaselineStateInfo* InternalBaselineInfo = GetBaselineStateInfo(StateInfoIndex);
159 Вызывает UE_NET_DC_BASELINE_CHECK(InternalBaselineInfo->RefCount > 0)
161 Объявляет — FDeltaCompressionBaselineStateInfo BaselineStateInfo;
162 Записывает в BaselineStateInfo.StateBuffer значение const_cast<uint8*>(ReplicationStateStorage->GetState(InternalBaselineInfo->ObjectIndex, EReplicationStateType::CurrentSendState))
163 Записывает в BaselineStateInfo.StateInfoIndex значение StateInfoIndex
165 Возвращает BaselineStateInfo
```

<a id="sym-1489215"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::ConstructBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 168 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::ConstructBaselineStateInfo(FInternalBaselineStateInfo * BaselineStateInfo) const
```

AST · строки 168–171

```
170 Записывает в *BaselineStateInfo значение FInternalBaselineStateInfo()
```

<a id="sym-1489216"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::DestructBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 173 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::DestructBaselineStateInfo(FInternalBaselineStateInfo * BaselineStateInfo)
```

AST · строки 173–179

```
175 Если (BaselineStateInfo->StateBuffer != nullptr)
177   Вызывает ReplicationStateStorage->FreeBaseline(BaselineStateInfo->ObjectIndex, BaselineStateInfo->StateBuffer)
```

<a id="sym-1489217"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::AllocBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 181 · function

```
DeltaCompressionBaselineStateInfoIndexType UE::Net::Private::FDeltaCompressionBaselineStorage::AllocBaselineStateInfo()
```

AST · строки 181–201

```
183 Объявляет — const uint32 StateInfoIndex = UsedBaselineStateInfos.FindFirstZero();
184 Если (StateInfoIndex != FNetBitArray::InvalidIndex)
186   Если (StateInfoIndex >= uint32(BaselineStateInfos.Num()))
188     Вызывает BaselineStateInfos.Add(BaselineStateInfoGrowCount)
189     Вызывает UE_NET_DC_BASELINE_CHECK(StateInfoIndex < uint32(BaselineStateInfos.Num()))
192   Объявляет — FInternalBaselineStateInfo& BaselineStateInfo = BaselineStateInfos[StateInfoIndex];
193   Вызывает ConstructBaselineStateInfo(&BaselineStateInfo)
195   Вызывает UsedBaselineStateInfos.SetBit(StateInfoIndex)
197   Возвращает StateInfoIndex
200 Возвращает InvalidDeltaCompressionBaselineStateInfoIndex
```

<a id="sym-1489218"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::FreeBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 203 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::FreeBaselineStateInfo(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

AST · строки 203–211

```
205 Вызывает UE_NET_DC_BASELINE_CHECK(UsedBaselineStateInfos.GetBit(StateInfoIndex))
207 Вызывает UsedBaselineStateInfos.ClearBit(StateInfoIndex)
209 Объявляет — FInternalBaselineStateInfo* BaselineStateInfo = GetBaselineStateInfo(StateInfoIndex);
210 Вызывает DestructBaselineStateInfo(BaselineStateInfo)
```

<a id="sym-1489219"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::FreeAllBaselineStateInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 213 · function

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::FreeAllBaselineStateInfos()
```

AST · строки 213–224

```
215 Объявляет — auto DestructStateInfo = [this](uint32 StateInfoIndex) { FInternalBaselineStateInfo* ObjectInfo = GetBaselineStateInfo(StateInfoIndex); DestructBaselineStateInfo(ObjectInfo); };
221 Вызывает UsedBaselineStateInfos.ClearBit(InvalidDeltaCompressionBaselineStateInfoIndex)
222 Вызывает UsedBaselineStateInfos.ForAllSetBits(DestructStateInfo)
223 Вызывает UsedBaselineStateInfos.ClearAllBits()
```

<a id="sym-1489220"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::FreeAllBaselineStateInfos::__anon327cf0420102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.cpp, строка 216 · function

```
UE::Net::Private::FDeltaCompressionBaselineStorage::FreeAllBaselineStateInfos::__anon327cf0420102(uint32 StateInfoIndex)
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [this]
217 Объявляет — FInternalBaselineStateInfo* ObjectInfo = GetBaselineStateInfo(StateInfoIndex);
218 Вызывает DestructBaselineStateInfo(ObjectInfo)
```

<a id="sym-1489221"></a>

## UE::Net::Private::FDeltaCompressionBaselineStateInfo::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 31 · function

```
bool UE::Net::Private::FDeltaCompressionBaselineStateInfo::IsValid() const
```

Результат определяет оператор != для левого операнда StateBuffer и правого операнда nullptr.

AST · строки 31–31

```
31 Возвращает StateBuffer != nullptr
```

<a id="sym-1489222"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::FDeltaCompressionBaselineStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 41 · prototype

```
UE::Net::Private::FDeltaCompressionBaselineStorage::FDeltaCompressionBaselineStorage()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489204)

<a id="sym-1489223"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::~FDeltaCompressionBaselineStorage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 42 · prototype

```
UE::Net::Private::FDeltaCompressionBaselineStorage::~FDeltaCompressionBaselineStorage()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489205)

<a id="sym-1489224"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 44 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::Init(FDeltaCompressionBaselineStorageInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489206)

<a id="sym-1489225"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 45 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::Deinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489207)

<a id="sym-1489226"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::CreateBaselineFromCurrentState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 47 · prototype

```
FDeltaCompressionBaselineStateInfo UE::Net::Private::FDeltaCompressionBaselineStorage::CreateBaselineFromCurrentState(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489208)

<a id="sym-1489227"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::AddRefBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 48 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::AddRefBaseline(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489209)

<a id="sym-1489228"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::ReleaseBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 49 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::ReleaseBaseline(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489210)

<a id="sym-1489229"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 51 · prototype

```
FDeltaCompressionBaselineStateInfo UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaseline(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489211)

Комментарий исходника

```
GetBaseline requires the StateInfoIndex to point to a created baseline, not one that is just reserved.
```

<a id="sym-1489230"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::ReserveBaselineForCurrentState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 59 · prototype

```
FDeltaCompressionBaselineStateInfo UE::Net::Private::FDeltaCompressionBaselineStorage::ReserveBaselineForCurrentState(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489212)

Комментарий исходника

```
Reserves a baseline for the current state. The returned info will contain a pointer to the current state.
OptionallyCommitAndReleaseBaseline needs to be called later which will clone the current state if there are
references after decrementing the ref count. AddRefBaseline and ReleaseBaseline may be called in between
the first call to ReserveBaselineForCurrentState and a call to OptionallyCommitAndDoReleaseBaseline.
```

<a id="sym-1489231"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::OptionallyCommitAndDoReleaseBaseline

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 61 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::OptionallyCommitAndDoReleaseBaseline(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489213)

Комментарий исходника

```
Decrements the ref count on the baseline and frees associated storage if it's zero and clones the current state if it's still referenced.
```

<a id="sym-1489232"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineReservationForCurrentState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 63 · prototype

```
FDeltaCompressionBaselineStateInfo UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineReservationForCurrentState(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489214)

Комментарий исходника

```
When you want to retrieve the info for a reserved baseline when GetBaseline() cannot be used.
```

<a id="sym-1489233"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::ConstructBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 79 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::ConstructBaselineStateInfo(FInternalBaselineStateInfo * BaselineStateInfo) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489215)

<a id="sym-1489234"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::DestructBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 80 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::DestructBaselineStateInfo(FInternalBaselineStateInfo * BaselineStateInfo)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489216)

<a id="sym-1489235"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::AllocBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 82 · prototype

```
DeltaCompressionBaselineStateInfoIndexType UE::Net::Private::FDeltaCompressionBaselineStorage::AllocBaselineStateInfo()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489217)

<a id="sym-1489236"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::FreeBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 83 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::FreeBaselineStateInfo(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489218)

<a id="sym-1489237"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::FreeAllBaselineStateInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 84 · prototype

```
void UE::Net::Private::FDeltaCompressionBaselineStorage::FreeAllBaselineStateInfos()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489219)

<a id="sym-1489238"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 86 · prototype

```
FInternalBaselineStateInfo * UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineStateInfo(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1489239"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 87 · prototype

```
const FInternalBaselineStateInfo * UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineStateInfo(DeltaCompressionBaselineStateInfoIndexType StateInfoIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1489240"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 95 · function

```
FDeltaCompressionBaselineStorage::FInternalBaselineStateInfo * UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineStateInfo(uint32 StateInfoIndex)
```

AST · строки 95–98

```
97 Возвращает &BaselineStateInfos[StateInfoIndex]
```

<a id="sym-1489241"></a>

## UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineStateInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DeltaCompression/DeltaCompressionBaselineStorage.h, строка 100 · function

```
const FDeltaCompressionBaselineStorage::FInternalBaselineStateInfo * UE::Net::Private::FDeltaCompressionBaselineStorage::GetBaselineStateInfo(uint32 StateInfoIndex) const
```

AST · строки 100–103

```
102 Возвращает &BaselineStateInfos[StateInfoIndex]
```

<a id="sym-1489242"></a>

## UE::Net::Private::CallLegacyFunctionForEachOwner

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 53 · function

```
void UE::Net::Private::CallLegacyFunctionForEachOwner(const FDequantizeAndApplyHelper::FContext & Context,T && Functor)
```

AST · строки 53–66

```
55 Если (Context.OwnerCollector)
57   Перебор — for (UObject* Object : MakeArrayView(Context.OwnerCollector->GetOwners(), Context.OwnerCollector->GetOwnerCount()))
59     Вызывает LLM_SCOPE_BYNAME(TEXT("UObject/NetworkReceive"))
60     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Object->GetPackage(), ELLMTagSet::Assets)
61     Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(Object->GetClass(), ELLMTagSet::AssetClasses)
62     Вызывает UE_TRACE_METADATA_SCOPE_ASSET(Object, Object->GetClass())
63     Вызывает Functor(Object)
```

<a id="sym-1489243"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::Initialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 68 · function

```
FDequantizeAndApplyHelper::FContext * UE::Net::Private::FDequantizeAndApplyHelper::Initialize(FNetSerializationContext & NetSerializationContext,const FDequantizeAndApplyParameters & Parameters)
```

AST · строки 68–199

```
70 Вызывает IRIS_PROFILER_SCOPE(FDequantizeAndApplyHelper_Init)
72 Объявляет — FMemStackBase& Allocator = *Parameters.Allocator;
75 Объявляет — FContext* Context = new (Allocator, MEM_Zeroed) FContext;
77 Вызывает checkSlow(Context)
79 Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = Parameters.InstanceProtocol;
80 Объявляет — const FReplicationProtocol* Protocol = Parameters.Protocol;
81 Объявляет — const uint32* UnresolvedChangeMaskData = Parameters.UnresolvedReferencesChangeMaskData;
84 Объявляет — FContext::FStateData* CachedStateData = new (Allocator, MEM_Zeroed) FContext::FStateData[Protocol->ReplicationStateCount];
85 Объявляет — uint32 CachedStateCount = 0U;
87 Объявляет — const FReplicationStateDescriptor** ReplicationStateDescriptors = Protocol->ReplicationStateDescriptors;
88 Объявляет — FReplicationFragment* const * Fragments = InstanceProtocol->Fragments;
91 Объявляет — const uint8* CurrentInternalStateBuffer = Parameters.SrcObjectStateBuffer;
94 Объявляет — FNetBitStreamReader ChangeMaskReader;
95 Вызывает ChangeMaskReader.InitBits(Parameters.ChangeMaskData, Protocol->ChangeMaskBitCount)
96 Объявляет — uint32 CurrentChangeMaskBitOffset = 0;
98 Цикл — for (uint32 StateIt = 0, StateEndIt = Protocol->ReplicationStateCount; StateIt != StateEndIt; ++StateIt)
100   Объявляет — const FReplicationStateDescriptor* CurrentDescriptor = ReplicationStateDescriptors[StateIt];
102   Записывает в CurrentInternalStateBuffer значение Align(CurrentInternalStateBuffer, CurrentDescriptor->InternalAlignment)
104   Объявляет — const uint32 ChangeMaskBitCount = CurrentDescriptor->ChangeMaskBitCount;
107   Объявляет — FNetBitArrayView::StorageWordType* ChangeMaskStorage = new (Allocator) FNetBitArrayView::StorageWordType[FNetBitArrayView::CalculateRequiredWordCount(ChangeMaskBitCount)];
108   Объявляет — FNetBitArrayView ChangeMask(ChangeMaskStorage, ChangeMaskBitCount, FNetBitArrayView::NoResetNoValidate);
109   Вызывает ChangeMask.ClearPaddingBits()
110   Вызывает ChangeMaskReader.ReadBitStream(ChangeMaskStorage, ChangeMaskBitCount)
113   Объявляет — const bool bIsInitState = NetSerializationContext.IsInitState() && CurrentDescriptor->IsInitState();
114   Объявляет — const bool bShouldDequantizeState = ChangeMask.IsAnyBitSet() || bIsInitState;
115   Если (bShouldDequantizeState)
117     Объявляет — FContext::FStateData& StateData = CachedStateData[CachedStateCount];
118     Записывает в StateData.Descriptor значение CurrentDescriptor
119     Записывает в StateData.Fragment значение Fragments[StateIt]
120     Записывает в StateData.FragmentTraits значение StateData.Fragment->GetTraits()
123     Если (!EnumHasAnyFlags(StateData.Fragment->GetTraits(), EReplicationFragmentTraits::HasPersistentTargetStateBuffer))
126       Объявляет — uint8* StateBuffer = (uint8*)Allocator.Alloc(CurrentDescriptor->ExternalSize, CurrentDescriptor->ExternalAlignment);
127       Вызывает CurrentDescriptor->ConstructReplicationState(StateBuffer, CurrentDescriptor)
130       Объявляет — FNetBitArrayView DestChangeMask = Private::GetMemberChangeMask(StateBuffer, CurrentDescriptor);
131       Вызывает DestChangeMask.Copy(ChangeMask)
134       Объявляет — const bool bUseFullDequantizeAndApply = bIsInitState || bCVarForceFullDequantizeAndApply || !EnumHasAnyFlags(StateData.Fragment->GetTraits(), EReplicationFragmentTraits::SupportsPartialDequantizedState);
135       Если (bUseFullDequantizeAndApply)
137         Вызывает FReplicationStateOperations::Dequantize(NetSerializationContext, StateBuffer, (uint8*)CurrentInternalStateBuffer, CurrentDescriptor)
139       Иначе
141         Вызывает NetSerializationContext.SetChangeMask(&ChangeMask)
142         Вызывает FReplicationStateOperations::DequantizeWithMask(NetSerializationContext, ChangeMask, 0U, StateBuffer, (uint8*)CurrentInternalStateBuffer, CurrentDescriptor)
145       Записывает в StateData.StateBufferData.ExternalStateBuffer значение StateBuffer
147     Иначе
149       Записывает в StateData.StateBufferData.ChangeMaskData значение ChangeMaskStorage
150       Записывает в StateData.StateBufferData.RawStateBuffer значение CurrentInternalStateBuffer
154     Объявляет — bool bHasUnresolvableReferences = false;
155     Объявляет — bool bMightHaveUnresolvableInitReferences = false;
156     Если (CurrentDescriptor->HasObjectReference())
158       Если (UnresolvedChangeMaskData)
160         Объявляет — const FNetBitArrayView UnresolvedChangeMask = MakeNetBitArrayView(UnresolvedChangeMaskData, Protocol->ChangeMaskBitCount);
161         Записывает в bHasUnresolvableReferences значение UnresolvedChangeMask.IsAnyBitSet(CurrentChangeMaskBitOffset, CurrentDescriptor->ChangeMaskBitCount)
163       Записывает в bMightHaveUnresolvableInitReferences значение Parameters.bHasUnresolvedInitReferences && NetSerializationContext.IsInitState() && CurrentDescriptor->IsInitState()
166     Записывает в StateData.bHasUnresolvableReferences значение bHasUnresolvableReferences
167     Записывает в StateData.bMightHaveUnresolvableInitReferences значение bMightHaveUnresolvableInitReferences
169     Операция — ++CachedStateCount
172   Обновляет CurrentInternalStateBuffer операцией += с CurrentDescriptor->InternalSize
173   Обновляет CurrentChangeMaskBitOffset операцией += с CurrentDescriptor->ChangeMaskBitCount
176 Записывает в Context->CachedStateData значение CachedStateData
177 Записывает в Context->CachedStateCount значение CachedStateCount
178 Записывает в Context->UnresolvedReferencesChangeMaskData значение Parameters.UnresolvedReferencesChangeMaskData
179 Записывает в Context->bNeedsLegacyCallbacks значение EnumHasAnyFlags(InstanceProtocol->InstanceTraits, EReplicationInstanceProtocolTraits::NeedsLegacyCallbacks)
180 Записывает в Context->bIsInitialState значение NetSerializationContext.IsInitState()
183 Если (Context->bNeedsLegacyCallbacks)
186   Объявляет — UObject** Owners = (UObject**)Allocator.Alloc(InstanceProtocol->FragmentCount * sizeof(UObject*), alignof(UObject*));
187   Записывает в Context->OwnerCollector значение new (Allocator) FReplicationStateOwnerCollector(Owners, InstanceProtocol->FragmentCount)
189   Перебор — for (const FContext::FStateData& StateData : MakeArrayView(CachedStateData, CachedStateCount))
191     Если (EnumHasAnyFlags(StateData.Fragment->GetTraits(), EReplicationFragmentTraits::NeedsLegacyCallbacks))
193       Вызывает StateData.Fragment->CollectOwner(Context->OwnerCollector)
198 Возвращает Context
```

<a id="sym-1489244"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::Deinitialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 201 · function

```
void UE::Net::Private::FDequantizeAndApplyHelper::Deinitialize(FDequantizeAndApplyHelper::FContext * Context)
```

AST · строки 201–214

```
203 Если (Context)
205   Перебор — for (const FContext::FStateData& StateData : MakeArrayView(Context->CachedStateData, Context->CachedStateCount))
208     Если (!EnumHasAnyFlags(StateData.FragmentTraits, EReplicationFragmentTraits::HasPersistentTargetStateBuffer))
210       Вызывает StateData.Descriptor->DestructReplicationState(StateData.StateBufferData.ExternalStateBuffer, StateData.Descriptor)
```

<a id="sym-1489245"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyPreApplyFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 216 · function

```
void UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyPreApplyFunction(FContext * Context,FNetSerializationContext & NetSerializationContext)
```

AST · строки 216–238

```
218 Вызывает IRIS_PROFILER_SCOPE(FDequantizeAndApplyHelper_Apply)
220 Вызывает checkSlow(Context)
223 Вызывает CallLegacyFunctionForEachOwner(*Context, [](UObject* Object) { Object->PreNetReceive(); })
226 Перебор — for (const FContext::FStateData& StateData : MakeArrayView(Context->CachedStateData, Context->CachedStateCount))
228   Объявляет — FReplicationStateApplyContext SetStateContext;
229   Записывает в SetStateContext.NetSerializationContext значение &NetSerializationContext
230   Записывает в SetStateContext.Descriptor значение StateData.Descriptor
231   Записывает в SetStateContext.StateBufferData значение StateData.StateBufferData
232   Записывает в SetStateContext.bIsInit значение Context->bIsInitialState
233   Записывает в SetStateContext.bHasUnresolvableReferences значение StateData.bHasUnresolvableReferences
234   Записывает в SetStateContext.bMightHaveUnresolvableInitReferences значение StateData.bMightHaveUnresolvableInitReferences
236   Вызывает StateData.Fragment->ApplyReplicatedState(SetStateContext)
```

<a id="sym-1489246"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyPreApplyFunction::__anon5283a1360102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 223 · function

```
UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyPreApplyFunction::__anon5283a1360102(UObject* Object)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — []
223 Вызывает Object->PreNetReceive()
```

<a id="sym-1489247"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyFunctions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 240 · function

```
void UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyFunctions(FContext * Context,FNetSerializationContext & NetSerializationContext)
```

AST · строки 240–246

```
242 Вызывает IRIS_PROFILER_SCOPE(FDequantizeAndApplyHelper_ApplyAndCallLegacyFunctions)
244 Вызывает ApplyAndCallLegacyPreApplyFunction(Context, NetSerializationContext)
245 Вызывает CallLegacyPostApplyFunctions(Context, NetSerializationContext)
```

<a id="sym-1489248"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::CallLegacyPostApplyFunctions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 248 · function

```
void UE::Net::Private::FDequantizeAndApplyHelper::CallLegacyPostApplyFunctions(FContext * Context,FNetSerializationContext & NetSerializationContext)
```

AST · строки 248–282

```
250 Вызывает IRIS_PROFILER_SCOPE(FDequantizeAndApplyHelper_CallLegacyPostApplyFunctions)
251 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RepNotifies)
253 Вызывает checkSlow(Context)
256 Вызывает CallLegacyFunctionForEachOwner(*Context, [](UObject* Object) { Object->PostNetReceive(); })
259 Если (NetSerializationContext.GetInternalContext()->bAllowExecuteRepNotify)
261   Если (Context->bNeedsLegacyCallbacks)
264     Перебор — for (const FContext::FStateData& StateData : MakeArrayView(Context->CachedStateData, Context->CachedStateCount))
266       Если (EnumHasAnyFlags(StateData.Fragment->GetTraits(), EReplicationFragmentTraits::HasRepNotifies))
268         Объявляет — FReplicationStateApplyContext SetStateContext;
269         Записывает в SetStateContext.NetSerializationContext значение &NetSerializationContext
270         Записывает в SetStateContext.Descriptor значение StateData.Descriptor
271         Записывает в SetStateContext.StateBufferData значение StateData.StateBufferData
272         Записывает в SetStateContext.bIsInit значение Context->bIsInitialState
274         Вызывает StateData.Fragment->CallRepNotifies(SetStateContext)
281 Вызывает CallLegacyFunctionForEachOwner(*Context, [](UObject* Object) { Object->PostRepNotifies(); })
```

<a id="sym-1489249"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::CallLegacyPostApplyFunctions::__anon5283a1360202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 256 · function

```
UE::Net::Private::FDequantizeAndApplyHelper::CallLegacyPostApplyFunctions::__anon5283a1360202(UObject* Object)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — []
256 Вызывает Object->PostNetReceive()
```

<a id="sym-1489250"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::CallLegacyPostApplyFunctions::__anon5283a1360302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.cpp, строка 281 · function

```
UE::Net::Private::FDequantizeAndApplyHelper::CallLegacyPostApplyFunctions::__anon5283a1360302(UObject* Object)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — []
281 Вызывает Object->PostRepNotifies()
```

<a id="sym-1489251"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::Initialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.h, строка 35 · prototype

```
FContext * UE::Net::Private::FDequantizeAndApplyHelper::Initialize(FNetSerializationContext & NetSerializationContext,const FDequantizeAndApplyParameters & Parameters)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489243)

<a id="sym-1489252"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyFunctions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.h, строка 36 · prototype

```
void UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyFunctions(FContext * Context,FNetSerializationContext & NetSerializationContext)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489247)

<a id="sym-1489253"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::CallLegacyPostApplyFunctions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.h, строка 37 · prototype

```
void UE::Net::Private::FDequantizeAndApplyHelper::CallLegacyPostApplyFunctions(FContext * Context,FNetSerializationContext & NetSerializationContext)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489248)

<a id="sym-1489254"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyPreApplyFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.h, строка 38 · prototype

```
void UE::Net::Private::FDequantizeAndApplyHelper::ApplyAndCallLegacyPreApplyFunction(FContext * Context,FNetSerializationContext & NetSerializationContext)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489245)

<a id="sym-1489255"></a>

## UE::Net::Private::FDequantizeAndApplyHelper::Deinitialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DequantizeAndApplyHelper.h, строка 39 · prototype

```
void UE::Net::Private::FDequantizeAndApplyHelper::Deinitialize(FContext * Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1489256"></a>

## UE::Net::Private::FDirtyNetObjectTracker::FDirtyNetObjectTracker

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 19 · function

```
UE::Net::Private::FDirtyNetObjectTracker::FDirtyNetObjectTracker()
```

AST · строки 19–22

```
20 Инициализирует — : ReplicationSystemId(InvalidReplicationSystemId)
21 Пустое тело функции.
```

<a id="sym-1489257"></a>

## UE::Net::Private::FDirtyNetObjectTracker::~FDirtyNetObjectTracker

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 24 · function

```
UE::Net::Private::FDirtyNetObjectTracker::~FDirtyNetObjectTracker()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1489258"></a>

## UE::Net::Private::FDirtyNetObjectTracker::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 28 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::Init(const FDirtyNetObjectTrackerInitParams & Params)
```

AST · строки 28–46

```
30 Вызывает check(Params.NetRefHandleManager != nullptr)
32 Записывает в NetRefHandleManager значение Params.NetRefHandleManager
33 Записывает в ReplicationSystemId значение Params.ReplicationSystemId
35 Записывает в NetObjectIdCount значение Params.MaxInternalNetRefIndex
37 Записывает в GlobalDirtyTrackerPollHandle значение FGlobalDirtyNetObjectTracker::CreatePoller(FGlobalDirtyNetObjectTracker::FPreResetDelegate::CreateRaw(this, &FDirtyNetObjectTracker::ApplyGlobalDirtyObjectList))
39 Вызывает SetNetObjectListsSize(Params.MaxInternalNetRefIndex)
41 Вызывает NetRefHandleManager->GetOnMaxInternalNetRefIndexIncreasedDelegate().AddRaw(this, &FDirtyNetObjectTracker::OnMaxInternalNetRefIndexIncreased)
43 Вызывает AllowExternalAccess()
45 Вызывает UE_LOGF(LogIrisDirtyTracker, Log, "FDirtyNetObjectTracker::Init[%u]: CurrentMaxSize: %u", ReplicationSystemId, NetObjectIdCount)
```

<a id="sym-1489259"></a>

## UE::Net::Private::FDirtyNetObjectTracker::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 48 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::Deinit()
```

AST · строки 48–53

```
50 Вызывает NetRefHandleManager->GetOnMaxInternalNetRefIndexIncreasedDelegate().RemoveAll(this)
51 Вызывает GlobalDirtyTrackerPollHandle.Destroy()
52 Записывает в bShouldResetPolledGlobalDirtyTracker значение false
```

<a id="sym-1489260"></a>

## UE::Net::Private::FDirtyNetObjectTracker::SetNetObjectListsSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 55 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::SetNetObjectListsSize(FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 55–60

```
57 Вызывает AccumulatedDirtyNetObjects.SetNumBits(NewMaxInternalIndex)
58 Вызывает ForceNetUpdateObjects.SetNumBits(NewMaxInternalIndex)
59 Вызывает DirtyNetObjects.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-1489261"></a>

## UE::Net::Private::FDirtyNetObjectTracker::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 62 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 62–66

```
64 Вызывает SetNetObjectListsSize(NewMaxInternalIndex)
65 Записывает в NetObjectIdCount значение NewMaxInternalIndex
```

<a id="sym-1489262"></a>

## UE::Net::Private::FDirtyNetObjectTracker::MarkPushbasedPropertiesDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 68 · function

```
bool UE::Net::Private::FDirtyNetObjectTracker::MarkPushbasedPropertiesDirty(FInternalNetRefIndex ObjectIndex,uint16 OwnerIndex,const FNetBitArrayView & DirtyProperties)
```

AST · строки 68–153

```
70 Объявляет — bool bShouldMarkObjectDirty = false;
73 Если (!ensure(OwnerIndex == 0U))
75   Возвращает false
78 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
79 Объявляет — const FReplicationProtocol* Protocol = ReplicatedObjectData.Protocol;
80 Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ReplicatedObjectData.InstanceProtocol;
83 Если (!InstanceProtocol || !NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex))
85   Возвращает false
88 Если (Protocol->PushModelOwnerCount == 0U)
90   Возвращает false
93 Если (Protocol->PushModelOwnerCount > 1U)
95   Вызывает UE_LOGF(LogIris, Error, "Failed to mark dirty due to too many pushmodel state owners ObjectIndex %d", ObjectIndex)
96   Возвращает false
99 Объявляет — const FNetRefHandleManager* LocalNetRefHandleManager = NetRefHandleManager;
100 Вызывает DirtyProperties.ForAllSetBits([ObjectIndex, OwnerIndex, LocalNetRefHandleManager, &Protocol, &InstanceProtocol, &bShouldMarkObjectDirty](uint32 RepIndex) { // Dynamic part const FReplicationProtocol::FRepIndexToFragmentIndexTable& FragmentIndexTable = Protocol->PushModelOwnerRepIndexToFragmentIndexTable[OwnerIndex]; if (RepIndex >= FragmentIndexTable.NumEntries) { UE_LOGF(LogIris, Verbose, "Trying to mark invalid property dirty (Could be a disabled property). Invalid memberindex %ls : RepIndex [%d][%d]", *LocalNetRefHandleManager->PrintObjectFromIndex(ObjectIndex), OwnerIndex, RepIndex); return; } const FReplicationProtocol::FRepIndexToFragmentIndex FragmentIndex = FragmentIndexTable.RepIndexToFragmentIndex[RepIndex]; if (FragmentIndex.FragmentIndex == FReplicationProtocol::FRepIndexToFragmentIndex::InvalidEntry) { return; } const FReplicationInstanceProtocol::FFragmentData& Fragment = InstanceProtocol->FragmentData[FragmentIndex.FragmentIndex]; const FReplicationStateDescriptor* StateDescriptor = Protocol->ReplicationStateDescriptors[FragmentIndex.FragmentIndex]; // Does this state contain this property? const FReplicationStateMemberRepIndexToMemberIndexDescriptor& RepIndexToMemberIndexDescriptor = StateDescriptor->MemberRepIndexToMemberIndexDescriptors[RepIndex]; if (RepIndexToMemberIndexDescriptor.MemberIndex == FReplicationStateMemberRepIndexToMemberIndexDescriptor::InvalidEntry) { UE_LOGF(LogIris, Verbose, "Trying to mark not existing property dirty. Invalid memberindex %ls : RepIndex [%d][%d]", *LocalNetRefHandleManager->PrintObjectFromIndex(ObjectIndex), OwnerIndex, RepIndex); return; } // Skip custom conditionals { const EReplicationStateTraits Traits = StateDescriptor->Traits; if (EnumHasAnyFlags(Traits, EReplicationStateTraits::HasLifetimeConditionals)) { const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskInfo = StateDescriptor->MemberChangeMaskDescriptors[RepIndexToMemberIndexDescriptor.MemberIndex]; if (ChangeMaskInfo.BitCount > 0) { FNetBitArrayView MemberConditionalChangeMask = Private::GetMemberConditionalChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor); if (!MemberConditionalChangeMask.GetBit(ChangeMaskInfo.BitOffset)) { return; } } } } // Mark dirty FNetBitArrayView DirtyMembersForPolling = GetMemberPollMask(Fragment.ExternalSrcBuffer, StateDescriptor); DirtyMembersForPolling.SetBit(RepIndexToMemberIndexDescriptor.MemberIndex); bShouldMarkObjectDirty |= true; } )
152 Возвращает bShouldMarkObjectDirty
```

<a id="sym-1489263"></a>

## UE::Net::Private::FDirtyNetObjectTracker::MarkPushbasedPropertiesDirty::__anond000a2390102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 101 · function

```
UE::Net::Private::FDirtyNetObjectTracker::MarkPushbasedPropertiesDirty::__anond000a2390102(uint32 RepIndex)
```

Лямбда AST · строки 101–149

```
100 Захват лямбды — [ObjectIndex, OwnerIndex, LocalNetRefHandleManager, &Protocol, &InstanceProtocol, &bShouldMarkObjectDirty]
103 Объявляет — const FReplicationProtocol::FRepIndexToFragmentIndexTable& FragmentIndexTable = Protocol->PushModelOwnerRepIndexToFragmentIndexTable[OwnerIndex];
104 Если (RepIndex >= FragmentIndexTable.NumEntries)
106   Вызывает UE_LOGF(LogIris, Verbose, "Trying to mark invalid property dirty (Could be a disabled property). Invalid memberindex %ls : RepIndex [%d][%d]", *LocalNetRefHandleManager->PrintObjectFromIndex(ObjectIndex), OwnerIndex, RepIndex)
107   Завершает вызов без значения
109 Объявляет — const FReplicationProtocol::FRepIndexToFragmentIndex FragmentIndex = FragmentIndexTable.RepIndexToFragmentIndex[RepIndex];
111 Если (FragmentIndex.FragmentIndex == FReplicationProtocol::FRepIndexToFragmentIndex::InvalidEntry)
113   Завершает вызов без значения
116 Объявляет — const FReplicationInstanceProtocol::FFragmentData& Fragment = InstanceProtocol->FragmentData[FragmentIndex.FragmentIndex];
117 Объявляет — const FReplicationStateDescriptor* StateDescriptor = Protocol->ReplicationStateDescriptors[FragmentIndex.FragmentIndex];
120 Объявляет — const FReplicationStateMemberRepIndexToMemberIndexDescriptor& RepIndexToMemberIndexDescriptor = StateDescriptor->MemberRepIndexToMemberIndexDescriptors[RepIndex];
121 Если (RepIndexToMemberIndexDescriptor.MemberIndex == FReplicationStateMemberRepIndexToMemberIndexDescriptor::InvalidEntry)
123   Вызывает UE_LOGF(LogIris, Verbose, "Trying to mark not existing property dirty. Invalid memberindex %ls : RepIndex [%d][%d]", *LocalNetRefHandleManager->PrintObjectFromIndex(ObjectIndex), OwnerIndex, RepIndex)
124   Завершает вызов без значения
129 Объявляет — const EReplicationStateTraits Traits = StateDescriptor->Traits;
130 Если (EnumHasAnyFlags(Traits, EReplicationStateTraits::HasLifetimeConditionals))
132   Объявляет — const FReplicationStateMemberChangeMaskDescriptor& ChangeMaskInfo = StateDescriptor->MemberChangeMaskDescriptors[RepIndexToMemberIndexDescriptor.MemberIndex];
134   Если (ChangeMaskInfo.BitCount > 0)
136     Объявляет — FNetBitArrayView MemberConditionalChangeMask = Private::GetMemberConditionalChangeMask(Fragment.ExternalSrcBuffer, StateDescriptor);
137     Если (!MemberConditionalChangeMask.GetBit(ChangeMaskInfo.BitOffset))
139       Завершает вызов без значения
146 Объявляет — FNetBitArrayView DirtyMembersForPolling = GetMemberPollMask(Fragment.ExternalSrcBuffer, StateDescriptor);
147 Вызывает DirtyMembersForPolling.SetBit(RepIndexToMemberIndexDescriptor.MemberIndex)
148 Обновляет bShouldMarkObjectDirty операцией |= с true
```

<a id="sym-1489264"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ApplyGlobalDirtyObjectList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 155 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::ApplyGlobalDirtyObjectList()
```

AST · строки 155–206

```
157 Если (FGlobalDirtyNetObjectTracker::IsUsingPerPropertyDirtyTracking())
159   Если (UReplicationSystem* ReplicationSystem = GetReplicationSystem(ReplicationSystemId))
161     Объявляет — FReplicationConditionals& Conditionals = ReplicationSystem->GetReplicationSystemInternal()->GetConditionals();
163     Объявляет — const FGlobalDirtyNetObjectTracker::FDirtyHandleAndPropertyMap& GlobalDirtyNetObjects = FGlobalDirtyNetObjectTracker::GetDirtyNetObjectsAndProperties(GlobalDirtyTrackerPollHandle);
164     Перебор — for (const FGlobalDirtyNetObjectTracker::FDirtyHandleAndPropertyMap::ElementType& Element : GlobalDirtyNetObjects)
166       Объявляет — const FNetHandle NetHandle = Element.Key;
168       Объявляет — const FInternalNetRefIndex NetObjectIndex = NetRefHandleManager->GetInternalIndexFromNetHandle(NetHandle);
169       Если (NetObjectIndex != InvalidInternalNetRefIndex)
172         Объявляет — const FGlobalDirtyNetObjectTracker::FDirtyPropertyStorage& DirtyPropertyData = Element.Value;
173         Если (DirtyPropertyData.Num())
175           Объявляет — const uint32 BitCount = DirtyPropertyData.Num() * sizeof(FGlobalDirtyNetObjectTracker::FDirtyPropertyStorage::ElementType) * 8U;
176           Объявляет — constexpr uint32 OwnerIndex = 0U;
178           Объявляет — FNetBitArrayView DirtyRepIndices = MakeNetBitArrayView(DirtyPropertyData.GetData(), BitCount, FNetBitArrayView::NoResetNoValidate);
179           Если (const bool bShouldMarkObjectDirty = MarkPushbasedPropertiesDirty(NetObjectIndex, OwnerIndex, DirtyRepIndices))
182             Вызывает DirtyNetObjects.SetBit(NetObjectIndex)
185         Иначе
188           Вызывает DirtyNetObjects.SetBit(NetObjectIndex)
194 Иначе
196   Объявляет — const TSet<FNetHandle>& GlobalDirtyNetObjects = FGlobalDirtyNetObjectTracker::GetDirtyNetObjects(GlobalDirtyTrackerPollHandle);
197   Перебор — for (FNetHandle NetHandle : GlobalDirtyNetObjects)
199     Объявляет — const FInternalNetRefIndex NetObjectIndex = NetRefHandleManager->GetInternalIndexFromNetHandle(NetHandle);
200     Если (NetObjectIndex != InvalidInternalNetRefIndex)
202       Вызывает DirtyNetObjects.SetBit(NetObjectIndex)
```

<a id="sym-1489265"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ApplyAndTryResetGlobalDirtyObjectList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 208 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::ApplyAndTryResetGlobalDirtyObjectList()
```

AST · строки 208–215

```
210 Вызывает ApplyGlobalDirtyObjectList()
212 Вызывает FGlobalDirtyNetObjectTracker::ResetDirtyNetObjectsIfSinglePoller(GlobalDirtyTrackerPollHandle)
214 Записывает в bShouldResetPolledGlobalDirtyTracker значение true
```

<a id="sym-1489266"></a>

## UE::Net::Private::FDirtyNetObjectTracker::UpdateDirtyNetObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 217 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::UpdateDirtyNetObjects()
```

AST с фрагментами · строки 217–251

```
219 Если (!GlobalDirtyTrackerPollHandle.IsValid())
221   Завершает вызов без значения
224 Вызывает IRIS_PROFILER_SCOPE(FDirtyNetObjectTracker_UpdateDirtyNetObjects)
226 Вызывает LockExternalAccess()
228 Вызывает ApplyAndTryResetGlobalDirtyObjectList()
230 Объявляет — const uint32 NumWords = AccumulatedDirtyNetObjects.GetNumWords();
234 Объявляет — const FNetBitArrayView GlobalScopeList = NetRefHandleManager->GetGlobalScopableInternalIndices();
235 Объявляет — const uint32* GlobalScopeListData = GlobalScopeList.GetDataChecked(NumWords);
237 Объявляет — uint32* AccumulatedDirtyNetObjectsData = AccumulatedDirtyNetObjects.GetDataChecked(NumWords);
238 Объявляет — uint32* DirtyNetObjectsData = DirtyNetObjects.GetDataChecked(NumWords);
240 Цикл — for (uint32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
243   Объявляет — uint32 DirtyObjectWord = DirtyNetObjectsData[WordIndex] & GlobalScopeListData[WordIndex];
244   Записывает в DirtyNetObjectsData[WordIndex] значение DirtyObjectWord
247   Записывает в AccumulatedDirtyNetObjectsData[WordIndex] значение (AccumulatedDirtyNetObjectsData[WordIndex] | DirtyNetObjectsData[WordIndex]) & GlobalScopeListData[WordIndex]
250 Вызывает AllowExternalAccess()
```

<a id="sym-1489267"></a>

## UE::Net::Private::FDirtyNetObjectTracker::UpdateAndLockDirtyNetObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 253 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::UpdateAndLockDirtyNetObjects()
```

AST · строки 253–263

```
255 Если (!GlobalDirtyTrackerPollHandle.IsValid())
257   Завершает вызов без значения
260 Вызывает UpdateDirtyNetObjects()
262 Вызывает FGlobalDirtyNetObjectTracker::LockDirtyListUntilReset(GlobalDirtyTrackerPollHandle)
```

<a id="sym-1489268"></a>

## UE::Net::Private::FDirtyNetObjectTracker::UpdateAccumulatedDirtyList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 265 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::UpdateAccumulatedDirtyList()
```

AST с фрагментами · строки 265–269

```
267 Вызывает IRIS_PROFILER_SCOPE(FDirtyNetObjectTracker_UpdateDirtyNetObjects)
268 Вызывает AccumulatedDirtyNetObjects.Combine(DirtyNetObjects, FNetBitArray::OrOp)
```

<a id="sym-1489269"></a>

## UE::Net::Private::FDirtyNetObjectTracker::MarkNetObjectDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 271 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::MarkNetObjectDirty(FInternalNetRefIndex NetObjectIndex)
```

AST · строки 271–295

```
273 Ветка препроцессора — #if UE_NET_THREAD_SAFETY_CHECK
274   Вызывает checkf(bIsExternalAccessAllowed, TEXT("Cannot mark objects dirty while the bitarray is locked for modifications."))
277 Если (NetObjectIndex >= NetObjectIdCount || NetObjectIndex == InvalidInternalNetRefIndex)
279   Вызывает UE_LOGF(LogIrisDirtyTracker, Warning, "FDirtyNetObjectTracker::MarkNetObjectDirty received invalid NetObjectIndex: %u | Max: %u", NetObjectIndex, NetObjectIdCount)
280   Завершает вызов без значения
283 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
284   Обновляет PushModelDirtyObjectsCount операцией += с (DirtyNetObjects.IsBitSet(NetObjectIndex) ? 0 : 1)
287 Объявляет — const uint32 BitOffset = NetObjectIndex;
288 Объявляет — const StorageType BitMask = StorageType(1) << (BitOffset & (StorageTypeBitCount - 1));
290 Объявляет — uint32* DirtyNetObjectsData = DirtyNetObjects.GetData();
292 Обновляет DirtyNetObjectsData[BitOffset/StorageTypeBitCount] операцией |= с BitMask
294 Вызывает UE_LOGF(LogIrisDirtyTracker, Verbose, "FDirtyNetObjectTracker::MarkNetObjectDirty[%u]: %ls", ReplicationSystemId, *NetRefHandleManager->PrintObjectFromIndex(NetObjectIndex))
```

<a id="sym-1489270"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ForceNetUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 297 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::ForceNetUpdate(FInternalNetRefIndex NetObjectIndex)
```

AST · строки 297–309

```
299 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
300   Обновляет ForceNetUpdateObjectsCount операцией += с (ForceNetUpdateObjects.IsBitSet(NetObjectIndex)?0:1)
303 Вызывает ForceNetUpdateObjects.SetBit(NetObjectIndex)
306 Вызывает MarkNetObjectDirty(NetObjectIndex)
308 Вызывает UE_LOGF(LogIrisDirtyTracker, Verbose, "FDirtyNetObjectTracker::ForceNetUpdateObjects[%u]: %ls", ReplicationSystemId, *NetRefHandleManager->PrintObjectFromIndex(NetObjectIndex))
```

<a id="sym-1489271"></a>

## UE::Net::Private::FDirtyNetObjectTracker::LockExternalAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 311 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::LockExternalAccess()
```

AST · строки 311–316

```
313 Ветка препроцессора — #if UE_NET_THREAD_SAFETY_CHECK
314   Записывает в bIsExternalAccessAllowed значение false
```

<a id="sym-1489272"></a>

## UE::Net::Private::FDirtyNetObjectTracker::AllowExternalAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 318 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::AllowExternalAccess()
```

AST · строки 318–323

```
320 Ветка препроцессора — #if UE_NET_THREAD_SAFETY_CHECK
321   Записывает в bIsExternalAccessAllowed значение true
```

<a id="sym-1489273"></a>

## UE::Net::Private::FDirtyNetObjectTracker::GetDirtyNetObjectsThisFrame

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 325 · function

```
FNetBitArrayView UE::Net::Private::FDirtyNetObjectTracker::GetDirtyNetObjectsThisFrame()
```

AST · строки 325–331

```
327 Ветка препроцессора — #if UE_NET_THREAD_SAFETY_CHECK
328   Вызывает checkf(!bIsExternalAccessAllowed, TEXT("Cannot access the DirtyNetObjects bitarray unless its locked for multithread access."))
330 Возвращает MakeNetBitArrayView(DirtyNetObjects)
```

<a id="sym-1489274"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ReconcilePolledList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 333 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::ReconcilePolledList(const FNetBitArrayView & ObjectsPolled)
```

AST · строки 333–353

```
335 Вызывает LockExternalAccess()
337 Если (bShouldResetPolledGlobalDirtyTracker)
339   Записывает в bShouldResetPolledGlobalDirtyTracker значение false
340   Вызывает FGlobalDirtyNetObjectTracker::ResetDirtyNetObjects(GlobalDirtyTrackerPollHandle)
344 Вызывает MakeNetBitArrayView(ForceNetUpdateObjects).Combine(ObjectsPolled, FNetBitArrayView::AndNotOp)
347 Вызывает MakeNetBitArrayView(AccumulatedDirtyNetObjects).Combine(ObjectsPolled, FNetBitArrayView::AndNotOp)
350 Вызывает DirtyNetObjects.ClearAllBits()
352 Вызывает AllowExternalAccess()
```

<a id="sym-1489275"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ReportCSVStats

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 356 · function

```
void UE::Net::Private::FDirtyNetObjectTracker::ReportCSVStats()
```

AST · строки 356–363

```
358 Вызывает CSV_CUSTOM_STAT(Iris, PushModelDirtyObjects, PushModelDirtyObjectsCount, ECsvCustomStatOp::Set)
359 Вызывает CSV_CUSTOM_STAT(Iris, ForceNetUpdateObjects, ForceNetUpdateObjectsCount, ECsvCustomStatOp::Set)
361 Записывает в PushModelDirtyObjectsCount значение 0
362 Записывает в ForceNetUpdateObjectsCount значение 0
```

<a id="sym-1489276"></a>

## UE::Net::Private::MarkNetObjectStateDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 368 · function

```
void UE::Net::Private::MarkNetObjectStateDirty(uint32 ReplicationSystemId,FInternalNetRefIndex NetObjectIndex)
```

AST · строки 368–375

```
370 Если (UReplicationSystem* ReplicationSystem = GetReplicationSystem(ReplicationSystemId))
372   Объявляет — FDirtyNetObjectTracker& DirtyNetObjectTracker = ReplicationSystem->GetReplicationSystemInternal()->GetDirtyNetObjectTracker();
373   Вызывает DirtyNetObjectTracker.MarkNetObjectDirty(NetObjectIndex)
```

<a id="sym-1489277"></a>

## UE::Net::Private::ForceNetUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.cpp, строка 377 · function

```
void UE::Net::Private::ForceNetUpdate(uint32 ReplicationSystemId,FInternalNetRefIndex NetObjectIndex)
```

AST · строки 377–384

```
379 Если (UReplicationSystem* ReplicationSystem = GetReplicationSystem(ReplicationSystemId))
381   Объявляет — FDirtyNetObjectTracker& DirtyNetObjectTracker = ReplicationSystem->GetReplicationSystemInternal()->GetDirtyNetObjectTracker();
382   Вызывает DirtyNetObjectTracker.ForceNetUpdate(NetObjectIndex)
```

<a id="sym-1489278"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 33 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIrisDirtyTracker,Log,UE_NET_DIRTYOBJECTTRACKER_LOG_COMPILE_VERBOSITY)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1489279"></a>

## UE::Net::Private::MarkNetObjectStateDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 38 · prototype

```
void UE::Net::Private::MarkNetObjectStateDirty(uint32 ReplicationSystemId,FInternalNetRefIndex NetObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489276)

<a id="sym-1489280"></a>

## UE::Net::Private::ForceNetUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 39 · prototype

```
void UE::Net::Private::ForceNetUpdate(uint32 ReplicationSystemId,FInternalNetRefIndex NetObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489277)

<a id="sym-1489281"></a>

## UE::Net::Private::FDirtyNetObjectTracker::FDirtyNetObjectTracker

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 51 · prototype

```
UE::Net::Private::FDirtyNetObjectTracker::FDirtyNetObjectTracker()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489256)

<a id="sym-1489282"></a>

## UE::Net::Private::FDirtyNetObjectTracker::~FDirtyNetObjectTracker

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 52 · prototype

```
UE::Net::Private::FDirtyNetObjectTracker::~FDirtyNetObjectTracker()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489257)

<a id="sym-1489283"></a>

## UE::Net::Private::FDirtyNetObjectTracker::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 54 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::Init(const FDirtyNetObjectTrackerInitParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489258)

<a id="sym-1489284"></a>

## UE::Net::Private::FDirtyNetObjectTracker::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 55 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::Deinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489259)

<a id="sym-1489285"></a>

## UE::Net::Private::FDirtyNetObjectTracker::IsInit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 58 · function

```
bool UE::Net::Private::FDirtyNetObjectTracker::IsInit() const
```

Результат определяет оператор != для левого операнда NetRefHandleManager и правого операнда nullptr.

AST · строки 58–58

```
58 Возвращает NetRefHandleManager != nullptr
```

<a id="sym-1489286"></a>

## UE::Net::Private::FDirtyNetObjectTracker::UpdateDirtyNetObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 61 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::UpdateDirtyNetObjects()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489266)

Комментарий исходника

```
Update dirty objects with the set of globally marked dirty objects.
```

<a id="sym-1489287"></a>

## UE::Net::Private::FDirtyNetObjectTracker::UpdateAndLockDirtyNetObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 64 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::UpdateAndLockDirtyNetObjects()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489267)

Комментарий исходника

```
Update dirty objects from the global list and then prevent future modifications to that list until it is reset.
```

<a id="sym-1489288"></a>

## UE::Net::Private::FDirtyNetObjectTracker::UpdateAccumulatedDirtyList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 67 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::UpdateAccumulatedDirtyList()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489268)

Комментарий исходника

```
Add all the current frame dirty objects set into the accumulated list
```

<a id="sym-1489289"></a>

## UE::Net::Private::FDirtyNetObjectTracker::LockExternalAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 70 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::LockExternalAccess()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489271)

Комментарий исходника

```
Set safety permissions so no one can write in the bit array via the public methods
```

<a id="sym-1489290"></a>

## UE::Net::Private::FDirtyNetObjectTracker::AllowExternalAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 73 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::AllowExternalAccess()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489272)

Комментарий исходника

```
Release safety permissions and allow to write in the bit array via the public methods
```

<a id="sym-1489291"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ReconcilePolledList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 76 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::ReconcilePolledList(const FNetBitArrayView & ObjectsPolled)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489274)

Комментарий исходника

```
Reset the global list and look at the final polled list and clear any flags for objects that got polled
```

<a id="sym-1489292"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ReportCSVStats

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 79 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::ReportCSVStats()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489275)

<a id="sym-1489293"></a>

## UE::Net::Private::FDirtyNetObjectTracker::GetAccumulatedDirtyNetObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 83 · function

```
const FNetBitArrayView UE::Net::Private::FDirtyNetObjectTracker::GetAccumulatedDirtyNetObjects() const
```

Возвращает результат MakeNetBitArrayView с аргументами AccumulatedDirtyNetObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает MakeNetBitArrayView(AccumulatedDirtyNetObjects)
```

<a id="sym-1489294"></a>

## UE::Net::Private::FDirtyNetObjectTracker::GetForceNetUpdateObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 86 · function

```
FNetBitArrayView UE::Net::Private::FDirtyNetObjectTracker::GetForceNetUpdateObjects()
```

Возвращает результат MakeNetBitArrayView с аргументами ForceNetUpdateObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает MakeNetBitArrayView(ForceNetUpdateObjects)
```

<a id="sym-1489295"></a>

## UE::Net::Private::FDirtyNetObjectTracker::GetForceNetUpdateObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 87 · function

```
const FNetBitArrayView UE::Net::Private::FDirtyNetObjectTracker::GetForceNetUpdateObjects() const
```

Возвращает результат MakeNetBitArrayView с аргументами ForceNetUpdateObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает MakeNetBitArrayView(ForceNetUpdateObjects)
```

<a id="sym-1489296"></a>

## UE::Net::Private::FDirtyNetObjectTracker::SetNetObjectListsSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 98 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::SetNetObjectListsSize(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489260)

<a id="sym-1489297"></a>

## UE::Net::Private::FDirtyNetObjectTracker::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 99 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489261)

<a id="sym-1489298"></a>

## UE::Net::Private::FDirtyNetObjectTracker::MarkNetObjectDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 101 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::MarkNetObjectDirty(FInternalNetRefIndex NetObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489269)

<a id="sym-1489299"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ForceNetUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 102 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::ForceNetUpdate(FInternalNetRefIndex NetObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489270)

<a id="sym-1489300"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ApplyGlobalDirtyObjectList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 103 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::ApplyGlobalDirtyObjectList()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489264)

<a id="sym-1489301"></a>

## UE::Net::Private::FDirtyNetObjectTracker::ApplyAndTryResetGlobalDirtyObjectList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 113 · prototype

```
void UE::Net::Private::FDirtyNetObjectTracker::ApplyAndTryResetGlobalDirtyObjectList()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489265)

Комментарий исходника

```
Applies the dirty state from the global dirty object tracker.
Then if this is the only poller of global dirty state, resets the global dirty state.
If there are multiple pollers of global dirty state (multiple replication systems),
the global state can't be reset until all pollers have gathered it. So we set the
bShouldResetPolledGlobalDirtyTracker flag which will attempt another reset in ReconcilePolledList,
which is called in PostSendUpdate after other pollers have had a chance to gather.
```

<a id="sym-1489302"></a>

## UE::Net::Private::FDirtyNetObjectTracker::GetDirtyNetObjectsThisFrame

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 116 · prototype

```
FNetBitArrayView UE::Net::Private::FDirtyNetObjectTracker::GetDirtyNetObjectsThisFrame()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489273)

Комментарий исходника

```
Can only be accessed via FDirtyObjectsAccessor
```

<a id="sym-1489303"></a>

## UE::Net::Private::FDirtyNetObjectTracker::MarkPushbasedPropertiesDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 119 · prototype

```
bool UE::Net::Private::FDirtyNetObjectTracker::MarkPushbasedPropertiesDirty(FInternalNetRefIndex ObjectIndex,uint16 OwnerIndex,const FNetBitArrayView & DirtyProperties)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489262)

Комментарий исходника

```
Propagate properties marked dirty for given object and OwnerIndex
```

<a id="sym-1489304"></a>

## UE::Net::Private::FDirtyObjectsAccessor::FDirtyObjectsAccessor

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 158 · function

```
UE::Net::Private::FDirtyObjectsAccessor::FDirtyObjectsAccessor(FDirtyNetObjectTracker & InDirtyNetObjectTracker)
```

AST · строки 158–162

```
159 Инициализирует — : DirtyNetObjectTracker(InDirtyNetObjectTracker)
161 Вызывает DirtyNetObjectTracker.LockExternalAccess()
```

<a id="sym-1489305"></a>

## UE::Net::Private::FDirtyObjectsAccessor::~FDirtyObjectsAccessor

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 164 · function

```
UE::Net::Private::FDirtyObjectsAccessor::~FDirtyObjectsAccessor()
```

Передаёт управление DirtyNetObjectTracker.AllowExternalAccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает DirtyNetObjectTracker.AllowExternalAccess()
```

<a id="sym-1489306"></a>

## UE::Net::Private::FDirtyObjectsAccessor::GetDirtyNetObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 169 · function

```
FNetBitArrayView UE::Net::Private::FDirtyObjectsAccessor::GetDirtyNetObjects()
```

Возвращает результат DirtyNetObjectTracker.GetDirtyNetObjectsThisFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает DirtyNetObjectTracker.GetDirtyNetObjectsThisFrame()
```

<a id="sym-1489307"></a>

## UE::Net::Private::FDirtyObjectsAccessor::GetDirtyNetObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/DirtyNetObjectTracker.h, строка 170 · function

```
const FNetBitArrayView UE::Net::Private::FDirtyObjectsAccessor::GetDirtyNetObjects() const
```

Возвращает результат DirtyNetObjectTracker.GetDirtyNetObjectsThisFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает DirtyNetObjectTracker.GetDirtyNetObjectsThisFrame()
```

<a id="sym-1489308"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::GetFastArrayPropertyStructDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 19 · function

```
const FReplicationStateDescriptor * UE::Net::Private::FFastArrayReplicationFragmentBase::GetFastArrayPropertyStructDescriptor() const
```

AST · строки 19–25

```
21 Объявляет — const FReplicationStateMemberSerializerDescriptor& FastArrayMemberSerializerDescriptor = ReplicationStateDescriptor->MemberSerializerDescriptors[0];
22 Объявляет — const FStructNetSerializerConfig* FastArrayStructSerializerConfig = static_cast<const FStructNetSerializerConfig*>(FastArrayMemberSerializerDescriptor.SerializerConfig);
24 Возвращает FastArrayStructSerializerConfig->StateDescriptor
```

<a id="sym-1489309"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::FFastArrayReplicationFragmentBase

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 27 · function

```
UE::Net::Private::FFastArrayReplicationFragmentBase::FFastArrayReplicationFragmentBase(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor,bool bValidateDescriptor)
```

AST · строки 27–99

```
28 Инициализирует — : FReplicationFragment(InTraits) , ReplicationStateDescriptor(InDescriptor) , Owner(InOwner)
34 Вызывает check(EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::IsFastArrayReplicationState))
35 Вызывает check(!EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::IsNativeFastArrayReplicationState))
39 Обновляет Traits операцией |= с EReplicationFragmentTraits::HasPersistentTargetStateBuffer
41 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReplicate))
43   Записывает в ReplicationState значение MakeUnique<FPropertyReplicationState>(InDescriptor)
46 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReceive))
48   Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasRepNotifies))
50     Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::KeepPreviousState))
52       Вызывает check(false)
55     Обновляет Traits операцией |= с EReplicationFragmentTraits::HasRepNotifies
59   Обновляет Traits операцией |= с EReplicationFragmentTraits::NeedsLegacyCallbacks
62 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReplicate))
65   Обновляет Traits операцией |= с EReplicationFragmentTraits::NeedsPoll
69 Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasObjectReference))
71   Обновляет Traits операцией |= с EReplicationFragmentTraits::HasObjectReference
74 Обновляет Traits операцией |= с EReplicationFragmentTraits::HasPropertyReplicationState
75 Обновляет Traits операцией |= с EReplicationFragmentTraits::SupportsPartialDequantizedState
78 Объявляет — const FReplicationStateDescriptor* FastArrayStructDescriptor = GetFastArrayPropertyStructDescriptor();
81 Объявляет — const uint32 ItemArrayMemberIndex = FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(FastArrayStructDescriptor);
82 Записывает в WrappedArrayOffsetRelativeFastArraySerializerProperty значение FastArrayStructDescriptor->MemberDescriptors[ItemArrayMemberIndex].ExternalMemberOffset
85 Вызывает ensureMsgf(!bValidateDescriptor || FastArrayStructDescriptor->MemberCount == 1U, TEXT("A FastArray using the default FastArrayReplicationFragment is expected to have a single replicated array property derived from FastArraySerializerItem"))
87 Ветка препроцессора — #if WITH_PUSH_MODEL
88   Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
90     Объявляет — FFastArraySerializer* FastArraySerializer = reinterpret_cast<FFastArraySerializer*>(reinterpret_cast<uint8*>(InOwner) + InDescriptor->MemberProperties[0]->GetOffset_ForGC());
91     Вызывает FastArraySerializer->CachePushModelState(InOwner, InDescriptor->MemberProperties[0]->RepIndex)
92     Обновляет Traits операцией |= с EReplicationFragmentTraits::HasPushBasedDirtiness
93     Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasFullPushBasedDirtiness))
95       Обновляет Traits операцией |= с EReplicationFragmentTraits::HasFullPushBasedDirtiness
```

<a id="sym-1489310"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::~FFastArrayReplicationFragmentBase

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 101 · prototype

```
UE::Net::Private::FFastArrayReplicationFragmentBase::~FFastArrayReplicationFragmentBase()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1489311"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::GetArrayElementDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 103 · function

```
const FReplicationStateDescriptor * UE::Net::Private::FFastArrayReplicationFragmentBase::GetArrayElementDescriptor() const
```

AST · строки 103–114

```
105 Объявляет — const FReplicationStateDescriptor* FastArrayDescriptor = ReplicationStateDescriptor.GetReference();
106 Объявляет — const FReplicationStateDescriptor* FastArrayStructDescriptor = static_cast<const FStructNetSerializerConfig*>(FastArrayDescriptor->MemberSerializerDescriptors[0].SerializerConfig)->StateDescriptor;
108 Объявляет — const uint32 ItemArrayMemberIndex = FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(FastArrayStructDescriptor);
109 Объявляет — const FReplicationStateDescriptor* ElementStateDescriptor = static_cast<const FArrayPropertyNetSerializerConfig*>(FastArrayStructDescriptor->MemberSerializerDescriptors[ItemArrayMemberIndex].SerializerConfig)->StateDescriptor;
111 Объявляет — const FReplicationStateMemberSerializerDescriptor& ElementSerializerDescriptor = ElementStateDescriptor->MemberSerializerDescriptors[0];
113 Возвращает static_cast<const FStructNetSerializerConfig*>(ElementSerializerDescriptor.SerializerConfig)->StateDescriptor
```

<a id="sym-1489312"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalCopyArrayElement

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 116 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::InternalCopyArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

Передаёт управление InternalCopyStructProperty с аргументами ArrayElementDescriptor, Dst, Src. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает InternalCopyStructProperty(ArrayElementDescriptor, Dst, Src)
```

<a id="sym-1489313"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalCompareArrayElement

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 121 · function

```
bool UE::Net::Private::FFastArrayReplicationFragmentBase::InternalCompareArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

Возвращает результат InternalCompareStructProperty с аргументами ArrayElementDescriptor, Dst, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает InternalCompareStructProperty(ArrayElementDescriptor, Dst, Src)
```

<a id="sym-1489314"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::Register

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 126 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::Register(FFragmentRegistrationContext & Context,EReplicationFragmentTraits InTraits)
```

AST · строки 126–130

```
128 Обновляет this->Traits операцией |= с InTraits
129 Вызывает Context.RegisterReplicationFragment(this, ReplicationStateDescriptor.GetReference(), ReplicationState ? ReplicationState->GetStateBuffer() : nullptr)
```

<a id="sym-1489315"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalDequantizeFastArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 132 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::InternalDequantizeFastArray(FNetSerializationContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 132–152

```
134 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
135 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
136 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
138 Объявляет — const uint32 ArrayMemberIndex = FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(Descriptor);
139 Вызывает check(ArrayMemberIndex < MemberCount)
141 Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[ArrayMemberIndex];
142 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[ArrayMemberIndex];
145 Объявляет — FNetDequantizeArgs Args;
146 Записывает в Args.Version значение 0
147 Записывает в Args.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
148 Записывает в Args.Target значение reinterpret_cast<NetSerializerValuePointer>(DstExternalBuffer + MemberDescriptor.ExternalMemberOffset)
149 Записывает в Args.Source значение reinterpret_cast<NetSerializerValuePointer>(SrcInternalBuffer + MemberDescriptor.InternalMemberOffset)
151 Вызывает MemberSerializerDescriptor.Serializer->Dequantize(Context, Args)
```

<a id="sym-1489316"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalPartialDequantizeFastArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 154 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::InternalPartialDequantizeFastArray(FReplicationStateApplyContext & ApplyContext,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 154–181

```
156 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
157 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
158 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
160 Объявляет — const uint32 ArrayMemberIndex = FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(Descriptor);
161 Вызывает check(ArrayMemberIndex < MemberCount)
163 Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[ArrayMemberIndex];
164 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[ArrayMemberIndex];
165 Объявляет — const FReplicationStateMemberChangeMaskDescriptor& MemberChangeMaskDescriptor = ApplyContext.Descriptor->MemberChangeMaskDescriptors[0];
168 Объявляет — FNetBitArrayView MemberChangeMask = MakeNetBitArrayView(ApplyContext.StateBufferData.ChangeMaskData, ApplyContext.Descriptor->ChangeMaskBitCount);
169 Вызывает ApplyContext.NetSerializationContext->SetChangeMask(&MemberChangeMask)
171 Объявляет — FNetDequantizeArgs Args;
172 Записывает в Args.Version значение 0
173 Записывает в Args.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
174 Записывает в Args.Target значение reinterpret_cast<NetSerializerValuePointer>(DstExternalBuffer + MemberDescriptor.ExternalMemberOffset)
175 Записывает в Args.Source значение reinterpret_cast<NetSerializerValuePointer>(SrcInternalBuffer + MemberDescriptor.InternalMemberOffset)
177 Записывает в Args.ChangeMaskInfo.BitCount значение MemberChangeMaskDescriptor.BitCount
178 Записывает в Args.ChangeMaskInfo.BitOffset значение MemberChangeMaskDescriptor.BitOffset
180 Вызывает MemberSerializerDescriptor.Serializer->Dequantize(*ApplyContext.NetSerializationContext, Args)
```

<a id="sym-1489317"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::InternalDequantizeExtraProperties

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 183 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::InternalDequantizeExtraProperties(FNetSerializationContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 183–211

```
185 Объявляет — const uint32 ArrayMemberIndex = FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(Descriptor);
187 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
188 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
189 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
191 Вызывает check(ArrayMemberIndex < MemberCount)
193 Цикл — for (uint32 MemberIndex = 0; MemberIndex < MemberCount; ++MemberIndex)
195   Если (MemberIndex == ArrayMemberIndex)
197     Переходит к следующей итерации — continue;
200   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIndex];
201   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIndex];
203   Объявляет — FNetDequantizeArgs Args;
204   Записывает в Args.Version значение 0
205   Записывает в Args.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
206   Записывает в Args.Target значение reinterpret_cast<NetSerializerValuePointer>(DstExternalBuffer + MemberDescriptor.ExternalMemberOffset)
207   Записывает в Args.Source значение reinterpret_cast<NetSerializerValuePointer>(SrcInternalBuffer + MemberDescriptor.InternalMemberOffset)
209   Вызывает MemberSerializerDescriptor.Serializer->Dequantize(Context, Args)
```

<a id="sym-1489318"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::CollectOwner

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 213 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

Передаёт управление Owners->AddOwner с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает Owners->AddOwner(Owner)
```

<a id="sym-1489319"></a>

## UE::Net::Private::FFastArrayReplicationFragmentBase::ToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 218 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentBase::ToString(FStringBuilderBase & StringBuilder,const uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 218–234

```
220 Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
221 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
223 Вызывает StringBuilder.Appendf(TEXT("FFastArrayReplicationState %s\n"), Descriptor->DebugName->Name)
225 Объявляет — FString TempString;
226 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
228   Объявляет — const FProperty* Property = MemberProperties[MemberIt];
230   Вызывает Property->ExportTextItem_Direct(TempString, StateBuffer + Descriptor->MemberDescriptors[MemberIt].ExternalMemberOffset, nullptr, nullptr, PPF_SimpleObjectText)
231   Вызывает StringBuilder.Appendf(TEXT("%u - %s : %s\n"), MemberIt, *Property->GetName(), ToCStr(TempString))
232   Вызывает TempString.Reset()
```

<a id="sym-1489320"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 236 · function

```
uint32 UE::Net::Private::FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(const FReplicationStateDescriptor * StructDescriptor)
```

AST · строки 236–248

```
239 Объявляет — uint32 MemberIndex = 0U;
240 Цикл — for (;;)
242   Если (IsArrayPropertyNetSerializer(StructDescriptor->MemberSerializerDescriptors[MemberIndex].Serializer))
244     Возвращает MemberIndex
246   Операция — ++MemberIndex
```

<a id="sym-1489321"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::GetFastArrayPropertyStructDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 250 · function

```
const FReplicationStateDescriptor * UE::Net::Private::FNativeFastArrayReplicationFragmentBase::GetFastArrayPropertyStructDescriptor() const
```

AST · строки 250–256

```
252 Объявляет — const FReplicationStateMemberSerializerDescriptor& FastArrayMemberSerializerDescriptor = ReplicationStateDescriptor->MemberSerializerDescriptors[0];
253 Объявляет — const FStructNetSerializerConfig* FastArrayStructSerializerConfig = static_cast<const FStructNetSerializerConfig*>(FastArrayMemberSerializerDescriptor.SerializerConfig);
255 Возвращает FastArrayStructSerializerConfig->StateDescriptor
```

<a id="sym-1489322"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::FNativeFastArrayReplicationFragmentBase

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 262 · function

```
UE::Net::Private::FNativeFastArrayReplicationFragmentBase::FNativeFastArrayReplicationFragmentBase(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

AST · строки 262–303

```
263 Инициализирует — : FReplicationFragment(InTraits) , ReplicationStateDescriptor(InDescriptor) , Owner(InOwner)
269 Вызывает check(EnumHasAllFlags(InDescriptor->Traits, EReplicationStateTraits::IsFastArrayReplicationState | EReplicationStateTraits::IsNativeFastArrayReplicationState))
273 Обновляет Traits операцией |= с EReplicationFragmentTraits::HasPersistentTargetStateBuffer
275 Если (EnumHasAnyFlags(InTraits, EReplicationFragmentTraits::CanReceive))
277   Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasRepNotifies))
279     Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::KeepPreviousState))
281       Вызывает check(false)
284     Обновляет Traits операцией |= с EReplicationFragmentTraits::HasRepNotifies
288   Обновляет Traits операцией |= с EReplicationFragmentTraits::NeedsLegacyCallbacks
292 Если (EnumHasAnyFlags(InDescriptor->Traits, EReplicationStateTraits::HasObjectReference))
294   Обновляет Traits операцией |= с EReplicationFragmentTraits::HasObjectReference
298 Объявляет — const FReplicationStateDescriptor* FastArrayStructDescriptor = GetFastArrayPropertyStructDescriptor();
301 Объявляет — const uint32 ItemArrayMemberIndex = FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(FastArrayStructDescriptor);
302 Записывает в WrappedArrayOffsetRelativeFastArraySerializerProperty значение FastArrayStructDescriptor->MemberDescriptors[ItemArrayMemberIndex].ExternalMemberOffset
```

<a id="sym-1489323"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::GetArrayElementDescriptor

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 305 · function

```
const FReplicationStateDescriptor * UE::Net::Private::FNativeFastArrayReplicationFragmentBase::GetArrayElementDescriptor() const
```

AST · строки 305–316

```
307 Объявляет — const FReplicationStateDescriptor* FastArrayDescriptor = ReplicationStateDescriptor.GetReference();
308 Объявляет — const FReplicationStateDescriptor* FastArrayStructDescriptor = static_cast<const FStructNetSerializerConfig*>(FastArrayDescriptor->MemberSerializerDescriptors[0].SerializerConfig)->StateDescriptor;
310 Объявляет — const uint32 ItemArrayMemberIndex = FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(FastArrayStructDescriptor);
311 Объявляет — const FReplicationStateDescriptor* ElementStateDescriptor = static_cast<const FArrayPropertyNetSerializerConfig*>(FastArrayStructDescriptor->MemberSerializerDescriptors[ItemArrayMemberIndex].SerializerConfig)->StateDescriptor;
313 Объявляет — const FReplicationStateMemberSerializerDescriptor& ElementSerializerDescriptor = ElementStateDescriptor->MemberSerializerDescriptors[0];
315 Возвращает static_cast<const FStructNetSerializerConfig*>(ElementSerializerDescriptor.SerializerConfig)->StateDescriptor
```

<a id="sym-1489324"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::InternalDequantizeFastArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 318 · function

```
void UE::Net::Private::FNativeFastArrayReplicationFragmentBase::InternalDequantizeFastArray(FNetSerializationContext & Context,uint8 * RESTRICT DstExternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 318–338

```
320 Объявляет — const uint32 MemberIndex = FFastArrayReplicationFragmentHelper::GetFastArrayStructItemArrayMemberIndex(Descriptor);
322 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
323 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
324 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
326 Вызывает check(MemberIndex < MemberCount)
328 Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIndex];
329 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIndex];
331 Объявляет — FNetDequantizeArgs Args;
332 Записывает в Args.Version значение 0
333 Записывает в Args.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
334 Записывает в Args.Target значение reinterpret_cast<NetSerializerValuePointer>(DstExternalBuffer + MemberDescriptor.ExternalMemberOffset)
335 Записывает в Args.Source значение reinterpret_cast<NetSerializerValuePointer>(SrcInternalBuffer + MemberDescriptor.InternalMemberOffset)
337 Вызывает MemberSerializerDescriptor.Serializer->Dequantize(Context, Args)
```

<a id="sym-1489325"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::ToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 340 · function

```
void UE::Net::Private::FNativeFastArrayReplicationFragmentBase::ToString(FStringBuilderBase & StringBuilder,const uint8 * StateBuffer,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 340–356

```
342 Объявляет — const FProperty** MemberProperties = Descriptor->MemberProperties;
343 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
345 Вызывает StringBuilder.Appendf(TEXT("FNativeFastArrayReplicationState %s\n"), Descriptor->DebugName->Name)
347 Объявляет — FString TempString;
348 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
350   Объявляет — const FProperty* Property = MemberProperties[MemberIt];
352   Вызывает Property->ExportTextItem_Direct(TempString, StateBuffer + Descriptor->MemberDescriptors[MemberIt].ExternalMemberOffset, nullptr, nullptr, PPF_SimpleObjectText)
353   Вызывает StringBuilder.Appendf(TEXT("%u - %s : %s\n"), MemberIt, *Property->GetName(), ToCStr(TempString))
354   Вызывает TempString.Reset()
```

<a id="sym-1489326"></a>

## UE::Net::Private::FNativeFastArrayReplicationFragmentBase::CollectOwner

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 358 · function

```
void UE::Net::Private::FNativeFastArrayReplicationFragmentBase::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

Передаёт управление Owners->AddOwner с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает Owners->AddOwner(Owner)
```

<a id="sym-1489327"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalApplyArrayElement

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 366 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalApplyArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

Передаёт управление InternalApplyStructProperty с аргументами ArrayElementDescriptor, Dst, Src. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает InternalApplyStructProperty(ArrayElementDescriptor, Dst, Src)
```

<a id="sym-1489328"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalCopyArrayElement

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 371 · function

```
void UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalCopyArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

Передаёт управление InternalCopyStructProperty с аргументами ArrayElementDescriptor, Dst, Src. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает InternalCopyStructProperty(ArrayElementDescriptor, Dst, Src)
```

<a id="sym-1489329"></a>

## UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalCompareArrayElement

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/FastArrayReplicationFragment.cpp, строка 376 · function

```
bool UE::Net::Private::FFastArrayReplicationFragmentHelper::InternalCompareArrayElement(const FReplicationStateDescriptor * ArrayElementDescriptor,void * RESTRICT Dst,const void * RESTRICT Src)
```

Возвращает результат InternalCompareStructProperty с аргументами ArrayElementDescriptor, Dst, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает InternalCompareStructProperty(ArrayElementDescriptor, Dst, Src)
```

<a id="sym-1489330"></a>

## UAlwaysRelevantNetObjectFilter::OnInit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.cpp, строка 7 · function

```
void UAlwaysRelevantNetObjectFilter::OnInit(const FNetObjectFilterInitParams & Params)
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1489331"></a>

## UAlwaysRelevantNetObjectFilter::OnDeinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.cpp, строка 11 · function

```
void UAlwaysRelevantNetObjectFilter::OnDeinit()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1489332"></a>

## UAlwaysRelevantNetObjectFilter::AddObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.cpp, строка 15 · function

```
bool UAlwaysRelevantNetObjectFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams & Params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-1489333"></a>

## UAlwaysRelevantNetObjectFilter::RemoveObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.cpp, строка 20 · function

```
void UAlwaysRelevantNetObjectFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectFilteringInfo & Info)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1489334"></a>

## UAlwaysRelevantNetObjectFilter::UpdateObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.cpp, строка 24 · function

```
void UAlwaysRelevantNetObjectFilter::UpdateObjects(FNetObjectFilterUpdateParams & Params)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1489335"></a>

## UAlwaysRelevantNetObjectFilter::Filter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.cpp, строка 28 · function

```
void UAlwaysRelevantNetObjectFilter::Filter(FNetObjectFilteringParams & Params)
```

Передаёт управление Params.OutAllowedObjects.SetAllBits без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
31 Вызывает Params.OutAllowedObjects.SetAllBits()
```

<a id="sym-1489336"></a>

## UAlwaysRelevantNetObjectFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/AlwaysRelevantNetObjectFilter.cpp, строка 34 · function

```
void UAlwaysRelevantNetObjectFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1489337"></a>

## UFilterOutNetObjectFilter::Filter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/FilterOutNetObjectFilter.cpp, строка 7 · function

```
void UFilterOutNetObjectFilter::Filter(FNetObjectFilteringParams & Params)
```

Передаёт управление Params.OutAllowedObjects.ClearAllBits без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–11

```
10 Вызывает Params.OutAllowedObjects.ClearAllBits()
```

<a id="sym-1489338"></a>

## UE::Net::LexToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 12 · function

```
const TCHAR * UE::Net::LexToString(ENetFilterStatus Status)
```

AST · строки 12–32

```
14 Выбор ветви — switch(Status)
16   Ветка ENetFilterStatus::Disallow
18     Возвращает TEXT("Disallow")
21   Ветка ENetFilterStatus::Allow
23     Возвращает TEXT("Allow")
26   Ветка default
28     Вызывает ensure(false)
29     Возвращает TEXT("Missing")
```

<a id="sym-1489339"></a>

## UNetObjectFilter::UNetObjectFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 35 · function

```
UNetObjectFilter::UNetObjectFilter()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1489340"></a>

## UNetObjectFilter::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 39 · function

```
void UNetObjectFilter::Init(const FNetObjectFilterInitParams & Params)
```

AST · строки 39–49

```
41 Вызывает FilteredObjects.Init(Params.CurrentMaxInternalIndex)
44 Объявляет — UE::Net::Private::FNetObjectFilteringInfoAccessor FilteringInfoAccessor;
45 Записывает в FilteringInfos значение FilteringInfoAccessor.GetNetObjectFilteringInfos(Params.ReplicationSystem)
47 Записывает в NetRefHandleManager значение &Params.ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager()
48 Вызывает OnInit(Params)
```

<a id="sym-1489341"></a>

## UNetObjectFilter::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 51 · function

```
void UNetObjectFilter::Deinit()
```

AST · строки 51–57

```
53 Вызывает OnDeinit()
55 Записывает в FilteringInfos значение TArrayView<FNetObjectFilteringInfo>()
56 Записывает в NetRefHandleManager значение nullptr
```

<a id="sym-1489342"></a>

## UNetObjectFilter::MaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 59 · function

```
void UNetObjectFilter::MaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex MaxInternalIndex,TArrayView<FNetObjectFilteringInfo> NewFilterInfoView)
```

AST · строки 59–68

```
61 Вызывает FilteredObjects.SetNumBits(MaxInternalIndex)
65 Записывает в FilteringInfos значение NewFilterInfoView
67 Вызывает OnMaxInternalNetRefIndexIncreased(MaxInternalIndex)
```

<a id="sym-1489343"></a>

## UNetObjectFilter::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 70 · function

```
void UNetObjectFilter::AddConnection(uint32 ConnectionId)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1489344"></a>

## UNetObjectFilter::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 74 · function

```
void UNetObjectFilter::RemoveConnection(uint32 ConnectionId)
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1489345"></a>

## UNetObjectFilter::UpdateObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 78 · function

```
void UNetObjectFilter::UpdateObjects(FNetObjectFilterUpdateParams &)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1489346"></a>

## UNetObjectFilter::PreFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 82 · function

```
void UNetObjectFilter::PreFilter(FNetObjectPreFilteringParams &)
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1489347"></a>

## UNetObjectFilter::Filter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 86 · function

```
void UNetObjectFilter::Filter(FNetObjectFilteringParams &)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1489348"></a>

## UNetObjectFilter::PostFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 90 · function

```
void UNetObjectFilter::PostFilter(FNetObjectPostFilteringParams &)
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-1489349"></a>

## UNetObjectFilter::GetFilteringInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 94 · function

```
FNetObjectFilteringInfo * UNetObjectFilter::GetFilteringInfo(UE::Net::FInternalNetRefIndex ObjectIndex)
```

AST · строки 94–103

```
97 Если (!IsObjectFiltered(ObjectIndex))
99   Возвращает nullptr
102 Возвращает &FilteringInfos[ObjectIndex]
```

<a id="sym-1489350"></a>

## UNetObjectFilter::GetObjectIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilter.cpp, строка 105 · function

```
UE::Net::FInternalNetRefIndex UNetObjectFilter::GetObjectIndex(UE::Net::FNetRefHandle NetRefHandle) const
```

Возвращает результат NetRefHandleManager->GetInternalIndex с аргументами NetRefHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает NetRefHandleManager->GetInternalIndex(NetRefHandle)
```

<a id="sym-1489351"></a>

## UNetObjectFilterDefinitions::GetFilterDefinitions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectFilterDefinitions.cpp, строка 7 · function

```
TConstArrayView<FNetObjectFilterDefinition> UNetObjectFilterDefinitions::GetFilterDefinitions() const
```

Возвращает результат MakeArrayView с аргументами NetObjectFilterDefinitions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает MakeArrayView(NetObjectFilterDefinitions)
```

<a id="sym-1489352"></a>

## UNetObjectGridFilter::OnInit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 15 · function

```
void UNetObjectGridFilter::OnInit(const FNetObjectFilterInitParams & Params)
```

AST · строки 15–30

```
17 Вызывает AddFilterTraits(ENetFilterTraits::Spatial)
19 Записывает в Config значение TStrongObjectPtr<UNetObjectGridFilterConfig>(CastChecked<UNetObjectGridFilterConfig>(Params.Config))
20 Вызывает checkf(Config.IsValid(), TEXT("Need config to operate."))
22 Вызывает AssignedObjectInfoIndices.Init(Params.CurrentMaxInternalIndex)
24 Вызывает PerConnectionInfos.SetNum(Params.MaxConnectionCount + 1)
26 Записывает в MinWorldPos значение GetDefault<UWorldLocationsConfig>()->MinPos
27 Записывает в MaxWorldPos значение GetDefault<UWorldLocationsConfig>()->MaxPos
29 Записывает в MaxNetCullDistance значение GetDefault<UWorldLocationsConfig>()->MaxNetCullDistance
```

<a id="sym-1489353"></a>

## UNetObjectGridFilter::OnDeinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 32 · function

```
void UNetObjectGridFilter::OnDeinit()
```

AST · строки 32–41

```
34 Записывает в Config значение nullptr
36 Вызывает PerConnectionInfos.Empty()
37 Вызывает ObjectInfos.Empty()
38 Вызывает AssignedObjectInfoIndices.Empty()
40 Вызывает Cells.Empty()
```

<a id="sym-1489354"></a>

## UNetObjectGridFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 43 · function

```
void UNetObjectGridFilter::OnMaxInternalNetRefIndexIncreased(uint32 NewMaxInternalIndex)
```

Передаёт управление AssignedObjectInfoIndices.SetNumBits с аргументами NewMaxInternalIndex. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает AssignedObjectInfoIndices.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-1489355"></a>

## UNetObjectGridFilter::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 48 · function

```
void UNetObjectGridFilter::AddConnection(uint32 ConnectionId)
```

AST · строки 48–51

```
50 Записывает в PerConnectionInfos[ConnectionId] значение {}
```

<a id="sym-1489356"></a>

## UNetObjectGridFilter::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 53 · function

```
void UNetObjectGridFilter::RemoveConnection(uint32 ConnectionId)
```

AST · строки 53–56

```
55 Записывает в PerConnectionInfos[ConnectionId] значение {}
```

<a id="sym-1489357"></a>

## UNetObjectGridFilter::GetFrameCountBeforeCulling

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 58 · function

```
uint16 UNetObjectGridFilter::GetFrameCountBeforeCulling(FName ProfileName) const
```

AST · строки 58–76

```
60 Объявляет — uint16 FrameCount = Config->DefaultFrameCountBeforeCulling;
62 Если (ProfileName.IsNone())
64   Возвращает FrameCount
67 Объявляет — FNetObjectGridFilterProfile* FilterProfile = Config->FilterProfiles.FindByKey(ProfileName);
68 Вызывает ensureMsgf(FilterProfile, TEXT("UNetObjectGridFilterConfig does not hold any profile named %s"), *ProfileName.ToString())
70 Если (FilterProfile)
72   Записывает в FrameCount значение FilterProfile->FrameCountBeforeCulling
75 Возвращает FrameCount
```

<a id="sym-1489358"></a>

## UNetObjectGridFilter::AddObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 78 · function

```
bool UNetObjectGridFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectNetIndex,FNetObjectFilterAddObjectParams & Params)
```

AST · строки 78–107

```
81 Объявляет — const bool bHasLocation = BuildObjectInfo(ObjectNetIndex, Params);
83 Если (!bHasLocation)
85   Возвращает false
88 Объявляет — FObjectLocationInfo& ObjectLocationInfo = static_cast<FObjectLocationInfo&>(Params.OutInfo);
90 Объявляет — const uint32 InfoIndex = AllocObjectInfo();
91 Вызывает ObjectLocationInfo.SetInfoIndex(InfoIndex)
93 Объявляет — FPerObjectInfo& PerObjectInfo = ObjectInfos[InfoIndex];
95 Записывает в PerObjectInfo.ObjectIndex значение ObjectNetIndex
96 Записывает в PerObjectInfo.FrameCountBeforeCulling значение GetFrameCountBeforeCulling(Params.ProfileName)
98 Если (!AddCellInfoForObject(ObjectLocationInfo, Params.InstanceProtocol))
101   Вызывает UE_LOGF(LogIris, Warning, "ReplicatedObject %ls cull distance %f is above the max %f. Object will become always relevant instead", *Params.NetRefIndexManager.PrintObjectFromIndex(ObjectNetIndex), PerObjectInfo.GetCullDistance(), MaxNetCullDistance)
102   Вызывает RemoveObject(ObjectNetIndex, ObjectLocationInfo)
103   Возвращает false
106 Возвращает true
```

<a id="sym-1489359"></a>

## UNetObjectGridFilter::RemoveObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 109 · function

```
void UNetObjectGridFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectNetIndex,const FNetObjectFilteringInfo & Info)
```

AST · строки 109–124

```
112 Перебор — for (FPerConnectionInfo& ConnectionInfo : PerConnectionInfos)
114   Вызывает ConnectionInfo.RecentObjectFrameCount.Remove(ObjectNetIndex)
117 Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Info);
118 Вызывает RemoveCellInfoForObject(ObjectLocationInfo)
120 Вызывает OnObjectRemoved(ObjectNetIndex)
122 Объявляет — const uint32 InfoIndex = ObjectLocationInfo.GetInfoIndex();
123 Вызывает FreeObjectInfo(InfoIndex)
```

<a id="sym-1489360"></a>

## UNetObjectGridFilter::PreFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 126 · function

```
void UNetObjectGridFilter::PreFilter(FNetObjectPreFilteringParams &)
```

AST · строки 126–132

```
128 Операция — ++FrameIndex
129 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
130   Вызывает Stats.Reset()
```

<a id="sym-1489361"></a>

## UNetObjectGridFilter::Filter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 134 · function

```
void UNetObjectGridFilter::Filter(FNetObjectFilteringParams & Params)
```

AST · строки 134–258

```
136 Объявляет — using namespace UE::Net;
138 Вызывает IRIS_PROFILER_SCOPE(UNetObjectGridFilter_Filter)
141 Объявляет — FPerConnectionInfo& ConnectionInfo = PerConnectionInfos[Params.ConnectionId];
142 Объявляет — TArray<FCellAndTimestamp, TInlineAllocator<32>> PrevCells = ConnectionInfo.RecentCells;
143 Вызывает ConnectionInfo.RecentCells.Reset()
146 Объявляет — TArray<FCellAndTimestamp, TInlineAllocator<32>> NewCells;
147 Перебор — for (FReplicationView::FView& View : Params.View.Views)
149   Объявляет — FCellAndTimestamp CellAndTimestamp;
150   Записывает в CellAndTimestamp.Timestamp значение FrameIndex
151   Вызывает CalculateCellCoord(CellAndTimestamp.Cell, View.Pos)
152   Вызывает NewCells.AddUnique(CellAndTimestamp)
154   Перебор — for (const FCellAndTimestamp& PrevCell : PrevCells)
156     Если ((PrevCell.Cell.X == CellAndTimestamp.Cell.X) & (PrevCell.Cell.Y == CellAndTimestamp.Cell.Y))
158       Вызывает PrevCells.RemoveAtSwap(static_cast<int32>(&PrevCell - PrevCells.GetData()))
159       Выходит из ближайшего цикла или switch — break;
164 Если (!Config->bUseExactCullDistance)
167   Объявляет — const uint32 MaxFrameCount = Config->ViewPosRelevancyFrameCount;
168   Перебор — for (const FCellAndTimestamp& PrevCell : PrevCells)
170     Если ((FrameIndex - PrevCell.Timestamp) > MaxFrameCount)
172       Переходит к следующей итерации — continue;
175     Вызывает NewCells.Add(PrevCell)
180 Записывает в ConnectionInfo.RecentCells значение NewCells
183 Объявляет — FNetBitArrayView AllowedObjects = Params.OutAllowedObjects;
184 Вызывает AllowedObjects.ClearAllBits()
194 Если (Config->bUseExactCullDistance)
196   Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
197     Объявляет — const uint64 StartTimeInCycles = FPlatformTime::Cycles64();
198     Объявляет — uint32 CullTestedObjects = 0;
200   Перебор — for (const FCellAndTimestamp& CellAndTimestamp : NewCells)
202     Если (FCellObjects* Objects = Cells.Find(CellAndTimestamp.Cell))
204       Перебор — for (const UE::Net::FInternalNetRefIndex ObjectIndex : Objects->ObjectIndices)
206         Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectIndex]);
207         Объявляет — const FPerObjectInfo& PerObjectInfo = ObjectInfos[ObjectLocationInfo.GetInfoIndex()];
209         Перебор — for (const FReplicationView::FView& View : Params.View.Views)
211           Объявляет — const double DistSq = PerObjectInfo.GetCullDistanceSq();
212           Объявляет — const double ObjectToViewDistSq = FVector::DistSquared(PerObjectInfo.Position, View.Pos);
214           Если (ObjectToViewDistSq <= DistSq)
216             Вызывает ConnectionInfo.RecentObjectFrameCount.Add(ObjectIndex, PerObjectInfo.FrameCountBeforeCulling)
217             Выходит из ближайшего цикла или switch — break;
221       Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
222         Обновляет Stats.CullTestedObjects операцией += с Objects->ObjectIndices.Num()
227   Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
228     Обновляет Stats.CullTestingTimeInCycles операцией += с (FPlatformTime::Cycles64() - StartTimeInCycles)
232   Цикл — for (TMap<uint32, uint16>::TIterator It = ConnectionInfo.RecentObjectFrameCount.CreateIterator(); It; ++It)
234     Если (It->Value > 0)
236       Операция — It->Value--
237       Вызывает AllowedObjects.SetBit(It->Key)
239     Иначе
241       Вызывает It.RemoveCurrent()
245 Иначе
247   Перебор — for (const FCellAndTimestamp& CellAndTimestamp : NewCells)
249     Если (FCellObjects* Objects = Cells.Find(CellAndTimestamp.Cell))
251       Перебор — for (const uint32 ObjectIndex : Objects->ObjectIndices)
253         Вызывает AllowedObjects.SetBit(ObjectIndex)
```

<a id="sym-1489362"></a>

## UNetObjectGridFilter::PostFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 260 · function

```
void UNetObjectGridFilter::PostFilter(FNetObjectPostFilteringParams &)
```

AST · строки 260–266

```
262 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
263   Вызывает CSV_CUSTOM_STAT(Iris, CullTestingTimeInMS, FPlatformTime::ToMilliseconds64(Stats.CullTestingTimeInCycles), ECsvCustomStatOp::Set)
264   Вызывает CSV_CUSTOM_STAT(Iris, CullTestedObjectsCount, (int32)Stats.CullTestedObjects, ECsvCustomStatOp::Set)
```

<a id="sym-1489363"></a>

## UNetObjectGridFilter::AllocObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 268 · function

```
uint32 UNetObjectGridFilter::AllocObjectInfo()
```

AST · строки 268–279

```
270 Объявляет — uint32 Index = AssignedObjectInfoIndices.FindFirstZero();
271 Если (Index >= uint32(ObjectInfos.Num()))
273   Объявляет — constexpr int32 NumElementsPerChunk = ObjectInfosChunkSize/sizeof(FPerObjectInfo);
274   Вызывает ObjectInfos.Add(NumElementsPerChunk)
277 Вызывает AssignedObjectInfoIndices.SetBit(Index)
278 Возвращает Index
```

<a id="sym-1489364"></a>

## UNetObjectGridFilter::FreeObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 281 · function

```
void UNetObjectGridFilter::FreeObjectInfo(uint32 Index)
```

AST · строки 281–285

```
283 Вызывает AssignedObjectInfoIndices.ClearBit(Index)
284 Записывает в ObjectInfos[Index] значение FPerObjectInfo()
```

<a id="sym-1489365"></a>

## UNetObjectGridFilter::AddCellInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 287 · function

```
bool UNetObjectGridFilter::AddCellInfoForObject(const FObjectLocationInfo & ObjectLocationInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

AST · строки 287–329

```
290 Объявляет — FPerObjectInfo& PerObjectInfo = ObjectInfos[ObjectLocationInfo.GetInfoIndex()];
294 Вызывает PerObjectInfo.SetCullDistance(Config->DefaultCullDistance)
295 Вызывает UpdatePositionAndCullDistance(ObjectLocationInfo, PerObjectInfo, InstanceProtocol)
298 Если (MaxNetCullDistance > 0.0f && PerObjectInfo.GetCullDistance() > MaxNetCullDistance)
300   Возвращает false
303 Объявляет — FCellBox NewCellBox;
307 Вызывает CalculateCellBox(PerObjectInfo, NewCellBox)
308 Записывает в PerObjectInfo.CellBox значение NewCellBox
311 Объявляет — const UE::Net::FInternalNetRefIndex ObjectIndex = PerObjectInfo.ObjectIndex;
315 Объявляет — FCellCoord Coord;
316 Цикл — for (int32 X = NewCellBox.MinX, EndX = NewCellBox.MaxX + 1; X < EndX; ++X)
318   Записывает в Coord.X значение X
319   Цикл — for (int32 Y = NewCellBox.MinY, EndY = NewCellBox.MaxY + 1; Y < EndY; ++Y)
321     Записывает в Coord.Y значение Y
322     Объявляет — FCellObjects& Cell = Cells.FindOrAdd(Coord);
323     Вызывает Cell.ObjectIndices.Add(ObjectIndex)
328 Возвращает true
```

<a id="sym-1489366"></a>

## UNetObjectGridFilter::RemoveCellInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 331 · function

```
void UNetObjectGridFilter::RemoveCellInfoForObject(const FObjectLocationInfo & ObjectLocationInfo)
```

AST · строки 331–356

```
333 Объявляет — FPerObjectInfo& PerObjectInfo = ObjectInfos[ObjectLocationInfo.GetInfoIndex()];
335 Объявляет — const FCellBox CellBox = PerObjectInfo.CellBox;
336 Объявляет — const UE::Net::FInternalNetRefIndex ObjectIndex = PerObjectInfo.ObjectIndex;
340 Объявляет — FCellCoord Coord;
341 Цикл — for (int32 X = CellBox.MinX, EndX = CellBox.MaxX + 1; X < EndX; ++X)
343   Записывает в Coord.X значение X
344   Цикл — for (int32 Y = CellBox.MinY, EndY = CellBox.MaxY + 1; Y < EndY; ++Y)
346     Записывает в Coord.Y значение Y
347     Объявляет — FCellObjects* Cell = Cells.Find(Coord);
348     Вызывает checkSlow(Cell != nullptr)
349     Если (Cell)
351       Вызывает Cell->ObjectIndices.Remove(ObjectIndex)
```

<a id="sym-1489367"></a>

## UNetObjectGridFilter::UpdateCellInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 358 · function

```
void UNetObjectGridFilter::UpdateCellInfoForObject(const FObjectLocationInfo & ObjectLocationInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

AST · строки 358–484

```
360 Объявляет — FPerObjectInfo& PerObjectInfo = ObjectInfos[ObjectLocationInfo.GetInfoIndex()];
362 Вызывает UpdatePositionAndCullDistance(ObjectLocationInfo, PerObjectInfo, InstanceProtocol)
364 Объявляет — const FCellBox PrevCellBox = PerObjectInfo.CellBox;
365 Объявляет — FCellBox NewCellBox;
366 Вызывает CalculateCellBox(PerObjectInfo, NewCellBox)
368 Если (NewCellBox != PrevCellBox)
370   Объявляет — const UE::Net::FInternalNetRefIndex ObjectIndex = PerObjectInfo.ObjectIndex;
371   Записывает в PerObjectInfo.CellBox значение NewCellBox
374   Если (AreCellsDisjoint(NewCellBox, PrevCellBox))
378     Объявляет — FCellCoord Coord;
379     Цикл — for (int32 X = PrevCellBox.MinX, EndX = PrevCellBox.MaxX + 1; X < EndX; ++X)
381       Записывает в Coord.X значение X
382       Цикл — for (int32 Y = PrevCellBox.MinY, EndY = PrevCellBox.MaxY + 1; Y < EndY; ++Y)
384         Записывает в Coord.Y значение Y
385         Объявляет — FCellObjects* Cell = Cells.Find(Coord);
386         Вызывает checkSlow(Cell != nullptr)
387         Вызывает Cell->ObjectIndices.Remove(ObjectIndex)
394     Объявляет — FCellCoord Coord;
395     Цикл — for (int32 X = NewCellBox.MinX, EndX = NewCellBox.MaxX + 1; X < EndX; ++X)
397       Записывает в Coord.X значение X
398       Цикл — for (int32 Y = NewCellBox.MinY, EndY = NewCellBox.MaxY + 1; Y < EndY; ++Y)
400         Записывает в Coord.Y значение Y
403         Записывает в DebugUpdateCellInfo.Coord значение Coord
404         Записывает в DebugUpdateCellInfo.NewCellBox значение NewCellBox
405         Записывает в DebugUpdateCellInfo.PrevCellBox значение PrevCellBox
406         Записывает в DebugUpdateCellInfo.CellsSize значение Cells.Num()
407         Записывает в DebugUpdateCellInfo.ObjectPosition значение PerObjectInfo.Position
408         Записывает в DebugUpdateCellInfo.ObjectCullDistance значение PerObjectInfo.GetCullDistance()
410         Объявляет — FCellObjects& Cell = Cells.FindOrAdd(Coord);
411         Вызывает Cell.ObjectIndices.Add(ObjectIndex)
417   Иначе
426     Объявляет — FCellBox Overlap;
427     Записывает в Overlap.MinX значение FPlatformMath::Max(NewCellBox.MinX, PrevCellBox.MinX)
428     Записывает в Overlap.MaxX значение FPlatformMath::Min(NewCellBox.MaxX, PrevCellBox.MaxX)
429     Записывает в Overlap.MinY значение FPlatformMath::Max(NewCellBox.MinY, PrevCellBox.MinY)
430     Записывает в Overlap.MaxY значение FPlatformMath::Min(NewCellBox.MaxY, PrevCellBox.MaxY)
434     Объявляет — FCellCoord Coord;
435     Цикл — for (int32 X = PrevCellBox.MinX, EndX = PrevCellBox.MaxX + 1; X < EndX; ++X)
437       Записывает в Coord.X значение X
438       Цикл — for (int32 Y = PrevCellBox.MinY, EndY = PrevCellBox.MaxY + 1; Y < EndY; ++Y)
440         Записывает в Coord.Y значение Y
442         Если (DoesCellContainCoord(Overlap, Coord))
444           Переходит к следующей итерации — continue;
447         Объявляет — FCellObjects* Cell = Cells.Find(Coord);
448         Вызывает checkSlow(Cell != nullptr)
449         Вызывает Cell->ObjectIndices.Remove(ObjectIndex)
456     Объявляет — FCellCoord Coord;
457     Цикл — for (int32 X = NewCellBox.MinX, EndX = NewCellBox.MaxX + 1; X < EndX; ++X)
459       Записывает в Coord.X значение X
460       Цикл — for (int32 Y = NewCellBox.MinY, EndY = NewCellBox.MaxY + 1; Y < EndY; ++Y)
462         Записывает в Coord.Y значение Y
464         Если (DoesCellContainCoord(Overlap, Coord))
466           Переходит к следующей итерации — continue;
470         Записывает в DebugUpdateCellInfo.Coord значение Coord
471         Записывает в DebugUpdateCellInfo.NewCellBox значение NewCellBox
472         Записывает в DebugUpdateCellInfo.PrevCellBox значение PrevCellBox
473         Записывает в DebugUpdateCellInfo.CellsSize значение Cells.Num()
474         Записывает в DebugUpdateCellInfo.ObjectPosition значение PerObjectInfo.Position
475         Записывает в DebugUpdateCellInfo.ObjectCullDistance значение PerObjectInfo.GetCullDistance()
477         Объявляет — FCellObjects& Cell = Cells.FindOrAdd(Coord);
478         Вызывает Cell.ObjectIndices.Add(ObjectIndex)
```

<a id="sym-1489368"></a>

## UNetObjectGridFilter::UpdatePositionAndCullDistance

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 486 · function

```
void UNetObjectGridFilter::UpdatePositionAndCullDistance(const UNetObjectGridFilter::FObjectLocationInfo & ObjectLocationInfo,UNetObjectGridFilter::FPerObjectInfo & PerObjectInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

Передаёт управление UpdateObjectInfo с аргументами PerObjectInfo, ObjectLocationInfo, InstanceProtocol. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает UpdateObjectInfo(PerObjectInfo, ObjectLocationInfo, InstanceProtocol)
```

<a id="sym-1489369"></a>

## UNetObjectGridFilter::CalculateCellBox

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 491 · function

```
void UNetObjectGridFilter::CalculateCellBox(const UNetObjectGridFilter::FPerObjectInfo & PerObjectInfo,UNetObjectGridFilter::FCellBox & OutCellBox)
```

AST · строки 491–521

```
494 Объявляет — const double CullDistance = FMath::Min(FMath::Max(PerObjectInfo.GetCullDistance(), MaxNetCullDistance), PerObjectInfo.GetCullDistance());
495 Объявляет — const FVector Position = PerObjectInfo.Position;
497 Вызывает ensureMsgf(!Position.ContainsNaN(), TEXT("Calculating grid cell box based off a position with a NaN for object: %s"), ToCStr(GetNetRefIndexManager().PrintObjectFromIndex(PerObjectInfo.ObjectIndex)))
499 Объявляет — FVector MinPosition = Position - CullDistance;
500 Объявляет — FVector MaxPosition = Position + CullDistance;
503 Записывает в MinPosition значение MinPosition.ComponentMax(MinWorldPos)
504 Записывает в MaxPosition значение MaxPosition.ComponentMin(MaxWorldPos)
506 Объявляет — const int64 MinX = FPlatformMath::FloorToInt(MinPosition.X/Config->CellSizeX);
507 Объявляет — const int64 MinY = FPlatformMath::FloorToInt(MinPosition.Y/Config->CellSizeY);
508 Объявляет — const int64 MaxX = FPlatformMath::FloorToInt(MaxPosition.X/Config->CellSizeX);
509 Объявляет — const int64 MaxY = FPlatformMath::FloorToInt(MaxPosition.Y/Config->CellSizeY);
511 Объявляет — FCellBox CellBox;
512 Записывает в CellBox.MinX значение static_cast<int32>(MinX)
513 Записывает в CellBox.MinY значение static_cast<int32>(MinY)
514 Записывает в CellBox.MaxX значение static_cast<int32>(MaxX)
515 Записывает в CellBox.MaxY значение static_cast<int32>(MaxY)
518 Вызывает checkSlow(MinX == CellBox.MinX && MinY == CellBox.MinY && MaxX == CellBox.MaxX && MaxY == CellBox.MaxY)
520 Записывает в OutCellBox значение CellBox
```

<a id="sym-1489370"></a>

## UNetObjectGridFilter::CalculateCellCoord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 523 · function

```
void UNetObjectGridFilter::CalculateCellCoord(UNetObjectGridFilter::FCellCoord & OutCoord,const FVector & Pos)
```

AST · строки 523–530

```
525 Объявляет — FCellCoord Coord;
526 Записывает в Coord.X значение static_cast<int32>(FPlatformMath::FloorToInt(Pos.X/Config->CellSizeX))
527 Записывает в Coord.Y значение static_cast<int32>(FPlatformMath::FloorToInt(Pos.Y/Config->CellSizeY))
529 Записывает в OutCoord значение Coord
```

<a id="sym-1489371"></a>

## UNetObjectGridFilter::AreCellsDisjoint

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 532 · function

```
bool UNetObjectGridFilter::AreCellsDisjoint(const UNetObjectGridFilter::FCellBox & A,const UNetObjectGridFilter::FCellBox & B)
```

AST · строки 532–535

```
534 Возвращает (A.MinX > B.MaxX) | (A.MaxX < B.MinX) | (A.MinY > B.MaxY) | (A.MaxY < B.MinY)
```

<a id="sym-1489372"></a>

## UNetObjectGridFilter::DoesCellContainCoord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 537 · function

```
bool UNetObjectGridFilter::DoesCellContainCoord(const UNetObjectGridFilter::FCellBox & Cell,const UNetObjectGridFilter::FCellCoord & Coord)
```

AST · строки 537–540

```
539 Возвращает (Coord.X >= Cell.MinX) & (Coord.X <= Cell.MaxX) & (Coord.Y >= Cell.MinY) & (Coord.Y <= Cell.MaxY)
```

<a id="sym-1489373"></a>

## UNetObjectGridFilter::PrintDebugInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 542 · function

```
FString UNetObjectGridFilter::PrintDebugInfoForObject(const FDebugInfoParams & Params,uint32 ObjectIndex) const
```

AST · строки 542–566

```
544 Объявляет — using namespace UE::Net;
546 Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectIndex]);
548 Объявляет — const FPerObjectInfo& PerObjectInfo = ObjectInfos[ObjectLocationInfo.GetInfoIndex()];
550 Объявляет — const FPerConnectionInfo* const PerConnectionInfo = PerConnectionInfos.IsValidIndex(Params.ConnectionId) ? &PerConnectionInfos[Params.ConnectionId] : nullptr;
551 Объявляет — const uint16* CulledFrameCountPtr = PerConnectionInfo ? PerConnectionInfo->RecentObjectFrameCount.Find(ObjectIndex) : nullptr;
552 Объявляет — const uint16 CulledFrameCount = CulledFrameCountPtr ? *CulledFrameCountPtr : 0;
554 Объявляет — double Dist2d = DOUBLE_BIG_NUMBER;
555 Объявляет — double DistZ = DOUBLE_BIG_NUMBER;
557 Перебор — for (const FReplicationView::FView& View : Params.View.Views)
559   Записывает в Dist2d значение FMath::Min(FVector::Dist2D(PerObjectInfo.Position, View.Pos), Dist2d)
560   Записывает в DistZ значение FMath::Min(FMath::Abs(PerObjectInfo.Position.Z - View.Pos.Z), DistZ)
563 Возвращает FString::Printf(TEXT("[GridFilter] Dist2D: %.2f, CullDistance: %.2f, CulledFrameCount: %u, DistZ: %.2f, Pos: %s"), Dist2d, PerObjectInfo.GetCullDistance(), CulledFrameCount, DistZ, *PerObjectInfo.Position.ToCompactString() )
```

<a id="sym-1489374"></a>

## UNetObjectGridWorldLocFilter::OnInit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 573 · function

```
void UNetObjectGridWorldLocFilter::OnInit(const FNetObjectFilterInitParams & Params)
```

AST · строки 573–578

```
575 Вызывает Super::OnInit(Params)
577 Записывает в WorldLocations значение &Params.ReplicationSystem->GetWorldLocations()
```

<a id="sym-1489375"></a>

## UNetObjectGridWorldLocFilter::OnDeinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 580 · function

```
void UNetObjectGridWorldLocFilter::OnDeinit()
```

AST · строки 580–585

```
582 Записывает в WorldLocations значение nullptr
584 Вызывает Super::OnDeinit()
```

<a id="sym-1489376"></a>

## UNetObjectGridWorldLocFilter::PreFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 587 · function

```
void UNetObjectGridWorldLocFilter::PreFilter(FNetObjectPreFilteringParams & Params)
```

AST · строки 587–601

```
589 Вызывает Super::PreFilter(Params)
592 Объявляет — auto UpdateCells = [this, &Params](uint32 ObjectIndex) { const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectIndex]); this->UpdateCellInfoForObject(ObjectLocationInfo, static_cast<const UE::Net::FReplicationInstanceProtocol*>(nullptr)); };
599 Объявляет — UE::Net::FNetBitArrayView ObjectsWithDirtyWorldLocations = WorldLocations->GetObjectsWithDirtyInfo();
600 Вызывает UE::Net::FNetBitArrayView::ForAllSetBits(GetFilteredObjects(), ObjectsWithDirtyWorldLocations, UE::Net::FNetBitArrayBase::AndOp, UpdateCells)
```

<a id="sym-1489377"></a>

## UNetObjectGridWorldLocFilter::PreFilter::__anon57db7fa00102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 593 · function

```
UNetObjectGridWorldLocFilter::PreFilter::__anon57db7fa00102(uint32 ObjectIndex)
```

Лямбда AST · строки 593–596

```
592 Захват лямбды — [this, &Params]
594 Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectIndex]);
595 Вызывает this->UpdateCellInfoForObject(ObjectLocationInfo, static_cast<const UE::Net::FReplicationInstanceProtocol*>(nullptr))
```

<a id="sym-1489378"></a>

## UNetObjectGridWorldLocFilter::UpdateObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 603 · function

```
void UNetObjectGridWorldLocFilter::UpdateObjectInfo(UNetObjectGridFilter::FPerObjectInfo & PerObjectInfo,const UNetObjectGridFilter::FObjectLocationInfo & ObjectLocationInfo,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

AST · строки 603–612

```
605 Объявляет — const TOptional<UE::Net::FWorldLocations::FWorldInfo> Info = WorldLocations->GetWorldInfo(PerObjectInfo.ObjectIndex);
607 Если (Info)
609   Записывает в PerObjectInfo.Position значение Info->WorldLocation
610   Вызывает PerObjectInfo.SetCullDistance(Info->CullDistance)
```

<a id="sym-1489379"></a>

## UNetObjectGridWorldLocFilter::BuildObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGridFilter.cpp, строка 614 · function

```
bool UNetObjectGridWorldLocFilter::BuildObjectInfo(uint32 ObjectIndex,FNetObjectFilterAddObjectParams & Params)
```

AST · строки 614–619

```
616 Вызывает checkf(WorldLocations->HasInfoForObject(ObjectIndex), TEXT("UNetObjectGridWorldLocFilter only supports objects with valid world location data."))
618 Возвращает true
```

<a id="sym-1489380"></a>

## UE::Net::Private::FNetObjectGroups::FNetObjectGroups

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 24 · function

```
UE::Net::Private::FNetObjectGroups::FNetObjectGroups()
```

AST · строки 24–31

```
25 Инициализирует — : CurrentEpoch((++NetObjectGroupsInternal::NextEpoch) & FNetObjectGroupHandle::EpochMask)
27 Если (CurrentEpoch == 0U)
29   Вызывает UE_LOGF(LogIris, Warning, "FNetObjectGroups::Epoch wraparound detected.")
```

<a id="sym-1489381"></a>

## UE::Net::Private::FNetObjectGroups::~FNetObjectGroups

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 33 · function

```
UE::Net::Private::FNetObjectGroups::~FNetObjectGroups()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1489382"></a>

## UE::Net::Private::FNetObjectGroups::IsMemberOf

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 37 · function

```
bool UE::Net::Private::FNetObjectGroups::IsMemberOf(const FNetObjectGroupMembership & Target,FNetObjectGroupHandle Group)
```

Возвращает результат Target.ContainsMembership с аргументами Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Target.ContainsMembership(Group)
```

<a id="sym-1489383"></a>

## UE::Net::Private::FNetObjectGroups::AddGroupMembership

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 42 · function

```
bool UE::Net::Private::FNetObjectGroups::AddGroupMembership(FNetObjectGroupMembership & Target,FNetObjectGroupHandle Group)
```

AST · строки 42–52

```
44 Если (!Target.ContainsMembership(Group))
46   Вызывает Target.AddMembership(Group)
48   Возвращает true
51 Возвращает false
```

<a id="sym-1489384"></a>

## UE::Net::Private::FNetObjectGroups::ResetGroupMembership

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 54 · function

```
void UE::Net::Private::FNetObjectGroups::ResetGroupMembership(FNetObjectGroupMembership & Target)
```

Передаёт управление Target.ResetMemberships без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Target.ResetMemberships()
```

<a id="sym-1489385"></a>

## UE::Net::Private::FNetObjectGroups::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 59 · function

```
void UE::Net::Private::FNetObjectGroups::Init(const FNetObjectGroupInitParams & Params)
```

AST · строки 59–71

```
61 Записывает в NetRefHandleManager значение Params.NetRefHandleManager
63 Вызывает ensureMsgf(Params.MaxGroupCount <= FNetObjectGroupHandle::MaxGroupIndexCount, TEXT("MaxGroupCount cannot exceed %u"), FNetObjectGroupHandle::MaxGroupIndexCount)
64 Записывает в MaxGroupCount значение FMath::Clamp<uint32>(Params.MaxGroupCount, 0U, FNetObjectGroupHandle::MaxGroupIndexCount)
67 Вызывает Groups.Add(FNetObjectGroup())
69 Вызывает GroupMemberships.SetNum(Params.MaxInternalNetRefIndex)
70 Вызывает GroupFilteredOutObjects.Init(Params.MaxInternalNetRefIndex)
```

<a id="sym-1489386"></a>

## UE::Net::Private::FNetObjectGroups::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 73 · function

```
void UE::Net::Private::FNetObjectGroups::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 73–77

```
75 Вызывает GroupMemberships.SetNum(NewMaxInternalIndex)
76 Вызывает GroupFilteredOutObjects.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-1489387"></a>

## UE::Net::Private::FNetObjectGroups::CreateGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 79 · function

```
FNetObjectGroupHandle UE::Net::Private::FNetObjectGroups::CreateGroup(FName InGroupName)
```

AST · строки 79–122

```
81 Объявляет — const bool bCanCreateGroup = (uint32)Groups.Num() < MaxGroupCount;
83 Если (!bCanCreateGroup)
85   Вызывает UE_LOGF(LogIrisGroup, Warning, "Maximum allowed groups allocated: %u. Group: %ls cannot be created", MaxGroupCount, *InGroupName.ToString())
86   Вызывает ensureMsgf(false, TEXT("FNetObjectGroups::CreateGroup: Maximum allowed groups allocated."))
87   Возвращает FNetObjectGroupHandle()
91 Если (InGroupName == NAME_None)
93   Записывает в InGroupName значение FName(TEXT("NetObjectGroup"), AutogeneratedGroupNameId++)
98 Объявляет — const FNetObjectGroupHandle ExistingGroup = FindGroupHandle(InGroupName);
99 Если (ExistingGroup.IsValid())
101   Вызывает UE_LOGF(LogIrisGroup, Warning, "Tried to create a group named: %ls. But this name was already registered to groupHandle: %u", *InGroupName.ToString(), ExistingGroup.GetGroupIndex())
102   Вызывает ensureMsgf(false, TEXT("FNetObjectGroups::CreateGroup: Group name %s is already registered"), *InGroupName.ToString())
103   Возвращает FNetObjectGroupHandle()
108 Объявляет — const uint32 NewGroupId = NextGroupUniqueId++;
110 Объявляет — const uint32 Index = (uint32)Groups.Emplace(FNetObjectGroup{.GroupName = InGroupName, .GroupId = NewGroupId});
112 Вызывает UE_LOGF(LogIrisGroup, Verbose, "Created GroupHandle named: %ls Index: %u Id: %u", *InGroupName.ToString(), Index, NewGroupId)
114 Объявляет — FNetObjectGroupHandle GroupHandle;
115 Записывает в GroupHandle.Index значение static_cast<FNetObjectGroupHandle::FGroupIndexType>(Index)
116 Записывает в GroupHandle.Epoch значение CurrentEpoch
117 Записывает в GroupHandle.UniqueId значение NewGroupId
119 Вызывает ensureMsgf(NextGroupUniqueId != 0, TEXT("We created more than MAX_uint32 unique NetGroups. An Id overflow occured and it may cause conflicts with existing handles."))
121 Возвращает GroupHandle
```

<a id="sym-1489388"></a>

## UE::Net::Private::FNetObjectGroups::DestroyGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 124 · function

```
void UE::Net::Private::FNetObjectGroups::DestroyGroup(FNetObjectGroupHandle GroupHandle)
```

AST · строки 124–135

```
126 Если (IsValidGroup(GroupHandle))
128   Объявляет — FNetObjectGroup& Group = Groups[GroupHandle.GetGroupIndex()];
130   Вызывает UE_LOGF(LogIrisGroup, Verbose, "Destroyed GroupHandle named: %ls Index: %u Id: %u", *Group.GroupName.ToString(), GroupHandle.Index, Group.GroupId)
132   Вызывает ClearGroup(GroupHandle)
133   Вызывает Groups.RemoveAt(GroupHandle.GetGroupIndex())
```

<a id="sym-1489389"></a>

## UE::Net::Private::FNetObjectGroups::ClearGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 137 · function

```
void UE::Net::Private::FNetObjectGroups::ClearGroup(FNetObjectGroupHandle GroupHandle)
```

AST · строки 137–151

```
139 Если (IsValidGroup(GroupHandle))
141   Объявляет — FNetObjectGroup& Group = Groups[GroupHandle.GetGroupIndex()];
143   Перебор — for (FInternalNetRefIndex InternalIndex : Group.Members)
145     Вызывает checkSlow(IsMemberOf(GroupMemberships[InternalIndex], GroupHandle))
146     Вызывает GroupMemberships[InternalIndex].RemoveMembership(GroupHandle)
149   Вызывает Group.Members.Empty()
```

<a id="sym-1489390"></a>

## UE::Net::Private::FNetObjectGroups::GetGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 153 · function

```
const FNetObjectGroup * UE::Net::Private::FNetObjectGroups::GetGroup(FNetObjectGroupHandle GroupHandle) const
```

AST · строки 153–156

```
155 Возвращает IsValidGroup(GroupHandle) ? &Groups[GroupHandle.GetGroupIndex()] : nullptr
```

<a id="sym-1489391"></a>

## UE::Net::Private::FNetObjectGroups::GetGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 158 · function

```
FNetObjectGroup * UE::Net::Private::FNetObjectGroups::GetGroup(FNetObjectGroupHandle GroupHandle)
```

AST · строки 158–161

```
160 Возвращает IsValidGroup(GroupHandle) ? &Groups[GroupHandle.GetGroupIndex()] : nullptr
```

<a id="sym-1489392"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 163 · function

```
const FNetObjectGroup * UE::Net::Private::FNetObjectGroups::GetGroupFromIndex(FNetObjectGroupHandle::FGroupIndexType GroupIndex) const
```

AST · строки 163–166

```
165 Возвращает (GroupIndex != FNetObjectGroupHandle::InvalidNetObjectGroupIndex && Groups.IsValidIndex(GroupIndex)) ? &Groups[GroupIndex] : nullptr
```

<a id="sym-1489393"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 168 · function

```
FNetObjectGroup * UE::Net::Private::FNetObjectGroups::GetGroupFromIndex(FNetObjectGroupHandle::FGroupIndexType GroupIndex)
```

AST · строки 168–171

```
170 Возвращает (GroupIndex != FNetObjectGroupHandle::InvalidNetObjectGroupIndex && Groups.IsValidIndex(GroupIndex)) ? &Groups[GroupIndex] : nullptr
```

<a id="sym-1489394"></a>

## UE::Net::Private::FNetObjectGroups::GetHandleFromGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 173 · function

```
FNetObjectGroupHandle UE::Net::Private::FNetObjectGroups::GetHandleFromGroup(const FNetObjectGroup * InGroup) const
```

AST · строки 173–177

```
175 Вызывает check(InGroup)
176 Возвращает FNetObjectGroupHandle(GetIndexFromGroup(InGroup), CurrentEpoch, InGroup->GroupId)
```

<a id="sym-1489395"></a>

## UE::Net::Private::FNetObjectGroups::Contains

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 179 · function

```
bool UE::Net::Private::FNetObjectGroups::Contains(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex InternalIndex) const
```

AST · строки 179–191

```
182 Объявляет — const FNetObjectGroup* Group = GetGroup(GroupHandle);
183 Если (!Group)
185   Возвращает false
188 Вызывает checkSlow(InternalIndex == 0U || (Group->Members.Contains(InternalIndex) == IsMemberOf(GroupMemberships[InternalIndex], GroupHandle)))
190 Возвращает InternalIndex ? IsMemberOf(GroupMemberships[InternalIndex], GroupHandle) : false
```

<a id="sym-1489396"></a>

## UE::Net::Private::FNetObjectGroups::AddToGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 193 · function

```
void UE::Net::Private::FNetObjectGroups::AddToGroup(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex InternalIndex)
```

AST · строки 193–227

```
195 Если (InternalIndex == InvalidInternalNetRefIndex)
197   Завершает вызов без значения
200 Объявляет — FNetObjectGroup* Group = GetGroup(GroupHandle);
201 Если (!Group)
203   Вызывает UE_LOGF(LogIrisGroup, Warning, "FNetObjectGroups::AddToGroup received invalid group (Index: %u Id: %u). Cannot add %ls to it.", GroupHandle.Index, GroupHandle.UniqueId, *NetRefHandleManager->PrintObjectFromIndex(InternalIndex))
204   Завершает вызов без значения
207 Вызывает UE_LOGF(LogIrisGroup, Verbose, "FNetObjectGroups::AddToGroup Adding %ls to Group %ls (Index: %u Id: %u)", *NetRefHandleManager->PrintObjectFromIndex(InternalIndex), *GetGroupName(GroupHandle).ToString(), GroupHandle.Index, GroupHandle.UniqueId)
210 Объявляет — FNetObjectGroupMembership& Membership = GroupMemberships[InternalIndex];
211 Если (AddGroupMembership(Membership, GroupHandle))
213   Вызывает Group->Members.AddUnique(InternalIndex)
215   Если (IsFilterGroup(*Group))
217     Вызывает GroupFilteredOutObjects.SetBit(InternalIndex)
220   Если (CVarEnsureIfNumGroupMembershipsExceedsNum > 0 && Membership.NumMemberships() > CVarEnsureIfNumGroupMembershipsExceedsNum)
222     Вызывает UE_LOGF(LogIrisGroup, Error, "FNetObjectGroups::AddGroupMembership Unexpected high num groupmemberships for group %ls (Index: %u Id: %u) NetObject %ls is member of %d groups.", *GetGroupName(GroupHandle).ToString(), GroupHandle.Index, GroupHandle.UniqueId, *NetRefHandleManager->PrintObjectFromIndex(InternalIndex), Membership.NumMemberships())
224     Вызывает ensure(false)
```

<a id="sym-1489397"></a>

## UE::Net::Private::FNetObjectGroups::RemoveFromGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 229 · function

```
void UE::Net::Private::FNetObjectGroups::RemoveFromGroup(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex InternalIndex)
```

AST · строки 229–257

```
231 Если (InternalIndex == InvalidInternalNetRefIndex)
233   Завершает вызов без значения
236 Объявляет — FNetObjectGroup* Group = GetGroup(GroupHandle);
237 Если (!Group)
239   Вызывает UE_LOGF(LogIrisGroup, Warning, "FNetObjectGroups::RemoveFromGroup received invalid group (Index: %u Id: %u). Cannot remove %ls from it.", GroupHandle.Index, GroupHandle.UniqueId, *NetRefHandleManager->PrintObjectFromIndex(InternalIndex))
240   Завершает вызов без значения
243 Вызывает UE_LOGF(LogIrisGroup, Verbose, "FNetObjectGroups::RemoveFromGroup Removing %ls from Group %ls (Index: %u Id: %u)", *NetRefHandleManager->PrintObjectFromIndex(InternalIndex), *GetGroupName(GroupHandle).ToString(), GroupHandle.Index, GroupHandle.UniqueId)
246 Объявляет — FNetObjectGroupMembership& GroupMembership = GroupMemberships[InternalIndex];
247 Вызывает checkSlow(IsMemberOf(GroupMembership, GroupHandle))
249 Вызывает GroupMembership.RemoveMembership(GroupHandle)
250 Вызывает Group->Members.RemoveSingle(InternalIndex)
253 Если (!IsInAnyFilterGroup(GroupMembership))
255   Вызывает GroupFilteredOutObjects.ClearBit(InternalIndex)
```

<a id="sym-1489398"></a>

## UE::Net::Private::FNetObjectGroups::AddExclusionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 259 · function

```
void UE::Net::Private::FNetObjectGroups::AddExclusionFilterTrait(FNetObjectGroupHandle GroupHandle)
```

AST · строки 259–276

```
261 Если (FNetObjectGroup* Group = GetGroup(GroupHandle))
263   Если (!IsFilterGroup(*Group))
265     Вызывает UE_LOGF(LogIrisGroup, Verbose, "FNetObjectGroups::AddExclusionFilterTrait to Group %ls (GroupIndex: %u)", *GetGroupName(GroupHandle).ToString(), GroupHandle.GetGroupIndex())
267     Обновляет Group->Traits операцией |= с ENetObjectGroupTraits::IsExclusionFiltering
270     Перебор — for (FInternalNetRefIndex MemberIndex : Group->Members)
272       Вызывает GroupFilteredOutObjects.SetBit(MemberIndex)
```

<a id="sym-1489399"></a>

## UE::Net::Private::FNetObjectGroups::RemoveExclusionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 278 · function

```
void UE::Net::Private::FNetObjectGroups::RemoveExclusionFilterTrait(FNetObjectGroupHandle GroupHandle)
```

AST · строки 278–303

```
280 Объявляет — FNetObjectGroup* Group = GetGroup(GroupHandle);
281 Если (Group == nullptr)
283   Завершает вызов без значения
286 Если (!IsExclusionFilterGroup(*Group))
288   Завершает вызов без значения
291 Вызывает UE_LOGF(LogIrisGroup, Verbose, "FNetObjectGroups::RemoveExclusionFilterTrait to Group %ls (GroupIndex: %u)", *GetGroupName(GroupHandle).ToString(), GroupHandle.GetGroupIndex())
293 Обновляет Group->Traits операцией &= с ~(ENetObjectGroupTraits::IsExclusionFiltering)
295 Перебор — for (FInternalNetRefIndex MemberIndex : Group->Members)
298   Если (!IsInAnyFilterGroup(GroupMemberships[MemberIndex]))
300     Вызывает GroupFilteredOutObjects.ClearBit(MemberIndex)
```

<a id="sym-1489400"></a>

## UE::Net::Private::FNetObjectGroups::AddInclusionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 305 · function

```
void UE::Net::Private::FNetObjectGroups::AddInclusionFilterTrait(FNetObjectGroupHandle GroupHandle)
```

AST · строки 305–315

```
307 Если (FNetObjectGroup* Group = GetGroup(GroupHandle))
310   Если (!IsFilterGroup(*Group))
312     Обновляет Group->Traits операцией |= с ENetObjectGroupTraits::IsInclusionFiltering
```

<a id="sym-1489401"></a>

## UE::Net::Private::FNetObjectGroups::RemoveInclusionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 317 · function

```
void UE::Net::Private::FNetObjectGroups::RemoveInclusionFilterTrait(FNetObjectGroupHandle GroupHandle)
```

AST · строки 317–327

```
319 Объявляет — FNetObjectGroup* Group = GetGroup(GroupHandle);
320 Если (Group == nullptr)
322   Завершает вызов без значения
326 Обновляет Group->Traits операцией &= с ~(ENetObjectGroupTraits::IsInclusionFiltering)
```

<a id="sym-1489402"></a>

## UE::Net::Private::FNetObjectGroups::IsFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 329 · function

```
bool UE::Net::Private::FNetObjectGroups::IsFilterGroup(FNetObjectGroupHandle GroupHandle) const
```

AST · строки 329–337

```
331 Если (const FNetObjectGroup* Group = GetGroup(GroupHandle))
333   Возвращает EnumHasAnyFlags(Group->Traits, ENetObjectGroupTraits::IsExclusionFiltering | ENetObjectGroupTraits::IsInclusionFiltering)
336 Возвращает false
```

<a id="sym-1489403"></a>

## UE::Net::Private::FNetObjectGroups::IsInAnyFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 339 · function

```
bool UE::Net::Private::FNetObjectGroups::IsInAnyFilterGroup(const FNetObjectGroupMembership & GroupMembership) const
```

AST · строки 339–353

```
341 Перебор — for (FNetObjectGroupHandle::FGroupIndexType AssignedGroupIndex : GroupMembership.GetGroupIndexes())
343   Если (const FNetObjectGroup* Group = GetGroupFromIndex(AssignedGroupIndex))
345     Если (IsFilterGroup(*Group))
347       Возвращает true
352 Возвращает false
```

<a id="sym-1489404"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupIndexesOfNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 355 · function

```
const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> UE::Net::Private::FNetObjectGroups::GetGroupIndexesOfNetObject(FInternalNetRefIndex InternalIndex) const
```

AST · строки 355–363

```
357 Если (ensure(GroupMemberships.IsValidIndex(InternalIndex)))
359   Возвращает GroupMemberships[InternalIndex].GetGroupIndexes()
362 Возвращает TArrayView<const FNetObjectGroupHandle::FGroupIndexType>()
```

<a id="sym-1489405"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupHandlesOfNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.cpp, строка 365 · function

```
void UE::Net::Private::FNetObjectGroups::GetGroupHandlesOfNetObject(FInternalNetRefIndex InternalIndex,TArray<FNetObjectGroupHandle> & OutHandles) const
```

AST · строки 365–377

```
367 Если (ensure(GroupMemberships.IsValidIndex(InternalIndex)))
369   Объявляет — const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> GroupIndexes = GroupMemberships[InternalIndex].GetGroupIndexes();
370   Вызывает OutHandles.Reserve(GroupIndexes.Num())
372   Перебор — for (FNetObjectGroupHandle::FGroupIndexType AssignedGroupIndex : GroupIndexes)
374     Вызывает OutHandles.Add(GetHandleFromIndex(AssignedGroupIndex))
```

<a id="sym-1489406"></a>

## UE::Net::Private::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 33 · prototype

```
UE::Net::Private::ENUM_CLASS_FLAGS(ENetObjectGroupTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1489407"></a>

## UE::Net::Private::FNetObjectGroups::FNetObjectGroups

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 56 · prototype

```
UE::Net::Private::FNetObjectGroups::FNetObjectGroups()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489380)

<a id="sym-1489408"></a>

## UE::Net::Private::FNetObjectGroups::~FNetObjectGroups

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 57 · prototype

```
UE::Net::Private::FNetObjectGroups::~FNetObjectGroups()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489381)

<a id="sym-1489409"></a>

## UE::Net::Private::FNetObjectGroups::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 59 · prototype

```
void UE::Net::Private::FNetObjectGroups::Init(const FNetObjectGroupInitParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489385)

<a id="sym-1489410"></a>

## UE::Net::Private::FNetObjectGroups::CreateGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 61 · prototype

```
FNetObjectGroupHandle UE::Net::Private::FNetObjectGroups::CreateGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489387)

<a id="sym-1489411"></a>

## UE::Net::Private::FNetObjectGroups::DestroyGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 62 · prototype

```
void UE::Net::Private::FNetObjectGroups::DestroyGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489388)

<a id="sym-1489412"></a>

## UE::Net::Private::FNetObjectGroups::ClearGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 64 · prototype

```
void UE::Net::Private::FNetObjectGroups::ClearGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489389)

<a id="sym-1489413"></a>

## UE::Net::Private::FNetObjectGroups::FindGroupHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 66 · prototype

```
FNetObjectGroupHandle UE::Net::Private::FNetObjectGroups::FindGroupHandle(FName GroupName) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489455)

<a id="sym-1489414"></a>

## UE::Net::Private::FNetObjectGroups::GetGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 68 · prototype

```
const FNetObjectGroup * UE::Net::Private::FNetObjectGroups::GetGroup(FNetObjectGroupHandle GroupHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489390)

<a id="sym-1489415"></a>

## UE::Net::Private::FNetObjectGroups::GetGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 69 · prototype

```
FNetObjectGroup * UE::Net::Private::FNetObjectGroups::GetGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489391)

<a id="sym-1489416"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 71 · prototype

```
const FNetObjectGroup * UE::Net::Private::FNetObjectGroups::GetGroupFromIndex(FNetObjectGroupHandle::FGroupIndexType GroupIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489392)

<a id="sym-1489417"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 72 · prototype

```
FNetObjectGroup * UE::Net::Private::FNetObjectGroups::GetGroupFromIndex(FNetObjectGroupHandle::FGroupIndexType GroupIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489393)

<a id="sym-1489418"></a>

## UE::Net::Private::FNetObjectGroups::GetHandleFromGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 74 · prototype

```
FNetObjectGroupHandle UE::Net::Private::FNetObjectGroups::GetHandleFromGroup(const FNetObjectGroup * InGroup) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489394)

<a id="sym-1489419"></a>

## UE::Net::Private::FNetObjectGroups::GetHandleFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 75 · prototype

```
FNetObjectGroupHandle UE::Net::Private::FNetObjectGroups::GetHandleFromIndex(FNetObjectGroupHandle::FGroupIndexType GroupIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489456)

<a id="sym-1489420"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 77 · prototype

```
FName UE::Net::Private::FNetObjectGroups::GetGroupName(FNetObjectGroupHandle GroupHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489458)

<a id="sym-1489421"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupNameString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 78 · prototype

```
FString UE::Net::Private::FNetObjectGroups::GetGroupNameString(FNetObjectGroupHandle GroupHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489459)

<a id="sym-1489422"></a>

## UE::Net::Private::FNetObjectGroups::IsValidGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 80 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsValidGroup(FNetObjectGroupHandle GroupHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489451)

<a id="sym-1489423"></a>

## UE::Net::Private::FNetObjectGroups::Contains

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 82 · prototype

```
bool UE::Net::Private::FNetObjectGroups::Contains(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489395)

<a id="sym-1489424"></a>

## UE::Net::Private::FNetObjectGroups::AddToGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 83 · prototype

```
void UE::Net::Private::FNetObjectGroups::AddToGroup(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489396)

<a id="sym-1489425"></a>

## UE::Net::Private::FNetObjectGroups::RemoveFromGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 84 · prototype

```
void UE::Net::Private::FNetObjectGroups::RemoveFromGroup(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489397)

<a id="sym-1489426"></a>

## UE::Net::Private::FNetObjectGroups::AddExclusionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 87 · prototype

```
void UE::Net::Private::FNetObjectGroups::AddExclusionFilterTrait(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489398)

Комментарий исходника

```
Called when a group is to be used as an exclusion filter group
```

<a id="sym-1489427"></a>

## UE::Net::Private::FNetObjectGroups::RemoveExclusionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 90 · prototype

```
void UE::Net::Private::FNetObjectGroups::RemoveExclusionFilterTrait(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489399)

Комментарий исходника

```
Called when a group is no longer used as an exclusion filter group
```

<a id="sym-1489428"></a>

## UE::Net::Private::FNetObjectGroups::AddInclusionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 93 · prototype

```
void UE::Net::Private::FNetObjectGroups::AddInclusionFilterTrait(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489400)

Комментарий исходника

```
Called when a group is to be used as an inclusion filter group
```

<a id="sym-1489429"></a>

## UE::Net::Private::FNetObjectGroups::RemoveInclusionFilterTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 96 · prototype

```
void UE::Net::Private::FNetObjectGroups::RemoveInclusionFilterTrait(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489401)

Комментарий исходника

```
Called when a group is no longer used as an inclusion filter group
```

<a id="sym-1489430"></a>

## UE::Net::Private::FNetObjectGroups::IsFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 99 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsFilterGroup(FNetObjectGroupHandle GroupHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489402)

Комментарий исходника

```
Does the group have a filter trait, either exclusion or inclusion
```

<a id="sym-1489431"></a>

## UE::Net::Private::FNetObjectGroups::IsExclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 102 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsExclusionFilterGroup(FNetObjectGroupHandle GroupHandle) const
```

Комментарий исходника

```
Does the group have the exclusion filter trait
```

<a id="sym-1489432"></a>

## UE::Net::Private::FNetObjectGroups::IsInclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 105 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsInclusionFilterGroup(FNetObjectGroupHandle GroupHandle) const
```

Комментарий исходника

```
Does the group have the inclusion filter trait
```

<a id="sym-1489433"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupIndexesOfNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 108 · prototype

```
const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> UE::Net::Private::FNetObjectGroups::GetGroupIndexesOfNetObject(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489404)

Комментарий исходника

```
Get a reference to the indexes of all groups that the NetObject is a member of
```

<a id="sym-1489434"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupHandlesOfNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 111 · prototype

```
void UE::Net::Private::FNetObjectGroups::GetGroupHandlesOfNetObject(FInternalNetRefIndex InternalIndex,TArray<FNetObjectGroupHandle> & OutHandles) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489405)

Комментарий исходника

```
Get a list of all group handles the NetObject is a member of
```

<a id="sym-1489435"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupFilteredOutObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 114 · function

```
const FNetBitArrayView UE::Net::Private::FNetObjectGroups::GetGroupFilteredOutObjects() const
```

Возвращает результат MakeNetBitArrayView с аргументами GroupFilteredOutObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает MakeNetBitArrayView(GroupFilteredOutObjects)
```

<a id="sym-1489436"></a>

## UE::Net::Private::FNetObjectGroups::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 117 · prototype

```
void UE::Net::Private::FNetObjectGroups::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489386)

Комментарий исходника

```
Called when the maximum InternalNetRefIndex increased and we need to realloc our lists
```

<a id="sym-1489437"></a>

## UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::ContainsMembership

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 129 · function

```
bool UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::ContainsMembership(FNetObjectGroupHandle InGroupHandle) const
```

AST · строки 129–129

```
129 Возвращает GroupIndexes.Contains(InGroupHandle.GetGroupIndex())
```

<a id="sym-1489438"></a>

## UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::AddMembership

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 130 · function

```
void UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::AddMembership(FNetObjectGroupHandle InGroupHandle)
```

AST · строки 130–130

```
130 Вызывает GroupIndexes.Add(InGroupHandle.GetGroupIndex())
```

<a id="sym-1489439"></a>

## UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::RemoveMembership

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 131 · function

```
void UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::RemoveMembership(FNetObjectGroupHandle InGroupHandle)
```

AST · строки 131–131

```
131 Вызывает GroupIndexes.RemoveSingleSwap(InGroupHandle.GetGroupIndex())
```

<a id="sym-1489440"></a>

## UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::ResetMemberships

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 132 · function

```
void UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::ResetMemberships()
```

Передаёт управление GroupIndexes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает GroupIndexes.Reset()
```

<a id="sym-1489441"></a>

## UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::NumMemberships

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 133 · function

```
int32 UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::NumMemberships() const
```

Возвращает результат GroupIndexes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает GroupIndexes.Num()
```

<a id="sym-1489442"></a>

## UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::GetGroupIndexes

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 135 · function

```
const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> UE::Net::Private::FNetObjectGroups::FNetObjectGroupMembership::GetGroupIndexes() const
```

AST · строки 135–135

```
135 Возвращает MakeArrayView(GroupIndexes.GetData(), GroupIndexes.Num())
```

<a id="sym-1489443"></a>

## UE::Net::Private::FNetObjectGroups::AddGroupMembership

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 138 · prototype

```
bool UE::Net::Private::FNetObjectGroups::AddGroupMembership(FNetObjectGroupMembership & Target,FNetObjectGroupHandle Group)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489383)

<a id="sym-1489444"></a>

## UE::Net::Private::FNetObjectGroups::ResetGroupMembership

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 139 · prototype

```
void UE::Net::Private::FNetObjectGroups::ResetGroupMembership(FNetObjectGroupMembership & Target)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489384)

<a id="sym-1489445"></a>

## UE::Net::Private::FNetObjectGroups::IsMemberOf

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 140 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsMemberOf(const FNetObjectGroupMembership & Target,FNetObjectGroupHandle Group)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489382)

<a id="sym-1489446"></a>

## UE::Net::Private::FNetObjectGroups::IsFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 142 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsFilterGroup(const FNetObjectGroup & Group) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489452)

<a id="sym-1489447"></a>

## UE::Net::Private::FNetObjectGroups::IsExclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 143 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsExclusionFilterGroup(const FNetObjectGroup & Group) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489453)

<a id="sym-1489448"></a>

## UE::Net::Private::FNetObjectGroups::IsInclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 144 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsInclusionFilterGroup(const FNetObjectGroup & Group) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489454)

<a id="sym-1489449"></a>

## UE::Net::Private::FNetObjectGroups::IsInAnyFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 146 · prototype

```
bool UE::Net::Private::FNetObjectGroups::IsInAnyFilterGroup(const FNetObjectGroupMembership & GroupMembership) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489403)

<a id="sym-1489450"></a>

## UE::Net::Private::FNetObjectGroups::GetIndexFromGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 148 · prototype

```
const FNetObjectGroupHandle::FGroupIndexType UE::Net::Private::FNetObjectGroups::GetIndexFromGroup(const FNetObjectGroup * InGroup) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489457)

<a id="sym-1489451"></a>

## UE::Net::Private::FNetObjectGroups::IsValidGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 176 · function

```
bool UE::Net::Private::FNetObjectGroups::IsValidGroup(FNetObjectGroupHandle GroupHandle) const
```

AST · строки 176–180

```
178 Объявляет — const bool bGroupIndexExists = GroupHandle.IsValid() && GroupHandle.Epoch == CurrentEpoch && Groups.IsValidIndex(GroupHandle.Index);
179 Возвращает bGroupIndexExists && Groups[GroupHandle.Index].GroupId == GroupHandle.UniqueId
```

<a id="sym-1489452"></a>

## UE::Net::Private::FNetObjectGroups::IsFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 182 · function

```
bool UE::Net::Private::FNetObjectGroups::IsFilterGroup(const FNetObjectGroup & Group) const
```

Возвращает результат EnumHasAnyFlags с аргументами Group.Traits, ENetObjectGroupTraits::IsExclusionFiltering | ENetObjectGroupTraits::IsInclusionFiltering. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает EnumHasAnyFlags(Group.Traits, ENetObjectGroupTraits::IsExclusionFiltering | ENetObjectGroupTraits::IsInclusionFiltering)
```

<a id="sym-1489453"></a>

## UE::Net::Private::FNetObjectGroups::IsExclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 187 · function

```
bool UE::Net::Private::FNetObjectGroups::IsExclusionFilterGroup(const FNetObjectGroup & Group) const
```

Возвращает результат EnumHasAnyFlags с аргументами Group.Traits, ENetObjectGroupTraits::IsExclusionFiltering. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает EnumHasAnyFlags(Group.Traits, ENetObjectGroupTraits::IsExclusionFiltering)
```

<a id="sym-1489454"></a>

## UE::Net::Private::FNetObjectGroups::IsInclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 192 · function

```
bool UE::Net::Private::FNetObjectGroups::IsInclusionFilterGroup(const FNetObjectGroup & Group) const
```

Возвращает результат EnumHasAnyFlags с аргументами Group.Traits, ENetObjectGroupTraits::IsInclusionFiltering. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает EnumHasAnyFlags(Group.Traits, ENetObjectGroupTraits::IsInclusionFiltering)
```

<a id="sym-1489455"></a>

## UE::Net::Private::FNetObjectGroups::FindGroupHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 197 · function

```
FNetObjectGroupHandle UE::Net::Private::FNetObjectGroups::FindGroupHandle(FName InGroupName) const
```

AST · строки 197–209

```
199 Перебор — for (const FNetObjectGroup& Group : Groups)
201   Если (Group.GroupName == InGroupName)
203     Объявляет — const int32 Index = GetIndexFromGroup(&Group);
204     Возвращает FNetObjectGroupHandle((FNetObjectGroupHandle::FGroupIndexType)Index, CurrentEpoch, Group.GroupId)
208 Возвращает FNetObjectGroupHandle()
```

<a id="sym-1489456"></a>

## UE::Net::Private::FNetObjectGroups::GetHandleFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 211 · function

```
FNetObjectGroupHandle UE::Net::Private::FNetObjectGroups::GetHandleFromIndex(FNetObjectGroupHandle::FGroupIndexType GroupIndex) const
```

AST · строки 211–215

```
213 Объявляет — const FNetObjectGroup* Group = GetGroupFromIndex(GroupIndex);
214 Возвращает Group ? FNetObjectGroupHandle(GroupIndex, CurrentEpoch, Group->GroupId) : FNetObjectGroupHandle()
```

<a id="sym-1489457"></a>

## UE::Net::Private::FNetObjectGroups::GetIndexFromGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 217 · function

```
const FNetObjectGroupHandle::FGroupIndexType UE::Net::Private::FNetObjectGroups::GetIndexFromGroup(const FNetObjectGroup * InGroup) const
```

AST · строки 217–221

```
219 Вызывает check(InGroup)
220 Возвращает (FNetObjectGroupHandle::FGroupIndexType)Groups.PointerToIndex(InGroup)
```

<a id="sym-1489458"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 223 · function

```
FName UE::Net::Private::FNetObjectGroups::GetGroupName(FNetObjectGroupHandle GroupHandle) const
```

AST · строки 223–231

```
225 Если (const FNetObjectGroup* Group = GetGroup(GroupHandle))
227   Возвращает Group->GroupName
230 Возвращает FName()
```

<a id="sym-1489459"></a>

## UE::Net::Private::FNetObjectGroups::GetGroupNameString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectGroups.h, строка 233 · function

```
FString UE::Net::Private::FNetObjectGroups::GetGroupNameString(FNetObjectGroupHandle GroupHandle) const
```

AST · строки 233–236

```
235 Возвращает GetGroupName(GroupHandle).ToString()
```

<a id="sym-1489460"></a>

## UNetObjectParentRelevancyGridFilter::OnInit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 15 · function

```
void UNetObjectParentRelevancyGridFilter::OnInit(const FNetObjectFilterInitParams & Params)
```

AST · строки 15–25

```
17 Вызывает Super::OnInit(Params)
19 Если (const UNetObjectParentRelevancyGridFilterConfig* FilterConfig = Cast<UNetObjectParentRelevancyGridFilterConfig>(Params.Config))
21   Записывает в MaxParentChainDepth значение (int32)FilterConfig->MaxParentChainDepth
24 Вызывает ScratchList.Init(Params.CurrentMaxInternalIndex)
```

<a id="sym-1489461"></a>

## UNetObjectParentRelevancyGridFilter::OnDeinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 27 · function

```
void UNetObjectParentRelevancyGridFilter::OnDeinit()
```

AST · строки 27–32

```
29 Вызывает ParentChains.Empty()
30 Вызывает ScratchList.Empty()
31 Вызывает Super::OnDeinit()
```

<a id="sym-1489462"></a>

## UNetObjectParentRelevancyGridFilter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 34 · function

```
void UNetObjectParentRelevancyGridFilter::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 34–38

```
36 Вызывает Super::OnMaxInternalNetRefIndexIncreased(NewMaxInternalIndex)
37 Вызывает ScratchList.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-1489463"></a>

## UNetObjectParentRelevancyGridFilter::AddObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 40 · function

```
bool UNetObjectParentRelevancyGridFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectNetIndex,FNetObjectFilterAddObjectParams & Params)
```

AST · строки 40–63

```
42 Если (!Super::AddObject(ObjectNetIndex, Params))
44   Возвращает false
48 Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.OutInfo);
49 Объявляет — const uint32 InfoIndex = ObjectLocationInfo.GetInfoIndex();
52 Если (InfoIndex >= uint32(ParentChains.Num()))
54   Объявляет — constexpr int32 NumElementsPerChunk = ParentChainsChunkSize / sizeof(FParentChain);
55   Вызывает ParentChains.Add(NumElementsPerChunk)
58 Вызывает check(ParentChains.IsValidIndex(InfoIndex))
62 Возвращает true
```

<a id="sym-1489464"></a>

## UNetObjectParentRelevancyGridFilter::RemoveObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 65 · function

```
void UNetObjectParentRelevancyGridFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectNetIndex,const FNetObjectFilteringInfo & Info)
```

AST · строки 65–79

```
68 Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Info);
69 Объявляет — const uint32 InfoIndex = ObjectLocationInfo.GetInfoIndex();
71 Если (ensure(ParentChains.IsValidIndex((int32)InfoIndex)))
73   Объявляет — FParentChain& ParentChain = ParentChains[InfoIndex];
74   Вызывает ParentChain.ParentNetIndexes.Empty()
75   Записывает в ParentChain.NumImmediateParents значение 0
78 Вызывает Super::RemoveObject(ObjectNetIndex, Info)
```

<a id="sym-1489465"></a>

## UNetObjectParentRelevancyGridFilter::PreFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 81 · function

```
void UNetObjectParentRelevancyGridFilter::PreFilter(FNetObjectPreFilteringParams & Params)
```

AST · строки 81–126

```
83 Объявляет — using namespace UE::Net;
85 Вызывает Super::PreFilter(Params)
87 Вызывает IRIS_PROFILER_SCOPE(UNetObjectParentRelevancyGridFilter_PreFilter)
89 Объявляет — const FNetBitArrayView DirtyCreationDeps = Params.NetRefIndexManager.GetObjectsWithDirtyCreationDependencies();
90 Объявляет — const FNetBitArrayView ObjectsInFilter = GetFilteredObjects();
92 Вызывает ScratchList.ClearAllBits()
94 Объявляет — FNetBitArrayView RebuiltObjects = MakeNetBitArrayView(ScratchList);
96 Объявляет — auto RebuildParentChain = [this, &Params, &RebuiltObjects, &ObjectsInFilter](FInternalNetRefIndex ObjectToRebuild) { const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectToRebuild]); const uint32 InfoIndex = ObjectLocationInfo.GetInfoIndex(); checkSlow(ParentChains.IsValidIndex(InfoIndex)); FParentChain& ParentChain = ParentChains[InfoIndex]; BuildParentChain(ObjectToRebuild, ParentChain, Params.NetRefIndexManager, ObjectsInFilter); RebuiltObjects.SetBit(ObjectToRebuild); };
109 Вызывает FNetBitArrayView::ForAllSetBits(DirtyCreationDeps, ObjectsInFilter, FNetBitArrayView::AndOp, [&](FInternalNetRefIndex ObjectIndex) { if (!RebuiltObjects.IsBitSet(ObjectIndex)) { RebuildParentChain(ObjectIndex); // Ask all it's children to rebuild their chains too for (const FInternalNetRefIndex ChildIndex : Params.NetRefIndexManager.GetCreationDependents(ObjectIndex)) { // The children must not have been rebuilt yet and be managed by this filter if (!RebuiltObjects.IsBitSet(ChildIndex) && ObjectsInFilter.IsBitSet(ChildIndex)) { RebuildParentChain(ChildIndex); } } } })
```

<a id="sym-1489466"></a>

## UNetObjectParentRelevancyGridFilter::PreFilter::__anonc9ca71d30102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 97 · function

```
UNetObjectParentRelevancyGridFilter::PreFilter::__anonc9ca71d30102(FInternalNetRefIndex ObjectToRebuild)
```

Лямбда AST · строки 97–106

```
96 Захват лямбды — [this, &Params, &RebuiltObjects, &ObjectsInFilter]
98 Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectToRebuild]);
99 Объявляет — const uint32 InfoIndex = ObjectLocationInfo.GetInfoIndex();
100 Вызывает checkSlow(ParentChains.IsValidIndex(InfoIndex))
102 Объявляет — FParentChain& ParentChain = ParentChains[InfoIndex];
103 Вызывает BuildParentChain(ObjectToRebuild, ParentChain, Params.NetRefIndexManager, ObjectsInFilter)
105 Вызывает RebuiltObjects.SetBit(ObjectToRebuild)
```

<a id="sym-1489467"></a>

## UNetObjectParentRelevancyGridFilter::PreFilter::__anonc9ca71d30202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 110 · function

```
UNetObjectParentRelevancyGridFilter::PreFilter::__anonc9ca71d30202(FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 110–125

```
109 Захват лямбды — [&]
111 Если (!RebuiltObjects.IsBitSet(ObjectIndex))
113   Вызывает RebuildParentChain(ObjectIndex)
116   Перебор — for (const FInternalNetRefIndex ChildIndex : Params.NetRefIndexManager.GetCreationDependents(ObjectIndex))
119     Если (!RebuiltObjects.IsBitSet(ChildIndex) && ObjectsInFilter.IsBitSet(ChildIndex))
121       Вызывает RebuildParentChain(ChildIndex)
```

<a id="sym-1489468"></a>

## UNetObjectParentRelevancyGridFilter::BuildParentChain

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 128 · function

```
void UNetObjectParentRelevancyGridFilter::BuildParentChain(UE::Net::FInternalNetRefIndex ChildNetIndex,FParentChain & OutParentChain,const UE::Net::FInternalNetRefIndexManager & NetRefIndexManager,const UE::Net::FNetBitArrayView ObjectsInFilter) const
```

AST · строки 128–198

```
130 Объявляет — using namespace UE::Net;
132 Вызывает OutParentChain.ParentNetIndexes.Reset()
133 Записывает в OutParentChain.NumImmediateParents значение 0
134 Записывает в OutParentChain.bIsLinearChain значение false
136 Объявляет — TArray<FInternalNetRefIndex>& OutParentList = OutParentChain.ParentNetIndexes;
138 Объявляет — TArray<FInternalNetRefIndex, TInlineAllocator<16>> ParentsToVisit;
141 Перебор — for (const FInternalNetRefIndex ParentNetIndex : NetRefIndexManager.GetCreationDependencies(ChildNetIndex))
144   Вызывает ParentsToVisit.Emplace(ParentNetIndex)
147   Если (ObjectsInFilter.IsBitSet(ParentNetIndex))
149     Вызывает OutParentList.Emplace(ParentNetIndex)
153 Объявляет — const int32 NumImmediateParents = OutParentList.Num();
154 Вызывает ensureMsgf(NumImmediateParents <= UINT8_MAX, TEXT("Object %s has too many creation dependencies: (%d). Max allowed is: (255)"), *NetRefIndexManager.PrintObjectFromIndex(ChildNetIndex), NumImmediateParents)
155 Записывает в OutParentChain.NumImmediateParents значение (uint8)(FMath::Min<int32>(NumImmediateParents, UINT8_MAX))
158 Объявляет — bool bIsLinearChain = (NumImmediateParents == 1);
160 Объявляет — int32 LastIndex = 0;
161 Цикл с условием — while (LastIndex < ParentsToVisit.Num())
164   Если (MaxParentChainDepth > 0 && OutParentList.Num() >= MaxParentChainDepth)
166     Вызывает ensureMsgf(false, TEXT("UNetObjectParentRelevancyGridFilter replicated object: %s has a parent dependency chain that exceeds MaxParentChainDepth=%u"), *NetRefIndexManager.PrintObjectFromIndex(ChildNetIndex), MaxParentChainDepth)
167     Вызывает OutParentList.SetNum(MaxParentChainDepth)
168     Завершает вызов без значения
171   Объявляет — const int32 CurrentIndexMax = ParentsToVisit.Num();
174   Цикл — for (int32 Index = LastIndex; Index < CurrentIndexMax; ++Index)
176     Объявляет — TConstArrayView<const FInternalNetRefIndex> CreationDependencies = NetRefIndexManager.GetCreationDependencies(ParentsToVisit[Index]);
178     Объявляет — int32 NumAddedFromThisNode = 0;
179     Перебор — for (const FInternalNetRefIndex ParentNetIndex : CreationDependencies)
181       Вызывает ParentsToVisit.Emplace(ParentNetIndex)
184       Если (ObjectsInFilter.IsBitSet(ParentNetIndex))
186         Вызывает OutParentList.Emplace(ParentNetIndex)
188         Обновляет bIsLinearChain операцией &= с CreationDependencies.Num() <= 1
194   Записывает в LastIndex значение CurrentIndexMax
197 Записывает в OutParentChain.bIsLinearChain значение bIsLinearChain
```

<a id="sym-1489469"></a>

## UNetObjectParentRelevancyGridFilter::Filter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 200 · function

```
void UNetObjectParentRelevancyGridFilter::Filter(FNetObjectFilteringParams & Params)
```

AST · строки 200–261

```
202 Объявляет — using namespace UE::Net;
204 Вызывает IRIS_PROFILER_SCOPE(UNetObjectParentRelevancyGridFilter_Filter)
207 Вызывает Super::Filter(Params)
209 Вызывает ScratchList.ClearAllBits()
210 Объявляет — FNetBitArrayView VisitedParents = MakeNetBitArrayView(ScratchList);
213 Объявляет — FNetBitArrayView FilteredInObjects = Params.OutAllowedObjects;
215 Вызывает FNetBitArrayView::ForAllSetBits(FilteredInObjects, Params.GroupFilteredOutObjects, FNetBitArrayView::AndNotOp, [&](FInternalNetRefIndex ObjectIndex) { const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectIndex]); const uint32 InfoIndex = ObjectLocationInfo.GetInfoIndex(); checkSlow(ParentChains.IsValidIndex(InfoIndex)); const FParentChain& ParentChain = ParentChains[InfoIndex]; bool bAllImmediatesVisited = true; for (int32 i=0; i < ParentChain.ParentNetIndexes.Num(); ++i) { const FInternalNetRefIndex ParentNetIndex = ParentChain.ParentNetIndexes[i]; const bool bWasVisitedAlready = VisitedParents.IsBitSet(ParentNetIndex); // When every parent has a single parent, we can stop the moment we hit a visited one if (ParentChain.bIsLinearChain && bWasVisitedAlready) { break; } // When we have multiple immediate parents, we can stop if all immediates were visited if (i < ParentChain.NumImmediateParents) { bAllImmediatesVisited &= bWasVisitedAlready; // If this is the last immediate, look if we can stop iterating if (bAllImmediatesVisited && (ParentChain.NumImmediateParents - i == 1)) { break; } } // Flag this parent as visited VisitedParents.SetBit(ParentNetIndex); // This parent is filtered out by other APIs so we can't actually make it visible. Stop looking at the parent chain immediately otherwise we could make the higher order parents relevant for nothing if (Params.GroupFilteredOutObjects.IsBitSet(ParentNetIndex)) { break; } // Force this parent to be relevant FilteredInObjects.SetBit(ParentNetIndex); } })
```

<a id="sym-1489470"></a>

## UNetObjectParentRelevancyGridFilter::Filter::__anonc9ca71d30302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 216 · function

```
UNetObjectParentRelevancyGridFilter::Filter::__anonc9ca71d30302(FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 216–260

```
215 Захват лямбды — [&]
217 Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectIndex]);
218 Объявляет — const uint32 InfoIndex = ObjectLocationInfo.GetInfoIndex();
219 Вызывает checkSlow(ParentChains.IsValidIndex(InfoIndex))
221 Объявляет — const FParentChain& ParentChain = ParentChains[InfoIndex];
223 Объявляет — bool bAllImmediatesVisited = true;
225 Цикл — for (int32 i=0; i < ParentChain.ParentNetIndexes.Num(); ++i)
227   Объявляет — const FInternalNetRefIndex ParentNetIndex = ParentChain.ParentNetIndexes[i];
228   Объявляет — const bool bWasVisitedAlready = VisitedParents.IsBitSet(ParentNetIndex);
231   Если (ParentChain.bIsLinearChain && bWasVisitedAlready)
233     Выходит из ближайшего цикла или switch — break;
237   Если (i < ParentChain.NumImmediateParents)
239     Обновляет bAllImmediatesVisited операцией &= с bWasVisitedAlready
242     Если (bAllImmediatesVisited && (ParentChain.NumImmediateParents - i == 1))
244       Выходит из ближайшего цикла или switch — break;
249   Вызывает VisitedParents.SetBit(ParentNetIndex)
252   Если (Params.GroupFilteredOutObjects.IsBitSet(ParentNetIndex))
254     Выходит из ближайшего цикла или switch — break;
258   Вызывает FilteredInObjects.SetBit(ParentNetIndex)
```

<a id="sym-1489471"></a>

## UNetObjectParentRelevancyGridFilter::PrintDebugInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/NetObjectParentRelevancyGridFilter.cpp, строка 263 · function

```
FString UNetObjectParentRelevancyGridFilter::PrintDebugInfoForObject(const FDebugInfoParams & Params,UE::Net::FInternalNetRefIndex ObjectNetIndex) const
```

AST · строки 263–276

```
265 Объявляет — FString Result = Super::PrintDebugInfoForObject(Params, ObjectNetIndex);
267 Объявляет — const FObjectLocationInfo& ObjectLocationInfo = static_cast<const FObjectLocationInfo&>(Params.FilteringInfos[ObjectNetIndex]);
268 Объявляет — const uint32 InfoIndex = ObjectLocationInfo.GetInfoIndex();
269 Если (InfoIndex < uint32(ParentChains.Num()))
271   Объявляет — const FParentChain& Slot = ParentChains[InfoIndex];
272   Обновляет Result операцией += с FString::Printf(TEXT(", ParentChainDepth: %d (Immediate: %u)"), Slot.ParentNetIndexes.Num(), Slot.NumImmediateParents)
275 Возвращает Result
```

<a id="sym-1489472"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 10 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::Init(uint32 MaxObjectCount)
```

Передаёт управление ObjectsToUpdate.Init с аргументами MaxObjectCount. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает ObjectsToUpdate.Init(MaxObjectCount)
```

<a id="sym-1489473"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 15 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::Deinit()
```

AST · строки 15–22

```
17 Вызывает FrameCounters.Empty()
18 Вызывает LocalIndexToNetRefIndex.Empty()
19 Вызывает NetRefIndexToLocalIndex.Empty()
20 Вызывает UsedLocalIndices.Empty()
21 Вызывает ObjectsToUpdate.Empty()
```

<a id="sym-1489474"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 24 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

Передаёт управление ObjectsToUpdate.SetNumBits с аргументами NewMaxInternalIndex. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает ObjectsToUpdate.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-1489475"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::SetHysteresisFrameCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 29 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::SetHysteresisFrameCount(FInternalNetRefIndex NetRefIndex,uint16 HysteresisFrameCount)
```

AST · строки 29–33

```
31 Объявляет — const FLocalIndex LocalIndex = GetOrCreateLocalIndex(NetRefIndex);
32 Записывает в FrameCounters[LocalIndex] значение HysteresisFrameCount
```

<a id="sym-1489476"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 35 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis(FInternalNetRefIndex NetRefIndex)
```

AST · строки 35–41

```
37 Если (FLocalIndex* LocalIndex = NetRefIndexToLocalIndex.Find(NetRefIndex))
39   Вызывает FreeLocalIndex(*LocalIndex)
```

<a id="sym-1489477"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 44 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis(const FNetBitArrayView & ObjectsToRemove)
```

AST · строки 44–57

```
46 Вызывает IRIS_PROFILER_SCOPE(FObjectScopeHysteresisUpdater_RemoveHysteresis)
47 Если (NetRefIndexToLocalIndex.IsEmpty())
49   Завершает вызов без значения
52 Вызывает FNetBitArrayView::ForAllSetBits(MakeNetBitArrayView(ObjectsToUpdate), ObjectsToRemove, FNetBitArrayView::AndOp, [this](uint32 NetRefIndex) { this->RemoveHysteresis(NetRefIndex); } )
```

<a id="sym-1489478"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis::__anon9148856f0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 53 · function

```
UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis::__anon9148856f0102(uint32 NetRefIndex)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Вызывает this->RemoveHysteresis(NetRefIndex)
```

<a id="sym-1489479"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 59 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis(TArrayView<const uint32> ObjectsToRemove)
```

AST · строки 59–71

```
61 Вызывает IRIS_PROFILER_SCOPE(FObjectScopeHysteresisUpdater_RemoveHysteresis)
62 Если (NetRefIndexToLocalIndex.IsEmpty())
64   Завершает вызов без значения
67 Перебор — for (const uint32 ObjectIndex : ObjectsToRemove)
69   Вызывает this->RemoveHysteresis(ObjectIndex)
```

<a id="sym-1489480"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::Update

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 73 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::Update(uint8 FramesSinceLastUpdate,TArray<FInternalNetRefIndex> & OutObjectsToFilterOut)
```

AST · строки 73–148

```
75 Вызывает IRIS_PROFILER_SCOPE(FObjectScopeHysteresisUpdater_Update)
77 Вызывает ensure(FramesSinceLastUpdate > 0 && FramesSinceLastUpdate <= 128)
79 Операция — typedef FNetBitArrayView::StorageWordType WordType;
80 Объявляет — constexpr uint32 WordBitCount = FNetBitArrayView::WordBitCount;
82 Объявляет — const uint16 FilterOutCompareValue = (65536U - FramesSinceLastUpdate) & 65535U;
83 Объявляет — uint16* CountersData = FrameCounters.GetData();
85 Объявляет — TArray<FInternalNetRefIndex, TInlineAllocator<32>> ObjectsToRemoveFromUpdate;
87 Объявляет — const WordType* LocalIndicesData = UsedLocalIndices.GetData();
88 Цикл — for (FLocalIndex ObjectIt = 0, ObjectEndIt = UsedLocalIndices.GetNumBits(), IndexOffset = 0; ObjectIt < ObjectEndIt; ObjectIt += WordBitCount, ++LocalIndicesData, IndexOffset += 32U)
91   Объявляет — WordType LocalIndicesWord = *LocalIndicesData;
92   Если (!LocalIndicesWord)
94     Переходит к следующей итерации — continue;
97   Объявляет — WordType LocalIndicesMask = LocalIndicesWord;
98   Цикл — for (WordType LocalIndexOffset = 0; LocalIndexOffset < WordBitCount; LocalIndexOffset += 4U, LocalIndicesMask >>= 4U)
100     Если (!(LocalIndicesMask & 15U))
102       Переходит к следующей итерации — continue;
105     Объявляет — uint16 Counters[4];
106     Записывает в Counters[0] значение CountersData[IndexOffset + LocalIndexOffset + 0]
107     Записывает в Counters[1] значение CountersData[IndexOffset + LocalIndexOffset + 1]
108     Записывает в Counters[2] значение CountersData[IndexOffset + LocalIndexOffset + 2]
109     Записывает в Counters[3] значение CountersData[IndexOffset + LocalIndexOffset + 3]
111     Обновляет Counters[0] операцией -= с FramesSinceLastUpdate
112     Обновляет Counters[1] операцией -= с FramesSinceLastUpdate
113     Обновляет Counters[2] операцией -= с FramesSinceLastUpdate
114     Обновляет Counters[3] операцией -= с FramesSinceLastUpdate
117     Записывает в CountersData[IndexOffset + LocalIndexOffset + 0] значение Counters[0]
118     Записывает в CountersData[IndexOffset + LocalIndexOffset + 1] значение Counters[1]
119     Записывает в CountersData[IndexOffset + LocalIndexOffset + 2] значение Counters[2]
120     Записывает в CountersData[IndexOffset + LocalIndexOffset + 3] значение Counters[3]
123     Перебор — for (uint32 Offset : {0, 1, 2, 3})
125       Если (LocalIndicesMask & (1U << Offset))
127         Если (Counters[Offset] >= FilterOutCompareValue)
130           Вызывает ObjectsToRemoveFromUpdate.Add(IndexOffset + LocalIndexOffset + Offset)
136   Если (!ObjectsToRemoveFromUpdate.IsEmpty())
138     Вызывает OutObjectsToFilterOut.Reserve(OutObjectsToFilterOut.Num() + ObjectsToRemoveFromUpdate.Num())
139     Перебор — for (FLocalIndex LocalIndex : ObjectsToRemoveFromUpdate)
141       Вызывает OutObjectsToFilterOut.Add(LocalIndexToNetRefIndex[LocalIndex])
142       Вызывает FreeLocalIndex(LocalIndex)
145     Вызывает ObjectsToRemoveFromUpdate.Reset()
```

<a id="sym-1489481"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::GetOrCreateLocalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 150 · function

```
FObjectScopeHysteresisUpdater::FLocalIndex UE::Net::Private::FObjectScopeHysteresisUpdater::GetOrCreateLocalIndex(FInternalNetRefIndex NetRefIndex)
```

AST · строки 150–172

```
152 Если (FLocalIndex* LocalIndex = NetRefIndexToLocalIndex.Find(NetRefIndex))
154   Возвращает *LocalIndex
157 Объявляет — uint32 LocalIndex = UsedLocalIndices.FindFirstZero();
158 Если (LocalIndex == FNetBitArray::InvalidIndex)
160   Записывает в LocalIndex значение UsedLocalIndices.GetNumBits()
161   Вызывает UsedLocalIndices.AddBits(LocalIndexGrowCount)
162   Вызывает LocalIndexToNetRefIndex.AddZeroed(LocalIndexGrowCount)
163   Вызывает FrameCounters.AddZeroed(LocalIndexGrowCount)
166 Вызывает UsedLocalIndices.SetBit(LocalIndex)
167 Записывает в LocalIndexToNetRefIndex[LocalIndex] значение NetRefIndex
168 Вызывает NetRefIndexToLocalIndex.Add(NetRefIndex, LocalIndex)
169 Вызывает ObjectsToUpdate.SetBit(NetRefIndex)
171 Возвращает LocalIndex
```

<a id="sym-1489482"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::FreeLocalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.cpp, строка 174 · function

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::FreeLocalIndex(FLocalIndex LocalIndex)
```

AST · строки 174–181

```
176 Вызывает UsedLocalIndices.ClearBit(LocalIndex)
177 Объявляет — const FInternalNetRefIndex NetRefIndex = LocalIndexToNetRefIndex[LocalIndex];
178 Вызывает NetRefIndexToLocalIndex.Remove(NetRefIndex)
179 Вызывает ObjectsToUpdate.ClearBit(NetRefIndex)
```

<a id="sym-1489483"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 21 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::Init(uint32 MaxObjectCount)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489472)

<a id="sym-1489484"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 22 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::Deinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489473)

<a id="sym-1489485"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 25 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489474)

Комментарий исходника

```
Called when the maximum InternalNetRefIndex increased and we need to realloc our lists
```

<a id="sym-1489486"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::SetHysteresisFrameCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 28 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::SetHysteresisFrameCount(FInternalNetRefIndex NetRefIndex,uint16 HysteresisFrameCount)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489475)

Комментарий исходника

```
Sets an hysteresis frame count such that an object will be kept in scope until such many frames has passed.
```

<a id="sym-1489487"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 31 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis(FInternalNetRefIndex NetRefIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489476)

Комментарий исходника

```
Remove an object from hysteresis update. Needed when an object goes out of scope. An object is automatically removed from hysteresis updates when a previously set frame count has expired.
```

<a id="sym-1489488"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 34 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis(const FNetBitArrayView & ObjectsToRemove)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489477)

Комментарий исходника

```
Removes all objects in the bitarray from hysteresis.
```

<a id="sym-1489489"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 37 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::RemoveHysteresis(TArrayView<const uint32> ObjectsToRemove)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489479)

Комментарий исходника

```
Removes all objects in the array from hysteresis.
```

<a id="sym-1489490"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::Update

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 40 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::Update(uint8 FramesSinceLastUpdate,TArray<FInternalNetRefIndex> & OutObjectsToFilterOut)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489480)

Комментарий исходника

```
Adjusts the connection relevant objects based on hysteresis frame counts.
```

<a id="sym-1489491"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::HasObjectsToUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 43 · prototype

```
bool UE::Net::Private::FObjectScopeHysteresisUpdater::HasObjectsToUpdate() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489496)

Комментарий исходника

```
Whether any objects are updated for hysteresis. If not there's no point in calling Update().
```

<a id="sym-1489492"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::GetUpdatedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 46 · prototype

```
FNetBitArrayView UE::Net::Private::FObjectScopeHysteresisUpdater::GetUpdatedObjects() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489497)

Комментарий исходника

```
Returns the bitarray of objects affected by hysteresis
```

<a id="sym-1489493"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::IsObjectUpdated

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 49 · prototype

```
bool UE::Net::Private::FObjectScopeHysteresisUpdater::IsObjectUpdated(FInternalNetRefIndex NetRefIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489498)

Комментарий исходника

```
Returns true if the object is currently updated.
```

<a id="sym-1489494"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::GetOrCreateLocalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 59 · prototype

```
FLocalIndex UE::Net::Private::FObjectScopeHysteresisUpdater::GetOrCreateLocalIndex(FInternalNetRefIndex NetRefIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489481)

<a id="sym-1489495"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::FreeLocalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 60 · prototype

```
void UE::Net::Private::FObjectScopeHysteresisUpdater::FreeLocalIndex(FLocalIndex LocalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489482)

<a id="sym-1489496"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::HasObjectsToUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 74 · function

```
bool UE::Net::Private::FObjectScopeHysteresisUpdater::HasObjectsToUpdate() const
```

AST · строки 74–77

```
76 Возвращает !NetRefIndexToLocalIndex.IsEmpty()
```

<a id="sym-1489497"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::GetUpdatedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 79 · function

```
FNetBitArrayView UE::Net::Private::FObjectScopeHysteresisUpdater::GetUpdatedObjects() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsToUpdate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает MakeNetBitArrayView(ObjectsToUpdate)
```

<a id="sym-1489498"></a>

## UE::Net::Private::FObjectScopeHysteresisUpdater::IsObjectUpdated

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ObjectScopeHysteresisUpdater.h, строка 84 · function

```
bool UE::Net::Private::FObjectScopeHysteresisUpdater::IsObjectUpdated(FInternalNetRefIndex ObjectIndex) const
```

Возвращает результат ObjectsToUpdate.GetBit с аргументами ObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает ObjectsToUpdate.GetBit(ObjectIndex)
```

<a id="sym-1489499"></a>

## UE::Net::Private::GetStaticFilterName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 42 · function

```
FName UE::Net::Private::GetStaticFilterName(FNetObjectFilterHandle Filter)
```

AST · строки 42–71

```
44 Выбор ветви — switch (Filter)
46   Ветка InvalidNetObjectFilterHandle
48     Объявляет — static const FName NoFilterName = "NoFilter";
49     Возвращает NoFilterName
52   Ветка ToOwnerFilterHandle
54     Объявляет — static const FName ToOwnerFilterName = "ToOwnerFilter";
55     Возвращает ToOwnerFilterName
58   Ветка ConnectionFilterHandle
60     Объявляет — static const FName ConnectionFilterName = "ConnectionFilter";
61     Возвращает ConnectionFilterName
64   Ветка default
66     Вызывает ensureMsgf(false, TEXT("ReplicationFiltering GetStaticFilterName() received undefined static filter handle %d."), Filter)
67     Выходит из ближайшего цикла или switch — break;
70 Возвращает NAME_None
```

<a id="sym-1489500"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::IsInvalidHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 76 · prototype

```
bool UE::Net::Private::FNetObjectFilterHandleUtil::IsInvalidHandle(FNetObjectFilterHandle Handle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489639)

<a id="sym-1489501"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::IsDynamicFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 77 · prototype

```
bool UE::Net::Private::FNetObjectFilterHandleUtil::IsDynamicFilter(FNetObjectFilterHandle Handle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489640)

<a id="sym-1489502"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::IsStaticFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 78 · prototype

```
bool UE::Net::Private::FNetObjectFilterHandleUtil::IsStaticFilter(FNetObjectFilterHandle Handle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489641)

<a id="sym-1489503"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::MakeDynamicFilterHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 80 · prototype

```
FNetObjectFilterHandle UE::Net::Private::FNetObjectFilterHandleUtil::MakeDynamicFilterHandle(uint32 FilterIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489642)

<a id="sym-1489504"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::GetDynamicFilterIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 81 · prototype

```
uint32 UE::Net::Private::FNetObjectFilterHandleUtil::GetDynamicFilterIndex(FNetObjectFilterHandle Handle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489643)

<a id="sym-1489505"></a>

## UE::Net::Private::FReplicationFiltering::FUpdateDirtyObjectsBatchHelper::FUpdateDirtyObjectsBatchHelper

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 106 · function

```
UE::Net::Private::FReplicationFiltering::FUpdateDirtyObjectsBatchHelper::FUpdateDirtyObjectsBatchHelper(const FNetRefHandleManager * InNetRefHandleManager,const TArray<FFilterInfo> & DynamicFilters)
```

AST · строки 106–120

```
107 Инициализирует — : NetRefHandleManager(InNetRefHandleManager)
109 Объявляет — const int32 NumFilters = DynamicFilters.Num();
111 Вызывает PerFilterInfos.SetNum(NumFilters, EAllowShrinking::No)
112 Вызывает ObjectIndicesStorage.SetNumUninitialized(NumFilters * MaxObjectCountPerBatch)
114 Объявляет — uint32 BufferIndex = 0;
115 Перебор — for (FPerFilterInfo& PerFilterInfo : PerFilterInfos)
117   Записывает в PerFilterInfo.ObjectIndices значение ObjectIndicesStorage.GetData() + BufferIndex * MaxObjectCountPerBatch
118   Операция — ++BufferIndex
```

<a id="sym-1489506"></a>

## UE::Net::Private::FReplicationFiltering::FUpdateDirtyObjectsBatchHelper::PrepareBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 122 · function

```
void UE::Net::Private::FReplicationFiltering::FUpdateDirtyObjectsBatchHelper::PrepareBatch(const UE::Net::FInternalNetRefIndex * ObjectIndices,uint32 ObjectCount,const TArray<uint8> & FilterIndices)
```

AST · строки 122–143

```
124 Вызывает ResetBatch()
126 Перебор — for (const UE::Net::FInternalNetRefIndex ObjectIndex : MakeArrayView(ObjectIndices, ObjectCount))
128   Объявляет — const uint8 FilterIndex = FilterIndices[ObjectIndex];
129   Если (FilterIndex == InvalidDynamicFilterIndex)
131     Переходит к следующей итерации — continue;
134   Объявляет — FPerFilterInfo& PerFilterInfo = PerFilterInfos[FilterIndex];
137   Если (PerFilterInfo.ObjectIndices)
139     Записывает в PerFilterInfo.ObjectIndices[PerFilterInfo.ObjectCount] значение ObjectIndex
140     Операция — ++PerFilterInfo.ObjectCount
```

<a id="sym-1489507"></a>

## UE::Net::Private::FReplicationFiltering::FUpdateDirtyObjectsBatchHelper::ResetBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 148 · function

```
void UE::Net::Private::FReplicationFiltering::FUpdateDirtyObjectsBatchHelper::ResetBatch()
```

AST · строки 148–154

```
150 Перебор — for (FPerFilterInfo& PerFilterInfo : PerFilterInfos)
152   Записывает в PerFilterInfo.ObjectCount значение 0U
```

<a id="sym-1489508"></a>

## UE::Net::Private::FReplicationFiltering::FReplicationFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 169 · function

```
UE::Net::Private::FReplicationFiltering::FReplicationFiltering()
```

AST · строки 169–180

```
170 Инициализирует — : bHasNewConnection(0) , bHasRemovedConnection(0) , bHasDirtyOwnerFilter(0) , bHasDirtyOwner(0) , bHasDynamicFilters(0) , bHasDirtyExclusionFilterGroup(0) , bHasDirtyInclusionFilterGroup(0) , bHasDynamicFiltersWithUpdateTrait(0)
179 Вызывает StaticChecks()
```

<a id="sym-1489509"></a>

## UE::Net::Private::FReplicationFiltering::StaticChecks

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 182 · function

```
void UE::Net::Private::FReplicationFiltering::StaticChecks()
```

AST · строки 182–186

```
184 Операция — static_assert(std::numeric_limits<PerObjectInfoIndexType>::max() % (UsedPerObjectInfoStorageGrowSize*32U) == UsedPerObjectInfoStorageGrowSize*32U - 1, "Bit array grow code expects not to be able to return an out of bound index.");
185 Операция — static_assert(sizeof(FNetBitArrayBase::StorageWordType) == sizeof(uint32), "Expected FNetBitArrayBase::StorageWordType to be four bytes in size.");
```

<a id="sym-1489510"></a>

## UE::Net::Private::FReplicationFiltering::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 188 · function

```
void UE::Net::Private::FReplicationFiltering::Init(FReplicationFilteringInitParams & Params)
```

AST · строки 188–231

```
190 Вызывает check(Params.Connections != nullptr)
191 Вызывает check(Params.Connections->GetMaxConnectionCount() <= std::numeric_limits<decltype(ObjectIndexToOwningConnection)::ElementType>::max())
193 Записывает в Config значение TStrongObjectPtr(GetDefault<UReplicationFilteringConfig>())
195 Записывает в ReplicationSystem значение Params.ReplicationSystem
197 Записывает в Connections значение Params.Connections
198 Записывает в NetRefHandleManager значение Params.NetRefHandleManager
199 Записывает в Groups значение Params.Groups
201 Записывает в MaxInternalNetRefIndex значение Params.MaxInternalNetRefIndex
204 Вызывает ConnectionInfos.SetNum(Params.Connections->GetMaxConnectionCount() + 1U)
205 Вызывает ValidConnections.Init(ConnectionInfos.Num())
206 Вызывает NewConnections.Init(ConnectionInfos.Num())
209 Вызывает SetNetObjectListsSize(MaxInternalNetRefIndex)
213 Объявляет — const uint32 InMaxGroupCount = Params.MaxGroupCount;
214 Вызывает check(InMaxGroupCount <= std::numeric_limits<FNetObjectGroupHandle::FGroupIndexType>::max())
215 Записывает в MaxGroupCount значение InMaxGroupCount
216 Вызывает GroupInfos.SetNumZeroed(InMaxGroupCount)
217 Вызывает ExclusionFilterGroups.Init(InMaxGroupCount)
218 Вызывает InclusionFilterGroups.Init(InMaxGroupCount)
219 Вызывает DirtyExclusionFilterGroups.Init(InMaxGroupCount)
220 Вызывает DirtyInclusionFilterGroups.Init(InMaxGroupCount)
222 Вызывает SubObjectFilterGroups.Init(InMaxGroupCount)
223 Вызывает DirtySubObjectFilterGroups.Init(InMaxGroupCount)
226 Записывает в PerObjectInfoStorageCountForConnections значение Align(FPlatformMath::Max(uint32(ConnectionInfos.Num()), 1U), 32U)/32U
227 Записывает в PerObjectInfoStorageCountPerItem значение sizeof(FPerObjectInfo) + PerObjectInfoStorageCountForConnections - 1U
229 Вызывает InitFilters()
230 Вызывает InitObjectScopeHysteresis()
```

<a id="sym-1489511"></a>

## UE::Net::Private::FReplicationFiltering::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 233 · function

```
void UE::Net::Private::FReplicationFiltering::Deinit()
```

AST · строки 233–245

```
235 Перебор — for (FFilterInfo& FilterInfo : DynamicFilterInfos)
237   Если (FilterInfo.Filter)
239     Вызывает FilterInfo.Filter->Deinit()
244 Вызывает SetNetObjectListsSize(0)
```

<a id="sym-1489512"></a>

## UE::Net::Private::FReplicationFiltering::SetNetObjectListsSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 247 · function

```
void UE::Net::Private::FReplicationFiltering::SetNetObjectListsSize(FInternalNetRefIndex MaxInternalIndex)
```

AST · строки 247–293

```
249 Записывает в WordCountForObjectBitArrays значение Align(MaxInternalIndex, sizeof(FNetBitArrayBase::StorageWordType) * 8U) / (sizeof(FNetBitArrayBase::StorageWordType) * 8U)
253 Вызывает ObjectsWithDirtyOwnerFilter.SetNumBits(MaxInternalIndex)
254 Вызывает ObjectsWithDirtyOwner.SetNumBits(MaxInternalIndex)
255 Вызывает ObjectsWithOwnerFilter.SetNumBits(MaxInternalIndex)
256 Вызывает ObjectsWithPerObjectInfo.SetNumBits(MaxInternalIndex)
258 Вызывает ScopeDeltaPrevObjects.SetNumBits(MaxInternalIndex)
259 Вызывает ScopeDeltaNewlyInObjects.SetNumBits(MaxInternalIndex)
260 Вызывает ScopeDeltaNewlyOutObjects.SetNumBits(MaxInternalIndex)
262 Вызывает DynamicFilterEnabledObjects.SetNumBits(MaxInternalIndex)
264 Вызывает ObjectsRequiringDynamicFilterUpdate.SetNumBits(MaxInternalIndex)
269 Вызывает ObjectIndexToPerObjectInfoIndex.SetNumZeroed(MaxInternalIndex)
270 Вызывает ObjectIndexToOwningConnection.SetNumZeroed(MaxInternalIndex)
271 Вызывает ObjectScopeHysteresisFrameCounts.SetNumZeroed(MaxInternalIndex)
272 Вызывает NetObjectFilteringInfos.SetNumZeroed(MaxInternalIndex)
277 Объявляет — const int32 PrevMaxSize = ObjectIndexToDynamicFilterIndex.Num();
278 Вызывает ObjectIndexToDynamicFilterIndex.SetNumUninitialized(MaxInternalIndex)
281 Если (MaxInternalIndex > 0)
283   Вызывает checkf(MaxInternalIndex > (uint32)PrevMaxSize, TEXT("Not expected for the array to get smaller."))
284   Объявляет — uint8* NewBufferToInit = ObjectIndexToDynamicFilterIndex.GetData();
285   Обновляет NewBufferToInit операцией += с PrevMaxSize
286   Вызывает FMemory::Memset(NewBufferToInit, InvalidDynamicFilterIndex, (MaxInternalIndex - PrevMaxSize) * sizeof(decltype(ObjectIndexToDynamicFilterIndex)::ElementType))
291 Вызывает HysteresisState.ObjectsToClear.SetNumBits(MaxInternalNetRefIndex)
292 Вызывает HysteresisState.ObjectsExemptFromHysteresis.SetNumBits(MaxInternalNetRefIndex)
```

<a id="sym-1489513"></a>

## UE::Net::Private::FReplicationFiltering::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 295 · function

```
void UE::Net::Private::FReplicationFiltering::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 295–325

```
297 Записывает в MaxInternalNetRefIndex значение NewMaxInternalIndex
299 Вызывает SetNetObjectListsSize(NewMaxInternalIndex)
303 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_ResizeAllPerConnectionLists)
305 Объявляет — auto ResizePerConnectionInfo = [this, NewMaxInternalIndex](uint32 ConnectionId) { FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnectionId]; this->SetPerConnectionListsSize(ConnectionInfo, NewMaxInternalIndex); };
311 Вызывает ValidConnections.ForAllSetBits(ResizePerConnectionInfo)
316 Объявляет — TArrayView<FNetObjectFilteringInfo> NewFilterInfoView = GetNetObjectFilteringInfos();
317 Перебор — for (FFilterInfo& FilterInfo : DynamicFilterInfos)
319   Если (FilterInfo.Filter)
321     Вызывает FilterInfo.Filter->MaxInternalNetRefIndexIncreased(NewMaxInternalIndex, NewFilterInfoView)
```

<a id="sym-1489514"></a>

## UE::Net::Private::FReplicationFiltering::OnMaxInternalNetRefIndexIncreased::__anon035e7e740102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 306 · function

```
UE::Net::Private::FReplicationFiltering::OnMaxInternalNetRefIndexIncreased::__anon035e7e740102(uint32 ConnectionId)
```

Лямбда AST · строки 306–309

```
305 Захват лямбды — [this, NewMaxInternalIndex]
307 Объявляет — FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnectionId];
308 Вызывает this->SetPerConnectionListsSize(ConnectionInfo, NewMaxInternalIndex)
```

<a id="sym-1489515"></a>

## UE::Net::Private::FReplicationFiltering::OnInternalNetRefIndicesFreed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 327 · function

```
void UE::Net::Private::FReplicationFiltering::OnInternalNetRefIndicesFreed(const TConstArrayView<FInternalNetRefIndex> & FreedIndices)
```

AST · строки 327–334

```
330 Перебор — for (const FInternalNetRefIndex ObjectIndex : FreedIndices)
332   Записывает в ObjectIndexToOwningConnection[ObjectIndex] значение UE::Net::InvalidConnectionId
```

<a id="sym-1489516"></a>

## UE::Net::Private::FReplicationFiltering::Filter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 336 · function

```
void UE::Net::Private::FReplicationFiltering::Filter()
```

AST · строки 336–379

```
338 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
339   Вызывает CSV_SCOPED_TIMING_STAT(Iris, Filter_PrePoll)
342 Операция — ++FrameIndex
344 Вызывает ResetRemovedConnections()
346 Вызывает InitNewConnections()
348 Вызывает UpdateObjectsInScope()
350 Вызывает UpdateGroupExclusionFiltering()
352 Вызывает UpdateGroupInclusionFiltering()
354 Вызывает UpdateOwnerFiltering()
356 Вызывает UpdateSubObjectFilters()
358 Вызывает PreUpdateObjectScopeHysteresis()
360 Если (HasDynamicFilters())
362   Вызывает UpdateDynamicFilters()
364 Иначе
368   Вызывает ValidConnections.ForAllSetBits([this](uint32 ConnectionId) { FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId]; ConnectionInfo.ObjectsInScope.Copy(ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering); })
375 Вызывает FilterNonRelevantObjects()
378 Вызывает NewConnections.ClearAllBits()
```

<a id="sym-1489517"></a>

## UE::Net::Private::FReplicationFiltering::Filter::__anon035e7e740202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 369 · function

```
UE::Net::Private::FReplicationFiltering::Filter::__anon035e7e740202(uint32 ConnectionId)
```

Лямбда AST · строки 369–372

```
368 Захват лямбды — [this]
370 Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
371 Вызывает ConnectionInfo.ObjectsInScope.Copy(ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering)
```

<a id="sym-1489518"></a>

## UE::Net::Private::FReplicationFiltering::FilterNonRelevantObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 381 · function

```
void UE::Net::Private::FReplicationFiltering::FilterNonRelevantObjects()
```

AST · строки 381–416

```
383 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_FilterNonRelevantObjects)
385 Если (bCVarRepFilterValidateNoSubObjectInScopeWithFilteredOutRootObject)
387   Вызывает ValidConnections.ForAllSetBits([this](uint32 ConnectionIndex) { ensureMsgf(!HasSubObjectInScopeWithFilteredOutRootObject(ConnectionIndex), TEXT("Connection %u has orphaned subobjects."), ConnectionIndex); })
393 Если (!bCVarRepFilterCullNonRelevant)
396   Вызывает NetRefHandleManager->GetRelevantObjectsInternalIndices().Copy(NetRefHandleManager->GetCurrentFrameScopableInternalIndices())
397   Завершает вызов без значения
401 Объявляет — FNetBitArrayView GlobalRelevantObjects = NetRefHandleManager->GetRelevantObjectsInternalIndices();
402 Вызывает BuildAlwaysRelevantList(GlobalRelevantObjects, NetRefHandleManager->GetCurrentFrameScopableInternalIndices())
407 Объявляет — auto MergeConnectionScopes = [this, &GlobalRelevantObjects](uint32 ConnectionId) { const FNetBitArrayView ConnectionFilteredScope = MakeNetBitArrayView(ConnectionInfos[ConnectionId].ObjectsInScope); GlobalRelevantObjects.Combine(ConnectionFilteredScope, FNetBitArray::OrOp); };
413 Вызывает ValidConnections.ForAllSetBits(MergeConnectionScopes)
```

<a id="sym-1489519"></a>

## UE::Net::Private::FReplicationFiltering::FilterNonRelevantObjects::__anon035e7e740302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 388 · function

```
UE::Net::Private::FReplicationFiltering::FilterNonRelevantObjects::__anon035e7e740302(uint32 ConnectionIndex)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — [this]
389 Вызывает ensureMsgf(!HasSubObjectInScopeWithFilteredOutRootObject(ConnectionIndex), TEXT("Connection %u has orphaned subobjects."), ConnectionIndex)
```

<a id="sym-1489520"></a>

## UE::Net::Private::FReplicationFiltering::FilterNonRelevantObjects::__anon035e7e740402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 408 · function

```
UE::Net::Private::FReplicationFiltering::FilterNonRelevantObjects::__anon035e7e740402(uint32 ConnectionId)
```

Лямбда AST · строки 408–411

```
407 Захват лямбды — [this, &GlobalRelevantObjects]
409 Объявляет — const FNetBitArrayView ConnectionFilteredScope = MakeNetBitArrayView(ConnectionInfos[ConnectionId].ObjectsInScope);
410 Вызывает GlobalRelevantObjects.Combine(ConnectionFilteredScope, FNetBitArray::OrOp)
```

<a id="sym-1489521"></a>

## UE::Net::Private::FReplicationFiltering::BuildAlwaysRelevantList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 418 · function

```
void UE::Net::Private::FReplicationFiltering::BuildAlwaysRelevantList(FNetBitArrayView OutAlwaysRelevantList,const FNetBitArrayView ScopeList) const
```

AST · строки 418–439

```
420 Объявляет — const uint32 MaxWords = OutAlwaysRelevantList.GetNumWords();
423 Объявляет — const uint32* const ScopeListData = ScopeList.GetDataChecked(MaxWords);
426 Объявляет — const uint32* const WithOwnerData = ObjectsWithOwnerFilter.GetDataChecked(MaxWords);
427 Объявляет — const uint32* const DynamicFilteredData = DynamicFilterEnabledObjects.GetDataChecked(MaxWords);
429 Объявляет — const FNetBitArrayView GroupFilteredOutView = Groups->GetGroupFilteredOutObjects();
430 Объявляет — const uint32* const GroupFilteredOutData = GroupFilteredOutView.GetDataChecked(MaxWords);
432 Объявляет — uint32* OutAlwaysRelevantListData = OutAlwaysRelevantList.GetDataChecked(MaxWords);
434 Цикл — for (uint32 WordIndex = 0; WordIndex < MaxWords; ++WordIndex)
437   Записывает в OutAlwaysRelevantListData[WordIndex] значение ScopeListData[WordIndex] & ~(WithOwnerData[WordIndex] | DynamicFilteredData[WordIndex] | GroupFilteredOutData[WordIndex])
```

<a id="sym-1489522"></a>

## UE::Net::Private::FReplicationFiltering::UpdateDynamicFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 442 · function

```
void UE::Net::Private::FReplicationFiltering::UpdateDynamicFilters()
```

AST · строки 442–449

```
444 Вызывает NotifyFiltersOfDirtyObjects()
446 Вызывает PreUpdateDynamicFiltering()
447 Вызывает UpdateDynamicFiltering()
448 Вызывает PostUpdateDynamicFiltering()
```

<a id="sym-1489523"></a>

## UE::Net::Private::FReplicationFiltering::SetOwningConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 451 · function

```
void UE::Net::Private::FReplicationFiltering::SetOwningConnection(FInternalNetRefIndex ObjectIndex,uint32 ConnectionId)
```

AST · строки 451–472

```
454 Если ((ConnectionId != 0U) && !Connections->IsValidConnection(ConnectionId))
456   Вызывает UE_LOGF(LogIrisFiltering, Warning, "Trying to set unknown owning connection on object %u. Connection: %u", ObjectIndex, ConnectionId)
457   Завершает вызов без значения
460 Объявляет — const uint16 OldConnectionId = ObjectIndexToOwningConnection[ObjectIndex];
461 Записывает в ObjectIndexToOwningConnection[ObjectIndex] значение static_cast<uint16>(ConnectionId)
462 Если (ConnectionId != OldConnectionId)
464   Записывает в bHasDirtyOwner значение 1
465   Вызывает ObjectsWithDirtyOwner.SetBit(ObjectIndex)
466   Если (HasOwnerFilter(ObjectIndex))
468     Записывает в bHasDirtyOwnerFilter значение 1
469     Вызывает ObjectsWithDirtyOwnerFilter.SetBit(ObjectIndex)
```

<a id="sym-1489524"></a>

## UE::Net::Private::FReplicationFiltering::SetFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 474 · function

```
bool UE::Net::Private::FReplicationFiltering::SetFilter(FInternalNetRefIndex ObjectIndex,FNetObjectFilterHandle Filter,FName FilterConfigProfile)
```

AST · строки 474–594

```
476 Если (Filter == ConnectionFilterHandle)
478   Вызывает ensureMsgf(false, TEXT("Use SetConnectionFilter to enable connection filtering of objects. Cause of ensure must be fixed!"))
479   Возвращает false
482 Вызывает UE_LOGF(LogIrisFiltering, Verbose, "Setting filter %ls to %ls (profile %ls)", *GetFilterName(Filter).ToString(), *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), *FilterConfigProfile.ToString())
484 Объявляет — const bool bWantsToUseDynamicFilter = FNetObjectFilterHandleUtil::IsDynamicFilter(Filter);
485 Объявляет — const uint8 OldDynamicFilterIndex = ObjectIndexToDynamicFilterIndex[ObjectIndex];
486 Объявляет — const uint32 NewDynamicFilterIndex = bWantsToUseDynamicFilter ? FNetObjectFilterHandleUtil::GetDynamicFilterIndex(Filter) : InvalidDynamicFilterIndex;
487 Объявляет — const bool bWasUsingDynamicFilter = OldDynamicFilterIndex != InvalidDynamicFilterIndex;
490 Если (bWantsToUseDynamicFilter && !IsValidDynamicFilter(NewDynamicFilterIndex))
492   Вызывает ensureMsgf(false, TEXT("Invalid dynamic filter 0x%08X. Filter is not being changed. Cause of ensure must be fixed!"), NewDynamicFilterIndex)
493   Возвращает false
495 Иначе
495   Если (!bWantsToUseDynamicFilter && (Filter != InvalidNetObjectFilterHandle) && (Filter != ToOwnerFilterHandle))
497     Вызывает ensureMsgf(false, TEXT("Invalid static filter 0x%08X. Filter is not being changed. Cause of ensure must be fixed!"), Filter)
498     Возвращает false
501 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
502 Объявляет — const TNetChunkedArray<uint8*>& ReplicatedObjectsStateBuffers = NetRefHandleManager->GetReplicatedObjectStateBuffers();
504 Если (bWantsToUseDynamicFilter && (ObjectData.SubObjectRootIndex != InvalidInternalNetRefIndex))
506   Вызывает UE_LOGF(LogIrisFiltering, Warning, "Cannot set dynamic filters on subobjects. Filter change for %ls is ignored", *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex))
507   Возвращает false
510 Объявляет — auto ClearAndDirtyStaticFilter = [this](uint32 ObjIndex) { this->bHasDirtyOwnerFilter = 1; this->ObjectsWithOwnerFilter.ClearBit(ObjIndex); this->ObjectsWithDirtyOwnerFilter.SetBit(ObjIndex); this->FreePerObjectInfoForObject(ObjIndex); };
519 Объявляет — const FInternalNetRefIndexManager NetRefIndexManager(*NetRefHandleManager);
521 Объявляет — auto TrySetDynamicFilter = [this, &ObjectData, &ReplicatedObjectsStateBuffers, FilterConfigProfile, NetRefIndexManager](uint32 ObjIndex, uint32 FilterIndex) { FNetObjectFilteringInfo& NetObjectFilteringInfo = this->NetObjectFilteringInfos[ObjIndex]; NetObjectFilteringInfo = {}; FNetObjectFilterAddObjectParams AddParams { .OutInfo = NetObjectFilteringInfo, .ProfileName = FilterConfigProfile, .InstanceProtocol = ObjectData.InstanceProtocol, .Protocol = ObjectData.Protocol, .NetRefIndexManager = NetRefIndexManager, .StateBuffer = ReplicatedObjectsStateBuffers[ObjIndex] }; FFilterInfo& FilterInfo = this->DynamicFilterInfos[FilterIndex]; if (FilterInfo.Filter->AddObject(ObjIndex, AddParams)) { ++FilterInfo.ObjectCount; FilterInfo.Filter->GetFilteredObjects().SetBit(ObjIndex); this->ObjectIndexToDynamicFilterIndex[ObjIndex] = static_cast<uint8>(FilterIndex); this->DynamicFilterEnabledObjects.SetBit(ObjIndex); this->ObjectScopeHysteresisFrameCounts[ObjIndex] = this->GetObjectScopeHysteresisFrameCount(FilterConfigProfile); return true; } return false; };
551 Если (bWasUsingDynamicFilter)
553   Вызывает RemoveFromDynamicFilter(ObjectIndex, OldDynamicFilterIndex)
556 Иначе
558   Вызывает ClearAndDirtyStaticFilter(ObjectIndex)
562 Если (bWantsToUseDynamicFilter)
564   Объявляет — const bool bSuccess = TrySetDynamicFilter(ObjectIndex, NewDynamicFilterIndex);
565   Если (bSuccess)
567     Возвращает true
569   Иначе
571     Вызывает UE_LOGF(LogIrisFiltering, Verbose, "Filter '%ls' does not support object %ls.", ToCStr(DynamicFilterInfos[NewDynamicFilterIndex].Filter->GetFName().GetPlainNameString()), *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex))
572     Возвращает false
576 Иначе
578   Если (Filter == InvalidNetObjectFilterHandle)
580     Возвращает true
582   Иначе
582     Если (Filter == ToOwnerFilterHandle)
584       Вызывает ObjectsWithOwnerFilter.SetBit(ObjectIndex)
585       Возвращает true
589   Вызывает check(false)
593 Возвращает false
```

<a id="sym-1489525"></a>

## UE::Net::Private::FReplicationFiltering::SetFilter::__anon035e7e740502

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 511 · function

```
UE::Net::Private::FReplicationFiltering::SetFilter::__anon035e7e740502(uint32 ObjIndex)
```

Лямбда AST · строки 511–517

```
510 Захват лямбды — [this]
512 Записывает в this->bHasDirtyOwnerFilter значение 1
514 Вызывает this->ObjectsWithOwnerFilter.ClearBit(ObjIndex)
515 Вызывает this->ObjectsWithDirtyOwnerFilter.SetBit(ObjIndex)
516 Вызывает this->FreePerObjectInfoForObject(ObjIndex)
```

<a id="sym-1489526"></a>

## UE::Net::Private::FReplicationFiltering::SetFilter::__anon035e7e740602

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 522 · function

```
UE::Net::Private::FReplicationFiltering::SetFilter::__anon035e7e740602(uint32 ObjIndex, uint32 FilterIndex)
```

Лямбда AST · строки 522–548

```
521 Захват лямбды — [this, &ObjectData, &ReplicatedObjectsStateBuffers, FilterConfigProfile, NetRefIndexManager]
523 Объявляет — FNetObjectFilteringInfo& NetObjectFilteringInfo = this->NetObjectFilteringInfos[ObjIndex];
524 Записывает в NetObjectFilteringInfo значение {}
526 Объявляет — FNetObjectFilterAddObjectParams AddParams { .OutInfo = NetObjectFilteringInfo, .ProfileName = FilterConfigProfile, .InstanceProtocol = ObjectData.InstanceProtocol, .Protocol = ObjectData.Protocol, .NetRefIndexManager = NetRefIndexManager, .StateBuffer = ReplicatedObjectsStateBuffers[ObjIndex] };
536 Объявляет — FFilterInfo& FilterInfo = this->DynamicFilterInfos[FilterIndex];
537 Если (FilterInfo.Filter->AddObject(ObjIndex, AddParams))
539   Операция — ++FilterInfo.ObjectCount
540   Вызывает FilterInfo.Filter->GetFilteredObjects().SetBit(ObjIndex)
541   Записывает в this->ObjectIndexToDynamicFilterIndex[ObjIndex] значение static_cast<uint8>(FilterIndex)
542   Вызывает this->DynamicFilterEnabledObjects.SetBit(ObjIndex)
543   Записывает в this->ObjectScopeHysteresisFrameCounts[ObjIndex] значение this->GetObjectScopeHysteresisFrameCount(FilterConfigProfile)
544   Возвращает true
547 Возвращает false
```

<a id="sym-1489527"></a>

## UE::Net::Private::FReplicationFiltering::IsUsingSpatialFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 596 · function

```
bool UE::Net::Private::FReplicationFiltering::IsUsingSpatialFilter(FInternalNetRefIndex ObjectIndex) const
```

AST · строки 596–607

```
598 Объявляет — const uint8 DynamicFilterIndex = ObjectIndexToDynamicFilterIndex[ObjectIndex];
599 Если (!IsValidDynamicFilter(DynamicFilterIndex))
601   Возвращает false
604 Объявляет — const FFilterInfo& FilterInfo = DynamicFilterInfos[DynamicFilterIndex];
605 Объявляет — const bool bIsUsingSpatialFilter = EnumHasAnyFlags(FilterInfo.Filter->GetFilterTraits(), ENetFilterTraits::Spatial);
606 Возвращает bIsUsingSpatialFilter
```

<a id="sym-1489528"></a>

## UE::Net::Private::FReplicationFiltering::GetFilterHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 609 · function

```
FNetObjectFilterHandle UE::Net::Private::FReplicationFiltering::GetFilterHandle(const FName FilterName) const
```

AST · строки 609–620

```
611 Перебор — for (const FFilterInfo& Info : DynamicFilterInfos)
613   Если (Info.Name == FilterName)
615     Возвращает FNetObjectFilterHandleUtil::MakeDynamicFilterHandle(static_cast<uint32>(&Info - DynamicFilterInfos.GetData()))
619 Возвращает InvalidNetObjectFilterHandle
```

<a id="sym-1489529"></a>

## UE::Net::Private::FReplicationFiltering::GetFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 622 · function

```
UNetObjectFilter * UE::Net::Private::FReplicationFiltering::GetFilter(const FName FilterName) const
```

AST · строки 622–633

```
624 Перебор — for (const FFilterInfo& Info : DynamicFilterInfos)
626   Если (Info.Name == FilterName)
628     Возвращает Info.Filter.Get()
632 Возвращает nullptr
```

<a id="sym-1489530"></a>

## UE::Net::Private::FReplicationFiltering::GetFilterName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 635 · function

```
FName UE::Net::Private::FReplicationFiltering::GetFilterName(FNetObjectFilterHandle Filter) const
```

AST · строки 635–644

```
637 Если (FNetObjectFilterHandleUtil::IsDynamicFilter(Filter))
639   Объявляет — const uint32 DynamicFilterIndex = FNetObjectFilterHandleUtil::GetDynamicFilterIndex(Filter);
640   Возвращает DynamicFilterInfos[DynamicFilterIndex].Name
643 Возвращает GetStaticFilterName(Filter)
```

<a id="sym-1489531"></a>

## UE::Net::Private::FReplicationFiltering::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 647 · function

```
void UE::Net::Private::FReplicationFiltering::AddConnection(uint32 ConnectionId,ENetConnectionTraits NetConnectionTraits)
```

AST · строки 647–664

```
649 Записывает в bHasNewConnection значение 1
650 Вызывает ValidConnections.SetBit(ConnectionId)
651 Вызывает NewConnections.SetBit(ConnectionId)
653 Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::AddConnection ConnectionId: %u", ConnectionId)
655 Перебор — for (FFilterInfo& Info : DynamicFilterInfos)
657   Если (Info.Filter)
659     Вызывает Info.Filter->AddConnection(ConnectionId)
```

<a id="sym-1489532"></a>

## UE::Net::Private::FReplicationFiltering::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 666 · function

```
void UE::Net::Private::FReplicationFiltering::RemoveConnection(uint32 ConnectionId)
```

AST · строки 666–702

```
668 Записывает в bHasRemovedConnection значение 1U
669 Вызывает ValidConnections.ClearBit(ConnectionId)
671 Вызывает NewConnections.ClearBit(ConnectionId)
673 Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::RemoveConnection ConnectionId: %u", ConnectionId)
676 Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
677 Вызывает ConnectionInfo.Deinit()
679 Перебор — for (FFilterInfo& Info : DynamicFilterInfos)
681   Если (Info.Filter)
683     Вызывает Info.Filter->RemoveConnection(ConnectionId)
688 Объявляет — FConnectionHandle ConnectionHandle(ConnectionId);
689 Вызывает SubObjectFilterGroups.ForAllSetBits([this, ConnectionId, ConnectionHandle](uint32 GroupIndex) { if (!FNetObjectGroupHandle::IsReservedNetObjectGroupIndex(static_cast<FNetObjectGroupHandle::FGroupIndexType>(GroupIndex))) { // Clear the connection specific info in the group filter info and disallow replication. if (FPerSubObjectFilterGroupInfo* GroupInfo = GetPerSubObjectFilterGroupInfo(static_cast<FNetObjectGroupHandle::FGroupIndexType>(GroupIndex))) { GroupInfo->ConnectionFilterStatus.RemoveConnection(ConnectionHandle); SetConnectionFilterStatus(*GetPerObjectInfo(GroupInfo->ConnectionStateIndex), ConnectionId, ENetFilterStatus::Disallow); DirtySubObjectFilterGroups.SetBit(GroupIndex); } } })
```

<a id="sym-1489533"></a>

## UE::Net::Private::FReplicationFiltering::RemoveConnection::__anon035e7e740702

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 690 · function

```
UE::Net::Private::FReplicationFiltering::RemoveConnection::__anon035e7e740702(uint32 GroupIndex)
```

Лямбда AST · строки 690–701

```
689 Захват лямбды — [this, ConnectionId, ConnectionHandle]
691 Если (!FNetObjectGroupHandle::IsReservedNetObjectGroupIndex(static_cast<FNetObjectGroupHandle::FGroupIndexType>(GroupIndex)))
694   Если (FPerSubObjectFilterGroupInfo* GroupInfo = GetPerSubObjectFilterGroupInfo(static_cast<FNetObjectGroupHandle::FGroupIndexType>(GroupIndex)))
696     Вызывает GroupInfo->ConnectionFilterStatus.RemoveConnection(ConnectionHandle)
697     Вызывает SetConnectionFilterStatus(*GetPerObjectInfo(GroupInfo->ConnectionStateIndex), ConnectionId, ENetFilterStatus::Disallow)
698     Вызывает DirtySubObjectFilterGroups.SetBit(GroupIndex)
```

<a id="sym-1489534"></a>

## UE::Net::Private::FReplicationFiltering::InitNewConnections

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 704 · function

```
void UE::Net::Private::FReplicationFiltering::InitNewConnections()
```

AST · строки 704–834

```
706 Если (!bHasNewConnection)
708   Завершает вызов без значения
711 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_InitNewConnections)
713 Записывает в bHasNewConnection значение 0
715 Объявляет — auto InitNewConnection = [this](uint32 ConnectionId) { // Copy default scope const FNetBitArrayView ScopableInternalIndices = NetRefHandleManager->GetCurrentFrameScopableInternalIndices(); FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnectionId]; const FInternalNetRefIndex CurrentMaxInternalindex = NetRefHandleManager->GetCurrentMaxInternalNetRefIndex(); this->SetPerConnectionListsSize(ConnectionInfo, CurrentMaxInternalindex); ConnectionInfo.ConnectionFilteredObjects.Copy(ScopableInternalIndices); ConnectionInfo.ConnectionFilteredObjects.ClearBit(InvalidInternalNetRefIndex); // Update group exclusion filtering { auto InitExclusionGroupFilterForConnection = [this, &ConnectionInfo, ConnectionId](uint32 InGroupIndex) { const FNetObjectGroupHandle::FGroupIndexType GroupIndex = static_cast<FNetObjectGroupHandle::FGroupIndexType>(InGroupIndex); const FPerObjectInfo* ConnectionState = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex); // Setup exclusion filter for connection if (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Disallow) { // Apply filter const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(GroupIndex); FNetBitArray& GroupExcludedObjects = ConnectionInfo.GroupExcludedObjects; for (const FInternalNetRefIndex ObjectIndex : Group->Members) { GroupExcludedObjects.SetBit(ObjectIndex); // Filter subobjects for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { GroupExcludedObjects.SetBit(SubObjectIndex); } } } }; ExclusionFilterGroups.ForAllSetBits(InitExclusionGroupFilterForConnection); } // Update group inclusion filtering { auto InitInclusionGroupFilterForConnection = [this, &ConnectionInfo, ConnectionId](uint32 InGroupIndex) { const FNetObjectGroupHandle::FGroupIndexType GroupIndex = static_cast<FNetObjectGroupHandle::FGroupIndexType>(InGroupIndex); const FPerObjectInfo* ConnectionState = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex); // Setup inclusion filter for connection if (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Allow) { const FNetBitArray& ObjectsInScope = ConnectionInfo.ConnectionFilteredObjects; const FNetBitArrayView SubObjectInternalIndices = NetRefHandleManager->GetSubObjectInternalIndicesView(); // Apply filter const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(GroupIndex); FNetBitArray& GroupIncludedObjects = ConnectionInfo.GroupIncludedObjects; for (const FInternalNetRefIndex ObjectIndex : Group->Members) { // SubObjects follow root object. if (UNLIKELY(SubObjectInternalIndices.GetBit(ObjectIndex))) { continue; } GroupIncludedObjects.SetBit(ObjectIndex); // Filter subobjects for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { GroupIncludedObjects.SetBit(SubObjectIndex); } } } }; InclusionFilterGroups.ForAllSetBits(InitInclusionGroupFilterForConnection); } // Update connection scope with owner filtering { auto MaskObjectToOwner = [this, ConnectionId, &ConnectionInfo](uint32 ObjectIndex) { const bool bIsOwner = (ConnectionId == ObjectIndexToOwningConnection[ObjectIndex]); ConnectionInfo.ConnectionFilteredObjects.SetBitValue(ObjectIndex, bIsOwner); for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { ConnectionInfo.ConnectionFilteredObjects.SetBitValue(SubObjectIndex, bIsOwner); } }; ObjectsWithOwnerFilter.ForAllSetBits(MaskObjectToOwner); } // Update connection scope with connection filtering { auto MaskObjectToConnection = [this, ConnectionId, &ConnectionInfo](uint32 ObjectIndex) { const PerObjectInfoIndexType ObjectInfoIndex = ObjectIndexToPerObjectInfoIndex[ObjectIndex]; const FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex); const ENetFilterStatus ReplicationStatus = GetConnectionFilterStatus(*ObjectInfo, ConnectionId); const bool bIsAllowedToReplicate = (ReplicationStatus == ENetFilterStatus::Allow); ConnectionInfo.ConnectionFilteredObjects.SetBitValue(ObjectIndex, bIsAllowedToReplicate); for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { ConnectionInfo.ConnectionFilteredObjects.SetBitValue(SubObjectIndex, bIsAllowedToReplicate); } }; ObjectsWithPerObjectInfo.ForAllSetBits(MaskObjectToConnection); } // Combine connection and group filtering ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.Copy(ConnectionInfo.ConnectionFilteredObjects); ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.Combine(ConnectionInfo.GroupExcludedObjects, FNetBitArray::AndNotOp); };
833 Вызывает NewConnections.ForAllSetBits(InitNewConnection)
```

<a id="sym-1489535"></a>

## UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 716 · function

```
UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802(uint32 ConnectionId)
```

Лямбда AST · строки 716–831

```
715 Захват лямбды — [this]
718 Объявляет — const FNetBitArrayView ScopableInternalIndices = NetRefHandleManager->GetCurrentFrameScopableInternalIndices();
719 Объявляет — FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnectionId];
721 Объявляет — const FInternalNetRefIndex CurrentMaxInternalindex = NetRefHandleManager->GetCurrentMaxInternalNetRefIndex();
723 Вызывает this->SetPerConnectionListsSize(ConnectionInfo, CurrentMaxInternalindex)
725 Вызывает ConnectionInfo.ConnectionFilteredObjects.Copy(ScopableInternalIndices)
726 Вызывает ConnectionInfo.ConnectionFilteredObjects.ClearBit(InvalidInternalNetRefIndex)
730 Объявляет — auto InitExclusionGroupFilterForConnection = [this, &ConnectionInfo, ConnectionId](uint32 InGroupIndex) { const FNetObjectGroupHandle::FGroupIndexType GroupIndex = static_cast<FNetObjectGroupHandle::FGroupIndexType>(InGroupIndex); const FPerObjectInfo* ConnectionState = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex); // Setup exclusion filter for connection if (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Disallow) { // Apply filter const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(GroupIndex); FNetBitArray& GroupExcludedObjects = ConnectionInfo.GroupExcludedObjects; for (const FInternalNetRefIndex ObjectIndex : Group->Members) { GroupExcludedObjects.SetBit(ObjectIndex); // Filter subobjects for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { GroupExcludedObjects.SetBit(SubObjectIndex); } } } };
754 Вызывает ExclusionFilterGroups.ForAllSetBits(InitExclusionGroupFilterForConnection)
759 Объявляет — auto InitInclusionGroupFilterForConnection = [this, &ConnectionInfo, ConnectionId](uint32 InGroupIndex) { const FNetObjectGroupHandle::FGroupIndexType GroupIndex = static_cast<FNetObjectGroupHandle::FGroupIndexType>(InGroupIndex); const FPerObjectInfo* ConnectionState = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex); // Setup inclusion filter for connection if (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Allow) { const FNetBitArray& ObjectsInScope = ConnectionInfo.ConnectionFilteredObjects; const FNetBitArrayView SubObjectInternalIndices = NetRefHandleManager->GetSubObjectInternalIndicesView(); // Apply filter const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(GroupIndex); FNetBitArray& GroupIncludedObjects = ConnectionInfo.GroupIncludedObjects; for (const FInternalNetRefIndex ObjectIndex : Group->Members) { // SubObjects follow root object. if (UNLIKELY(SubObjectInternalIndices.GetBit(ObjectIndex))) { continue; } GroupIncludedObjects.SetBit(ObjectIndex); // Filter subobjects for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { GroupIncludedObjects.SetBit(SubObjectIndex); } } } };
792 Вызывает InclusionFilterGroups.ForAllSetBits(InitInclusionGroupFilterForConnection)
797 Объявляет — auto MaskObjectToOwner = [this, ConnectionId, &ConnectionInfo](uint32 ObjectIndex) { const bool bIsOwner = (ConnectionId == ObjectIndexToOwningConnection[ObjectIndex]); ConnectionInfo.ConnectionFilteredObjects.SetBitValue(ObjectIndex, bIsOwner); for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { ConnectionInfo.ConnectionFilteredObjects.SetBitValue(SubObjectIndex, bIsOwner); } };
807 Вызывает ObjectsWithOwnerFilter.ForAllSetBits(MaskObjectToOwner)
812 Объявляет — auto MaskObjectToConnection = [this, ConnectionId, &ConnectionInfo](uint32 ObjectIndex) { const PerObjectInfoIndexType ObjectInfoIndex = ObjectIndexToPerObjectInfoIndex[ObjectIndex]; const FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex); const ENetFilterStatus ReplicationStatus = GetConnectionFilterStatus(*ObjectInfo, ConnectionId); const bool bIsAllowedToReplicate = (ReplicationStatus == ENetFilterStatus::Allow); ConnectionInfo.ConnectionFilteredObjects.SetBitValue(ObjectIndex, bIsAllowedToReplicate); for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { ConnectionInfo.ConnectionFilteredObjects.SetBitValue(SubObjectIndex, bIsAllowedToReplicate); } };
825 Вызывает ObjectsWithPerObjectInfo.ForAllSetBits(MaskObjectToConnection)
829 Вызывает ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.Copy(ConnectionInfo.ConnectionFilteredObjects)
830 Вызывает ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.Combine(ConnectionInfo.GroupExcludedObjects, FNetBitArray::AndNotOp)
```

<a id="sym-1489536"></a>

## UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802::__anon035e7e740902

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 731 · function

```
UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802::__anon035e7e740902(uint32 InGroupIndex)
```

Лямбда AST · строки 731–752

```
730 Захват лямбды — [this, &ConnectionInfo, ConnectionId]
732 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = static_cast<FNetObjectGroupHandle::FGroupIndexType>(InGroupIndex);
733 Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex);
736 Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Disallow)
739   Объявляет — const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(GroupIndex);
740   Объявляет — FNetBitArray& GroupExcludedObjects = ConnectionInfo.GroupExcludedObjects;
741   Перебор — for (const FInternalNetRefIndex ObjectIndex : Group->Members)
743     Вызывает GroupExcludedObjects.SetBit(ObjectIndex)
746     Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
748       Вызывает GroupExcludedObjects.SetBit(SubObjectIndex)
```

<a id="sym-1489537"></a>

## UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802::__anon035e7e740a02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 760 · function

```
UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802::__anon035e7e740a02(uint32 InGroupIndex)
```

Лямбда AST · строки 760–790

```
759 Захват лямбды — [this, &ConnectionInfo, ConnectionId]
761 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = static_cast<FNetObjectGroupHandle::FGroupIndexType>(InGroupIndex);
762 Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex);
765 Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Allow)
767   Объявляет — const FNetBitArray& ObjectsInScope = ConnectionInfo.ConnectionFilteredObjects;
768   Объявляет — const FNetBitArrayView SubObjectInternalIndices = NetRefHandleManager->GetSubObjectInternalIndicesView();
771   Объявляет — const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(GroupIndex);
772   Объявляет — FNetBitArray& GroupIncludedObjects = ConnectionInfo.GroupIncludedObjects;
773   Перебор — for (const FInternalNetRefIndex ObjectIndex : Group->Members)
776     Если (UNLIKELY(SubObjectInternalIndices.GetBit(ObjectIndex)))
778       Переходит к следующей итерации — continue;
781     Вызывает GroupIncludedObjects.SetBit(ObjectIndex)
784     Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
786       Вызывает GroupIncludedObjects.SetBit(SubObjectIndex)
```

<a id="sym-1489538"></a>

## UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802::__anon035e7e740b02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 798 · function

```
UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802::__anon035e7e740b02(uint32 ObjectIndex)
```

Лямбда AST · строки 798–805

```
797 Захват лямбды — [this, ConnectionId, &ConnectionInfo]
799 Объявляет — const bool bIsOwner = (ConnectionId == ObjectIndexToOwningConnection[ObjectIndex]);
800 Вызывает ConnectionInfo.ConnectionFilteredObjects.SetBitValue(ObjectIndex, bIsOwner)
801 Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
803   Вызывает ConnectionInfo.ConnectionFilteredObjects.SetBitValue(SubObjectIndex, bIsOwner)
```

<a id="sym-1489539"></a>

## UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802::__anon035e7e740c02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 813 · function

```
UE::Net::Private::FReplicationFiltering::InitNewConnections::__anon035e7e740802::__anon035e7e740c02(uint32 ObjectIndex)
```

Лямбда AST · строки 813–823

```
812 Захват лямбды — [this, ConnectionId, &ConnectionInfo]
814 Объявляет — const PerObjectInfoIndexType ObjectInfoIndex = ObjectIndexToPerObjectInfoIndex[ObjectIndex];
815 Объявляет — const FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex);
816 Объявляет — const ENetFilterStatus ReplicationStatus = GetConnectionFilterStatus(*ObjectInfo, ConnectionId);
817 Объявляет — const bool bIsAllowedToReplicate = (ReplicationStatus == ENetFilterStatus::Allow);
818 Вызывает ConnectionInfo.ConnectionFilteredObjects.SetBitValue(ObjectIndex, bIsAllowedToReplicate)
819 Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
821   Вызывает ConnectionInfo.ConnectionFilteredObjects.SetBitValue(SubObjectIndex, bIsAllowedToReplicate)
```

<a id="sym-1489540"></a>

## UE::Net::Private::FReplicationFiltering::ResetRemovedConnections

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 836 · function

```
void UE::Net::Private::FReplicationFiltering::ResetRemovedConnections()
```

AST · строки 836–865

```
838 Если (!bHasRemovedConnection)
840   Завершает вызов без значения
843 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_ResetRemovedConnections)
845 Записывает в bHasRemovedConnection значение 0
850 Объявляет — auto ResetGroupFilterStatus = [this](uint32 GroupIndex) { FPerObjectInfo* ConnectionStateInfo = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex); // Special case we want to mask with the valid connections const uint32 NumWords = this->ValidConnections.GetNumWords(); // We do not need to do anything more than to restore the state to the default as we reset the effects of the filter for (uint32 WordIt = 0; WordIt < NumWords; ++WordIt) { ConnectionStateInfo->ConnectionIds[WordIt] &= ValidConnections.GetWord(WordIt); } };
864 Вызывает FNetBitArray::ForAllSetBits(ExclusionFilterGroups, InclusionFilterGroups, FNetBitArrayBase::OrOp, ResetGroupFilterStatus)
```

<a id="sym-1489541"></a>

## UE::Net::Private::FReplicationFiltering::ResetRemovedConnections::__anon035e7e740d02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 851 · function

```
UE::Net::Private::FReplicationFiltering::ResetRemovedConnections::__anon035e7e740d02(uint32 GroupIndex)
```

Лямбда AST · строки 851–862

```
850 Захват лямбды — [this]
852 Объявляет — FPerObjectInfo* ConnectionStateInfo = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex);
855 Объявляет — const uint32 NumWords = this->ValidConnections.GetNumWords();
858 Цикл — for (uint32 WordIt = 0; WordIt < NumWords; ++WordIt)
860   Обновляет ConnectionStateInfo->ConnectionIds[WordIt] операцией &= с ValidConnections.GetWord(WordIt)
```

<a id="sym-1489542"></a>

## UE::Net::Private::FReplicationFiltering::SetPerConnectionListsSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 867 · function

```
void UE::Net::Private::FReplicationFiltering::SetPerConnectionListsSize(FPerConnectionInfo & ConnectionInfo,FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 867–893

```
869 Вызывает ConnectionInfo.ConnectionFilteredObjects.SetNumBits(NewMaxInternalIndex)
872 Вызывает ConnectionInfo.GroupExcludedObjects.SetNumBits(NewMaxInternalIndex)
875 Вызывает ConnectionInfo.GroupIncludedObjects.SetNumBits(NewMaxInternalIndex)
878 Вызывает ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.SetNumBits(NewMaxInternalIndex)
881 Вызывает ConnectionInfo.FilteredOutCreationDependents.SetNumBits(NewMaxInternalIndex)
884 Вызывает ConnectionInfo.ObjectsInScope.SetNumBits(NewMaxInternalIndex)
886 Если (HasDynamicFilters())
888   Вызывает ConnectionInfo.DynamicFilteredOutObjects.SetNumBits(NewMaxInternalIndex)
889   Вызывает ConnectionInfo.InProgressDynamicFilteredOutObjects.SetNumBits(NewMaxInternalIndex)
890   Вызывает ConnectionInfo.DynamicFilteredOutObjectsHysteresisAdjusted.SetNumBits(NewMaxInternalIndex)
891   Вызывает ConnectionInfo.HysteresisUpdater.OnMaxInternalNetRefIndexIncreased(NewMaxInternalIndex)
```

<a id="sym-1489543"></a>

## UE::Net::Private::FReplicationFiltering::UpdateObjectsInScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 895 · function

```
void UE::Net::Private::FReplicationFiltering::UpdateObjectsInScope()
```

AST · строки 895–1090

```
897 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateObjectsInScope)
899 Объявляет — const FNetBitArrayView ObjectsInScope = NetRefHandleManager->GetCurrentFrameScopableInternalIndices();
900 Объявляет — const FNetBitArrayView PrevObjectsInScope = NetRefHandleManager->GetPrevFrameScopableInternalIndices();
906 Объявляет — FNetBitArray FakePrevObjectsInScope(ObjectsInScope.GetNumBits());
908 Объявляет — TArray<FNetBitArrayBase::StorageWordType> ModifiedWords;
909 Вызывает ModifiedWords.SetNumUninitialized(WordCountForObjectBitArrays)
911 Объявляет — uint32 ModifiedWordIndex = 0;
912 Объявляет — uint32* ObjectsWithDirtyOwnerFilterStorage = ObjectsWithDirtyOwnerFilter.GetDataChecked(WordCountForObjectBitArrays);
913 Объявляет — uint32* ObjectsWithDirtyOwnerStorage = ObjectsWithDirtyOwner.GetDataChecked(WordCountForObjectBitArrays);
914 Объявляет — const uint32* ObjectsInScopeStorage = ObjectsInScope.GetDataChecked(WordCountForObjectBitArrays);
915 Объявляет — uint32* FakePrevObjectsInScopeStorage = FakePrevObjectsInScope.GetDataChecked(WordCountForObjectBitArrays);
917 Объявляет — uint32* ModifiedWordsStorage = ModifiedWords.GetData();
918 Объявляет — const uint32* PrevObjectsInScopeStorage = PrevObjectsInScope.GetDataChecked(WordCountForObjectBitArrays);
920 Цикл — for (uint32 WordIt = 0, WordEndIt = WordCountForObjectBitArrays; WordIt != WordEndIt; ++WordIt)
922   Объявляет — const uint32 ObjectsInScopeWord = ObjectsInScopeStorage[WordIt];
923   Объявляет — const uint32 PrevObjectsInScopeWord = PrevObjectsInScopeStorage[WordIt];
924   Объявляет — const uint32 ObjectsWithDirtyOwnerFilterWord = ObjectsWithDirtyOwnerFilterStorage[WordIt];
925   Объявляет — const uint32 ObjectsWithDirtyOwnerWord = ObjectsWithDirtyOwnerStorage[WordIt];
926   Объявляет — const uint32 SameFrameRemovedWord = ~(ObjectsInScopeWord | PrevObjectsInScopeWord) & (ObjectsWithDirtyOwnerFilterWord | ObjectsWithDirtyOwnerWord);
929   Записывает в FakePrevObjectsInScopeStorage[WordIt] значение PrevObjectsInScopeWord | SameFrameRemovedWord
932   Объявляет — const bool bWordDiffers = ((ObjectsInScopeWord ^ PrevObjectsInScopeWord) | SameFrameRemovedWord) != 0U;
933   Записывает в ModifiedWordsStorage[ModifiedWordIndex] значение WordIt
934   Обновляет ModifiedWordIndex операцией += с bWordDiffers
939 Если (ModifiedWordIndex == 0)
941   Завершает вызов без значения
946 Объявляет — uint32* ObjectsWithOwnerFilterStorage = ObjectsWithOwnerFilter.GetDataChecked(WordCountForObjectBitArrays);
947 Объявляет — uint32* ObjectsExemptFromHysteresisStorage = HysteresisState.ObjectsExemptFromHysteresis.GetDataChecked(WordCountForObjectBitArrays);
948 Объявляет — const FNetBitArrayView SubObjectInternalIndices = NetRefHandleManager->GetSubObjectInternalIndicesView();
949 Объявляет — uint32 PrevParentIndex = InvalidInternalNetRefIndex;
950 Цикл — for (uint32 WordIt = 0, WordEndIt = ModifiedWordIndex; WordIt != WordEndIt; ++WordIt)
952   Объявляет — const uint32 WordIndex = ModifiedWords[WordIt];
953   Объявляет — const uint32 PrevExistingObjects = FakePrevObjectsInScopeStorage[WordIndex];
954   Объявляет — const uint32 ExistingObjects = ObjectsInScopeStorage[WordIndex];
957   Обновляет ObjectsWithDirtyOwnerFilterStorage[WordIndex] операцией &= с ExistingObjects
958   Обновляет ObjectsWithOwnerFilterStorage[WordIndex] операцией &= с ExistingObjects
959   Обновляет ObjectsWithDirtyOwnerStorage[WordIndex] операцией &= с ExistingObjects
962   Объявляет — const uint32 BitOffset = WordIndex*32U;
963   Объявляет — uint32 DeletedObjects = (PrevExistingObjects & ~ExistingObjects);
964   Цикл — for ( ; DeletedObjects; )
966     Объявляет — const uint32 LeastSignificantBit = GetLeastSignificantBit(DeletedObjects);
967     Обновляет DeletedObjects операцией ^= с LeastSignificantBit
969     Объявляет — const uint32 ObjectIndex = BitOffset + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
972     Вызывает FreePerObjectInfoForObject(ObjectIndex)
975     Объявляет — const uint32 DynamicFilterIndex = ObjectIndexToDynamicFilterIndex[ObjectIndex];
976     Если (DynamicFilterIndex != InvalidDynamicFilterIndex)
978       Вызывает RemoveFromDynamicFilter(ObjectIndex, DynamicFilterIndex)
982   Объявляет — const uint32 AddedObjects = ExistingObjects & ~PrevExistingObjects;
985   Обновляет ObjectsExemptFromHysteresisStorage[WordIndex] операцией |= с AddedObjects
989   Если (uint32 AddedSubObjects = AddedObjects & SubObjectInternalIndices.GetWord(WordIndex))
991     Цикл — for ( ; AddedSubObjects; )
993       Объявляет — const uint32 LeastSignificantBit = GetLeastSignificantBit(AddedSubObjects);
994       Обновляет AddedSubObjects операцией ^= с LeastSignificantBit
996       Объявляет — const uint32 ObjectIndex = BitOffset + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
997       Объявляет — const uint32 ParentIndex = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex).SubObjectRootIndex;
999       Если (ParentIndex == PrevParentIndex || ParentIndex == InvalidInternalNetRefIndex)
1001         Переходит к следующей итерации — continue;
1005       Вызывает ObjectsRequiringDynamicFilterUpdate.SetBit(ParentIndex)
1007       Записывает в PrevParentIndex значение ParentIndex
1010       Объявляет — const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> GroupIndexes = Groups->GetGroupIndexesOfNetObject(ParentIndex);
1011       Перебор — for (const FNetObjectGroupHandle::FGroupIndexType GroupIndex : GroupIndexes)
1013         Если (ExclusionFilterGroups.GetBit(GroupIndex))
1015           Вызывает DirtyExclusionFilterGroups.SetBit(GroupIndex)
1016           Записывает в bHasDirtyExclusionFilterGroup значение 1
1018         Иначе
1018           Если (InclusionFilterGroups.GetBit(GroupIndex))
1020             Вызывает DirtyInclusionFilterGroups.SetBit(GroupIndex)
1021             Записывает в bHasDirtyInclusionFilterGroup значение 1
1027       Если (!PrevObjectsInScope.GetBit(ParentIndex))
1029         Переходит к следующей итерации — continue;
1032       Если (ObjectIndexToOwningConnection[ParentIndex])
1034         Записывает в bHasDirtyOwner значение 1
1035         Вызывает ObjectsWithDirtyOwner.SetBit(ParentIndex)
1038       Если (HasOwnerFilter(ParentIndex))
1040         Записывает в bHasDirtyOwnerFilter значение 1
1042         Вызывает ObjectsWithDirtyOwnerFilter.SetBit(ParentIndex)
1050 Перебор — for (uint32 ConnectionId : ValidConnections)
1052   Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
1055   Объявляет — uint32* FilteredObjectsStorage = ConnectionInfo.ConnectionFilteredObjects.GetDataChecked(WordCountForObjectBitArrays);
1056   Объявляет — uint32* GroupExcludedObjectsStorage = ConnectionInfo.GroupExcludedObjects.GetDataChecked(WordCountForObjectBitArrays);
1057   Объявляет — uint32* GroupIncludedObjectsStorage = ConnectionInfo.GroupIncludedObjects.GetDataChecked(WordCountForObjectBitArrays);
1058   Объявляет — uint32* ObjectsInScopeBeforeDynamicFiltering = ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetDataChecked(WordCountForObjectBitArrays);
1059   Объявляет — uint32* DynamicFilteredOutObjects = HasDynamicFilters() ? ConnectionInfo.DynamicFilteredOutObjects.GetDataChecked(WordCountForObjectBitArrays) : nullptr;
1060   Объявляет — uint32* DynamicFilteredOutObjectsHysteresisAdjusted = HasDynamicFilters() ? ConnectionInfo.DynamicFilteredOutObjectsHysteresisAdjusted.GetDataChecked(WordCountForObjectBitArrays) : nullptr;
1062   Цикл — for (uint32 WordIt = 0, WordEndIt = ModifiedWordIndex; WordIt != WordEndIt; ++WordIt)
1064     Объявляет — const uint32 WordIndex = ModifiedWords[WordIt];
1066     Объявляет — const uint32 PrevExistingObjects = FakePrevObjectsInScopeStorage[WordIndex];
1067     Объявляет — const uint32 ExistingObjects = ObjectsInScopeStorage[WordIndex];
1068     Объявляет — const uint32 NewObjects = ExistingObjects & ~PrevExistingObjects;
1070     Объявляет — const uint32 FilteredObjectsWord = (FilteredObjectsStorage[WordIndex] | NewObjects) & ExistingObjects;
1071     Записывает в FilteredObjectsStorage[WordIndex] значение FilteredObjectsWord
1073     Объявляет — const uint32 GroupExcludedObjectsWord = GroupExcludedObjectsStorage[WordIndex] & ExistingObjects;
1074     Записывает в GroupExcludedObjectsStorage[WordIndex] значение GroupExcludedObjectsWord
1076     Объявляет — const uint32 GroupIncludedObjectsWord = GroupIncludedObjectsStorage[WordIndex] & ExistingObjects;
1077     Записывает в GroupIncludedObjectsStorage[WordIndex] значение GroupIncludedObjectsWord
1080     Записывает в ObjectsInScopeBeforeDynamicFiltering[WordIndex] значение FilteredObjectsWord & ~GroupExcludedObjectsWord
1083     Если (HasDynamicFilters())
1085       Обновляет DynamicFilteredOutObjects[WordIndex] операцией &= с ~NewObjects
1086       Обновляет DynamicFilteredOutObjectsHysteresisAdjusted[WordIndex] операцией &= с ~NewObjects
```

<a id="sym-1489544"></a>

## UE::Net::Private::FReplicationFiltering::GetOwningConnectionIfDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1092 · function

```
uint32 UE::Net::Private::FReplicationFiltering::GetOwningConnectionIfDirty(uint32 ObjectIndex) const
```

AST · строки 1092–1103

```
1095 Если (NetRefHandleManager->GetSubObjectInternalIndices().GetBit(ObjectIndex))
1097   Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
1098   Объявляет — const uint32 ParentIndex = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex).SubObjectRootIndex;
1099   Возвращает ObjectIndexToOwningConnection[ParentIndex]
1102 Возвращает ObjectIndexToOwningConnection[ObjectIndex]
```

<a id="sym-1489545"></a>

## UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1105 · function

```
void UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering()
```

AST · строки 1105–1187

```
1107 Если (!(bHasDirtyOwner || bHasDirtyOwnerFilter))
1109   Завершает вызов без значения
1113 Если (bHasDirtyOwner)
1115   Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateDirtyOwnerValue)
1117   Объявляет — auto UpdateOwners = [this](uint32 ObjectIndex) { const uint32 OwningConnectionId = ObjectIndexToOwningConnection[ObjectIndex]; for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(SubObjectIndex); ObjectIndexToOwningConnection[SubObjectIndex] = static_cast<uint16>(OwningConnectionId); } };
1128   Вызывает ObjectsWithDirtyOwner.ForAllSetBits(UpdateOwners)
1131 Объявляет — const FNetBitArrayView CurrentFrameObjectsInScope = NetRefHandleManager->GetCurrentFrameScopableInternalIndices();
1134 Если (bHasDirtyOwnerFilter)
1136   Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateDirtyOwnerFilter)
1138   Объявляет — auto UpdateConnectionScope = [this, &CurrentFrameObjectsInScope](uint32 ConnectionId) { FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnectionId]; FNetBitArrayView ConnectionScope = MakeNetBitArrayView(ConnectionInfo.ConnectionFilteredObjects); FNetBitArrayView GroupExcludedObjects = MakeNetBitArrayView(ConnectionInfo.GroupExcludedObjects); FNetBitArrayView ObjectsInScopeBeforeDynamicFiltering = MakeNetBitArrayView(ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering); // Update filter info { auto MaskObject = [this, &ConnectionScope, &GroupExcludedObjects, &ObjectsInScopeBeforeDynamicFiltering, ConnectionId, &CurrentFrameObjectsInScope](uint32 ObjectIndex) { bool bObjectIsInScope = true; if (HasOwnerFilter(ObjectIndex)) { const uint32 OwningConnection = ObjectIndexToOwningConnection[ObjectIndex]; const bool bIsOwner = (ConnectionId == OwningConnection); bObjectIsInScope = bIsOwner; } // Update scope for parent object. { const bool bIsGroupEnabled = !GroupExcludedObjects.GetBit(ObjectIndex); ConnectionScope.SetBitValue(ObjectIndex, bObjectIsInScope); ObjectsInScopeBeforeDynamicFiltering.SetBitValue(ObjectIndex, bObjectIsInScope & bIsGroupEnabled); } // Subobjects follow suit. for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { const bool bEnableObject = bObjectIsInScope && CurrentFrameObjectsInScope.GetBit(SubObjectIndex); const bool bIsGroupEnabled = !GroupExcludedObjects.GetBit(SubObjectIndex); ConnectionScope.SetBitValue(SubObjectIndex, bEnableObject); ObjectsInScopeBeforeDynamicFiltering.SetBitValue(SubObjectIndex, bEnableObject & bIsGroupEnabled); } }; ObjectsWithDirtyOwnerFilter.ForAllSetBits(MaskObject); } };
1179   Вызывает ValidConnections.ForAllSetBits(UpdateConnectionScope)
1183 Записывает в bHasDirtyOwnerFilter значение 0
1184 Записывает в bHasDirtyOwner значение 0
1185 Вызывает ObjectsWithDirtyOwnerFilter.ClearAllBits()
1186 Вызывает ObjectsWithDirtyOwner.ClearAllBits()
```

<a id="sym-1489546"></a>

## UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering::__anon035e7e740e02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1118 · function

```
UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering::__anon035e7e740e02(uint32 ObjectIndex)
```

Лямбда AST · строки 1118–1126

```
1117 Захват лямбды — [this]
1119 Объявляет — const uint32 OwningConnectionId = ObjectIndexToOwningConnection[ObjectIndex];
1121 Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1123   Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(SubObjectIndex);
1124   Записывает в ObjectIndexToOwningConnection[SubObjectIndex] значение static_cast<uint16>(OwningConnectionId)
```

<a id="sym-1489547"></a>

## UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering::__anon035e7e740f02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1139 · function

```
UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering::__anon035e7e740f02(uint32 ConnectionId)
```

Лямбда AST · строки 1139–1177

```
1138 Захват лямбды — [this, &CurrentFrameObjectsInScope]
1140 Объявляет — FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnectionId];
1141 Объявляет — FNetBitArrayView ConnectionScope = MakeNetBitArrayView(ConnectionInfo.ConnectionFilteredObjects);
1142 Объявляет — FNetBitArrayView GroupExcludedObjects = MakeNetBitArrayView(ConnectionInfo.GroupExcludedObjects);
1143 Объявляет — FNetBitArrayView ObjectsInScopeBeforeDynamicFiltering = MakeNetBitArrayView(ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering);
1147 Объявляет — auto MaskObject = [this, &ConnectionScope, &GroupExcludedObjects, &ObjectsInScopeBeforeDynamicFiltering, ConnectionId, &CurrentFrameObjectsInScope](uint32 ObjectIndex) { bool bObjectIsInScope = true; if (HasOwnerFilter(ObjectIndex)) { const uint32 OwningConnection = ObjectIndexToOwningConnection[ObjectIndex]; const bool bIsOwner = (ConnectionId == OwningConnection); bObjectIsInScope = bIsOwner; } // Update scope for parent object. { const bool bIsGroupEnabled = !GroupExcludedObjects.GetBit(ObjectIndex); ConnectionScope.SetBitValue(ObjectIndex, bObjectIsInScope); ObjectsInScopeBeforeDynamicFiltering.SetBitValue(ObjectIndex, bObjectIsInScope & bIsGroupEnabled); } // Subobjects follow suit. for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { const bool bEnableObject = bObjectIsInScope && CurrentFrameObjectsInScope.GetBit(SubObjectIndex); const bool bIsGroupEnabled = !GroupExcludedObjects.GetBit(SubObjectIndex); ConnectionScope.SetBitValue(SubObjectIndex, bEnableObject); ObjectsInScopeBeforeDynamicFiltering.SetBitValue(SubObjectIndex, bEnableObject & bIsGroupEnabled); } };
1175 Вызывает ObjectsWithDirtyOwnerFilter.ForAllSetBits(MaskObject)
```

<a id="sym-1489548"></a>

## UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering::__anon035e7e740f02::__anon035e7e741002

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1148 · function

```
UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering::__anon035e7e740f02::__anon035e7e741002(uint32 ObjectIndex)
```

Лямбда AST · строки 1148–1173

```
1147 Захват лямбды — [this, &ConnectionScope, &GroupExcludedObjects, &ObjectsInScopeBeforeDynamicFiltering, ConnectionId, &CurrentFrameObjectsInScope]
1149 Объявляет — bool bObjectIsInScope = true;
1150 Если (HasOwnerFilter(ObjectIndex))
1152   Объявляет — const uint32 OwningConnection = ObjectIndexToOwningConnection[ObjectIndex];
1153   Объявляет — const bool bIsOwner = (ConnectionId == OwningConnection);
1154   Записывает в bObjectIsInScope значение bIsOwner
1159 Объявляет — const bool bIsGroupEnabled = !GroupExcludedObjects.GetBit(ObjectIndex);
1160 Вызывает ConnectionScope.SetBitValue(ObjectIndex, bObjectIsInScope)
1161 Вызывает ObjectsInScopeBeforeDynamicFiltering.SetBitValue(ObjectIndex, bObjectIsInScope & bIsGroupEnabled)
1165 Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1167   Объявляет — const bool bEnableObject = bObjectIsInScope && CurrentFrameObjectsInScope.GetBit(SubObjectIndex);
1168   Объявляет — const bool bIsGroupEnabled = !GroupExcludedObjects.GetBit(SubObjectIndex);
1170   Вызывает ConnectionScope.SetBitValue(SubObjectIndex, bEnableObject)
1171   Вызывает ObjectsInScopeBeforeDynamicFiltering.SetBitValue(SubObjectIndex, bEnableObject & bIsGroupEnabled)
```

<a id="sym-1489549"></a>

## UE::Net::Private::FReplicationFiltering::UpdateGroupExclusionFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1189 · function

```
void UE::Net::Private::FReplicationFiltering::UpdateGroupExclusionFiltering()
```

AST · строки 1189–1239

```
1191 Если (!bHasDirtyExclusionFilterGroup)
1193   Завершает вызов без значения
1197 Объявляет — auto UpdateGroupFilter = [this](uint32 GroupIndex) { IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateGroupExclusionFiltering); const FPerObjectInfo* ConnectionStateInfo = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex); const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(FNetObjectGroupHandle::FGroupIndexType(GroupIndex)); const FNetBitArrayView CurrentFrameScopableObjects = NetRefHandleManager->GetCurrentFrameScopableInternalIndices(); auto UpdateGroupFilterForConnection = [this, ConnectionStateInfo, Group, CurrentFrameScopableObjects](uint32 ConnectionId) { if (this->GetConnectionFilterStatus(*ConnectionStateInfo, ConnectionId) == ENetFilterStatus::Disallow) { FNetBitArray& GroupExcludedObjects = ConnectionInfos[ConnectionId].GroupExcludedObjects; FNetBitArray& ObjectsInScopeBeforeDynamicFiltering = ConnectionInfos[ConnectionId].ObjectsInScopeBeforeDynamicFiltering; for (const FInternalNetRefIndex ObjectIndex : Group->Members) { GroupExcludedObjects.SetBit(ObjectIndex); ObjectsInScopeBeforeDynamicFiltering.ClearBit(ObjectIndex); // Filter subobjects for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { const bool bIsScopable = CurrentFrameScopableObjects.GetBit(SubObjectIndex); GroupExcludedObjects.SetBitValue(SubObjectIndex, bIsScopable); ObjectsInScopeBeforeDynamicFiltering.ClearBit(SubObjectIndex); } } } ensureMsgf(!bCVarRepFilterValidateNoSubObjectInScopeWithFilteredOutRootObject || !HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfos[ConnectionId].GroupExcludedObjects)), TEXT("UpdateGroupExclusionFiltering GroupExcludedObjects")); }; this->ValidConnections.ForAllSetBits(UpdateGroupFilterForConnection); };
1234 Вызывает DirtyExclusionFilterGroups.ForAllSetBits(UpdateGroupFilter)
1237 Записывает в bHasDirtyExclusionFilterGroup значение 0
1238 Вызывает DirtyExclusionFilterGroups.ClearAllBits()
```

<a id="sym-1489550"></a>

## UE::Net::Private::FReplicationFiltering::UpdateGroupExclusionFiltering::__anon035e7e741102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1198 · function

```
UE::Net::Private::FReplicationFiltering::UpdateGroupExclusionFiltering::__anon035e7e741102(uint32 GroupIndex)
```

Лямбда AST · строки 1198–1232

```
1197 Захват лямбды — [this]
1199 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateGroupExclusionFiltering)
1201 Объявляет — const FPerObjectInfo* ConnectionStateInfo = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex);
1202 Объявляет — const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(FNetObjectGroupHandle::FGroupIndexType(GroupIndex));
1204 Объявляет — const FNetBitArrayView CurrentFrameScopableObjects = NetRefHandleManager->GetCurrentFrameScopableInternalIndices();
1206 Объявляет — auto UpdateGroupFilterForConnection = [this, ConnectionStateInfo, Group, CurrentFrameScopableObjects](uint32 ConnectionId) { if (this->GetConnectionFilterStatus(*ConnectionStateInfo, ConnectionId) == ENetFilterStatus::Disallow) { FNetBitArray& GroupExcludedObjects = ConnectionInfos[ConnectionId].GroupExcludedObjects; FNetBitArray& ObjectsInScopeBeforeDynamicFiltering = ConnectionInfos[ConnectionId].ObjectsInScopeBeforeDynamicFiltering; for (const FInternalNetRefIndex ObjectIndex : Group->Members) { GroupExcludedObjects.SetBit(ObjectIndex); ObjectsInScopeBeforeDynamicFiltering.ClearBit(ObjectIndex); // Filter subobjects for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { const bool bIsScopable = CurrentFrameScopableObjects.GetBit(SubObjectIndex); GroupExcludedObjects.SetBitValue(SubObjectIndex, bIsScopable); ObjectsInScopeBeforeDynamicFiltering.ClearBit(SubObjectIndex); } } } ensureMsgf(!bCVarRepFilterValidateNoSubObjectInScopeWithFilteredOutRootObject || !HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfos[ConnectionId].GroupExcludedObjects)), TEXT("UpdateGroupExclusionFiltering GroupExcludedObjects")); };
1231 Вызывает this->ValidConnections.ForAllSetBits(UpdateGroupFilterForConnection)
```

<a id="sym-1489551"></a>

## UE::Net::Private::FReplicationFiltering::UpdateGroupExclusionFiltering::__anon035e7e741102::__anon035e7e741202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1207 · function

```
UE::Net::Private::FReplicationFiltering::UpdateGroupExclusionFiltering::__anon035e7e741102::__anon035e7e741202(uint32 ConnectionId)
```

Лямбда AST · строки 1207–1229

```
1206 Захват лямбды — [this, ConnectionStateInfo, Group, CurrentFrameScopableObjects]
1208 Если (this->GetConnectionFilterStatus(*ConnectionStateInfo, ConnectionId) == ENetFilterStatus::Disallow)
1210   Объявляет — FNetBitArray& GroupExcludedObjects = ConnectionInfos[ConnectionId].GroupExcludedObjects;
1211   Объявляет — FNetBitArray& ObjectsInScopeBeforeDynamicFiltering = ConnectionInfos[ConnectionId].ObjectsInScopeBeforeDynamicFiltering;
1213   Перебор — for (const FInternalNetRefIndex ObjectIndex : Group->Members)
1215     Вызывает GroupExcludedObjects.SetBit(ObjectIndex)
1216     Вызывает ObjectsInScopeBeforeDynamicFiltering.ClearBit(ObjectIndex)
1219     Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1221       Объявляет — const bool bIsScopable = CurrentFrameScopableObjects.GetBit(SubObjectIndex);
1222       Вызывает GroupExcludedObjects.SetBitValue(SubObjectIndex, bIsScopable)
1223       Вызывает ObjectsInScopeBeforeDynamicFiltering.ClearBit(SubObjectIndex)
1228 Вызывает ensureMsgf(!bCVarRepFilterValidateNoSubObjectInScopeWithFilteredOutRootObject || !HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfos[ConnectionId].GroupExcludedObjects)), TEXT("UpdateGroupExclusionFiltering GroupExcludedObjects"))
```

<a id="sym-1489552"></a>

## UE::Net::Private::FReplicationFiltering::UpdateGroupInclusionFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1241 · function

```
void UE::Net::Private::FReplicationFiltering::UpdateGroupInclusionFiltering()
```

AST · строки 1241–1291

```
1243 Если (!bHasDirtyInclusionFilterGroup)
1245   Завершает вызов без значения
1248 Объявляет — auto UpdateGroupFilter = [this](uint32 GroupIndex) { IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateGroupInclusionFiltering); const FPerObjectInfo* ConnectionStateInfo = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex); const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(FNetObjectGroupHandle::FGroupIndexType(GroupIndex)); const FNetBitArrayView CurrentFrameScopableObjects = NetRefHandleManager->GetCurrentFrameScopableInternalIndices(); const FNetBitArrayView SubObjectInternalIndices = NetRefHandleManager->GetSubObjectInternalIndicesView(); auto UpdateGroupFilterForConnection = [this, ConnectionStateInfo, Group, &CurrentFrameScopableObjects, &SubObjectInternalIndices](uint32 ConnectionId) { if (this->GetConnectionFilterStatus(*ConnectionStateInfo, ConnectionId) == ENetFilterStatus::Allow) { FNetBitArray& GroupIncludedObjects = ConnectionInfos[ConnectionId].GroupIncludedObjects; for (const FInternalNetRefIndex ObjectIndex : Group->Members) { // SubObjects follow root object. if (UNLIKELY(SubObjectInternalIndices.GetBit(ObjectIndex))) { continue; } GroupIncludedObjects.SetBit(ObjectIndex); // Filter subobjects for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { GroupIncludedObjects.SetBit(SubObjectIndex); } } } }; this->ValidConnections.ForAllSetBits(UpdateGroupFilterForConnection); };
1286 Вызывает DirtyInclusionFilterGroups.ForAllSetBits(UpdateGroupFilter)
1289 Записывает в bHasDirtyInclusionFilterGroup значение 0
1290 Вызывает DirtyInclusionFilterGroups.ClearAllBits()
```

<a id="sym-1489553"></a>

## UE::Net::Private::FReplicationFiltering::UpdateGroupInclusionFiltering::__anon035e7e741302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1249 · function

```
UE::Net::Private::FReplicationFiltering::UpdateGroupInclusionFiltering::__anon035e7e741302(uint32 GroupIndex)
```

Лямбда AST · строки 1249–1284

```
1248 Захват лямбды — [this]
1250 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateGroupInclusionFiltering)
1252 Объявляет — const FPerObjectInfo* ConnectionStateInfo = GetPerObjectInfo(this->GroupInfos[GroupIndex].ConnectionStateIndex);
1253 Объявляет — const FNetObjectGroup* Group = this->Groups->GetGroupFromIndex(FNetObjectGroupHandle::FGroupIndexType(GroupIndex));
1255 Объявляет — const FNetBitArrayView CurrentFrameScopableObjects = NetRefHandleManager->GetCurrentFrameScopableInternalIndices();
1256 Объявляет — const FNetBitArrayView SubObjectInternalIndices = NetRefHandleManager->GetSubObjectInternalIndicesView();
1258 Объявляет — auto UpdateGroupFilterForConnection = [this, ConnectionStateInfo, Group, &CurrentFrameScopableObjects, &SubObjectInternalIndices](uint32 ConnectionId) { if (this->GetConnectionFilterStatus(*ConnectionStateInfo, ConnectionId) == ENetFilterStatus::Allow) { FNetBitArray& GroupIncludedObjects = ConnectionInfos[ConnectionId].GroupIncludedObjects; for (const FInternalNetRefIndex ObjectIndex : Group->Members) { // SubObjects follow root object. if (UNLIKELY(SubObjectInternalIndices.GetBit(ObjectIndex))) { continue; } GroupIncludedObjects.SetBit(ObjectIndex); // Filter subobjects for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex)) { GroupIncludedObjects.SetBit(SubObjectIndex); } } } };
1283 Вызывает this->ValidConnections.ForAllSetBits(UpdateGroupFilterForConnection)
```

<a id="sym-1489554"></a>

## UE::Net::Private::FReplicationFiltering::UpdateGroupInclusionFiltering::__anon035e7e741302::__anon035e7e741402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1259 · function

```
UE::Net::Private::FReplicationFiltering::UpdateGroupInclusionFiltering::__anon035e7e741302::__anon035e7e741402(uint32 ConnectionId)
```

Лямбда AST · строки 1259–1281

```
1258 Захват лямбды — [this, ConnectionStateInfo, Group, &CurrentFrameScopableObjects, &SubObjectInternalIndices]
1260 Если (this->GetConnectionFilterStatus(*ConnectionStateInfo, ConnectionId) == ENetFilterStatus::Allow)
1262   Объявляет — FNetBitArray& GroupIncludedObjects = ConnectionInfos[ConnectionId].GroupIncludedObjects;
1264   Перебор — for (const FInternalNetRefIndex ObjectIndex : Group->Members)
1267     Если (UNLIKELY(SubObjectInternalIndices.GetBit(ObjectIndex)))
1269       Переходит к следующей итерации — continue;
1272     Вызывает GroupIncludedObjects.SetBit(ObjectIndex)
1275     Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1277       Вызывает GroupIncludedObjects.SetBit(SubObjectIndex)
```

<a id="sym-1489555"></a>

## UE::Net::Private::FReplicationFiltering::PreUpdateDynamicFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1293 · function

```
void UE::Net::Private::FReplicationFiltering::PreUpdateDynamicFiltering()
```

AST · строки 1293–1317

```
1295 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_PreUpdateDynamicFiltering)
1297 Объявляет — const FInternalNetRefIndexManager NetRefIndexManager(*NetRefHandleManager);
1301 Перебор — for (FFilterInfo& Info : DynamicFilterInfos)
1303   Если (!Info.Filter || Info.ObjectCount == 0U)
1305     Переходит к следующей итерации — continue;
1308   Объявляет — FNetObjectPreFilteringParams PreFilteringParams { .ValidConnections = MakeNetBitArrayView(ValidConnections), .FilteringInfos = MakeArrayView(NetObjectFilteringInfos), .NetRefIndexManager = NetRefIndexManager, };
1314   Вызывает Info.Filter->PreFilter(PreFilteringParams)
```

<a id="sym-1489556"></a>

## UE::Net::Private::FReplicationFiltering::FilterOutCreationDependents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1319 · function

```
void UE::Net::Private::FReplicationFiltering::FilterOutCreationDependents(uint32 ParentIndex,FPerConnectionInfo & ConnectionInfo,const FNetBitArrayView ObjectsWithCreationDependents) const
```

AST · строки 1319–1350

```
1321 Объявляет — TArray<FInternalNetRefIndex, TInlineAllocator<64>> ObjectsToProcess;
1322 Вызывает ObjectsToProcess.Add(ParentIndex)
1323 Цикл с условием — while (ObjectsToProcess.Num() > 0)
1325   Объявляет — const FInternalNetRefIndex CurrentIndex = ObjectsToProcess.Pop(EAllowShrinking::No);
1327   Объявляет — TConstArrayView<const FInternalNetRefIndex> Children = NetRefHandleManager->GetCreationDependents(CurrentIndex);
1328   Перебор — for (const FInternalNetRefIndex ChildIndex : Children)
1330     Если (ConnectionInfo.FilteredOutCreationDependents.GetBit(ChildIndex))
1333       Переходит к следующей итерации — continue;
1337     Вызывает ConnectionInfo.FilteredOutCreationDependents.SetBit(ChildIndex)
1338     Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ChildIndex))
1340       Вызывает ConnectionInfo.FilteredOutCreationDependents.SetBit(SubObjectIndex)
1343     Если (ObjectsWithCreationDependents.GetBit(ChildIndex))
1346       Вызывает ObjectsToProcess.Push(ChildIndex)
```

<a id="sym-1489557"></a>

## UE::Net::Private::FReplicationFiltering::FilterInCreationDependents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1352 · function

```
void UE::Net::Private::FReplicationFiltering::FilterInCreationDependents(uint32 ParentIndex,FPerConnectionInfo & ConnectionInfo,const FNetBitArrayView ObjectsWithCreationDependents) const
```

AST · строки 1352–1407

```
1354 Объявляет — TArray<FInternalNetRefIndex, TInlineAllocator<64>> ObjectsToProcess;
1355 Вызывает ObjectsToProcess.Add(ParentIndex)
1356 Цикл с условием — while (ObjectsToProcess.Num() > 0)
1358   Объявляет — const FInternalNetRefIndex CurrentParent = ObjectsToProcess.Pop(EAllowShrinking::No);
1360   Объявляет — TConstArrayView<const FInternalNetRefIndex> Children = NetRefHandleManager->GetCreationDependents(CurrentParent);
1361   Перебор — for (const FInternalNetRefIndex ChildIndex : Children)
1363     Если (!ConnectionInfo.FilteredOutCreationDependents.GetBit(ChildIndex))
1365       Переходит к следующей итерации — continue;
1368     Объявляет — bool bFilteredOutByParent = false;
1369     Объявляет — TConstArrayView<const FInternalNetRefIndex> Dependencies = NetRefHandleManager->GetCreationDependencies(ChildIndex);
1370     Перебор — for (const FInternalNetRefIndex DependencyIndex : Dependencies)
1372       Если (ConnectionInfo.FilteredOutCreationDependents.GetBit(DependencyIndex) || !ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetBit(DependencyIndex) || ConnectionInfo.DynamicFilteredOutObjectsHysteresisAdjusted.GetBit(DependencyIndex))
1385         Записывает в bFilteredOutByParent значение true
1386         Выходит из ближайшего цикла или switch — break;
1390     Если (!bFilteredOutByParent)
1393       Вызывает ConnectionInfo.FilteredOutCreationDependents.ClearBit(ChildIndex)
1394       Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ChildIndex))
1396         Вызывает ConnectionInfo.FilteredOutCreationDependents.ClearBit(SubObjectIndex)
1399       Если (ObjectsWithCreationDependents.GetBit(ChildIndex))
1402         Вызывает ObjectsToProcess.Add(ChildIndex)
```

<a id="sym-1489558"></a>

## UE::Net::Private::FReplicationFiltering::RefreshCreationDependencyFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1409 · function

```
void UE::Net::Private::FReplicationFiltering::RefreshCreationDependencyFilterStatus(uint32 ObjectIndex,FPerConnectionInfo & ConnectionInfo,const FNetBitArrayView ObjectsWithCreationDependents) const
```

AST · строки 1409–1463

```
1411 Если (NetRefHandleManager->IsSubObject(ObjectIndex))
1415   Объявляет — const uint32 RootIndex = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex).SubObjectRootIndex;
1416   Объявляет — const bool bIsRootFiltered = ConnectionInfo.FilteredOutCreationDependents.GetBit(RootIndex);
1417   Вызывает ConnectionInfo.FilteredOutCreationDependents.SetBitValue(ObjectIndex, bIsRootFiltered)
1418   Завершает вызов без значения
1421 Объявляет — bool bHasFilteredParent = false;
1422 Объявляет — TConstArrayView<const FInternalNetRefIndex> Parents = NetRefHandleManager->GetCreationDependencies(ObjectIndex);
1423 Перебор — for (const FInternalNetRefIndex ParentIndex : Parents)
1425   Если (ConnectionInfo.FilteredOutCreationDependents.GetBit(ParentIndex) || !ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetBit(ParentIndex) || ConnectionInfo.DynamicFilteredOutObjectsHysteresisAdjusted.GetBit(ParentIndex))
1427     Записывает в bHasFilteredParent значение true
1428     Выходит из ближайшего цикла или switch — break;
1432 Объявляет — const bool bWasFilteredCreationDependent = ConnectionInfo.FilteredOutCreationDependents.GetBit(ObjectIndex);
1433 Если (bHasFilteredParent)
1436   Вызывает ConnectionInfo.FilteredOutCreationDependents.SetBit(ObjectIndex)
1437   Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1439     Вызывает ConnectionInfo.FilteredOutCreationDependents.SetBit(SubObjectIndex)
1443   Если (ObjectsWithCreationDependents.GetBit(ObjectIndex) && !bWasFilteredCreationDependent)
1445     Вызывает FilterOutCreationDependents(ObjectIndex, ConnectionInfo, ObjectsWithCreationDependents)
1448 Иначе
1451   Вызывает ConnectionInfo.FilteredOutCreationDependents.ClearBit(ObjectIndex)
1452   Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1454     Вызывает ConnectionInfo.FilteredOutCreationDependents.ClearBit(SubObjectIndex)
1458   Если (ObjectsWithCreationDependents.GetBit(ObjectIndex) && bWasFilteredCreationDependent && ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetBit(ObjectIndex) && !ConnectionInfo.DynamicFilteredOutObjectsHysteresisAdjusted.GetBit(ObjectIndex))
1460     Вызывает FilterInCreationDependents(ObjectIndex, ConnectionInfo, ObjectsWithCreationDependents)
```

<a id="sym-1489559"></a>

## UE::Net::Private::FReplicationFiltering::UpdateCreationDependentParent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1465 · function

```
void UE::Net::Private::FReplicationFiltering::UpdateCreationDependentParent(uint32 ChildIndex,const FNetBitArrayView ObjectsWithCreationDependencies,FNetBitArrayView OutConnectionObjectsInScope,FNetBitArrayView ProcessedObjects,bool bRecursive) const
```

AST · строки 1465–1509

```
1467 Объявляет — const bool bStartedRelevant = OutConnectionObjectsInScope.IsBitSet(ChildIndex);
1468 Если (!bStartedRelevant)
1471   Завершает вызов без значения
1474 Объявляет — const bool bAlreadyProcessed = ProcessedObjects.IsBitSet(ChildIndex);
1475 Если (bAlreadyProcessed)
1477   Завершает вызов без значения
1480 Объявляет — TConstArrayView<const FInternalNetRefIndex> Parents = NetRefHandleManager->GetCreationDependencies(ChildIndex);
1482 Перебор — for (FInternalNetRefIndex ParentIndex : Parents)
1484   Объявляет — const bool bHasCreationDependency = ObjectsWithCreationDependencies.IsBitSet(ParentIndex);
1487   Если (bHasCreationDependency && OutConnectionObjectsInScope.IsBitSet(ParentIndex))
1489     Объявляет — constexpr bool bIsRecursiveCall = true;
1490     Вызывает UpdateCreationDependentParent(ParentIndex, ObjectsWithCreationDependencies, OutConnectionObjectsInScope, ProcessedObjects, bIsRecursiveCall)
1493   Объявляет — const bool bIsParentRelevant = OutConnectionObjectsInScope.IsBitSet(ParentIndex);
1494   Вызывает OutConnectionObjectsInScope.AndBitValue(ChildIndex, bIsParentRelevant)
1498 Объявляет — const bool bIsStillRelevant = OutConnectionObjectsInScope.IsBitSet(ChildIndex);
1499 Если (!bRecursive && !bIsStillRelevant)
1501   Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ChildIndex))
1503     Вызывает OutConnectionObjectsInScope.ClearBit(SubObjectIndex)
1508 Вызывает ProcessedObjects.SetBit(ChildIndex)
```

<a id="sym-1489560"></a>

## UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1519 · function

```
void UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering()
```

AST · строки 1519–2019

```
1521 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateDynamicFiltering)
1523 Объявляет — constexpr uint32 TotalObjectCountOnStack = 1024;
1524 Объявляет — constexpr uint32 FilteredOutDependentObjectCountOnStack = 192;
1525 Объявляет — constexpr uint32 FilteredInObjectCountOnStack = 192;
1526 Объявляет — constexpr uint32 FilteredOutObjectCountOnStack = TotalObjectCountOnStack - FilteredInObjectCountOnStack - FilteredOutDependentObjectCountOnStack;
1528 Объявляет — TArray<uint32, TInlineAllocator<FilteredOutObjectCountOnStack>> FilteredOutObjects;
1529 Объявляет — TArray<uint32, TInlineAllocator<FilteredInObjectCountOnStack>> FilteredInObjects;
1530 Объявляет — TArray<uint32, TInlineAllocator<FilteredOutDependentObjectCountOnStack>> FilteredOutDependentObjects;
1531 Объявляет — TArray<uint32> FilteredOutByHysteresisObjects;
1532 Вызывает FilteredOutByHysteresisObjects.Reserve(256)
1534 Объявляет — const FInternalNetRefIndexManager NetRefIndexManager(*NetRefHandleManager);
1537 Объявляет — TSet<FInternalNetRefIndex> VisitedDependentObjects;
1538 Вызывает VisitedDependentObjects.Reserve(32)
1540 Объявляет — uint32* AllowedObjectsData = static_cast<uint32*>(FMemory_Alloca(WordCountForObjectBitArrays * sizeof(uint32)));
1541 Объявляет — FNetBitArrayView AllowedObjects(AllowedObjectsData, MaxInternalNetRefIndex, FNetBitArrayView::NoResetNoValidate);
1545 Объявляет — const uint32* SubObjectsData = NetRefHandleManager->GetSubObjectInternalIndices().GetDataChecked(WordCountForObjectBitArrays);
1546 Объявляет — const uint32* ObjectsRequiringDynamicFilterUpdateData = ObjectsRequiringDynamicFilterUpdate.GetDataChecked(WordCountForObjectBitArrays);
1549 Объявляет — const FNetBitArrayView DependentObjectsView = NetRefHandleManager->GetDependentObjectInternalIndices();
1550 Объявляет — const uint32* DependentObjectsData = DependentObjectsView.GetDataChecked(WordCountForObjectBitArrays);
1553 Объявляет — const FNetBitArrayView ObjectsWithDirtyCreationDependencies = NetRefHandleManager->GetObjectsWithDirtyCreationDependencies();
1556 Объявляет — const FNetBitArrayView ObjectsWithCreationDependents = NetRefHandleManager->GetObjectsWithCreationDependents();
1557 Объявляет — const uint32* ObjectsWithCreationDependentsData = ObjectsWithCreationDependents.GetDataChecked(WordCountForObjectBitArrays);
1560 Объявляет — const FNetBitArrayView ObjectsWithCreationDependencies = NetRefHandleManager->GetObjectsWithCreationDependencies();
1561 Объявляет — const uint32* ObjectsWithCreationDependenciesData = ObjectsWithCreationDependencies.GetDataChecked(WordCountForObjectBitArrays);
1563 Объявляет — uint32* ConnectionIds = static_cast<uint32*>(FMemory_Alloca(ValidConnections.GetNumBits() * sizeof(uint32)));
1564 Объявляет — uint32 ConnectionCount = 0;
1565 Вызывает ValidConnections.ForAllSetBits([ConnectionIds, &ConnectionCount](uint32 Bit) { ConnectionIds[ConnectionCount++] = Bit; })
1567 Перебор — for (const uint32 ConnId : MakeArrayView(ConnectionIds, ConnectionCount))
1569   Объявляет — FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnId];
1571   Объявляет — const bool bTrackScopeDeltas = ReplicationSystem->GetDelegates().ConnectionObjectScopeChangedDelegate.IsBound();
1572   Если (bTrackScopeDeltas)
1574     Вызывает FMemory::Memcpy( ScopeDeltaPrevObjects.GetDataChecked(WordCountForObjectBitArrays), ConnectionInfo.ObjectsInScope.GetDataChecked(WordCountForObjectBitArrays), WordCountForObjectBitArrays * sizeof(uint32))
1580   Вызывает ConnectionInfo.InProgressDynamicFilteredOutObjects.ClearAllBits()
1581   Объявляет — uint32* InProgressDynamicFilteredOutObjectsData = HasDynamicFilters() ? ConnectionInfo.InProgressDynamicFilteredOutObjects.GetDataChecked(WordCountForObjectBitArrays) : nullptr;
1593   Перебор — for (FFilterInfo& Info : DynamicFilterInfos)
1595     Если (!Info.Filter || Info.ObjectCount == 0U)
1597       Переходит к следующей итерации — continue;
1600     Объявляет — FNetObjectFilteringParams FilteringParams { .OutAllowedObjects = AllowedObjects, .FilteringInfos = MakeArrayView(NetObjectFilteringInfos), .StateBuffers = nullptr, .ConnectionId = ConnId, .View = Connections->GetReplicationView(ConnId), .GroupFilteredOutObjects = ReplicationSystem->GetReplicationSystemInternal()->GetFiltering().GetGroupFilteredOutObjects(ConnId), .NetRefIndexManager = NetRefIndexManager, };
1612     Вызывает Info.Filter->Filter(FilteringParams)
1614     Объявляет — const FNetBitArrayView FilteredObjectsView = Info.Filter->GetFilteredObjects();
1615     Объявляет — const uint32* FilteredObjectsData = FilteredObjectsView.GetData();
1616     Цикл — for (SIZE_T WordIt = 0, WordEndIt = WordCountForObjectBitArrays; WordIt != WordEndIt; ++WordIt)
1618       Объявляет — const uint32 FilteredObjects = FilteredObjectsData[WordIt];
1619       Объявляет — const uint32 FilterAllowedObjects = AllowedObjectsData[WordIt];
1621       Записывает в InProgressDynamicFilteredOutObjectsData[WordIt] значение (InProgressDynamicFilteredOutObjectsData[WordIt] & ~FilteredObjects) | (~FilterAllowedObjects & FilteredObjects)
1631   Объявляет — FNetBitArrayView DynamicFilteredOutObjects = MakeNetBitArrayView(ConnectionInfo.DynamicFilteredOutObjects);
1632   Объявляет — FNetBitArrayView DynamicFilteredOutObjectsHysteresisAdjusted = MakeNetBitArrayView(ConnectionInfo.DynamicFilteredOutObjectsHysteresisAdjusted);
1634   Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_OnFilterStatusChanged)
1635   Вызывает FilteredOutObjects.Reset()
1636   Вызывает FilteredOutDependentObjects.Reset()
1637   Вызывает FilteredInObjects.Reset()
1639   Объявляет — const uint32* DynamicFilterEnabledObjectsData = DynamicFilterEnabledObjects.GetData();
1640   Объявляет — uint32* DynamicFilteredOutObjectsData = ConnectionInfo.DynamicFilteredOutObjects.GetData();
1641   Объявляет — const uint32* GroupIncludedObjectsData = ConnectionInfo.GroupIncludedObjects.GetData();
1642   Цикл — for (uint32 WordIt = 0, WordEndIt = WordCountForObjectBitArrays; WordIt != WordEndIt; ++WordIt)
1644     Объявляет — const uint32 SubObjects = SubObjectsData[WordIt];
1646     Объявляет — const uint32 DependentObjects = (DependentObjectsData[WordIt] & ~ObjectsWithCreationDependenciesData[WordIt]);
1647     Объявляет — const uint32 ObjectsRequiringUpdate = ObjectsRequiringDynamicFilterUpdateData[WordIt];
1648     Объявляет — const uint32 PrevFilteredOutObjects = DynamicFilteredOutObjectsData[WordIt];
1650     Объявляет — const uint32 CurrentFilteredOutObjects = InProgressDynamicFilteredOutObjectsData[WordIt] & ~GroupIncludedObjectsData[WordIt];
1651     Объявляет — const uint32 FilterEnabledObjects = DynamicFilterEnabledObjectsData[WordIt];
1653     Объявляет — const uint32 ModifiedScopeObjects = (PrevFilteredOutObjects ^ CurrentFilteredOutObjects);
1657     Объявляет — const uint32 ObjectsToProcess = ((ModifiedScopeObjects | DependentObjects) & FilterEnabledObjects) | ObjectsRequiringUpdate;
1659     Если (!ObjectsToProcess)
1661       Переходит к следующей итерации — continue;
1665     Записывает в DynamicFilteredOutObjectsData[WordIt] значение CurrentFilteredOutObjects
1667     Объявляет — const uint32 BitOffset = WordIt * 32U;
1671     Цикл — for (uint32 DisabledObjects = CurrentFilteredOutObjects & ObjectsToProcess; DisabledObjects; )
1674       Объявляет — const uint32 LeastSignificantBit = GetLeastSignificantBit(DisabledObjects);
1675       Обновляет DisabledObjects операцией ^= с LeastSignificantBit
1678       Объявляет — const uint32 ObjectIndex = BitOffset + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
1680       Если (DependentObjects & LeastSignificantBit)
1683         Вызывает FilteredOutDependentObjects.Add(ObjectIndex)
1685       Иначе
1688         Вызывает FilteredOutObjects.Add(ObjectIndex)
1692     Цикл — for (uint32 EnabledObjects = ~CurrentFilteredOutObjects & ObjectsToProcess; EnabledObjects; )
1694       Объявляет — const uint32 LeastSignificantBit = GetLeastSignificantBit(EnabledObjects);
1695       Обновляет EnabledObjects операцией ^= с LeastSignificantBit
1697       Объявляет — const uint32 ObjectIndex = BitOffset + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
1698       Вызывает FilteredInObjects.Add(ObjectIndex)
1704   Объявляет — const uint32 ConnIdMod = ConnId % HysteresisState.ConnectionIdStride;
1705   Если (HysteresisState.Mode == EHysteresisProcessingMode::Enabled)
1707     Вызывает IRIS_CSV_PROFILER_SCOPE(Iris, FReplicationFiltering_OnFilterStatusChanged_Hysteresis)
1711     Объявляет — const uint32 AdjustHysteresisForUpdateThrottling = HysteresisState.ConnectionIdStride - ((ConnIdMod + HysteresisState.ConnectionIdStride - HysteresisState.ConnectionStartId) % HysteresisState.ConnectionIdStride);
1714     Вызывает ConnectionInfo.HysteresisUpdater.RemoveHysteresis(MakeArrayView(FilteredInObjects))
1717     Перебор — for (const uint32 ObjectIndex : FilteredInObjects)
1719       Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.ClearBit(ObjectIndex)
1720       Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1722         Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.ClearBit(SubObjectIndex)
1726     Если (const bool bConnIsExemptFromHysteresis = NewConnections.GetBit(ConnId))
1729       Перебор — for (const uint32 ObjectIndex : FilteredOutObjects)
1731         Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(ObjectIndex)
1732         Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1734           Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(SubObjectIndex)
1738     Иначе
1741       Перебор — for (const uint32 ObjectIndex : FilteredOutObjects)
1743         Объявляет — const uint32 HysteresisFrameCount = ObjectScopeHysteresisFrameCounts[ObjectIndex];
1744         Объявляет — const bool bAlreadyFilteredOut = DynamicFilteredOutObjectsHysteresisAdjusted.GetBit(ObjectIndex);
1746         Если (!bAlreadyFilteredOut && HysteresisFrameCount && DynamicFilterEnabledObjects.GetBit(ObjectIndex) && !HysteresisState.ObjectsExemptFromHysteresis.GetBit(ObjectIndex))
1749           Объявляет — const uint16 TotalHysteresisFrameCount = static_cast<uint16>(HysteresisFrameCount - 1 + AdjustHysteresisForUpdateThrottling);
1750           Вызывает ConnectionInfo.HysteresisUpdater.SetHysteresisFrameCount(ObjectIndex, TotalHysteresisFrameCount)
1752         Иначе
1755           Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(ObjectIndex)
1756           Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1758             Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(SubObjectIndex)
1765     Если (ConnIdMod == HysteresisState.ConnectionStartId)
1767       Вызывает FilteredOutByHysteresisObjects.Reset()
1768       Вызывает ConnectionInfo.HysteresisUpdater.Update(static_cast<uint8>(HysteresisState.ConnectionIdStride), FilteredOutByHysteresisObjects)
1771       Перебор — for (const uint32 ObjectIndex : FilteredOutByHysteresisObjects)
1773         Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(ObjectIndex)
1774         Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1776           Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(SubObjectIndex)
1782   Иначе
1784     Вызывает IRIS_CSV_PROFILER_SCOPE(Iris, FReplicationFiltering_OnFilterStatusChanged_NonHysteresis)
1787     Перебор — for (const uint32 ObjectIndex : FilteredInObjects)
1789       Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.ClearBit(ObjectIndex)
1790       Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1792         Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.ClearBit(SubObjectIndex)
1797     Перебор — for (const uint32 ObjectIndex : FilteredOutObjects)
1799       Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(ObjectIndex)
1800       Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
1802         Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(SubObjectIndex)
1807   Вызывает ensure(!bCVarRepFilterValidateNoSubObjectInScopeWithFilteredOutRootObject || !HasSubObjectInScopeWithFilteredOutRootObject(DynamicFilteredOutObjectsHysteresisAdjusted))
1810   Если (bCVarRepFilterUpdateCreationDependenciesOnRelevancyChange)
1812     Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateCreationDependencies)
1814     Вызывает ObjectsWithDirtyCreationDependencies.ForAllSetBits([this, &ConnectionInfo, &ObjectsWithCreationDependents](uint32 ObjectIndex) { this->RefreshCreationDependencyFilterStatus(ObjectIndex, ConnectionInfo, ObjectsWithCreationDependents); })
1820     Объявляет — const uint32* PrevObjectsInScopeData = ConnectionInfo.ObjectsInScope.GetDataChecked(WordCountForObjectBitArrays);
1821     Объявляет — const uint32* ObjectsInScopeBeforeDynamicFilteringData = ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetDataChecked(WordCountForObjectBitArrays);
1822     Объявляет — const uint32* DynamicFilteredOutObjectsHysteresisAdjustedData = DynamicFilteredOutObjectsHysteresisAdjusted.GetDataChecked(WordCountForObjectBitArrays);
1823     Объявляет — const uint32* FilteredOutCreationDependentsData = ConnectionInfo.FilteredOutCreationDependents.GetDataChecked(WordCountForObjectBitArrays);
1824     Цикл — for (uint32 WordIt = 0, WordEndIt = WordCountForObjectBitArrays; WordIt != WordEndIt; ++WordIt)
1826       Объявляет — const uint32 BitOffset = WordIt * 32U;
1828       Объявляет — const uint32 PrevInScope = PrevObjectsInScopeData[WordIt];
1829       Объявляет — const uint32 InScope = ObjectsInScopeBeforeDynamicFilteringData[WordIt] & ~DynamicFilteredOutObjectsHysteresisAdjustedData[WordIt];
1830       Объявляет — const uint32 WithCreationDependents = ObjectsWithCreationDependentsData[WordIt];
1831       Объявляет — const uint32 FilteredOutCreationDependents = FilteredOutCreationDependentsData[WordIt];
1833       Объявляет — uint32 NewlyFilteredOut = PrevInScope & ~InScope & WithCreationDependents & ~FilteredOutCreationDependents;
1834       Цикл с условием — while (NewlyFilteredOut)
1836         Объявляет — const uint32 LeastSignificantBit = GetLeastSignificantBit(NewlyFilteredOut);
1837         Обновляет NewlyFilteredOut операцией ^= с LeastSignificantBit
1839         Объявляет — const uint32 ObjectIndex = BitOffset + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
1840         Вызывает FilterOutCreationDependents(ObjectIndex, ConnectionInfo, ObjectsWithCreationDependents)
1843       Объявляет — uint32 NewlyFilteredIn = ~PrevInScope & InScope & WithCreationDependents & ~FilteredOutCreationDependents;
1844       Цикл с условием — while (NewlyFilteredIn)
1846         Объявляет — const uint32 LeastSignificantBit = GetLeastSignificantBit(NewlyFilteredIn);
1847         Обновляет NewlyFilteredIn операцией ^= с LeastSignificantBit
1849         Объявляет — const uint32 ObjectIndex = BitOffset + FPlatformMath::CountTrailingZeros(LeastSignificantBit);
1850         Вызывает FilterInCreationDependents(ObjectIndex, ConnectionInfo, ObjectsWithCreationDependents)
1857   Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateConnectionScope)
1859   Объявляет — uint32* ObjectsInScopeData = ConnectionInfo.ObjectsInScope.GetDataChecked(WordCountForObjectBitArrays);
1860   Объявляет — const uint32* ObjectsInScopeBeforeDynamicFilteringData = ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetDataChecked(WordCountForObjectBitArrays);
1861   Объявляет — const uint32* DynamicFilteredOutObjectsHysteresisAdjustedData = DynamicFilteredOutObjectsHysteresisAdjusted.GetDataChecked(WordCountForObjectBitArrays);
1862   Объявляет — const uint32* FilteredOutCreationDependentsData = ConnectionInfo.FilteredOutCreationDependents.GetDataChecked(WordCountForObjectBitArrays);
1863   Цикл — for (SIZE_T WordIt = 0, WordEndIt = WordCountForObjectBitArrays; WordIt != WordEndIt; ++WordIt)
1865     Объявляет — const uint32 ObjectsInScopeBeforeWord = ObjectsInScopeBeforeDynamicFilteringData[WordIt];
1866     Объявляет — const uint32 DynamicFilteredOutWord = DynamicFilteredOutObjectsHysteresisAdjustedData[WordIt];
1867     Объявляет — const uint32 FilteredOutCreationDependentsWord = FilteredOutCreationDependentsData[WordIt];
1868     Записывает в ObjectsInScopeData[WordIt] значение ObjectsInScopeBeforeWord & ~DynamicFilteredOutWord & ~FilteredOutCreationDependentsWord
1872   Перебор — for (const uint32 DependentObjectIndex : FilteredOutDependentObjects)
1874     Вызывает ConnectionInfo.ObjectsInScope.ClearBit(DependentObjectIndex)
1880   Если (!bCVarRepFilterUpdateCreationDependenciesOnRelevancyChange)
1882     Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateCreationDependencies)
1883     Если (ObjectsWithCreationDependencies.IsAnyBitSet())
1885       Объявляет — FNetBitArrayView ConnectionObjectsInScope = MakeNetBitArrayView(ConnectionInfo.ObjectsInScope);
1886       Объявляет — FNetBitArray ProcessedObjects(ConnectionInfo.ObjectsInScope.GetNumBits());
1887       Объявляет — FNetBitArrayView ProcessedObjectsView = MakeNetBitArrayView(ProcessedObjects);
1889       Вызывает FNetBitArrayView::ForAllSetBits(ObjectsWithCreationDependencies, ConnectionObjectsInScope, FNetBitArrayView::AndOp, [&](uint32 ChildIndex) { constexpr bool bIsNotRecursive = false; this->UpdateCreationDependentParent(ChildIndex, ObjectsWithCreationDependencies, ConnectionObjectsInScope, ProcessedObjectsView, bIsNotRecursive); })
1899   Если (HysteresisState.Mode == EHysteresisProcessingMode::Enabled)
1901     Вызывает IRIS_CSV_PROFILER_SCOPE(Iris, FReplicationFiltering_DependentObjects_Hysteresis)
1903     Объявляет — const bool bConnIsExemptFromHysteresis = NewConnections.GetBit(ConnId);
1907     Объявляет — const uint32 AdjustHysteresisForUpdateThrottling = (HysteresisState.ConnectionStartId + HysteresisState.ConnectionIdStride - ConnIdMod) % HysteresisState.ConnectionIdStride;
1908     Перебор — for (const uint32 DependentObjectIndex : FilteredOutDependentObjects)
1910       Вызывает VisitedDependentObjects.Reset()
1911       Объявляет — const bool bAllowReplication = GetDependentObjectFilterStatus(ConnId, DependentObjectIndex, VisitedDependentObjects) == ENetFilterStatus::Allow;
1912       Если (bAllowReplication)
1914         Вызывает ConnectionInfo.HysteresisUpdater.RemoveHysteresis(DependentObjectIndex)
1916         Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.ClearBit(DependentObjectIndex)
1918         Вызывает ConnectionInfo.ObjectsInScope.SetBit(DependentObjectIndex)
1919         Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(DependentObjectIndex))
1921           Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.ClearBit(SubObjectIndex)
1922           Объявляет — const bool bIsInScope = ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetBit(SubObjectIndex);
1923           Вызывает ConnectionInfo.ObjectsInScope.SetBitValue(SubObjectIndex, bIsInScope)
1926       Иначе
1929         Объявляет — bool bIsFilteredOut = bConnIsExemptFromHysteresis || DynamicFilteredOutObjectsHysteresisAdjusted.GetBit(DependentObjectIndex) || !ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetBit(DependentObjectIndex);
1930         Если (!bIsFilteredOut)
1933           Если (!ConnectionInfo.HysteresisUpdater.IsObjectUpdated(DependentObjectIndex))
1935             Объявляет — const uint32 HysteresisFrameCount = ObjectScopeHysteresisFrameCounts[DependentObjectIndex];
1936             Объявляет — const bool bIsExemptFromHysteresis = HysteresisState.ObjectsExemptFromHysteresis.GetBit(DependentObjectIndex);
1937             Если (HysteresisFrameCount && !bIsExemptFromHysteresis)
1939               Объявляет — const uint16 TotalHysteresisFrameCount = static_cast<uint16>(HysteresisFrameCount - 1 + AdjustHysteresisForUpdateThrottling);
1940               Вызывает ConnectionInfo.HysteresisUpdater.SetHysteresisFrameCount(DependentObjectIndex, TotalHysteresisFrameCount)
1942             Иначе
1945               Записывает в bIsFilteredOut значение true
1951           Вызывает ConnectionInfo.ObjectsInScope.SetBitValue(DependentObjectIndex, !bIsFilteredOut)
1952           Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBitValue(DependentObjectIndex, bIsFilteredOut)
1953           Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(DependentObjectIndex))
1955             Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBitValue(SubObjectIndex, bIsFilteredOut)
1956             Объявляет — const bool bIsInScope = ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetBit(SubObjectIndex);
1957             Вызывает ConnectionInfo.ObjectsInScope.SetBitValue(SubObjectIndex, !bIsFilteredOut && bIsInScope)
1960         Иначе
1963           Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(DependentObjectIndex)
1964           Вызывает ConnectionInfo.ObjectsInScope.ClearBit(DependentObjectIndex)
1965           Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(DependentObjectIndex))
1967             Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.SetBit(SubObjectIndex)
1968             Вызывает ConnectionInfo.ObjectsInScope.ClearBit(SubObjectIndex)
1974   Иначе
1976     Вызывает IRIS_CSV_PROFILER_SCOPE(Iris, FReplicationFiltering_DependentObjects_Standard)
1978     Перебор — for (const uint32 DependentObjectIndex : FilteredOutDependentObjects)
1980       Вызывает VisitedDependentObjects.Reset()
1981       Объявляет — const bool bAllowReplication = GetDependentObjectFilterStatus(ConnId, DependentObjectIndex, VisitedDependentObjects) == ENetFilterStatus::Allow;
1982       Вызывает ConnectionInfo.ObjectsInScope.SetBitValue(DependentObjectIndex, bAllowReplication)
1983       Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(DependentObjectIndex))
1985         Объявляет — const bool bIsInScope = ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetBit(SubObjectIndex);
1986         Вызывает ConnectionInfo.ObjectsInScope.SetBitValue(SubObjectIndex, bIsInScope && bAllowReplication)
1991   Если (bTrackScopeDeltas)
1993     Объявляет — const uint32* PrevData = ScopeDeltaPrevObjects.GetDataChecked(WordCountForObjectBitArrays);
1994     Объявляет — const uint32* CurrData = ConnectionInfo.ObjectsInScope.GetDataChecked(WordCountForObjectBitArrays);
1995     Объявляет — uint32* InData = ScopeDeltaNewlyInObjects.GetDataChecked(WordCountForObjectBitArrays);
1996     Объявляет — uint32* OutData = ScopeDeltaNewlyOutObjects.GetDataChecked(WordCountForObjectBitArrays);
1997     Объявляет — uint32 AnyDiff = 0;
1998     Цикл — for (uint32 WordIt = 0; WordIt < WordCountForObjectBitArrays; ++WordIt)
2000       Объявляет — const uint32 Diff = PrevData[WordIt] ^ CurrData[WordIt];
2001       Записывает в InData[WordIt] значение Diff & CurrData[WordIt]
2002       Записывает в OutData[WordIt] значение Diff & PrevData[WordIt]
2003       Обновляет AnyDiff операцией |= с Diff
2006     Если (AnyDiff != 0)
2008       Вызывает ReplicationSystem->GetDelegates().ConnectionObjectScopeChangedDelegate.Broadcast( FConnectionHandle(ConnId), MakeNetBitArrayView(ScopeDeltaNewlyInObjects), MakeNetBitArrayView(ScopeDeltaNewlyOutObjects), [this](FInternalNetRefIndex Index) -> UObject* { return NetRefHandleManager->GetReplicatedObjectInstance(Index); })
```

<a id="sym-1489561"></a>

## UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering::__anon035e7e741502

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1565 · function

```
UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering::__anon035e7e741502(uint32 Bit)
```

Лямбда AST · строки 1565–1565

```
1565 Захват лямбды — [ConnectionIds, &ConnectionCount]
1565 Записывает в ConnectionIds[ConnectionCount++] значение Bit
```

<a id="sym-1489562"></a>

## UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering::__anon035e7e741602

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1815 · function

```
UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering::__anon035e7e741602(uint32 ObjectIndex)
```

Лямбда AST · строки 1815–1817

```
1814 Захват лямбды — [this, &ConnectionInfo, &ObjectsWithCreationDependents]
1816 Вызывает this->RefreshCreationDependencyFilterStatus(ObjectIndex, ConnectionInfo, ObjectsWithCreationDependents)
```

<a id="sym-1489563"></a>

## UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering::__anon035e7e741702

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 1890 · function

```
UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering::__anon035e7e741702(uint32 ChildIndex)
```

Лямбда AST · строки 1890–1893

```
1889 Захват лямбды — [&]
1891 Объявляет — constexpr bool bIsNotRecursive = false;
1892 Вызывает this->UpdateCreationDependentParent(ChildIndex, ObjectsWithCreationDependencies, ConnectionObjectsInScope, ProcessedObjectsView, bIsNotRecursive)
```

<a id="sym-1489564"></a>

## UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering::__anon035e7e741802

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2013 · function

```
UObject * UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering::__anon035e7e741802(FInternalNetRefIndex Index)
```

Лямбда AST · строки 2013–2015

```
2012 Захват лямбды — [this]
2014 Возвращает NetRefHandleManager->GetReplicatedObjectInstance(Index)
```

<a id="sym-1489565"></a>

## UE::Net::Private::FReplicationFiltering::PostUpdateDynamicFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2021 · function

```
void UE::Net::Private::FReplicationFiltering::PostUpdateDynamicFiltering()
```

AST · строки 2021–2048

```
2023 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_PostUpdateDynamicFiltering)
2025 Вызывает ObjectsRequiringDynamicFilterUpdate.ClearAllBits()
2029 Объявляет — FNetBitArrayView ObjectsWithDirtyCreationDependencies = NetRefHandleManager->GetObjectsWithDirtyCreationDependencies();
2030 Вызывает ObjectsWithDirtyCreationDependencies.ClearAllBits()
2035 Объявляет — FNetObjectPostFilteringParams PostFilteringParams;
2036 Перебор — for (FFilterInfo& Info : DynamicFilterInfos)
2038   Если (!Info.Filter || Info.ObjectCount == 0U)
2040     Переходит к следующей итерации — continue;
2043   Вызывает Info.Filter->PostFilter(PostFilteringParams)
2047 Вызывает PostUpdateObjectScopeHysteresis()
```

<a id="sym-1489566"></a>

## UE::Net::Private::FReplicationFiltering::NotifyFiltersOfDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2050 · function

```
void UE::Net::Private::FReplicationFiltering::NotifyFiltersOfDirtyObjects()
```

AST · строки 2050–2081

```
2052 Если (!bHasDynamicFiltersWithUpdateTrait)
2055   Завершает вызов без значения
2058 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateFilterWithDirtyObjects)
2060 Объявляет — FDirtyObjectsAccessor DirtyObjectsAccessor(ReplicationSystem->GetReplicationSystemInternal()->GetDirtyNetObjectTracker());
2061 Объявляет — const FNetBitArrayView DirtyObjectsThisFrame = DirtyObjectsAccessor.GetDirtyNetObjects();
2063 Объявляет — FUpdateDirtyObjectsBatchHelper BatchHelper(NetRefHandleManager, DynamicFilterInfos);
2065 Объявляет — constexpr SIZE_T MaxBatchObjectCount = FUpdateDirtyObjectsBatchHelper::Constants::MaxObjectCountPerBatch;
2066 Объявляет — UE::Net::FInternalNetRefIndex ObjectIndices[MaxBatchObjectCount];
2070 Объявляет — const uint32 BitCount = ~0U;
2071 Цикл — for (uint32 ObjectCount, StartIndex = 0; (ObjectCount = DirtyObjectsThisFrame.GetSetBitIndices(StartIndex, BitCount, ObjectIndices, MaxBatchObjectCount)) > 0; )
2073   Вызывает BatchNotifyFiltersOfDirtyObjects(BatchHelper, ObjectIndices, ObjectCount)
2075   Записывает в StartIndex значение ObjectIndices[ObjectCount - 1] + 1U
2076   Если ((StartIndex == DirtyObjectsThisFrame.GetNumBits()) | (ObjectCount < MaxBatchObjectCount))
2078     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1489567"></a>

## UE::Net::Private::FReplicationFiltering::BatchNotifyFiltersOfDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2083 · function

```
void UE::Net::Private::FReplicationFiltering::BatchNotifyFiltersOfDirtyObjects(FUpdateDirtyObjectsBatchHelper & BatchHelper,const UE::Net::FInternalNetRefIndex * DirtyObjectIndices,uint32 ObjectCount)
```

AST · строки 2083–2104

```
2085 Вызывает BatchHelper.PrepareBatch(DirtyObjectIndices, ObjectCount, ObjectIndexToDynamicFilterIndex)
2087 Объявляет — FNetObjectFilterUpdateParams UpdateParameters;
2088 Записывает в UpdateParameters.FilteringInfos значение MakeArrayView(NetObjectFilteringInfos)
2090 Перебор — for (const FUpdateDirtyObjectsBatchHelper::FPerFilterInfo& PerFilterInfo : BatchHelper.PerFilterInfos)
2092   Объявляет — const int32 FilterIndex = static_cast<int32>(&PerFilterInfo - BatchHelper.PerFilterInfos.GetData());
2094   Если (PerFilterInfo.ObjectCount == 0 || !IsValidDynamicFilter(FilterIndex))
2096     Переходит к следующей итерации — continue;
2099   Записывает в UpdateParameters.ObjectIndices значение PerFilterInfo.ObjectIndices
2100   Записывает в UpdateParameters.ObjectCount значение PerFilterInfo.ObjectCount
2101   Объявляет — UNetObjectFilter* Filter = DynamicFilterInfos[FilterIndex].Filter.Get();
2102   Вызывает Filter->UpdateObjects(UpdateParameters)
```

<a id="sym-1489568"></a>

## UE::Net::Private::FReplicationFiltering::HasOwnerFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2106 · function

```
bool UE::Net::Private::FReplicationFiltering::HasOwnerFilter(uint32 ObjectIndex) const
```

AST · строки 2106–2110

```
2108 Объявляет — const bool bHasOwnerFilter = ObjectsWithOwnerFilter.GetBit(ObjectIndex);
2109 Возвращает bHasOwnerFilter
```

<a id="sym-1489569"></a>

## UE::Net::Private::FReplicationFiltering::AllocPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2112 · function

```
FReplicationFiltering::PerObjectInfoIndexType UE::Net::Private::FReplicationFiltering::AllocPerObjectInfo()
```

AST · строки 2112–2141

```
2114 Объявляет — const uint32 UsedPerObjectInfoBitsPerWord = sizeof(decltype(UsedPerObjectInfoStorage)::ElementType)*8;
2116 Объявляет — FNetBitArrayView UsedPerObjectInfos = MakeNetBitArrayView(UsedPerObjectInfoStorage.GetData(), UsedPerObjectInfoStorage.Num()*UsedPerObjectInfoBitsPerWord);
2117 Объявляет — uint32 FreeIndex = UsedPerObjectInfos.FindFirstZero();
2120 Если (FreeIndex == FNetBitArrayView::InvalidIndex)
2122   Вызывает checkf(UsedPerObjectInfos.GetNumBits() < std::numeric_limits<PerObjectInfoIndexType>::max(), TEXT("Filtering per object info storage exhausted. Contact the UE Network team."))
2123   Записывает в FreeIndex значение UsedPerObjectInfos.GetNumBits()
2124   Вызывает UsedPerObjectInfoStorage.AddZeroed(UsedPerObjectInfoStorageGrowSize/UsedPerObjectInfoBitsPerWord)
2125   Объявляет — FNetBitArrayView NewUsedPerObjectInfos = MakeNetBitArrayView(UsedPerObjectInfoStorage.GetData(), UsedPerObjectInfoStorage.Num()*UsedPerObjectInfoBitsPerWord);
2126   Вызывает NewUsedPerObjectInfos.SetBit(FreeIndex)
2128   Если (FreeIndex == 0U)
2130     Записывает в FreeIndex значение 1U
2131     Вызывает NewUsedPerObjectInfos.SetBit(1)
2133   Вызывает PerObjectInfoStorage.AddUninitialized(PerObjectInfoStorageCountPerItem*UsedPerObjectInfoStorageGrowSize)
2135 Иначе
2137   Вызывает UsedPerObjectInfos.SetBit(FreeIndex)
2140 Возвращает static_cast<PerObjectInfoIndexType>(FreeIndex)
```

<a id="sym-1489570"></a>

## UE::Net::Private::FReplicationFiltering::FreePerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2143 · function

```
void UE::Net::Private::FReplicationFiltering::FreePerObjectInfo(PerObjectInfoIndexType Index)
```

AST · строки 2143–2149

```
2145 Объявляет — const uint32 UsedPerObjectInfoBitsPerWord = sizeof(decltype(UsedPerObjectInfoStorage)::ElementType)*8U;
2147 Объявляет — FNetBitArrayView UsedPerObjectInfos = MakeNetBitArrayView(UsedPerObjectInfoStorage.GetData(), UsedPerObjectInfoStorage.Num()*UsedPerObjectInfoBitsPerWord);
2148 Вызывает UsedPerObjectInfos.ClearBit(Index)
```

<a id="sym-1489571"></a>

## UE::Net::Private::FReplicationFiltering::AllocPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2151 · function

```
FReplicationFiltering::FPerObjectInfo * UE::Net::Private::FReplicationFiltering::AllocPerObjectInfoForObject(uint32 ObjectIndex)
```

AST · строки 2151–2161

```
2153 Вызывает ObjectsWithPerObjectInfo.SetBit(ObjectIndex)
2154 Объявляет — const PerObjectInfoIndexType ObjectInfoIndex = AllocPerObjectInfo();
2155 Записывает в ObjectIndexToPerObjectInfoIndex[ObjectIndex] значение ObjectInfoIndex
2157 Объявляет — FPerObjectInfo* ObjectInfo = GetPerObjectInfo(ObjectInfoIndex);
2158 Вызывает SetPerObjectInfoFilterStatus(*ObjectInfo, ENetFilterStatus::Allow)
2160 Возвращает ObjectInfo
```

<a id="sym-1489572"></a>

## UE::Net::Private::FReplicationFiltering::FreePerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2163 · function

```
void UE::Net::Private::FReplicationFiltering::FreePerObjectInfoForObject(uint32 ObjectIndex)
```

AST · строки 2163–2175

```
2165 Объявляет — PerObjectInfoIndexType& ObjectInfoIndex = ObjectIndexToPerObjectInfoIndex[ObjectIndex];
2166 Если (ObjectInfoIndex == 0)
2168   Завершает вызов без значения
2171 Вызывает ObjectsWithPerObjectInfo.ClearBit(ObjectIndex)
2173 Вызывает FreePerObjectInfo(ObjectInfoIndex)
2174 Записывает в ObjectInfoIndex значение 0
```

<a id="sym-1489573"></a>

## UE::Net::Private::FReplicationFiltering::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2177 · function

```
FReplicationFiltering::FPerObjectInfo * UE::Net::Private::FReplicationFiltering::GetPerObjectInfo(PerObjectInfoIndexType Index)
```

AST · строки 2177–2185

```
2179 Объявляет — const uint32 ObjectInfoIndex = Index*PerObjectInfoStorageCountPerItem;
2181 Вызывает checkSlow(ObjectInfoIndex < (uint32)PerObjectInfoStorage.Num())
2183 Объявляет — uint32* StoragePointer = PerObjectInfoStorage.GetData() + ObjectInfoIndex;
2184 Возвращает reinterpret_cast<FPerObjectInfo*>(StoragePointer)
```

<a id="sym-1489574"></a>

## UE::Net::Private::FReplicationFiltering::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2187 · function

```
const FReplicationFiltering::FPerObjectInfo * UE::Net::Private::FReplicationFiltering::GetPerObjectInfo(PerObjectInfoIndexType Index) const
```

AST · строки 2187–2195

```
2189 Объявляет — const uint32 ObjectInfoIndex = Index*PerObjectInfoStorageCountPerItem;
2191 Вызывает checkSlow(ObjectInfoIndex < (uint32)PerObjectInfoStorage.Num())
2193 Объявляет — const uint32* StoragePointer = PerObjectInfoStorage.GetData() + ObjectInfoIndex;
2194 Возвращает reinterpret_cast<const FPerObjectInfo*>(StoragePointer)
```

<a id="sym-1489575"></a>

## UE::Net::Private::FReplicationFiltering::AddSubObjectFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2197 · function

```
void UE::Net::Private::FReplicationFiltering::AddSubObjectFilter(FNetObjectGroupHandle GroupHandle)
```

AST · строки 2197–2219

```
2199 Объявляет — const bool bIsValidGroup = ensureMsgf(Groups->IsValidGroup(GroupHandle), TEXT("AddSubObjectFilter received invalid group Index: %u Id: %u"), GroupHandle.GetGroupIndex(), GroupHandle.GetUniqueId());
2200 Если (!bIsValidGroup)
2202   Завершает вызов без значения
2205 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2207 Объявляет — const bool bIsFiltering = Groups->IsFilterGroup(GroupHandle) || SubObjectFilterGroups.GetBit(GroupIndex);
2208 Вызывает ensureMsgf(!bIsFiltering, TEXT("NetObjectGroup Name: %s Index: %u Id: %u was asked to start subobject filtering but it was already used for filtering."), *Groups->GetGroupNameString(GroupHandle), GroupIndex, GroupHandle.GetUniqueId())
2209 Если (bIsFiltering)
2211   Завершает вызов без значения
2214 Вызывает SubObjectFilterGroups.SetBit(GroupIndex)
2216 Вызывает CreatePerSubObjectGroupFilterInfo(GroupIndex)
2218 Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::AddSubObjectFilter Group: %ls Index: %u FilterStatus: DisallowReplication", *Groups->GetGroupNameString(GroupHandle), GroupIndex)
```

<a id="sym-1489576"></a>

## UE::Net::Private::FReplicationFiltering::RemoveSubObjectFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2221 · function

```
void UE::Net::Private::FReplicationFiltering::RemoveSubObjectFilter(FNetObjectGroupHandle GroupHandle)
```

AST · строки 2221–2233

```
2223 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2224 Если (GroupHandle.IsValid() && SubObjectFilterGroups.GetBit(GroupIndex))
2227   Вызывает SubObjectFilterGroups.ClearBit(GroupIndex)
2229   Вызывает DestroyPerSubObjectGroupFilterInfo(GroupIndex)
2231   Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::RemoveSubObjectFilter Group: %ls", *Groups->GetGroupNameString(GroupHandle))
```

<a id="sym-1489577"></a>

## UE::Net::Private::FReplicationFiltering::UpdateSubObjectFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2235 · function

```
void UE::Net::Private::FReplicationFiltering::UpdateSubObjectFilters()
```

AST · строки 2235–2258

```
2237 Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_UpdateSubObjectFilters)
2240 Объявляет — auto UpdateSubObjectFilterGroup = [this](uint32 BitIndex) { FNetObjectGroupHandle::FGroupIndexType GroupIndex = static_cast<FNetObjectGroupHandle::FGroupIndexType>(BitIndex); if (const FNetObjectGroup* Group = Groups->GetGroupFromIndex(GroupIndex); Group && Group->Members.IsEmpty()) { const FPerSubObjectFilterGroupInfo* GroupInfo = GetPerSubObjectFilterGroupInfo(GroupIndex); if (!IsAnyConnectionFilterStatusAllowed(*GetPerObjectInfo(GroupInfo->ConnectionStateIndex))) { UE_LOGF(LogIrisFiltering, Verbose, "UpdateSubObjectFilters is destroying group %ls since its empty", *Group->GroupName.ToString()); // Note that the below call will cause functions to be called in this class, like RemoveSubObjectFilter. ReplicationSystem->DestroyGroup(Groups->GetHandleFromGroup(Group)); } } };
2256 Вызывает FNetBitArray::ForAllSetBits(DirtySubObjectFilterGroups, SubObjectFilterGroups, FNetBitArray::AndOp, UpdateSubObjectFilterGroup)
2257 Вызывает DirtySubObjectFilterGroups.ClearAllBits()
```

<a id="sym-1489578"></a>

## UE::Net::Private::FReplicationFiltering::UpdateSubObjectFilters::__anon035e7e741902

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2241 · function

```
UE::Net::Private::FReplicationFiltering::UpdateSubObjectFilters::__anon035e7e741902(uint32 BitIndex)
```

Лямбда AST · строки 2241–2254

```
2240 Захват лямбды — [this]
2242 Объявляет — FNetObjectGroupHandle::FGroupIndexType GroupIndex = static_cast<FNetObjectGroupHandle::FGroupIndexType>(BitIndex);
2243 Если (const FNetObjectGroup* Group = Groups->GetGroupFromIndex(GroupIndex); Group && Group->Members.IsEmpty())
2246   Объявляет — const FPerSubObjectFilterGroupInfo* GroupInfo = GetPerSubObjectFilterGroupInfo(GroupIndex);
2247   Если (!IsAnyConnectionFilterStatusAllowed(*GetPerObjectInfo(GroupInfo->ConnectionStateIndex)))
2249     Вызывает UE_LOGF(LogIrisFiltering, Verbose, "UpdateSubObjectFilters is destroying group %ls since its empty", *Group->GroupName.ToString())
2251     Вызывает ReplicationSystem->DestroyGroup(Groups->GetHandleFromGroup(Group))
```

<a id="sym-1489579"></a>

## UE::Net::Private::FReplicationFiltering::SetSubObjectFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2260 · function

```
void UE::Net::Private::FReplicationFiltering::SetSubObjectFilterStatus(FNetObjectGroupHandle GroupHandle,FConnectionHandle ConnectionHandle,ENetFilterStatus ReplicationStatus)
```

AST · строки 2260–2283

```
2262 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2263 Если (GroupHandle.IsReservedNetObjectGroup())
2265   Вызывает UE_LOGF(LogIrisFiltering, Warning, "FReplicationFiltering::SetSubObjectFilterStatus - Trying to set filter for reserved Group: %ls which is not allowed.", *Groups->GetGroupNameString(GroupHandle))
2266   Завершает вызов без значения
2269 Объявляет — const uint32 ParentConnectionId = ConnectionHandle.GetParentConnectionId();
2270 Если (ensure(ValidConnections.GetBit(ParentConnectionId) && SubObjectFilterGroups.GetBit(GroupIndex)))
2272   Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::SetSubObjectFilterStatus Group: %ls, ConnectionHandle: %u:%u, FilterStatus: %u", *Groups->GetGroupNameString(GroupHandle), ConnectionHandle.GetParentConnectionId(), ConnectionHandle.GetChildConnectionId(), ReplicationStatus == ENetFilterStatus::Allow ? 1U : 0U)
2273   Объявляет — FPerSubObjectFilterGroupInfo* GroupInfo = GetPerSubObjectFilterGroupInfo(GroupIndex);
2274   Вызывает GroupInfo->ConnectionFilterStatus.SetFilterStatus(ConnectionHandle, ReplicationStatus)
2275   Объявляет — ENetFilterStatus ConnectionReplicationStatus = GroupInfo->ConnectionFilterStatus.GetFilterStatus(ParentConnectionId);
2276   Объявляет — FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfo->ConnectionStateIndex);
2277   Вызывает SetConnectionFilterStatus(*ConnectionState, ParentConnectionId, ConnectionReplicationStatus)
2278   Если (!IsAnyConnectionFilterStatusAllowed(*ConnectionState))
2280     Вызывает DirtySubObjectFilterGroups.SetBit(GroupIndex)
```

<a id="sym-1489580"></a>

## UE::Net::Private::FReplicationFiltering::GetSubObjectFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2285 · function

```
bool UE::Net::Private::FReplicationFiltering::GetSubObjectFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ParentConnectionId,ENetFilterStatus & OutReplicationStatus) const
```

AST · строки 2285–2302

```
2287 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2288 Если (!(ValidConnections.GetBit(ParentConnectionId) && SubObjectFilterGroups.GetBit(GroupIndex)))
2290   Возвращает false
2293 Если (const FPerSubObjectFilterGroupInfo* GroupInfo = GetPerSubObjectFilterGroupInfo(GroupIndex); ensure(GroupInfo))
2296   Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfo->ConnectionStateIndex);
2297   Записывает в OutReplicationStatus значение GetConnectionFilterStatus(*ConnectionState, ParentConnectionId)
2298   Возвращает true
2301 Возвращает false
```

<a id="sym-1489581"></a>

## UE::Net::Private::FReplicationFiltering::AddExclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2304 · function

```
bool UE::Net::Private::FReplicationFiltering::AddExclusionFilterGroup(FNetObjectGroupHandle GroupHandle)
```

AST · строки 2304–2333

```
2306 Объявляет — const bool bIsValidGroup = ensureMsgf(Groups->IsValidGroup(GroupHandle), TEXT("AddExclusionFilterGroup received an invalid group: Index: %u Id: %u"), GroupHandle.GetGroupIndex(), GroupHandle.GetUniqueId());
2307 Если (!bIsValidGroup)
2309   Возвращает false
2312 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2314 Объявляет — const bool bIsFiltering = Groups->IsFilterGroup(GroupHandle) || SubObjectFilterGroups.GetBit(GroupIndex);
2315 Вызывает ensureMsgf(!bIsFiltering, TEXT("NetObjectGroup Name: %s Index: %u Id: %u was asked to start exclusion filtering but it was already used for filtering."), *Groups->GetGroupNameString(GroupHandle), GroupIndex, GroupHandle.GetUniqueId())
2316 Если (bIsFiltering)
2318   Возвращает false
2321 Вызывает Groups->AddExclusionFilterTrait(GroupHandle)
2323 Вызывает ExclusionFilterGroups.SetBit(GroupIndex)
2324 Вызывает DirtyExclusionFilterGroups.SetBit(GroupIndex)
2325 Записывает в bHasDirtyExclusionFilterGroup значение 1
2328 Записывает в GroupInfos[GroupIndex].ConnectionStateIndex значение AllocPerObjectInfo()
2329 Вызывает SetPerObjectInfoFilterStatus(*GetPerObjectInfo(GroupInfos[GroupIndex].ConnectionStateIndex), ENetFilterStatus::Disallow)
2331 Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::AddExclusionGroupFilter on %ls, FilterStatus: DisallowReplication", *Groups->GetGroupNameString(GroupHandle))
2332 Возвращает true
```

<a id="sym-1489582"></a>

## UE::Net::Private::FReplicationFiltering::AddInclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2335 · function

```
bool UE::Net::Private::FReplicationFiltering::AddInclusionFilterGroup(FNetObjectGroupHandle GroupHandle)
```

AST · строки 2335–2364

```
2337 Объявляет — const bool bIsValidGroup = ensureMsgf(Groups->IsValidGroup(GroupHandle), TEXT("AddInclusionFilterGroup received an invalid group: Index: %u Id: %u"), GroupHandle.GetGroupIndex(), GroupHandle.GetUniqueId());
2338 Если (!bIsValidGroup)
2340   Возвращает false
2343 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2345 Объявляет — const bool bIsFiltering = Groups->IsFilterGroup(GroupHandle) || SubObjectFilterGroups.GetBit(GroupIndex);
2346 Вызывает ensureMsgf(!bIsFiltering, TEXT("NetObjectGroup Name: %s Index: %u Id: %u was asked to start exclusion filtering but it was already used for filtering."), *Groups->GetGroupNameString(GroupHandle), GroupIndex, GroupHandle.GetUniqueId())
2347 Если (bIsFiltering)
2349   Возвращает false
2352 Вызывает Groups->AddInclusionFilterTrait(GroupHandle)
2354 Вызывает InclusionFilterGroups.SetBit(GroupIndex)
2355 Вызывает DirtyInclusionFilterGroups.SetBit(GroupIndex)
2356 Записывает в bHasDirtyInclusionFilterGroup значение 1
2359 Записывает в GroupInfos[GroupIndex].ConnectionStateIndex значение AllocPerObjectInfo()
2360 Вызывает SetPerObjectInfoFilterStatus(*GetPerObjectInfo(GroupInfos[GroupIndex].ConnectionStateIndex), ENetFilterStatus::Disallow)
2362 Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::AddInclusionFilterGroup on %ls, FilterStatus: DoNotOverride", *Groups->GetGroupNameString(GroupHandle))
2363 Возвращает true
```

<a id="sym-1489583"></a>

## UE::Net::Private::FReplicationFiltering::RemoveGroupFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2366 · function

```
void UE::Net::Private::FReplicationFiltering::RemoveGroupFilter(FNetObjectGroupHandle GroupHandle)
```

AST · строки 2366–2411

```
2369 Если (!Groups->IsValidGroup(GroupHandle))
2371   Завершает вызов без значения
2374 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2375 Если (ExclusionFilterGroups.GetBit(GroupIndex))
2377   Вызывает DirtyExclusionFilterGroups.ClearBit(GroupIndex)
2379   Вызывает ValidConnections.ForAllSetBits([GroupHandle, this](uint32 ConnectionIndex) { this->SetGroupFilterStatus(GroupHandle, ConnectionIndex, ENetFilterStatus::Allow); })
2385   Вызывает ExclusionFilterGroups.ClearBit(GroupIndex)
2386   Объявляет — const PerObjectInfoIndexType ConnectionStateIndex = GroupInfos[GroupIndex].ConnectionStateIndex;
2387   Записывает в GroupInfos[GroupIndex].ConnectionStateIndex значение 0U
2388   Вызывает FreePerObjectInfo(ConnectionStateIndex)
2390   Вызывает Groups->RemoveExclusionFilterTrait(GroupHandle)
2392   Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::RemoveGroupFilter ExclusionFilter Group: %ls", *Groups->GetGroupNameString(GroupHandle))
2394 Иначе
2394   Если (InclusionFilterGroups.GetBit(GroupIndex))
2396     Вызывает DirtyInclusionFilterGroups.ClearBit(GroupIndex)
2399     Вызывает SetGroupFilterStatus(GroupHandle, ENetFilterStatus::Disallow)
2402     Вызывает InclusionFilterGroups.ClearBit(GroupIndex)
2403     Объявляет — const PerObjectInfoIndexType ConnectionStateIndex = GroupInfos[GroupIndex].ConnectionStateIndex;
2404     Записывает в GroupInfos[GroupIndex].ConnectionStateIndex значение 0U
2405     Вызывает FreePerObjectInfo(ConnectionStateIndex)
2407     Вызывает Groups->RemoveInclusionFilterTrait(GroupHandle)
2409     Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::RemoveGroupFilter InclusionFilter Group: %ls", *Groups->GetGroupNameString(GroupHandle))
```

<a id="sym-1489584"></a>

## UE::Net::Private::FReplicationFiltering::RemoveGroupFilter::__anon035e7e741a02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2380 · function

```
UE::Net::Private::FReplicationFiltering::RemoveGroupFilter::__anon035e7e741a02(uint32 ConnectionIndex)
```

Лямбда AST · строки 2380–2382

```
2379 Захват лямбды — [GroupHandle, this]
2381 Вызывает this->SetGroupFilterStatus(GroupHandle, ConnectionIndex, ENetFilterStatus::Allow)
```

<a id="sym-1489585"></a>

## UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2413 · function

```
void UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,ENetFilterStatus ReplicationStatus)
```

AST с фрагментами · строки 2413–2442

```
2415 Фрагмент с неоднозначным синтаксисом — IRIS_PROFILER_SCOPE(SetGroupFilterStatus) const
2417 Объявляет — FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2418 Если (GroupHandle.IsReservedNetObjectGroup())
2420   Вызывает UE_LOGF(LogIrisFiltering, Warning, "FReplicationFiltering::SetGroupFilterStatus - Trying to set filter for reserved Group: %ls which is not allowed.", *Groups->GetGroupNameString(GroupHandle))
2421   Завершает вызов без значения
2424 Если (ExclusionFilterGroups.GetBit(GroupIndex))
2427   Цикл — for (uint32 ConnectionId = 1U; ConnectionId < ValidConnections.GetNumBits(); ++ConnectionId)
2429     Вызывает InternalSetExclusionGroupFilterStatus(GroupHandle, ConnectionId, ReplicationStatus)
2432   Завершает вызов без значения
2435 Если (InclusionFilterGroups.GetBit(GroupIndex))
2437   Вызывает InternalSetInclusionGroupFilterStatus(GroupHandle, ReplicationStatus)
2438   Завершает вызов без значения
2441 Вызывает UE_LOGF(LogIrisFiltering, Warning, "FReplicationFiltering::SetGroupFilterStatus - Trying to set filter for invalid Group: %ls, Make sure group is added to filtering", *Groups->GetGroupNameString(GroupHandle))
```

<a id="sym-1489586"></a>

## UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2444 · function

```
void UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,const FNetBitArrayView & ConnectionsBitArray,ENetFilterStatus ReplicationStatus)
```

AST с фрагментами · строки 2444–2494

```
2446 Фрагмент с неоднозначным синтаксисом — IRIS_PROFILER_SCOPE(SetGroupFilterStatus) const
2448 Объявляет — FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2449 Если (GroupHandle.IsReservedNetObjectGroup())
2451   Вызывает UE_LOGF(LogIrisFiltering, Warning, "FReplicationFiltering::SetGroupFilterStatus - Trying to set filter on reserved Group: %ls which is not allowed.", *Groups->GetGroupNameString(GroupHandle))
2452   Завершает вызов без значения
2455 Если (ConnectionsBitArray.GetNumBits() > ValidConnections.GetNumBits())
2457   Вызывает UE_LOGF(LogIrisFiltering, Warning, "FReplicationFiltering::SetGroupFilterStatus - Trying to set filter on Group: %ls, with invalid Connections parameters.", *Groups->GetGroupNameString(GroupHandle))
2458   Завершает вызов без значения
2461 Если (ExclusionFilterGroups.GetBit(GroupIndex))
2464   Цикл — for (uint32 ConnectionId = 1U, EndConnectionId = ValidConnections.GetNumBits(); ConnectionId < EndConnectionId; ++ConnectionId)
2466     Объявляет — ENetFilterStatus ReplicationStatusToSet = ReplicationStatus;
2467     Если (ConnectionId >= ConnectionsBitArray.GetNumBits() || !ConnectionsBitArray.GetBit(ConnectionId))
2469       Записывает в ReplicationStatusToSet значение ReplicationStatus == ENetFilterStatus::Allow ? ENetFilterStatus::Disallow : ENetFilterStatus::Allow
2471     Вызывает InternalSetExclusionGroupFilterStatus(GroupHandle, ConnectionId, ReplicationStatusToSet)
2474   Завершает вызов без значения
2477 Если (InclusionFilterGroups.GetBit(GroupIndex))
2480   Цикл — for (uint32 ConnectionId = 1U, EndConnectionId = ValidConnections.GetNumBits(); ConnectionId < EndConnectionId; ++ConnectionId)
2482     Объявляет — ENetFilterStatus ReplicationStatusToSet = ReplicationStatus;
2483     Если (ConnectionId >= ConnectionsBitArray.GetNumBits() || !ConnectionsBitArray.GetBit(ConnectionId))
2485       Записывает в ReplicationStatusToSet значение ReplicationStatus == ENetFilterStatus::Allow ? ENetFilterStatus::Disallow : ENetFilterStatus::Allow
2487     Вызывает InternalSetInclusionGroupFilterStatus(GroupHandle, ConnectionId, ReplicationStatusToSet)
2490   Завершает вызов без значения
2493 Вызывает UE_LOGF(LogIrisFiltering, Warning, "FReplicationFiltering::SetGroupFilterStatus - Trying to set filter for invalid Group: %ls, Make sure group is added to filtering", *Groups->GetGroupNameString(GroupHandle))
```

<a id="sym-1489587"></a>

## UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2496 · function

```
void UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,ENetFilterStatus ReplicationStatus)
```

AST с фрагментами · строки 2496–2520

```
2498 Фрагмент с неоднозначным синтаксисом — IRIS_PROFILER_SCOPE(SetGroupFilterStatus) const
2500 Объявляет — FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2501 Если (GroupHandle.IsReservedNetObjectGroup())
2503   Вызывает UE_LOGF(LogIrisFiltering, Warning, "FReplicationFiltering::SetGroupFilterStatus - Trying to set filter on reserved Group: %ls which is not allowed.", *Groups->GetGroupNameString(GroupHandle))
2504   Завершает вызов без значения
2507 Если (ExclusionFilterGroups.GetBit(GroupIndex))
2509   Вызывает InternalSetExclusionGroupFilterStatus(GroupHandle, ConnectionId, ReplicationStatus)
2510   Завершает вызов без значения
2513 Если (InclusionFilterGroups.GetBit(GroupIndex))
2515   Вызывает InternalSetInclusionGroupFilterStatus(GroupHandle, ConnectionId, ReplicationStatus)
2516   Завершает вызов без значения
2519 Вызывает UE_LOGF(LogIrisFiltering, Warning, "FReplicationFiltering::SetGroupFilterStatus - Trying to set invalid filter status: %u on Group: %ls for ConnectionId: %u", EnumToUnderlyingType(ReplicationStatus), *Groups->GetGroupNameString(GroupHandle), ConnectionId)
```

<a id="sym-1489588"></a>

## UE::Net::Private::FReplicationFiltering::IsExcludedByAnyGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2522 · function

```
bool UE::Net::Private::FReplicationFiltering::IsExcludedByAnyGroup(uint32 ObjectInternalIndex,uint32 ConnectionId) const
```

AST · строки 2522–2538

```
2524 Объявляет — const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> GroupIndexes = Groups->GetGroupIndexesOfNetObject(ObjectInternalIndex);
2525 Перебор — for (const FNetObjectGroupHandle::FGroupIndexType GroupIndex : GroupIndexes)
2527   Если (ExclusionFilterGroups.GetBit(GroupIndex))
2529     Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupIndex].ConnectionStateIndex);
2530     Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Disallow)
2532       Возвращает true
2537 Возвращает false
```

<a id="sym-1489589"></a>

## UE::Net::Private::FReplicationFiltering::IsIncludedByAnyGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2540 · function

```
bool UE::Net::Private::FReplicationFiltering::IsIncludedByAnyGroup(uint32 ObjectInternalIndex,uint32 ConnectionId) const
```

AST · строки 2540–2556

```
2542 Объявляет — const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> GroupIndexes = Groups->GetGroupIndexesOfNetObject(ObjectInternalIndex);
2543 Перебор — for (const FNetObjectGroupHandle::FGroupIndexType GroupIndex : GroupIndexes)
2545   Если (InclusionFilterGroups.GetBit(GroupIndex))
2547     Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupIndex].ConnectionStateIndex);
2548     Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Allow)
2550       Возвращает true
2555 Возвращает false
```

<a id="sym-1489590"></a>

## UE::Net::Private::FReplicationFiltering::ClearGroupExclusionFilterEffectsForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2558 · function

```
bool UE::Net::Private::FReplicationFiltering::ClearGroupExclusionFilterEffectsForObject(uint32 ObjectIndex,uint32 ConnectionId)
```

AST · строки 2558–2588

```
2560 Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
2561 Объявляет — FNetBitArray& GroupExcludedObjects = ConnectionInfo.GroupExcludedObjects;
2562 Объявляет — FNetBitArray& ConnectionFilteredObjects = ConnectionInfo.ConnectionFilteredObjects;
2563 Объявляет — FNetBitArray& ObjectsInScopeBeforeDynamicFiltering = ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering;
2565 Объявляет — auto ClearGroupFilterForObject = [&GroupExcludedObjects, &ConnectionFilteredObjects, &ObjectsInScopeBeforeDynamicFiltering](uint32 InternalObjectIndex) { GroupExcludedObjects.ClearBit(InternalObjectIndex); ObjectsInScopeBeforeDynamicFiltering.SetBitValue(InternalObjectIndex, ConnectionFilteredObjects.GetBit(InternalObjectIndex)); };
2571 Если (!IsExcludedByAnyGroup(ObjectIndex, ConnectionId))
2573   Вызывает ClearGroupFilterForObject(ObjectIndex)
2576   Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
2578     Если (!IsExcludedByAnyGroup(SubObjectIndex, ConnectionId))
2580       Вызывает ClearGroupFilterForObject(SubObjectIndex)
2584   Возвращает true
2587 Возвращает false
```

<a id="sym-1489591"></a>

## UE::Net::Private::FReplicationFiltering::ClearGroupExclusionFilterEffectsForObject::__anon035e7e741b02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2566 · function

```
UE::Net::Private::FReplicationFiltering::ClearGroupExclusionFilterEffectsForObject::__anon035e7e741b02(uint32 InternalObjectIndex)
```

Лямбда AST · строки 2566–2569

```
2565 Захват лямбды — [&GroupExcludedObjects, &ConnectionFilteredObjects, &ObjectsInScopeBeforeDynamicFiltering]
2567 Вызывает GroupExcludedObjects.ClearBit(InternalObjectIndex)
2568 Вызывает ObjectsInScopeBeforeDynamicFiltering.SetBitValue(InternalObjectIndex, ConnectionFilteredObjects.GetBit(InternalObjectIndex))
```

<a id="sym-1489592"></a>

## UE::Net::Private::FReplicationFiltering::ClearGroupInclusionFilterEffectsForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2590 · function

```
bool UE::Net::Private::FReplicationFiltering::ClearGroupInclusionFilterEffectsForObject(uint32 ObjectIndex,uint32 ConnectionId)
```

AST · строки 2590–2622

```
2592 Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
2595 Если (NetRefHandleManager->GetSubObjectInternalIndices().GetBit(ObjectIndex))
2597   Возвращает false
2600 Если (!IsIncludedByAnyGroup(ObjectIndex, ConnectionId))
2603   Если (HysteresisState.Mode == EHysteresisProcessingMode::Enabled && DynamicFilterEnabledObjects.GetBit(ObjectIndex))
2606     Вызывает ObjectsRequiringDynamicFilterUpdate.SetBit(ObjectIndex)
2609   Объявляет — FNetBitArray& GroupIncludedObjects = ConnectionInfo.GroupIncludedObjects;
2611   Вызывает GroupIncludedObjects.ClearBit(ObjectIndex)
2613   Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
2615     Вызывает GroupIncludedObjects.ClearBit(SubObjectIndex)
2618   Возвращает true
2621 Возвращает false
```

<a id="sym-1489593"></a>

## UE::Net::Private::FReplicationFiltering::InternalSetExclusionGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2624 · function

```
void UE::Net::Private::FReplicationFiltering::InternalSetExclusionGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,ENetFilterStatus ReplicationStatus)
```

AST · строки 2624–2697

```
2626 Если (ReplicationStatus == ENetFilterStatus::Disallow)
2629   Объявляет — FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupHandle.GetGroupIndex()].ConnectionStateIndex);
2630   Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Allow)
2632     Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_InternalSetExclusionGroupFilterStatus_Disallow)
2635     Вызывает SetConnectionFilterStatus(*ConnectionState, ConnectionId, ENetFilterStatus::Disallow)
2637     Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::SetGroupFilterStatus ExclusionGroup: %ls, ConnectionId: %u, FilterStatus: DisallowReplication", *Groups->GetGroupNameString(GroupHandle), ConnectionId)
2639     Если (ValidConnections.GetBit(ConnectionId))
2642       Если (!NewConnections.GetBit(ConnectionId))
2644         Объявляет — const FNetObjectGroup* Group = Groups->GetGroup(GroupHandle);
2647         Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
2648         Объявляет — FNetBitArray& GroupExcludedObjects = ConnectionInfo.GroupExcludedObjects;
2649         Объявляет — FNetBitArray& ObjectsInScopeBeforeDynamicFiltering = ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering;
2650         Объявляет — const FNetBitArrayView GlobalScopableObjects = NetRefHandleManager->GetGlobalScopableInternalIndices();
2651         Перебор — for (const FInternalNetRefIndex ObjectIndex : Group->Members)
2653           Вызывает GroupExcludedObjects.SetBit(ObjectIndex)
2656           Вызывает ObjectsInScopeBeforeDynamicFiltering.ClearBit(ObjectIndex)
2658           Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
2660             Вызывает GroupExcludedObjects.SetBitValue(SubObjectIndex, GlobalScopableObjects.GetBit(SubObjectIndex))
2661             Вызывает ObjectsInScopeBeforeDynamicFiltering.ClearBit(SubObjectIndex)
2668 Иначе
2671   Объявляет — FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupHandle.GetGroupIndex()].ConnectionStateIndex);
2672   Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Disallow)
2674     Вызывает IRIS_PROFILER_SCOPE(FReplicationFiltering_InternalSetExclusionGroupFilterStatus_Allow)
2677     Вызывает SetConnectionFilterStatus(*ConnectionState, ConnectionId, ENetFilterStatus::Allow)
2679     Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::SetGroupFilterStatus ExclusionGroup: %ls, ConnectionId: %u, FilterStatus: AllowReplication", *Groups->GetGroupNameString(GroupHandle), ConnectionId)
2681     Если (ValidConnections.GetBit(ConnectionId))
2684       Если (!NewConnections.GetBit(ConnectionId))
2686         Объявляет — const FNetObjectGroup* Group = Groups->GetGroup(GroupHandle);
2689         Перебор — for (const FInternalNetRefIndex ObjectIndex : Group->Members)
2691           Вызывает ClearGroupExclusionFilterEffectsForObject(ObjectIndex, ConnectionId)
```

<a id="sym-1489594"></a>

## UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2700 · function

```
void UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus(FNetObjectGroupHandle GroupHandle,ENetFilterStatus ReplicationStatus)
```

AST · строки 2700–2720

```
2702 Объявляет — FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupHandle.GetGroupIndex()].ConnectionStateIndex);
2705 Если (ReplicationStatus == ENetFilterStatus::Disallow && !IsAnyConnectionFilterStatusAllowed(*ConnectionState))
2707   Завершает вызов без значения
2710 Объявляет — auto UpdateFilterStatusForConnection = [this, GroupHandle, ReplicationStatus](uint32 ConnectionId) { InternalSetInclusionGroupFilterStatus(GroupHandle, ConnectionId, ReplicationStatus); };
2716 Вызывает FNetBitArray::ForAllSetBits(ValidConnections, NewConnections, FNetBitArrayBase::AndNotOp, UpdateFilterStatusForConnection)
2719 Вызывает SetPerObjectInfoFilterStatus(*ConnectionState, ReplicationStatus)
```

<a id="sym-1489595"></a>

## UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus::__anon035e7e741c02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2711 · function

```
UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus::__anon035e7e741c02(uint32 ConnectionId)
```

Лямбда AST · строки 2711–2713

```
2710 Захват лямбды — [this, GroupHandle, ReplicationStatus]
2712 Вызывает InternalSetInclusionGroupFilterStatus(GroupHandle, ConnectionId, ReplicationStatus)
```

<a id="sym-1489596"></a>

## UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2723 · function

```
void UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,ENetFilterStatus ReplicationStatus)
```

AST · строки 2723–2772

```
2725 Объявляет — FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupHandle.GetGroupIndex()].ConnectionStateIndex);
2727 Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ReplicationStatus)
2729   Завершает вызов без значения
2732 Вызывает SetConnectionFilterStatus(*ConnectionState, ConnectionId, ReplicationStatus)
2735 Если (!ValidConnections.GetBit(ConnectionId) || NewConnections.GetBit(ConnectionId))
2737   Завершает вызов без значения
2740 Объявляет — const FNetObjectGroup* Group = Groups->GetGroup(GroupHandle);
2741 Если (ReplicationStatus == ENetFilterStatus::Disallow)
2743   Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::SetGroupFilterStatus InclusionGroup: %ls, ConnectionId: %u, FilterStatus: DisallowReplication", *Groups->GetGroupNameString(GroupHandle), ConnectionId)
2744   Перебор — for (const FInternalNetRefIndex ObjectIndex : Group->Members)
2746     Вызывает ClearGroupInclusionFilterEffectsForObject(ObjectIndex, ConnectionId)
2749 Иначе
2751   Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::SetGroupFilterStatus InclusionGroup: %ls, ConnectionId: %u, FilterStatus: AllowReplication", *Groups->GetGroupNameString(GroupHandle), ConnectionId)
2753   Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
2754   Объявляет — FNetBitArray& GroupIncludedObjects = ConnectionInfo.GroupIncludedObjects;
2755   Объявляет — const FNetBitArrayView GlobalScopableObjects = NetRefHandleManager->GetGlobalScopableInternalIndices();
2756   Объявляет — const FNetBitArrayView SubObjectInternalIndices = NetRefHandleManager->GetSubObjectInternalIndicesView();
2757   Перебор — for (const FInternalNetRefIndex ObjectIndex : Group->Members)
2760     Если (SubObjectInternalIndices.GetBit(ObjectIndex))
2762       Переходит к следующей итерации — continue;
2765     Вызывает GroupIncludedObjects.SetBitValue(ObjectIndex, GlobalScopableObjects.GetBit(ObjectIndex))
2766     Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(ObjectIndex))
2768       Вызывает GroupIncludedObjects.SetBitValue(SubObjectIndex, GlobalScopableObjects.GetBit(SubObjectIndex))
```

<a id="sym-1489597"></a>

## UE::Net::Private::FReplicationFiltering::GetGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2774 · function

```
bool UE::Net::Private::FReplicationFiltering::GetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,ENetFilterStatus & OutReplicationStatus) const
```

AST · строки 2774–2785

```
2776 Если (!(ValidConnections.GetBit(ConnectionId) && ExclusionFilterGroups.GetBit(GroupHandle.GetGroupIndex())))
2778   Возвращает false
2781 Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupHandle.GetGroupIndex()].ConnectionStateIndex);
2782 Записывает в OutReplicationStatus значение GetConnectionFilterStatus(*ConnectionState, ConnectionId)
2784 Возвращает true
```

<a id="sym-1489598"></a>

## UE::Net::Private::FReplicationFiltering::NotifyObjectAddedToGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2787 · function

```
void UE::Net::Private::FReplicationFiltering::NotifyObjectAddedToGroup(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex ObjectIndex)
```

AST · строки 2787–2821

```
2790 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2791 Если (SubObjectFilterGroups.GetBit(GroupIndex))
2793   Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::NotifyObjectAddedToGroup Added %ls to SubObjectFilter group: %ls", *(NetRefHandleManager->PrintObjectFromIndex(ObjectIndex)), *Groups->GetGroupNameString(GroupHandle))
2795 Иначе
2795   Если (ExclusionFilterGroups.GetBit(GroupIndex))
2797     Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupHandle.GetGroupIndex()].ConnectionStateIndex);
2800     Если (IsAnyConnectionFilterStatusDisallowed(*ConnectionState))
2802       Вызывает DirtyExclusionFilterGroups.SetBit(GroupIndex)
2803       Записывает в bHasDirtyExclusionFilterGroup значение 1
2806     Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::NotifyObjectAddedToGroup Added %ls to ExclusionFilter group: %ls", *(NetRefHandleManager->PrintObjectFromIndex(ObjectIndex)), *Groups->GetGroupNameString(GroupHandle))
2808   Иначе
2808     Если (InclusionFilterGroups.GetBit(GroupIndex))
2810       Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupHandle.GetGroupIndex()].ConnectionStateIndex);
2813       Если (IsAnyConnectionFilterStatusAllowed(*ConnectionState))
2815         Вызывает DirtyInclusionFilterGroups.SetBit(GroupIndex)
2816         Записывает в bHasDirtyInclusionFilterGroup значение 1
2819       Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::NotifyObjectAddedToGroup Added %ls to InclusionFilter group: %ls", *(NetRefHandleManager->PrintObjectFromIndex(ObjectIndex)), *Groups->GetGroupNameString(GroupHandle))
```

<a id="sym-1489599"></a>

## UE::Net::Private::FReplicationFiltering::NotifyObjectRemovedFromGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2823 · function

```
void UE::Net::Private::FReplicationFiltering::NotifyObjectRemovedFromGroup(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex ObjectIndex)
```

AST · строки 2823–2865

```
2825 Объявляет — const FNetObjectGroupHandle::FGroupIndexType GroupIndex = GroupHandle.GetGroupIndex();
2827 Вызывает UE_LOGF(LogIrisFiltering, Verbose, "ReplicationFiltering::NotifyObjectRemovedFromGroup Removing %ls from Group: %ls", ToCStr(NetRefHandleManager->PrintObjectFromIndex(ObjectIndex)), *Groups->GetGroupNameString(GroupHandle))
2829 Если (SubObjectFilterGroups.GetBit(GroupIndex))
2831   Вызывает DirtySubObjectFilterGroups.SetBit(GroupIndex)
2833 Иначе
2833   Если (ExclusionFilterGroups.GetBit(GroupIndex))
2835     Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupIndex].ConnectionStateIndex);
2837     Объявляет — auto UpdateGroupEffects = [this, ObjectIndex, GroupHandle, ConnectionState](uint32 ConnectionId) { if (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Disallow) { FNetBitArray& GroupExcludedObjects = this->ConnectionInfos[ConnectionId].GroupExcludedObjects; ClearGroupExclusionFilterEffectsForObject(ObjectIndex, ConnectionId); } };
2847     Вызывает FNetBitArray::ForAllSetBits(ValidConnections, NewConnections, FNetBitArrayBase::AndNotOp, UpdateGroupEffects)
2849   Иначе
2849     Если (InclusionFilterGroups.GetBit(GroupIndex))
2851       Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupIndex].ConnectionStateIndex);
2853       Объявляет — auto UpdateGroupEffects = [this, ObjectIndex, GroupHandle, ConnectionState](uint32 ConnectionId) { if (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Allow) { FNetBitArray& GroupIncludedObjects = this->ConnectionInfos[ConnectionId].GroupIncludedObjects; ClearGroupInclusionFilterEffectsForObject(ObjectIndex, ConnectionId); } };
2863       Вызывает FNetBitArray::ForAllSetBits(ValidConnections, NewConnections, FNetBitArrayBase::AndNotOp, UpdateGroupEffects)
```

<a id="sym-1489600"></a>

## UE::Net::Private::FReplicationFiltering::NotifyObjectRemovedFromGroup::__anon035e7e741d02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2838 · function

```
UE::Net::Private::FReplicationFiltering::NotifyObjectRemovedFromGroup::__anon035e7e741d02(uint32 ConnectionId)
```

Лямбда AST · строки 2838–2844

```
2837 Захват лямбды — [this, ObjectIndex, GroupHandle, ConnectionState]
2839 Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Disallow)
2841   Объявляет — FNetBitArray& GroupExcludedObjects = this->ConnectionInfos[ConnectionId].GroupExcludedObjects;
2842   Вызывает ClearGroupExclusionFilterEffectsForObject(ObjectIndex, ConnectionId)
```

<a id="sym-1489601"></a>

## UE::Net::Private::FReplicationFiltering::NotifyObjectRemovedFromGroup::__anon035e7e741e02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2854 · function

```
UE::Net::Private::FReplicationFiltering::NotifyObjectRemovedFromGroup::__anon035e7e741e02(uint32 ConnectionId)
```

Лямбда AST · строки 2854–2860

```
2853 Захват лямбды — [this, ObjectIndex, GroupHandle, ConnectionState]
2855 Если (GetConnectionFilterStatus(*ConnectionState, ConnectionId) == ENetFilterStatus::Allow)
2857   Объявляет — FNetBitArray& GroupIncludedObjects = this->ConnectionInfos[ConnectionId].GroupIncludedObjects;
2858   Вызывает ClearGroupInclusionFilterEffectsForObject(ObjectIndex, ConnectionId)
```

<a id="sym-1489602"></a>

## UE::Net::Private::FReplicationFiltering::NotifyAddedDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2867 · function

```
void UE::Net::Private::FReplicationFiltering::NotifyAddedDependentObject(FInternalNetRefIndex ObjectIndex)
```

AST · строки 2867–2880

```
2869 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2870   Если (UE_LOG_ACTIVE(LogIrisFiltering, Display))
2872     Если (!this->DynamicFilterEnabledObjects.GetBit(ObjectIndex))
2874       Объявляет — const UObject* Object = NetRefHandleManager->GetReplicatedObjectInstance(ObjectIndex);
2875       Вызывает UE_CLOGF(Object && ReplicationFiltering_MootDependentObjectTracker.ShouldLog(Object->GetClass()->GetFName()), LogIrisFiltering, Display, "FReplicationFiltering::NotifyAddedDependentObject: Object doesn't have a dynamic filter set so having a dependency on it won't change when it's replicated. %ls", ToCStr(NetRefHandleManager->PrintObjectFromIndex(ObjectIndex)))
2879 Вызывает ObjectsRequiringDynamicFilterUpdate.SetBit(ObjectIndex)
```

<a id="sym-1489603"></a>

## UE::Net::Private::FReplicationFiltering::NotifyRemovedDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2882 · function

```
void UE::Net::Private::FReplicationFiltering::NotifyRemovedDependentObject(FInternalNetRefIndex ObjectIndex)
```

Передаёт управление ObjectsRequiringDynamicFilterUpdate.SetBit с аргументами ObjectIndex. Сам вызов записан как отдельная инструкция.

AST · строки 2882–2885

```
2884 Вызывает ObjectsRequiringDynamicFilterUpdate.SetBit(ObjectIndex)
```

<a id="sym-1489604"></a>

## UE::Net::Private::FReplicationFiltering::GetDependentObjectFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2888 · function

```
ENetFilterStatus UE::Net::Private::FReplicationFiltering::GetDependentObjectFilterStatus(uint32 ConnectionId,FInternalNetRefIndex DependentObjectIndex,TSet<FInternalNetRefIndex> & Visited)
```

AST · строки 2888–2931

```
2890 Объявляет — const FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
2892 Объявляет — TArray<FInternalNetRefIndex, TInlineAllocator<64>> DependentObjects;
2893 Объявляет — bool bIsAlreadyVisited = false;
2896 Вызывает DependentObjects.Add(DependentObjectIndex)
2897 Тело цикла — do
2899   Объявляет — const FInternalNetRefIndex ObjectIndex = DependentObjects.Pop(EAllowShrinking::No);
2902   Вызывает Visited.Add(ObjectIndex, &bIsAlreadyVisited)
2903   Если (bIsAlreadyVisited)
2905     Объявляет — constexpr uint32 ArbitraryMaxLogCount = 3U;
2906     Вызывает UE_CLOG((ObjectIndex == DependentObjectIndex) && (LoggedCyclicDependencyCount++ < ArbitraryMaxLogCount), LogIrisFiltering, Error, TEXT("Found circular reference while retrieving dependent object filter status for %s"), ToCStr(NetRefHandleManager->PrintObjectFromIndex(DependentObjectIndex)))
2907     Вызывает ensureMsgf(ObjectIndex != DependentObjectIndex, TEXT("Found circular reference while retrieving dependent object filter status for %s"), ToCStr(NetRefHandleManager->PrintObjectFromIndex(DependentObjectIndex)))
2908     Переходит к следующей итерации — continue;
2912   Если (!ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering.GetBit(ObjectIndex))
2915     Переходит к следующей итерации — continue;
2919   Если (ConnectionInfo.ObjectsInScope.GetBit(ObjectIndex))
2921     Возвращает ENetFilterStatus::Allow
2925   Вызывает DependentObjects.Append(NetRefHandleManager->GetDependentObjectParents(ObjectIndex))
2897 Условие продолжения — (!DependentObjects.IsEmpty())
2930 Возвращает ENetFilterStatus::Disallow
```

<a id="sym-1489605"></a>

## UE::Net::Private::FReplicationFiltering::GetConnectionFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2933 · function

```
ENetFilterStatus UE::Net::Private::FReplicationFiltering::GetConnectionFilterStatus(const FPerObjectInfo & ObjectInfo,uint32 ConnectionId) const
```

AST · строки 2933–2936

```
2935 Возвращает (ObjectInfo.ConnectionIds[ConnectionId >> 5U] & (1U << (ConnectionId & 31U))) != 0U ? ENetFilterStatus::Allow : ENetFilterStatus::Disallow
```

<a id="sym-1489606"></a>

## UE::Net::Private::FReplicationFiltering::IsAnyConnectionFilterStatusAllowed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2938 · function

```
bool UE::Net::Private::FReplicationFiltering::IsAnyConnectionFilterStatusAllowed(const FPerObjectInfo & ObjectInfo) const
```

AST · строки 2938–2943

```
2940 Операция — static_assert(uint32(ENetFilterStatus::Disallow) == 0U && uint32(ENetFilterStatus::Allow) == 1U, "Inappropriate assumptions regarding ENetFilterStatus values");
2941 Объявляет — constexpr uint32 FirstValidConnectionIndex = 1U;
2942 Возвращает FNetBitArrayView(const_cast<FNetBitArrayView::StorageWordType*>(ObjectInfo.ConnectionIds), ValidConnections.GetNumBits(), FNetBitArrayBase::NoResetNoValidate).FindFirstOne(FirstValidConnectionIndex) != FNetBitArrayBase::InvalidIndex
```

<a id="sym-1489607"></a>

## UE::Net::Private::FReplicationFiltering::IsAnyConnectionFilterStatusDisallowed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2945 · function

```
bool UE::Net::Private::FReplicationFiltering::IsAnyConnectionFilterStatusDisallowed(const FPerObjectInfo & ObjectInfo) const
```

AST · строки 2945–2950

```
2947 Операция — static_assert(uint32(ENetFilterStatus::Disallow) == 0U && uint32(ENetFilterStatus::Allow) == 1U, "Inappropriate assumptions regarding ENetFilterStatus values");
2948 Объявляет — constexpr uint32 FirstValidConnectionIndex = 1U;
2949 Возвращает FNetBitArrayView(const_cast<FNetBitArrayView::StorageWordType*>(ObjectInfo.ConnectionIds), ValidConnections.GetNumBits(), FNetBitArrayBase::NoResetNoValidate).FindFirstZero(FirstValidConnectionIndex) != FNetBitArrayBase::InvalidIndex
```

<a id="sym-1489608"></a>

## UE::Net::Private::FReplicationFiltering::SetConnectionFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2952 · function

```
void UE::Net::Private::FReplicationFiltering::SetConnectionFilterStatus(FPerObjectInfo & ObjectInfo,uint32 ConnectionId,ENetFilterStatus ReplicationStatus)
```

AST · строки 2952–2958

```
2954 Объявляет — const uint32 WordMask = 1 << (ConnectionId & 31U);
2955 Объявляет — const uint32 ValueMask = ReplicationStatus == ENetFilterStatus::Allow ? WordMask : 0U;
2957 Записывает в ObjectInfo.ConnectionIds[ConnectionId >> 5U] значение (ObjectInfo.ConnectionIds[ConnectionId >> 5U] & ~WordMask) | ValueMask
```

<a id="sym-1489609"></a>

## UE::Net::Private::FReplicationFiltering::SetPerObjectInfoFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2960 · function

```
void UE::Net::Private::FReplicationFiltering::SetPerObjectInfoFilterStatus(FPerObjectInfo & ObjectInfo,ENetFilterStatus ReplicationStatus)
```

AST · строки 2960–2967

```
2962 Объявляет — const uint32 InitialValue = ReplicationStatus == ENetFilterStatus::Allow ? ~0U : 0U;
2963 Цикл — for (uint32 WordIt = 0, WordEndIt = PerObjectInfoStorageCountPerItem; WordIt != WordEndIt; ++WordIt)
2965   Записывает в ObjectInfo.ConnectionIds[WordIt] значение InitialValue
```

<a id="sym-1489610"></a>

## UE::Net::Private::FReplicationFiltering::CreatePerSubObjectGroupFilterInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2969 · function

```
FReplicationFiltering::FPerSubObjectFilterGroupInfo & UE::Net::Private::FReplicationFiltering::CreatePerSubObjectGroupFilterInfo(FNetObjectGroupHandle::FGroupIndexType GroupIndex)
```

Границы Ctags · строки 2969–2978

```
2971 Объявляет — FPerSubObjectFilterGroupInfo& GroupInfo = SubObjectFilterGroupInfos.Add(GroupIndex);
2973 Вызывает ensure(GroupInfo.ConnectionStateIndex == 0)
2974 Записывает в GroupInfo.ConnectionStateIndex значение AllocPerObjectInfo()
2975 Вызывает SetPerObjectInfoFilterStatus(*GetPerObjectInfo(GroupInfo.ConnectionStateIndex), ENetFilterStatus::Disallow)
2977 Возвращает GroupInfo
```

<a id="sym-1489611"></a>

## UE::Net::Private::FReplicationFiltering::DestroyPerSubObjectGroupFilterInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2980 · function

```
void UE::Net::Private::FReplicationFiltering::DestroyPerSubObjectGroupFilterInfo(FNetObjectGroupHandle::FGroupIndexType GroupIndex)
```

AST · строки 2980–2987

```
2982 Если (FPerSubObjectFilterGroupInfo* GroupInfo = SubObjectFilterGroupInfos.Find(GroupIndex))
2984   Вызывает FreePerObjectInfo(GroupInfo->ConnectionStateIndex)
2985   Вызывает SubObjectFilterGroupInfos.Remove(GroupIndex)
```

<a id="sym-1489612"></a>

## UE::Net::Private::FReplicationFiltering::GetPerSubObjectFilterGroupInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2989 · function

```
FReplicationFiltering::FPerSubObjectFilterGroupInfo * UE::Net::Private::FReplicationFiltering::GetPerSubObjectFilterGroupInfo(FNetObjectGroupHandle::FGroupIndexType GroupIndex)
```

Возвращает результат SubObjectFilterGroupInfos.Find с аргументами GroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2989–2992

```
2991 Возвращает SubObjectFilterGroupInfos.Find(GroupIndex)
```

<a id="sym-1489613"></a>

## UE::Net::Private::FReplicationFiltering::GetPerSubObjectFilterGroupInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2994 · function

```
const FReplicationFiltering::FPerSubObjectFilterGroupInfo * UE::Net::Private::FReplicationFiltering::GetPerSubObjectFilterGroupInfo(FNetObjectGroupHandle::FGroupIndexType GroupIndex) const
```

Возвращает результат SubObjectFilterGroupInfos.Find с аргументами GroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2994–2997

```
2996 Возвращает SubObjectFilterGroupInfos.Find(GroupIndex)
```

<a id="sym-1489614"></a>

## UE::Net::Private::FReplicationFiltering::InitFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 2999 · function

```
void UE::Net::Private::FReplicationFiltering::InitFilters()
```

AST · строки 2999–3010

```
3001 Объявляет — const UNetObjectFilterDefinitions* FilterDefinitions = GetDefault<UNetObjectFilterDefinitions>();
3004 Вызывает check(FilterDefinitions->GetFilterDefinitions().Num() <= 256)
3006 Перебор — for (const FNetObjectFilterDefinition& FilterDefinition : FilterDefinitions->GetFilterDefinitions())
3008   Вызывает CreateFilter(FilterDefinition)
```

<a id="sym-1489615"></a>

## UE::Net::Private::FReplicationFiltering::CreateFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3012 · function

```
TWeakObjectPtr<UNetObjectFilter> UE::Net::Private::FReplicationFiltering::CreateFilter(const FNetObjectFilterDefinition & FilterDefinition)
```

AST с фрагментами · строки 3012–3069

```
3014 Если (DynamicFilterInfos.Num() >= InvalidDynamicFilterIndex)
3016   Вызывает UE_LOG( LogIrisFilterConfig, Error, TEXT("Cannot create filter %s: maximum number of filters reached (%" PRId32 ")"), *FilterDefinition.FilterName.ToString(), DynamicFilterInfos.Num())
3022   Возвращает nullptr
3026 Если (Algo::AnyOf(DynamicFilterInfos, [&Name = FilterDefinition.FilterName](const FFilterInfo& Info) { return Info.Name == Name; }))
3028   Вызывает UE_LOGF( LogIrisFilterConfig, Warning, "Attempt to create filter %ls when one with that name already exists", *FilterDefinition.FilterName.ToString())
3033   Возвращает nullptr
3036 Объявляет — constexpr UObject* ClassOuter = nullptr;
3037 Объявляет — UClass* NetObjectFilterClass = Cast<UClass>(StaticFindObject(UClass::StaticClass(), ClassOuter, ToCStr(FilterDefinition.ClassName.ToString()), EFindObjectFlags::ExactClass));
3038 Если (NetObjectFilterClass == nullptr || !NetObjectFilterClass->IsChildOf(UNetObjectFilter::StaticClass()))
3040   Вызывает ensureMsgf(false, TEXT("NetObjectFilter class is not a NetObjectFilter or could not be found: %s"), ToCStr(FilterDefinition.ClassName.ToString()))
3041   Возвращает nullptr
3044 Объявляет — UClass* NetObjectFilterConfigClass = nullptr;
3045 Если (!FilterDefinition.ConfigClassName.IsNone())
3047   Записывает в NetObjectFilterConfigClass значение Cast<UClass>(StaticFindObject(UClass::StaticClass(), ClassOuter, ToCStr(FilterDefinition.ConfigClassName.ToString()), EFindObjectFlags::ExactClass))
3048   Если (NetObjectFilterConfigClass == nullptr || !NetObjectFilterConfigClass->IsChildOf(UNetObjectFilterConfig::StaticClass()))
3050     Вызывает ensureMsgf(false, TEXT("NetObjectFilterConfig class is not a NetObjectFilterConfig or could not be found: %s"), ToCStr(FilterDefinition.ConfigClassName.ToString()))
3051     Возвращает nullptr
3055 Объявляет — FFilterInfo& Info = DynamicFilterInfos.Emplace_GetRef();
3056 Записывает в Info.Filter значение TStrongObjectPtr<UNetObjectFilter>(NewObject<UNetObjectFilter>(GetTransientPackage(), NetObjectFilterClass, MakeUniqueObjectName(nullptr, NetObjectFilterClass, FilterDefinition.FilterName)))
3057 Вызывает check(Info.Filter.IsValid())
3058 Записывает в Info.Name значение FilterDefinition.FilterName
3059 Записывает в Info.ObjectCount значение 0
3061 Вызывает Info.Filter->Init(GetFilterInitParams(NetObjectFilterConfigClass))
3063 Записывает в bHasDynamicFilters значение true
3064 Записывает в bHasDynamicFiltersWithUpdateTrait значение bHasDynamicFiltersWithUpdateTrait || Info.Filter->HasFilterTrait(ENetFilterTraits::NeedsUpdate)
3066 Вызывает ValidConnections.ForAllSetBits([&Filter = *Info.Filter](const uint32 ConnectionId) { Filter.AddConnection(ConnectionId); })
3068 Возвращает Info.Filter.Get()
```

<a id="sym-1489616"></a>

## UE::Net::Private::FReplicationFiltering::CreateFilter::__anon035e7e741f02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3026 · function

```
UE::Net::Private::FReplicationFiltering::CreateFilter::__anon035e7e741f02(const FFilterInfo& Info)
```

Лямбда AST · строки 3026–3026

```
3026 Захват лямбды — [&Name = FilterDefinition.FilterName]
3026 Возвращает Info.Name == Name
```

<a id="sym-1489617"></a>

## UE::Net::Private::FReplicationFiltering::CreateFilter::__anon035e7e742002

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3066 · function

```
UE::Net::Private::FReplicationFiltering::CreateFilter::__anon035e7e742002(const uint32 ConnectionId)
```

Лямбда AST · строки 3066–3066

```
3066 Захват лямбды — [&Filter = *Info.Filter]
3066 Вызывает Filter.AddConnection(ConnectionId)
```

<a id="sym-1489618"></a>

## UE::Net::Private::FReplicationFiltering::DestroyFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3071 · function

```
void UE::Net::Private::FReplicationFiltering::DestroyFilter(const FName Name)
```

AST с фрагментами · строки 3071–3123

```
3073 Перебор — for (FFilterInfo& FilterInfo : DynamicFilterInfos)
3075   Если (FilterInfo.Name != Name || !FilterInfo.Filter)
3077     Переходит к следующей итерации — continue;
3080   Вызывает UE_LOGF(LogIrisFiltering, Verbose, "Destroying filter \"%ls\"", *FilterInfo.Name.ToString())
3082   Объявляет — UNetObjectFilter& Filter = *FilterInfo.Filter;
3086   Объявляет — auto CloneBitArray = [](const FNetBitArrayView& View) -> FNetBitArray { FNetBitArray BitArray; BitArray.InitAndCopy(View); return BitArray; };
3094   Если (const FNetBitArray AssignedObjects = CloneBitArray(Filter.GetFilteredObjects()); AssignedObjects.IsAnyBitSet())
3097     Вызывает UE_LOG( LogIrisFiltering, Log, TEXT("Orphaning %" PRIu32 " objects assigned to filter %s at filter destruction"), AssignedObjects.CountSetBits(), *Filter.GetName())
3104     Вызывает AssignedObjects.ForAllSetBits( [this](uint32 ObjectIndex) { SetFilter(FInternalNetRefIndex(ObjectIndex), InvalidNetObjectFilterHandle, NAME_None); })
3111   Вызывает Filter.Deinit()
3115   Записывает в FilterInfo значение FFilterInfo{ .Filter = nullptr, .Name = NAME_None, .ObjectCount = 0, }
3121   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1489619"></a>

## UE::Net::Private::FReplicationFiltering::DestroyFilter::__anon035e7e742102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3087 · function

```
FNetBitArray UE::Net::Private::FReplicationFiltering::DestroyFilter::__anon035e7e742102(const FNetBitArrayView& View)
```

Лямбда AST · строки 3087–3091

```
3086 Захват лямбды — []
3088 Объявляет — FNetBitArray BitArray;
3089 Вызывает BitArray.InitAndCopy(View)
3090 Возвращает BitArray
```

<a id="sym-1489620"></a>

## UE::Net::Private::FReplicationFiltering::DestroyFilter::__anon035e7e742202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3106 · function

```
UE::Net::Private::FReplicationFiltering::DestroyFilter::__anon035e7e742202(uint32 ObjectIndex)
```

Лямбда AST · строки 3106–3108

```
3105 Захват лямбды — [this]
3107 Вызывает SetFilter(FInternalNetRefIndex(ObjectIndex), InvalidNetObjectFilterHandle, NAME_None)
```

<a id="sym-1489621"></a>

## UE::Net::Private::FReplicationFiltering::InitObjectScopeHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3125 · function

```
void UE::Net::Private::FReplicationFiltering::InitObjectScopeHysteresis()
```

AST · строки 3125–3128

```
3127 Записывает в HysteresisState.Mode значение Config->IsObjectScopeHysteresisEnabled() ? EHysteresisProcessingMode::Enabled : EHysteresisProcessingMode::Disabled
```

<a id="sym-1489622"></a>

## UE::Net::Private::FReplicationFiltering::IsValidDynamicFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3130 · function

```
bool UE::Net::Private::FReplicationFiltering::IsValidDynamicFilter(uint32 FilterIndex) const
```

AST · строки 3130–3135

```
3132 Возвращает FilterIndex != InvalidDynamicFilterIndex && FilterIndex < static_cast<uint32>(DynamicFilterInfos.Num()) && DynamicFilterInfos[FilterIndex].Filter != nullptr
```

<a id="sym-1489623"></a>

## UE::Net::Private::FReplicationFiltering::RemoveFromDynamicFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3137 · function

```
void UE::Net::Private::FReplicationFiltering::RemoveFromDynamicFilter(UE::Net::FInternalNetRefIndex ObjectIndex,uint32 FilterIndex)
```

AST · строки 3137–3157

```
3139 Вызывает UE_LOGF(LogIrisFiltering, Verbose, "RemoveFromDynamicFilter removing %ls from Dynamic Filter %ls", *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), *GetFilterName(FNetObjectFilterHandleUtil::MakeDynamicFilterHandle(ObjectIndexToDynamicFilterIndex[ObjectIndex])).ToString())
3142 Записывает в ObjectIndexToDynamicFilterIndex[ObjectIndex] значение InvalidDynamicFilterIndex
3143 Объявляет — FNetObjectFilteringInfo& NetObjectFilteringInfo = NetObjectFilteringInfos[ObjectIndex];
3144 Если (IsValidDynamicFilter(FilterIndex))
3146   Объявляет — FFilterInfo& FilterInfo = DynamicFilterInfos[FilterIndex];
3147   Операция — --FilterInfo.ObjectCount
3148   Вызывает FilterInfo.Filter->GetFilteredObjects().ClearBit(ObjectIndex)
3149   Вызывает FilterInfo.Filter->RemoveObject(ObjectIndex, NetObjectFilteringInfo)
3152 Вызывает DynamicFilterEnabledObjects.ClearBit(ObjectIndex)
3153 Вызывает ObjectsRequiringDynamicFilterUpdate.SetBit(ObjectIndex)
3156 Вызывает HysteresisState.ClearFromHysteresis(ObjectIndex)
```

<a id="sym-1489624"></a>

## UE::Net::Private::FReplicationFiltering::GetNetObjectFilteringInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3160 · function

```
TArrayView<FNetObjectFilteringInfo> UE::Net::Private::FReplicationFiltering::GetNetObjectFilteringInfos()
```

Возвращает результат MakeArrayView с аргументами NetObjectFilteringInfos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3160–3163

```
3162 Возвращает MakeArrayView(NetObjectFilteringInfos)
```

<a id="sym-1489625"></a>

## UE::Net::Private::FReplicationFiltering::PrintFilterObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3165 · function

```
FString UE::Net::Private::FReplicationFiltering::PrintFilterObjectInfo(FInternalNetRefIndex ObjectIndex,uint32 ConnectionId) const
```

AST · строки 3165–3260

```
3169 Объявляет — TStringBuilder<512> PrintBuilder;
3171 Если (ValidConnections.IsBitSet(ConnectionId))
3173   Если (HasOwnerFilter(ObjectIndex))
3175     Объявляет — const uint32 OwningConnection = ObjectIndexToOwningConnection[ObjectIndex];
3176     Объявляет — const bool bIsOwner = (ConnectionId == OwningConnection);
3178     Вызывает PrintBuilder.Appendf(TEXT("\r\t OwnerFilter to connectionId:%u | %s"), ConnectionId, bIsOwner?TEXT("relevant"):TEXT("not relevant"))
3181   Объявляет — const FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
3183   Объявляет — const TArrayView<const FNetObjectGroupHandle::FGroupIndexType> GroupIndexes = Groups->GetGroupIndexesOfNetObject(ObjectIndex);
3186   Объявляет — const FNetBitArray& GroupExcludedObjects = ConnectionInfo.GroupExcludedObjects;
3189   Если (GroupExcludedObjects.IsBitSet(ObjectIndex))
3191     Вызывает PrintBuilder.Append(TEXT("\r\t ExclusionGroups:"))
3192     Перебор — for (const FNetObjectGroupHandle::FGroupIndexType GroupIndex : GroupIndexes)
3194       Если (ExclusionFilterGroups.GetBit(GroupIndex))
3196         Объявляет — const FNetObjectGroup* Group = Groups->GetGroupFromIndex(GroupIndex);
3197         Вызывает check(Group)
3198         Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupIndex].ConnectionStateIndex);
3199         Вызывает check(ConnectionState)
3201         Объявляет — ENetFilterStatus FilterStatus = GetConnectionFilterStatus(*ConnectionState, ConnectionId);
3202         Если (FilterStatus == ENetFilterStatus::Disallow)
3204           Вызывает PrintBuilder.Appendf(TEXT(" | %s status: %s"), ToCStr(Group->GroupName.ToString()), LexToString(FilterStatus))
3211   Объявляет — const FNetBitArray& GroupIncludedObjects = ConnectionInfo.GroupIncludedObjects;
3214   Если (GroupIncludedObjects.IsBitSet(ObjectIndex))
3216     Вызывает PrintBuilder.Append(TEXT("\r\t InclusionGroups:"))
3217     Перебор — for (const FNetObjectGroupHandle::FGroupIndexType GroupIndex : GroupIndexes)
3219       Если (InclusionFilterGroups.GetBit(GroupIndex))
3221         Объявляет — const FNetObjectGroup* Group = Groups->GetGroupFromIndex(GroupIndex);
3222         Вызывает check(Group)
3223         Объявляет — const FPerObjectInfo* ConnectionState = GetPerObjectInfo(GroupInfos[GroupIndex].ConnectionStateIndex);
3224         Вызывает check(ConnectionState)
3226         Объявляет — ENetFilterStatus FilterStatus = GetConnectionFilterStatus(*ConnectionState, ConnectionId);
3227         Если (FilterStatus == ENetFilterStatus::Allow)
3229           Вызывает PrintBuilder.Appendf(TEXT(" | %s status: %s"), ToCStr(Group->GroupName.ToString()), LexToString(FilterStatus))
3236 Объявляет — const uint8 DynamicFilterIndex = ObjectIndexToDynamicFilterIndex[ObjectIndex];
3237 Если (!IsValidDynamicFilter(DynamicFilterIndex))
3239   Возвращает FString::Printf(TEXT("[NoDynamicFilter] %s"), PrintBuilder.ToString())
3242 Объявляет — const FFilterInfo& FilterInfo = DynamicFilterInfos[DynamicFilterIndex];
3244 Если (!FilterInfo.Filter->GetFilteredObjects().IsBitSet(ObjectIndex))
3246   Вызывает ensureMsgf(false, TEXT("Problem with Filter configs for %s.  DynamicIndex %u Filter %s but not in FilteredObjects list"), *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex), DynamicFilterIndex, *FilterInfo.Name.ToString())
3247   Возвращает FString::Printf(TEXT("[WrongFilter Setting!] %s"), PrintBuilder.ToString())
3250 Объявляет — UNetObjectFilter::FDebugInfoParams DebugParams;
3251 Записывает в DebugParams.FilterName значение FilterInfo.Name
3252 Записывает в DebugParams.FilteringInfos значение MakeArrayView(NetObjectFilteringInfos)
3253 Записывает в DebugParams.ConnectionId значение ConnectionId
3254 Записывает в DebugParams.View значение Connections->GetReplicationView(ConnectionId)
3256 Возвращает FString::Printf(TEXT("[DynamicFilter]: %s (%s)\r\t %s%s"), *FilterInfo.Name.ToString(), *FilterInfo.Filter->GetClass()->GetName(), *FilterInfo.Filter->PrintDebugInfoForObject(DebugParams, ObjectIndex), PrintBuilder.ToString())
```

<a id="sym-1489626"></a>

## UE::Net::Private::FReplicationFiltering::BuildObjectsInFilterList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3262 · function

```
void UE::Net::Private::FReplicationFiltering::BuildObjectsInFilterList(FNetBitArrayView OutObjectsInFilter,FName FilterName) const
```

AST · строки 3262–3275

```
3264 Перебор — for (const FFilterInfo& FilterInfo : DynamicFilterInfos)
3266   Если (FilterInfo.Name == FilterName)
3268     Если (FilterInfo.Filter)
3270       Вызывает OutObjectsInFilter.Copy(FilterInfo.Filter->GetFilteredObjects())
3272     Завершает вызов без значения
```

<a id="sym-1489627"></a>

## UE::Net::Private::FReplicationFiltering::PreUpdateObjectScopeHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3277 · function

```
void UE::Net::Private::FReplicationFiltering::PreUpdateObjectScopeHysteresis()
```

AST · строки 3277–3286

```
3279 Если (HysteresisState.Mode == EHysteresisProcessingMode::Enabled)
3281   Записывает в HysteresisState.ConnectionStartId значение (FrameIndex % Config->GetHysteresisUpdateConnectionThrottling())
3282   Записывает в HysteresisState.ConnectionIdStride значение Config->GetHysteresisUpdateConnectionThrottling()
3285 Вызывает ClearObjectsFromHysteresis()
```

<a id="sym-1489628"></a>

## UE::Net::Private::FReplicationFiltering::PostUpdateObjectScopeHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3288 · function

```
void UE::Net::Private::FReplicationFiltering::PostUpdateObjectScopeHysteresis()
```

AST · строки 3288–3293

```
3290 Записывает в HysteresisState.ObjectsToClearCount значение 0
3291 Вызывает HysteresisState.ObjectsToClear.ClearAllBits()
3292 Вызывает HysteresisState.ObjectsExemptFromHysteresis.ClearAllBits()
```

<a id="sym-1489629"></a>

## UE::Net::Private::FReplicationFiltering::ClearObjectsFromHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3295 · function

```
void UE::Net::Private::FReplicationFiltering::ClearObjectsFromHysteresis()
```

AST · строки 3295–3310

```
3297 Если (!HysteresisState.ObjectsToClearCount)
3299   Завершает вызов без значения
3302 Вызывает IRIS_PROFILER_SCOPE(FObjectScopeHysteresisUpdater_ClearObjectsFromHysteresis)
3305 Вызывает ValidConnections.ForAllSetBits([this](uint32 ConnectionId) { FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnectionId]; ConnectionInfo.HysteresisUpdater.RemoveHysteresis(MakeNetBitArrayView(this->HysteresisState.ObjectsToClear)); })
```

<a id="sym-1489630"></a>

## UE::Net::Private::FReplicationFiltering::ClearObjectsFromHysteresis::__anon035e7e742302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3306 · function

```
UE::Net::Private::FReplicationFiltering::ClearObjectsFromHysteresis::__anon035e7e742302(uint32 ConnectionId)
```

Лямбда AST · строки 3306–3309

```
3305 Захват лямбды — [this]
3307 Объявляет — FPerConnectionInfo& ConnectionInfo = this->ConnectionInfos[ConnectionId];
3308 Вызывает ConnectionInfo.HysteresisUpdater.RemoveHysteresis(MakeNetBitArrayView(this->HysteresisState.ObjectsToClear))
```

<a id="sym-1489631"></a>

## UE::Net::Private::FReplicationFiltering::GetObjectScopeHysteresisFrameCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3312 · function

```
uint8 UE::Net::Private::FReplicationFiltering::GetObjectScopeHysteresisFrameCount(FName ProfileName) const
```

AST · строки 3312–3320

```
3314 Если (const FObjectScopeHysteresisProfile* Profile = Config->GetHysteresisProfiles().FindByKey(ProfileName))
3316   Возвращает Profile->HysteresisFrameCount
3319 Возвращает Config->GetDefaultHysteresisFrameCount()
```

<a id="sym-1489632"></a>

## UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3322 · function

```
bool UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject(FNetBitArrayView Objects) const
```

AST · строки 3322–3347

```
3324 Объявляет — bool bReturnValue = false;
3325 Вызывает Objects.ForAllSetBits([this, &Objects, &bReturnValue](uint32 ObjectIndex) { const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = this->NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex); if (ReplicatedObjectData.SubObjectRootIndex != InvalidInternalNetRefIndex) { if (!Objects.GetBit(ReplicatedObjectData.SubObjectRootIndex)) { bReturnValue = true; ensureMsgf(Objects.GetBit(ReplicatedObjectData.SubObjectRootIndex), TEXT("Root index %u is not in scope for subobject %u"), ReplicatedObjectData.SubObjectRootIndex, ObjectIndex); } } if (ReplicatedObjectData.SubObjectParentIndex != InvalidInternalNetRefIndex) { if (!Objects.GetBit(ReplicatedObjectData.SubObjectParentIndex)) { bReturnValue = true; ensureMsgf(Objects.GetBit(ReplicatedObjectData.SubObjectParentIndex), TEXT("Parent index %u is not in scope for subobject %u"), ReplicatedObjectData.SubObjectParentIndex, ObjectIndex); } } })
3346 Возвращает bReturnValue
```

<a id="sym-1489633"></a>

## UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject::__anon035e7e742402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3326 · function

```
UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject::__anon035e7e742402(uint32 ObjectIndex)
```

Лямбда AST · строки 3326–3344

```
3325 Захват лямбды — [this, &Objects, &bReturnValue]
3327 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ReplicatedObjectData = this->NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
3328 Если (ReplicatedObjectData.SubObjectRootIndex != InvalidInternalNetRefIndex)
3330   Если (!Objects.GetBit(ReplicatedObjectData.SubObjectRootIndex))
3332     Записывает в bReturnValue значение true
3333     Вызывает ensureMsgf(Objects.GetBit(ReplicatedObjectData.SubObjectRootIndex), TEXT("Root index %u is not in scope for subobject %u"), ReplicatedObjectData.SubObjectRootIndex, ObjectIndex)
3336 Если (ReplicatedObjectData.SubObjectParentIndex != InvalidInternalNetRefIndex)
3338   Если (!Objects.GetBit(ReplicatedObjectData.SubObjectParentIndex))
3340     Записывает в bReturnValue значение true
3341     Вызывает ensureMsgf(Objects.GetBit(ReplicatedObjectData.SubObjectParentIndex), TEXT("Parent index %u is not in scope for subobject %u"), ReplicatedObjectData.SubObjectParentIndex, ObjectIndex)
```

<a id="sym-1489634"></a>

## UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3349 · function

```
bool UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject(uint32 ConnectionId) const
```

AST · строки 3349–3363

```
3351 Объявляет — const FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
3352 Если (!ensureMsgf(!HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfo.ObjectsInScope)), TEXT("ObjectsInScope")))
3354   Вызывает ensureMsgf(!HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfo.GroupIncludedObjects)), TEXT("IncludedObjects"))
3355   Вызывает ensureMsgf(!HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfo.GroupExcludedObjects)), TEXT("ExcludedObjects"))
3356   Вызывает ensureMsgf(!HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfo.ObjectsInScopeBeforeDynamicFiltering)), TEXT("BeforeDynamic"))
3357   Вызывает ensureMsgf(!HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfo.ConnectionFilteredObjects)), TEXT("ConnectionFiltered"))
3358   Вызывает ensureMsgf(!HasSubObjectInScopeWithFilteredOutRootObject(MakeNetBitArrayView(ConnectionInfo.DynamicFilteredOutObjectsHysteresisAdjusted)), TEXT("DynamicFilteredOutObjectsHysteresisAdjusted"))
3359   Возвращает true
3362 Возвращает false
```

<a id="sym-1489635"></a>

## UE::Net::Private::FReplicationFiltering::GetFilterInitParams

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3365 · function

```
FNetObjectFilterInitParams UE::Net::Private::FReplicationFiltering::GetFilterInitParams(UClass * ConfigClass) const
```

AST · строки 3365–3374

```
3367 Возвращает FNetObjectFilterInitParams{ .ReplicationSystem = ReplicationSystem, .Config = ConfigClass ? NewObject<UNetObjectFilterConfig>(GetTransientPackage(), ConfigClass) : nullptr, .AbsoluteMaxNetObjectCount = NetRefHandleManager->GetMaxActiveObjectCount(), .CurrentMaxInternalIndex = MaxInternalNetRefIndex, .MaxConnectionCount = Connections->GetMaxConnectionCount(), }
```

<a id="sym-1489636"></a>

## UE::Net::Private::FReplicationFiltering::FPerConnectionInfo::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3376 · function

```
void UE::Net::Private::FReplicationFiltering::FPerConnectionInfo::Deinit()
```

Границы Ctags · строки 3376–3388

```
3378 Вызывает ConnectionFilteredObjects.Empty()
3379 Вызывает GroupExcludedObjects.Empty()
3380 Вызывает ObjectsInScopeBeforeDynamicFiltering.Empty()
3381 Вызывает GroupIncludedObjects.Empty()
3382 Вызывает FilteredOutCreationDependents.Empty()
3383 Вызывает ObjectsInScope.Empty()
3384 Вызывает DynamicFilteredOutObjects.Empty()
3385 Вызывает InProgressDynamicFilteredOutObjects.Empty()
3386 Вызывает DynamicFilteredOutObjectsHysteresisAdjusted.Empty()
3387 Вызывает HysteresisUpdater.Deinit()
```

<a id="sym-1489637"></a>

## UE::Net::Private::FReplicationFiltering::FObjectScopeHysteresisState::ClearFromHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3393 · function

```
void UE::Net::Private::FReplicationFiltering::FObjectScopeHysteresisState::ClearFromHysteresis(FInternalNetRefIndex NetRefIndex)
```

Границы Ctags · строки 3393–3397

```
3395 Вызывает ObjectsToClear.SetBit(NetRefIndex)
3396 Операция — ++ObjectsToClearCount
```

<a id="sym-1489638"></a>

## UE::Net::Private::FNetObjectFilteringInfoAccessor::GetNetObjectFilteringInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3402 · function

```
TArrayView<FNetObjectFilteringInfo> UE::Net::Private::FNetObjectFilteringInfoAccessor::GetNetObjectFilteringInfos(UReplicationSystem * ReplicationSystem) const
```

AST · строки 3402–3410

```
3404 Если (ReplicationSystem)
3406   Возвращает ReplicationSystem->GetReplicationSystemInternal()->GetFiltering().GetNetObjectFilteringInfos()
3409 Возвращает TArrayView<FNetObjectFilteringInfo>()
```

<a id="sym-1489639"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::IsInvalidHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3415 · function

```
bool UE::Net::Private::FNetObjectFilterHandleUtil::IsInvalidHandle(FNetObjectFilterHandle Handle)
```

Результат определяет оператор == для левого операнда Handle и правого операнда InvalidNetObjectFilterHandle.

AST · строки 3415–3418

```
3417 Возвращает Handle == InvalidNetObjectFilterHandle
```

<a id="sym-1489640"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::IsDynamicFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3420 · function

```
bool UE::Net::Private::FNetObjectFilterHandleUtil::IsDynamicFilter(FNetObjectFilterHandle Handle)
```

AST · строки 3420–3423

```
3422 Возвращает (Handle & DynamicNetObjectFilterHandleFlag) != 0
```

<a id="sym-1489641"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::IsStaticFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3425 · function

```
bool UE::Net::Private::FNetObjectFilterHandleUtil::IsStaticFilter(FNetObjectFilterHandle Handle)
```

AST · строки 3425–3428

```
3427 Возвращает (Handle & DynamicNetObjectFilterHandleFlag) == 0
```

<a id="sym-1489642"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::MakeDynamicFilterHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3430 · function

```
FNetObjectFilterHandle UE::Net::Private::FNetObjectFilterHandleUtil::MakeDynamicFilterHandle(uint32 FilterIndex)
```

AST · строки 3430–3434

```
3432 Объявляет — const FNetObjectFilterHandle Handle = DynamicNetObjectFilterHandleFlag | FNetObjectFilterHandle(FilterIndex);
3433 Возвращает Handle
```

<a id="sym-1489643"></a>

## UE::Net::Private::FNetObjectFilterHandleUtil::GetDynamicFilterIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.cpp, строка 3436 · function

```
uint32 UE::Net::Private::FNetObjectFilterHandleUtil::GetDynamicFilterIndex(FNetObjectFilterHandle Handle)
```

AST · строки 3436–3439

```
3438 Возвращает (Handle & DynamicNetObjectFilterHandleFlag) ? (Handle & ~DynamicNetObjectFilterHandleFlag) : ~0U
```

<a id="sym-1489644"></a>

## UE::Net::Private::FNetObjectFilteringInfoAccessor::GetNetObjectFilteringInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 42 · prototype

```
TArrayView<FNetObjectFilteringInfo> UE::Net::Private::FNetObjectFilteringInfoAccessor::GetNetObjectFilteringInfos(UReplicationSystem * ReplicationSystem) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489638)

Комментарий исходника

```
Returns all the NetObjectFilteringInfos for the filtering system.
```

<a id="sym-1489645"></a>

## UE::Net::Private::FReplicationFiltering::FReplicationFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 63 · prototype

```
UE::Net::Private::FReplicationFiltering::FReplicationFiltering()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489508)

<a id="sym-1489646"></a>

## UE::Net::Private::FReplicationFiltering::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 65 · prototype

```
void UE::Net::Private::FReplicationFiltering::Init(FReplicationFilteringInitParams & Params)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489510)

<a id="sym-1489647"></a>

## UE::Net::Private::FReplicationFiltering::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 66 · prototype

```
void UE::Net::Private::FReplicationFiltering::Deinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489511)

<a id="sym-1489648"></a>

## UE::Net::Private::FReplicationFiltering::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 69 · prototype

```
void UE::Net::Private::FReplicationFiltering::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489513)

Комментарий исходника

```
Called when the maximum InternalNetRefIndex increased and we need to realloc our lists
```

<a id="sym-1489649"></a>

## UE::Net::Private::FReplicationFiltering::OnInternalNetRefIndicesFreed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 72 · prototype

```
void UE::Net::Private::FReplicationFiltering::OnInternalNetRefIndicesFreed(const TConstArrayView<FInternalNetRefIndex> & FreedIndices)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489515)

Комментарий исходника

```
Called when when one or more NetRefInternalIndices have been freed and can be re-assigned to new objects.
```

<a id="sym-1489650"></a>

## UE::Net::Private::FReplicationFiltering::Filter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 79 · prototype

```
void UE::Net::Private::FReplicationFiltering::Filter()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489516)

Комментарий исходника

```
Executes group, owner and connection filtering then any dynamic filters.
At the end any object that is not relevant to at least one connection will be removed from the scoped object list.
Exception to this rule are always relevant (e.g. non-filtered) objects.
```

<a id="sym-1489651"></a>

## UE::Net::Private::FReplicationFiltering::GetRelevantObjectsInScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 82 · function

```
const FNetBitArrayView UE::Net::Private::FReplicationFiltering::GetRelevantObjectsInScope(uint32 ConnectionId) const
```

Возвращает результат MakeNetBitArrayView с аргументами ConnectionInfos[ConnectionId].ObjectsInScope. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает MakeNetBitArrayView(ConnectionInfos[ConnectionId].ObjectsInScope)
```

<a id="sym-1489652"></a>

## UE::Net::Private::FReplicationFiltering::GetGroupFilteredOutObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 87 · function

```
const FNetBitArrayView UE::Net::Private::FReplicationFiltering::GetGroupFilteredOutObjects(uint32 ConnectionId) const
```

Возвращает результат MakeNetBitArrayView с аргументами ConnectionInfos[ConnectionId].GroupExcludedObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает MakeNetBitArrayView(ConnectionInfos[ConnectionId].GroupExcludedObjects)
```

<a id="sym-1489653"></a>

## UE::Net::Private::FReplicationFiltering::SetOwningConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 93 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetOwningConnection(FInternalNetRefIndex ObjectIndex,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489523)

Комментарий исходника

```
Who owns what
```

<a id="sym-1489654"></a>

## UE::Net::Private::FReplicationFiltering::GetOwningConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 94 · function

```
uint32 UE::Net::Private::FReplicationFiltering::GetOwningConnection(FInternalNetRefIndex ObjectIndex) const
```

AST · строки 94–94

```
94 Возвращает !bHasDirtyOwner ? ObjectIndexToOwningConnection[ObjectIndex] : GetOwningConnectionIfDirty(ObjectIndex)
```

<a id="sym-1489655"></a>

## UE::Net::Private::FReplicationFiltering::SetFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 102 · prototype

```
bool UE::Net::Private::FReplicationFiltering::SetFilter(FInternalNetRefIndex ObjectIndex,FNetObjectFilterHandle Filter,FName FilterConfigProfile)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489524)

Комментарий исходника

```
Setup an object to be filtered by the passed filter handle.
@param ObjectIndex The object that wants to be filtered
@param Filter The handle to the filter to add the object into
@param FilterConfigProfile Optional profile name that can be used to specialize the filter parameters
```

<a id="sym-1489656"></a>

## UE::Net::Private::FReplicationFiltering::IsUsingSpatialFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 108 · prototype

```
bool UE::Net::Private::FReplicationFiltering::IsUsingSpatialFilter(FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489527)

Комментарий исходника

```
Returns true if the object is part of a filter with the ENetFilterTraits::Spatial trait. 
Indicates that the object is location filtered.
```

<a id="sym-1489657"></a>

## UE::Net::Private::FReplicationFiltering::GetFilterHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 110 · prototype

```
FNetObjectFilterHandle UE::Net::Private::FReplicationFiltering::GetFilterHandle(const FName FilterName) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489528)

<a id="sym-1489658"></a>

## UE::Net::Private::FReplicationFiltering::GetFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 111 · prototype

```
UNetObjectFilter * UE::Net::Private::FReplicationFiltering::GetFilter(const FName FilterName) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489529)

<a id="sym-1489659"></a>

## UE::Net::Private::FReplicationFiltering::GetFilterName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 114 · prototype

```
FName UE::Net::Private::FReplicationFiltering::GetFilterName(FNetObjectFilterHandle Filter) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489530)

Комментарий исходника

```
Returns the name of the Filter represented by the handle.
```

<a id="sym-1489660"></a>

## UE::Net::Private::FReplicationFiltering::CreateFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 120 · prototype

```
TWeakObjectPtr<UNetObjectFilter> UE::Net::Private::FReplicationFiltering::CreateFilter(const FNetObjectFilterDefinition & Definition)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489615)

Комментарий исходника

```
Create a filter at runtime.
@see UReplicationSystem::CreateFilter().
```

<a id="sym-1489661"></a>

## UE::Net::Private::FReplicationFiltering::DestroyFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 126 · prototype

```
void UE::Net::Private::FReplicationFiltering::DestroyFilter(const FName FilterName)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489618)

Комментарий исходника

```
Destroy a filter.
@see UReplicationSystem::DestroyFilter().
```

<a id="sym-1489662"></a>

## UE::Net::Private::FReplicationFiltering::BuildAlwaysRelevantList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 129 · prototype

```
void UE::Net::Private::FReplicationFiltering::BuildAlwaysRelevantList(FNetBitArrayView OutAlwaysRelevantList,const FNetBitArrayView ScopeList) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489521)

Комментарий исходника

```
Fill the passed in list with root objects considered always relevant
```

<a id="sym-1489663"></a>

## UE::Net::Private::FReplicationFiltering::BuildObjectsInFilterList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 132 · prototype

```
void UE::Net::Private::FReplicationFiltering::BuildObjectsInFilterList(FNetBitArrayView OutObjectsInFilter,FName FilterName) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489626)

Комментарий исходника

```
Fill the passed in list with objects affected by a given filter
```

<a id="sym-1489664"></a>

## UE::Net::Private::FReplicationFiltering::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 135 · prototype

```
void UE::Net::Private::FReplicationFiltering::AddConnection(uint32 ConnectionId,ENetConnectionTraits NetConnectionTraits)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489531)

Комментарий исходника

```
Connection handling
```

<a id="sym-1489665"></a>

## UE::Net::Private::FReplicationFiltering::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 136 · prototype

```
void UE::Net::Private::FReplicationFiltering::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489532)

<a id="sym-1489666"></a>

## UE::Net::Private::FReplicationFiltering::AddExclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 139 · prototype

```
bool UE::Net::Private::FReplicationFiltering::AddExclusionFilterGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489581)

Комментарий исходника

```
Group based filtering
```

<a id="sym-1489667"></a>

## UE::Net::Private::FReplicationFiltering::AddInclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 140 · prototype

```
bool UE::Net::Private::FReplicationFiltering::AddInclusionFilterGroup(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489582)

<a id="sym-1489668"></a>

## UE::Net::Private::FReplicationFiltering::RemoveGroupFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 142 · prototype

```
void UE::Net::Private::FReplicationFiltering::RemoveGroupFilter(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489583)

<a id="sym-1489669"></a>

## UE::Net::Private::FReplicationFiltering::IsExclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 143 · function

```
bool UE::Net::Private::FReplicationFiltering::IsExclusionFilterGroup(FNetObjectGroupHandle GroupHandle) const
```

AST · строки 143–143

```
143 Возвращает GroupHandle.IsValid() && ExclusionFilterGroups.GetBit(GroupHandle.GetGroupIndex())
```

<a id="sym-1489670"></a>

## UE::Net::Private::FReplicationFiltering::IsInclusionFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 144 · function

```
bool UE::Net::Private::FReplicationFiltering::IsInclusionFilterGroup(FNetObjectGroupHandle GroupHandle) const
```

AST · строки 144–144

```
144 Возвращает GroupHandle.IsValid() && InclusionFilterGroups.GetBit(GroupHandle.GetGroupIndex())
```

<a id="sym-1489671"></a>

## UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 146 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489585)

<a id="sym-1489672"></a>

## UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 147 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,const FNetBitArrayView & ConnectionsBitArray,ENetFilterStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489586)

<a id="sym-1489673"></a>

## UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 148 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489587)

<a id="sym-1489674"></a>

## UE::Net::Private::FReplicationFiltering::GetGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 149 · prototype

```
bool UE::Net::Private::FReplicationFiltering::GetGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,ENetFilterStatus & OutReplicationStatus) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489597)

<a id="sym-1489675"></a>

## UE::Net::Private::FReplicationFiltering::NotifyObjectAddedToGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 151 · prototype

```
void UE::Net::Private::FReplicationFiltering::NotifyObjectAddedToGroup(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489598)

<a id="sym-1489676"></a>

## UE::Net::Private::FReplicationFiltering::NotifyObjectRemovedFromGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 152 · prototype

```
void UE::Net::Private::FReplicationFiltering::NotifyObjectRemovedFromGroup(FNetObjectGroupHandle GroupHandle,FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489599)

<a id="sym-1489677"></a>

## UE::Net::Private::FReplicationFiltering::NotifyAddedDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 154 · prototype

```
void UE::Net::Private::FReplicationFiltering::NotifyAddedDependentObject(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489602)

<a id="sym-1489678"></a>

## UE::Net::Private::FReplicationFiltering::NotifyRemovedDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 155 · prototype

```
void UE::Net::Private::FReplicationFiltering::NotifyRemovedDependentObject(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489603)

<a id="sym-1489679"></a>

## UE::Net::Private::FReplicationFiltering::AddSubObjectFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 158 · prototype

```
void UE::Net::Private::FReplicationFiltering::AddSubObjectFilter(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489575)

Комментарий исходника

```
SubObjectFilter status
```

<a id="sym-1489680"></a>

## UE::Net::Private::FReplicationFiltering::RemoveSubObjectFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 159 · prototype

```
void UE::Net::Private::FReplicationFiltering::RemoveSubObjectFilter(FNetObjectGroupHandle GroupHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489576)

<a id="sym-1489681"></a>

## UE::Net::Private::FReplicationFiltering::IsSubObjectFilterGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 160 · function

```
bool UE::Net::Private::FReplicationFiltering::IsSubObjectFilterGroup(FNetObjectGroupHandle GroupHandle) const
```

AST · строки 160–160

```
160 Возвращает GroupHandle.IsValid() && SubObjectFilterGroups.GetBit(GroupHandle.GetGroupIndex())
```

<a id="sym-1489682"></a>

## UE::Net::Private::FReplicationFiltering::SetSubObjectFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 162 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetSubObjectFilterStatus(FNetObjectGroupHandle GroupHandle,FConnectionHandle ConnectionHandle,ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489579)

<a id="sym-1489683"></a>

## UE::Net::Private::FReplicationFiltering::GetSubObjectFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 163 · prototype

```
bool UE::Net::Private::FReplicationFiltering::GetSubObjectFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ParentConnectionId,ENetFilterStatus & OutReplicationStatus) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489580)

<a id="sym-1489684"></a>

## UE::Net::Private::FReplicationFiltering::PrintFilterObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 166 · prototype

```
FString UE::Net::Private::FReplicationFiltering::PrintFilterObjectInfo(FInternalNetRefIndex ObjectIndex,uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489625)

Комментарий исходника

```
Print the filter information we have regarding the passed ObjectIndex and his relation to the passed Connection
```

<a id="sym-1489685"></a>

## UE::Net::Private::FReplicationFiltering::FPerConnectionInfo::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 171 · prototype

```
void UE::Net::Private::FReplicationFiltering::FPerConnectionInfo::Deinit()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489636)

<a id="sym-1489686"></a>

## UE::Net::Private::FReplicationFiltering::FFilterInfo::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 220 · function

```
bool UE::Net::Private::FReplicationFiltering::FFilterInfo::IsValid() const
```

Результат определяет оператор != для левого операнда Filter и правого операнда nullptr.

AST · строки 220–220

```
220 Возвращает Filter != nullptr
```

<a id="sym-1489687"></a>

## UE::Net::Private::FReplicationFiltering::FFilterInfo::operator bool

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 221 · function

```
UE::Net::Private::FReplicationFiltering::FFilterInfo::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 221–221

```
221 Возвращает IsValid()
```

<a id="sym-1489688"></a>

## UE::Net::Private::FReplicationFiltering::StaticChecks

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 233 · prototype

```
void UE::Net::Private::FReplicationFiltering::StaticChecks()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489509)

<a id="sym-1489689"></a>

## UE::Net::Private::FReplicationFiltering::InitFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 235 · prototype

```
void UE::Net::Private::FReplicationFiltering::InitFilters()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489614)

<a id="sym-1489690"></a>

## UE::Net::Private::FReplicationFiltering::InitObjectScopeHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 236 · prototype

```
void UE::Net::Private::FReplicationFiltering::InitObjectScopeHysteresis()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489621)

<a id="sym-1489691"></a>

## UE::Net::Private::FReplicationFiltering::SetNetObjectListsSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 238 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetNetObjectListsSize(FInternalNetRefIndex MaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489512)

<a id="sym-1489692"></a>

## UE::Net::Private::FReplicationFiltering::SetPerConnectionListsSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 239 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetPerConnectionListsSize(FPerConnectionInfo & ConnectionInfo,FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489542)

<a id="sym-1489693"></a>

## UE::Net::Private::FReplicationFiltering::InitNewConnections

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 241 · prototype

```
void UE::Net::Private::FReplicationFiltering::InitNewConnections()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489534)

<a id="sym-1489694"></a>

## UE::Net::Private::FReplicationFiltering::ResetRemovedConnections

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 242 · prototype

```
void UE::Net::Private::FReplicationFiltering::ResetRemovedConnections()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489540)

<a id="sym-1489695"></a>

## UE::Net::Private::FReplicationFiltering::UpdateObjectsInScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 243 · prototype

```
void UE::Net::Private::FReplicationFiltering::UpdateObjectsInScope()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489543)

<a id="sym-1489696"></a>

## UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 244 · prototype

```
void UE::Net::Private::FReplicationFiltering::UpdateOwnerFiltering()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489545)

<a id="sym-1489697"></a>

## UE::Net::Private::FReplicationFiltering::UpdateGroupExclusionFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 245 · prototype

```
void UE::Net::Private::FReplicationFiltering::UpdateGroupExclusionFiltering()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489549)

<a id="sym-1489698"></a>

## UE::Net::Private::FReplicationFiltering::UpdateGroupInclusionFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 246 · prototype

```
void UE::Net::Private::FReplicationFiltering::UpdateGroupInclusionFiltering()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489552)

<a id="sym-1489699"></a>

## UE::Net::Private::FReplicationFiltering::UpdateSubObjectFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 247 · prototype

```
void UE::Net::Private::FReplicationFiltering::UpdateSubObjectFilters()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489577)

<a id="sym-1489700"></a>

## UE::Net::Private::FReplicationFiltering::UpdateDynamicFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 249 · prototype

```
void UE::Net::Private::FReplicationFiltering::UpdateDynamicFilters()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489522)

<a id="sym-1489701"></a>

## UE::Net::Private::FReplicationFiltering::PreUpdateDynamicFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 250 · prototype

```
void UE::Net::Private::FReplicationFiltering::PreUpdateDynamicFiltering()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489555)

<a id="sym-1489702"></a>

## UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 251 · prototype

```
void UE::Net::Private::FReplicationFiltering::UpdateDynamicFiltering()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489560)

<a id="sym-1489703"></a>

## UE::Net::Private::FReplicationFiltering::PostUpdateDynamicFiltering

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 252 · prototype

```
void UE::Net::Private::FReplicationFiltering::PostUpdateDynamicFiltering()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489565)

<a id="sym-1489704"></a>

## UE::Net::Private::FReplicationFiltering::PreUpdateObjectScopeHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 254 · prototype

```
void UE::Net::Private::FReplicationFiltering::PreUpdateObjectScopeHysteresis()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489627)

<a id="sym-1489705"></a>

## UE::Net::Private::FReplicationFiltering::PostUpdateObjectScopeHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 255 · prototype

```
void UE::Net::Private::FReplicationFiltering::PostUpdateObjectScopeHysteresis()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489628)

<a id="sym-1489706"></a>

## UE::Net::Private::FReplicationFiltering::ClearObjectsFromHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 256 · prototype

```
void UE::Net::Private::FReplicationFiltering::ClearObjectsFromHysteresis()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489629)

<a id="sym-1489707"></a>

## UE::Net::Private::FReplicationFiltering::FilterNonRelevantObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 259 · prototype

```
void UE::Net::Private::FReplicationFiltering::FilterNonRelevantObjects()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489518)

Комментарий исходника

```
Build the list of always relevant objects + objects that are currently relevant to at least one connection.
```

<a id="sym-1489708"></a>

## UE::Net::Private::FReplicationFiltering::HasDynamicFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 261 · prototype

```
bool UE::Net::Private::FReplicationFiltering::HasDynamicFilters() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489749)

<a id="sym-1489709"></a>

## UE::Net::Private::FReplicationFiltering::FilterOutCreationDependents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 264 · prototype

```
void UE::Net::Private::FReplicationFiltering::FilterOutCreationDependents(uint32 ParentIndex,FPerConnectionInfo & ConnectionInfo,const FNetBitArrayView ObjectsWithCreationDependents) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489556)

Комментарий исходника

```
Mark creation dependents as filtered out. This may only be called from within the creation dependency update.
```

<a id="sym-1489710"></a>

## UE::Net::Private::FReplicationFiltering::FilterInCreationDependents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 266 · prototype

```
void UE::Net::Private::FReplicationFiltering::FilterInCreationDependents(uint32 ParentIndex,FPerConnectionInfo & ConnectionInfo,const FNetBitArrayView ObjectsWithCreationDependents) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489557)

Комментарий исходника

```
Mark creation dependents as filtered in if none of their ancestors are filtered out. This may only be called from within the creation dependency update.
```

<a id="sym-1489711"></a>

## UE::Net::Private::FReplicationFiltering::RefreshCreationDependencyFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 268 · prototype

```
void UE::Net::Private::FReplicationFiltering::RefreshCreationDependencyFilterStatus(uint32 ObjectIndex,FPerConnectionInfo & ConnectionInfo,const FNetBitArrayView ObjectsWithCreationDependents) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489558)

Комментарий исходника

```
Reevaluate the filter status of an object based on creation dependencies. This may only be called from within the creation dependency update.
```

<a id="sym-1489712"></a>

## UE::Net::Private::FReplicationFiltering::UpdateCreationDependentParent

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 270 · prototype

```
void UE::Net::Private::FReplicationFiltering::UpdateCreationDependentParent(uint32 ChildIndex,const FNetBitArrayView ObjectsWithCreationDependencies,FNetBitArrayView OutConnectionObjectsInScope,FNetBitArrayView ProcessedObjects,bool bIsRecursive) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489559)

<a id="sym-1489713"></a>

## UE::Net::Private::FReplicationFiltering::ClearGroupExclusionFilterEffectsForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 273 · prototype

```
bool UE::Net::Private::FReplicationFiltering::ClearGroupExclusionFilterEffectsForObject(uint32 ObjectIndex,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489590)

Комментарий исходника

```
Helper to update and reset group exclusion filter effects if objects are removed from a filter or after a filter status change, returns true if the group filter was changed
```

<a id="sym-1489714"></a>

## UE::Net::Private::FReplicationFiltering::ClearGroupInclusionFilterEffectsForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 275 · prototype

```
bool UE::Net::Private::FReplicationFiltering::ClearGroupInclusionFilterEffectsForObject(uint32 ObjectIndex,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489592)

Комментарий исходника

```
Helper to update and reset group inclusion filter effects if objects are removed from a filter or after a filter status change, returns true if the group filter was changed
```

<a id="sym-1489715"></a>

## UE::Net::Private::FReplicationFiltering::HasOwnerFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 276 · prototype

```
bool UE::Net::Private::FReplicationFiltering::HasOwnerFilter(uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489568)

<a id="sym-1489716"></a>

## UE::Net::Private::FReplicationFiltering::AllocPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 278 · prototype

```
PerObjectInfoIndexType UE::Net::Private::FReplicationFiltering::AllocPerObjectInfo()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489569)

<a id="sym-1489717"></a>

## UE::Net::Private::FReplicationFiltering::FreePerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 279 · prototype

```
void UE::Net::Private::FReplicationFiltering::FreePerObjectInfo(PerObjectInfoIndexType Index)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489570)

<a id="sym-1489718"></a>

## UE::Net::Private::FReplicationFiltering::AllocPerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 281 · prototype

```
FPerObjectInfo * UE::Net::Private::FReplicationFiltering::AllocPerObjectInfoForObject(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489571)

<a id="sym-1489719"></a>

## UE::Net::Private::FReplicationFiltering::FreePerObjectInfoForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 282 · prototype

```
void UE::Net::Private::FReplicationFiltering::FreePerObjectInfoForObject(uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489572)

<a id="sym-1489720"></a>

## UE::Net::Private::FReplicationFiltering::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 284 · prototype

```
FPerObjectInfo * UE::Net::Private::FReplicationFiltering::GetPerObjectInfo(PerObjectInfoIndexType Index)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489573)

<a id="sym-1489721"></a>

## UE::Net::Private::FReplicationFiltering::GetPerObjectInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 285 · prototype

```
const FPerObjectInfo * UE::Net::Private::FReplicationFiltering::GetPerObjectInfo(PerObjectInfoIndexType Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1489722"></a>

## UE::Net::Private::FReplicationFiltering::SetPerObjectInfoFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 287 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetPerObjectInfoFilterStatus(FPerObjectInfo & ObjectInfo,ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489609)

<a id="sym-1489723"></a>

## UE::Net::Private::FReplicationFiltering::CreatePerSubObjectGroupFilterInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 290 · prototype

```
FPerSubObjectFilterGroupInfo & UE::Net::Private::FReplicationFiltering::CreatePerSubObjectGroupFilterInfo(FNetObjectGroupHandle::FGroupIndexType GroupIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489610)

Комментарий исходника

```
SubObjectGroup filtering support
```

<a id="sym-1489724"></a>

## UE::Net::Private::FReplicationFiltering::DestroyPerSubObjectGroupFilterInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 291 · prototype

```
void UE::Net::Private::FReplicationFiltering::DestroyPerSubObjectGroupFilterInfo(FNetObjectGroupHandle::FGroupIndexType GroupIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489611)

<a id="sym-1489725"></a>

## UE::Net::Private::FReplicationFiltering::GetPerSubObjectFilterGroupInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 292 · prototype

```
FPerSubObjectFilterGroupInfo * UE::Net::Private::FReplicationFiltering::GetPerSubObjectFilterGroupInfo(FNetObjectGroupHandle::FGroupIndexType GroupIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489612)

<a id="sym-1489726"></a>

## UE::Net::Private::FReplicationFiltering::GetPerSubObjectFilterGroupInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 293 · prototype

```
const FPerSubObjectFilterGroupInfo * UE::Net::Private::FReplicationFiltering::GetPerSubObjectFilterGroupInfo(FNetObjectGroupHandle::FGroupIndexType GroupIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1489727"></a>

## UE::Net::Private::FReplicationFiltering::GetDependentObjectFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 295 · prototype

```
ENetFilterStatus UE::Net::Private::FReplicationFiltering::GetDependentObjectFilterStatus(uint32 ConnectionId,FInternalNetRefIndex ObjectIndex,TSet<FInternalNetRefIndex> & Visited)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489604)

<a id="sym-1489728"></a>

## UE::Net::Private::FReplicationFiltering::GetConnectionFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 296 · prototype

```
ENetFilterStatus UE::Net::Private::FReplicationFiltering::GetConnectionFilterStatus(const FPerObjectInfo & ObjectInfo,uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489605)

<a id="sym-1489729"></a>

## UE::Net::Private::FReplicationFiltering::IsAnyConnectionFilterStatusAllowed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 297 · prototype

```
bool UE::Net::Private::FReplicationFiltering::IsAnyConnectionFilterStatusAllowed(const FPerObjectInfo & ObjectInfo) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489606)

<a id="sym-1489730"></a>

## UE::Net::Private::FReplicationFiltering::IsAnyConnectionFilterStatusDisallowed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 298 · prototype

```
bool UE::Net::Private::FReplicationFiltering::IsAnyConnectionFilterStatusDisallowed(const FPerObjectInfo & ObjectInfo) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489607)

<a id="sym-1489731"></a>

## UE::Net::Private::FReplicationFiltering::SetConnectionFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 299 · prototype

```
void UE::Net::Private::FReplicationFiltering::SetConnectionFilterStatus(FPerObjectInfo & ObjectInfo,uint32 ConnectionId,ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489608)

<a id="sym-1489732"></a>

## UE::Net::Private::FReplicationFiltering::IsExcludedByAnyGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 301 · prototype

```
bool UE::Net::Private::FReplicationFiltering::IsExcludedByAnyGroup(uint32 ObjectInternalIndex,uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489588)

Комментарий исходника

```
Returns true if object is filtered out by any exclusion group.
```

<a id="sym-1489733"></a>

## UE::Net::Private::FReplicationFiltering::IsIncludedByAnyGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 303 · prototype

```
bool UE::Net::Private::FReplicationFiltering::IsIncludedByAnyGroup(uint32 ObjectInternalIndex,uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489589)

Комментарий исходника

```
Returns true if object is allowed to replicate by any inclusion group.
```

<a id="sym-1489734"></a>

## UE::Net::Private::FReplicationFiltering::InternalSetExclusionGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 304 · prototype

```
void UE::Net::Private::FReplicationFiltering::InternalSetExclusionGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489593)

<a id="sym-1489735"></a>

## UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 305 · prototype

```
void UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus(FNetObjectGroupHandle GroupHandle,ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489594)

<a id="sym-1489736"></a>

## UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 306 · prototype

```
void UE::Net::Private::FReplicationFiltering::InternalSetInclusionGroupFilterStatus(FNetObjectGroupHandle GroupHandle,uint32 ConnectionId,ENetFilterStatus ReplicationStatus)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489596)

<a id="sym-1489737"></a>

## UE::Net::Private::FReplicationFiltering::GetOwningConnectionIfDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 308 · prototype

```
uint32 UE::Net::Private::FReplicationFiltering::GetOwningConnectionIfDirty(uint32 ObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489544)

<a id="sym-1489738"></a>

## UE::Net::Private::FReplicationFiltering::IsValidDynamicFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 310 · prototype

```
bool UE::Net::Private::FReplicationFiltering::IsValidDynamicFilter(uint32 FilterIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489622)

<a id="sym-1489739"></a>

## UE::Net::Private::FReplicationFiltering::RemoveFromDynamicFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 311 · prototype

```
void UE::Net::Private::FReplicationFiltering::RemoveFromDynamicFilter(UE::Net::FInternalNetRefIndex ObjectIndex,uint32 FilterIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489623)

<a id="sym-1489740"></a>

## UE::Net::Private::FReplicationFiltering::NotifyFiltersOfDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 313 · prototype

```
void UE::Net::Private::FReplicationFiltering::NotifyFiltersOfDirtyObjects()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489566)

<a id="sym-1489741"></a>

## UE::Net::Private::FReplicationFiltering::BatchNotifyFiltersOfDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 314 · prototype

```
void UE::Net::Private::FReplicationFiltering::BatchNotifyFiltersOfDirtyObjects(FUpdateDirtyObjectsBatchHelper & BatchHelper,const UE::Net::FInternalNetRefIndex * ObjectIndices,uint32 ObjectCount)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489567)

<a id="sym-1489742"></a>

## UE::Net::Private::FReplicationFiltering::GetNetObjectFilteringInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 317 · prototype

```
TArrayView<FNetObjectFilteringInfo> UE::Net::Private::FReplicationFiltering::GetNetObjectFilteringInfos()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489624)

Комментарий исходника

```
Returns all the filtering infos.
```

<a id="sym-1489743"></a>

## UE::Net::Private::FReplicationFiltering::GetObjectScopeHysteresisFrameCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 319 · prototype

```
uint8 UE::Net::Private::FReplicationFiltering::GetObjectScopeHysteresisFrameCount(FName Profile) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489631)

<a id="sym-1489744"></a>

## UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 321 · prototype

```
bool UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject(FNetBitArrayView Objects) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489632)

<a id="sym-1489745"></a>

## UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 322 · prototype

```
bool UE::Net::Private::FReplicationFiltering::HasSubObjectInScopeWithFilteredOutRootObject(uint32 connectionId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489634)

<a id="sym-1489746"></a>

## UE::Net::Private::FReplicationFiltering::GetFilterInitParams

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 327 · prototype

```
FNetObjectFilterInitParams UE::Net::Private::FReplicationFiltering::GetFilterInitParams(UClass * ConfigClass) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489635)

Комментарий исходника

```
Get InitParams for a filter.
@param ConfigClass Filter-specific config class. May be nullptr.
@return InitParams suitable for passing to UNetObjectFilter::Init().
```

<a id="sym-1489747"></a>

## UE::Net::Private::FReplicationFiltering::MakeNoOpNetObjectFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 330 · prototype

```
TStrongObjectPtr<UNetObjectFilter> UE::Net::Private::FReplicationFiltering::MakeNoOpNetObjectFilter() const
```

Комментарий исходника

```
Create & initialize an instance of the no-op filter.
```

<a id="sym-1489748"></a>

## UE::Net::Private::FReplicationFiltering::FObjectScopeHysteresisState::ClearFromHysteresis

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 343 · prototype

```
void UE::Net::Private::FReplicationFiltering::FObjectScopeHysteresisState::ClearFromHysteresis(FInternalNetRefIndex NetRefIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489637)

<a id="sym-1489749"></a>

## UE::Net::Private::FReplicationFiltering::HasDynamicFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/ReplicationFiltering.h, строка 467 · function

```
bool UE::Net::Private::FReplicationFiltering::HasDynamicFilters() const
```

AST · строки 467–470

```
469 Возвращает bHasDynamicFilters
```

<a id="sym-1489750"></a>

## UE::Net::FSharedConnectionFilterStatus::SetFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.cpp, строка 10 · function

```
bool UE::Net::FSharedConnectionFilterStatus::SetFilterStatus(FConnectionHandle ConnectionHandle,ENetFilterStatus FilterStatus)
```

AST · строки 10–35

```
12 Если (!ConnectionHandle.IsValid())
14   Вызывает UE_LOGF(LogIrisFiltering, Error, "%ls", TEXT("Trying to set filter status for an invalid FConnectionHandle on an FConnectionHandleFilterGroup"))
15   Возвращает false
18 Если (ParentConnectionId != InvalidConnectionId && ConnectionHandle.GetParentConnectionId() != ParentConnectionId)
20   Вызывает UE_LOGF(LogIrisFiltering, Error, "FConnectionHandleFilterGroup ignoring SetFilterStatus call due to connection ID mismatch. Expected %u got %u.", ParentConnectionId, ConnectionHandle.GetParentConnectionId())
21   Возвращает false
24 Записывает в ParentConnectionId значение ConnectionHandle.GetParentConnectionId()
25 Если (FilterStatus == ENetFilterStatus::Allow)
27   Вызывает AllowConnections.Add(ConnectionHandle.GetChildConnectionId())
29 Иначе
31   Вызывает AllowConnections.Remove(ConnectionHandle.GetChildConnectionId())
34 Возвращает true
```

<a id="sym-1489751"></a>

## UE::Net::FSharedConnectionFilterStatus::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.cpp, строка 37 · function

```
void UE::Net::FSharedConnectionFilterStatus::RemoveConnection(FConnectionHandle ConnectionHandle)
```

AST · строки 37–52

```
39 Если (ConnectionHandle.GetParentConnectionId() == ParentConnectionId)
41   Если (ConnectionHandle.IsParentConnection())
43     Вызывает AllowConnections.Reset()
45     Записывает в ParentConnectionId значение InvalidConnectionId
47   Иначе
49     Вызывает AllowConnections.Remove(ConnectionHandle.GetChildConnectionId())
```

<a id="sym-1489752"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::SetFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.cpp, строка 55 · function

```
void UE::Net::FSharedConnectionFilterStatusCollection::SetFilterStatus(FConnectionHandle ConnectionHandle,ENetFilterStatus FilterStatus)
```

AST · строки 55–81

```
57 Если (!ConnectionHandle.IsValid())
59   Вызывает UE_LOGF(LogIrisFiltering, Error, "%ls", TEXT("Trying to set filter status for an invalid FConnectionHandle on an FConnectionHandleFilterGroupCollection"))
60   Завершает вызов без значения
63 Объявляет — const uint32 ParentConnId = ConnectionHandle.GetParentConnectionId();
64 Если (FilterStatus == ENetFilterStatus::Allow)
66   Объявляет — FSharedConnectionFilterStatus& SharedFilterStatus = FindOrAddSharedConnectionFilterStatus(ParentConnId);
67   Вызывает SharedFilterStatus.SetFilterStatus(ConnectionHandle, FilterStatus)
69 Иначе
71   Если (FSharedConnectionFilterStatus* SharedFilterStatus = FindSharedConnectionFilterStatus(ParentConnId))
73     Вызывает SharedFilterStatus->SetFilterStatus(ConnectionHandle, FilterStatus)
75     Если (SharedFilterStatus->GetFilterStatus() == ENetFilterStatus::Disallow)
77       Вызывает ParentToFilterStatus.Remove(ParentConnId)
```

<a id="sym-1489753"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.cpp, строка 83 · function

```
void UE::Net::FSharedConnectionFilterStatusCollection::RemoveConnection(FConnectionHandle ConnectionHandle)
```

AST · строки 83–96

```
85 Если (ConnectionHandle.IsParentConnection())
87   Вызывает ParentToFilterStatus.Remove(ConnectionHandle.GetParentConnectionId())
89 Иначе
89   Если (ConnectionHandle.IsChildConnection())
91     Если (FSharedConnectionFilterStatus* SharedFilterStatus = FindSharedConnectionFilterStatus(ConnectionHandle.GetParentConnectionId()))
93       Вызывает SharedFilterStatus->RemoveConnection(ConnectionHandle)
```

<a id="sym-1489754"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::GetFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.cpp, строка 98 · function

```
ENetFilterStatus UE::Net::FSharedConnectionFilterStatusCollection::GetFilterStatus(uint32 ParentConnectionId) const
```

AST · строки 98–106

```
100 Если (const FSharedConnectionFilterStatus* SharedFilterStatus = FindSharedConnectionFilterStatus(ParentConnectionId))
102   Возвращает SharedFilterStatus->GetFilterStatus()
105 Возвращает ENetFilterStatus::Disallow
```

<a id="sym-1489755"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::FindSharedConnectionFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.cpp, строка 108 · function

```
FSharedConnectionFilterStatus * UE::Net::FSharedConnectionFilterStatusCollection::FindSharedConnectionFilterStatus(uint32 ParentConnectionId)
```

Возвращает результат ParentToFilterStatus.Find с аргументами ParentConnectionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает ParentToFilterStatus.Find(ParentConnectionId)
```

<a id="sym-1489756"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::FindSharedConnectionFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.cpp, строка 113 · function

```
const FSharedConnectionFilterStatus * UE::Net::FSharedConnectionFilterStatusCollection::FindSharedConnectionFilterStatus(uint32 ParentConnectionId) const
```

Возвращает результат ParentToFilterStatus.Find с аргументами ParentConnectionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает ParentToFilterStatus.Find(ParentConnectionId)
```

<a id="sym-1489757"></a>

## UE::Net::FSharedConnectionFilterStatusCollection::FindOrAddSharedConnectionFilterStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Filtering/SharedConnectionFilterStatus.cpp, строка 118 · function

```
FSharedConnectionFilterStatus & UE::Net::FSharedConnectionFilterStatusCollection::FindOrAddSharedConnectionFilterStatus(uint32 ParentConnectionId)
```

Границы Ctags · строки 118–124

```
120 Объявляет — FSharedConnectionFilterStatus& SharedFilterStatus = ParentToFilterStatus.FindOrAdd(ParentConnectionId);
122 Вызывает SharedFilterStatus.SetFilterStatus(FConnectionHandle(ParentConnectionId), ENetFilterStatus::Disallow)
123 Возвращает SharedFilterStatus
```

<a id="sym-1489758"></a>

## UE::Net::FInternalNetRefIndexManager::FInternalNetRefIndexManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/InternalNetRefIndexManager.cpp, строка 10 · function

```
UE::Net::FInternalNetRefIndexManager::FInternalNetRefIndexManager(const UE::Net::Private::FNetRefHandleManager & InNetRefHandleManager)
```

AST · строки 10–14

```
11 Инициализирует — : NetRefHandleManager(InNetRefHandleManager)
12 Пустое тело функции.
```

<a id="sym-1489759"></a>

## UE::Net::FInternalNetRefIndexManager::GetCreationDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/InternalNetRefIndexManager.cpp, строка 16 · function

```
TConstArrayView<FInternalNetRefIndex> UE::Net::FInternalNetRefIndexManager::GetCreationDependencies(FInternalNetRefIndex ObjectIndex) const
```

Возвращает результат NetRefHandleManager.GetCreationDependencies с аргументами ObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает NetRefHandleManager.GetCreationDependencies(ObjectIndex)
```

<a id="sym-1489760"></a>

## UE::Net::FInternalNetRefIndexManager::GetCreationDependents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/InternalNetRefIndexManager.cpp, строка 21 · function

```
TConstArrayView<FInternalNetRefIndex> UE::Net::FInternalNetRefIndexManager::GetCreationDependents(FInternalNetRefIndex ParentIndex) const
```

Возвращает результат NetRefHandleManager.GetCreationDependents с аргументами ParentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает NetRefHandleManager.GetCreationDependents(ParentIndex)
```

<a id="sym-1489761"></a>

## UE::Net::FInternalNetRefIndexManager::GetObjectsWithCreationDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/InternalNetRefIndexManager.cpp, строка 26 · function

```
const FNetBitArrayView UE::Net::FInternalNetRefIndexManager::GetObjectsWithCreationDependencies() const
```

Возвращает результат NetRefHandleManager.GetObjectsWithCreationDependencies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает NetRefHandleManager.GetObjectsWithCreationDependencies()
```

<a id="sym-1489762"></a>

## UE::Net::FInternalNetRefIndexManager::GetObjectsWithDirtyCreationDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/InternalNetRefIndexManager.cpp, строка 31 · function

```
const FNetBitArrayView UE::Net::FInternalNetRefIndexManager::GetObjectsWithDirtyCreationDependencies() const
```

Возвращает результат NetRefHandleManager.GetObjectsWithDirtyCreationDependencies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает NetRefHandleManager.GetObjectsWithDirtyCreationDependencies()
```

<a id="sym-1489763"></a>

## UE::Net::FInternalNetRefIndexManager::PrintObjectFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/InternalNetRefIndexManager.cpp, строка 36 · function

```
FString UE::Net::FInternalNetRefIndexManager::PrintObjectFromIndex(FInternalNetRefIndex ObjectIndex) const
```

Возвращает результат NetRefHandleManager.PrintObjectFromIndex с аргументами ObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает NetRefHandleManager.PrintObjectFromIndex(ObjectIndex)
```

<a id="sym-1489764"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogIrisCreationFlow)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1489765"></a>

## UE::Net::Private::CreationFlowLog::ResolveRule

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 27 · function

```
FCreationFlowLogRule UE::Net::Private::CreationFlowLog::ResolveRule(const UClass * Class)
```

AST · строки 27–60

```
29 Вызывает IRIS_PROFILER_SCOPE(CreationFlowLog_ResolveRule)
31 Если (Class == nullptr)
33   Возвращает FCreationFlowLogRule{}
36 Объявляет — const UIrisCreationFlowLogConfig* ConfigObj = UIrisCreationFlowLogConfig::GetConfig();
37 Если (ConfigObj == nullptr)
39   Возвращает FCreationFlowLogRule{}
42 Объявляет — const TConstArrayView<FCreationFlowLogClassConfig> Filters = ConfigObj->GetClassFilters();
43 Цикл — for (const UClass* CurrentClass = Class; CurrentClass != nullptr; CurrentClass = CurrentClass->GetSuperClass())
45   Объявляет — const FTopLevelAssetPath ClassPath = CurrentClass->GetClassPathName();
46   Перебор — for (const FCreationFlowLogClassConfig& Entry : Filters)
48     Если (Entry.ClassPath == ClassPath)
50       Если (CurrentClass == Class || Entry.bIncludeSubclasses)
52         Возвращает FCreationFlowLogRule{ .bMatched = true, .bTraceOwningConnectionOnly = Entry.bTraceOwningConnectionOnly }
54       Выходит из ближайшего цикла или switch — break;
59 Возвращает FCreationFlowLogRule{}
```

<a id="sym-1489766"></a>

## UE::Net::Private::CreationFlowLog::FindOrCacheRule

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 67 · function

```
FCreationFlowLogRule UE::Net::Private::CreationFlowLog::FindOrCacheRule(const UClass * Class)
```

AST · строки 67–79

```
69 Вызывает IRIS_PROFILER_SCOPE(CreationFlowLog_FindOrCacheRule)
70 Вызывает check(Class != nullptr)
71 Объявляет — const TObjectKey<UClass> Key(Class);
72 Если (const FCreationFlowLogRule* Cached = GCreationFlowLogRuleCache.Find(Key))
74   Возвращает *Cached
76 Объявляет — const FCreationFlowLogRule Rule = ResolveRule(Class);
77 Вызывает GCreationFlowLogRuleCache.Add(Key, Rule)
78 Возвращает Rule
```

<a id="sym-1489767"></a>

## UE::Net::Private::CreationFlowLog::PruneStaleEntries

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 81 · function

```
void UE::Net::Private::CreationFlowLog::PruneStaleEntries()
```

AST · строки 81–92

```
83 Вызывает IRIS_PROFILER_SCOPE(CreationFlowLog_PruneStaleEntries)
85 Цикл — for (auto It = GCreationFlowLogRuleCache.CreateIterator(); It; ++It)
87   Если (It.Key().ResolveObjectPtr() == nullptr)
89     Вызывает It.RemoveCurrent()
```

<a id="sym-1489768"></a>

## UE::Net::CreationFlowLog::IsTracedClass

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 99 · function

```
bool UE::Net::CreationFlowLog::IsTracedClass(const UClass * Class)
```

AST · строки 99–102

```
101 Возвращает Private::CreationFlowLog::FindOrCacheRule(Class).bMatched
```

<a id="sym-1489769"></a>

## UE::Net::CreationFlowLog::ShouldEmitForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 104 · function

```
bool UE::Net::CreationFlowLog::ShouldEmitForConnection(const UObject * Instance,uint32 OwningConnectionId,uint32 TargetConnectionId)
```

AST · строки 104–123

```
106 Если (Instance == nullptr)
108   Возвращает false
111 Объявляет — const Private::CreationFlowLog::FCreationFlowLogRule Rule = Private::CreationFlowLog::FindOrCacheRule(Instance->GetClass());
112 Если (!Rule.bMatched)
114   Возвращает false
117 Если (Rule.bTraceOwningConnectionOnly)
119   Возвращает OwningConnectionId == TargetConnectionId
122 Возвращает true
```

<a id="sym-1489770"></a>

## UE::Net::CreationFlowLog::ClearCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 125 · function

```
void UE::Net::CreationFlowLog::ClearCache()
```

AST · строки 125–129

```
127 Вызывает check(IsInGameThread())
128 Вызывает Private::CreationFlowLog::GCreationFlowLogRuleCache.Reset()
```

<a id="sym-1489771"></a>

## UE::Net::CreationFlowLog::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 131 · function

```
void UE::Net::CreationFlowLog::Init()
```

AST · строки 131–137

```
133 Если (!Private::CreationFlowLog::GPostGarbageCollectHandle.IsValid())
135   Записывает в Private::CreationFlowLog::GPostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&Private::CreationFlowLog::PruneStaleEntries)
```

<a id="sym-1489772"></a>

## UE::Net::CreationFlowLog::Shutdown

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLog.cpp, строка 139 · function

```
void UE::Net::CreationFlowLog::Shutdown()
```

AST · строки 139–147

```
141 Если (Private::CreationFlowLog::GPostGarbageCollectHandle.IsValid())
143   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(Private::CreationFlowLog::GPostGarbageCollectHandle)
144   Вызывает Private::CreationFlowLog::GPostGarbageCollectHandle.Reset()
146 Вызывает Private::CreationFlowLog::GCreationFlowLogRuleCache.Reset()
```

<a id="sym-1489773"></a>

## UIrisCreationFlowLogConfig::GetConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLogConfig.cpp, строка 9 · function

```
const UIrisCreationFlowLogConfig * UIrisCreationFlowLogConfig::GetConfig()
```

AST · строки 9–12

```
11 Возвращает GetDefault<UIrisCreationFlowLogConfig>()
```

<a id="sym-1489774"></a>

## UIrisCreationFlowLogConfig::GetClassFilters

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLogConfig.cpp, строка 14 · function

```
TConstArrayView<FCreationFlowLogClassConfig> UIrisCreationFlowLogConfig::GetClassFilters() const
```

Возвращает результат MakeArrayView с аргументами ClassFilters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeArrayView(ClassFilters)
```

<a id="sym-1489775"></a>

## UIrisCreationFlowLogConfig::PostReloadConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/IrisCreationFlowLogConfig.cpp, строка 19 · function

```
void UIrisCreationFlowLogConfig::PostReloadConfig(FProperty * PropertyToLoad)
```

AST · строки 19–25

```
21 Вызывает Super::PostReloadConfig(PropertyToLoad)
22 Ветка препроцессора — #if UE_NET_ENABLE_IRISCREATIONFLOWLOG
23   Вызывает UE::Net::CreationFlowLog::ClearCache()
```

<a id="sym-1489776"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::InitPushModel

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.cpp, строка 28 · function

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::InitPushModel()
```

AST · строки 28–43

```
30 Записывает в bIsIrisPushModelForceEnabled значение IrisPushModelMode == 1
31 Если (bIsIrisPushModelForceEnabled && ensureMsgf(IS_PUSH_MODEL_ENABLED(), TEXT("Trying to force enable Iris push model support when push model is disabled, falling back to optional path. Set Net.IsPushModelEnabled true")))
34   Вызывает UE_NET_SET_IRIS_MARK_PROPERTY_DIRTY_DELEGATE(UEPushModelPrivate::FIrisMarkPropertyDirty::CreateStatic(&FNetHandleLegacyPushModelHelper::MarkPropertyOwnerDirty))
35   Вызывает UE_NET_SET_IRIS_MARK_PROPERTIES_DIRTY_DELEGATE(UEPushModelPrivate::FIrisMarkPropertiesDirty::CreateStatic(&FNetHandleLegacyPushModelHelper::MarkPropertiesOwnerDirty))
37 Иначе
40   Вызывает UE_NET_SET_IRIS_MARK_PROPERTY_DIRTY_DELEGATE(UEPushModelPrivate::FIrisMarkPropertyDirty::CreateStatic(&FNetHandleLegacyPushModelHelper::OptionallyMarkPropertyOwnerDirty))
41   Вызывает UE_NET_SET_IRIS_MARK_PROPERTIES_DIRTY_DELEGATE(UEPushModelPrivate::FIrisMarkPropertiesDirty::CreateStatic(&FNetHandleLegacyPushModelHelper::OptionallyMarkPropertiesOwnerDirty))
```

<a id="sym-1489777"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::ShutdownPushModel

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.cpp, строка 45 · function

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::ShutdownPushModel()
```

AST · строки 45–49

```
47 Вызывает UE_NET_SET_IRIS_MARK_PROPERTY_DIRTY_DELEGATE({})
48 Вызывает UE_NET_SET_IRIS_MARK_PROPERTIES_DIRTY_DELEGATE({})
```

<a id="sym-1489778"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::SetNetPushID

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.cpp, строка 51 · function

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::SetNetPushID(UObject * Object,FNetPushObjectHandle Handle)
```

AST · строки 51–54

```
53 Вызывает FObjectNetPushIdHelper::SetNetPushIdDynamic(Object, UEPushModelPrivate::FNetPushObjectId(Handle.GetPushObjectId()).GetValue())
```

<a id="sym-1489779"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::ClearNetPushID

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.cpp, строка 56 · function

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::ClearNetPushID(UObject * Object)
```

AST · строки 56–59

```
58 Вызывает FObjectNetPushIdHelper::SetNetPushIdDynamic(Object, UEPushModelPrivate::FNetPushObjectId().GetValue())
```

<a id="sym-1489780"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::MarkPropertyOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.cpp, строка 61 · function

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::MarkPropertyOwnerDirty(const UObject * Object,UEPushModelPrivate::FNetIrisPushObjectId PushId,const int32 RepIndex)
```

AST · строки 61–65

```
63 Объявляет — const FNetPushObjectHandle Handle(PushId);
64 Вызывает MarkNetObjectStateDirty(Handle.GetNetHandle(), RepIndex, RepIndex)
```

<a id="sym-1489781"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::MarkPropertiesOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.cpp, строка 67 · function

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::MarkPropertiesOwnerDirty(const UObject * Object,UEPushModelPrivate::FNetIrisPushObjectId PushId,const int32 StartRepIndex,const int32 EndRepIndex)
```

AST · строки 67–71

```
69 Объявляет — const FNetPushObjectHandle Handle(PushId);
70 Вызывает MarkNetObjectStateDirty(Handle.GetNetHandle(), StartRepIndex, EndRepIndex)
```

<a id="sym-1489782"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::OptionallyMarkPropertyOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.cpp, строка 73 · function

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::OptionallyMarkPropertyOwnerDirty(const UObject * Object,UEPushModelPrivate::FNetIrisPushObjectId PushId,const int32 RepIndex)
```

AST · строки 73–80

```
75 Если (IsIrisPushModelEnabled(true))
77   Объявляет — const FNetPushObjectHandle Handle(PushId);
78   Вызывает MarkNetObjectStateDirty(Handle.GetNetHandle(), RepIndex, RepIndex)
```

<a id="sym-1489783"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::OptionallyMarkPropertiesOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.cpp, строка 82 · function

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::OptionallyMarkPropertiesOwnerDirty(const UObject * Object,UEPushModelPrivate::FNetIrisPushObjectId PushId,const int32 StartRepIndex,const int32 EndRepIndex)
```

AST · строки 82–89

```
84 Если (IsIrisPushModelEnabled(true))
86   Объявляет — const FNetPushObjectHandle Handle(PushId);
87   Вызывает MarkNetObjectStateDirty(Handle.GetNetHandle(), StartRepIndex, EndRepIndex)
```

<a id="sym-1489784"></a>

## UE::Net::Private::IsIrisPushModelEnabled

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 22 · function

```
bool UE::Net::Private::IsIrisPushModelEnabled(bool bIsPushModelEnabled=IS_PUSH_MODEL_ENABLED ())
```

AST · строки 22–22

```
22 Возвращает (bIsIrisPushModelForceEnabled | (IrisPushModelMode > 0)) & bIsPushModelEnabled
```

<a id="sym-1489785"></a>

## UE::Net::Private::FNetPushObjectHandle::FNetPushObjectHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 27 · prototype

```
UE::Net::Private::FNetPushObjectHandle::FNetPushObjectHandle(FNetHandle InNetHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489798)

<a id="sym-1489786"></a>

## UE::Net::Private::FNetPushObjectHandle::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 29 · prototype

```
bool UE::Net::Private::FNetPushObjectHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489800)

<a id="sym-1489787"></a>

## UE::Net::Private::FNetPushObjectHandle::FNetPushObjectHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 34 · prototype

```
UE::Net::Private::FNetPushObjectHandle::FNetPushObjectHandle(UEPushModelPrivate::FNetIrisPushObjectId PushId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489799)

<a id="sym-1489788"></a>

## UE::Net::Private::FNetPushObjectHandle::GetNetHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 35 · prototype

```
FNetHandle UE::Net::Private::FNetPushObjectHandle::GetNetHandle() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489801)

<a id="sym-1489789"></a>

## UE::Net::Private::FNetPushObjectHandle::GetPushObjectId

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 36 · prototype

```
UEPushModelPrivate::FNetIrisPushObjectId UE::Net::Private::FNetPushObjectHandle::GetPushObjectId() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489802)

<a id="sym-1489790"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::InitPushModel

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 43 · prototype

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::InitPushModel()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489776)

<a id="sym-1489791"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::ShutdownPushModel

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 44 · prototype

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::ShutdownPushModel()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489777)

<a id="sym-1489792"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::SetNetPushID

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 46 · prototype

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::SetNetPushID(UObject * Object,FNetPushObjectHandle PushHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489778)

<a id="sym-1489793"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::ClearNetPushID

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 47 · prototype

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::ClearNetPushID(UObject * Object)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489779)

<a id="sym-1489794"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::MarkPropertyOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 50 · prototype

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::MarkPropertyOwnerDirty(const UObject * Object,UEPushModelPrivate::FNetIrisPushObjectId PushId,const int32 RepIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489780)

<a id="sym-1489795"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::MarkPropertiesOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 51 · prototype

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::MarkPropertiesOwnerDirty(const UObject * Object,UEPushModelPrivate::FNetIrisPushObjectId PushId,const int32 StartRepIndex,const int32 EndRepIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489781)

<a id="sym-1489796"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::OptionallyMarkPropertyOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 53 · prototype

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::OptionallyMarkPropertyOwnerDirty(const UObject * Object,UEPushModelPrivate::FNetIrisPushObjectId PushId,const int32 RepIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489782)

<a id="sym-1489797"></a>

## UE::Net::Private::FNetHandleLegacyPushModelHelper::OptionallyMarkPropertiesOwnerDirty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 54 · prototype

```
void UE::Net::Private::FNetHandleLegacyPushModelHelper::OptionallyMarkPropertiesOwnerDirty(const UObject * Object,UEPushModelPrivate::FNetIrisPushObjectId PushId,const int32 StartRepIndex,const int32 EndRepIndex)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489783)

<a id="sym-1489798"></a>

## UE::Net::Private::FNetPushObjectHandle::FNetPushObjectHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 58 · function

```
UE::Net::Private::FNetPushObjectHandle::FNetPushObjectHandle(FNetHandle InNetHandle)
```

AST · строки 58–61

```
59 Инициализирует — : NetHandle(InNetHandle)
60 Пустое тело функции.
```

<a id="sym-1489799"></a>

## UE::Net::Private::FNetPushObjectHandle::FNetPushObjectHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 63 · function

```
UE::Net::Private::FNetPushObjectHandle::FNetPushObjectHandle(UEPushModelPrivate::FNetIrisPushObjectId PushId)
```

AST · строки 63–66

```
64 Инициализирует — : NetHandle(static_cast<uint64>(PushId))
65 Пустое тело функции.
```

<a id="sym-1489800"></a>

## UE::Net::Private::FNetPushObjectHandle::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 68 · function

```
bool UE::Net::Private::FNetPushObjectHandle::IsValid() const
```

Возвращает результат NetHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает NetHandle.IsValid()
```

<a id="sym-1489801"></a>

## UE::Net::Private::FNetPushObjectHandle::GetNetHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 73 · function

```
FNetHandle UE::Net::Private::FNetPushObjectHandle::GetNetHandle() const
```

AST · строки 73–76

```
75 Возвращает NetHandle
```

<a id="sym-1489802"></a>

## UE::Net::Private::FNetPushObjectHandle::GetPushObjectId

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 78 · function

```
UEPushModelPrivate::FNetIrisPushObjectId UE::Net::Private::FNetPushObjectHandle::GetPushObjectId() const
```

Возвращает результат NetHandle.GetInternalValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает NetHandle.GetInternalValue()
```

<a id="sym-1489803"></a>

## UE::Net::Private::IsIrisPushModelEnabled

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/LegacyPushModel.h, строка 96 · function

```
bool UE::Net::Private::IsIrisPushModelEnabled(bool=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-1489804"></a>

## UE::Net::FNameTokenStore::GetOrCreateToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NameTokenStore.cpp, строка 26 · function

```
FNetToken UE::Net::FNameTokenStore::GetOrCreateToken(FName Name)
```

AST · строки 26–47

```
28 Объявляет — FNetTokenStoreKey Key = GetOrCreateTokenStoreKey(Name);
29 Если (Key.IsValid())
31   Объявляет — const FNetToken ExistingToken = GetNetTokenFromKey(Key);
32   Если (ExistingToken.IsValid())
34     Возвращает ExistingToken
36   Иначе
38     Объявляет — const FNetToken NewToken = CreateAndStoreTokenForKey(Key);
40     Вызывает UE_LOG_FNAMETOKEN(TEXT("FNameTokenStore::GetOrCreateToken - Created %s for %s"), *NewToken.ToString(), *Name.ToString())
42     Возвращает NewToken
46 Возвращает FNetToken()
```

<a id="sym-1489805"></a>

## UE::Net::FNameTokenStore::GetOrCreateTokenStoreKey

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NameTokenStore.cpp, строка 49 · function

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNameTokenStore::GetOrCreateTokenStoreKey(FName Name)
```

AST с фрагментами · строки 49–70

```
52 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TRWScopeLock FNameReadLock(NameTokenStoreMutex, SLT_ReadOnly))
52 Операция — ;
53 Если (const FNetTokenStoreKey* ExistingKey = FNameToKey.Find(Name))
55   Возвращает *ExistingKey
59 Объявляет — const FNetTokenStoreKey NewKey = GetNextNetTokenStoreKey();
60 Если (NewKey.IsValid())
62   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TRWScopeLock FNameWriteLock(NameTokenStoreMutex, SLT_Write))
62   Операция — ;
63   Вызывает StoredFNames.Add(Name)
64   Вызывает FNameToKey.Add(Name, NewKey)
66   Возвращает NewKey
69 Возвращает FNetTokenStoreKey()
```

<a id="sym-1489806"></a>

## UE::Net::FNameTokenStore::FNameTokenStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NameTokenStore.cpp, строка 72 · function

```
UE::Net::FNameTokenStore::FNameTokenStore(FNetTokenStore & InTokenStore)
```

AST · строки 72–78

```
73 Инициализирует — : FNetTokenDataStore(InTokenStore)
77 Вызывает StoredFNames.SetNum(StoredTokens.Num())
```

<a id="sym-1489807"></a>

## UE::Net::FNameTokenStore::ResolveToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NameTokenStore.cpp, строка 80 · function

```
FName UE::Net::FNameTokenStore::ResolveToken(FNetToken Token,const FNetTokenStoreState * NetTokenStoreState) const
```

AST · строки 80–97

```
82 Объявляет — const FNetTokenStoreState* TokenStoreState = TokenStore.IsLocalToken(Token) ? TokenStore.GetLocalNetTokenStoreState() : NetTokenStoreState;
83 Если (Token.IsValid() && ensureMsgf(TokenStoreState, TEXT("FNameTokenStore::ResolveToken Needs valid remote NetTokenStoreState to resolve remote %s"), *Token.ToString()))
85   Объявляет — const FNetTokenStoreKey StoreKey = GetTokenKey(Token, *TokenStoreState);
86   Если (StoreKey.IsValid() && StoreKey.GetKeyIndex() < (uint32)StoredFNames.Num())
88     Возвращает StoredFNames[StoreKey.GetKeyIndex()]
90   Иначе
92     Вызывает UE_LOGF(LogNetToken, Error, "FNameTokenStore::ResolveToken failed to resolve %ls in NetTokenDataStore: %ls", *Token.ToString(), *GetTokenStoreName().ToString())
96 Возвращает FName()
```

<a id="sym-1489808"></a>

## UE::Net::FNameTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NameTokenStore.cpp, строка 99 · function

```
void UE::Net::FNameTokenStore::WriteTokenData(FNetSerializationContext & Context,FNetTokenStoreKey TokenStoreKey) const
```

AST · строки 99–105

```
101 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(StoredFNames[TokenStoreKey.GetKeyIndex()], *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
102 Вызывает UE_LOG_FNAMETOKEN(TEXT("FNameTokenStore::WriteTokenData %s %s"), *(StoredTokens[TokenStoreKey.GetKeyIndex()].ToString()), *(StoredFNames[TokenStoreKey.GetKeyIndex()].ToString()))
104 Вызывает WriteString(Context.GetBitStreamWriter(), StoredFNames[TokenStoreKey.GetKeyIndex()].ToString())
```

<a id="sym-1489809"></a>

## UE::Net::FNameTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NameTokenStore.cpp, строка 107 · function

```
void UE::Net::FNameTokenStore::WriteTokenData(FArchive & Ar,FNetTokenStoreKey TokenStoreKey,UPackageMap * Map) const
```

AST · строки 107–113

```
109 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(StoredFNames[TokenStoreKey.GetKeyIndex()], static_cast<FNetBitWriter&>(Ar), GetTraceCollector(static_cast<FNetBitWriter&>(Ar)), ENetTraceVerbosity::VeryVerbose)
110 Вызывает UE_LOG_FNAMETOKEN(TEXT("FNameTokenStore::WriteTokenData %s %s"), *(StoredTokens[TokenStoreKey.GetKeyIndex()].ToString()), *(StoredFNames[TokenStoreKey.GetKeyIndex()].ToString()))
111 Объявляет — FName Name = StoredFNames[TokenStoreKey.GetKeyIndex()];
112 Вызывает UPackageMap::StaticSerializeName(Ar, Name)
```

<a id="sym-1489810"></a>

## UE::Net::FNameTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NameTokenStore.cpp, строка 115 · function

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNameTokenStore::ReadTokenData(FNetSerializationContext & Context,const FNetToken & NetToken)
```

AST · строки 115–136

```
117 Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(TokenScope, FName(), *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
119 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
122 Объявляет — FString Temp;
123 Вызывает ReadString(Reader, Temp)
125 Если (!Reader->IsOverflown())
127   Объявляет — FName Name(Temp);
128   Вызывает UE_NET_TRACE_SET_SCOPE_NAME(TokenScope, Name)
130   Возвращает GetOrCreateTokenStoreKey(Name)
132 Иначе
134   Возвращает FNetTokenStoreKey()
```

<a id="sym-1489811"></a>

## UE::Net::FNameTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NameTokenStore.cpp, строка 138 · function

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNameTokenStore::ReadTokenData(FArchive & Ar,const FNetToken & NetToken,UPackageMap * Map)
```

AST · строки 138–151

```
140 Объявляет — FName Name;
141 Вызывает UPackageMap::StaticSerializeName(Ar, Name)
143 Если (!Ar.IsError())
145   Возвращает GetOrCreateTokenStoreKey(Name)
147 Иначе
149   Возвращает FNetTokenStoreKey()
```

<a id="sym-1489812"></a>

## UE::Net::FNetBlob::FNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 22 · function

```
UE::Net::FNetBlob::FNetBlob(const FNetBlobCreationInfo & InCreationInfo)
```

AST · строки 22–26

```
23 Инициализирует — : CreationInfo(InCreationInfo) , RefCount(0)
25 Пустое тело функции.
```

<a id="sym-1489813"></a>

## UE::Net::FNetBlob::~FNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 28 · function

```
UE::Net::FNetBlob::~FNetBlob()
```

AST · строки 28–41

```
30 Если (const FReplicationStateDescriptor* Descriptor = BlobDescriptor.GetReference())
32   Если (EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState))
34     Если (uint8* StateBuffer = QuantizedBlobState.GetStateBuffer())
36       Вызывает QuantizedBlobState.Unprotect()
37       Вызывает Private::FReplicationStateOperationsInternal::FreeDynamicState(StateBuffer, Descriptor)
```

<a id="sym-1489814"></a>

## UE::Net::FNetBlob::SetState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 43 · function

```
void UE::Net::FNetBlob::SetState(const TRefCountPtr<const FReplicationStateDescriptor> & InBlobDescriptor,FQuantizedBlobState && InQuantizedBlobState)
```

AST · строки 43–47

```
45 Записывает в BlobDescriptor значение InBlobDescriptor
46 Записывает в QuantizedBlobState значение MoveTemp(InQuantizedBlobState)
```

<a id="sym-1489815"></a>

## UE::Net::FNetBlob::SerializeCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 49 · function

```
void UE::Net::FNetBlob::SerializeCreationInfo(FNetSerializationContext & Context,const FNetBlobCreationInfo & CreationInfo)
```

AST · строки 49–61

```
51 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
53 Вызывает Writer->WriteBits((CreationInfo.Type == 0 ? 0U : 1U), 1U)
54 Если (CreationInfo.Type != 0)
56   Вызывает Writer->WriteBits(CreationInfo.Type, 7U)
60 Вызывает Writer->WriteBits(EnumHasAnyFlags(CreationInfo.Flags, ENetBlobFlags::Reliable) ? 1U : 0U, 1U)
```

<a id="sym-1489816"></a>

## UE::Net::FNetBlob::DeserializeCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 63 · function

```
void UE::Net::FNetBlob::DeserializeCreationInfo(FNetSerializationContext & Context,FNetBlobCreationInfo & OutCreationInfo)
```

AST · строки 63–77

```
65 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
66 Объявляет — FNetBlobType Type = Reader->ReadBits(1U);
67 Если (Type != 0)
69   Записывает в Type значение Reader->ReadBits(7U)
72 Объявляет — const uint32 Reliable = Reader->ReadBits(1);
73 Объявляет — ENetBlobFlags Flags = (Reliable ? ENetBlobFlags::Reliable : ENetBlobFlags::None);
75 Записывает в OutCreationInfo.Type значение Type
76 Записывает в OutCreationInfo.Flags значение Flags
```

<a id="sym-1489817"></a>

## UE::Net::FNetBlob::SerializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 79 · function

```
void UE::Net::FNetBlob::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

Передаёт управление SerializeBlob с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает SerializeBlob(Context)
```

<a id="sym-1489818"></a>

## UE::Net::FNetBlob::DeserializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 84 · function

```
void UE::Net::FNetBlob::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 84–88

```
86 Вызывает check(BlobDescriptor.IsValid())
87 Вызывает DeserializeBlob(Context)
```

<a id="sym-1489819"></a>

## UE::Net::FNetBlob::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 90 · function

```
void UE::Net::FNetBlob::Serialize(FNetSerializationContext & Context) const
```

Передаёт управление SerializeBlob с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает SerializeBlob(Context)
```

<a id="sym-1489820"></a>

## UE::Net::FNetBlob::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 95 · function

```
void UE::Net::FNetBlob::Deserialize(FNetSerializationContext & Context)
```

Передаёт управление DeserializeBlob с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает DeserializeBlob(Context)
```

<a id="sym-1489821"></a>

## UE::Net::FNetBlob::CollectObjectReferences

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 100 · function

```
void UE::Net::FNetBlob::CollectObjectReferences(FNetSerializationContext & Context,FNetReferenceCollector & Collector) const
```

AST · строки 100–107

```
102 Если (BlobDescriptor.IsValid() && QuantizedBlobState.GetStateBuffer())
104   Объявляет — const FNetSerializerChangeMaskParam InitStateChangeMaskInfo = { 0 };
105   Вызывает Private::FReplicationStateOperationsInternal::CollectReferences(Context, Collector, InitStateChangeMaskInfo, QuantizedBlobState.GetStateBuffer(), BlobDescriptor)
```

<a id="sym-1489822"></a>

## UE::Net::FNetBlob::SerializeBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 109 · function

```
void UE::Net::FNetBlob::SerializeBlob(FNetSerializationContext & Context) const
```

AST · строки 109–115

```
111 Если (BlobDescriptor.IsValid() && QuantizedBlobState.GetStateBuffer())
113   Вызывает FReplicationStateOperations::Serialize(Context, QuantizedBlobState.GetStateBuffer(), BlobDescriptor)
```

<a id="sym-1489823"></a>

## UE::Net::FNetBlob::DeserializeBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 117 · function

```
void UE::Net::FNetBlob::DeserializeBlob(FNetSerializationContext & Context)
```

AST · строки 117–123

```
119 Если (BlobDescriptor.IsValid() && QuantizedBlobState.GetStateBuffer())
121   Вызывает FReplicationStateOperations::Deserialize(Context, QuantizedBlobState.GetStateBuffer(), BlobDescriptor)
```

<a id="sym-1489824"></a>

## UE::Net::FNetBlob::Release

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 125 · function

```
void UE::Net::FNetBlob::Release() const
```

AST · строки 125–134

```
127 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
133 Операция — ;
```

<a id="sym-1489825"></a>

## UE::Net::FNetBlob::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 136 · function

```
TArrayView<const FNetObjectReference> UE::Net::FNetBlob::GetNetObjectReferenceExports() const
```

AST · строки 136–139

```
138 Возвращает MakeArrayView<const FNetObjectReference>(nullptr, 0)
```

<a id="sym-1489826"></a>

## UE::Net::FNetBlob::GetNetTokenExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 141 · function

```
TArrayView<const FNetToken> UE::Net::FNetBlob::GetNetTokenExports() const
```

AST · строки 141–144

```
143 Возвращает MakeArrayView<const FNetToken>(nullptr, 0)
```

<a id="sym-1489827"></a>

## UE::Net::FNetObjectAttachment::FNetObjectAttachment

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 147 · function

```
UE::Net::FNetObjectAttachment::FNetObjectAttachment(const FNetBlobCreationInfo & CreationInfo)
```

AST · строки 147–150

```
148 Инициализирует — : FNetBlob(CreationInfo)
149 Пустое тело функции.
```

<a id="sym-1489828"></a>

## UE::Net::FNetObjectAttachment::~FNetObjectAttachment

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 152 · function

```
UE::Net::FNetObjectAttachment::~FNetObjectAttachment()
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-1489829"></a>

## UE::Net::FNetObjectAttachment::SerializeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 156 · function

```
void UE::Net::FNetObjectAttachment::SerializeObjectReference(FNetSerializationContext & Context) const
```

AST · строки 156–160

```
158 Вызывает WriteFullNetObjectReference(Context, NetObjectReference)
159 Вызывает WriteFullNetObjectReference(Context, TargetObjectReference)
```

<a id="sym-1489830"></a>

## UE::Net::FNetObjectAttachment::DeserializeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 162 · function

```
void UE::Net::FNetObjectAttachment::DeserializeObjectReference(FNetSerializationContext & Context)
```

AST · строки 162–166

```
164 Вызывает ReadFullNetObjectReference(Context, NetObjectReference)
165 Вызывает ReadFullNetObjectReference(Context, TargetObjectReference)
```

<a id="sym-1489831"></a>

## UE::Net::FNetObjectAttachment::SerializeSubObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 168 · function

```
void UE::Net::FNetObjectAttachment::SerializeSubObjectReference(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

Передаёт управление WriteFullNetObjectReference с аргументами Context, TargetObjectReference. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает WriteFullNetObjectReference(Context, TargetObjectReference)
```

<a id="sym-1489832"></a>

## UE::Net::FNetObjectAttachment::DeserializeSubObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 173 · function

```
void UE::Net::FNetObjectAttachment::DeserializeSubObjectReference(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 173–177

```
175 Записывает в NetObjectReference значение Private::FObjectReferenceCache::MakeNetObjectReference(RefHandle)
176 Вызывает ReadFullNetObjectReference(Context, TargetObjectReference)
```

<a id="sym-1489833"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 179 · function

```
UE::Net::FNetBlob::FQuantizedBlobState::FQuantizedBlobState(uint32 Size,uint32 Alignment,FQuantizedBlobState::EMemoryAllocationFlags InMemoryAllocationFlags)
```

Границы Ctags · строки 179–194

```
182 Если (InMemoryAllocationFlags == EMemoryAllocationFlags::None)
184   Записывает в StateBuffer значение static_cast<uint8*>(FMemory::MallocZeroed(Size, Alignment))
185   Записывает в AllocationSize значение Size
187 Иначе
189   Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
190   Объявляет — const uint32 NewAlignment = Align(Alignment, MemoryConstants.PageSize);
191   Записывает в AllocationSize значение static_cast<uint32>(Align(Size, MemoryConstants.PageSize))
192   Записывает в StateBuffer значение static_cast<uint8*>(FMemory::MallocZeroed(AllocationSize, NewAlignment))
```

<a id="sym-1489834"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::~FQuantizedBlobState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 197 · function

```
UE::Net::FNetBlob::FQuantizedBlobState::~FQuantizedBlobState()
```

Границы Ctags · строки 197–204

```
199 Если (StateBuffer)
201   Вызывает Unprotect()
202   Вызывает FMemory::Free(StateBuffer)
```

<a id="sym-1489835"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::Protect

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 206 · function

```
void UE::Net::FNetBlob::FQuantizedBlobState::Protect()
```

Границы Ctags с фрагментами · строки 206–223

```
208 Если (MemoryAllocationFlags == EMemoryAllocationFlags::Protectable)
210   Операция — UE_AUTORTFM_OPEN { constexpr bool bCanRead = true
213   Объявляет — constexpr bool bCanWrite = false;
214   Вызывает FPlatformMemory::PageProtect(StateBuffer, AllocationSize, bCanRead, bCanWrite)
215 Операция — ;
216 Вложенное определение — UE_AUTORTFM_ONPREABORT(StateBuffer = this->StateBuffer, AllocationSize = this->AllocationSize)
221 Операция — ;
```

<a id="sym-1489836"></a>

## UE::Net::FNetBlob::FQuantizedBlobState::Unprotect

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlob.cpp, строка 225 · function

```
void UE::Net::FNetBlob::FQuantizedBlobState::Unprotect()
```

Границы Ctags с фрагментами · строки 225–237

```
227 Если (MemoryAllocationFlags == EMemoryAllocationFlags::Protectable)
230   Операция — UE_AUTORTFM_OPEN { constexpr bool bCanRead = true
233   Объявляет — constexpr bool bCanWrite = true;
234   Вызывает FPlatformMemory::PageProtect(StateBuffer, AllocationSize, bCanRead, bCanWrite)
235 Операция — ;
```

<a id="sym-1489837"></a>

## UE::Net::FNetBlobAssembler::FNetBlobAssembler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.cpp, строка 15 · function

```
UE::Net::FNetBlobAssembler::FNetBlobAssembler()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1489838"></a>

## UE::Net::FNetBlobAssembler::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.cpp, строка 19 · function

```
void UE::Net::FNetBlobAssembler::Init(const FNetBlobAssemblerInitParams & InitParams)
```

AST · строки 19–23

```
21 Записывает в PartialNetBlobHandlerConfig значение InitParams.PartialNetBlobHandlerConfig
22 Вызывает ensureMsgf(PartialNetBlobHandlerConfig != nullptr, TEXT("NetBlobAssembler requires a PartialNetBlobHandlerConfig"))
```

<a id="sym-1489839"></a>

## UE::Net::FNetBlobAssembler::AddPartialNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.cpp, строка 25 · function

```
void UE::Net::FNetBlobAssembler::AddPartialNetBlob(FNetSerializationContext & Context,FNetRefHandle InRefHandle,const TRefCountPtr<FPartialNetBlob> & PartialNetBlob)
```

AST · строки 25–155

```
27 Записывает в bIsReadyToAssemble значение false
29 Если (!ensureMsgf(PartialNetBlobHandlerConfig != nullptr, TEXT("NetBlobAssembler requires a PartialNetBlobHandlerConfig")))
31   Вызывает UE_LOGF(LogIris, Error, "NetBlobAssembler - Requires a PartialNetBlobHandlerConfig")
32   Вызывает Context.SetError(GNetError_InvalidValue)
33   Завершает вызов без значения
37 Если (bIsBrokenSequence)
39   Вызывает Context.SetError(NetError_PartialNetBlobSequenceError)
40   Завершает вызов без значения
43 Объявляет — const uint32 SequenceNumber = PartialNetBlob->GetSequenceNumber();
44 Объявляет — const bool bIsFirstPart = PartialNetBlob->IsFirstPart();
47 Объявляет — const bool bIsReliable = PartialNetBlob->IsReliable();
48 Если (SequenceNumber != NextSequenceSumber || bIsReliable != bIsProcessingReliable)
51   Если (bIsProcessingReliable)
53     Записывает в bIsBrokenSequence значение true
54     Вызывает Context.SetError(NetError_PartialNetBlobSequenceError)
55     Завершает вызов без значения
59   Если (!bIsFirstPart && SequenceNumber != NextSequenceSumber)
61     Записывает в bIsBrokenSequence значение true
62     Если (bIsReliable)
64       Вызывает Context.SetError(NetError_PartialNetBlobSequenceError)
66     Завершает вызов без значения
70 Записывает в bIsProcessingReliable значение bIsReliable
72 Если (bIsFirstPart)
74   Объявляет — const uint32 PartCount = PartialNetBlob->GetPartCount();
75   Записывает в NextSequenceSumber значение SequenceNumber
76   Записывает в LastPartSequenceNumber значение SequenceNumber + PartialNetBlob->GetPartCount() - 1U
78   Если (PartCount == 0)
80     Записывает в bIsBrokenSequence значение true
81     Вызывает Context.SetError(GNetError_InvalidValue)
82     Вызывает UE_LOGF(LogIris, Error, "NetBlobAssembler - Expected partCount with first part")
83     Вызывает ensure(false)
84     Завершает вызов без значения
87   Если (PartCount > PartialNetBlobHandlerConfig->GetMaxPartCount())
89     Записывает в bIsBrokenSequence значение true
90     Вызывает Context.SetError(GNetError_InvalidValue)
91     Вызывает UE_LOGF(LogIris, Error, "NetBlobAssembler - Received invalid PartCount %u configured MaxPartCount %u", PartCount, PartialNetBlobHandlerConfig->GetMaxPartCount())
92     Вызывает ensure(false)
93     Завершает вызов без значения
96   Объявляет — const uint32 PayloadBitCount = PartialNetBlob->GetPayloadBitCount();
98   Если (PayloadBitCount > PartialNetBlobHandlerConfig->GetMaxPartBitCount())
100     Записывает в bIsBrokenSequence значение true
101     Вызывает Context.SetError(GNetError_InvalidValue)
102     Вызывает UE_LOGF(LogIris, Error, "NetBlobAssembler - Received invalid PayloadBitCount %u configured MaxPartBitCount %u", PayloadBitCount, PartialNetBlobHandlerConfig->GetMaxPartBitCount())
103     Вызывает ensure(false)
104     Завершает вызов без значения
107   Записывает в RefHandle значение InRefHandle
109   Записывает в NetBlobCreationInfo значение PartialNetBlob->GetOriginalCreationInfo()
112   Записывает в FirstPayloadBitCount значение PayloadBitCount
115   Объявляет — const uint32 MaxByteCountPerPart = (PayloadBitCount + 7U)/8U;
116   Вызывает Payload.SetNumUninitialized((MaxByteCountPerPart*PartCount + 3U)/4U)
117   Вызывает BitWriter.InitBytes(Payload.GetData(), Payload.Num()*4U)
120   Вызывает BitWriter.WriteBitStream(PartialNetBlob->GetPayload(), 0, PayloadBitCount)
122 Иначе
124   Если (InRefHandle != RefHandle)
126     Записывает в bIsBrokenSequence значение true
127     Вызывает Context.SetError(NetError_PartialNetBlobSequenceError)
128     Завершает вызов без значения
131   Объявляет — const uint32 PayloadBitCount = PartialNetBlob->GetPayloadBitCount();
132   Объявляет — const uint32 PayloadByteCount = (PayloadBitCount + 7U)/8U;
134   Если (((PayloadBitCount != FirstPayloadBitCount) && (NextSequenceSumber != LastPartSequenceNumber)) || (PayloadBitCount > FirstPayloadBitCount))
136     Записывает в bIsBrokenSequence значение true
137     Вызывает Context.SetError(GNetError_InvalidValue)
138     Вызывает UE_LOGF(LogIris, Error, "NetBlobAssembler - Received invalid PayloadBitCount %u", PayloadBitCount)
139     Вызывает ensure(false)
140     Завершает вызов без значения
144   Вызывает BitWriter.WriteBitStream(PartialNetBlob->GetPayload(), 0, PayloadBitCount)
147 Если (NextSequenceSumber == LastPartSequenceNumber)
149   Записывает в bIsReadyToAssemble значение true
151 Иначе
153   Операция — ++NextSequenceSumber
```

<a id="sym-1489840"></a>

## UE::Net::FNetBlobAssembler::Assemble

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobAssembler.cpp, строка 157 · function

```
TRefCountPtr<FNetBlob> UE::Net::FNetBlobAssembler::Assemble(FNetSerializationContext & Context)
```

AST · строки 157–224

```
159 Записывает в bIsReadyToAssemble значение false
161 Объявляет — INetBlobReceiver* BlobHandler = Context.GetNetBlobReceiver();
162 Вызывает checkSlow(BlobHandler != nullptr)
164 Объявляет — const TRefCountPtr<FNetBlob>& NetBlob = BlobHandler->CreateNetBlob(NetBlobCreationInfo);
165 Если (Context.HasError() || !NetBlob.IsValid())
167   Вызывает Context.SetError(GNetError_UnsupportedNetBlob)
168   Возвращает nullptr
171 Вызывает BitWriter.CommitWrites()
174 Если (EnumHasAnyFlags(NetBlob->GetCreationInfo().Flags, ENetBlobFlags::RawDataNetBlob))
176   Объявляет — FRawDataNetBlob* RawDataNetBlob = static_cast<FRawDataNetBlob*>(NetBlob.GetReference());
179   Объявляет — const uint32 PayloadBitCount = BitWriter.GetPosBits();
180   Записывает в BitWriter значение FNetBitStreamWriter()
181   Вызывает RawDataNetBlob->SetRawData(MoveTemp(Payload), PayloadBitCount)
183 Иначе
185   Объявляет — FNetBitStreamReader BitReader;
186   Вызывает BitReader.InitBits(Payload.GetData(), BitWriter.GetPosBits())
188   Объявляет — FNetSerializationContext ReadContext = Context.MakeSubContext(&BitReader);
189   Вызывает ReadContext.SetTraceCollector(nullptr)
191   Если (RefHandle.IsValid())
193     Вызывает NetBlob->DeserializeWithObject(ReadContext, RefHandle)
195   Иначе
197     Вызывает NetBlob->Deserialize(ReadContext)
200   Если (ReadContext.HasErrorOrOverflow())
203     Если (ReadContext.HasError())
205       Вызывает Context.SetError(ReadContext.GetError())
207     Иначе
209       Вызывает Context.SetError(GNetError_BitStreamOverflow)
212     Возвращает nullptr
216   Если (BitWriter.GetPosBits() != BitReader.GetPosBits())
218     Вызывает Context.SetError(GNetError_BitStreamError)
219     Возвращает nullptr
223 Возвращает NetBlob
```

<a id="sym-1489841"></a>

## UNetBlobHandler::UNetBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandler.cpp, строка 14 · function

```
UNetBlobHandler::UNetBlobHandler()
```

AST · строки 14–17

```
15 Инициализирует — : NetBlobType(UE::Net::InvalidNetBlobType)
16 Пустое тело функции.
```

<a id="sym-1489842"></a>

## UNetBlobHandler::~UNetBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandler.cpp, строка 19 · function

```
UNetBlobHandler::~UNetBlobHandler()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1489843"></a>

## UNetBlobHandler::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandler.cpp, строка 23 · function

```
void UNetBlobHandler::AddConnection(uint32 ConnectionId)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1489844"></a>

## UNetBlobHandler::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandler.cpp, строка 27 · function

```
void UNetBlobHandler::RemoveConnection(uint32 ConnectionId)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1489845"></a>

## UNetBlobHandlerDefinitions::UNetBlobHandlerDefinitions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerDefinitions.cpp, строка 7 · function

```
UNetBlobHandlerDefinitions::UNetBlobHandlerDefinitions()
```

AST · строки 7–10

```
8 Инициализирует — : UObject()
9 Пустое тело функции.
```

<a id="sym-1489846"></a>

## UNetBlobHandlerDefinitions::UNetBlobHandlerDefinitions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerDefinitions.h, строка 34 · prototype

```
UNetBlobHandlerDefinitions::UNetBlobHandlerDefinitions()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489845)

<a id="sym-1489847"></a>

## UNetBlobHandlerDefinitions::ReadWriteHandlerDefinitions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerDefinitions.h, строка 44 · function

```
TArray<FNetBlobHandlerDefinition> & UNetBlobHandlerDefinitions::ReadWriteHandlerDefinitions()
```

Границы Ctags · строки 44–44

```
44 Возвращает NetBlobHandlerDefinitions
```

<a id="sym-1489848"></a>

## UE::Net::Private::FNetBlobHandlerManager::FNetBlobHandlerManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.cpp, строка 12 · function

```
UE::Net::Private::FNetBlobHandlerManager::FNetBlobHandlerManager()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1489849"></a>

## UE::Net::Private::FNetBlobHandlerManager::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.cpp, строка 16 · function

```
void UE::Net::Private::FNetBlobHandlerManager::Init()
```

AST · строки 16–22

```
18 Объявляет — const UNetBlobHandlerDefinitions* BlobHandlerDefinitions = GetDefault<UNetBlobHandlerDefinitions>();
20 Вызывает checkf(BlobHandlerDefinitions->NetBlobHandlerDefinitions.Num() < 128, TEXT("Excessive amount of NetBlobHandlers: %d. This breaks net serialization."), BlobHandlerDefinitions->NetBlobHandlerDefinitions.Num())
21 Вызывает Handlers.SetNum(BlobHandlerDefinitions->NetBlobHandlerDefinitions.Num())
```

<a id="sym-1489850"></a>

## UE::Net::Private::FNetBlobHandlerManager::RegisterHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.cpp, строка 24 · function

```
bool UE::Net::Private::FNetBlobHandlerManager::RegisterHandler(UNetBlobHandler * Handler)
```

AST · строки 24–51

```
26 Если (Handler == nullptr)
28   Возвращает false
31 Если (!ensureMsgf(Handler->NetBlobType == InvalidNetBlobType, TEXT("NetBlobHandler of class %s has already been registered."), ToCStr(Handler->GetClass()->GetName())))
33   Возвращает false
36 Объявляет — const FString& ClassName = Handler->GetClass()->GetName();
37 Объявляет — const UNetBlobHandlerDefinitions* BlobHandlerDefinitions = GetDefault<UNetBlobHandlerDefinitions>();
38 Перебор — for (const FNetBlobHandlerDefinition& Definition : MakeArrayView(BlobHandlerDefinitions->NetBlobHandlerDefinitions))
40   Если (Definition.ClassName.ToString() == ClassName)
42     Объявляет — const uint32 Index = static_cast<uint32>(&Definition - BlobHandlerDefinitions->NetBlobHandlerDefinitions.GetData());
43     Записывает в Handler->NetBlobType значение Index
44     Записывает в Handlers[Index] значение Handler
45     Возвращает true
49 Вызывает UE_LOGF(LogIris, Warning, "Handler of class %ls was not found in the NetBlobHandlerDefinitions", ToCStr(Handler->GetClass()->GetName()))
50 Возвращает false
```

<a id="sym-1489851"></a>

## UE::Net::Private::FNetBlobHandlerManager::CreateNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.cpp, строка 53 · function

```
TRefCountPtr<FNetBlob> UE::Net::Private::FNetBlobHandlerManager::CreateNetBlob(const FNetBlobCreationInfo & CreationInfo) const
```

AST · строки 53–73

```
55 Если (!ensureMsgf(CreationInfo.Type < uint32(Handlers.Num()), TEXT("Unknown NetBlob type %u"), CreationInfo.Type))
57   Возвращает nullptr
60 Объявляет — UNetBlobHandler* Handler = Handlers[CreationInfo.Type].Get();
61 Если (Handler == nullptr)
63   Вызывает UE_LOGF(LogIris, Warning, "No handler registered for NetBlob type %u", CreationInfo.Type)
64   Возвращает nullptr
67 Объявляет — const TRefCountPtr<FNetBlob>& Blob = Handler->CreateNetBlob(CreationInfo);
68 Ветка препроцессора — #if !UE_BUILD_SHIPPING
69   Вызывает ensure(!Blob.IsValid() || (Blob->GetCreationInfo().Type == CreationInfo.Type))
72 Возвращает Blob
```

<a id="sym-1489852"></a>

## UE::Net::Private::FNetBlobHandlerManager::OnNetBlobReceived

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.cpp, строка 75 · function

```
void UE::Net::Private::FNetBlobHandlerManager::OnNetBlobReceived(FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & Blob)
```

AST · строки 75–97

```
77 Если (!Blob.IsValid())
79   Завершает вызов без значения
82 Объявляет — const FNetBlobCreationInfo& CreationInfo = Blob->GetCreationInfo();
83 Если (!ensure(CreationInfo.Type < uint32(Handlers.Num())))
85   Вызывает Context.SetError(GNetError_UnsupportedNetBlob)
86   Завершает вызов без значения
89 Объявляет — UNetBlobHandler* Handler = Handlers[CreationInfo.Type].Get();
90 Если (Handler == nullptr)
92   Вызывает UE_LOGF(LogIris, Warning, "No handler registered for NetBlob type %u", CreationInfo.Type)
93   Завершает вызов без значения
96 Возвращает Handler->OnNetBlobReceived(Context, Blob)
```

<a id="sym-1489853"></a>

## UE::Net::Private::FNetBlobHandlerManager::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.cpp, строка 99 · function

```
void UE::Net::Private::FNetBlobHandlerManager::AddConnection(uint32 ConnectionId) const
```

AST · строки 99–110

```
101 Перебор — for (const TWeakObjectPtr<UNetBlobHandler>& Handler : Handlers)
103   Если (!Handler.IsValid())
105     Переходит к следующей итерации — continue;
108   Вызывает Handler->AddConnection(ConnectionId)
```

<a id="sym-1489854"></a>

## UE::Net::Private::FNetBlobHandlerManager::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.cpp, строка 112 · function

```
void UE::Net::Private::FNetBlobHandlerManager::RemoveConnection(uint32 ConnectionId)
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-1489855"></a>

## UE::Net::Private::FNetBlobHandlerManager::FNetBlobHandlerManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.h, строка 13 · prototype

```
UE::Net::Private::FNetBlobHandlerManager::FNetBlobHandlerManager()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489848)

<a id="sym-1489856"></a>

## UE::Net::Private::FNetBlobHandlerManager::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.h, строка 15 · prototype

```
void UE::Net::Private::FNetBlobHandlerManager::Init()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489849)

<a id="sym-1489857"></a>

## UE::Net::Private::FNetBlobHandlerManager::RegisterHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.h, строка 18 · prototype

```
bool UE::Net::Private::FNetBlobHandlerManager::RegisterHandler(UNetBlobHandler * Handler)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489850)

Комментарий исходника

```
Returns true if the handler was successfully registered.
```

<a id="sym-1489858"></a>

## UE::Net::Private::FNetBlobHandlerManager::CreateNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.h, строка 21 · prototype

```
TRefCountPtr<FNetBlob> UE::Net::Private::FNetBlobHandlerManager::CreateNetBlob(const FNetBlobCreationInfo &) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489851)

Комментарий исходника

```
Creates a NetBlob of the specific type.
```

<a id="sym-1489859"></a>

## UE::Net::Private::FNetBlobHandlerManager::OnNetBlobReceived

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.h, строка 24 · prototype

```
void UE::Net::Private::FNetBlobHandlerManager::OnNetBlobReceived(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & Blob)
```

Комментарий исходника

```
Calls the appropriate blob handler's OnNetBlobReceived() method.
```

<a id="sym-1489860"></a>

## UE::Net::Private::FNetBlobHandlerManager::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.h, строка 27 · prototype

```
void UE::Net::Private::FNetBlobHandlerManager::AddConnection(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489853)

Комментарий исходника

```
Calls AddConnection on each registered handler.
```

<a id="sym-1489861"></a>

## UE::Net::Private::FNetBlobHandlerManager::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobHandlerManager.h, строка 30 · prototype

```
void UE::Net::Private::FNetBlobHandlerManager::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489854)

Комментарий исходника

```
Calls RemoveConnection on each registered handler.
```

<a id="sym-1489862"></a>

## UE::Net::Private::FNetBlobManager::FNetBlobManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 40 · function

```
UE::Net::Private::FNetBlobManager::FNetBlobManager()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1489863"></a>

## UE::Net::Private::FNetBlobManager::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 44 · function

```
void UE::Net::Private::FNetBlobManager::Init(FNetBlobManagerInitParams & InitParams)
```

AST · строки 44–59

```
46 Вызывает BlobHandlerManager.Init()
48 Записывает в ReplicationSystem значение InitParams.ReplicationSystem
49 Записывает в Connections значение &InitParams.ReplicationSystem->GetReplicationSystemInternal()->GetConnections()
50 Записывает в NetRefHandleManager значение &InitParams.ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager()
51 Записывает в ObjectReferenceCache значение &InitParams.ReplicationSystem->GetReplicationSystemInternal()->GetObjectReferenceCache()
52 Записывает в bIsServer значение ReplicationSystem->IsServer()
53 Записывает в bSendAttachmentsWithObject значение InitParams.bSendAttachmentsWithObject
54 Записывает в bAllowObjectReplication значение ReplicationSystem->AllowObjectReplication()
56 Вызывает RegisterDefaultHandlers()
58 Вызывает AttachmentSendQueue.Init(this)
```

<a id="sym-1489864"></a>

## UE::Net::Private::FNetBlobManager::RegisterNetBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 61 · function

```
bool UE::Net::Private::FNetBlobManager::RegisterNetBlobHandler(UNetBlobHandler * Handler)
```

Возвращает результат BlobHandlerManager.RegisterHandler с аргументами Handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает BlobHandlerManager.RegisterHandler(Handler)
```

<a id="sym-1489865"></a>

## UE::Net::Private::FNetBlobManager::QueueNetObjectAttachment

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 66 · function

```
bool UE::Net::Private::FNetBlobManager::QueueNetObjectAttachment(uint32 ConnectionId,const FNetObjectReference & TargetRef,const TRefCountPtr<FNetObjectAttachment> & Attachment,ENetObjectAttachmentSendPolicyFlags SendFlags)
```

AST · строки 66–114

```
68 Если (!Attachment.IsValid())
70   Возвращает false
73 Если (!Connections->IsValidConnection(ConnectionId))
75   Вызывает UE_LOGF(LogIris, Warning, "Dropping attachment to invalid connection %u.", ConnectionId)
76   Возвращает true
79 Объявляет — FRPCOwner OwnerInfo;
81 Записывает в OwnerInfo.CallerRef значение TargetRef
82 Записывает в OwnerInfo.TargetRef значение TargetRef
84 Объявляет — bool bCanSendRpc = GetRootObjectAndSubObjectIndicesFromAnyHandle(TargetRef.GetRefHandle(), OwnerInfo.RootObjectIndex, OwnerInfo.SubObjectIndex);
86 Если (!bCanSendRpc)
88   Если (!TargetRef.IsValid())
90     Вызывает UE_LOGF(LogIris, Warning, "QueueNetObjectAttachment %ls Failed due to invalid Target. Unable to resolve target reference %ls.", *Attachment->GetNetObjectReference().ToString(), *TargetRef.ToString())
91     Возвращает false
98   Записывает в OwnerInfo.CallerRef значение ObjectReferenceCache->GetReplicatedOuter(TargetRef, ReplicationSystem)
101   Записывает в bCanSendRpc значение GetRootObjectAndSubObjectIndicesFromAnyHandle(OwnerInfo.CallerRef.GetRefHandle(), OwnerInfo.RootObjectIndex, OwnerInfo.SubObjectIndex)
102   Если (!bCanSendRpc)
104     Вызывает UE_LOGF(LogIris, Warning, "QueueNetObjectAttachment %ls Failed due to invalid Outer. Unable to resolve outer reference %ls (index: %u) for target reference %ls (index: %u).", *Attachment->GetNetObjectReference().ToString(), ToCStr(OwnerInfo.CallerRef.ToString()), OwnerInfo.RootObjectIndex, ToCStr(TargetRef.ToString()), OwnerInfo.SubObjectIndex)
107     Возвращает false
111 Вызывает Attachment->SetNetObjectReference(OwnerInfo.CallerRef, OwnerInfo.TargetRef)
112 Вызывает AttachmentSendQueue.Enqueue(ConnectionId, OwnerInfo.RootObjectIndex, OwnerInfo.SubObjectIndex, Attachment, SendFlags)
113 Возвращает true
```

<a id="sym-1489866"></a>

## UE::Net::Private::FNetBlobManager::SendMulticastRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 116 · function

```
bool UE::Net::Private::FNetBlobManager::SendMulticastRPC(const FSendRPCContext & Context,const void * Parameters,UE::Net::ENetObjectAttachmentSendPolicyFlags SendFlags)
```

AST · строки 116–179

```
118 Если (CVarEnableIrisRPCs.GetValueOnGameThread() <= 0)
120   Возвращает false
123 Объявляет — UNetRPCHandler* Handler = RPCHandler.Get();
124 Если (Handler == nullptr)
126   Возвращает false
130 Если ((Context.Function->FunctionFlags & (bIsServer ? (FUNC_NetClient | FUNC_NetMulticast) : FUNC_NetServer)) == 0)
132   Вызывает checkf(false, TEXT("Trying to call RPC %s in the wrong direction."), ToCStr(Context.Function->GetName()))
133   Возвращает true
137 Объявляет — const FNetBitArray& ValidConnections = Connections->GetValidConnections();
138 Если (ValidConnections.FindFirstOne() == FNetBitArray::InvalidIndex)
140   Возвращает true
143 Объявляет — FRPCOwner OwnerInfo;
144 Если (!GetRPCOwner(OwnerInfo, Context))
146   Возвращает false
150 Объявляет — const bool bIsObjectDormant = NetRefHandleManager->GetWantToBeDormantInternalIndices().IsBitSet(OwnerInfo.RootObjectIndex);
151 Если (!bAllowRPCsOnDormantObjects && bIsObjectDormant)
155   Если (!NetRefHandleManager->GetDormantObjectsPendingFlushNet().IsBitSet(OwnerInfo.RootObjectIndex))
157     Возвращает false
161 Объявляет — const TRefCountPtr<FNetRPC>& RPC = Handler->CreateRPC(OwnerInfo.CallerRef, Context.Function, Parameters);
162 Если (!RPC.IsValid())
164   Вызывает UE_LOGF(LogIris, Warning, "Unable to create RPC for function %ls.", ToCStr(Context.Function->GetName()))
165   Возвращает true
169 Если (bAutoNetFlushOnDormantRPC && bIsObjectDormant)
171   Объявляет — UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UObjectReplicationBridge>();
172   Вызывает Bridge->NetFlushDormantObject(ObjectReferenceCache->GetObjectReferenceHandleFromObject(Context.RootObject))
175 Вызывает RPC->SetNetObjectReference(OwnerInfo.CallerRef, OwnerInfo.TargetRef)
176 Вызывает AttachmentSendQueue.Enqueue(OwnerInfo.RootObjectIndex, OwnerInfo.SubObjectIndex, reinterpret_cast<const TRefCountPtr<FNetObjectAttachment>&>(RPC), SendFlags, Connections->GetOpenConnections())
178 Возвращает true
```

<a id="sym-1489867"></a>

## UE::Net::Private::FNetBlobManager::SendUnicastRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 181 · function

```
bool UE::Net::Private::FNetBlobManager::SendUnicastRPC(uint32 ConnectionId,const FSendRPCContext & Context,const void * Parameters,UE::Net::ENetObjectAttachmentSendPolicyFlags SendFlags)
```

AST · строки 181–254

```
183 Если (CVarEnableIrisRPCs.GetValueOnGameThread() <= 0)
185   Возвращает false
188 Объявляет — UNetRPCHandler* Handler = RPCHandler.Get();
189 Если (Handler == nullptr)
191   Возвращает false
195 Если ((Context.Function->FunctionFlags & FUNC_NetServer) && bIsServer)
197   Вызывает checkf(false, TEXT("Trying to call server RPC %s in the wrong direction."), ToCStr(Context.Function->GetName()))
198   Возвращает true
201 Если ((Context.Function->FunctionFlags & (FUNC_NetClient | FUNC_NetMulticast)) && !bIsServer)
203   Вызывает checkf(false, TEXT("Trying to call client RPC %s in the wrong direction."), ToCStr(Context.Function->GetName()))
204   Возвращает true
207 Если (!Connections->IsValidConnection(ConnectionId))
209   Вызывает UE_LOGF(LogIris, Warning, "Trying to call RPC on non-existing connection %u.", ConnectionId)
210   Возвращает true
213 Если (!Connections->IsOpenConnection(ConnectionId))
216   Возвращает true
219 Объявляет — FRPCOwner OwnerInfo;
220 Если (!GetRPCOwner(OwnerInfo, Context))
222   Возвращает false
226 Объявляет — const bool bIsObjectDormant = NetRefHandleManager->GetWantToBeDormantInternalIndices().IsBitSet(OwnerInfo.RootObjectIndex);
227 Если (!bAllowRPCsOnDormantObjects && bIsObjectDormant)
231   Если (!NetRefHandleManager->GetDormantObjectsPendingFlushNet().IsBitSet(OwnerInfo.RootObjectIndex))
233     Возвращает false
237 Объявляет — const TRefCountPtr<FNetRPC>& RPC = Handler->CreateRPC(OwnerInfo.CallerRef, Context.Function, Parameters);
238 Если (!RPC.IsValid())
240   Вызывает UE_LOGF(LogIris, Warning, "Unable to create RPC for function %ls.", ToCStr(Context.Function->GetName()))
241   Возвращает true
245 Если (bAutoNetFlushOnDormantRPC && bIsObjectDormant)
247   Объявляет — UObjectReplicationBridge* Bridge = ReplicationSystem->GetReplicationBridgeAs<UObjectReplicationBridge>();
248   Вызывает Bridge->NetFlushDormantObject(ObjectReferenceCache->GetObjectReferenceHandleFromObject(Context.RootObject))
251 Вызывает RPC->SetNetObjectReference(OwnerInfo.CallerRef, OwnerInfo.TargetRef)
252 Вызывает AttachmentSendQueue.Enqueue(ConnectionId, OwnerInfo.RootObjectIndex, OwnerInfo.SubObjectIndex, reinterpret_cast<const TRefCountPtr<FNetObjectAttachment>&>(RPC), SendFlags)
253 Возвращает true
```

<a id="sym-1489868"></a>

## UE::Net::Private::FNetBlobManager::GetRPCOwner

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 256 · function

```
bool UE::Net::Private::FNetBlobManager::GetRPCOwner(FRPCOwner & OutOwnerInfo,const FSendRPCContext & Context) const
```

AST · строки 256–322

```
258 Объявляет — bool bCanSendRpc = false;
261 Если (Context.SubObject == nullptr)
263   Записывает в OutOwnerInfo.TargetRef значение ObjectReferenceCache->GetOrCreateObjectReference(Context.RootObject, ReplicationSystem)
264   Записывает в OutOwnerInfo.CallerRef значение OutOwnerInfo.TargetRef
266   Записывает в bCanSendRpc значение GetRootObjectIndicesFromHandle(OutOwnerInfo.TargetRef.GetRefHandle(), OutOwnerInfo.RootObjectIndex)
268   Если (!bCanSendRpc)
270     Объявляет — bool bLogRPCFailed = true;
271     Если (UE::Net::Private::bThrottleRPCWarnings)
273       Объявляет — bool& bWasAlreadyLogged = RPCWarningThrottler.FindOrAdd(Context.Function->GetFName(), false);
274       Записывает в bLogRPCFailed значение !bWasAlreadyLogged
275       Записывает в bWasAlreadyLogged значение true
277     Вызывает UE_CLOGF(bEnableRPCSendWarnings && bLogRPCFailed, LogIris, Warning, "SendRPC %ls for %ls Failed. This root object is not yet replicated (RefHandle: %ls Index: %u).", ToCStr(Context.Function->GetName()), *GetNameSafe(Context.RootObject), ToCStr(OutOwnerInfo.CallerRef.GetRefHandle().ToString()), OutOwnerInfo.RootObjectIndex)
282 Иначе
284   Объявляет — const FNetRefHandle SubObjectNetRef = ObjectReferenceCache->GetObjectReferenceHandleFromObject(Context.SubObject);
287   Если (SubObjectNetRef.IsValid())
289     Записывает в OutOwnerInfo.TargetRef значение ObjectReferenceCache->GetOrCreateObjectReference(Context.SubObject, ReplicationSystem)
290     Записывает в OutOwnerInfo.CallerRef значение OutOwnerInfo.TargetRef
292     Вызывает check(OutOwnerInfo.TargetRef.GetRefHandle() == SubObjectNetRef)
294     Записывает в bCanSendRpc значение GetRootObjectAndSubObjectIndicesFromSubObjectHandle(OutOwnerInfo.TargetRef.GetRefHandle(), OutOwnerInfo.RootObjectIndex, OutOwnerInfo.SubObjectIndex)
298   Если (!bCanSendRpc)
300     Записывает в OutOwnerInfo.TargetRef значение ObjectReferenceCache->GetOrCreateObjectReference(Context.SubObject, ReplicationSystem)
301     Записывает в OutOwnerInfo.CallerRef значение ObjectReferenceCache->GetOrCreateObjectReference(Context.RootObject, ReplicationSystem)
303     Записывает в bCanSendRpc значение GetRootObjectIndicesFromHandle(OutOwnerInfo.CallerRef.GetRefHandle(), OutOwnerInfo.RootObjectIndex)
306   Если (!bCanSendRpc)
308     Объявляет — bool bLogRPCFailed = true;
309     Если (UE::Net::Private::bThrottleRPCWarnings)
311       Объявляет — bool& bWasAlreadyLogged = RPCWarningThrottler.FindOrAdd(Context.Function->GetFName(), false);
312       Записывает в bLogRPCFailed значение !bWasAlreadyLogged
313       Записывает в bWasAlreadyLogged значение true
316     Вызывает UE_CLOGF(bLogRPCFailed, LogIris, Warning, "SendRPC %ls for %ls::%ls Failed. The root object (RefHandle: %ls Index: %u) and subobject (RefHandle: %ls Index: %u) is not yet replicated.", ToCStr(Context.Function->GetName()), *GetNameSafe(Context.RootObject), *GetNameSafe(Context.SubObject), ToCStr(OutOwnerInfo.CallerRef.ToString()), OutOwnerInfo.RootObjectIndex, ToCStr(OutOwnerInfo.TargetRef.ToString()), OutOwnerInfo.SubObjectIndex)
321 Возвращает bCanSendRpc
```

<a id="sym-1489869"></a>

## UE::Net::Private::FNetBlobManager::GetRootObjectIndicesFromHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 324 · function

```
bool UE::Net::Private::FNetBlobManager::GetRootObjectIndicesFromHandle(FNetRefHandle RootObjectRefHandle,FInternalNetRefIndex & OutRootObjectIndex) const
```

AST · строки 324–343

```
326 Если (!RootObjectRefHandle.IsValid())
328   Возвращает false
331 Объявляет — const FInternalNetRefIndex ObjectIndex = NetRefHandleManager->GetInternalIndex(RootObjectRefHandle);
332 Если (ObjectIndex == InvalidInternalNetRefIndex)
334   Возвращает false
337 Вызывает checkf(NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex).SubObjectRootIndex == InvalidInternalNetRefIndex, TEXT("Object %s (index:%u) (netref:%s) is not a rootobject"), *GetNameSafe(NetRefHandleManager->GetReplicatedObjectInstance(ObjectIndex)), ObjectIndex, ToCStr(RootObjectRefHandle.ToString()))
340 Записывает в OutRootObjectIndex значение ObjectIndex
342 Возвращает true
```

<a id="sym-1489870"></a>

## UE::Net::Private::FNetBlobManager::GetRootObjectAndSubObjectIndicesFromSubObjectHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 345 · function

```
bool UE::Net::Private::FNetBlobManager::GetRootObjectAndSubObjectIndicesFromSubObjectHandle(FNetRefHandle SubObjectRefHandle,FInternalNetRefIndex & OutRootObjectIndex,FInternalNetRefIndex & OutSubObjectIndex) const
```

AST · строки 345–367

```
347 Если (!SubObjectRefHandle.IsValid())
349   Возвращает false
352 Объявляет — const FInternalNetRefIndex ObjectIndex = NetRefHandleManager->GetInternalIndex(SubObjectRefHandle);
353 Если (ObjectIndex == InvalidInternalNetRefIndex)
355   Возвращает false
358 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
360 Вызывает checkf(ObjectData.SubObjectRootIndex != InvalidInternalNetRefIndex, TEXT("SubObject %s (index:%u) (netref:%s) does not have a rootobject"), *GetNameSafe(NetRefHandleManager->GetReplicatedObjectInstance(ObjectIndex)), ObjectIndex, ToCStr(SubObjectRefHandle.ToString()))
363 Записывает в OutRootObjectIndex значение ObjectData.SubObjectRootIndex
364 Записывает в OutSubObjectIndex значение ObjectIndex
366 Возвращает OutRootObjectIndex != InvalidInternalNetRefIndex
```

<a id="sym-1489871"></a>

## UE::Net::Private::FNetBlobManager::GetRootObjectAndSubObjectIndicesFromAnyHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 369 · function

```
bool UE::Net::Private::FNetBlobManager::GetRootObjectAndSubObjectIndicesFromAnyHandle(FNetRefHandle AnyRefHandle,FInternalNetRefIndex & OutRootObjectIndex,FInternalNetRefIndex & OutSubObjectIndex) const
```

AST · строки 369–397

```
371 Если (!AnyRefHandle.IsValid())
373   Возвращает false
376 Объявляет — const FInternalNetRefIndex ObjectIndex = NetRefHandleManager->GetInternalIndex(AnyRefHandle);
377 Если (ObjectIndex == InvalidInternalNetRefIndex)
379   Возвращает false
382 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
384 Если (ObjectData.SubObjectRootIndex != InvalidInternalNetRefIndex)
386   Записывает в OutRootObjectIndex значение ObjectData.SubObjectRootIndex
387   Записывает в OutSubObjectIndex значение ObjectIndex
390 Иначе
392   Записывает в OutRootObjectIndex значение ObjectIndex
393   Записывает в OutSubObjectIndex значение InvalidInternalNetRefIndex
396 Возвращает true
```

<a id="sym-1489872"></a>

## UE::Net::Private::FNetBlobManager::ProcessOOBNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 399 · function

```
void UE::Net::Private::FNetBlobManager::ProcessOOBNetObjectAttachmentSendQueue(FNetBitArray & OutConnetionsPendingImmediateSend)
```

Передаёт управление AttachmentSendQueue.PrepareAndProcessOOBAttachmentQueue с аргументами Connections, NetRefHandleManager, OutConnetionsPendingImmediateSend. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает AttachmentSendQueue.PrepareAndProcessOOBAttachmentQueue(Connections, NetRefHandleManager, OutConnetionsPendingImmediateSend)
```

<a id="sym-1489873"></a>

## UE::Net::Private::FNetBlobManager::ProcessNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 404 · function

```
void UE::Net::Private::FNetBlobManager::ProcessNetObjectAttachmentSendQueue(EProcessMode ProcessMode)
```

AST · строки 404–408

```
406 Вызывает AttachmentSendQueue.PrepareProcessQueue(Connections, NetRefHandleManager)
407 Вызывает AttachmentSendQueue.ProcessQueue(ProcessMode)
```

<a id="sym-1489874"></a>

## UE::Net::Private::FNetBlobManager::ResetNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 410 · function

```
void UE::Net::Private::FNetBlobManager::ResetNetObjectAttachmentSendQueue()
```

Передаёт управление AttachmentSendQueue.ResetProcessQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает AttachmentSendQueue.ResetProcessQueue()
```

<a id="sym-1489875"></a>

## UE::Net::Private::FNetBlobManager::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 415 · function

```
void UE::Net::Private::FNetBlobManager::AddConnection(uint32 ConnectionId)
```

Передаёт управление BlobHandlerManager.AddConnection с аргументами ConnectionId. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает BlobHandlerManager.AddConnection(ConnectionId)
```

<a id="sym-1489876"></a>

## UE::Net::Private::FNetBlobManager::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 420 · function

```
void UE::Net::Private::FNetBlobManager::RemoveConnection(uint32 ConnectionId)
```

Передаёт управление BlobHandlerManager.RemoveConnection с аргументами ConnectionId. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает BlobHandlerManager.RemoveConnection(ConnectionId)
```

<a id="sym-1489877"></a>

## UE::Net::Private::FNetBlobManager::RegisterDefaultHandlers

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 425 · function

```
void UE::Net::Private::FNetBlobManager::RegisterDefaultHandlers()
```

AST · строки 425–468

```
429 Записывает в RPCHandler значение TStrongObjectPtr<UNetRPCHandler>(NewObject<UNetRPCHandler>())
430 Вызывает RPCHandler->Init(*ReplicationSystem)
431 Если (!RegisterNetBlobHandler(RPCHandler.Get()))
433   Ветка препроцессора — #if !WITH_AUTOMATION_WORKER
434     Вызывает checkf(false, TEXT("%s"), TEXT("Unable to register RPC handler. RPCs cannot be sent or received."))
436   Вызывает RPCHandler.Reset()
442 Записывает в PartialNetObjectAttachmentHandlerConfig значение GetDefault<UPartialNetObjectAttachmentHandlerConfig>()
443 Объявляет — FPartialNetObjectAttachmentHandlerInitParams InitParams = {};
444 Записывает в InitParams.ReplicationSystem значение ReplicationSystem
445 Записывает в InitParams.Config значение PartialNetObjectAttachmentHandlerConfig
446 Записывает в PartialNetObjectAttachmentHandler значение TStrongObjectPtr<UPartialNetObjectAttachmentHandler>(NewObject<UPartialNetObjectAttachmentHandler>())
447 Вызывает PartialNetObjectAttachmentHandler->Init(InitParams)
448 Если (!RegisterNetBlobHandler(PartialNetObjectAttachmentHandler.Get()))
450   Ветка препроцессора — #if !WITH_AUTOMATION_WORKER
451     Вызывает checkf(false, TEXT("%s"), TEXT("Unable to register PartialNetObjectAttachment handler. Attachments cannot be split."))
453   Вызывает PartialNetObjectAttachmentHandler.Reset()
459 Записывает в NetObjectBlobHandler значение TStrongObjectPtr<UNetObjectBlobHandler>(NewObject<UNetObjectBlobHandler>())
460 Если (!RegisterNetBlobHandler(NetObjectBlobHandler.Get()))
462   Ветка препроцессора — #if !WITH_AUTOMATION_WORKER
463     Вызывает checkf(false, TEXT("%s"), TEXT("Unable to register NetObjectBlobHandler handler. Replicated objects cannot be split."))
465   Вызывает NetObjectBlobHandler.Reset()
```

<a id="sym-1489878"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::FNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 471 · function

```
UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::FNetObjectAttachmentSendQueue()
```

Границы Ctags · строки 471–475

```
474 Пустое тело функции.
```

<a id="sym-1489879"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 477 · function

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Init(FNetBlobManager * InManager)
```

Выполняет присваивание Manager из InManager. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 477–480

```
479 Записывает в Manager значение InManager
```

<a id="sym-1489880"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 482 · function

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Enqueue(uint32 ConnectionId,FInternalNetRefIndex OwnerIndex,FInternalNetRefIndex SubObjectIndex,const TRefCountPtr<FNetObjectAttachment> & Attachment,ENetObjectAttachmentSendPolicyFlags SendFlags)
```

Границы Ctags · строки 482–493

```
484 Объявляет — const bool bScheduleUsingOOBAttachmentQueue = EnumHasAnyFlags(SendFlags, ENetObjectAttachmentSendPolicyFlags::ScheduleAsOOB);
485 Объявляет — FQueue& TargetQueue = bScheduleUsingOOBAttachmentQueue ? ScheduleAsOOBAttachmentQueue : AttachmentQueue;
487 Объявляет — FNetObjectAttachmentQueueEntry& QueueEntry = TargetQueue.AddDefaulted_GetRef();
488 Записывает в QueueEntry.ConnectionId значение ConnectionId
489 Записывает в QueueEntry.OwnerIndex значение OwnerIndex
490 Записывает в QueueEntry.SubObjectIndex значение SubObjectIndex
491 Записывает в QueueEntry.SendFlags значение SendFlags
492 Записывает в QueueEntry.Attachment значение Attachment
```

<a id="sym-1489881"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 495 · function

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Enqueue(FInternalNetRefIndex OwnerIndex,FInternalNetRefIndex SubObjectIndex,const TRefCountPtr<FNetObjectAttachment> & Attachment,ENetObjectAttachmentSendPolicyFlags SendFlags,FNetBitArray OpenConnections)
```

Границы Ctags · строки 495–509

```
497 Объявляет — const bool bScheduleUsingOOBAttachmentQueue = EnumHasAnyFlags(SendFlags, ENetObjectAttachmentSendPolicyFlags::ScheduleAsOOB);
498 Объявляет — FQueue& TargetQueue = bScheduleUsingOOBAttachmentQueue ? ScheduleAsOOBAttachmentQueue : AttachmentQueue;
500 Объявляет — FNetObjectAttachmentQueueEntry& QueueEntry = TargetQueue.AddDefaulted_GetRef();
501 Записывает в QueueEntry.ConnectionId значение 0
502 Записывает в QueueEntry.OwnerIndex значение OwnerIndex
503 Записывает в QueueEntry.SubObjectIndex значение SubObjectIndex
504 Записывает в QueueEntry.SendFlags значение SendFlags
505 Записывает в QueueEntry.Attachment значение Attachment
506 Записывает в QueueEntry.MulticastConnections значение MoveTemp(OpenConnections)
508 Записывает в bHasMulticastAttachments значение true
```

<a id="sym-1489882"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PrepareAndProcessOOBAttachmentQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 511 · function

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PrepareAndProcessOOBAttachmentQueue(FReplicationConnections * InConnections,const FNetRefHandleManager * InNetRefHandleManager,FNetBitArray & OutConnectionsPendingImmediateSend)
```

Границы Ctags · строки 511–559

```
513 Вызывает check(!ProcessContext.IsValid())
515 Если (ProcessContext.IsValid())
517   Завершает вызов без значения
520 Если (ScheduleAsOOBAttachmentQueue.Num() <= 0)
522   Вызывает OutConnectionsPendingImmediateSend.ClearAllBits()
523   Завершает вызов без значения
527 Записывает в ProcessContext.QueueToProcess значение &ScheduleAsOOBAttachmentQueue
528 Записывает в ProcessContext.Connections значение InConnections
529 Записывает в ProcessContext.NetRefHandleManager значение InNetRefHandleManager
530 Вызывает ProcessContext.AttachmentsToObjectsInScope.Init(ScheduleAsOOBAttachmentQueue.Num())
531 Вызывает ProcessContext.ConnectionsPendingSendInPostDispatch.Init(InConnections->GetValidConnections().GetNumBits())
533 Если (bHasMulticastAttachments)
535   Объявляет — const FNetBitArray& ValidConnections = InConnections->GetValidConnections();
536   Объявляет — const FNetBitArrayView ReplicatingConnections = MakeNetBitArrayView(ValidConnections);
538   Вызывает ProcessContext.ConnectionIds.SetNum(ReplicatingConnections.CountSetBits())
539   Если (!ProcessContext.ConnectionIds.IsEmpty())
541     Вызывает ReplicatingConnections.GetSetBitIndices(0, ~0, ProcessContext.ConnectionIds.GetData(), ProcessContext.ConnectionIds.Num())
545 Объявляет — uint32 CurrentEntryIndex = 0U;
546 Перебор — for (const FNetObjectAttachmentQueueEntry& Entry : MakeArrayView(ScheduleAsOOBAttachmentQueue))
548   Вызывает ProcessContext.AttachmentsToObjectsInScope.SetBit(CurrentEntryIndex)
549   Операция — ++CurrentEntryIndex
552 Вызывает ProcessQueue(EProcessMode::ProcessObjectsInScope)
554 Вызывает OutConnectionsPendingImmediateSend.InitAndCopy(ProcessContext.ConnectionsPendingSendInPostDispatch)
557 Вызывает ProcessContext.Reset()
558 Вызывает ScheduleAsOOBAttachmentQueue.Reset()
```

<a id="sym-1489883"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PrepareProcessQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 561 · function

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PrepareProcessQueue(FReplicationConnections * InConnections,const FNetRefHandleManager * InNetRefHandleManager)
```

Границы Ctags · строки 561–629

```
563 Если (ProcessContext.IsValid())
565   Завершает вызов без значения
569 Вызывает AttachmentQueue.Append(ScheduleAsOOBAttachmentQueue)
570 Вызывает ScheduleAsOOBAttachmentQueue.Reset()
572 Если (AttachmentQueue.Num() <= 0)
574   Завершает вызов без значения
578 Записывает в ProcessContext.QueueToProcess значение &AttachmentQueue
579 Записывает в ProcessContext.Connections значение InConnections
580 Записывает в ProcessContext.NetRefHandleManager значение InNetRefHandleManager
581 Вызывает ProcessContext.AttachmentsToObjectsGoingOutOfScope.Init(AttachmentQueue.Num())
582 Вызывает ProcessContext.AttachmentsToObjectsInScope.Init(AttachmentQueue.Num())
583 Вызывает ProcessContext.ConnectionsPendingSendInPostDispatch.Init(InConnections->GetValidConnections().GetNumBits())
585 Если (bHasMulticastAttachments)
587   Объявляет — const FNetBitArray& ValidConnections = InConnections->GetValidConnections();
588   Объявляет — const FNetBitArrayView ReplicatingConnections = MakeNetBitArrayView(ValidConnections);
590   Вызывает ProcessContext.ConnectionIds.SetNum(ReplicatingConnections.CountSetBits())
591   Если (!ProcessContext.ConnectionIds.IsEmpty())
593     Вызывает ReplicatingConnections.GetSetBitIndices(0, ~0, ProcessContext.ConnectionIds.GetData(), ProcessContext.ConnectionIds.Num())
597 Если (Manager->AllowObjectReplication())
600   Объявляет — const FNetBitArrayView ScopableObjects = InNetRefHandleManager->GetCurrentFrameScopableInternalIndices();
601   Объявляет — const FNetBitArrayView PrevScopableObjects = InNetRefHandleManager->GetPrevFrameScopableInternalIndices();
603   Объявляет — uint32 CurrentEntryIndex = 0U;
604   Перебор — for (const FNetObjectAttachmentQueueEntry& Entry : MakeArrayView(AttachmentQueue))
606     Объявляет — const uint32 TargetInternalObjectIndex = Entry.SubObjectIndex != InvalidInternalNetRefIndex ? Entry.SubObjectIndex : Entry.OwnerIndex;
608     Объявляет — const bool bIsAttachmentToObjectGoingOutOfScope = !ScopableObjects.GetBit(TargetInternalObjectIndex) && PrevScopableObjects.GetBit(TargetInternalObjectIndex);
609     Если (bIsAttachmentToObjectGoingOutOfScope)
611       Вызывает ProcessContext.AttachmentsToObjectsGoingOutOfScope.SetBit(CurrentEntryIndex)
613     Иначе
615       Вызывает ProcessContext.AttachmentsToObjectsInScope.SetBit(CurrentEntryIndex)
617     Операция — ++CurrentEntryIndex
620 Иначе
622   Объявляет — uint32 CurrentEntryIndex = 0U;
623   Перебор — for (const FNetObjectAttachmentQueueEntry& Entry : MakeArrayView(AttachmentQueue))
625     Вызывает ProcessContext.AttachmentsToObjectsInScope.SetBit(CurrentEntryIndex)
626     Операция — ++CurrentEntryIndex
```

<a id="sym-1489884"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ResetProcessQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 631 · function

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ResetProcessQueue()
```

Границы Ctags · строки 631–637

```
634 Вызывает AttachmentQueue.Reset()
635 Записывает в bHasMulticastAttachments значение false
636 Вызывает ProcessContext.Reset()
```

<a id="sym-1489885"></a>

## UE::Net::Private::FNetBlobManager::HasUnprocessedReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 639 · function

```
bool UE::Net::Private::FNetBlobManager::HasUnprocessedReliableAttachments(FInternalNetRefIndex InternalIndex) const
```

Возвращает результат AttachmentSendQueue.HasUnprocessedReliableAttachments с аргументами InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает AttachmentSendQueue.HasUnprocessedReliableAttachments(InternalIndex)
```

<a id="sym-1489886"></a>

## UE::Net::Private::FNetBlobManager::HasAnyUnprocessedReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 644 · function

```
bool UE::Net::Private::FNetBlobManager::HasAnyUnprocessedReliableAttachments() const
```

Возвращает результат AttachmentSendQueue.HasAnyUnprocessedReliableAttachments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает AttachmentSendQueue.HasAnyUnprocessedReliableAttachments()
```

<a id="sym-1489887"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasUnprocessedReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 649 · function

```
bool UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasUnprocessedReliableAttachments(FInternalNetRefIndex InternalIndex) const
```

Границы Ctags · строки 649–653

```
652 Возвращает AttachmentQueue.ContainsByPredicate([&InternalIndex](const FNetObjectAttachmentQueueEntry& Entry) { return (Entry.OwnerIndex == InternalIndex || Entry.SubObjectIndex == InternalIndex) && Entry.Attachment->IsReliable();} )
```

<a id="sym-1489888"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasUnprocessedReliableAttachments::__anon3331dab90102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 652 · function

```
UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasUnprocessedReliableAttachments::__anon3331dab90102(const FNetObjectAttachmentQueueEntry& Entry)
```

Лямбда AST · строки 652–652

```
652 Захват лямбды — [&InternalIndex]
652 Возвращает (Entry.OwnerIndex == InternalIndex || Entry.SubObjectIndex == InternalIndex) && Entry.Attachment->IsReliable()
```

<a id="sym-1489889"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasAnyUnprocessedReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 655 · function

```
bool UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasAnyUnprocessedReliableAttachments() const
```

Границы Ctags · строки 655–659

```
658 Возвращает AttachmentQueue.ContainsByPredicate([](const FNetObjectAttachmentQueueEntry& Entry) { return Entry.Attachment->IsReliable(); })
```

<a id="sym-1489890"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasAnyUnprocessedReliableAttachments::__anon3331dab90202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 658 · function

```
UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasAnyUnprocessedReliableAttachments::__anon3331dab90202(const FNetObjectAttachmentQueueEntry& Entry)
```

Лямбда AST · строки 658–658

```
658 Захват лямбды — []
658 Возвращает Entry.Attachment->IsReliable()
```

<a id="sym-1489891"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ProcessQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 661 · function

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ProcessQueue(EProcessMode ProcessMode)
```

Границы Ctags · строки 661–756

```
663 Если (!ProcessContext.IsValid())
665   Завершает вызов без значения
668 Объявляет — const FNetBitArray& IndicesToProcess = (ProcessMode == EProcessMode::ProcessObjectsGoingOutOfScope) ? ProcessContext.AttachmentsToObjectsGoingOutOfScope : ProcessContext.AttachmentsToObjectsInScope;
670 Объявляет — TArray<TRefCountPtr<FNetBlob>> PartialNetBlobs;
671 Объявляет — const FNetObjectAttachmentQueueEntry* Entries = ProcessContext.QueueToProcess->GetData();
672 Объявляет — const uint32 NumEntries = ProcessContext.QueueToProcess->Num();
675 Вызывает check(ProcessContext.IsValid() && IndicesToProcess.GetNumBits() == NumEntries)
677 Вызывает IndicesToProcess.ForAllSetBits([this, Entries, &PartialNetBlobs](uint32 Index) { const FNetObjectAttachmentQueueEntry& Entry = Entries[Index]; PartialNetBlobs.Reset(); const TRefCountPtr<FNetObjectAttachment>& Attachment = Entry.Attachment; const FReplicationStateDescriptor* ReplicationStateDescriptor = Attachment->GetReplicationStateDescriptor(); const bool bMulticast = Entry.ConnectionId == 0; const bool bHasConnectionSpecificSerialization = ReplicationStateDescriptor && EnumHasAnyFlags(ReplicationStateDescriptor->Traits, EReplicationStateTraits::HasConnectionSpecificSerialization); const bool bSendInPostTickDispatch = EnumHasAnyFlags(Entry.SendFlags, ENetObjectAttachmentSendPolicyFlags::SendInPostTickDispatch); const bool bShouldSendAttachmentsWithObject = EnumHasAnyFlags(Entry.SendFlags, ENetObjectAttachmentSendPolicyFlags::ScheduleAsOOB) ? false : Manager->bSendAttachmentsWithObject; if (!(bMulticast && bHasConnectionSpecificSerialization) && !PreSerializeAndSplitNetBlob(Entry.ConnectionId, Attachment, PartialNetBlobs, bShouldSendAttachmentsWithObject)) { checkf(false, TEXT("Unable to split %s NetObjectAttachment."), (EnumHasAnyFlags(Attachment->GetCreationInfo().Flags, ENetBlobFlags::Reliable) ? TEXT("reliable") : TEXT("unreliable"))); return; } const bool bIsMultiPartAttachment = (PartialNetBlobs.Num() > 1); TArrayView<const TRefCountPtr<FNetBlob>> AttachmentsView = MakeArrayView(PartialNetBlobs); if (bMulticast) { if (bIsMultiPartAttachment) { UE_LOGF(LogIris, Warning, "Splitting multicast net object attachment %ls.", ReplicationStateDescriptor != nullptr && ReplicationStateDescriptor->DebugName ? ReplicationStateDescriptor->DebugName->Name : TEXT("Unknown")); } const FNetBlobCreationInfo& BlobCreationInfo = Attachment->GetCreationInfo(); const bool bIsReliableRPC = EnumHasAnyFlags(BlobCreationInfo.Flags, ENetBlobFlags::Reliable); for (uint32 ConnectionId : MakeArrayView(ProcessContext.ConnectionIds)) { // Objects won't be prioritized until there's a view so let's avoid queuing multicast attachments.
				if (!bIsReliableRPC && ProcessContext.Connections->GetReplicationView(ConnectionId).Views.Num() <= 0)
				{
					continue;
				}

				// Don't send RPCs to connections that were already closing when the RPC was called/queued if (!Entry.MulticastConnections.IsBitSet(ConnectionId)) { continue; } if (bHasConnectionSpecificSerialization) { PartialNetBlobs.Reset(); if (!PreSerializeAndSplitNetBlob(ConnectionId, Attachment, PartialNetBlobs, bShouldSendAttachmentsWithObject)) { checkf(false, TEXT("Unable to split %s NetObjectAttachment with connection specific serialization."), (EnumHasAnyFlags(Attachment->GetCreationInfo().Flags, ENetBlobFlags::Reliable) ? TEXT("reliable") : TEXT("unreliable"))); continue; } AttachmentsView = MakeArrayView(PartialNetBlobs); } FReplicationConnection* Connection = ProcessContext.Connections->GetConnection(ConnectionId); // We're only iterating over valid connections so the Connection pointer must be valid. const bool bWasEnqueued = Connection->ReplicationWriter->QueueNetObjectAttachments(Entry.OwnerIndex, Entry.SubObjectIndex, AttachmentsView, Entry.SendFlags); if (bWasEnqueued && bSendInPostTickDispatch) { ProcessContext.ConnectionsPendingSendInPostDispatch.SetBit(ConnectionId); } } } else { if (FReplicationConnection* Connection = ProcessContext.Connections->GetConnection(Entry.ConnectionId)) { const bool bWasEnqueued = Connection->ReplicationWriter->QueueNetObjectAttachments(Entry.OwnerIndex, Entry.SubObjectIndex, AttachmentsView, Entry.SendFlags); if (bWasEnqueued && bSendInPostTickDispatch) { ProcessContext.ConnectionsPendingSendInPostDispatch.SetBit(Entry.ConnectionId); } } } })
```

<a id="sym-1489892"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ProcessQueue::__anon3331dab90302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 678 · function

```
UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ProcessQueue::__anon3331dab90302(uint32 Index)
```

Лямбда AST · строки 678–755

```
677 Захват лямбды — [this, Entries, &PartialNetBlobs]
679 Объявляет — const FNetObjectAttachmentQueueEntry& Entry = Entries[Index];
681 Вызывает PartialNetBlobs.Reset()
683 Объявляет — const TRefCountPtr<FNetObjectAttachment>& Attachment = Entry.Attachment;
684 Объявляет — const FReplicationStateDescriptor* ReplicationStateDescriptor = Attachment->GetReplicationStateDescriptor();
686 Объявляет — const bool bMulticast = Entry.ConnectionId == 0;
687 Объявляет — const bool bHasConnectionSpecificSerialization = ReplicationStateDescriptor && EnumHasAnyFlags(ReplicationStateDescriptor->Traits, EReplicationStateTraits::HasConnectionSpecificSerialization);
688 Объявляет — const bool bSendInPostTickDispatch = EnumHasAnyFlags(Entry.SendFlags, ENetObjectAttachmentSendPolicyFlags::SendInPostTickDispatch);
690 Объявляет — const bool bShouldSendAttachmentsWithObject = EnumHasAnyFlags(Entry.SendFlags, ENetObjectAttachmentSendPolicyFlags::ScheduleAsOOB) ? false : Manager->bSendAttachmentsWithObject;
692 Если (!(bMulticast && bHasConnectionSpecificSerialization) && !PreSerializeAndSplitNetBlob(Entry.ConnectionId, Attachment, PartialNetBlobs, bShouldSendAttachmentsWithObject))
694   Вызывает checkf(false, TEXT("Unable to split %s NetObjectAttachment."), (EnumHasAnyFlags(Attachment->GetCreationInfo().Flags, ENetBlobFlags::Reliable) ? TEXT("reliable") : TEXT("unreliable")))
695   Завершает вызов без значения
698 Объявляет — const bool bIsMultiPartAttachment = (PartialNetBlobs.Num() > 1);
699 Объявляет — TArrayView<const TRefCountPtr<FNetBlob>> AttachmentsView = MakeArrayView(PartialNetBlobs);
700 Если (bMulticast)
702   Если (bIsMultiPartAttachment)
704     Вызывает UE_LOGF(LogIris, Warning, "Splitting multicast net object attachment %ls.", ReplicationStateDescriptor != nullptr && ReplicationStateDescriptor->DebugName ? ReplicationStateDescriptor->DebugName->Name : TEXT("Unknown"))
707   Объявляет — const FNetBlobCreationInfo& BlobCreationInfo = Attachment->GetCreationInfo();
708   Объявляет — const bool bIsReliableRPC = EnumHasAnyFlags(BlobCreationInfo.Flags, ENetBlobFlags::Reliable);
709   Перебор — for (uint32 ConnectionId : MakeArrayView(ProcessContext.ConnectionIds))
712     Если (!bIsReliableRPC && ProcessContext.Connections->GetReplicationView(ConnectionId).Views.Num() <= 0)
714       Переходит к следующей итерации — continue;
718     Если (!Entry.MulticastConnections.IsBitSet(ConnectionId))
720       Переходит к следующей итерации — continue;
723     Если (bHasConnectionSpecificSerialization)
725       Вызывает PartialNetBlobs.Reset()
726       Если (!PreSerializeAndSplitNetBlob(ConnectionId, Attachment, PartialNetBlobs, bShouldSendAttachmentsWithObject))
728         Вызывает checkf(false, TEXT("Unable to split %s NetObjectAttachment with connection specific serialization."), (EnumHasAnyFlags(Attachment->GetCreationInfo().Flags, ENetBlobFlags::Reliable) ? TEXT("reliable") : TEXT("unreliable")))
729         Переходит к следующей итерации — continue;
732       Записывает в AttachmentsView значение MakeArrayView(PartialNetBlobs)
735     Объявляет — FReplicationConnection* Connection = ProcessContext.Connections->GetConnection(ConnectionId);
737     Объявляет — const bool bWasEnqueued = Connection->ReplicationWriter->QueueNetObjectAttachments(Entry.OwnerIndex, Entry.SubObjectIndex, AttachmentsView, Entry.SendFlags);
738     Если (bWasEnqueued && bSendInPostTickDispatch)
740       Вызывает ProcessContext.ConnectionsPendingSendInPostDispatch.SetBit(ConnectionId)
744 Иначе
746   Если (FReplicationConnection* Connection = ProcessContext.Connections->GetConnection(Entry.ConnectionId))
748     Объявляет — const bool bWasEnqueued = Connection->ReplicationWriter->QueueNetObjectAttachments(Entry.OwnerIndex, Entry.SubObjectIndex, AttachmentsView, Entry.SendFlags);
749     Если (bWasEnqueued && bSendInPostTickDispatch)
751       Вызывает ProcessContext.ConnectionsPendingSendInPostDispatch.SetBit(Entry.ConnectionId)
```

<a id="sym-1489893"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PreSerializeAndSplitNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.cpp, строка 758 · function

```
bool UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PreSerializeAndSplitNetBlob(uint32 ConnectionId,const TRefCountPtr<FNetObjectAttachment> & Attachment,TArray<TRefCountPtr<FNetBlob>> & OutPartialNetBlobs,bool bInSendAttachmentsWithObject) const
```

Границы Ctags · строки 758–767

```
760 Если (!Manager->PartialNetObjectAttachmentHandler.IsValid())
762   Вызывает OutPartialNetBlobs.Add(reinterpret_cast<const TRefCountPtr<FNetBlob>&>(Attachment))
763   Возвращает true
766 Возвращает Manager->PartialNetObjectAttachmentHandler->PreSerializeAndSplitNetBlob(ConnectionId, Attachment, OutPartialNetBlobs, bInSendAttachmentsWithObject)
```

<a id="sym-1489894"></a>

## UE::Net::Private::FNetBlobManager::FNetBlobManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 48 · prototype

```
UE::Net::Private::FNetBlobManager::FNetBlobManager()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489862)

<a id="sym-1489895"></a>

## UE::Net::Private::FNetBlobManager::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 50 · prototype

```
void UE::Net::Private::FNetBlobManager::Init(FNetBlobManagerInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489863)

<a id="sym-1489896"></a>

## UE::Net::Private::FNetBlobManager::RegisterNetBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 52 · prototype

```
bool UE::Net::Private::FNetBlobManager::RegisterNetBlobHandler(UNetBlobHandler * Handler)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489864)

<a id="sym-1489897"></a>

## UE::Net::Private::FNetBlobManager::AllowObjectReplication

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 54 · function

```
bool UE::Net::Private::FNetBlobManager::AllowObjectReplication() const
```

AST · строки 54–54

```
54 Возвращает bAllowObjectReplication
```

<a id="sym-1489898"></a>

## UE::Net::Private::FNetBlobManager::QueueNetObjectAttachment

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 56 · prototype

```
bool UE::Net::Private::FNetBlobManager::QueueNetObjectAttachment(uint32 ConnectionId,const FNetObjectReference & TargetRef,const TRefCountPtr<FNetObjectAttachment> & Attachment,ENetObjectAttachmentSendPolicyFlags SendFlags=ENetObjectAttachmentSendPolicyFlags::None)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489865)

<a id="sym-1489899"></a>

## UE::Net::Private::FNetBlobManager::SendMulticastRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 66 · prototype

```
bool UE::Net::Private::FNetBlobManager::SendMulticastRPC(const FSendRPCContext & Context,const void * Parameters,ENetObjectAttachmentSendPolicyFlags SendFlags=ENetObjectAttachmentSendPolicyFlags::None)
```

Комментарий исходника

```
Multicast RPC
```

<a id="sym-1489900"></a>

## UE::Net::Private::FNetBlobManager::SendUnicastRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 69 · prototype

```
bool UE::Net::Private::FNetBlobManager::SendUnicastRPC(uint32 ConnectionId,const FSendRPCContext & Context,const void * Parameters,ENetObjectAttachmentSendPolicyFlags SendFlags=ENetObjectAttachmentSendPolicyFlags::None)
```

Комментарий исходника

```
Unicast RPC
```

<a id="sym-1489901"></a>

## UE::Net::Private::FNetBlobManager::HasUnprocessedReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 71 · prototype

```
bool UE::Net::Private::FNetBlobManager::HasUnprocessedReliableAttachments(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489885)

<a id="sym-1489902"></a>

## UE::Net::Private::FNetBlobManager::HasAnyUnprocessedReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 72 · prototype

```
bool UE::Net::Private::FNetBlobManager::HasAnyUnprocessedReliableAttachments() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489886)

<a id="sym-1489903"></a>

## UE::Net::Private::FNetBlobManager::GetConnectionsPendingImmediateSend

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 80 · prototype

```
FNetBitArrayView UE::Net::Private::FNetBlobManager::GetConnectionsPendingImmediateSend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1489904"></a>

## UE::Net::Private::FNetBlobManager::ProcessOOBNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 82 · prototype

```
void UE::Net::Private::FNetBlobManager::ProcessOOBNetObjectAttachmentSendQueue(FNetBitArray & OutConnectionsPendingImmediateSend)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489872)

<a id="sym-1489905"></a>

## UE::Net::Private::FNetBlobManager::ProcessNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 83 · prototype

```
void UE::Net::Private::FNetBlobManager::ProcessNetObjectAttachmentSendQueue(EProcessMode ProcessMode)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489873)

<a id="sym-1489906"></a>

## UE::Net::Private::FNetBlobManager::ResetNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 84 · prototype

```
void UE::Net::Private::FNetBlobManager::ResetNetObjectAttachmentSendQueue()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489874)

<a id="sym-1489907"></a>

## UE::Net::Private::FNetBlobManager::GetNetBlobHandlerManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 86 · function

```
FNetBlobHandlerManager & UE::Net::Private::FNetBlobManager::GetNetBlobHandlerManager()
```

Границы Ctags · строки 86–86

```
86 Возвращает BlobHandlerManager
```

<a id="sym-1489908"></a>

## UE::Net::Private::FNetBlobManager::GetNetBlobHandlerManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 87 · function

```
const FNetBlobHandlerManager & UE::Net::Private::FNetBlobManager::GetNetBlobHandlerManager() const
```

Границы Ctags · строки 87–87

```
87 Возвращает BlobHandlerManager
```

<a id="sym-1489909"></a>

## UE::Net::Private::FNetBlobManager::GetPartialNetObjectAttachmentHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 89 · function

```
const UPartialNetObjectAttachmentHandler * UE::Net::Private::FNetBlobManager::GetPartialNetObjectAttachmentHandler() const
```

Возвращает результат PartialNetObjectAttachmentHandler.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает PartialNetObjectAttachmentHandler.Get()
```

<a id="sym-1489910"></a>

## UE::Net::Private::FNetBlobManager::GetNetObjectBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 90 · function

```
const UNetObjectBlobHandler * UE::Net::Private::FNetBlobManager::GetNetObjectBlobHandler() const
```

Возвращает результат NetObjectBlobHandler.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает NetObjectBlobHandler.Get()
```

<a id="sym-1489911"></a>

## UE::Net::Private::FNetBlobManager::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 93 · prototype

```
void UE::Net::Private::FNetBlobManager::AddConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489875)

Комментарий исходника

```
Connection handling
```

<a id="sym-1489912"></a>

## UE::Net::Private::FNetBlobManager::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 94 · prototype

```
void UE::Net::Private::FNetBlobManager::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489876)

<a id="sym-1489913"></a>

## UE::Net::Private::FNetBlobManager::RegisterDefaultHandlers

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 98 · prototype

```
void UE::Net::Private::FNetBlobManager::RegisterDefaultHandlers()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489877)

<a id="sym-1489914"></a>

## UE::Net::Private::FNetBlobManager::GetRPCOwner

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 111 · prototype

```
bool UE::Net::Private::FNetBlobManager::GetRPCOwner(FRPCOwner & OutOwnerInfo,const FSendRPCContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489868)

<a id="sym-1489915"></a>

## UE::Net::Private::FNetBlobManager::GetRootObjectIndicesFromHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 117 · prototype

```
bool UE::Net::Private::FNetBlobManager::GetRootObjectIndicesFromHandle(FNetRefHandle RootObjectRefHandle,FInternalNetRefIndex & OutRootObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489869)

Комментарий исходника

```
Validates that RootObjectRefHandle is a true root object and return it's index
@return True if the root object handle is valid and has been replicated.
```

<a id="sym-1489916"></a>

## UE::Net::Private::FNetBlobManager::GetRootObjectAndSubObjectIndicesFromSubObjectHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 123 · prototype

```
bool UE::Net::Private::FNetBlobManager::GetRootObjectAndSubObjectIndicesFromSubObjectHandle(FNetRefHandle SubObjectRefHandle,FInternalNetRefIndex & OutRootObjectIndex,FInternalNetRefIndex & OutSubObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489870)

Комментарий исходника

```
Validates that the SubObjectRefHandle is a true subobject and return it's index and the index of it's root object.
@return True if the subobject handle is valid and has been replicated.
```

<a id="sym-1489917"></a>

## UE::Net::Private::FNetBlobManager::GetRootObjectAndSubObjectIndicesFromAnyHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 129 · prototype

```
bool UE::Net::Private::FNetBlobManager::GetRootObjectAndSubObjectIndicesFromAnyHandle(FNetRefHandle AnyRefHandle,FInternalNetRefIndex & OutRootObjectIndex,FInternalNetRefIndex & OutSubObjectIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489871)

Комментарий исходника

```
Receives the handle of a root object or a sub object and returns the index of the root object and subobject if there is one.
@return True if the object handle is valid has been replicated.
```

<a id="sym-1489918"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::FNetObjectAttachmentSendQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 134 · prototype

```
UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::FNetObjectAttachmentSendQueue()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489878)

<a id="sym-1489919"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 136 · prototype

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Init(FNetBlobManager * Manager)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489879)

<a id="sym-1489920"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 139 · prototype

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Enqueue(uint32 ConnectionId,FInternalNetRefIndex OwnerIndex,FInternalNetRefIndex SubObjectIndex,const TRefCountPtr<FNetObjectAttachment> & Attachment,ENetObjectAttachmentSendPolicyFlags SendFlags)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489880)

Комментарий исходника

```
Unicast
```

<a id="sym-1489921"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 142 · prototype

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::Enqueue(FInternalNetRefIndex OwnerIndex,FInternalNetRefIndex SubObjectIndex,const TRefCountPtr<FNetObjectAttachment> & Attachment,ENetObjectAttachmentSendPolicyFlags SendFlags,FNetBitArray OpenConnections)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489881)

Комментарий исходника

```
Multicast
```

<a id="sym-1489922"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PrepareProcessQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 144 · prototype

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PrepareProcessQueue(FReplicationConnections * InConnections,const FNetRefHandleManager * InNetRefHandleManager)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489883)

<a id="sym-1489923"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ProcessQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 145 · prototype

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ProcessQueue(EProcessMode ProcessMode)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489891)

<a id="sym-1489924"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ResetProcessQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 146 · prototype

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::ResetProcessQueue()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489884)

<a id="sym-1489925"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PrepareAndProcessOOBAttachmentQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 147 · prototype

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PrepareAndProcessOOBAttachmentQueue(FReplicationConnections * InConnections,const FNetRefHandleManager * InNetRefHandleManager,FNetBitArray & OutConnetionsPendingImmediateSend)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489882)

<a id="sym-1489926"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasUnprocessedReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 149 · prototype

```
bool UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasUnprocessedReliableAttachments(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489887)

<a id="sym-1489927"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasAnyUnprocessedReliableAttachments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 150 · prototype

```
bool UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::HasAnyUnprocessedReliableAttachments() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489889)

<a id="sym-1489928"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PreSerializeAndSplitNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 164 · prototype

```
bool UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::PreSerializeAndSplitNetBlob(uint32 ConnectionId,const TRefCountPtr<FNetObjectAttachment> & Attachment,TArray<TRefCountPtr<FNetBlob>> & OutPartialNetBlobs,bool bInSendAttachmentsWithObject) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489893)

<a id="sym-1489929"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::FProcessQueueContext::Reset

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 182 · function

```
void UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::FProcessQueueContext::Reset()
```

AST · строки 182–188

```
184 Записывает в Connections значение nullptr
185 Записывает в NetRefHandleManager значение nullptr
186 Записывает в QueueToProcess значение nullptr
187 Вызывает ConnectionsPendingSendInPostDispatch.ClearAllBits()
```

<a id="sym-1489930"></a>

## UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::FProcessQueueContext::IsValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetBlobManager.h, строка 190 · function

```
bool UE::Net::Private::FNetBlobManager::FNetObjectAttachmentSendQueue::FProcessQueueContext::IsValid() const
```

Результат определяет оператор != для левого операнда NetRefHandleManager и правого операнда nullptr.

AST · строки 190–190

```
190 Возвращает NetRefHandleManager != nullptr
```

<a id="sym-1489931"></a>

## UE::Net::Private::FNetObjectBlob::FNetObjectBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.cpp, строка 13 · function

```
UE::Net::Private::FNetObjectBlob::FNetObjectBlob(const UE::Net::FNetBlobCreationInfo & CreationInfo)
```

AST · строки 13–16

```
14 Инициализирует — : FRawDataNetBlob(CreationInfo)
15 Пустое тело функции.
```

<a id="sym-1489932"></a>

## UE::Net::Private::FNetObjectBlob::SerializeHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.cpp, строка 18 · function

```
void UE::Net::Private::FNetObjectBlob::SerializeHeader(FNetSerializationContext & Context,const FHeader & Header)
```

AST · строки 18–22

```
20 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
21 Вызывает Writer->WriteBits(Header.ObjectCount, 16U)
```

<a id="sym-1489933"></a>

## UE::Net::Private::FNetObjectBlob::DeserializeHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.cpp, строка 24 · function

```
void UE::Net::Private::FNetObjectBlob::DeserializeHeader(FNetSerializationContext & Context,FHeader & OutHeader)
```

AST · строки 24–28

```
26 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
27 Записывает в OutHeader.ObjectCount значение Reader->ReadBits(16U)
```

<a id="sym-1489934"></a>

## UNetObjectBlobHandler::UNetObjectBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.cpp, строка 32 · function

```
UNetObjectBlobHandler::UNetObjectBlobHandler()
```

AST · строки 32–35

```
33 Инициализирует — : UNetBlobHandler()
34 Пустое тело функции.
```

<a id="sym-1489935"></a>

## UNetObjectBlobHandler::~UNetObjectBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.cpp, строка 37 · function

```
UNetObjectBlobHandler::~UNetObjectBlobHandler()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1489936"></a>

## UNetObjectBlobHandler::CreateNetObjectBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.cpp, строка 41 · function

```
TRefCountPtr<UE::Net::Private::FNetObjectBlob> UNetObjectBlobHandler::CreateNetObjectBlob(const TArrayView<const uint32> RawData,uint32 RawDataBitCount) const
```

AST · строки 41–51

```
43 Объявляет — using namespace UE::Net;
45 Объявляет — FNetBlobCreationInfo CreationInfo;
46 Записывает в CreationInfo.Type значение GetNetBlobType()
47 Записывает в CreationInfo.Flags значение ENetBlobFlags::Reliable
48 Объявляет — FNetObjectBlob* Blob = new FNetObjectBlob(CreationInfo);
49 Вызывает Blob->SetRawData(RawData, RawDataBitCount)
50 Возвращает Blob
```

<a id="sym-1489937"></a>

## UNetObjectBlobHandler::CreateNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.cpp, строка 53 · function

```
TRefCountPtr<UE::Net::FNetBlob> UNetObjectBlobHandler::CreateNetBlob(const FNetBlobCreationInfo & CreationInfo) const
```

AST · строки 53–57

```
55 Объявляет — FNetObjectBlob* Blob = new FNetObjectBlob(CreationInfo);
56 Возвращает Blob
```

<a id="sym-1489938"></a>

## UNetObjectBlobHandler::OnNetBlobReceived

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.cpp, строка 59 · function

```
void UNetObjectBlobHandler::OnNetBlobReceived(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> &)
```

AST · строки 59–63

```
61 Вызывает ensureMsgf(false, TEXT("%s"), TEXT("NetObjectBlobHandler expects the blobs to be assembled and deserialized using a special path. This function is not expected to be called."))
62 Вызывает Context.SetError(UE::Net::GNetError_UnsupportedNetBlob)
```

<a id="sym-1489939"></a>

## UE::Net::Private::FNetObjectBlob::FNetObjectBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.h, строка 19 · prototype

```
UE::Net::Private::FNetObjectBlob::FNetObjectBlob(const UE::Net::FNetBlobCreationInfo &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489931)

<a id="sym-1489940"></a>

## UE::Net::Private::FNetObjectBlob::SerializeHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.h, строка 21 · prototype

```
void UE::Net::Private::FNetObjectBlob::SerializeHeader(FNetSerializationContext & Context,const FHeader & Header)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489932)

<a id="sym-1489941"></a>

## UE::Net::Private::FNetObjectBlob::DeserializeHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.h, строка 22 · prototype

```
void UE::Net::Private::FNetObjectBlob::DeserializeHeader(FNetSerializationContext & Context,FHeader & OutHeader)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489933)

<a id="sym-1489942"></a>

## UNetObjectBlobHandler::UNetObjectBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.h, строка 38 · prototype

```
UNetObjectBlobHandler::UNetObjectBlobHandler()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489934)

<a id="sym-1489943"></a>

## UNetObjectBlobHandler::~UNetObjectBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.h, строка 39 · prototype

```
UNetObjectBlobHandler::~UNetObjectBlobHandler()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489935)

<a id="sym-1489944"></a>

## UNetObjectBlobHandler::CreateNetObjectBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.h, строка 41 · prototype

```
TRefCountPtr<FNetObjectBlob> UNetObjectBlobHandler::CreateNetObjectBlob(const TArrayView<const uint32> RawData,uint32 RawDataBitCount) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1489945"></a>

## UNetObjectBlobHandler::CreateNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.h, строка 44 · prototype

```
TRefCountPtr<FNetBlob> UNetObjectBlobHandler::CreateNetBlob(const FNetBlobCreationInfo &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1489946"></a>

## UNetObjectBlobHandler::OnNetBlobReceived

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetObjectBlobHandler.h, строка 45 · prototype

```
void UNetObjectBlobHandler::OnNetBlobReceived(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> &)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489938)

<a id="sym-1489947"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIrisRpc,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1489948"></a>

## UE::Net::Private::NetRPC_GetFunctionLocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 54 · prototype

```
bool UE::Net::Private::NetRPC_GetFunctionLocator(const UReplicationSystem * ReplicationSystem,const FNetObjectReference & ObjectReference,const UFunction * Function,FNetRPC::FFunctionLocator & OutFunctionLocator,const FReplicationStateMemberFunctionDescriptor * & OutFunctionDescriptor)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489978)

<a id="sym-1489949"></a>

## UE::Net::Private::NetRPC_GetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 56 · prototype

```
UObject * UE::Net::Private::NetRPC_GetObject(FNetSerializationContext & Context,const FNetObjectReference & ObjectReference)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489980)

<a id="sym-1489950"></a>

## UE::Net::Private::NetRPC_GetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 57 · prototype

```
UObject * UE::Net::Private::NetRPC_GetObject(FNetSerializationContext & Context,const FNetObjectReference & RootObjectReference,const FNetObjectReference & SubObjectReference)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489979)

<a id="sym-1489951"></a>

## UE::Net::Private::NetRPC_GetRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 58 · prototype

```
UObject * UE::Net::Private::NetRPC_GetRootObject(FNetSerializationContext & Context,const FNetObjectReference & ObjectReference)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489981)

<a id="sym-1489952"></a>

## UE::Net::Private::NetRPC_GetFunctionAndObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 60 · prototype

```
bool UE::Net::Private::NetRPC_GetFunctionAndObject(FNetSerializationContext & Context,const FNetObjectReference & RootObjectReference,const FNetObjectReference & SubObjectReferece,const FNetRPC::FFunctionLocator & FunctionLocator,const FReplicationStateMemberFunctionDescriptor * & OutFunctionDescriptor,TWeakObjectPtr<UObject> & OutObject)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489982)

<a id="sym-1489953"></a>

## UE::Net::Private::NetRPC_GetDebugObjectRefName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 62 · prototype

```
FString UE::Net::Private::NetRPC_GetDebugObjectRefName(FNetSerializationContext & Context,const FNetObjectReference & ObjectReference,UObject * ObjectPtr=nullptr)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489983)

<a id="sym-1489954"></a>

## UE::Net::Private::FNetRPC::FNetRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 68 · function

```
UE::Net::Private::FNetRPC::FNetRPC(const FNetBlobCreationInfo & CreationInfo)
```

AST · строки 68–73

```
69 Инициализирует — : FNetObjectAttachment(CreationInfo) , FunctionLocator({}) , Function(nullptr)
72 Пустое тело функции.
```

<a id="sym-1489955"></a>

## UE::Net::Private::FNetRPC::~FNetRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 75 · function

```
UE::Net::Private::FNetRPC::~FNetRPC()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1489956"></a>

## UE::Net::Private::FNetRPC::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 79 · function

```
TArrayView<const FNetObjectReference> UE::Net::Private::FNetRPC::GetNetObjectReferenceExports() const
```

AST · строки 79–82

```
81 Возвращает ReferencesToExport.IsValid() ? MakeArrayView(*ReferencesToExport) : MakeArrayView<const FNetObjectReference>(nullptr, 0)
```

<a id="sym-1489957"></a>

## UE::Net::Private::FNetRPC::SerializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 84 · function

```
void UE::Net::Private::FNetRPC::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

AST · строки 84–122

```
86 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(BlobDescriptor->DebugName, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
88 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
90 Объявляет — const uint32 HeaderPos = Writer.GetPosBits();
91 Вызывает InternalSerializeHeader(Context)
92 Если (Context.HasError())
94   Завершает вызов без значения
97 Вызывает SerializeFunctionLocator(Context)
98 Если (Context.HasError())
100   Завершает вызов без значения
103 Вызывает InternalSerializeSubObjectReference(Context, RefHandle)
104 Если (Context.HasError())
106   Завершает вызов без значения
109 Вызывает InternalSerializeBlob(Context)
110 Если (Context.HasError())
112   Завершает вызов без значения
115 Если (!Writer.IsOverflown())
118   Объявляет — const uint32 RPCSize = Writer.GetPosBits() - HeaderPos;
119   Объявляет — FNetBitStreamWriteScope WriteScope(Writer, HeaderPos);
120   Вызывает InternalSerializeHeader(Context, RPCSize)
```

<a id="sym-1489958"></a>

## UE::Net::Private::FNetRPC::DeserializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 124 · function

```
void UE::Net::Private::FNetRPC::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 124–180

```
127 Вызывает UE_NET_TRACE_NAMED_SCOPE(TraceScope, RPC, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
130 Объявляет — const uint32 HeaderPos = Context.GetBitStreamReader()->GetPosBits();
131 Объявляет — const uint32 PostNetRPCPos = HeaderPos + InternalDeserializeHeader(Context);
132 Если (Context.HasErrorOrOverflow())
134   Завершает вызов без значения
137 Вызывает DeserializeFunctionLocator(Context)
138 Если (Context.HasErrorOrOverflow())
140   Завершает вызов без значения
143 Вызывает InternalDeserializeSubObjectReference(Context, RefHandle)
144 Если (Context.HasErrorOrOverflow())
146   Завершает вызов без значения
149 Объявляет — bool bResolveSucceeded = ResolveFunctionAndObject(Context);
150 Если (Context.HasErrorOrOverflow())
152   Завершает вызов без значения
155 Если (!bResolveSucceeded)
157   Вызывает UE_LOGF(LogIrisRpc, Error, "DeserializeWithObject::Skipping RPC due missing object or function.")
160   Вызывает Context.GetBitStreamReader()->Seek(PostNetRPCPos)
161   Завершает вызов без значения
164 Вызывает UE_NET_TRACE_SET_SCOPE_NAME(TraceScope, BlobDescriptor->DebugName)
165 Вызывает InternalDeserializeBlob(Context)
167 Если (!Context.HasErrorOrOverflow())
170   Если (PostNetRPCPos != Context.GetBitStreamReader()->GetPosBits())
172     Вызывает UE_LOGF(LogIrisRpc, Error, "Bitstream mismatch while deserializing function %ls. Actual stream position: %u Expected stream position: %u", ToCStr(BlobDescriptor->DebugName), Context.GetBitStreamReader()->GetPosBits(), PostNetRPCPos)
173     Вызывает ensureMsgf(PostNetRPCPos == Context.GetBitStreamReader()->GetPosBits(), TEXT("Bitstream mismatch while deserializing function %s. Actual stream position: %u Expected stream position: %u"), ToCStr(BlobDescriptor->DebugName), Context.GetBitStreamReader()->GetPosBits(), PostNetRPCPos)
174     Вызывает Context.GetBitStreamReader()->Seek(PostNetRPCPos)
175     Вызывает Context.SetError(GNetError_BitStreamError)
177     Записывает в Function значение nullptr
```

<a id="sym-1489959"></a>

## UE::Net::Private::FNetRPC::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 182 · function

```
void UE::Net::Private::FNetRPC::Serialize(FNetSerializationContext & Context) const
```

AST · строки 182–220

```
184 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(BlobDescriptor->DebugName, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
186 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
188 Объявляет — const uint32 HeaderPos = Writer.GetPosBits();
189 Вызывает InternalSerializeHeader(Context)
190 Если (Context.HasError())
192   Завершает вызов без значения
195 Вызывает InternalSerializeObjectReference(Context)
196 Если (Context.HasError())
198   Завершает вызов без значения
201 Вызывает SerializeFunctionLocator(Context)
202 Если (Context.HasError())
204   Завершает вызов без значения
207 Вызывает InternalSerializeBlob(Context)
208 Если (Context.HasError())
210   Завершает вызов без значения
213 Если (!Writer.IsOverflown())
216   Объявляет — const uint32 RPCSize = Writer.GetPosBits() - HeaderPos;
217   Объявляет — FNetBitStreamWriteScope WriteScope(Writer, HeaderPos);
218   Вызывает InternalSerializeHeader(Context, RPCSize)
```

<a id="sym-1489960"></a>

## UE::Net::Private::FNetRPC::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 222 · function

```
void UE::Net::Private::FNetRPC::Deserialize(FNetSerializationContext & Context)
```

AST с фрагментами · строки 222–272

```
224 Вызывает UE_NET_TRACE_NAMED_SCOPE(TraceScope, RPC, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
227 Объявляет — const uint32 HeaderPos = Context.GetBitStreamReader()->GetPosBits();
228 Объявляет — const uint32 PostNetRPCPos = HeaderPos + InternalDeserializeHeader(Context);
229 Если (Context.HasErrorOrOverflow())
231   Завершает вызов без значения
234 Вызывает InternalDeserializeObjectReference(Context)
235 Если (Context.HasErrorOrOverflow())
237   Завершает вызов без значения
240 Вызывает DeserializeFunctionLocator(Context)
241 Если (Context.HasErrorOrOverflow())
243   Завершает вызов без значения
246 Объявляет — bool bResolveSucceeded = ResolveFunctionAndObject(Context);
247 Если (Context.HasErrorOrOverflow())
249   Завершает вызов без значения
252 Если (!bResolveSucceeded)
254   Вызывает UE_LOGF(LogIrisRpc, Error, "DeserializeWithObject::Skipping RPC due missing object or function.")
256   Вызывает Context.GetBitStreamReader()->Seek(PostNetRPCPos)
257   Завершает вызов без значения
260 Вызывает UE_NET_TRACE_SET_SCOPE_NAME(TraceScope, BlobDescriptor->DebugName)
262 Вызывает InternalDeserializeBlob(Context)
264 Если (!Context.HasErrorOrOverflow())
266   Если (PostNetRPCPos != Context.GetBitStreamReader()->GetPosBits())
268     Вызывает UE_LOGF(LogIrisRpc, Error, "DeserializeWithObject::RPC %ls did not read expected number of bits ErrorContext: %ls", ToCStr(BlobDescriptor->DebugName), *Context.PrintReadJournal())
269     Вызывает ensure(PostNetRPCPos == Context.GetBitStreamReader()->GetPosBits())
```

<a id="sym-1489961"></a>

## UE::Net::Private::FNetRPC::InternalSerializeHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 274 · function

```
void UE::Net::Private::FNetRPC::InternalSerializeHeader(FNetSerializationContext & Context,int32 PayloadSize) const
```

AST · строки 274–290

```
276 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
279 Если (PayloadSize == -1)
281   Вызывает UE_NET_TRACE_SCOPE(RPCSize, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
282   Вызывает Writer->WriteBits(0u, HeaderSizeBitCount)
285 Иначе
287   Вызывает checkf(PayloadSize > 0 && PayloadSize <= MaxRpcSizeInBits, TEXT("FNetRPC can only support a payload size of %u bits (RPC %s cost %u bits)"), MaxRpcSizeInBits, ToCStr(Function->GetName()), PayloadSize)
288   Вызывает Writer->WriteBits(PayloadSize, HeaderSizeBitCount)
```

<a id="sym-1489962"></a>

## UE::Net::Private::FNetRPC::InternalDeserializeHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 292 · function

```
uint32 UE::Net::Private::FNetRPC::InternalDeserializeHeader(FNetSerializationContext & Context)
```

AST · строки 292–298

```
294 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
295 Вызывает UE_NET_TRACE_SCOPE(RPCSize, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
297 Возвращает Reader->ReadBits(HeaderSizeBitCount)
```

<a id="sym-1489963"></a>

## UE::Net::Private::FNetRPC::SerializeFunctionLocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 300 · function

```
void UE::Net::Private::FNetRPC::SerializeFunctionLocator(FNetSerializationContext & Context) const
```

AST · строки 300–311

```
302 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
303 Вызывает UE_NET_TRACE_SCOPE(FunctionLocator, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
305 Объявляет — const uint16 MaxValue = FMath::Max(FunctionLocator.DescriptorIndex, FunctionLocator.FunctionIndex);
306 Объявляет — const uint32 NibbleCount = (GetBitsNeeded(MaxValue | uint16(1)) + 3) >> 2U;
308 Вызывает Writer->WriteBits(NibbleCount - 1U, 2U)
309 Вызывает Writer->WriteBits(FunctionLocator.DescriptorIndex, NibbleCount*4U)
310 Вызывает Writer->WriteBits(FunctionLocator.FunctionIndex, NibbleCount*4U)
```

<a id="sym-1489964"></a>

## UE::Net::Private::FNetRPC::DeserializeFunctionLocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 313 · function

```
void UE::Net::Private::FNetRPC::DeserializeFunctionLocator(FNetSerializationContext & Context)
```

AST · строки 313–321

```
315 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
316 Вызывает UE_NET_TRACE_SCOPE(FunctionLocator, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
318 Объявляет — const uint32 NibbleCount = Reader->ReadBits(2U) + 1U;
319 Записывает в FunctionLocator.DescriptorIndex значение static_cast<uint16>(Reader->ReadBits(NibbleCount*4U))
320 Записывает в FunctionLocator.FunctionIndex значение static_cast<uint16>(Reader->ReadBits(NibbleCount*4U))
```

<a id="sym-1489965"></a>

## UE::Net::Private::FNetRPC::InternalSerializeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 323 · function

```
void UE::Net::Private::FNetRPC::InternalSerializeObjectReference(FNetSerializationContext & Context) const
```

AST · строки 323–327

```
325 Вызывает UE_NET_TRACE_SCOPE(TargetObject, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
326 Вызывает SerializeObjectReference(Context)
```

<a id="sym-1489966"></a>

## UE::Net::Private::FNetRPC::InternalDeserializeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 329 · function

```
void UE::Net::Private::FNetRPC::InternalDeserializeObjectReference(FNetSerializationContext & Context)
```

AST · строки 329–333

```
331 Вызывает UE_NET_TRACE_SCOPE(TargetObject, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
332 Вызывает DeserializeObjectReference(Context)
```

<a id="sym-1489967"></a>

## UE::Net::Private::FNetRPC::InternalSerializeSubObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 335 · function

```
void UE::Net::Private::FNetRPC::InternalSerializeSubObjectReference(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

AST · строки 335–339

```
337 Вызывает UE_NET_TRACE_SCOPE(TargetObject, *(Context.GetBitStreamWriter()), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
338 Вызывает SerializeSubObjectReference(Context, RefHandle)
```

<a id="sym-1489968"></a>

## UE::Net::Private::FNetRPC::InternalDeserializeSubObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 341 · function

```
void UE::Net::Private::FNetRPC::InternalDeserializeSubObjectReference(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 341–345

```
343 Вызывает UE_NET_TRACE_SCOPE(TargetObject, *(Context.GetBitStreamReader()), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
344 Вызывает DeserializeSubObjectReference(Context, RefHandle)
```

<a id="sym-1489969"></a>

## UE::Net::Private::FNetRPC::InternalSerializeBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 347 · function

```
void UE::Net::Private::FNetRPC::InternalSerializeBlob(FNetSerializationContext & Context) const
```

AST · строки 347–351

```
349 Вызывает UE_NET_TRACE_SCOPE(FunctionParams, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
350 Вызывает SerializeBlob(Context)
```

<a id="sym-1489970"></a>

## UE::Net::Private::FNetRPC::InternalDeserializeBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 353 · function

```
void UE::Net::Private::FNetRPC::InternalDeserializeBlob(FNetSerializationContext & Context)
```

AST · строки 353–357

```
355 Вызывает UE_NET_TRACE_SCOPE(FunctionParams, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
356 Вызывает DeserializeBlob(Context)
```

<a id="sym-1489971"></a>

## UE::Net::Private::FNetRPC::ResolveFunctionAndObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 359 · function

```
bool UE::Net::Private::FNetRPC::ResolveFunctionAndObject(FNetSerializationContext & Context)
```

AST · строки 359–406

```
362 Если (!NetObjectReference.GetRefHandle().IsValid())
365   Вызывает UE_LOGF(LogIrisRpc, Verbose, "%s FAILED (invalid handle): NetRef=%ls TargetRef=%ls FuncLocator=(%u:%u)", __FUNCTION__, *NetObjectReference.ToString(), *TargetObjectReference.ToString(), FunctionLocator.DescriptorIndex, FunctionLocator.FunctionIndex)
367   Возвращает false
370 Объявляет — const FReplicationStateMemberFunctionDescriptor* FunctionDescriptor = nullptr;
371 Если (!NetRPC_GetFunctionAndObject(Context, NetObjectReference, TargetObjectReference, FunctionLocator, FunctionDescriptor, ObjectPtr))
373   Объявляет — UObject* RefObject = NetRPC_GetObject(Context, NetObjectReference, TargetObjectReference);
374   Вызывает UE_LOGF(LogIrisRpc, Warning, "%s FAILED (GetFunctionAndObject): NetRef=%ls TargetRef=%ls ResolvedObject=%ls FuncLocator=(%u:%u)", __FUNCTION__, *NetObjectReference.ToString(), *TargetObjectReference.ToString(), *GetNameSafe(RefObject), FunctionLocator.DescriptorIndex, FunctionLocator.FunctionIndex)
377   Возвращает false
380 Записывает в Function значение FunctionDescriptor->Function
383 Если (Function)
385   Если ((Function->FunctionFlags & FUNC_NetReliable) != 0)
387     Обновляет CreationInfo.Flags операцией |= с ENetBlobFlags::Reliable
391   Если ((Function->FunctionFlags & FUNC_NetMulticast) == 0)
393     Обновляет CreationInfo.Flags операцией |= с UE::Net::ENetBlobFlags::Ordered
398 Записывает в BlobDescriptor значение FunctionDescriptor->Descriptor
400 Если (FunctionDescriptor->Descriptor->InternalSize)
402   Записывает в QuantizedBlobState значение FQuantizedBlobState(FunctionDescriptor->Descriptor->InternalSize, FunctionDescriptor->Descriptor->InternalAlignment)
405 Возвращает true
```

<a id="sym-1489972"></a>

## UE::Net::Private::FNetRPC::Create

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 408 · function

```
FNetRPC * UE::Net::Private::FNetRPC::Create(UReplicationSystem * ReplicationSystem,const FNetBlobCreationInfo & CreationInfo,const FNetObjectReference & ObjectReference,const UFunction * Function,const void * FunctionParameters)
```

AST · строки 408–494

```
410 Цикл с условием — while (const UFunction* SuperFunction = Function->GetSuperFunction())
412   Записывает в Function значение SuperFunction
413 Операция — ;
415 Объявляет — FFunctionLocator FunctionLocator = {};
416 Объявляет — const FReplicationStateMemberFunctionDescriptor* FunctionDescriptor = nullptr;
417 Если (!NetRPC_GetFunctionLocator(ReplicationSystem, ObjectReference, Function, FunctionLocator, FunctionDescriptor))
419   Возвращает nullptr
422 Объявляет — const FReplicationStateDescriptor* BlobDescriptor = FunctionDescriptor->Descriptor;
423 Объявляет — FQuantizedBlobState QuantizedBlobState;
426 Если (BlobDescriptor != nullptr && BlobDescriptor->InternalSize)
428   Ветка препроцессора — #if WITH_SERVER_CODE
429     Объявляет — const FQuantizedBlobState::EMemoryAllocationFlags MemoryAllocationFlags = bEnableRPCServerStateStompDetection ? FQuantizedBlobState::EMemoryAllocationFlags::Protectable : FQuantizedBlobState::EMemoryAllocationFlags::None;
430     Ветка препроцессора — #else
431       Объявляет — const FQuantizedBlobState::EMemoryAllocationFlags MemoryAllocationFlags = FQuantizedBlobState::EMemoryAllocationFlags::None;
433   Записывает в QuantizedBlobState значение FQuantizedBlobState(FunctionDescriptor->Descriptor->InternalSize, FunctionDescriptor->Descriptor->InternalAlignment, MemoryAllocationFlags)
436   Объявляет — FNetSerializationContext Context;
437   Объявляет — FInternalNetSerializationContext InternalContext(ReplicationSystem);
439   Вызывает Context.SetInternalContext(&InternalContext)
446   Если (ReplicationSystem->GetProxyType() == EProxyType::Backend)
448     Записывает в InternalContext.bForceObjectPathSerialization значение 1
452   Вызывает FReplicationStateOperations::Quantize(Context, QuantizedBlobState.GetStateBuffer(), static_cast<const uint8*>(FunctionParameters), BlobDescriptor)
454   Ветка препроцессора — #if WITH_SERVER_CODE
455     Если (MemoryAllocationFlags == FQuantizedBlobState::EMemoryAllocationFlags::Protectable)
457       Вызывает QuantizedBlobState.Protect()
462 Объявляет — FNetRPC* NetRPC = new FNetRPC(CreationInfo);
463 Вызывает NetRPC->SetFunctionLocator(FunctionLocator)
464 Записывает в NetRPC->Function значение Function
465 Если (BlobDescriptor != nullptr)
467   Если (BlobDescriptor->HasObjectReference())
470     Объявляет — using namespace UE::Net::Private;
472     Объявляет — FNetSerializationContext LocalContext;
473     Объявляет — FNetReferenceCollector Collector(ENetReferenceCollectorTraits::OnlyCollectReferencesThatCanBeExported);
474     Объявляет — const FNetSerializerChangeMaskParam InitStateChangeMaskInfo = { 0 };
475     Вызывает FReplicationStateOperationsInternal::CollectReferences(LocalContext, Collector, InitStateChangeMaskInfo, QuantizedBlobState.GetStateBuffer(), BlobDescriptor)
477     Если (Collector.GetCollectedReferences().Num())
479       Записывает в NetRPC->ReferencesToExport значение MakeUnique<FNetRPCExportsArray>()
480       Перебор — for (const FNetReferenceCollector::FReferenceInfo& Info : MakeArrayView(Collector.GetCollectedReferences()))
482         Вызывает NetRPC->ReferencesToExport->AddUnique(Info.Reference)
485       Обновляет NetRPC->CreationInfo.Flags операцией |= с ENetBlobFlags::HasExports
490   Вызывает NetRPC->SetState(BlobDescriptor, MoveTemp(QuantizedBlobState))
493 Возвращает NetRPC
```

<a id="sym-1489973"></a>

## UE::Net::Private::FNetRPCDoSScope::FNetRPCDoSScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 499 · function

```
UE::Net::Private::FNetRPCDoSScope::FNetRPCDoSScope(FRPCDoSDetection * InRPCDoS)
```

AST · строки 499–502

```
500 Инициализирует — : RPCDoS(InRPCDoS)
501 Пустое тело функции.
```

<a id="sym-1489974"></a>

## UE::Net::Private::FNetRPCDoSScope::~FNetRPCDoSScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 504 · function

```
UE::Net::Private::FNetRPCDoSScope::~FNetRPCDoSScope()
```

AST · строки 504–510

```
506 Если (bEnabled && RPCDoS != nullptr)
508   Вызывает RPCDoS->PostReceivedRPC()
```

<a id="sym-1489975"></a>

## UE::Net::Private::FNetRPCDoSScope::SetEnabled

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 512 · function

```
void UE::Net::Private::FNetRPCDoSScope::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 512–515

```
514 Записывает в bEnabled значение bInEnabled
```

<a id="sym-1489976"></a>

## UE::Net::Private::FNetRPC::CallFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 523 · function

```
void UE::Net::Private::FNetRPC::CallFunction(FNetRPCCallContext & CallContext)
```

AST · строки 523–745

```
525 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
526   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(HandleRPC)
529 Объявляет — FNetSerializationContext& Context = CallContext.GetNetSerializationContext();
531 Объявляет — const UReplicationSystem* ReplicationSystem = Context.GetInternalContext()->ReplicationSystem;
534 Объявляет — UObject* Object = ObjectPtr.Get();
536 Если (Object == nullptr)
538   Записывает в Object значение NetRPC_GetObject(Context, NetObjectReference, TargetObjectReference)
541 Если (Object == nullptr || Function == nullptr)
543   Объявляет — const FString DebugFuncName = Function ? Function->GetName() : FString("unknown");
544   Если (!TargetObjectReference.IsValid())
546     Вызывает UE_LOGF(LogIrisRpc, Error, "Rejected RPC (%u:%u) '%ls' due to missing object or function for object: %ls.", FunctionLocator.DescriptorIndex, FunctionLocator.FunctionIndex, *DebugFuncName, *NetRPC_GetDebugObjectRefName(Context, NetObjectReference, Object))
551   Иначе
553     Вызывает UE_LOGF(LogIrisRpc, Error, "Rejected RPC (%u:%u) '%ls' due to missing object or function for subobject: %ls of rootobject: %ls", FunctionLocator.DescriptorIndex, FunctionLocator.FunctionIndex, *DebugFuncName, *NetRPC_GetDebugObjectRefName(Context, TargetObjectReference, Object), *NetRPC_GetDebugObjectRefName(Context, NetObjectReference))
558   Завершает вызов без значения
563 Объявляет — const FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
564 Объявляет — const FNetRefHandle RootObjectNetRefHandle = NetObjectReference.GetRefHandle();
565 Объявляет — const FInternalNetRefIndex InternalIndex = NetRefHandleManager.GetInternalIndex(RootObjectNetRefHandle);
567 Вызывает ensureMsgf(InternalIndex != InvalidInternalNetRefIndex, TEXT("Processing NetRPC for an object before it's internal index was assigned. NetRefHandle: %s | Instance: %s"), *RootObjectNetRefHandle.ToString(), *GetNameSafe(Object))
571 Если (!NetRefHandleManager.HasInstanceProtocol(InternalIndex))
573   Вызывает UE_LOGF(LogIrisRpc, Warning, "Rejected RPC: %ls due to object: %ls having stopped replication", *(Function ? Function->GetName() : FString("unknown")), *NetRPC_GetDebugObjectRefName(Context, NetObjectReference, Object))
577   Завершает вызов без значения
581 Если ((Function->FunctionFlags & FUNC_Net) == 0)
583   Вызывает UE_LOGF(LogIrisRpc, Error, "Rejected %ls function %ls due to it not being a Net function. %ls : %ls", (Function->FunctionFlags & FUNC_NetReliable ? TEXT("reliable") : TEXT("unreliable")), ToCStr(Function->GetName()), *NetObjectReference.ToString(), *Object->GetFullName())
584   Вызывает Context.SetError(NetError_FunctionCallNotAllowed)
585   Завершает вызов без значения
588 Объявляет — const bool bIsServer = ReplicationSystem->IsServer();
589 Если (bIsServer)
591   Если ((Function->FunctionFlags & (FUNC_NetClient | FUNC_NetMulticast)) != 0)
593     Вызывает UE_LOGF(LogIrisRpc, Error, "Rejected %ls client RPC function %ls due to this being the server. %ls : %ls", (Function->FunctionFlags & FUNC_NetReliable ? TEXT("reliable") : TEXT("unreliable")), ToCStr(Function->GetName()), *NetObjectReference.ToString(), *Object->GetFullName())
594     Вызывает Context.SetError(NetError_FunctionCallNotAllowed)
595     Завершает вызов без значения
598   Если (!IsServerAllowedToExecuteRPC(Context))
600     Вызывает UE_LOGF(LogIrisRpc, Verbose, "Rejected %ls RPC function %ls due to target not being owned by the connection. %ls : %ls", (Function->FunctionFlags & FUNC_NetReliable ? TEXT("reliable") : TEXT("unreliable")), ToCStr(Function->GetName()), *NetObjectReference.ToString(), *Object->GetFullName())
601     Завершает вызов без значения
605 Иначе
607   Если ((Function->FunctionFlags & FUNC_NetServer) != 0)
609     Вызывает UE_LOGF(LogIrisRpc, Error, "Rejected %ls server RPC function %ls due to this being the client. %ls : %ls", (Function->FunctionFlags & FUNC_NetReliable ? TEXT("reliable") : TEXT("unreliable")), ToCStr(Function->GetName()), *NetObjectReference.ToString(), *Object->GetFullName())
610     Завершает вызов без значения
614 Если (UE_LOG_ACTIVE(LogIrisRpc, Verbose))
616   Объявляет — bool bLogRpc = true;
619   Объявляет — const FString& FunctionName = Function->GetName();
620   Если ( FunctionName.Contains(TEXT("ServerUpdateCamera")) || FunctionName.Contains(TEXT("ClientAckGoodMove")) || FunctionName.Contains(TEXT("ServerMove")))
624     Записывает в bLogRpc значение false
627   Вызывает UE_CLOGF(bLogRpc, LogIrisRpc, Verbose, "Calling %s RPC function %ls for %ls : %ls", (Function->FunctionFlags & FUNC_NetReliable ? "reliable" : "unreliable"), ToCStr(Function->GetName()), *NetObjectReference.ToString(), *Object->GetFullName())
630 Объявляет — FRPCDoSDetection* RPCDoS = Context.GetInternalContext()->RPCDoS;
631 Объявляет — FNetRPCDoSScope RPCDoSScope(RPCDoS);
633 Если (RPCDoS != nullptr && bIsServer && RPCDoS->IsRPCDoSDetectionEnabled() /* && !Connection->IsReplay() */)
635   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RPCDosDetection_Iris)
637   Объявляет — FName FunctionName = Function->GetFName();
639   Вызывает RPCDoSScope.SetEnabled(true)
641   Если (UNLIKELY(RPCDoS->ShouldMonitorReceivedRPC()))
643     Объявляет — ERPCNotifyResult Result = RPCDoS->NotifyReceivedRPC(Object, Function, FunctionName);
645     Если (UNLIKELY(Result == ERPCNotifyResult::BlockRPC))
647       Вызывает RPCDoS->TrackBlockedRPC(FunctionName)
649       Завершает вызов без значения
652   Иначе
654     Вызывает RPCDoS->LightweightReceivedRPC(Function, FunctionName)
659 Объявляет — uint8* FunctionParameters = nullptr;
660 Если (Function->ParmsSize > 0)
662   Вызывает check(BlobDescriptor.IsValid())
664   Записывает в FunctionParameters значение static_cast<uint8*>(FMemory_Alloca(Function->ParmsSize))
665   Вызывает FMemory::Memzero(FunctionParameters, Function->ParmsSize)
666   Если (!EnumHasAnyFlags(BlobDescriptor->Traits, EReplicationStateTraits::IsSourceTriviallyConstructible))
668     Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = BlobDescriptor->MemberDescriptors;
669     Объявляет — const FReplicationStateMemberPropertyDescriptor* MemberPropertyDescriptors = BlobDescriptor->MemberPropertyDescriptors;
670     Объявляет — const FProperty** MemberProperties = BlobDescriptor->MemberProperties;
671     Цикл — for (uint32 MemberIt = 0, MemberCount = BlobDescriptor->MemberCount; MemberIt < MemberCount; ++MemberIt)
673       Объявляет — const FReplicationStateMemberPropertyDescriptor& MemberPropertyDescriptor = MemberPropertyDescriptors[MemberIt];
676       Если (MemberPropertyDescriptor.ArrayIndex == 0)
678         Объявляет — const FProperty* Property = MemberProperties[MemberIt];
681         Если (!Property->HasAnyPropertyFlags(CPF_ZeroConstructor | CPF_IsPlainOldData))
683           Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
684           Вызывает Property->InitializeValue(FunctionParameters + MemberDescriptor.ExternalMemberOffset)
690   Вызывает FReplicationStateOperations::Dequantize(Context, FunctionParameters, QuantizedBlobState.GetStateBuffer(), BlobDescriptor)
695 Объявляет — const UFunction* ActualFunction = Object->FindFunction(Function->GetFName());
696 Если (ActualFunction == nullptr)
698   Записывает в ActualFunction значение Function
702 Если (const FForwardNetRPCCallMulticastDelegate& Delegate = CallContext.GetForwardNetRPCCallDelegate(); Delegate.IsBound())
704   Объявляет — UObject* RootObject = NetRPC_GetRootObject(Context, NetObjectReference);
705   Объявляет — UObject* SubObject = (Object != RootObject ? Object : static_cast<UObject*>(nullptr));
706   Вызывает Delegate.Broadcast(RootObject, SubObject, const_cast<UFunction*>(ActualFunction), FunctionParameters)
710 Если (ReplicationSystem->AllowExecuteRPC())
712   Ветка препроцессора — #if IRIS_CLIENT_PROFILER_ENABLE
713     Вызывает UE::Net::FClientProfiler::RecordRPC(ActualFunction->GetFName())
716   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
717     Вызывает UE::RemoteExecutor::OnRegionBeginDelegate.ExecuteIfBound(ActualFunction->GetFName())
718     Вложенное определение — UE_AUTORTFM_ONABORT()
721     Операция — ;
722     Вложенное определение — UE_AUTORTFM_ONCOMMIT()
725     Операция — ;
728   Объявляет — UE::Net::FScopedNetContextRPC CallingRPC;
729   Объявляет — UE::Net::Private::FScopedRemoteRPCMode ReceivingRemoteRPC(ActualFunction, UE::Net::Private::ERemoteFunctionMode::Receiving);
730   Вызывает Object->ProcessEvent(const_cast<UFunction*>(ActualFunction), FunctionParameters)
734 Если (FunctionParameters != nullptr)
737   Если (!EnumHasAnyFlags(BlobDescriptor->Traits, EReplicationStateTraits::IsSourceTriviallyDestructible))
739     Цикл — for (TFieldIterator<FProperty> ParamIt(Function); ParamIt && (ParamIt->PropertyFlags & (CPF_Parm | CPF_ReturnParm)) == CPF_Parm; ++ParamIt)
741       Вызывает ParamIt->DestroyValue_InContainer(FunctionParameters)
```

<a id="sym-1489977"></a>

## UE::Net::Private::FNetRPC::IsServerAllowedToExecuteRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 747 · function

```
bool UE::Net::Private::FNetRPC::IsServerAllowedToExecuteRPC(FNetSerializationContext & Context) const
```

AST · строки 747–756

```
749 Объявляет — const FNetRefHandle Handle = NetObjectReference.GetRefHandle();
750 Объявляет — const UReplicationSystem* ReplicationSystem = Context.GetInternalContext()->ReplicationSystem;
752 Объявляет — const uint32 OwningConnectionId = ReplicationSystem->GetOwningNetConnection(Handle);
753 Объявляет — const uint32 ExecutingConnectionId = Context.GetLocalConnectionId();
754 Объявляет — const bool bTargetIsOwnedByConnection = OwningConnectionId == ExecutingConnectionId;
755 Возвращает bTargetIsOwnedByConnection
```

<a id="sym-1489978"></a>

## UE::Net::Private::NetRPC_GetFunctionLocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 758 · function

```
bool UE::Net::Private::NetRPC_GetFunctionLocator(const UReplicationSystem * ReplicationSystem,const FNetObjectReference & ObjectReference,const UFunction * Function,FNetRPC::FFunctionLocator & OutFunctionLocator,const FReplicationStateMemberFunctionDescriptor * & OutFunctionDescriptor)
```

AST · строки 758–787

```
760 Объявляет — const UObjectReplicationBridge* Bridge = Cast<UObjectReplicationBridge>(ReplicationSystem->GetReplicationBridge());
761 Если (!ensure(Bridge != nullptr))
763   Возвращает false
766 Объявляет — const FReplicationProtocol* Protocol = ReplicationSystem->GetReplicationProtocol(ObjectReference.GetRefHandle());
767 Если (!ensure(Protocol != nullptr))
769   Возвращает false
772 Перебор — for (const FReplicationStateDescriptor*& Descriptor : MakeArrayView(Protocol->ReplicationStateDescriptors, Protocol->ReplicationStateCount))
774   Перебор — for (const FReplicationStateMemberFunctionDescriptor& FunctionDescriptor : MakeArrayView(Descriptor->MemberFunctionDescriptors, Descriptor->FunctionCount))
776     Если (FunctionDescriptor.Function == Function)
778       Записывает в OutFunctionLocator.DescriptorIndex значение static_cast<uint16>(&Descriptor - Protocol->ReplicationStateDescriptors)
779       Записывает в OutFunctionLocator.FunctionIndex значение static_cast<uint16>(&FunctionDescriptor - Descriptor->MemberFunctionDescriptors)
780       Записывает в OutFunctionDescriptor значение &FunctionDescriptor
781       Возвращает true
786 Возвращает false
```

<a id="sym-1489979"></a>

## UE::Net::Private::NetRPC_GetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 789 · function

```
UObject * UE::Net::Private::NetRPC_GetObject(FNetSerializationContext & Context,const FNetObjectReference & RootObjectReference,const FNetObjectReference & SubObjectReference)
```

AST · строки 789–792

```
791 Возвращает NetRPC_GetObject(Context, SubObjectReference.IsValid() ? SubObjectReference : RootObjectReference)
```

<a id="sym-1489980"></a>

## UE::Net::Private::NetRPC_GetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 794 · function

```
UObject * UE::Net::Private::NetRPC_GetObject(FNetSerializationContext & Context,const FNetObjectReference & ObjectReference)
```

AST · строки 794–798

```
796 Объявляет — FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
797 Возвращает InternalContext->ObjectReferenceCache->ResolveObjectReference(ObjectReference, InternalContext->ResolveContext)
```

<a id="sym-1489981"></a>

## UE::Net::Private::NetRPC_GetRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 800 · function

```
UObject * UE::Net::Private::NetRPC_GetRootObject(FNetSerializationContext & Context,const FNetObjectReference & ObjectReference)
```

AST · строки 800–821

```
802 Объявляет — FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
803 Объявляет — const FNetRefHandleManager& NetRefHandleManager = InternalContext->ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
805 Объявляет — FNetRefHandle OwnerRefHandle = ObjectReference.GetRefHandle();
806 Объявляет — const FInternalNetRefIndex InternalIndex = NetRefHandleManager.GetInternalIndex(OwnerRefHandle);
807 Если (!ensureMsgf(InternalIndex != InvalidInternalNetRefIndex, TEXT("Unable to find InternalIndex for object reference %s"), ToCStr(ObjectReference.ToString())))
809   Возвращает nullptr
812 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalIndex);
813 Если (ObjectData.SubObjectRootIndex != InvalidInternalNetRefIndex)
815   Объявляет — const FNetRefHandleManager::FReplicatedObjectData& RootObjectData = NetRefHandleManager.GetReplicatedObjectDataNoCheck(ObjectData.SubObjectRootIndex);
816   Записывает в OwnerRefHandle значение RootObjectData.RefHandle
819 Объявляет — UObject* RootObject = InternalContext->ObjectReferenceCache->ResolveObjectReferenceHandle(OwnerRefHandle, InternalContext->ResolveContext);
820 Возвращает RootObject
```

<a id="sym-1489982"></a>

## UE::Net::Private::NetRPC_GetFunctionAndObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 823 · function

```
bool UE::Net::Private::NetRPC_GetFunctionAndObject(FNetSerializationContext & Context,const FNetObjectReference & ObjectReference,const FNetObjectReference & SubObjectReference,const FNetRPC::FFunctionLocator & FunctionLocator,const FReplicationStateMemberFunctionDescriptor * & OutFunctionDescriptor,TWeakObjectPtr<UObject> & OutObject)
```

AST · строки 823–868

```
825 Объявляет — const UReplicationSystem* ReplicationSystem = Context.GetInternalContext()->ReplicationSystem;
826 Объявляет — const UObjectReplicationBridge* Bridge = Cast<UObjectReplicationBridge>(ReplicationSystem->GetReplicationBridge());
827 Если (!ensure(Bridge != nullptr))
829   Вызывает Context.SetError(NetError_InvalidNetObjectReference)
830   Возвращает false
833 Объявляет — UObject* RefObject = NetRPC_GetObject(Context, ObjectReference, SubObjectReference);
834 Если (!RefObject)
837   Вызывает UE_LOGF(LogIrisRpc, Warning, "%s: Object resolution FAILED. ObjRef=%ls SubObjRef=%ls Handle=%ls", __FUNCTION__, *ObjectReference.ToString(), *SubObjectReference.ToString(), *ObjectReference.GetRefHandle().ToString())
839   Возвращает false
842 Объявляет — const FReplicationProtocol* Protocol = ReplicationSystem->GetReplicationProtocol(ObjectReference.GetRefHandle());
843 Если (!Protocol)
846   Вызывает UE_LOGF(LogIrisRpc, Verbose, "ReplicationProtocol doesn't exist for %ls (Connection %u). Ignoring RPC (%u|%u), this is most likely due to object %ls no longer being replicated.", *GetNameSafe(RefObject), Context.GetLocalConnectionId(), FunctionLocator.DescriptorIndex, FunctionLocator.FunctionIndex, *ObjectReference.ToString())
847   Возвращает false
850 Если (!ensure(FunctionLocator.DescriptorIndex < Protocol->ReplicationStateCount))
852   Вызывает Context.SetError(NetError_UnknownFunction)
853   Возвращает false
856 Объявляет — const FReplicationStateDescriptor* Descriptor = Protocol->ReplicationStateDescriptors[FunctionLocator.DescriptorIndex];
857 Если (!ensure(FunctionLocator.FunctionIndex < Descriptor->FunctionCount))
859   Вызывает Context.SetError(NetError_UnknownFunction)
860   Возвращает false
863 Записывает в OutFunctionDescriptor значение &Descriptor->MemberFunctionDescriptors[FunctionLocator.FunctionIndex]
865 Записывает в OutObject значение RefObject
867 Возвращает true
```

<a id="sym-1489983"></a>

## UE::Net::Private::NetRPC_GetDebugObjectRefName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.cpp, строка 870 · function

```
FString UE::Net::Private::NetRPC_GetDebugObjectRefName(FNetSerializationContext & Context,const FNetObjectReference & ObjectReference,UObject * ObjectPtr)
```

AST · строки 870–877

```
872 Если (!ObjectPtr)
874   Записывает в ObjectPtr значение NetRPC_GetObject(Context, ObjectReference)
876 Возвращает FString::Printf(TEXT("%s (%s)"), *GetNameSafe(ObjectPtr), *ObjectReference.ToString())
```

<a id="sym-1489984"></a>

## UE::Net::Private::FNetRPC::FNetRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 26 · prototype

```
UE::Net::Private::FNetRPC::FNetRPC(const FNetBlobCreationInfo & CreationInfo)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489954)

<a id="sym-1489985"></a>

## UE::Net::Private::FNetRPC::Create

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 28 · prototype

```
FNetRPC * UE::Net::Private::FNetRPC::Create(UReplicationSystem * ReplicationSystem,const FNetBlobCreationInfo & CreationInfo,const FNetObjectReference & ObjectReference,const UFunction * Function,const void * FunctionParameters)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489972)

<a id="sym-1489986"></a>

## UE::Net::Private::FNetRPC::CallFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 30 · prototype

```
void UE::Net::Private::FNetRPC::CallFunction(FNetRPCCallContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489976)

<a id="sym-1489987"></a>

## UE::Net::Private::FNetRPC::SetFunctionLocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 32 · function

```
void UE::Net::Private::FNetRPC::SetFunctionLocator(const FFunctionLocator & InfFunctionLocator)
```

Выполняет присваивание FunctionLocator из InfFunctionLocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в FunctionLocator значение InfFunctionLocator
```

<a id="sym-1489988"></a>

## UE::Net::Private::FNetRPC::GetFunctionLocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 33 · function

```
const FFunctionLocator & UE::Net::Private::FNetRPC::GetFunctionLocator() const
```

Границы Ctags · строки 33–33

```
33 Возвращает FunctionLocator
```

<a id="sym-1489989"></a>

## UE::Net::Private::FNetRPC::~FNetRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 36 · prototype

```
UE::Net::Private::FNetRPC::~FNetRPC()
```

[Разбор связанной реализации](symbols-1490.md#sym-1489955)

<a id="sym-1489990"></a>

## UE::Net::Private::FNetRPC::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 38 · prototype

```
TArrayView<const FNetObjectReference> UE::Net::Private::FNetRPC::GetNetObjectReferenceExports() const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489956)

<a id="sym-1489991"></a>

## UE::Net::Private::FNetRPC::SerializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 40 · prototype

```
void UE::Net::Private::FNetRPC::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489957)

<a id="sym-1489992"></a>

## UE::Net::Private::FNetRPC::DeserializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 41 · prototype

```
void UE::Net::Private::FNetRPC::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489958)

<a id="sym-1489993"></a>

## UE::Net::Private::FNetRPC::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 43 · prototype

```
void UE::Net::Private::FNetRPC::Serialize(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489959)

<a id="sym-1489994"></a>

## UE::Net::Private::FNetRPC::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 44 · prototype

```
void UE::Net::Private::FNetRPC::Deserialize(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489960)

<a id="sym-1489995"></a>

## UE::Net::Private::FNetRPC::InternalSerializeHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 46 · prototype

```
void UE::Net::Private::FNetRPC::InternalSerializeHeader(FNetSerializationContext & Context,int32 PayloadSize=-1) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489961)

<a id="sym-1489996"></a>

## UE::Net::Private::FNetRPC::InternalDeserializeHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 47 · prototype

```
uint32 UE::Net::Private::FNetRPC::InternalDeserializeHeader(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489962)

<a id="sym-1489997"></a>

## UE::Net::Private::FNetRPC::SerializeFunctionLocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 49 · prototype

```
void UE::Net::Private::FNetRPC::SerializeFunctionLocator(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489963)

<a id="sym-1489998"></a>

## UE::Net::Private::FNetRPC::DeserializeFunctionLocator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 50 · prototype

```
void UE::Net::Private::FNetRPC::DeserializeFunctionLocator(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489964)

<a id="sym-1489999"></a>

## UE::Net::Private::FNetRPC::InternalSerializeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 52 · prototype

```
void UE::Net::Private::FNetRPC::InternalSerializeObjectReference(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489965)

<a id="sym-1490000"></a>

## UE::Net::Private::FNetRPC::InternalDeserializeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 53 · prototype

```
void UE::Net::Private::FNetRPC::InternalDeserializeObjectReference(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489966)

